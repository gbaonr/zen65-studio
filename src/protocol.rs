use serde::{Deserialize, Serialize};

pub const ZEN65_VID: u16 = 0x36B0;
pub const ZEN65_PID: u16 = 0x3025;
pub const ZEN65_USAGE_PAGE: u16 = 0xFF60;
pub const ZEN65_USAGE: u16 = 0x0061;

pub const PACKET_MAGIC: u8 = 0xAA;
pub const ACK_STATUS: u8 = 0x55;
pub const MAX_CHUNK_LEN: usize = 56;
pub const MATRIX_SLOTS: usize = 128;
pub const MATRIX_BYTES: usize = MATRIX_SLOTS * 3; // 384 bytes
pub const LED_COUNT: usize = 68;

/// Strict allowlist of safe HID command opcodes.
/// Safety: Factory Reset (0x31), WriteBasicInfo (0x13), and any unknown/bootloader
/// commands are intentionally omitted and rejected by `build_packet`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum Opcode {
    WriteStart = 0x10,
    WriteEnd = 0x11,
    ReadBasicInfo = 0x12,
    ReadFunction = 0x14,
    WriteFunction = 0x15,
    ReadDefaultMatrixL0 = 0x16,
    ReadDefaultMatrixL1 = 0x17,
    ReadDefaultMatrixL2 = 0x18,
    ReadDefaultMatrixL3 = 0x19,
    ReadKeyMatrixL0 = 0x1A,
    WriteKeyMatrixL0 = 0x1B,
    ReadKeyMatrixL1 = 0x1C,
    WriteKeyMatrixL1 = 0x1D,
    ReadKeyMatrixL2 = 0x1E,
    WriteKeyMatrixL2 = 0x1F,
    ReadKeyMatrixL3 = 0x20,
    WriteKeyMatrixL3 = 0x21,
    ReadKeyColor = 0x22,
    WriteKeyColor = 0x23,
    ReadMacroInfo = 0x2C,
    WriteMacroInfo = 0x2D,
    #[allow(dead_code)]
    Read24GPower = 0x30,
    ReadLedMatrix = 0x32,
}

impl Opcode {
    pub fn read_default_layer(layer: u8) -> Result<Self, String> {
        match layer {
            0 => Ok(Self::ReadDefaultMatrixL0),
            1 => Ok(Self::ReadDefaultMatrixL1),
            2 => Ok(Self::ReadDefaultMatrixL2),
            3 => Ok(Self::ReadDefaultMatrixL3),
            _ => Err(format!("Invalid layer {layer} (expected 0..3)")),
        }
    }

    pub fn read_key_layer(layer: u8) -> Result<Self, String> {
        match layer {
            0 => Ok(Self::ReadKeyMatrixL0),
            1 => Ok(Self::ReadKeyMatrixL1),
            2 => Ok(Self::ReadKeyMatrixL2),
            3 => Ok(Self::ReadKeyMatrixL3),
            _ => Err(format!("Invalid layer {layer} (expected 0..3)")),
        }
    }

    pub fn write_key_layer(layer: u8) -> Result<Self, String> {
        match layer {
            0 => Ok(Self::WriteKeyMatrixL0),
            1 => Ok(Self::WriteKeyMatrixL1),
            2 => Ok(Self::WriteKeyMatrixL2),
            3 => Ok(Self::WriteKeyMatrixL3),
            _ => Err(format!("Invalid layer {layer} (expected 0..3)")),
        }
    }
}

/// Build a 65-byte HID output report (Report ID 0x00 + 64-byte framed packet).
pub fn build_packet(cmd: Opcode, offset: u16, payload: &[u8]) -> Result<[u8; 65], String> {
    if payload.len() > MAX_CHUNK_LEN {
        return Err(format!(
            "Chunk length {} exceeds max {}",
            payload.len(),
            MAX_CHUNK_LEN
        ));
    }
    let mut out = [0u8; 65];
    let pkt = &mut out[1..65];
    pkt[0] = PACKET_MAGIC;
    pkt[1] = cmd as u8;
    pkt[2] = (offset & 0xFF) as u8;
    pkt[3] = (offset >> 8) as u8;
    pkt[4] = payload.len() as u8;
    // pkt[5..=6] checksum = 0 during sum
    pkt[7] = 0x00;
    pkt[8..8 + payload.len()].copy_from_slice(payload);

    let sum: u16 = pkt[1..64].iter().map(|&b| b as u16).sum();
    pkt[5] = (sum & 0xFF) as u8;
    pkt[6] = (sum >> 8) as u8;
    Ok(out)
}

