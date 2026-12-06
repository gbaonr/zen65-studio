//! Key picker for "Keys & Layers": every assignable key is drawn as a keycap on a visual layout
//! (full keyboard, media deck, function groups, a mouse, macro tiles) with a search filter that
//! lights up matches and dims/locks the rest.

use eframe::egui::{self, Color32, FontId, Pos2, Rect, Rounding, Stroke, Vec2};

use crate::fx::vgrad;
use crate::theme::t;
use crate::layout::{BASIC_KEYS, FUNCTION_KEYS, MEDIA_KEYS, MOUSE_KEYS};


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
        "LED On/Off" => "backlight light led on off toggle",
        "LED Mode" => "backlight light led effect mode next",
        "LED Color" => "backlight light led colour color hue next",
        "LED Bri +" => "backlight light led brightness up brighter",
        "LED Bri -" => "backlight light led brightness down dimmer",
        "LED Spd +" => "backlight light led speed up faster",
        "LED Spd -" => "backlight light led speed down slower",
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
        Section { title: "Playback", keys: grid(m, &[("Prev Track", "⏮ Prev"), ("Play/Pause", "▶ Play"), ("Next Track", "⏭ Next"), ("Stop", "⏹ Stop")], 4, 1.6) },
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
        Section { title: "Backlight", keys: grid(f, &[("LED On/Off", "On / Off"), ("LED Mode", "Effect"), ("LED Color", "Colour"), ("LED Bri +", "Bright +"), ("LED Bri -", "Bright −"), ("LED Spd +", "Speed +"), ("LED Spd -", "Speed −")], 4, 1.4) },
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
fn mix_text(hov: f32) -> Color32 {
    t().text.lerp_to_gamma(t().btn_text_hover, hov)
}

