#[derive(Debug, Clone, Copy)]
pub struct KeyDef {
    /// Keycode matrix slot (0..127)
    pub slot: usize,
    /// Slot in LedMatrix (same as `slot` except CapsLock: LED is at slot 48, keycode at 83)
    pub led_slot: usize,
    pub label: &'static str,
    pub row: usize,
    pub x: f32,
    pub w: f32,
}

/// Physical ANSI 65% Zen65 key layout (67 keys).
/// Coordinates are in keycap units (`1u` = standard key width). Total width = 16.0u.
pub const ZEN65_KEYS: &[KeyDef] = &[
    // Row 0 (15 keys)
    KeyDef { slot: 0, led_slot: 0, label: "Esc", row: 0, x: 0.0, w: 1.0 },
    KeyDef { slot: 17, led_slot: 17, label: "1", row: 0, x: 1.0, w: 1.0 },
    KeyDef { slot: 18, led_slot: 18, label: "2", row: 0, x: 2.0, w: 1.0 },
    KeyDef { slot: 19, led_slot: 19, label: "3", row: 0, x: 3.0, w: 1.0 },
    KeyDef { slot: 20, led_slot: 20, label: "4", row: 0, x: 4.0, w: 1.0 },
    KeyDef { slot: 21, led_slot: 21, label: "5", row: 0, x: 5.0, w: 1.0 },
    KeyDef { slot: 22, led_slot: 22, label: "6", row: 0, x: 6.0, w: 1.0 },
    KeyDef { slot: 23, led_slot: 23, label: "7", row: 0, x: 7.0, w: 1.0 },
    KeyDef { slot: 24, led_slot: 24, label: "8", row: 0, x: 8.0, w: 1.0 },
    KeyDef { slot: 25, led_slot: 25, label: "9", row: 0, x: 9.0, w: 1.0 },
    KeyDef { slot: 26, led_slot: 26, label: "0", row: 0, x: 10.0, w: 1.0 },
    KeyDef { slot: 27, led_slot: 27, label: "-", row: 0, x: 11.0, w: 1.0 },
    KeyDef { slot: 28, led_slot: 28, label: "=", row: 0, x: 12.0, w: 1.0 },
    KeyDef { slot: 29, led_slot: 29, label: "Bksp", row: 0, x: 13.0, w: 2.0 },
    KeyDef { slot: 30, led_slot: 30, label: "Del", row: 0, x: 15.0, w: 1.0 },

    // Row 1 (15 keys)
    KeyDef { slot: 32, led_slot: 32, label: "Tab", row: 1, x: 0.0, w: 1.5 },
    KeyDef { slot: 33, led_slot: 33, label: "Q", row: 1, x: 1.5, w: 1.0 },
    KeyDef { slot: 34, led_slot: 34, label: "W", row: 1, x: 2.5, w: 1.0 },
    KeyDef { slot: 35, led_slot: 35, label: "E", row: 1, x: 3.5, w: 1.0 },
    KeyDef { slot: 36, led_slot: 36, label: "R", row: 1, x: 4.5, w: 1.0 },
    KeyDef { slot: 37, led_slot: 37, label: "T", row: 1, x: 5.5, w: 1.0 },
    KeyDef { slot: 38, led_slot: 38, label: "Y", row: 1, x: 6.5, w: 1.0 },
    KeyDef { slot: 39, led_slot: 39, label: "U", row: 1, x: 7.5, w: 1.0 },
    KeyDef { slot: 40, led_slot: 40, label: "I", row: 1, x: 8.5, w: 1.0 },
    KeyDef { slot: 41, led_slot: 41, label: "O", row: 1, x: 9.5, w: 1.0 },
    KeyDef { slot: 42, led_slot: 42, label: "P", row: 1, x: 10.5, w: 1.0 },
    KeyDef { slot: 43, led_slot: 43, label: "[", row: 1, x: 11.5, w: 1.0 },
    KeyDef { slot: 44, led_slot: 44, label: "]", row: 1, x: 12.5, w: 1.0 },
    KeyDef { slot: 45, led_slot: 45, label: "\\", row: 1, x: 13.5, w: 1.5 },
    KeyDef { slot: 46, led_slot: 46, label: "End", row: 1, x: 15.0, w: 1.0 },

    // Row 2 (14 keys)
    KeyDef { slot: 83, led_slot: 48, label: "Caps", row: 2, x: 0.0, w: 1.75 },
    KeyDef { slot: 49, led_slot: 49, label: "A", row: 2, x: 1.75, w: 1.0 },
    KeyDef { slot: 50, led_slot: 50, label: "S", row: 2, x: 2.75, w: 1.0 },
    KeyDef { slot: 51, led_slot: 51, label: "D", row: 2, x: 3.75, w: 1.0 },
    KeyDef { slot: 52, led_slot: 52, label: "F", row: 2, x: 4.75, w: 1.0 },
    KeyDef { slot: 53, led_slot: 53, label: "G", row: 2, x: 5.75, w: 1.0 },
    KeyDef { slot: 54, led_slot: 54, label: "H", row: 2, x: 6.75, w: 1.0 },
    KeyDef { slot: 55, led_slot: 55, label: "J", row: 2, x: 7.75, w: 1.0 },
    KeyDef { slot: 56, led_slot: 56, label: "K", row: 2, x: 8.75, w: 1.0 },
    KeyDef { slot: 57, led_slot: 57, label: "L", row: 2, x: 9.75, w: 1.0 },
    KeyDef { slot: 58, led_slot: 58, label: ";", row: 2, x: 10.75, w: 1.0 },
    KeyDef { slot: 59, led_slot: 59, label: "'", row: 2, x: 11.75, w: 1.0 },
    KeyDef { slot: 61, led_slot: 61, label: "Enter", row: 2, x: 12.75, w: 2.25 },
    KeyDef { slot: 62, led_slot: 62, label: "PgUp", row: 2, x: 15.0, w: 1.0 },

    // Row 3 (14 keys)
    KeyDef { slot: 64, led_slot: 64, label: "LShift", row: 3, x: 0.0, w: 2.25 },
    KeyDef { slot: 66, led_slot: 66, label: "Z", row: 3, x: 2.25, w: 1.0 },
    KeyDef { slot: 67, led_slot: 67, label: "X", row: 3, x: 3.25, w: 1.0 },
    KeyDef { slot: 68, led_slot: 68, label: "C", row: 3, x: 4.25, w: 1.0 },
    KeyDef { slot: 69, led_slot: 69, label: "V", row: 3, x: 5.25, w: 1.0 },
    KeyDef { slot: 70, led_slot: 70, label: "B", row: 3, x: 6.25, w: 1.0 },
    KeyDef { slot: 71, led_slot: 71, label: "N", row: 3, x: 7.25, w: 1.0 },
    KeyDef { slot: 72, led_slot: 72, label: "M", row: 3, x: 8.25, w: 1.0 },
    KeyDef { slot: 73, led_slot: 73, label: ",", row: 3, x: 9.25, w: 1.0 },
    KeyDef { slot: 74, led_slot: 74, label: ".", row: 3, x: 10.25, w: 1.0 },
    KeyDef { slot: 75, led_slot: 75, label: "/", row: 3, x: 11.25, w: 1.0 },
    KeyDef { slot: 77, led_slot: 77, label: "RShift", row: 3, x: 12.25, w: 1.75 },
    KeyDef { slot: 78, led_slot: 78, label: "Up", row: 3, x: 14.0, w: 1.0 },
    KeyDef { slot: 63, led_slot: 63, label: "PgDn", row: 3, x: 15.0, w: 1.0 },

    // Row 4 (9 keys; 0.5u blocker between RCtrl and Left arrow)
    KeyDef { slot: 80, led_slot: 80, label: "LCtrl", row: 4, x: 0.0, w: 1.25 },
    KeyDef { slot: 81, led_slot: 81, label: "LWin", row: 4, x: 1.25, w: 1.25 },
    KeyDef { slot: 82, led_slot: 82, label: "LAlt", row: 4, x: 2.5, w: 1.25 },
    KeyDef { slot: 85, led_slot: 85, label: "Space", row: 4, x: 3.75, w: 6.25 },
    KeyDef { slot: 89, led_slot: 89, label: "Fn", row: 4, x: 10.0, w: 1.25 },
    KeyDef { slot: 90, led_slot: 90, label: "RCtrl", row: 4, x: 11.25, w: 1.25 },
    KeyDef { slot: 93, led_slot: 93, label: "Left", row: 4, x: 13.0, w: 1.0 },
    KeyDef { slot: 94, led_slot: 94, label: "Down", row: 4, x: 14.0, w: 1.0 },
    KeyDef { slot: 95, led_slot: 95, label: "Right", row: 4, x: 15.0, w: 1.0 },
];

