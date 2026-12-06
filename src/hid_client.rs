use std::collections::VecDeque;
use std::time::{SystemTime, UNIX_EPOCH};

use hidapi::{HidApi, HidDevice};

use crate::layout::ZEN65_KEYS;
use crate::protocol::{
    build_packet, decode_macros, encode_macros, matrix_bytes_to_slots, slots_to_matrix_bytes,
    verify_response, BasicInfo, FunctionConfig, KeyboardBackup, MacroItem, Opcode, LED_COUNT,
    MATRIX_BYTES, MATRIX_SLOTS, MAX_CHUNK_LEN, ZEN65_PID, ZEN65_USAGE, ZEN65_USAGE_PAGE,
    ZEN65_VID,
};

#[derive(Debug, Clone)]
pub struct PacketLogEntry {
    pub ts_ms: u128,
    pub dir: &'static str,
    pub cmd: u8,
    pub offset: u16,
    pub len: u8,
    pub hex: String,
}

#[derive(Debug, Clone)]
pub struct DeviceState {
    pub product_name: String,
    pub basic_info: BasicInfo,
    pub function: FunctionConfig,
    pub default_layers: Vec<Vec<[u8; 3]>>,
    pub key_layers: Vec<Vec<[u8; 3]>>,
    pub led_matrix: Vec<u8>,
    pub key_colors: Vec<[u8; 3]>,
    pub macros: Vec<MacroItem>,
}

pub struct Zen65Client {
    dev: HidDevice,
    pub product_name: String,
    pub logs: VecDeque<PacketLogEntry>,
}

impl Zen65Client {
    pub fn connect() -> Result<Self, String> {
        let api = HidApi::new().map_err(|e| format!("HidApi init failed: {e}"))?;
        let mut target_path = None;
        let mut product_name = String::from("ZEN 65 RGB");

        for info in api.device_list() {
            if info.vendor_id() == ZEN65_VID
                && info.product_id() == ZEN65_PID
                && info.usage_page() == ZEN65_USAGE_PAGE
                && info.usage() == ZEN65_USAGE
            {
                if let Some(p) = info.product_string() {
                    if !p.trim().is_empty() {
                        product_name = p.trim().to_string();
                    }
                }
                target_path = Some(info.path().to_owned());
                break;
            }
        }

        let path = target_path.ok_or_else(|| {
            format!(
                "Zen65 wired HID interface (VID 0x{ZEN65_VID:04X} PID 0x{ZEN65_PID:04X} UP 0x{ZEN65_USAGE_PAGE:04X}) not found"
            )
        })?;

        let dev = api
            .open_path(&path)
            .map_err(|e| format!("Failed to open Zen65 HID device: {e}"))?;

        Ok(Self {
            dev,
            product_name,
            logs: VecDeque::with_capacity(200),
        })
    }

