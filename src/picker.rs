//! Key picker for "Keys & Layers": every assignable key is drawn as a keycap on a visual layout
//! (full keyboard, media deck, function groups, a mouse, macro tiles) with a search filter that
//! lights up matches and dims/locks the rest.

use eframe::egui::{self, Color32, FontId, Pos2, Rect, Rounding, Stroke, Vec2};

use crate::fx::vgrad;
use crate::layout::{BASIC_KEYS, FUNCTION_KEYS, MEDIA_KEYS, MOUSE_KEYS};

const ACCENT: Color32 = Color32::from_rgb(255, 112, 40);
const TEXT: Color32 = Color32::from_rgb(232, 235, 243);
const MUTED: Color32 = Color32::from_rgb(130, 137, 156);

#[derive(Clone)]
pub struct PadKey {
    pub label: String,
    pub code: [u8; 3],
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub keywords: &'static str,
}

pub struct Section {
    pub title: &'static str,
    pub keys: Vec<PadKey>,
}

impl Section {
    fn size(&self) -> Vec2 {
        let w = self.keys.iter().map(|k| k.x + k.w).fold(0.0, f32::max);
        let h = self.keys.iter().map(|k| k.y + 1.0).fold(0.0, f32::max);
        Vec2::new(w, h)
    }
}

fn code_of(list: &[(&str, [u8; 3])], label: &str) -> [u8; 3] {
    list.iter().find(|(n, _)| *n == label).map(|(_, c)| *c).unwrap_or([0x10, 0, 0])
}

/// Extra words so search finds keys by their common names.
fn keywords(label: &str) -> &'static str {
    match label {
        "Esc" => "escape",
        "Bksp" => "backspace delete",
        "Del" => "delete",
        "Ins" => "insert",
        "PgUp" => "page up",
        "PgDn" => "page down",
        "Enter" => "return",
        "Caps" => "capslock caps lock",
        "`" => "grave tilde backtick",
        "-" => "minus dash hyphen",
        "=" => "equals plus",
        "[" | "]" => "bracket",
        "\\" => "backslash pipe",
        ";" => "semicolon colon",
        "'" => "quote apostrophe",
        "," => "comma",
        "." => "period dot",
        "/" => "slash question",
        "Up" | "Down" | "Left" | "Right" => "arrow",
        "LWin" | "RWin" => "windows super command meta gui",
        "LCtrl" | "RCtrl" => "control ctrl",
        "LAlt" | "RAlt" => "alt option",
        "LShift" | "RShift" => "shift",
        "PrtSc" => "print screen screenshot",
        "ScrLk" => "scroll lock",
        "Disabled" => "none disable off nothing",
        "Space" => "spacebar",
        "Play/Pause" => "media music play pause",
        "Stop" => "media music",
        "Prev Track" => "media music previous back",
        "Next Track" => "media music next skip forward",
        "Vol +" => "volume up louder",
        "Vol -" => "volume down quieter",
        "Mute" => "volume sound silent",
        "Bright +" | "Bright -" => "screen display brightness monitor",
        "Media" => "player music app",
        "Browser" => "web internet home",
        "Calc" => "calculator",
        "Search" => "find",
        "Mail" => "email",
        "BL TOG" => "backlight light led on off toggle",
        "BL MOD" => "backlight light led effect mode next",
        "BL VAI" => "backlight light led brightness up",
        "BL VAD" => "backlight light led brightness down",
        "BL SPI" => "backlight light led speed up faster",
        "BL SPD" => "backlight light led speed down slower",
        "BL HUI" => "backlight light led hue colour color",
        "BLE 1" | "BLE 2" | "BLE 3" => "bluetooth wireless connection",
        "2.4G" => "wireless dongle receiver connection",
        "USB" => "wired cable connection",
        "Batt" => "battery level power",
        "6K/NKRO" => "rollover nkro anti ghosting",
        "WIN Mode" => "windows os mode",
        "MAC Mode" => "macos apple os mode",
        "Win Lock" => "windows key lock gaming",
        "WASD Swap" => "arrows gaming",
        "FN 0" | "FN 1" | "FN 2" | "FN 3" => "layer function fn",
        _ => "",
    }
}