/// Names from the original app's Chinese language file (lan_cn.xml light_mode_0..20), translated.
pub const LED_MODES: &[(u8, &str)] = &[
    (0, "Off"),
    (1, "Flowing Colors"),
    (2, "Kaleidoscope"),
    (3, "Breathing"),
    (4, "Static"),
    (5, "Snow Trail"),
    (6, "Ripple"),
    (7, "Spin"),
    (8, "Meteor"),
    (9, "Dragon Leap"),
    (10, "Fountain"),
    (11, "Wingspan"),
    (12, "Blossom"),
    (13, "Raindrops"),
    (14, "Hair Trigger"),
    (15, "Sweep"),
    (16, "Pulse"),
    (17, "Twin Dragons"),
    (18, "Crossroads"),
    (19, "Twin Springs"),
    (20, "Dragonfly"),
    (0xFD, "Custom (per key)"),
];

pub const BASIC_KEYS: &[(&str, [u8; 3])] = &[
    ("A", [0x10, 0x00, 0x04]), ("B", [0x10, 0x00, 0x05]), ("C", [0x10, 0x00, 0x06]),
    ("D", [0x10, 0x00, 0x07]), ("E", [0x10, 0x00, 0x08]), ("F", [0x10, 0x00, 0x09]),
    ("G", [0x10, 0x00, 0x0A]), ("H", [0x10, 0x00, 0x0B]), ("I", [0x10, 0x00, 0x0C]),
    ("J", [0x10, 0x00, 0x0D]), ("K", [0x10, 0x00, 0x0E]), ("L", [0x10, 0x00, 0x0F]),
    ("M", [0x10, 0x00, 0x10]), ("N", [0x10, 0x00, 0x11]), ("O", [0x10, 0x00, 0x12]),
    ("P", [0x10, 0x00, 0x13]), ("Q", [0x10, 0x00, 0x14]), ("R", [0x10, 0x00, 0x15]),
    ("S", [0x10, 0x00, 0x16]), ("T", [0x10, 0x00, 0x17]), ("U", [0x10, 0x00, 0x18]),
    ("V", [0x10, 0x00, 0x19]), ("W", [0x10, 0x00, 0x1A]), ("X", [0x10, 0x00, 0x1B]),
    ("Y", [0x10, 0x00, 0x1C]), ("Z", [0x10, 0x00, 0x1D]),
    ("1", [0x10, 0x00, 0x1E]), ("2", [0x10, 0x00, 0x1F]), ("3", [0x10, 0x00, 0x20]),
    ("4", [0x10, 0x00, 0x21]), ("5", [0x10, 0x00, 0x22]), ("6", [0x10, 0x00, 0x23]),
    ("7", [0x10, 0x00, 0x24]), ("8", [0x10, 0x00, 0x25]), ("9", [0x10, 0x00, 0x26]),
    ("0", [0x10, 0x00, 0x27]),
    ("Enter", [0x10, 0x00, 0x28]), ("Esc", [0x10, 0x00, 0x29]), ("Bksp", [0x10, 0x00, 0x2A]),
    ("Tab", [0x10, 0x00, 0x2B]), ("Space", [0x10, 0x00, 0x2C]),
    ("-", [0x10, 0x00, 0x2D]), ("=", [0x10, 0x00, 0x2E]), ("[", [0x10, 0x00, 0x2F]),
    ("]", [0x10, 0x00, 0x30]), ("\\", [0x10, 0x00, 0x31]), (";", [0x10, 0x00, 0x33]),
    ("'", [0x10, 0x00, 0x34]), ("`", [0x10, 0x00, 0x35]), (",", [0x10, 0x00, 0x36]),
    (".", [0x10, 0x00, 0x37]), ("/", [0x10, 0x00, 0x38]), ("Caps", [0x10, 0x00, 0x39]),
    ("F1", [0x10, 0x00, 0x3A]), ("F2", [0x10, 0x00, 0x3B]), ("F3", [0x10, 0x00, 0x3C]),
    ("F4", [0x10, 0x00, 0x3D]), ("F5", [0x10, 0x00, 0x3E]), ("F6", [0x10, 0x00, 0x3F]),
    ("F7", [0x10, 0x00, 0x40]), ("F8", [0x10, 0x00, 0x41]), ("F9", [0x10, 0x00, 0x42]),
    ("F10", [0x10, 0x00, 0x43]), ("F11", [0x10, 0x00, 0x44]), ("F12", [0x10, 0x00, 0x45]),
    ("PrtSc", [0x10, 0x00, 0x46]), ("ScrLk", [0x10, 0x00, 0x47]), ("Pause", [0x10, 0x00, 0x48]),
    ("Ins", [0x10, 0x00, 0x49]), ("Home", [0x10, 0x00, 0x4A]), ("PgUp", [0x10, 0x00, 0x4B]),
    ("Del", [0x10, 0x00, 0x4C]), ("End", [0x10, 0x00, 0x4D]), ("PgDn", [0x10, 0x00, 0x4E]),
    ("Right", [0x10, 0x00, 0x4F]), ("Left", [0x10, 0x00, 0x50]),
    ("Down", [0x10, 0x00, 0x51]), ("Up", [0x10, 0x00, 0x52]),
    ("LCtrl", [0x10, 0x01, 0x00]), ("LShift", [0x10, 0x02, 0x00]),
    ("LAlt", [0x10, 0x04, 0x00]), ("LWin", [0x10, 0x08, 0x00]),
    ("RCtrl", [0x10, 0x10, 0x00]), ("RShift", [0x10, 0x20, 0x00]),
    ("RAlt", [0x10, 0x40, 0x00]), ("RWin", [0x10, 0x80, 0x00]),
    ("Disabled", [0x10, 0x00, 0x00]),
];

