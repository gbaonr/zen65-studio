# Wobkey Zen65 HID Protocol Specification

Captured and verified against `ZEN65Device.exe` (`RgDeviceManage.dll`) via `hidapi.dll` proxy on wired USB (`2026-12-06`).

## 1. USB / HID Device Identification

- **Device**: `ZEN 65 RGB`
- **VID**: `0x36B0`
- **PID**: `0x3025`
- **Release (`REV`)**: `0x0109`
- **Config Interface**: `MI_01` (`interface_number = 1`)
  - **Usage Page**: `0xFF60`
  - **Usage**: `0x0061`
  - Example Windows path: `\\?\hid#vid_36b0&pid_3025&mi_01#...#{4d1e55b2-f16f-11cf-88cb-001111000030}`

> Note: Always select the interface with `usage_page == 0xFF60 && usage == 0x0061`. Other interfaces (`MI_00`, `MI_02`) are standard keyboard, mouse, consumer, and system control endpoints.

---

## 2. Wire Framing & Checksum

All transactions use standard HID Interrupt OUT (`hid_write`) and Interrupt IN (`hid_read_timeout(..., 1000)`).

- **Write buffer (`65` bytes)**:
  - `buf[0] = 0x00` (Report ID `0`, `SetZeroReportId(true)`)
  - `buf[1..65]` = 64-byte protocol packet `pkt[0..64]`
- **Read buffer (`64` bytes)**:
  - `resp[0..64]` = 64-byte protocol packet (no Report ID prefix)

### 64-byte Packet Layout

| Offset | Size | Field | Description |
| --- | --- | --- | --- |
| `0` | 1 | `magic` | Always `0xAA` |
| `1` | 1 | `cmd` | Command opcode (see Section 3) |
| `2..3` | 2 | `offset` | `u16` LE byte offset within the target buffer |
| `4` | 1 | `len` | Payload length in bytes (`0..=56`) |
| `5..6` | 2 | `checksum` | `u16` LE: `sum(pkt[1..64]) & 0xFFFF` computed with `pkt[5]=0, pkt[6]=0` |
| `7` | 1 | `status` | `0x00` on request; `0x55` = ACK on valid response (`0x0F`/`0xFE` = error) |
| `8..63` | 56 | `payload` | Data bytes (`0..len` used; remainder `0x00`) |

### Multi-Packet Transaction Bracketing

Every block read or write is bracketed by:
1. Send `0x10` (`HidWriteStart`, `offset=0, len=0`) -> verify `resp[7] == 0x55`
2. Send one or more packets of `cmd` in `<= 56`-byte chunks (`offset` advances by `56`) -> verify each `resp[7] == 0x55`; for read commands, copy `resp[8..8+len]`
3. Send `0x11` (`HidWriteEnd`, `offset=0, len=0`) -> verify `resp[7] == 0x55`

---

## 3. Command Opcodes

| Opcode | Name | Direction | Size | Notes |
| --- | --- | --- | --- | --- |
| `0x10` | `WriteStart` | Control | 0 | Begin transaction |
| `0x11` | `WriteEnd` | Control | 0 | Commit/end transaction |
| `0x12` | `ReadBasicInfo` | Read | 41 | Device ID, FW version, capabilities |
| `0x13` | `WriteBasicInfo` | Write | 41 | **Do not write** unless matching known info |
| `0x14` | `ReadFunction` | Read | 64 | Lighting + Other system settings |
| `0x15` | `WriteFunction` | Write | 64 | Lighting + Other system settings |
| `0x16..0x19` | `ReadDefaultMatrix` | Read | 384 | Factory default key matrix for layers `0..3` |
| `0x1A, 0x1C, 0x1E, 0x20` | `ReadKeyMatrix` | Read | 384 | User key matrix for layers `0..3` (`0x1A + 2*layer`) |
| `0x1B, 0x1D, 0x1F, 0x21` | `WriteKeyMatrix` | Write | 384 | User key matrix for layers `0..3` (`0x1B + 2*layer`) |
| `0x22` | `ReadKeyColor` | Read | 204 / 384 | Per-key custom RGB (`3` bytes/LED) |
| `0x23` | `WriteKeyColor` | Write | 384 | Per-key custom RGB (`128 * 3` bytes) |
| `0x2C` | `ReadMacroInfo` | Read | 256*N | Macro storage block |
| `0x2D` | `WriteMacroInfo` | Write | <= 256*N | Macro storage block |
| `0x2E` | `SyncLightColor` | Write | <= 56 | Live audio/screen RGB sync frame |
| `0x30` | `Read24GPowerInfo` | Read | 8 | Battery / 2.4G status |
| `0x31` | `ResetDevice` | Write | 1 | **FORBIDDEN** (factory reset) |
| `0x32` | `ReadLedMatrix` | Read | 128 | Maps matrix slot `0..127` -> LED index `0..67` (`0xFF` = no LED) |
| `0x37` | `ReadEncoderKeyInfo` | Read | 3 | Encoder key info |
| `0x38` | `ReadLogoLightMatrix` | Read | var | Logo LED matrix |
| `0x39` | `ReadBorderLightMatrix` | Read | var | Border LED matrix |