    fn push_log(&mut self, dir: &'static str, cmd: u8, offset: u16, len: u8, data: &[u8]) {
        if self.logs.len() >= 200 {
            self.logs.pop_front();
        }
        let ts_ms = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_millis())
            .unwrap_or(0);
        let mut s = String::with_capacity(data.len().min(24) * 2);
        for b in data.iter().take(24) {
            use std::fmt::Write;
            let _ = write!(&mut s, "{b:02x}");
        }
        if data.len() > 24 {
            s.push_str("...");
        }
        self.logs.push_back(PacketLogEntry {
            ts_ms,
            dir,
            cmd,
            offset,
            len,
            hex: s,
        });
    }

    fn tx(&mut self, cmd: Opcode, offset: u16, payload: &[u8]) -> Result<Vec<u8>, String> {
        let pkt = build_packet(cmd, offset, payload)?;
        self.push_log("TX", cmd as u8, offset, payload.len() as u8, &pkt[1..]);

        let written = self
            .dev
            .write(&pkt)
            .map_err(|e| format!("hid_write failed: {e}"))?;
        if written != 65 {
            return Err(format!("Short hid_write: {written}/65 bytes"));
        }

        let mut resp = [0u8; 64];
        let mut attempts = 0;
        loop {
            let n = self
                .dev
                .read_timeout(&mut resp, 1000)
                .map_err(|e| format!("hid_read_timeout failed: {e}"))?;
            if n == 0 {
                return Err(format!("Timeout waiting for ACK on cmd 0x{:02X}", cmd as u8));
            }
            if n >= 64 && resp[0] == 0xAA && resp[1] == cmd as u8 {
                self.push_log("RX", resp[1], u16::from_le_bytes([resp[2], resp[3]]), resp[4], &resp);
                let out = verify_response(cmd, &resp)?;
                return Ok(out.to_vec());
            }
            attempts += 1;
            if attempts >= 3 {
                return Err(format!("Unexpected HID response for cmd 0x{:02X}", cmd as u8));
            }
        }
    }

    fn read_block(&mut self, cmd: Opcode, total_len: usize) -> Result<Vec<u8>, String> {
        self.tx(Opcode::WriteStart, 0, &[])?;
        let res = (|| {
            let mut out = Vec::with_capacity(total_len);
            let zeros = [0u8; MAX_CHUNK_LEN];
            let mut off = 0;
            while off < total_len {
                let chunk = (total_len - off).min(MAX_CHUNK_LEN);
                let data = self.tx(cmd, off as u16, &zeros[..chunk])?;
                out.extend_from_slice(&data);
                off += chunk;
            }
            Ok(out)
        })();
        let end_res = self.tx(Opcode::WriteEnd, 0, &[]);
        match (res, end_res) {
            (Ok(v), Ok(_)) => Ok(v),
            (Err(e), _) => Err(e),
            (Ok(_), Err(e)) => Err(e),
        }
    }

    fn write_block(&mut self, cmd: Opcode, data: &[u8]) -> Result<(), String> {
        self.tx(Opcode::WriteStart, 0, &[])?;
        let res = (|| {
            let mut off = 0;
            while off < data.len() {
                let chunk = (data.len() - off).min(MAX_CHUNK_LEN);
                self.tx(cmd, off as u16, &data[off..off + chunk])?;
                off += chunk;
            }
            Ok(())
        })();
        let end_res = self.tx(Opcode::WriteEnd, 0, &[]);
        res.and(end_res.map(|_| ()))
    }

    pub fn read_all(&mut self) -> Result<DeviceState, String> {
        let basic_raw = self.read_block(Opcode::ReadBasicInfo, 41)?;
        let basic_info = BasicInfo::from_bytes(&basic_raw)?;
        let fn_raw = self.read_block(Opcode::ReadFunction, 64)?;
        let function = FunctionConfig::from_bytes(&fn_raw)?;

        let mut default_layers = Vec::with_capacity(4);
        let mut key_layers = Vec::with_capacity(4);
        for layer in 0..4u8 {
            let def_raw = self.read_block(Opcode::read_default_layer(layer)?, MATRIX_BYTES)?;
            default_layers.push(matrix_bytes_to_slots(&def_raw));
            let usr_raw = self.read_block(Opcode::read_key_layer(layer)?, MATRIX_BYTES)?;
            key_layers.push(matrix_bytes_to_slots(&usr_raw));
        }

        let led_matrix = self.read_block(Opcode::ReadLedMatrix, MATRIX_SLOTS)?;
        let color_raw = self.read_block(Opcode::ReadKeyColor, LED_COUNT * 3)?;
        let mut key_colors = vec![[0u8, 0, 0]; MATRIX_SLOTS];
        for i in 0..LED_COUNT {
            let off = i * 3;
            if off + 3 <= color_raw.len() {
                key_colors[i] = [color_raw[off], color_raw[off + 1], color_raw[off + 2]];
            }
        }

        let macro_raw = self.read_block(Opcode::ReadMacroInfo, 256)?;
        let macros = if macro_raw.len() >= 4 && macro_raw[0] == 0xAA && macro_raw[1] == 0x55 {
            let total = u16::from_le_bytes([macro_raw[2], macro_raw[3]]) as usize;
            if total > 256 && total <= 4096 {
                let full = self.read_block(Opcode::ReadMacroInfo, ((total + 255) / 256) * 256)?;
                decode_macros(&full)
            } else {
                decode_macros(&macro_raw)
            }
        } else {
            Vec::new()
        };

        Ok(DeviceState {
            product_name: self.product_name.clone(),
            basic_info,
            function,
            default_layers,
            key_layers,
            led_matrix,
            key_colors,
            macros,
        })
    }

    /// Read only the settings block (lighting zones, Win lock, NKRO…): cheap enough to poll.
    pub fn read_function(&mut self) -> Result<FunctionConfig, String> {
        FunctionConfig::from_bytes(&self.read_block(Opcode::ReadFunction, 64)?)
    }

    pub fn write_function(&mut self, cfg: &FunctionConfig) -> Result<(), String> {
        let bytes = cfg.to_bytes();
        self.write_block(Opcode::WriteFunction, &bytes)
    }

    pub fn write_layer(&mut self, layer: u8, slots: &[[u8; 3]]) -> Result<(), String> {
        let cmd = Opcode::write_key_layer(layer)?;
        let bytes = slots_to_matrix_bytes(slots);
        self.write_block(cmd, &bytes)
    }

    pub fn write_key_colors(&mut self, colors: &[[u8; 3]]) -> Result<(), String> {
        let bytes = slots_to_matrix_bytes(colors);
        self.write_block(Opcode::WriteKeyColor, &bytes)
    }

    pub fn write_macros(&mut self, macros: &[MacroItem]) -> Result<(), String> {
        let bytes = encode_macros(macros, 4096)?;
        self.write_block(Opcode::WriteMacroInfo, &bytes)
    }

    pub fn build_backup(state: &DeviceState) -> KeyboardBackup {
        let _ = ZEN65_KEYS.len();
        KeyboardBackup {
            created_at: chrono::Local::now().to_rfc3339(),
            device_name: state.product_name.clone(),
            basic_info: state.basic_info.clone(),
            function: state.function.clone(),
            default_layers: state.default_layers.clone(),
            key_layers: state.key_layers.clone(),
            led_matrix: state.led_matrix.clone(),
            key_colors: state.key_colors.clone(),
            macros: state.macros.clone(),
        }
    }
}