pub const MEDIA_KEYS: &[(&str, [u8; 3])] = &[
    ("Media", [0x30, 0x83, 0x01]),
    ("Play/Pause", [0x30, 0xCD, 0x00]),
    ("Stop", [0x30, 0xB7, 0x00]),
    ("Prev Track", [0x30, 0xB6, 0x00]),
    ("Next Track", [0x30, 0xB5, 0x00]),
    ("Vol +", [0x30, 0xE9, 0x00]),
    ("Vol -", [0x30, 0xEA, 0x00]),
    ("Mute", [0x30, 0xE2, 0x00]),
    ("Bright +", [0x30, 0x6F, 0x00]),
    ("Bright -", [0x30, 0x70, 0x00]),
    ("Calc", [0x30, 0x92, 0x01]),
    ("Mail", [0x30, 0x8A, 0x01]),
    ("Browser", [0x30, 0x23, 0x02]),
    ("Search", [0x30, 0x21, 0x02]),
];

pub const MOUSE_KEYS: &[(&str, [u8; 3])] = &[
    ("Mouse L", [0x40, 0x00, 0x01]),
    ("Mouse R", [0x40, 0x00, 0x02]),
    ("Mouse Mid", [0x40, 0x00, 0x04]),
    ("Mouse Back", [0x40, 0x00, 0x08]),
    ("Mouse Fwd", [0x40, 0x00, 0x10]),
];