fn key(list: &[(&str, [u8; 3])], label: &str, display: &str, x: f32, y: f32, w: f32) -> PadKey {
    PadKey { label: display.to_owned(), code: code_of(list, label), x, y, w, keywords: keywords(label) }
}

/// Full TKL keyboard (ANSI) of basic keys.
pub fn keyboard() -> Vec<Section> {
    let b = BASIC_KEYS;
    let mut k = Vec::new();
    let row = |labels: &[&str], x0: f32, y: f32, k: &mut Vec<PadKey>| {
        for (i, l) in labels.iter().enumerate() {
            k.push(key(b, l, l, x0 + i as f32, y, 1.0));
        }
    };
    k.push(key(b, "Esc", "Esc", 0.0, 0.0, 1.0));
    row(&["F1", "F2", "F3", "F4"], 2.0, 0.0, &mut k);
    row(&["F5", "F6", "F7", "F8"], 6.5, 0.0, &mut k);
    row(&["F9", "F10", "F11", "F12"], 11.0, 0.0, &mut k);
    row(&["PrtSc", "ScrLk", "Pause"], 15.25, 0.0, &mut k);

    let y = 1.25;
    row(&["`", "1", "2", "3", "4", "5", "6", "7", "8", "9", "0", "-", "="], 0.0, y, &mut k);
    k.push(key(b, "Bksp", "Backspace", 13.0, y, 2.0));
    row(&["Ins", "Home", "PgUp"], 15.25, y, &mut k);

    let y = 2.25;
    k.push(key(b, "Tab", "Tab", 0.0, y, 1.5));
    row(&["Q", "W", "E", "R", "T", "Y", "U", "I", "O", "P", "[", "]"], 1.5, y, &mut k);
    k.push(key(b, "\\", "\\", 13.5, y, 1.5));
    row(&["Del", "End", "PgDn"], 15.25, y, &mut k);

    let y = 3.25;
    k.push(key(b, "Caps", "Caps", 0.0, y, 1.75));
    row(&["A", "S", "D", "F", "G", "H", "J", "K", "L", ";", "'"], 1.75, y, &mut k);
    k.push(key(b, "Enter", "Enter", 12.75, y, 2.25));

    let y = 4.25;
    k.push(key(b, "LShift", "Shift", 0.0, y, 2.25));
    row(&["Z", "X", "C", "V", "B", "N", "M", ",", ".", "/"], 2.25, y, &mut k);
    k.push(key(b, "RShift", "Shift", 12.25, y, 2.75));
    k.push(key(b, "Up", "↑", 16.25, y, 1.0));

    let y = 5.25;
    k.push(key(b, "LCtrl", "Ctrl", 0.0, y, 1.25));
    k.push(key(b, "LWin", "Win", 1.25, y, 1.25));
    k.push(key(b, "LAlt", "Alt", 2.5, y, 1.25));
    k.push(key(b, "Space", "Space", 3.75, y, 6.25));
    k.push(key(b, "RAlt", "Alt", 10.0, y, 1.25));
    k.push(key(b, "RWin", "Win", 11.25, y, 1.25));
    k.push(key(b, "Disabled", "None", 12.5, y, 1.25));
    k.push(key(b, "RCtrl", "Ctrl", 13.75, y, 1.25));
    k.push(key(b, "Left", "←", 15.25, y, 1.0));
    k.push(key(b, "Down", "↓", 16.25, y, 1.0));
    k.push(key(b, "Right", "→", 17.25, y, 1.0));
    vec![Section { title: "", keys: k }]
}

fn grid(list: &[(&str, [u8; 3])], items: &[(&str, &str)], cols: usize, w: f32) -> Vec<PadKey> {
    items
        .iter()
        .enumerate()
        .map(|(i, (l, d))| key(list, l, d, (i % cols) as f32 * w, (i / cols) as f32, w))
        .collect()
}