fn cap(ui: &mut egui::Ui, rect: Rect, id: egui::Id, label: &str, lit: bool, current: bool, enabled: bool) -> egui::Response {
    let sense = if lit && enabled { egui::Sense::click() } else { egui::Sense::hover() };
    let resp = ui.interact(rect, id, sense);
    let ctx = ui.ctx().clone();
    let hov = ctx.animate_bool(id.with("h"), resp.hovered() && lit && enabled);
    let down = ctx.animate_bool_with_time(id.with("d"), resp.is_pointer_button_down_on(), 0.06);
    let vis = ctx.animate_bool_with_time(id.with("lit"), lit && enabled, 0.18);
    let alpha = 0.22 + 0.78 * vis;
    let p = ui.painter();

    if t().mist {
        // Small frosted-glass cap; the current one gets a cream rim and a soft moonlight glow
        let r = rect.shrink(1.0).translate(Vec2::new(0.0, 1.0 * down - 1.0 * hov * (1.0 - down)));
        let round = Rounding::same(8.0);
        if current {
            p.add(egui::epaint::Shadow { offset: Vec2::ZERO, blur: 14.0, spread: 0.0, color: t().accent.gamma_multiply(0.22 * alpha) }.as_shape(r, round));
        }
        let fill = if current { t().pick_face_cur } else { t().pick_face.lerp_to_gamma(t().pick_face_hover, hov) };
        crate::fx::rounded_vgrad(p, r, round, fill.gamma_multiply(alpha), fill.lerp_to_gamma(t().key_side, 0.5).gamma_multiply(alpha));
        p.line_segment([r.left_top() + Vec2::new(8.0, 1.0), r.right_top() + Vec2::new(-8.0, 1.0)], Stroke::new(1.0_f32, Color32::from_white_alpha(((30.0 + 30.0 * hov) * alpha) as u8)));
        let rim = if current { t().act_border } else { Color32::from_white_alpha((18.0 + 26.0 * hov) as u8) };
        p.rect_stroke(r, round, Stroke::new(1.0_f32, rim.gamma_multiply(alpha)));
        let size = if label.chars().count() <= 2 { 15.0 } else if label.chars().count() > 8 { 11.0 } else { 12.5 };
        let col = if current { t().act_text } else { mix_text(hov) };
        crate::fx::fit_text(p, r.center(), egui::Align2::CENTER_CENTER, label, r.width() - 8.0, size, 8.0, col.gamma_multiply(alpha));
        return if lit && enabled { resp.on_hover_cursor(egui::CursorIcon::PointingHand) } else { resp };
    }
    let depth = 5.0 - 3.5 * down + hov * (1.0 - down);
    p.rect_filled(rect.translate(Vec2::new(0.0, 2.0)), Rounding::same(7.0), Color32::from_black_alpha((80.0 * alpha) as u8));
    if current {
        p.rect_filled(rect.expand(3.0), Rounding::same(9.0), t().accent.gamma_multiply(0.25));
    }
    if hov > 0.01 {
        p.rect_filled(rect.expand(2.0 + 2.0 * hov), Rounding::same(9.0), t().accent.gamma_multiply(0.18 * hov));
    }
    let skirt = Rect::from_min_max(rect.min + Vec2::new(0.0, 5.0 - depth), rect.max);
    p.rect_filled(skirt, Rounding::same(7.0), t().key_side.gamma_multiply(alpha));
    let base = if current { t().pick_face_cur } else { t().pick_face };
    let face_col = base.lerp_to_gamma(t().pick_face_hover, hov * 0.8).gamma_multiply(alpha);
    let face = Rect::from_min_max(Pos2::new(rect.left() + 3.5, skirt.top() + 1.5), Pos2::new(rect.right() - 3.5, rect.bottom() - depth - 1.0));
    p.rect_filled(face, Rounding::same(6.0), face_col);
    vgrad(
        p,
        Rect::from_min_max(face.min + Vec2::new(5.0, 1.0), Pos2::new(face.max.x - 5.0, face.center().y)),
        Color32::from_white_alpha((10.0 * alpha) as u8),
        Color32::TRANSPARENT,
    );
    if current {
        p.rect_stroke(rect.expand(1.0), Rounding::same(8.0), Stroke::new(1.5_f32, t().accent));
    }
    let size = if label.chars().count() <= 2 { 15.0 } else if label.chars().count() > 8 { 11.0 } else { 12.5 };
    let col = if current { t().act_text } else { t().text };
    crate::fx::fit_text(p, face.center(), egui::Align2::CENTER_CENTER, label, face.width() - 8.0, size, 8.0, col.gamma_multiply(alpha));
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
    let mut row_w = 0.0;
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = Vec2::new(28.0, 18.0);
        for (si, sec) in sections.iter().enumerate() {
            let sz = sec.size() * unit;
            // horizontal_wrapped can't know a group's width before laying it out: break the row ourselves
            if row_w > 0.0 && row_w + sz.x > total_w {
                ui.end_row();
                row_w = 0.0;
            }
            row_w += sz.x + 28.0;
            ui.vertical(|ui| {
                if !sec.title.is_empty() {
                    ui.label(egui::RichText::new(sec.title.to_uppercase()).size(11.0).color(t().muted));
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

/// Clip a convex polygon to an axis-aligned rect (Sutherland–Hodgman).
fn clip(poly: &[Pos2], r: Rect) -> Vec<Pos2> {
    let mut out = poly.to_vec();
    let edges: [(Box<dyn Fn(Pos2) -> bool>, Box<dyn Fn(Pos2, Pos2) -> Pos2>); 4] = [
        (Box::new(move |p| p.x >= r.left()), Box::new(move |a, b| a + (b - a) * ((r.left() - a.x) / (b.x - a.x)))),
        (Box::new(move |p| p.x <= r.right()), Box::new(move |a, b| a + (b - a) * ((r.right() - a.x) / (b.x - a.x)))),
        (Box::new(move |p| p.y >= r.top()), Box::new(move |a, b| a + (b - a) * ((r.top() - a.y) / (b.y - a.y)))),
        (Box::new(move |p| p.y <= r.bottom()), Box::new(move |a, b| a + (b - a) * ((r.bottom() - a.y) / (b.y - a.y)))),
    ];
    for (inside, cut) in edges.iter() {
        let input = std::mem::take(&mut out);
        for i in 0..input.len() {
            let (a, b) = (input[i], input[(i + 1) % input.len()]);
            match (inside(a), inside(b)) {
                (true, true) => out.push(b),
                (true, false) => out.push(cut(a, b)),
                (false, true) => {
                    out.push(cut(a, b));
                    out.push(b);
                }
                _ => {}
            }
        }
        if out.is_empty() {
            break;
        }
    }
    out
}

/// Mouse silhouette: a superellipse that is narrower at the top (like a real mouse seen from above).
fn mouse_body(c: Pos2, w: f32, h: f32) -> Vec<Pos2> {
    (0..96)
        .map(|i| {
            let a = i as f32 / 96.0 * std::f32::consts::TAU;
            let (sx, sy) = (a.cos(), a.sin());
            let e = 2.0 / 2.6; // superellipse exponent: soft, rounded-rect feel
            let y = sy.signum() * sy.abs().powf(e) * h / 2.0;
            let taper = 0.84 + 0.16 * ((y / (h / 2.0)) + 1.0) / 2.0; // narrower at the top
            let x = sx.signum() * sx.abs().powf(e) * w / 2.0 * taper;
            c + Vec2::new(x, y)
        })
        .collect()
}

/// A drawn mouse with clickable buttons on the body and labels pulled out on leader lines.
pub fn mouse(ui: &mut egui::Ui, query: &str, current: [u8; 3]) -> Option<[u8; 3]> {
    let mut picked = None;
    let (w, h) = (140.0, 210.0);
    let (area, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), h + 70.0), egui::Sense::hover());
    let c = Pos2::new(area.center().x, area.top() + 54.0 + h / 2.0);
    let body = mouse_body(c, w, h);
    let bounds = Rect::from_center_size(c, Vec2::new(w, h));
    let p = ui.painter().clone();

    // Body: shadow, base, glossy top
    let mist = t().mist;
    let moss = t().moss;
    if moss {
        // Paper mouse: one light body with a sage outline, buttons separated by hairlines
        let shadow: Vec<Pos2> = body.iter().map(|q| *q + Vec2::new(0.0, 5.0)).collect();
        p.add(egui::Shape::convex_polygon(shadow, Color32::from_rgba_unmultiplied(34, 50, 37, 30), Stroke::NONE));
        p.add(egui::Shape::convex_polygon(body.clone(), t().bg_key, Stroke::new(1.2_f32, t().key_side)));
    } else if mist {
        // Frosted glass body: soft shadow, translucent fill, pale rim
        let shadow: Vec<Pos2> = body.iter().map(|q| *q + Vec2::new(0.0, 6.0)).collect();
        p.add(egui::Shape::convex_polygon(shadow, Color32::from_black_alpha(60), Stroke::NONE));
        p.add(egui::Shape::convex_polygon(body.clone(), t().pick_face, Stroke::new(1.0_f32, Color32::from_white_alpha(46))));
    } else {
        let shadow: Vec<Pos2> = body.iter().map(|q| *q + Vec2::new(0.0, 8.0)).collect();
        p.add(egui::Shape::convex_polygon(shadow, Color32::from_black_alpha(110), Stroke::NONE));
        p.add(egui::Shape::convex_polygon(body.clone(), t().key_side, Stroke::new(1.0_f32, Color32::from_white_alpha(30))));
    }

    let split = bounds.top() + h * 0.43;
    let mid_gap = 3.0;
    let left_r = Rect::from_min_max(Pos2::new(bounds.left() - 1.0, bounds.top() - 1.0), Pos2::new(c.x - mid_gap, split));
    let right_r = Rect::from_min_max(Pos2::new(c.x + mid_gap, bounds.top() - 1.0), Pos2::new(bounds.right() + 1.0, split));
    let wheel = Rect::from_center_size(Pos2::new(c.x, bounds.top() + h * 0.2), Vec2::new(16.0, 40.0));
    // Side buttons sit on the left flank of the body
    let side_x = bounds.left() + 4.0;
    let back = Rect::from_min_size(Pos2::new(side_x, c.y - 6.0), Vec2::new(9.0, 30.0));
    let fwd = Rect::from_min_size(Pos2::new(side_x, c.y - 42.0), Vec2::new(9.0, 30.0));

    enum Part {
        Poly(Vec<Pos2>),
        Pill(Rect),
    }
    // (code label, display, shape, hit rect, label anchor, label side: -1 left / +1 right)
    let parts: Vec<(&str, &str, Part, Rect, Pos2, f32)> = vec![
        ("Mouse L", "Left click", Part::Poly(clip(&body, left_r)), left_r.intersect(bounds), Pos2::new(bounds.left() + 22.0, bounds.top() + 34.0), -1.0),
        ("Mouse R", "Right click", Part::Poly(clip(&body, right_r)), right_r.intersect(bounds), Pos2::new(bounds.right() - 22.0, bounds.top() + 34.0), 1.0),
        ("Mouse Mid", "Middle click", Part::Pill(wheel), wheel.expand(4.0), wheel.center_top(), 0.0),
        ("Mouse Fwd", "Forward", Part::Pill(fwd), fwd.expand(5.0), fwd.left_center(), -1.0),
        ("Mouse Back", "Back", Part::Pill(back), back.expand(5.0), back.left_center(), -1.0),
    ];

    let q = query.trim().to_lowercase();
    for (i, (code_label, display, shape, hit, anchor, side)) in parts.into_iter().enumerate() {
        let pk = PadKey { keywords: "mouse click button", ..key(MOUSE_KEYS, code_label, display, 0.0, 0.0, 1.0) };
        let lit = matches(&pk, &q);
        let cur = pk.code == current;
        // Label sits outside the body, joined by a leader line; both label and button are clickable
        let lx = if side < 0.0 { bounds.left() - 70.0 } else { bounds.right() + 70.0 };
        let ly = anchor.y;
        let galley = p.layout_no_wrap(display.to_owned(), FontId::proportional(13.0), Color32::PLACEHOLDER);
        let lrect = if side == 0.0 {
            // above the mouse
            Rect::from_center_size(Pos2::new(c.x, bounds.top() - 34.0), Vec2::new(galley.size().x + 20.0, 26.0))
        } else if side < 0.0 {
            Rect::from_min_size(Pos2::new(lx - galley.size().x - 12.0, ly - 13.0), Vec2::new(galley.size().x + 20.0, 26.0))
        } else {
            Rect::from_min_size(Pos2::new(lx - 8.0, ly - 13.0), Vec2::new(galley.size().x + 20.0, 26.0))
        };
        let id = egui::Id::new(("mouse", i));
        let sense = if lit { egui::Sense::click() } else { egui::Sense::hover() };
        let r1 = ui.interact(hit, id, sense);
        let r2 = ui.interact(lrect, id.with("label"), sense);
        let hovered = (r1.hovered() || r2.hovered()) && lit;
        let hov = ui.ctx().animate_bool(id, hovered);
        let vis = 0.25 + 0.75 * ui.ctx().animate_bool_with_time(id.with("v"), lit, 0.18);

        let base = if cur { t().mouse_cur } else { t().pick_face };
        let fill = base.lerp_to_gamma(t().pick_face_hover, hov * 0.8).gamma_multiply(vis);
        let edge = if cur { t().act_border } else if moss { t().key_side.lerp_to_gamma(t().muted, hov) } else if mist { Color32::from_white_alpha((30.0 + 50.0 * hov) as u8) } else { Color32::from_white_alpha((30.0 + 50.0 * hov) as u8) };
        match shape {
            Part::Poly(pts) if pts.len() > 2 => {
                p.add(egui::Shape::convex_polygon(pts, fill, Stroke::new(1.0_f32, edge.gamma_multiply(vis))));
            }
            Part::Pill(r) => {
                p.rect(r, Rounding::same(r.width().min(r.height()) / 2.0), fill, Stroke::new(1.0_f32, edge.gamma_multiply(vis)));
            }
            _ => {}
        }
        // Leader line + label chip
        let line_end = if side == 0.0 { lrect.center_bottom() } else if side < 0.0 { lrect.right_center() } else { lrect.left_center() };
        p.line_segment([anchor, line_end], Stroke::new(1.0_f32, (if cur || hovered { t().accent } else { t().muted }).gamma_multiply(0.7 * vis)));
        p.circle_filled(anchor, 2.5, (if cur || hovered { t().accent } else { t().text }).gamma_multiply(vis));
        p.rect(
            lrect,
            Rounding::same(if mist { 13.0 } else { 8.0 }),
            if (mist || t().moss) && cur { t().mouse_cur.gamma_multiply(vis) } else { t().card_fill.lerp_to_gamma(t().mouse_cur, if cur { 0.6 } else { 0.0 }).gamma_multiply(vis) },
            Stroke::new(1.0_f32, edge.gamma_multiply(vis)),
        );
        let lab = if (mist || t().moss) && cur { t().act_text } else { t().text };
        p.galley(lrect.center() - galley.size() / 2.0, galley, lab.gamma_multiply(vis));
        if lit && (r1.clicked() || r2.clicked()) {
            picked = Some(pk.code);
        }
        if hovered {
            ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
        }
    }
    // Wheel ridges + glossy highlight on top of everything
    for k in 0..5 {
        let y = wheel.top() + 8.0 + k as f32 * 6.0;
        p.line_segment([Pos2::new(wheel.left() + 4.0, y), Pos2::new(wheel.right() - 4.0, y)], Stroke::new(1.0_f32, if moss { t().muted.gamma_multiply(0.6) } else { Color32::from_white_alpha(40) }));
    }
    if !mist && !moss { vgrad(&p, Rect::from_min_max(Pos2::new(c.x - 40.0, bounds.top() + 6.0), Pos2::new(c.x + 40.0, bounds.top() + 60.0)), Color32::from_white_alpha(12), Color32::TRANSPARENT); }
    picked
}