pub const FUNCTION_KEYS: &[(&str, [u8; 3])] = &[
    ("FN 0", [0x50, 0x01, 0x00]),
    ("FN 1", [0x50, 0x02, 0x00]),
    ("FN 2", [0x50, 0x03, 0x00]),
    ("FN 3", [0x50, 0x04, 0x00]),
    // Meanings per the official Zen 65 manual (wiki.wobkey.com) and tested by the owner:
    // Fn+Del on/off, Fn+\ mode, Fn+Enter colour, Fn+Up/Down brightness, Fn+Right/Left speed.
    ("LED On/Off", [0x50, 0x09, 0x00]),
    ("LED Mode", [0x50, 0x0A, 0x00]),
    ("LED Color", [0x50, 0x0D, 0x00]),
    ("LED Bri +", [0x50, 0x0E, 0x00]),
    ("LED Bri -", [0x50, 0x0F, 0x00]),
    ("LED Spd +", [0x50, 0x10, 0x00]),
    ("LED Spd -", [0x50, 0x11, 0x00]),
    ("BLE 1", [0x50, 0x2A, 0x00]),
    ("BLE 2", [0x50, 0x2B, 0x00]),
    ("BLE 3", [0x50, 0x2C, 0x00]),
    ("2.4G", [0x50, 0x2D, 0x00]),
    ("USB", [0x50, 0x2E, 0x00]),
    ("Batt", [0x50, 0x2F, 0x00]),
    ("6K/NKRO", [0x50, 0x30, 0x00]),
    ("WIN Mode", [0x50, 0x31, 0x00]),
    ("MAC Mode", [0x50, 0x31, 0x01]),
    ("Win Lock", [0x50, 0x32, 0x00]),
    ("WASD Swap", [0x50, 0x34, 0x00]),
];