---

## 4. `0x12` BasicInfo (41 bytes)

Observed live response (`gbaonr` Zen65 wired):
`aa bb b0 36 25 30 09 01 01 01 00 00 80 0c 01 15 c8 06 01 00 04 c8 06 05 00 00 04 c8 06 20 01 01 00 ...`
- `[0..1]`: `0xAA 0xBB` magic
- `[2..3]`: `VID` (`0x36B0` LE)
- `[4..5]`: `PID` (`0x3025` LE)
- `[6..7]`: `FW/REV` (`0x0109` LE)

---

## 5. `0x14` / `0x15` Function & Light & System Block (64 bytes)

| Byte(s) | Field | Values / Encoding |
| --- | --- | --- |
| `0..1` | Reserved | `0x00, 0x00` |
| `2..9` | **Zone 0 (Background Light)** | 8 bytes (see struct below) |
| `10..11` | Reserved | `0x00, 0x00` |
| `12..19` | **Zone 1 (Border Light)** | 8 bytes (same struct) |
| `20` | Reserved | `0x00` |
| `21..28` | **Zone 2 (Logo Light)** | 8 bytes (same struct) |
| `29` | `anti_ghosting` (NKRO) | `1` = ON (all keys), `0` = OFF |
| `30` | `mac_mode` (WIN/MAC) | `0` = WIN, `1` = MAC |
| `31` | `win_lock` | `0` = unlocked, `1` = Win Lock ON |
| `32` | `wasd_swap` (Arrow switch) | `0` = normal, `1` = swapped |
| `33` | `key_sensitivity` | `0` = High (fastest), `1..3` = Lower |
| `34..36` | `stage1_sleep_sec` | Observed `00 78 00` (`120`s = `2` min at `[35..36]` or `[34..35]`; `0x0078` at `[35]` = `120`s) |
| `37..39` | `stage2_sleep_sec` | Observed `00 b4 00` (`180`s = `3` min) |
| `40..63` | Reserved | `0x00` |

### 8-Byte Light Zone Struct (starts at `[2]`, `[12]`, `[21]`)

| Rel Offset | Field | Values |
| --- | --- | --- |
| `+0` | `led_mode` | `0x00..0x14` = `mode 1..mode 21`; `0xFD` = `mode 22` (Custom per-key); `0xFE` = `mode 23` (Sound/Frequency) |
| `+1` | `brightness` | `0..=200` (`0x00..0xC8`), e.g. `160` (`0xA0`) = `80%`, `40` (`0x28`) = `20%` |
| `+2` | `speed` | Inverted `1..=6` (`1` = Quick, `4` = default ~35%, `6` = Slow) |
| `+3` | `colorful` | `1` = Rainbow/Colorful ON, `0` = Solid RGB color |
| `+4` | `direction` | `0..=N` (mode-dependent direction) |
| `+5` | `r` | `0..=255` |
| `+6` | `g` | `0..=255` |
| `+7` | `b` | `0..=255` |

---

## 6. Key Matrix (`0x16..0x21`, 384 bytes per layer)

Each layer has `128` matrix slots (`16` columns x `8` rows), `3` bytes per slot (`slot * 3`):
- Layers: `0` = FN0 (`0x1A`/`0x1B`), `1` = FN1 (`0x1C`/`0x1D`), `2` = FN2 (`0x1E`/`0x1F`), `3` = FN3 (`0x20`/`0x21`)

### 3-Byte Keycode Format `[b0, b1, b2]`