pub fn media() -> Vec<Section> {
    let m = MEDIA_KEYS;
    vec![
        Section { title: "Playback", keys: grid(m, &[("Prev Track", "⏮ Prev"), ("Play/Pause", "⏯ Play"), ("Next Track", "⏭ Next"), ("Stop", "⏹ Stop")], 4, 1.6) },
        Section { title: "Volume", keys: grid(m, &[("Mute", "🔇 Mute"), ("Vol -", "🔉 Vol −"), ("Vol +", "🔊 Vol +")], 3, 1.6) },
        Section { title: "Screen", keys: grid(m, &[("Bright -", "☀ Dim"), ("Bright +", "☀ Bright")], 2, 1.6) },
        Section { title: "Launch", keys: grid(m, &[("Media", "Player"), ("Browser", "Browser"), ("Mail", "Mail"), ("Calc", "Calc"), ("Search", "Search")], 5, 1.6) },
    ]
}

pub fn function() -> Vec<Section> {
    let f = FUNCTION_KEYS;
    vec![
        Section { title: "Layers", keys: grid(f, &[("FN 0", "FN 0"), ("FN 1", "FN 1"), ("FN 2", "FN 2"), ("FN 3", "FN 3")], 4, 1.4) },
        Section { title: "Connection", keys: grid(f, &[("BLE 1", "BT 1"), ("BLE 2", "BT 2"), ("BLE 3", "BT 3"), ("2.4G", "2.4G"), ("USB", "USB"), ("Batt", "Battery")], 3, 1.4) },
        Section { title: "Backlight", keys: grid(f, &[("BL TOG", "On / Off"), ("BL MOD", "Effect"), ("BL HUI", "Hue"), ("BL VAI", "Bright +"), ("BL VAD", "Bright −"), ("BL SPI", "Speed +"), ("BL SPD", "Speed −")], 4, 1.4) },
        Section { title: "System", keys: grid(f, &[("WIN Mode", "Windows"), ("MAC Mode", "macOS"), ("Win Lock", "Win Lock"), ("WASD Swap", "WASD ↔ ←↑"), ("6K/NKRO", "6K / NKRO")], 3, 1.4) },
    ]
}

pub fn macros(names: &[String]) -> Vec<Section> {
    let keys = names
        .iter()
        .enumerate()
        .map(|(i, n)| PadKey { label: n.clone(), code: [0x60, 0x00, i as u8], x: (i % 6) as f32 * 1.6, y: (i / 6) as f32, w: 1.6, keywords: "macro" })
        .collect();
    vec![Section { title: "Your macros", keys }]
}

pub fn matches(k: &PadKey, q: &str) -> bool {
    let q = q.trim().to_lowercase();
    if q.is_empty() {
        return true;
    }
    let label = k.label.to_lowercase();
    if label == q {
        return true;
    }
    let words = label
        .split(|c: char| !c.is_alphanumeric() && c != '+' && c != '.')
        .chain(k.keywords.split(' '))
        .filter(|w| !w.is_empty());
    for w in words {
        if w.starts_with(&q) {
            return true;
        }
    }
    q.chars().count() >= 3 && (label.contains(&q) || k.keywords.contains(&q))
}

pub fn count_matches(sections: &[Section], q: &str) -> usize {
    sections.iter().flat_map(|s| &s.keys).filter(|k| matches(k, q)).count()
}