pub fn format_keycode(code: [u8; 3]) -> String {
    if code == [0x00, 0x00, 0x00] || code == [0x10, 0x00, 0x00] {
        return "—".to_string();
    }
    for (name, c) in BASIC_KEYS
        .iter()
        .chain(MEDIA_KEYS.iter())
        .chain(MOUSE_KEYS.iter())
        .chain(FUNCTION_KEYS.iter())
    {
        if *c == code {
            return (*name).to_string();
        }
    }
    if code[0] == 0x10 && code[1] != 0 && code[2] != 0 {
        let mut parts = Vec::new();
        if code[1] & 0x01 != 0 { parts.push("C"); }
        if code[1] & 0x02 != 0 { parts.push("S"); }
        if code[1] & 0x04 != 0 { parts.push("A"); }
        if code[1] & 0x08 != 0 { parts.push("W"); }
        if code[1] & 0x10 != 0 { parts.push("RC"); }
        if code[1] & 0x20 != 0 { parts.push("RS"); }
        if code[1] & 0x40 != 0 { parts.push("RA"); }
        if code[1] & 0x80 != 0 { parts.push("RW"); }
        let base = BASIC_KEYS
            .iter()
            .find(|(_, c)| c[0] == 0x10 && c[1] == 0 && c[2] == code[2])
            .map(|(n, _)| *n)
            .unwrap_or("?");
        return format!("{}+{}", parts.join("+"), base);
    }
    if code[0] == 0x60 {
        return format!("M{}", code[2]);
    }
    format!("{:02X}{:02X}{:02X}", code[0], code[1], code[2])
}

/// Plain-English meaning of a key, for tooltips (Fn guide). None = the name already says it.
pub fn describe(name: &str) -> Option<&'static str> {
    Some(match name {
        "FN 0" | "FN 1" | "FN 2" | "FN 3" => "Hold to use this layer",
        "LED On/Off" => "Turn all key lights on / off",
        "LED Mode" => "Next lighting effect",
        "LED Color" => "Next backlight colour",
        "LED Bri +" => "Lights brighter",
        "LED Bri -" => "Lights dimmer",
        "LED Spd +" => "Lighting effect faster",
        "LED Spd -" => "Lighting effect slower",
        "BLE 1" => "Bluetooth device 1: tap to switch, hold to pair (\"Zen 65 RGB-1\")",
        "BLE 2" => "Bluetooth device 2: tap to switch, hold to pair (\"Zen 65 RGB-2\")",
        "BLE 3" => "Bluetooth device 3: tap to switch, hold to pair (\"Zen 65 RGB-3\")",
        "2.4G" => "2.4 GHz wireless with the USB receiver",
        "USB" => "Wired USB mode",
        "Batt" => "Hold: keys 1–0 light up to show the battery level",
        "6K/NKRO" => "Switch between 6-key and full N-key rollover",
        "WIN Mode" => "Hold 3 s: Windows layout",
        "MAC Mode" => "Hold 3 s: macOS layout",
        "Win Lock" => "Lock / unlock the Windows key (handy in games)",
        "WASD Swap" => "Swap WASD with the arrow keys (press again to undo)",
        "Play/Pause" => "Play / pause music or video",
        "Prev Track" => "Previous track",
        "Next Track" => "Next track",
        "Stop" => "Stop playback",
        "Vol +" => "Volume up",
        "Vol -" => "Volume down",
        "Mute" => "Mute / unmute sound",
        "Bright +" => "Screen brighter",
        "Bright -" => "Screen dimmer",
        "Media" => "Open the media player",
        "Calc" => "Open Calculator",
        "Mail" => "Open the mail app",
        "Browser" => "Open the web browser",
        "Search" => "Open search",
        _ => return None,
    })
}