| `b0` | Category | `b1` | `b2` | Examples |
| --- | --- | --- | --- | --- |
| `0x10` | Keyboard / Combo | Modifier bitmask (`0x01`=LCtrl, `0x02`=LShift, `0x04`=LAlt, `0x08`=LWin, `0x10`=RCtrl, `0x20`=RShift, `0x40`=RAlt, `0x80`=RWin) | USB HID Usage ID (`0x04`=A..`0x29`=Esc..`0x52`=Up; `0x00` for pure modifier) | `10 00 29` = Esc, `10 01 06` = Ctrl+C, `10 02 00` = LShift |
| `0x30` | Consumer / Media | Consumer Usage low byte | Consumer Usage high byte | `30 E9 00` = Vol+, `30 EA 00` = Vol-, `30 E2 00` = Mute, `30 CD 00` = Play/Pause, `30 83 01` = Media |
| `0x40` | Mouse | `0x00` | Button bitmask (`0x01`=Left, `0x02`=Right, `0x04`=Middle, `0x08`=Back, `0x10`=Forward) | `40 00 01` = Mouse Left |
| `0x50` | Keyboard Function | Function ID (`0x01`..`0x34`) | Sub-arg (`0x00` or `0x01`) | `50 01 00` = FN0, `50 02 00` = FN1, `50 09 00` = BL TOG, `50 0A 00` = BL MOD, `50 2A..2E 00` = BLE1/2/3/2.4G/USB, `50 31 00/01` = WIN/MAC |
| `0x60` | Macro | Stop mode (`0x00`=Normal, etc.) | Macro index (`0..N`) | `60 00 00` = Macro 0 |
| `0x00` / `0x10 00 00` | Disabled / Empty | `0x00` | `0x00` | Unassigned slot |

### Physical Zen65 Slot Map (from `0x16` + `0x32`)

- **Row 0**: `0`:Esc(led 0), `17..26`:1..0(led 1..10), `27`:-(led 11), `28`:=(led 12), `29`:Bksp(led 13), `30`:Del(led 14)
- **Row 1**: `32`:Tab(led 15), `33..42`:Q..P(led 16..25), `43`:[(led 26), `44`:](led 27), `45`:\\(led 28), `46`:End(led 29)
- **Row 2**: `48`:CapsLock LED(led 30, keycode on `83`), `49..57`:A..L(led 32..40), `58`:;(led 41), `59`:'(led 42), `61`:Enter(led 43), `62`:PgUp(led 44)
- **Row 3**: `64`:LShift(led 45), `66..75`:Z../(led 46..55), `77`:RShift(led 56), `78`:Up(led 57), `63`:PgDn(led 58)
- **Row 4**: `80`:LCtrl(led 59), `81`:LWin(led 60), `82`:LAlt(led 61), `85`:Space(led 62), `89`:Fn(led 63), `90`:RCtrl(led 64), `93`:Left(led 65), `94`:Down(led 66), `95`:Right(led 67)
- Note: Slot `83` holds the Caps Lock keycode (`10 00 39`), while LED `0x1E` (30) is at slot `48`.

---

## 7. Per-Key Custom RGB (`0x22` / `0x23`)

- `3` bytes per LED (`[R, G, B]`), indexed by `led_index = LedMatrix[slot]` (`0..67`).
- `WriteKeyColor` (`0x23`) writes `384` bytes (`128 * 3`) starting at offset `0`.
- Active when `led_mode == 0xFD` (`mode 22`).

---

## 8. Macro Storage (`0x2C` / `0x2D`)

Decoded from `RgDeviceManage::WriteDeviceMacroData` and `ParseMacroData` + live `0x2D` capture:
- `[0..1]`: `0xAA, 0x55` magic
- `[2..3]`: `u16` LE `total_bytes`
- `[4..5]`: `u16` LE `macro_count`
- `[6..7]`: `0x00, 0x00`
- `[8 .. 8 + 2*macro_count]`: `u16` LE `offset[i]` for each macro `i`
- At `offset[i]`:
  - `[0..1]`: `u16` LE `action_count`
  - `[2..3]`: `0x00, 0x00`
  - `action_count` x 4-byte actions `[delay_lo, delay_hi, flags, hid_usage]`:
    - `delay`: `u16` LE milliseconds
    - `flags`: `(is_press ? 0x80 : 0x00) | (action_type & 0x7F)` (`0x00` = keyboard)
    - `hid_usage`: USB HID keycode
