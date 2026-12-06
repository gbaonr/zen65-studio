# Zen65 Studio

Safe, fast, native Rust configurator for the **Wobkey Zen65** wired keyboard (`VID 0x36B0`, `PID 0x3025`, Usage Page `0xFF60`).

![Ember theme](docs/screenshots/ember-keys.png)

## Themes
Three built-in themes (Settings → Theme); your choice is remembered. Each restyles buttons, cards, keys, background and animation while the layout stays the same. Colour allocation per component: [docs/theme-colors.md](docs/theme-colors.md).

| Theme | Look | Background animation |
|---|---|---|
| **Ember** (default) | Midnight glass, warm orange | Starfield, click shockwave |
| **Moon Haze** | Frosted glass, moonlight | Fireflies, click scatters them |
| **Moss Light** | Paper and forest green (light) | Falling leaves, dewdrop on click |

## Features
- **Light**: 21 built-in LED modes + Mode 22 (Custom Per-Key RGB), brightness (`0–100%`), speed (`1–6`), colorful toggle, RGB color wheel/swatches.
- **Keys & Layers (`FN0–FN3`)**: interactive 65% keyboard layout, Keyboard/Combo/Media/Mouse/Function/Macro binding, per-key & per-layer reset to factory default.
- **Macro**: create/edit key press & release sequences with millisecond delays and write to device (`0x2D`).
- **Other**: Anti-ghosting (NKRO), WIN/MAC mode, Win Lock, WASD/Arrow swap, key sensitivity (`0–3`), sleep timers.
- **Live sync**: the app re-reads the keyboard every 250 ms, so Fn-combo lighting changes should appear in the app (read-only polling).
- **Backup & Restore**: read live keyboard state, save/restore JSON backups, and revert to session-start snapshot.
- **Safety**: strict opcode allowlist — never sends factory reset (`0x31`), `WriteBasicInfo` (`0x13`), or any bootloader/firmware commands.

## Download
Pre-built Windows exe: see [Releases](../../releases). Plug the keyboard in with the USB cable (wireless modes can't be configured).

## Build & Run
```powershell
cargo test
cargo build --release
.\target\release\zen65-studio.exe
```

CLI read-only probe & backup:
```powershell
.\target\release\zen65-studio.exe --probe --backup .\backup\zen65-live.json
```

Protocol details: [docs/protocol.md](docs/protocol.md).
