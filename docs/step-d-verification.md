# Step D — Hardware Verification & Restoration Report

Verified `2026-12-06` on wired **ZEN 65 RGB** (`VID 0x36B0`, `PID 0x3025`, `FW 0x0109`).

## 1. Automated & Hardware Read-Back Tests
- `cargo test`: **3/3 passed**, **0 warnings** (`checksum_matches_captured_write_start_and_read_basic`, `function_config_roundtrip`, `macro_roundtrip`).
- `cargo build --release`: succeeded cleanly (`target/release/zen65-studio.exe`).
- Live `--self-test` (5/5 passed):
  1. `Light` (`0x15` -> `0x14`): mode, brightness, speed, colorful, RGB write + readback verified.
  2. `Other` (`0x15` -> `0x14`): Win Lock, WASD swap, key sensitivity write + readback + restore verified.
  3. `Custom RGB` (`0x23` -> `0x22`): per-key RGB LED 0 write + readback + restore verified.
  4. `KeyMatrix FN3` (`0x21` -> `0x20`): Esc -> A remap + readback + restore verified.
  5. `Macro` (`0x2D` -> `0x2C`): 1-macro tap sequence write + readback + restore verified.
- GUI verification (`--snap-dir`): all 5 tabs (`Light`, `Keys & Layers`, `Macro`, `Other`, `Packet Log`) rendered and visually inspected via `egui::ViewportCommand::Screenshot`.

## 2. Restoration & Integrity Checks
- Restored keyboard from `backup/zen65-live-initial.json` (`--restore`), waited 1s, read back `backup/zen65-live-after.json` (`--probe`): **100% byte-for-byte match** (`Live backup exact match: True`).
- Original app directory `C:\Program Files (x86)\ZEN65\` was never modified; `hidapi.dll` SHA-256 matches backup (`2e246d33c584f65be1d183c82e126d6dcdb7fd5018da1c7c2b2193016828ce3c`).
- Restored `C:\ZEN65DeviceProfile\` from `backup/ZEN65DeviceProfile/`.

## 3. Requires Owner Physical / Visual Check
- Visually confirming LED effect animations, colors, and per-key custom RGB (`Mode 22`) on the physical keyboard.
- Physically pressing remapped keys, FN layers (`FN0–FN3`), macros, and `Other` toggles (Win Lock, WASD swap, MAC mode) to confirm OS input behavior.
- Wireless (`2.4G` / `BLE`) and audio reactive (`Frequency / Mode 23`) were intentionally left out of writes (wired-only safety rule).
