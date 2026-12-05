# Step A — Backup & Static Analysis

## 1. Backups Created
- Installed app (`255` files, `154.55 MB`): `C:\Program Files (x86)\ZEN65\` -> `backup/ZEN65/`
- Active user profile & settings (`gbaonr`): `C:\ZEN65DeviceProfile\` -> `backup/ZEN65DeviceProfile/`
  - `ModeConfig.bin`: active profile `gbaonr` (`C9DEE103D8B742F1B30E6EA38FDDB0A8.mode`, `622515` bytes)
  - `SettingConfig.config`: theme/language/close-mode settings

## 2. Device Identification (Wired USB)
- Device: **ZEN 65 RGB** (`USB\VID_36B0&PID_3025\19971217`, `REV_0109`)
- `VID`: `0x36B0`, `PID`: `0x3025`
- Interfaces:
  - `MI_00`: Standard HID Keyboard (`UP:0001_U:0006`)
  - `MI_01`: Vendor-defined Raw HID (`UP:FF60_U:0061`, Usage Page `0xFF60`, Usage `0x0061`) — primary config channel
  - `MI_02`: Mouse / System Control / Consumer / Keyboard (`COL01..COL04`)

## 3. Original App Architecture (`x86` 32-bit Qt5)
- Only `RgDeviceManage.dll` imports `hidapi.dll` (uses 7 of 18 exports: `hid_enumerate`, `hid_open_path`, `hid_close`, `hid_exit`, `hid_set_nonblocking`, `hid_write`, `hid_read_timeout`).
- `config/DeviceData/ZEN65/` contains `Config.json`, `DefaultData.json`, `default.mode` (encrypted via `RgCryptFile` in `RgCommon.dll`), plus plaintext `LightEffectData.json` and `LightEffectDataW.json`.
- `config/Language/lan_en.xml` maps all UI strings, keys, 21+ LED modes + custom + sound (`frequency`), macro stop modes, and Other settings (sleep/off-light times, debounce/key sensitivity, Win Lock, WIN/MAC, WASD swap, NKRO).

## 4. Wire Framing Found in `RgDeviceManage.dll` (`CHidMessage` / `RgHidDevice`)
- Packet length: `64` bytes (plus leading `0x00` Report ID = `65` bytes when `SetZeroReportId(true)`).
- Header & Checksum:
  - `[0]`: `0xAA`
  - `[1]`: command opcode
  - `[2..3]`: 16-bit LE offset (`offset_lo`, `offset_hi`)
  - `[4]`: payload chunk length (`<= 56` bytes)
  - `[5..6]`: 16-bit LE additive checksum `sum(packet[1..64]) & 0xFFFF` (computed with `[5]=[6]=0`)
  - `[7]`: `0x00`
  - `[8..63]`: payload chunk (`up to 56 bytes`)
- Known opcodes from `RgDeviceManage.dll` exports:
  - `0x10`: `HidWriteStart`
  - `0x11`: `HidWriteEnd`
  - `0x12`: `HidReadBasicInfo` (41 bytes) / `0x13`: `HidWriteBasicInfo`
  - `0x14`: `HidReadFunction` / `0x15`: `HidWriteFunction` (light/system settings)
  - `0x16..0x19`: `HidReadDefaultMatrix` (layers 0..3)
  - `0x1A, 0x1C, 0x1E, 0x20`: `HidReadKeyMatrix` (layers 0..3; 3 bytes/key)
  - `0x1B, 0x1D, 0x1F, 0x21`: `HidWriteKeyMatrix` (layers 0..3; 3 bytes/key)
  - `0x22`: `HidReadKeyColor` / `0x23`: `HidWriteKeyColor` (3 bytes/LED)
  - `0x2C`: `HidReadMacroInfo` / `0x2D`: `HidWriteMacroInfo`
  - `0x2E`: `HidSyncLightColor`
  - `0x30`: `HidRead24GPowerInfo`
  - `0x31`: `ResetDevice` (**DO NOT SEND** per safety rule #1)
  - `0x32`: `HidReadLedMatrix`
  - `0x37`: `HidReadEncoderKeyInfo`
  - `0x38`: `HidReadLogoLightMatrix`
  - `0x39`: `HidReadBorderLightMatrix`