/// Verify a 64-byte HID response packet against the sent opcode.
pub fn verify_response(cmd: Opcode, resp: &[u8]) -> Result<&[u8], String> {
    if resp.len() < 64 {
        return Err(format!("Short HID response: {} bytes", resp.len()));
    }
    if resp[0] != PACKET_MAGIC {
        return Err(format!("Bad response magic: 0x{:02X}", resp[0]));
    }
    if resp[1] != cmd as u8 {
        return Err(format!(
            "Opcode mismatch: expected 0x{:02X}, got 0x{:02X}",
            cmd as u8, resp[1]
        ));
    }
    if resp[7] != ACK_STATUS {
        return Err(format!(
            "Device NACK for cmd 0x{:02X}: status=0x{:02X}",
            cmd as u8, resp[7]
        ));
    }
    let len = resp[4] as usize;
    if len > MAX_CHUNK_LEN {
        return Err(format!("Invalid response payload len: {len}"));
    }
    Ok(&resp[8..8 + len])
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct BasicInfo {
    pub raw_hex: String,
    pub vid: u16,
    pub pid: u16,
    pub fw_rev: u16,
}

impl BasicInfo {
    pub fn from_bytes(b: &[u8]) -> Result<Self, String> {
        if b.len() < 8 {
            return Err("BasicInfo shorter than 8 bytes".into());
        }
        if b[0] != 0xAA || b[1] != 0xBB {
            return Err(format!("Unexpected BasicInfo magic {:02X} {:02X}", b[0], b[1]));
        }
        Ok(Self {
            raw_hex: hex_encode(b),
            vid: u16::from_le_bytes([b[2], b[3]]),
            pid: u16::from_le_bytes([b[4], b[5]]),
            fw_rev: u16::from_le_bytes([b[6], b[7]]),
        })
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
pub struct LightZone {
    /// 0x00..=0x14 (modes 1..21), 0xFD (mode 22 custom RGB), 0xFE (mode 23 audio)
    pub mode: u8,
    /// 0..=200 (160 = 80%)
    pub brightness: u8,
    /// 1..=6 (inverted: 1 = Quick, 6 = Slow)
    pub speed: u8,
    pub colorful: bool,
    pub direction: u8,
    pub r: u8,
    pub g: u8,
    pub b: u8,
}

impl Default for LightZone {
    fn default() -> Self {
        Self {
            mode: 1,
            brightness: 160,
            speed: 4,
            colorful: true,
            direction: 0,
            r: 255,
            g: 0,
            b: 0,
        }
    }
}

impl LightZone {
    pub fn from_slice(s: &[u8]) -> Self {
        Self {
            mode: s[0],
            brightness: s[1].min(200),
            speed: s[2].clamp(1, 6),
            colorful: s[3] != 0,
            direction: s[4],
            r: s[5],
            g: s[6],
            b: s[7],
        }
    }

    pub fn write_to_slice(&self, s: &mut [u8]) {
        s[0] = self.mode;
        s[1] = self.brightness.min(200);
        s[2] = self.speed.clamp(1, 6);
        s[3] = if self.colorful { 1 } else { 0 };
        s[4] = self.direction;
        s[5] = self.r;
        s[6] = self.g;
        s[7] = self.b;
        s[8] = 0x00;
    }

    pub fn brightness_pct(&self) -> u8 {
        ((self.brightness as u16 * 100) / 200).min(100) as u8
    }

    pub fn set_brightness_pct(&mut self, pct: u8) {
        self.brightness = ((pct.min(100) as u16 * 200) / 100) as u8;
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct FunctionConfig {
    /// Raw 64-byte buffer preserved so unknown bytes are never clobbered.
    pub raw: Vec<u8>,
    pub zones: [LightZone; 3],
    pub anti_ghosting: bool,
    pub mac_mode: bool,
    pub win_lock: bool,
    pub wasd_swap: bool,
    /// 0 = High (fastest) .. 3 = Low
    pub key_sensitivity: u8,
    /// Seconds (e.g. 120 = 2 min)
    pub stage1_sleep_sec: u16,
    /// Seconds (e.g. 180 = 3 min)
    pub stage2_sleep_sec: u16,
}

impl FunctionConfig {
    pub fn from_bytes(b: &[u8]) -> Result<Self, String> {
        if b.len() < 64 {
            return Err(format!("FunctionConfig requires 64 bytes, got {}", b.len()));
        }
        let z0 = LightZone::from_slice(&b[2..11]);
        let z1 = LightZone::from_slice(&b[11..20]);
        let z2 = LightZone::from_slice(&b[20..29]);
        Ok(Self {
            raw: b[..64].to_vec(),
            zones: [z0, z1, z2],
            anti_ghosting: b[29] != 0,
            mac_mode: b[30] != 0,
            win_lock: b[31] != 0,
            wasd_swap: b[32] != 0,
            key_sensitivity: b[33].min(3),
            stage1_sleep_sec: u16::from_le_bytes([b[35], b[36]]),
            stage2_sleep_sec: u16::from_le_bytes([b[38], b[39]]),
        })
    }

    pub fn to_bytes(&self) -> [u8; 64] {
        let mut out = [0u8; 64];
        let copy_len = self.raw.len().min(64);
        out[..copy_len].copy_from_slice(&self.raw[..copy_len]);
        self.zones[0].write_to_slice(&mut out[2..11]);
        self.zones[1].write_to_slice(&mut out[11..20]);
        self.zones[2].write_to_slice(&mut out[20..29]);
        out[29] = u8::from(self.anti_ghosting);
        out[30] = u8::from(self.mac_mode);
        out[31] = u8::from(self.win_lock);
        out[32] = u8::from(self.wasd_swap);
        out[33] = self.key_sensitivity.min(3);
        let s1 = self.stage1_sleep_sec.to_le_bytes();
        out[35] = s1[0];
        out[36] = s1[1];
        let s2 = self.stage2_sleep_sec.to_le_bytes();
        out[38] = s2[0];
        out[39] = s2[1];
        out
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
pub struct MacroAction {
    pub delay_ms: u16,
    pub is_press: bool,
    pub action_type: u8,
    pub hid_usage: u8,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct MacroItem {
    pub name: String,
    pub actions: Vec<MacroAction>,
}

pub fn decode_macros(buf: &[u8]) -> Vec<MacroItem> {
    if buf.len() < 8 || buf[0] != 0xAA || buf[1] != 0x55 {
        return Vec::new();
    }
    let count = u16::from_le_bytes([buf[4], buf[5]]) as usize;
    if 8 + count * 2 > buf.len() {
        return Vec::new();
    }
    let mut items = Vec::with_capacity(count);
    for i in 0..count {
        let off = u16::from_le_bytes([buf[8 + i * 2], buf[8 + i * 2 + 1]]) as usize;
        if off + 4 > buf.len() {
            break;
        }
        let act_count = u16::from_le_bytes([buf[off], buf[off + 1]]) as usize;
        let mut actions = Vec::with_capacity(act_count);
        for j in 0..act_count {
            let aoff = off + 4 + j * 4;
            if aoff + 4 > buf.len() {
                break;
            }
            let delay_ms = u16::from_le_bytes([buf[aoff], buf[aoff + 1]]);
            let flags = buf[aoff + 2];
            let hid_usage = buf[aoff + 3];
            actions.push(MacroAction {
                delay_ms,
                is_press: (flags & 0x80) != 0,
                action_type: flags & 0x7F,
                hid_usage,
            });
        }
        items.push(MacroItem {
            name: format!("M{i}"),
            actions,
        });
    }
    items
}

pub fn encode_macros(macros: &[MacroItem], max_bytes: usize) -> Result<Vec<u8>, String> {
    if macros.is_empty() {
        return Ok(vec![0u8; 256.min(max_bytes)]);
    }
    let header_len = 8 + macros.len() * 2;
    let total_len: usize = header_len
        + macros
            .iter()
            .map(|m| 4 + m.actions.len() * 4)
            .sum::<usize>();
    if total_len > max_bytes {
        return Err(format!(
            "Macro payload {} bytes exceeds device limit {} bytes",
            total_len, max_bytes
        ));
    }
    let buf_len = ((total_len + 255) / 256) * 256;
    let mut out = vec![0u8; buf_len.min(max_bytes)];
    out[0] = 0xAA;
    out[1] = 0x55;
    let tl = (total_len as u16).to_le_bytes();
    out[2] = tl[0];
    out[3] = tl[1];
    let mc = (macros.len() as u16).to_le_bytes();
    out[4] = mc[0];
    out[5] = mc[1];

    let mut cur = header_len;
    for (i, m) in macros.iter().enumerate() {
        let off_bytes = (cur as u16).to_le_bytes();
        out[8 + i * 2] = off_bytes[0];
        out[8 + i * 2 + 1] = off_bytes[1];
        let ac = (m.actions.len() as u16).to_le_bytes();
        out[cur] = ac[0];
        out[cur + 1] = ac[1];
        cur += 4;
        for a in &m.actions {
            let d = a.delay_ms.to_le_bytes();
            out[cur] = d[0];
            out[cur + 1] = d[1];
            out[cur + 2] = if a.is_press { 0x80 } else { 0x00 } | (a.action_type & 0x7F);
            out[cur + 3] = a.hid_usage;
            cur += 4;
        }
    }
    Ok(out)
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct KeyboardBackup {
    pub created_at: String,
    pub device_name: String,
    pub basic_info: BasicInfo,
    pub function: FunctionConfig,
    pub default_layers: Vec<Vec<[u8; 3]>>,
    pub key_layers: Vec<Vec<[u8; 3]>>,
    pub led_matrix: Vec<u8>,
    pub key_colors: Vec<[u8; 3]>,
    pub macros: Vec<MacroItem>,
}

pub fn matrix_bytes_to_slots(bytes: &[u8]) -> Vec<[u8; 3]> {
    (0..MATRIX_SLOTS)
        .map(|i| {
            let off = i * 3;
            if off + 3 <= bytes.len() {
                [bytes[off], bytes[off + 1], bytes[off + 2]]
            } else {
                [0, 0, 0]
            }
        })
        .collect()
}

pub fn slots_to_matrix_bytes(slots: &[[u8; 3]]) -> [u8; MATRIX_BYTES] {
    let mut out = [0u8; MATRIX_BYTES];
    for (i, k) in slots.iter().take(MATRIX_SLOTS).enumerate() {
        out[i * 3..i * 3 + 3].copy_from_slice(k);
    }
    out
}

pub fn hex_encode(bytes: &[u8]) -> String {
    let mut s = String::with_capacity(bytes.len() * 2);
    for b in bytes {
        use std::fmt::Write;
        let _ = write!(&mut s, "{b:02x}");
    }
    s
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn checksum_matches_captured_write_start_and_read_basic() {
        let pkt = build_packet(Opcode::WriteStart, 0, &[]).unwrap();
        assert_eq!(pkt[0], 0x00);
        assert_eq!(&pkt[1..9], &[0xAA, 0x10, 0x00, 0x00, 0x00, 0x10, 0x00, 0x00]);

        let pkt2 = build_packet(Opcode::WriteEnd, 0, &[]).unwrap();
        assert_eq!(&pkt2[1..9], &[0xAA, 0x11, 0x00, 0x00, 0x00, 0x11, 0x00, 0x00]);
    }

    #[test]
    fn function_config_roundtrip() {
        let mut raw = [0u8; 64];
        raw[2..11].copy_from_slice(&[0x01, 0xA0, 0x04, 0x01, 0x00, 0xFF, 0x00, 0x00, 0x00]);
        raw[11..20].copy_from_slice(&[0x01, 0xA0, 0x04, 0x01, 0x00, 0xFF, 0x00, 0x00, 0x00]);
        raw[20..29].copy_from_slice(&[0x01, 0xA0, 0x04, 0x01, 0x00, 0xFF, 0x00, 0x00, 0x00]);
        raw[29] = 1;
        raw[35] = 0x78;
        raw[38] = 0xB4;
        let cfg = FunctionConfig::from_bytes(&raw).unwrap();
        assert_eq!(cfg.zones[0].mode, 1);
        assert_eq!(cfg.zones[0].brightness_pct(), 80);
        assert!(cfg.anti_ghosting);
        assert_eq!(cfg.stage1_sleep_sec, 120);
        assert_eq!(cfg.stage2_sleep_sec, 180);
        assert_eq!(cfg.to_bytes(), raw);
    }

    #[test]
    fn macro_roundtrip() {
        let macros = vec![MacroItem {
            name: "M0".into(),
            actions: vec![
                MacroAction { delay_ms: 25, is_press: true, action_type: 0, hid_usage: 0x04 },
                MacroAction { delay_ms: 15, is_press: false, action_type: 0, hid_usage: 0x04 },
            ],
        }];
        let enc = encode_macros(&macros, 2048).unwrap();
        let dec = decode_macros(&enc);
        assert_eq!(dec, macros);
    }
}