/// Draw one picker keycap. `lit` = matches search; `current` = this is what the key does now.
fn cap(ui: &mut egui::Ui, rect: Rect, id: egui::Id, label: &str, lit: bool, current: bool, enabled: bool) -> egui::Response {
    let sense = if lit && enabled { egui::Sense::click() } else { egui::Sense::hover() };
    let resp = ui.interact(rect, id, sense);
    let ctx = ui.ctx().clone();
    let hov = ctx.animate_bool(id.with("h"), resp.hovered() && lit && enabled);
    let down = ctx.animate_bool_with_time(id.with("d"), resp.is_pointer_button_down_on(), 0.06);
    let vis = ctx.animate_bool_with_time(id.with("lit"), lit && enabled, 0.18);
    let alpha = 0.22 + 0.78 * vis;
    let p = ui.painter();

    let depth = 5.0 - 3.5 * down + hov * (1.0 - down);
    p.rect_filled(rect.translate(Vec2::new(0.0, 2.0)), Rounding::same(7.0), Color32::from_black_alpha((80.0 * alpha) as u8));
    if current {
        p.rect_filled(rect.expand(3.0), Rounding::same(9.0), ACCENT.gamma_multiply(0.25));
    }
    if hov > 0.01 {
        p.rect_filled(rect.expand(2.0 + 2.0 * hov), Rounding::same(9.0), ACCENT.gamma_multiply(0.18 * hov));
    }
    let skirt = Rect::from_min_max(rect.min + Vec2::new(0.0, 5.0 - depth), rect.max);
    p.rect_filled(skirt, Rounding::same(7.0), Color32::from_rgb(20, 22, 29).gamma_multiply(alpha));
    let base = if current { Color32::from_rgb(92, 52, 30) } else { Color32::from_rgb(42, 46, 60) };
    let face_col = base.lerp_to_gamma(Color32::from_rgb(60, 66, 86), hov * 0.8).gamma_multiply(alpha);
    let face = Rect::from_min_max(Pos2::new(rect.left() + 3.5, skirt.top() + 1.5), Pos2::new(rect.right() - 3.5, rect.bottom() - depth - 1.0));
    p.rect_filled(face, Rounding::same(6.0), face_col);
    vgrad(
        p,
        Rect::from_min_max(face.min + Vec2::new(5.0, 1.0), Pos2::new(face.max.x - 5.0, face.center().y)),
        Color32::from_white_alpha((10.0 * alpha) as u8),
        Color32::TRANSPARENT,
    );
    if current {
        p.rect_stroke(rect.expand(1.0), Rounding::same(8.0), Stroke::new(1.5_f32, ACCENT));
    }
    let size = if label.chars().count() <= 2 { 15.0 } else if label.chars().count() > 8 { 11.0 } else { 12.5 };
    let col = if current { Color32::WHITE } else { TEXT };
    p.text(face.center(), egui::Align2::CENTER_CENTER, label, FontId::proportional(size), col.gamma_multiply(alpha));
    if lit && enabled {
        resp.on_hover_cursor(egui::CursorIcon::PointingHand)
    } else {
        resp
    }
}

/// Render sections as keycap groups. Returns the code of a clicked key.
pub fn render(
    ui: &mut egui::Ui,
    salt: &str,
    sections: &[Section],
    query: &str,
    current: [u8; 3],
    enabled: &dyn Fn(&PadKey) -> bool,
) -> Option<[u8; 3]> {
    let mut picked = None;
    let total_w: f32 = ui.available_width();
    let single = sections.len() == 1;
    // Unit size: keyboard fills the width up to a cap; groups use a fixed comfortable size.
    let unit = if single {
        let s = sections[0].size();
        ((total_w - 8.0) / s.x).min(50.0)
    } else {
        46.0
    };
    let gap = 5.0;
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = Vec2::new(28.0, 18.0);
        for (si, sec) in sections.iter().enumerate() {
            let sz = sec.size() * unit;
            ui.vertical(|ui| {
                if !sec.title.is_empty() {
                    ui.label(egui::RichText::new(sec.title.to_uppercase()).size(11.0).color(MUTED));
                }
                // Centre the single keyboard section horizontally
                let pad_x = if single { ((total_w - sz.x) / 2.0).max(0.0) } else { 0.0 };
                let (area, _) = ui.allocate_exact_size(Vec2::new(sz.x + pad_x, sz.y), egui::Sense::hover());
                let origin = area.min + Vec2::new(pad_x, 0.0);
                for (ki, k) in sec.keys.iter().enumerate() {
                    let r = Rect::from_min_size(
                        origin + Vec2::new(k.x * unit + gap * 0.5, k.y * unit + gap * 0.5),
                        Vec2::new(k.w * unit - gap, unit - gap),
                    );
                    let id = egui::Id::new((salt, si, ki));
                    if cap(ui, r, id, &k.label, matches(k, query), k.code == current, enabled(k)).clicked() {
                        picked = Some(k.code);
                    }
                }
            });
        }
    });
    picked
}

/// A drawn mouse: left/right buttons, wheel (middle click) and two side buttons.
pub fn mouse(ui: &mut egui::Ui, query: &str, current: [u8; 3]) -> Option<[u8; 3]> {
    let mut picked = None;
    let w = 170.0;
    let h = 250.0;
    let (area, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), h + 20.0), egui::Sense::hover());
    let body = Rect::from_center_size(Pos2::new(area.center().x, area.top() + 10.0 + h / 2.0), Vec2::new(w, h));
    let p = ui.painter().clone();
    p.rect_filled(body.translate(Vec2::new(0.0, 6.0)), Rounding::same(85.0), Color32::from_black_alpha(90));
    p.rect(body, Rounding::same(85.0), Color32::from_rgb(30, 33, 44), Stroke::new(1.0_f32, Color32::from_white_alpha(25)));
    vgrad(&p, Rect::from_min_max(body.min + Vec2::new(40.0, 2.0), Pos2::new(body.max.x - 40.0, body.center().y)), Color32::from_white_alpha(10), Color32::TRANSPARENT);

    let split_y = body.top() + h * 0.42;
    let left = Rect::from_min_max(body.min + Vec2::new(6.0, 6.0), Pos2::new(body.center().x - 3.0, split_y));
    let right = Rect::from_min_max(Pos2::new(body.center().x + 3.0, body.top() + 6.0), Pos2::new(body.right() - 6.0, split_y));
    let wheel = Rect::from_center_size(Pos2::new(body.center().x, body.top() + h * 0.22), Vec2::new(20.0, 46.0));
    let back = Rect::from_min_size(Pos2::new(body.left() - 70.0, body.top() + h * 0.48), Vec2::new(64.0, 32.0));
    let fwd = Rect::from_min_size(Pos2::new(body.left() - 70.0, body.top() + h * 0.48 + 40.0), Vec2::new(64.0, 32.0));

    let parts = [
        ("Mouse L", "Left", left, Rounding { nw: 70.0, ne: 4.0, sw: 4.0, se: 4.0 }),
        ("Mouse R", "Right", right, Rounding { nw: 4.0, ne: 70.0, sw: 4.0, se: 4.0 }),
        ("Mouse Back", "Back", back, Rounding::same(8.0)),
        ("Mouse Fwd", "Forward", fwd, Rounding::same(8.0)),
        ("Mouse Mid", "Mid", wheel, Rounding::same(10.0)),
    ];
    for (i, (label, display, r, round)) in parts.iter().enumerate() {
        let pk = key(MOUSE_KEYS, label, display, 0.0, 0.0, 1.0);
        let pk = PadKey { keywords: "mouse click button", ..pk };
        let lit = matches(&pk, query) || pk.label.to_lowercase().contains(&query.trim().to_lowercase());
        let id = egui::Id::new(("mouse", i));
        let resp = ui.interact(*r, id, if lit { egui::Sense::click() } else { egui::Sense::hover() });
        let hov = ui.ctx().animate_bool(id, resp.hovered() && lit);
        let vis = ui.ctx().animate_bool_with_time(id.with("v"), lit, 0.18);
        let cur = pk.code == current;
        let fill = if cur { Color32::from_rgb(92, 52, 30) } else { Color32::from_rgb(44, 48, 63) };
        let fill = fill.lerp_to_gamma(Color32::from_rgb(66, 72, 94), hov).gamma_multiply(0.25 + 0.75 * vis);
        p.rect(*r, *round, fill, Stroke::new(if cur { 1.5_f32 } else { 1.0_f32 }, if cur { ACCENT } else { Color32::from_white_alpha(30) }));
        p.text(r.center(), egui::Align2::CENTER_CENTER, *display, FontId::proportional(if i == 4 { 9.5 } else { 12.5 }), TEXT.gamma_multiply(0.25 + 0.75 * vis));
        if resp.clicked() && lit {
            picked = Some(pk.code);
        }
    }
    picked
}
