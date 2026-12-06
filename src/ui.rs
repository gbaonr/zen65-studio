use eframe::egui::{self, Color32, FontId, Pos2, Rect, RichText, Rounding, Stroke, Vec2};

use crate::hid_client::{DeviceState, Zen65Client};
use crate::fx::{fit_text, vgrad, Starfield};
use crate::layout::{describe, format_keycode, BASIC_KEYS, LED_MODES, MOUSE_KEYS, ZEN65_KEYS};
use crate::picker;
use crate::theme::{self, t};
use crate::protocol::{KeyboardBackup, MacroAction, MacroItem, LED_COUNT, MATRIX_SLOTS};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum MainTab {
    Light,
    Keys,
    Macro,
    Other,
    Log,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum KeySubTab {
    Keyboard,
    Combo,
    Media,
    Mouse,
    Function,
    Macro,
}

const OK_GREEN_DARK_BG: Color32 = Color32::from_rgb(52, 211, 153);
const ERR_RED_DARK_BG: Color32 = Color32::from_rgb(248, 113, 113);

/// Status colours: the bright ones wash out on Moss Light's paper, so it gets deeper shades.
fn ok_green() -> Color32 {
    if t().moss { Color32::from_rgb(30, 120, 70) } else { OK_GREEN_DARK_BG }
}
fn err_red() -> Color32 {
    if t().moss { Color32::from_rgb(180, 40, 40) } else { ERR_RED_DARK_BG }
}
/// ponytail: debounce for sliders/color picker so dragging doesn't flood the keyboard with writes.
const APPLY_DEBOUNCE: std::time::Duration = std::time::Duration::from_millis(300);

fn mix(a: Color32, b: Color32, t: f32) -> Color32 {
    let l = |x: u8, y: u8| (x as f32 + (y as f32 - x as f32) * t.clamp(0.0, 1.0)) as u8;
    Color32::from_rgb(l(a.r(), b.r()), l(a.g(), b.g()), l(a.b(), b.b()))
}

/// Frosted-glass card: translucent fill so the background glow shows through.
fn card() -> egui::Frame {
    if t().moss {
        // Pressed paper sheet: a touch lighter than the page, sage hairline, very soft lift
        return egui::Frame::none()
            .fill(t().card_fill)
            .stroke(Stroke::new(1.0_f32, t().card_stroke))
            .rounding(Rounding::same(14.0))
            .inner_margin(16.0)
            .shadow(egui::epaint::Shadow { offset: Vec2::new(0.0, 4.0), blur: 16.0, spread: 0.0, color: Color32::from_rgba_unmultiplied(34, 50, 37, 22) });
    }
    if t().mist {
        // Frosted pane over the lake: cream hairline, soft deep shadow
        return egui::Frame::none()
            .fill(t().card_fill)
            .stroke(Stroke::new(1.0_f32, t().card_stroke))
            .rounding(Rounding::same(16.0))
            .inner_margin(16.0)
            .shadow(egui::epaint::Shadow { offset: Vec2::new(0.0, 10.0), blur: 30.0, spread: 0.0, color: Color32::from_black_alpha(60) });
    }
    egui::Frame::none()
        .fill(t().card_fill)
        .stroke(Stroke::new(1.0_f32, t().card_stroke))
        .rounding(Rounding::same(14.0))
        .inner_margin(16.0)
        .shadow(egui::epaint::Shadow { offset: Vec2::new(0.0, 8.0), blur: 24.0, spread: 0.0, color: Color32::from_black_alpha(70) })
}

/// Map an egui key to its USB HID usage, so a real key press can light the matching on-screen key.
fn hid_usage(k: egui::Key) -> Option<u8> {
    use egui::Key::*;
    let letters = [A, B, C, D, E, F, G, H, I, J, K, L, M, N, O, P, Q, R, S, T, U, V, W, X, Y, Z];
    if let Some(i) = letters.iter().position(|x| *x == k) {
        return Some(0x04 + i as u8);
    }
    let digits = [Num1, Num2, Num3, Num4, Num5, Num6, Num7, Num8, Num9, Num0];
    if let Some(i) = digits.iter().position(|x| *x == k) {
        return Some(0x1E + i as u8);
    }
    let fkeys = [F1, F2, F3, F4, F5, F6, F7, F8, F9, F10, F11, F12];
    if let Some(i) = fkeys.iter().position(|x| *x == k) {
        return Some(0x3A + i as u8);
    }
    Some(match k {
        Enter => 0x28, Escape => 0x29, Backspace => 0x2A, Tab => 0x2B, Space => 0x2C,
        Minus => 0x2D, Equals => 0x2E, OpenBracket => 0x2F, CloseBracket => 0x30, Backslash => 0x31,
        Semicolon => 0x33, Quote => 0x34, Backtick => 0x35, Comma => 0x36, Period => 0x37, Slash => 0x38,
        Insert => 0x49, Home => 0x4A, PageUp => 0x4B, Delete => 0x4C, End => 0x4D, PageDown => 0x4E,
        ArrowRight => 0x4F, ArrowLeft => 0x50, ArrowDown => 0x51, ArrowUp => 0x52,
        _ => return None,
    })
}

#[derive(Clone, Copy, PartialEq)]
enum GlassKind {
    Ghost,
    Primary,
    Chip { active: bool },
}

/// "Hyperglass" button: translucent body, top sheen, bright rim, hover glow and a small press-in.
struct Glass {
    text: String,
    kind: GlassKind,
}

impl egui::Widget for Glass {
    fn ui(self, ui: &mut egui::Ui) -> egui::Response {
        let font = FontId::new(13.5, egui::FontFamily::Name("strong".into()));
        // Ember keeps its white labels; Moon Haze tints them (dark on the cream pill)
        let galley = ui.painter().layout_no_wrap(self.text.clone(), font, if t().mist || t().moss { Color32::PLACEHOLDER } else { Color32::WHITE });
        let want = galley.size() + Vec2::new(28.0, 14.0);
        let mut size = Vec2::new(want.x.max(ui.spacing().interact_size.x), want.y.max(32.0));
        // Respect ui.add_sized(): it gives a justified layout with the requested size.
        if ui.layout().horizontal_justify() {
            size.x = size.x.max(ui.available_width());
        }
        if ui.layout().vertical_justify() {
            size.y = size.y.max(ui.available_height());
        }
        let (rect, resp) = ui.allocate_exact_size(size, egui::Sense::click());
        if !ui.is_rect_visible(rect) {
            return resp;
        }
        let ctx = ui.ctx();
        let hov = ctx.animate_bool(resp.id.with("h"), resp.hovered());
        let down = ctx.animate_bool_with_time(resp.id.with("d"), resp.is_pointer_button_down_on(), 0.06);
        let filled = match self.kind {
            GlassKind::Primary => true,
            GlassKind::Chip { active } => active,
            GlassKind::Ghost => false,
        };
        let on = ctx.animate_bool(resp.id.with("on"), filled);
        let r = rect.shrink(down * 1.0).translate(Vec2::new(0.0, down * 1.0 - hov * (1.0 - down) * 1.0));
        let p = ui.painter();
        paint_glass(p, r, 10.0, on, hov);
        let text_col = mix(mix(t().btn_text, t().btn_text_hover, hov), t().act_text, on);
        p.galley(r.center() - galley.size() / 2.0, galley, text_col);
        resp.on_hover_cursor(egui::CursorIcon::PointingHand)
    }
}

/// Shared "hyperglass" surface. `on` = accent-filled (selected/primary), `hov` = hover amount.
/// Layers: drop shadow -> (accent glow) -> smooth gradient body -> inner top highlight -> hairline border.
fn paint_glass(p: &egui::Painter, r: Rect, radius: f32, on: f32, hov: f32) {
    use egui::epaint::Shadow;
    let round = Rounding::same(radius);
    if t().moss {
        // Paper button: soft lift, sage hairline; active = solid forest green (the CTA colour)
        p.add(Shadow { offset: Vec2::new(0.0, 2.0 + 2.0 * hov), blur: 8.0 + 6.0 * hov, spread: 0.0, color: Color32::from_rgba_unmultiplied(34, 50, 37, (18.0 + 22.0 * on) as u8) }.as_shape(r, round));
        let paper = t().glass_top.lerp_to_gamma(t().glass_bot, hov);
        p.rect_filled(r, round, paper.lerp_to_gamma(t().act_top, on));
        let edge = t().key_side.lerp_to_gamma(t().muted, hov).lerp_to_gamma(t().act_border, on);
        p.rect_stroke(r, round, Stroke::new(1.0_f32, edge));
        return;
    }
    p.add(Shadow { offset: Vec2::new(0.0, 3.0), blur: 10.0, spread: 0.0, color: Color32::from_black_alpha(70) }.as_shape(r, round));
    if on > 0.01 {
        p.add(Shadow { offset: Vec2::new(0.0, 3.0), blur: 14.0, spread: 0.0, color: t().accent.gamma_multiply(t().glow * on) }.as_shape(r, round));
    }
    // Ghost body: dim frosted slate. Active body: the same dark glass tinted with ember orange
    // (not a solid orange fill: that glared and made the text hard to read).
    let g_top = t().glass_top.gamma_multiply(1.0 + 0.25 * hov);
    let g_bot = t().glass_bot;
    let a_top = t().act_top;
    let a_bot = t().act_bot;
    crate::fx::rounded_vgrad(p, r, round, g_top.lerp_to_gamma(a_top, on), g_bot.lerp_to_gamma(a_bot, on));
    // Inner highlight: a thin glossy line just inside the top edge
    let hl = egui::lerp(34.0..=60.0, on) + 26.0 * hov;
    p.line_segment(
        [Pos2::new(r.left() + radius, r.top() + 1.0), Pos2::new(r.right() - radius, r.top() + 1.0)],
        Stroke::new(1.0_f32, Color32::from_white_alpha(hl as u8)),
    );
    // Hairline border: orange rim marks the active state
    let border = Color32::from_white_alpha((20.0 + 24.0 * hov) as u8).lerp_to_gamma(t().act_border, on);
    p.rect_stroke(r, round, Stroke::new(1.0_f32, border));
}

/// Tiny animated preview of an effect (one LED of a 10-LED strip). Approximate: the real
/// animations live in the keyboard firmware, this just gives each card a recognisable feel.
fn preview_color(m: u8, j: usize, n: usize, t: f32, base: Color32, colorful: bool) -> Color32 {
    let x = j as f32 / (n as f32 - 1.0);
    let hue = |h: f32| -> Color32 { egui::ecolor::Hsva::new(h.rem_euclid(1.0), 0.85, 1.0, 1.0).into() };
    let tint = |h: f32| if colorful { hue(h) } else { base };
    let lvl = |c: Color32, a: f32| c.gamma_multiply(a.clamp(0.07, 1.0));
    let sp = 1.0 + (m % 3) as f32 * 0.4;
    match m {
        0 => Color32::from_gray(48),
        1 => hue(x * 0.8 - t * 0.25),
        2 => hue(((j as f32 * 7.31).sin() * 43.7 + (t * 1.5).floor() * 0.37).fract()),
        3 => lvl(tint(0.05 + x * 0.3), 0.5 + 0.5 * (t * 2.2).sin()),
        4 => tint(x * 0.5),
        0xFD => hue(x * 0.9),
        _ => {
            let a = match m % 4 {
                0 => {
                    let d = ((t * sp * 0.9).fract() - x).rem_euclid(1.0);
                    (1.0 - d * 4.0).max(0.0)
                }
                1 => {
                    let d = ((x - 0.5).abs() * 2.0 - (t * sp * 0.7).fract()).abs();
                    (1.0 - d * 5.0).max(0.0)
                }
                2 => 0.5 + 0.5 * (x * 6.0 - t * sp * 3.0).sin(),
                _ => {
                    let ph = (j as f32 * 3.7 + m as f32).sin() * 0.5 + 0.5;
                    (1.0 - (t * sp * 0.8 + ph).fract() * 3.0).max(0.0)
                }
            };
            lvl(tint(x * 0.6 + t * 0.1 + m as f32 * 0.07), 0.08 + 0.92 * a)
        }
    }
}

/// Effect picker: compact glass cards with a live mini preview. Cards cascade in diagonally
/// when the tab opens; the selected card lifts and a spark runs around its border.
fn effect_cards(ui: &mut egui::Ui, cur: u8, base: Color32, colorful: bool, entered: f64) -> Option<u8> {
    let now = ui.input(|i| i.time);
    let cols = 4usize;
    let gap = 8.0;
    let w = ((ui.available_width() - gap * (cols as f32 - 1.0)) / cols as f32).floor();
    let h = 58.0;
    let rows = (LED_MODES.len() + cols - 1) / cols;
    let (area, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), rows as f32 * (h + gap) - gap), egui::Sense::hover());
    let mut picked = None;
    for (i, (m, name)) in LED_MODES.iter().enumerate() {
        let (c, r) = (i % cols, i / cols);
        let k = (((now - entered - (c + r) as f64 * 0.035) / 0.3) as f32).clamp(0.0, 1.0);
        let e = 1.0 - (1.0 - k).powi(3);
        let slot = Rect::from_min_size(area.min + Vec2::new(c as f32 * (w + gap), r as f32 * (h + gap)), Vec2::new(w, h));
        let id = egui::Id::new(("fx_card", i));
        let resp = ui.interact(slot, id, egui::Sense::click());
        let hov = ui.ctx().animate_bool(id.with("h"), resp.hovered());
        let on = ui.ctx().animate_bool(id.with("s"), *m == cur);
        let rect = slot.translate(Vec2::new(0.0, 14.0 * (1.0 - e) - 2.0 * hov - 2.0 * on));
        let mut p = ui.painter().clone();
        p.multiply_opacity(e);

        paint_glass(&p, rect, 11.0, 0.0, hov.max(on * 0.6));
        if on > 0.01 && (t().mist || t().moss) {
            // Selected: a cream outline and a faint moonlight wash, no spark
            p.add(egui::epaint::Shadow { offset: Vec2::ZERO, blur: 16.0, spread: 0.0, color: t().accent.gamma_multiply(0.18 * on) }.as_shape(rect, Rounding::same(11.0)));
            p.rect_stroke(rect, Rounding::same(11.0), Stroke::new(1.5_f32, t().accent.gamma_multiply(on)));
        } else if on > 0.01 {
            p.add(egui::epaint::Shadow { offset: Vec2::new(0.0, 4.0), blur: 16.0, spread: 0.0, color: t().accent.gamma_multiply(0.35 * on) }.as_shape(rect, Rounding::same(11.0)));
            p.rect_stroke(rect, Rounding::same(11.0), Stroke::new(1.5_f32, t().accent.gamma_multiply(on)));
            // Spark travelling around the border
            let u = (now as f32 * 0.4).fract();
            let per = 2.0 * (rect.width() + rect.height());
            let d = u * per;
            let pos = if d < rect.width() {
                Pos2::new(rect.left() + d, rect.top())
            } else if d < rect.width() + rect.height() {
                Pos2::new(rect.right(), rect.top() + d - rect.width())
            } else if d < 2.0 * rect.width() + rect.height() {
                Pos2::new(rect.right() - (d - rect.width() - rect.height()), rect.bottom())
            } else {
                Pos2::new(rect.left(), rect.bottom() - (d - 2.0 * rect.width() - rect.height()))
            };
            let pos = pos.clamp(rect.shrink(3.0).min, rect.shrink(3.0).max);
            p.circle_filled(pos, 7.0, t().accent.gamma_multiply(0.25 * on));
            p.circle_filled(pos, 2.2, t().act_text.gamma_multiply(on));
        }
        // Live preview strip
        let strip = Rect::from_min_size(rect.min + Vec2::new(10.0, 10.0), Vec2::new(rect.width() - 20.0, 14.0));
        p.rect_filled(strip, Rounding::same(7.0), Color32::from_black_alpha(130));
        let n = 10;
        for j in 0..n {
            let pos = Pos2::new(strip.left() + 6.0 + j as f32 * (strip.width() - 12.0) / (n as f32 - 1.0), strip.center().y);
            let col = preview_color(*m, j, n, now as f32, base, colorful);
            p.circle_filled(pos, 5.0, col.gamma_multiply(0.22));
            p.circle_filled(pos, 2.6, col);
        }
        let hi = if t().mist || t().moss { t().btn_text_hover } else { t().act_text };
        let text_col = mix(t().text, hi, on.max(hov));
        fit_text(&p, Pos2::new(rect.center().x, rect.bottom() - 15.0), egui::Align2::CENTER_CENTER, name, rect.width() - 14.0, 12.5, 9.0, text_col);

        let hint = if *m == 0xFD { "Mode 22: paint each key yourself".to_owned() } else { format!("Mode {}", m + 1) };
        if resp.on_hover_text(hint).on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
            picked = Some(*m);
        }
    }
    ui.ctx().request_repaint_after(std::time::Duration::from_millis(33));
    picked
}

fn glass(text: &str, kind: GlassKind) -> Glass {
    Glass { text: text.to_owned(), kind }
}

fn section_title(ui: &mut egui::Ui, text: &str) {
    ui.label(RichText::new(text.to_uppercase()).size(11.5).strong().color(t().muted));
}

fn ghost_btn(text: &str) -> Glass {
    glass(text, GlassKind::Ghost)
}

fn primary_btn(text: &str) -> Glass {
    glass(text, GlassKind::Primary)
}

/// iOS-style switch with an animated knob.
fn toggle(ui: &mut egui::Ui, on: &mut bool) -> egui::Response {
    let (rect, mut resp) = ui.allocate_exact_size(Vec2::new(40.0, 22.0), egui::Sense::click());
    if resp.clicked() {
        *on = !*on;
        resp.mark_changed();
    }
    let k = ui.ctx().animate_bool(resp.id, *on);
    let p = ui.painter();
    let x = egui::lerp(rect.left() + 11.0..=rect.right() - 11.0, k);
    if t().mist || t().moss {
        // Outline track that fills with moon-cream; the knob turns dark on top of it
        p.rect(rect, Rounding::same(11.0), t().accent.gamma_multiply(k), Stroke::new(1.0_f32, t().accent.gamma_multiply(0.45 + 0.55 * k)));
        p.circle_filled(Pos2::new(x, rect.center().y), 7.0, mix(t().muted, t().on_accent, k));
    } else {
        p.rect_filled(rect, Rounding::same(11.0), mix(t().bg_key_hover, t().accent, k));
        p.circle_filled(Pos2::new(x, rect.center().y), 8.0, mix(Color32::WHITE, t().on_accent, k));
    }
    resp.on_hover_cursor(egui::CursorIcon::PointingHand)
}

fn chip(text: &str, active: bool) -> Glass {
    glass(text, GlassKind::Chip { active })
}

const SWATCHES: &[[u8; 3]] = &[
    [255, 0, 0],
    [255, 107, 0],
    [255, 220, 0],
    [0, 220, 70],
    [0, 210, 255],
    [30, 80, 255],
    [210, 40, 255],
    [255, 255, 255],
    [0, 0, 0],
];

pub struct Zen65StudioApp {
    client: Option<Zen65Client>,
    state: Option<DeviceState>,
    initial_backup: Option<KeyboardBackup>,
    status_msg: String,
    status_is_err: bool,
    tab: MainTab,
    key_subtab: KeySubTab,
    active_layer: usize,
    selected_slot: usize,
    selected_zone: usize,
    sync_all_zones: bool,
    paint_color: [u8; 3],
    combo_mods: u8,
    selected_macro: usize,
    new_action_key_idx: usize,
    new_action_delay_ms: u16,
    snap_dir: Option<std::path::PathBuf>,
    snap_step: usize,
    snap_wait_frames: u8,
    pending_apply: Option<std::time::Instant>,
    /// Last time we wrote settings / polled them (keyboard-side changes sync back into the app)
    last_write: std::time::Instant,
    last_sync: std::time::Instant,
    /// HID usages of real keys currently held (only while this window has focus).
    held_keys: std::collections::HashSet<u8>,
    /// Modifier bits held: 0x01 Ctrl, 0x02 Shift, 0x04 Alt (left/right can't be told apart).
    held_mods: u8,
    shown_tab: MainTab,
    tab_changed_at: f64,
    ripples: Vec<(Pos2, f64)>,
    key_search: String,
    stars: Starfield,
    flies: crate::fx::Fireflies,
    leaves: crate::fx::Leaves,
    prefs: Prefs,
    logo: Option<egui::TextureHandle>,
}

/// Small UI preferences remembered between launches (%APPDATA%\zen65-studio\prefs.json).
#[derive(serde::Serialize, serde::Deserialize)]
#[serde(default)]
struct Prefs {
    starfield: bool,
    theme: usize,
}

impl Default for Prefs {
    fn default() -> Self {
        Self { starfield: true, theme: 0 }
    }
}

impl Prefs {
    fn path() -> Option<std::path::PathBuf> {
        std::env::var_os("APPDATA").map(|d| std::path::PathBuf::from(d).join("zen65-studio").join("prefs.json"))
    }
    fn load() -> Self {
        Self::path()
            .and_then(|p| std::fs::read_to_string(p).ok())
            .and_then(|s| serde_json::from_str(&s).ok())
            .unwrap_or_default()
    }
    fn save(&self) {
        if let Some(p) = Self::path() {
            let _ = std::fs::create_dir_all(p.parent().unwrap());
            let _ = std::fs::write(p, serde_json::to_string_pretty(self).unwrap_or_default());
        }
    }
}

impl Zen65StudioApp {
    pub fn new(cc: &eframe::CreationContext<'_>, snap_dir: Option<std::path::PathBuf>) -> Self {
        let prefs = Prefs::load();
        theme::set(prefs.theme);
        Self::configure_theme(&cc.egui_ctx);
        let mut app = Self {
            client: None,
            state: None,
            initial_backup: None,
            status_msg: String::new(),
            status_is_err: false,
            tab: MainTab::Light,
            key_subtab: KeySubTab::Keyboard,
            active_layer: 0,
            selected_slot: 0,
            selected_zone: 0,
            sync_all_zones: true,
            paint_color: [255, 107, 26],
            combo_mods: 0x01,
            selected_macro: 0,
            new_action_key_idx: 0,
            new_action_delay_ms: 20,
            snap_dir,
            snap_step: 0,
            snap_wait_frames: 0,
            pending_apply: None,
            last_write: std::time::Instant::now(),
            last_sync: std::time::Instant::now(),
            held_keys: Default::default(),
            held_mods: 0,
            shown_tab: MainTab::Light,
            tab_changed_at: 0.0,
            ripples: Vec::new(),
            key_search: String::new(),
            stars: Starfield::new(),
            flies: crate::fx::Fireflies::new(),
            leaves: crate::fx::Leaves::new(),
            prefs,
            logo: image::load_from_memory(include_bytes!("../assets/logo-128.png")).ok().map(|i| {
                let i = i.to_rgba8();
                let ci = egui::ColorImage::from_rgba_unmultiplied([i.width() as usize, i.height() as usize], i.as_raw());
                cc.egui_ctx.load_texture("logo", ci, egui::TextureOptions::LINEAR)
            }),
        };
        app.reconnect_and_read();
        app
    }

    /// egui widget colours for the active theme; call again after switching themes.
    fn apply_visuals(ctx: &egui::Context) {
        let mut visuals = if t().moss { egui::Visuals::light() } else { egui::Visuals::dark() };
        visuals.window_fill = t().bg_app;
        visuals.panel_fill = t().bg_app;
        visuals.extreme_bg_color = t().bg_deep;
        visuals.widgets.noninteractive.bg_fill = t().key_side;
        visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0_f32, t().border);
        visuals.widgets.inactive.bg_fill = t().bg_key;
        visuals.widgets.inactive.bg_stroke = Stroke::new(1.0_f32, t().border);
        visuals.widgets.hovered.bg_fill = t().bg_key_hover;
        visuals.widgets.hovered.bg_stroke = Stroke::new(1.0_f32, t().accent);
        visuals.widgets.active.bg_fill = t().accent;
        visuals.selection.bg_fill = t().accent;
        visuals.widgets.noninteractive.fg_stroke = Stroke::new(1.0_f32, t().text);
        visuals.widgets.inactive.fg_stroke = Stroke::new(1.0_f32, t().text);
        visuals.widgets.hovered.fg_stroke = Stroke::new(1.0_f32, if t().moss { t().btn_text_hover } else { Color32::WHITE });
        for w in [
            &mut visuals.widgets.inactive,
            &mut visuals.widgets.hovered,
            &mut visuals.widgets.active,
            &mut visuals.widgets.open,
        ] {
            w.rounding = Rounding::same(if t().mist || t().moss { 10.0 } else { 8.0 });
            w.expansion = 0.0;
        }
        visuals.slider_trailing_fill = true;
        visuals.window_rounding = Rounding::same(if t().mist { 16.0 } else { 12.0 });
        // Text on a selected (accent) fill: dark on Moon Haze's cream, white on Ember
        let on_sel = if t().mist || t().moss { t().on_accent } else { Color32::WHITE };
        visuals.selection.stroke = Stroke::new(1.0_f32, on_sel);
        if t().mist || t().moss {
            visuals.menu_rounding = Rounding::same(14.0);
        }
        if t().moss {
            visuals.window_stroke = Stroke::new(1.0_f32, t().key_side);
        }
        ctx.set_visuals(visuals);
    }

    fn configure_theme(ctx: &egui::Context) {
        // Manrope (SIL OFL, assets/OFL.txt): Medium for UI text, SemiBold ("strong") for buttons.
        // egui's bundled fonts stay as fallback for symbols (→ ↺ ✕).
        let mut fonts = egui::FontDefinitions::default();
        fonts.font_data.insert("manrope".into(), egui::FontData::from_static(include_bytes!("../assets/Manrope-500.ttf")));
        fonts.font_data.insert("manrope-sb".into(), egui::FontData::from_static(include_bytes!("../assets/Manrope-600.ttf")));
        // Inter (assets/OFL-Inter.txt) backs up symbols the Latin-only Manrope lacks (→ ↺ ✕ …).
        fonts.font_data.insert("inter".into(), egui::FontData::from_static(include_bytes!("../assets/Inter.ttf")));
        let prop = fonts.families.entry(egui::FontFamily::Proportional).or_default();
        prop.insert(0, "inter".into());
        prop.insert(0, "manrope".into());
        let mut strong = vec!["manrope-sb".to_owned()];
        strong.extend(fonts.families[&egui::FontFamily::Proportional].iter().skip(1).cloned());
        fonts.families.insert(egui::FontFamily::Name("strong".into()), strong);
        ctx.set_fonts(fonts);

        Self::apply_visuals(ctx);

        ctx.style_mut(|s| {
            s.spacing.item_spacing = Vec2::new(8.0, 8.0);
            s.spacing.button_padding = Vec2::new(14.0, 7.0);
            s.spacing.slider_width = 260.0;
            s.spacing.interact_size.y = 28.0;
            s.spacing.icon_width = 18.0;
            s.animation_time = 0.12;
            s.text_styles.insert(egui::TextStyle::Body, FontId::proportional(14.0));
            s.text_styles.insert(egui::TextStyle::Button, FontId::proportional(13.5));
        });
    }

    fn set_ok(&mut self, msg: impl Into<String>) {
        self.status_msg = msg.into();
        self.status_is_err = false;
    }

    fn set_err(&mut self, msg: impl Into<String>) {
        self.status_msg = msg.into();
        self.status_is_err = true;
    }

    fn reconnect_and_read(&mut self) {
        match Zen65Client::connect() {
            Ok(mut client) => match client.read_all() {
                Ok(state) => {
                    if self.initial_backup.is_none() {
                        self.initial_backup = Some(Zen65Client::build_backup(&state));
                    }
                    let fw = state.basic_info.fw_rev;
                    self.state = Some(state);
                    self.client = Some(client);
                    self.set_ok(format!("Connected (FW {fw:04X}) and read keyboard config."));
                }
                Err(e) => {
                    self.client = Some(client);
                    self.set_err(format!("Connected, but read failed: {e}"));
                }
            },
            Err(e) => {
                self.client = None;
                self.set_err(e);
            }
        }
    }

    fn refresh_from_keyboard(&mut self) {
        let Some(client) = self.client.as_mut() else {
            self.reconnect_and_read();
            return;
        };
        match client.read_all() {
            Ok(state) => {
                self.state = Some(state);
                self.set_ok("Refreshed config from keyboard.");
            }
            Err(e) => self.set_err(format!("Read failed: {e}")),
        }
    }

    fn apply_function(&mut self) {
        let (Some(client), Some(state)) = (self.client.as_mut(), self.state.as_ref()) else {
            self.set_err("Keyboard not connected.");
            return;
        };
        self.last_write = std::time::Instant::now();
        match client.write_function(&state.function) {
            Ok(()) => self.set_ok("Applied settings to keyboard."),
            Err(e) => self.set_err(format!("WriteFunction failed: {e}")),
        }
    }

    fn apply_layer(&mut self, layer: usize) {
        let (Some(client), Some(state)) = (self.client.as_mut(), self.state.as_ref()) else {
            self.set_err("Keyboard not connected.");
            return;
        };
        match client.write_layer(layer as u8, &state.key_layers[layer]) {
            Ok(()) => self.set_ok(format!("Updated FN{layer} on keyboard.")),
            Err(e) => self.set_err(format!("WriteKeyMatrix FN{layer} failed: {e}")),
        }
    }

    fn apply_key_colors(&mut self) {
        let (Some(client), Some(state)) = (self.client.as_mut(), self.state.as_ref()) else {
            self.set_err("Keyboard not connected.");
            return;
        };
        match client.write_key_colors(&state.key_colors) {
            Ok(()) => self.set_ok("Applied per-key RGB colors."),
            Err(e) => self.set_err(format!("WriteKeyColor failed: {e}")),
        }
    }

    fn apply_macros(&mut self) {
        let (Some(client), Some(state)) = (self.client.as_mut(), self.state.as_ref()) else {
            self.set_err("Keyboard not connected.");
            return;
        };
        match client.write_macros(&state.macros) {
            Ok(()) => self.set_ok(format!("Wrote {} macro(s) to keyboard.", state.macros.len())),
            Err(e) => self.set_err(format!("WriteMacroInfo failed: {e}")),
        }
    }

    fn save_backup_dialog(&mut self) {
        let Some(state) = self.state.as_ref() else {
            self.set_err("No keyboard state loaded to back up.");
            return;
        };
        let backup = Zen65Client::build_backup(state);
        if let Some(path) = rfd::FileDialog::new()
            .set_file_name("zen65-backup.json")
            .add_filter("JSON", &["json"])
            .save_file()
        {
            match serde_json::to_string_pretty(&backup) {
                Ok(json) => match std::fs::write(&path, json) {
                    Ok(()) => self.set_ok(format!("Saved backup to {}", path.display())),
                    Err(e) => self.set_err(format!("Failed writing file: {e}")),
                },
                Err(e) => self.set_err(format!("Serialize failed: {e}")),
            }
        }
    }

    fn restore_backup_dialog(&mut self) {
        if let Some(path) = rfd::FileDialog::new()
            .add_filter("JSON", &["json"])
            .pick_file()
        {
            match std::fs::read_to_string(&path)
                .map_err(|e| e.to_string())
                .and_then(|s| serde_json::from_str::<KeyboardBackup>(&s).map_err(|e| e.to_string()))
            {
                Ok(b) => self.restore_from_backup(b, &format!("file {}", path.display())),
                Err(e) => self.set_err(format!("Invalid backup file: {e}")),
            }
        }
    }

    fn restore_from_backup(&mut self, b: KeyboardBackup, label: &str) {
        let Some(client) = self.client.as_mut() else {
            self.set_err("Keyboard not connected.");
            return;
        };
        if let Err(e) = client.write_function(&b.function) {
            self.set_err(format!("Restore function failed: {e}"));
            return;
        }
        for (layer, slots) in b.key_layers.iter().enumerate().take(4) {
            if let Err(e) = client.write_layer(layer as u8, slots) {
                self.set_err(format!("Restore FN{layer} failed: {e}"));
                return;
            }
        }
        if let Err(e) = client.write_key_colors(&b.key_colors) {
            self.set_err(format!("Restore key colors failed: {e}"));
            return;
        }
        if !b.macros.is_empty() {
            if let Err(e) = client.write_macros(&b.macros) {
                self.set_err(format!("Restore macros failed: {e}"));
                return;
            }
        }
        self.refresh_from_keyboard();
        self.set_ok(format!("Restored keyboard config from {label}."));
    }

    /// One header row: logo + status, the section tabs, and a ☰ menu (reload/undo/backup/restore) at the far right.
    fn render_header(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            if let Some(tex) = &self.logo {
                ui.add(egui::Image::from_texture(egui::load::SizedTexture::new(tex.id(), [40.0, 40.0])));
            }
            ui.add_space(4.0);
            ui.vertical(|ui| {
                ui.spacing_mut().item_spacing.y = 0.0;
                ui.label(RichText::new("Zen65 Studio").size(18.0).strong().color(t().text));
                let (txt, col) = match &self.state {
                    Some(st) => (format!("• Connected · USB · firmware {:04X}", st.basic_info.fw_rev), ok_green()),
                    None => ("• Not connected".to_owned(), err_red()),
                };
                ui.label(RichText::new(txt).size(11.5).color(col));
            });

            // Section tabs, right-aligned in the same row; a glass pill slides to the active one
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                // ☰ menu at the far right: the rarely used file/device actions, shown only when opened
                let menu = ui.add_sized([40.0, 40.0], ghost_btn("☰")).on_hover_text("Menu: reload, undo, backup, restore");
                let popup_id = ui.make_persistent_id("main_menu");
                if menu.clicked() {
                    ui.memory_mut(|m| m.toggle_popup(popup_id));
                }
                ui.spacing_mut().menu_margin = egui::Margin::same(4.0); // tight popup frame
                egui::popup::popup_below_widget(ui, popup_id, &menu, egui::PopupCloseBehavior::CloseOnClick, |ui| {
                    ui.set_width(136.0);
                    ui.spacing_mut().item_spacing.y = 0.0;
                    // Compact rows: icon + label, left aligned, hover highlight
                    let item = |ui: &mut egui::Ui, icon: &str, text: &str, tip: &str| {
                        let (r, resp) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 26.0), egui::Sense::click());
                        let p = ui.painter();
                        if resp.hovered() {
                            p.rect_filled(r, Rounding::same(6.0), t().bg_key_hover);
                        }
                        let col = if resp.hovered() { t().btn_text_hover } else { t().text };
                        p.text(r.left_center() + Vec2::new(8.0, 0.0), egui::Align2::LEFT_CENTER, icon, FontId::proportional(13.0), t().muted);
                        p.text(r.left_center() + Vec2::new(28.0, 0.0), egui::Align2::LEFT_CENTER, text, FontId::proportional(13.0), col);
                        resp.on_hover_text(tip).on_hover_cursor(egui::CursorIcon::PointingHand).clicked()
                    };
                    if item(ui, "⟳", "Reload", "Read the config again from the keyboard") {
                        self.refresh_from_keyboard();
                    }
                    if self.initial_backup.is_some() && item(ui, "⟲", "Undo all", "Restore the config the keyboard had when this app opened") {
                        if let Some(b) = self.initial_backup.clone() {
                            self.restore_from_backup(b, "initial session snapshot");
                        }
                    }
                    if item(ui, "💾", "Backup…", "Save the keyboard's current config to a file") {
                        self.save_backup_dialog();
                    }
                    if item(ui, "📂", "Restore…", "Load a backup file and write it to the keyboard") {
                        self.restore_backup_dialog();
                    }
                });
                ui.add_space(8.0);
                let tabs = [
                    (MainTab::Light, "💡  Lighting"),
                    (MainTab::Keys, "⌨  Keys & Layers"),
                    (MainTab::Macro, "⏺  Macros"),
                    (MainTab::Other, "⚙  Settings"),
                ];
                let (tw, th, pad) = (138.0, 36.0, 4.0);
                let (bar, _) = ui.allocate_exact_size(Vec2::new(tw * tabs.len() as f32 + pad * 2.0, th + pad * 2.0), egui::Sense::hover());
                let p = ui.painter();
                let bar_r = 14.0;
                p.rect(bar, Rounding::same(bar_r), t().card_fill, Stroke::new(1.0_f32, t().card_stroke));
                let idx = tabs.iter().position(|(tab, _)| *tab == self.tab).unwrap_or(0) as f32;
                let x = ui.ctx().animate_value_with_time(egui::Id::new("tab_pill"), idx, 0.22);
                let pill = Rect::from_min_size(bar.min + Vec2::new(pad + x * tw, pad), Vec2::new(tw, th));
                paint_glass(p, pill, 10.0, 1.0, 0.0);
                for (i, (tab, label)) in tabs.iter().enumerate() {
                    let r = Rect::from_min_size(bar.min + Vec2::new(pad + i as f32 * tw, pad), Vec2::new(tw, th));
                    let resp = ui.interact(r, egui::Id::new(("tab", i)), egui::Sense::click()).on_hover_cursor(egui::CursorIcon::PointingHand);
                    let near = 1.0 - (x - i as f32).abs().min(1.0);
                    let hov = ui.ctx().animate_bool(resp.id, resp.hovered());
                    let col = mix(mix(t().muted, t().text, hov), t().act_text, near);
                    ui.painter().text(r.center(), egui::Align2::CENTER_CENTER, *label, FontId::new(13.5, egui::FontFamily::Name("strong".into())), col);
                    if resp.clicked() {
                        self.tab = *tab;
                    }
                }
            });
        });
    }

    fn render_status_bar(&mut self, ctx: &egui::Context) {
        egui::TopBottomPanel::bottom("status")
            .frame(egui::Frame::none().fill(if t().moss { t().card_fill } else { t().key_side }).inner_margin(egui::Margin::symmetric(16.0, 7.0)))
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    let (icon, col) = if self.status_is_err { ("⚠", err_red()) } else { ("✔", ok_green()) };
                    if !self.status_msg.is_empty() {
                        ui.label(RichText::new(icon).color(col).size(12.5));
                        ui.label(RichText::new(&self.status_msg).color(if self.status_is_err { err_red() } else { t().muted }).size(12.5));
                    }
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        let txt = if self.pending_apply.is_some() {
                            "Saving to keyboard…"
                        } else if self.tab == MainTab::Macro {
                            "Macros are written when you press \"Save macros to keyboard\""
                        } else {
                            "Changes save to the keyboard automatically"
                        };
                        ui.label(RichText::new(txt).color(t().muted).size(11.5));
                    });
                });
            });
    }

    fn render_keyboard_canvas(&mut self, ui: &mut egui::Ui, show_custom_leds: bool, show_glow: bool) {
        let Some(state) = self.state.as_ref() else {
            return;
        };

        let avail_w = ui.available_width();
        let pad = 18.0;
        // ponytail: cap key size so fullscreen doesn't stretch caps; keyboard is centred instead.
        let unit = ((avail_w - pad * 2.0) / 16.0).min(60.0);
        let key_h = unit;
        let gap = 5.0;
        let total_h = 5.0 * key_h + pad * 2.0;

        let (row, _) = ui.allocate_exact_size(Vec2::new(avail_w, total_h), egui::Sense::hover());
        let outer_rect = Rect::from_center_size(row.center(), Vec2::new(unit * 16.0 + pad * 2.0, total_h));
        let painter = ui.painter_at(outer_rect.expand(4.0));
        // Case: drop shadow, body, inner plate
        let mist = t().mist;
        if mist {
            // A misty slab: fog pane, cream hairline, darker water inside
            painter.rect(outer_rect, Rounding::same(18.0), t().plate_outer, Stroke::new(1.0_f32, t().plate_stroke));
            painter.rect_filled(outer_rect.shrink(9.0), Rounding::same(12.0), t().plate_inner);
        } else {
            painter.rect_filled(outer_rect.translate(Vec2::new(0.0, 4.0)), Rounding::same(16.0), Color32::from_black_alpha(90));
            painter.rect(outer_rect, Rounding::same(16.0), t().plate_outer, Stroke::new(1.0_f32, t().plate_stroke));
            painter.rect_filled(outer_rect.shrink(9.0), Rounding::same(10.0), t().plate_inner);
        }

        // Underglow preview (lighting tab only): approximates the zone colour, not the exact animation.
        let zone = state.function.zones[self.selected_zone];
        let glow_alpha = (zone.brightness_pct() as f32 / 100.0) * 0.85;
        let lit = show_glow && zone.mode != 0 && glow_alpha > 0.02; // mode 0 = Off
        let time = ui.input(|i| i.time) as f32;
        if lit && zone.colorful {
            ui.ctx().request_repaint_after(std::time::Duration::from_millis(33));
        }

        let origin = outer_rect.min + Vec2::new(pad, pad);
        let mut clicked_slot: Option<(usize, usize)> = None;

        for k in ZEN65_KEYS {
            let x0 = origin.x + k.x * unit + gap * 0.5;
            let y0 = origin.y + k.row as f32 * key_h + gap * 0.5;
            let w = k.w * unit - gap;
            let h = key_h - gap;
            let rect = Rect::from_min_size(Pos2::new(x0, y0), Vec2::new(w, h));
            let resp = ui.interact(rect, egui::Id::new(("zen_key", k.slot)), egui::Sense::click());

            let cur_code = state.key_layers[self.active_layer][k.slot];
            let def_code = state.default_layers[self.active_layer][k.slot];
            let is_custom_key = cur_code != def_code;
            let is_selected = self.selected_slot == k.slot;

            let led_idx = state.led_matrix.get(k.led_slot).copied().unwrap_or(0xFF) as usize;
            let led_rgb = if led_idx < LED_COUNT {
                state.key_colors[led_idx]
            } else {
                [0, 0, 0]
            };

            let has_led = show_custom_leds && led_idx < LED_COUNT && led_rgb != [0, 0, 0];
            let glow: Option<Color32> = if has_led {
                Some(Color32::from_rgb(led_rgb[0], led_rgb[1], led_rgb[2]))
            } else if lit && !show_custom_leds {
                Some(if zone.colorful {
                    let hue = (k.x / 16.0 + time * 0.08).fract();
                    egui::ecolor::Hsva::new(hue, 0.9, 1.0, 1.0).into()
                } else {
                    Color32::from_rgb(zone.r, zone.g, zone.b)
                })
            } else {
                None
            };

            // Is the real key held? Match by what FN0 sends, so remapped keys still light the right cap.
            let base = state.key_layers[0][k.slot];
            let real_down = base[0] == 0x10
                && ((base[1] == 0 && base[2] != 0 && self.held_keys.contains(&base[2]))
                    || (base[2] == 0 && base[1] != 0 && (base[1] | base[1] >> 4) & self.held_mods != 0));
            let ctx = ui.ctx().clone();
            let hover_t = ctx.animate_bool(egui::Id::new(("zen_hover", k.slot)), resp.hovered());
            let down_t = ctx.animate_bool_with_time(
                egui::Id::new(("zen_down", k.slot)),
                real_down || resp.is_pointer_button_down_on(),
                0.07,
            );
            // Lift on hover, sink when pressed (pixels)
            let depth = 6.0 - 4.0 * down_t + 1.0 * hover_t * (1.0 - down_t);
            let kr = if mist { 9.0 } else { 8.0 };

            // Contact shadow under the cap, shorter when pressed
            if mist {
                let sh = egui::epaint::Shadow { offset: Vec2::new(0.0, 4.0 - 2.5 * down_t), blur: 10.0, spread: 0.0, color: Color32::from_black_alpha(80) };
                painter.add(sh.as_shape(rect, Rounding::same(kr)));
            } else {
                painter.rect_filled(rect.translate(Vec2::new(0.0, 2.0 + depth * 0.4)), Rounding::same(8.0), Color32::from_black_alpha((70.0 + 30.0 * (1.0 - down_t)) as u8));
            }

            // Light bleeding from under the keycap (+ a flash while pressed)
            if let Some(g) = glow {
                let a = if has_led { 0.9 } else { glow_alpha };
                for (grow, alpha) in [(5.0, 0.08), (2.5, 0.20), (0.5, 0.42)] {
                    painter.rect_filled(rect.expand(grow + down_t * 2.0), Rounding::same(9.0), g.gamma_multiply((alpha + down_t * 0.15) * a));
                }
            }
            if down_t > 0.01 {
                if mist {
                    // Cream halo, like moonlight caught on the pebble
                    let halo = egui::epaint::Shadow { offset: Vec2::ZERO, blur: 18.0, spread: 1.0, color: t().accent.gamma_multiply(0.45 * down_t) };
                    painter.add(halo.as_shape(rect, Rounding::same(kr)));
                } else {
                    let flash = if t().moss { t().bg_app } else { t().accent };
                    painter.rect_filled(rect.expand(3.0 + 3.0 * down_t), Rounding::same(10.0), flash.gamma_multiply(0.25 * down_t));
                }
            }

            // Keycap: skirt (dark at the bottom), sculpted top face, sheen, bright rim
            let skirt = Rect::from_min_max(rect.min + Vec2::new(0.0, 6.0 - depth), rect.max);
            if !mist {
                painter.rect_filled(skirt, Rounding::same(7.0), t().key_side);
                painter.rect_filled(
                    Rect::from_min_max(Pos2::new(skirt.left(), skirt.center().y), skirt.max),
                    Rounding { nw: 0.0, ne: 0.0, sw: 7.0, se: 7.0 },
                    Color32::from_black_alpha(60),
                );
            }
            let mut face_col = mix(t().key_face, t().key_face_hover, hover_t);
            if let Some(g) = glow {
                face_col = mix(face_col, g, if has_led { 0.35 } else { 0.12 * glow_alpha });
            }
            let overridden = is_custom_key && !show_glow;
            if overridden {
                face_col = mix(face_col, t().violet, 0.22);
            }
            if is_selected {
                face_col = mix(face_col, if t().moss { t().key_side } else { t().accent }, 0.25);
            }
            face_col = mix(face_col, mix(t().accent, Color32::WHITE, 0.3), 0.35 * down_t);
            let top = skirt.top();
            let face = if mist {
                // Frosted glass cap: light catches the top edge, body fades darker toward the base
                let face = rect.translate(Vec2::new(0.0, 1.5 * down_t - 1.0 * hover_t * (1.0 - down_t)));
                let round = Rounding::same(kr);
                crate::fx::rounded_vgrad(&painter, face, round, mix(face_col, Color32::WHITE, 0.08 + 0.06 * hover_t), mix(face_col, t().key_side, 0.6));
                painter.line_segment(
                    [face.left_top() + Vec2::new(kr, 1.0), face.right_top() + Vec2::new(-kr, 1.0)],
                    Stroke::new(1.0_f32, Color32::from_white_alpha((38.0 + 30.0 * hover_t) as u8)),
                );
                painter.rect_stroke(face, round, Stroke::new(1.0_f32, Color32::from_white_alpha((16.0 + 22.0 * hover_t) as u8)));
                face.shrink(2.0)
            } else {
                let face = Rect::from_min_max(
                    Pos2::new(rect.left() + 4.0, top + 1.5),
                    Pos2::new(rect.right() - 4.0, rect.bottom() - depth - 1.0),
                );
                painter.rect_filled(face, Rounding::same(6.0), face_col);
                face
            };
            // Sheen on the upper half: makes the cap read as slightly concave/glossy
            if !mist { vgrad(
                &painter,
                Rect::from_min_max(face.min + Vec2::new(5.0, 1.0), Pos2::new(face.max.x - 5.0, face.center().y)),
                Color32::from_white_alpha((9.0 + 8.0 * hover_t) as u8),
                Color32::TRANSPARENT,
            );
            painter.line_segment(
                [face.left_top() + Vec2::new(5.0, 0.5), face.right_top() + Vec2::new(-5.0, 0.5)],
                Stroke::new(1.0_f32, mix(t().key_highlight, Color32::WHITE, 0.15 + hover_t * 0.25)),
            ); }
            // Ring for the selected key: must stand out on the plate (Moss's accent is the plate colour)
            let ring = if t().moss { t().bg_app } else { t().accent };
            if is_selected {
                painter.rect_stroke(rect.expand(1.5), Rounding::same(kr + 1.0), Stroke::new(2.0_f32, ring));
            } else if is_custom_key {
                painter.rect_stroke(rect, Rounding::same(kr - 1.0), Stroke::new(1.2_f32, t().violet));
            }

            let top_label = k.label;
            let bind_label = format_keycode(cur_code);
            let show_bind = bind_label != top_label && bind_label != "—";
            let label_col = if let (Some(g), false) = (glow, has_led) { mix(t().text, g, 0.25) } else { t().text };
            let size = if top_label.chars().count() <= 2 { 14.0 } else { 11.5 };
            let fw = face.width() - 8.0;
            if overridden {
                // Changed key: what it does NOW, big; the original key name small in the corner
                fit_text(&painter, face.left_top() + Vec2::new(5.0, 3.0), egui::Align2::LEFT_TOP, top_label, fw - 10.0, 9.0, 7.0, t().muted);
                let bsize = if bind_label.chars().count() <= 2 { 14.0 } else { 11.5 };
                fit_text(&painter, face.center() + Vec2::new(0.0, 4.0), egui::Align2::CENTER_CENTER, &bind_label, fw, bsize, 7.5, t().violet_text);
            } else {
                let center = face.center() - Vec2::new(0.0, if show_bind { 6.0 } else { 0.0 });
                fit_text(&painter, center, egui::Align2::CENTER_CENTER, top_label, fw, size, 8.0, label_col);
            }
            if show_bind && !overridden {
                let c = if is_custom_key { t().violet } else { t().accent };
                fit_text(&painter, Pos2::new(face.center().x, face.bottom() - 4.0), egui::Align2::CENTER_BOTTOM, &bind_label, fw, 10.0, 7.0, c);
            }
            if is_custom_key {
                painter.circle_filled(Pos2::new(face.right() - 5.0, face.top() + 5.0), 2.5, t().violet);
            }
            // Fn guide on FN0: what Fn + this key does, as a small side legend (like printed keycaps)
            let mut fn_tip = None;
            if self.active_layer == 0 && !overridden && !show_bind {
                let fn_code = state.key_layers[1][k.slot];
                let fn_label = format_keycode(fn_code);
                if fn_code != cur_code && fn_label != "—" && fn_label != top_label {
                    fit_text(&painter, face.right_bottom() - Vec2::new(4.0, 2.0), egui::Align2::RIGHT_BOTTOM, &fn_label, fw - 4.0, 8.5, 6.5, t().muted);
                    fn_tip = Some(match describe(&fn_label) {
                        Some(d) => format!("Fn + {top_label}: {d}"),
                        None => format!("Fn + {top_label}: {fn_label}"),
                    });
                }
            }
            let resp = match fn_tip {
                Some(tip) => resp.on_hover_text(tip),
                None => resp,
            };

            if resp.clicked() {
                clicked_slot = Some((k.slot, k.led_slot));
            }
        }

        if let Some((slot, led_slot)) = clicked_slot {
            self.selected_slot = slot;
            if show_custom_leds {
                if let Some(st) = self.state.as_mut() {
                    let led_idx = st.led_matrix.get(led_slot).copied().unwrap_or(0xFF) as usize;
                    if led_idx < MATRIX_SLOTS {
                        st.key_colors[led_idx] = self.paint_color;
                        self.apply_key_colors();
                    }
                }
            }
        }
    }

    fn render_light_tab(&mut self, ui: &mut egui::Ui) {
        let is_custom_mode = self
            .state
            .as_ref()
            .map(|s| s.function.zones[self.selected_zone].mode == 0xFD)
            .unwrap_or(false);

        self.render_keyboard_canvas(ui, is_custom_mode, true);
        ui.add_space(14.0);

        let Some(state) = self.state.as_mut() else {
            return;
        };

        let mut trigger_apply_fn = false;
        let mut trigger_debounced = false;
        let mut trigger_paint_all = false;
        let mut trigger_clear_all = false;

        ui.columns(2, |cols| {
            // Left: effect grid
            card().show(&mut cols[0], |ui| {
                ui.horizontal(|ui| {
                    section_title(ui, "Effect");
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.checkbox(&mut self.sync_all_zones, RichText::new("All zones").size(12.5).color(t().muted));
                    });
                });
                ui.add_space(8.0);
                let cur_mode = state.function.zones[self.selected_zone].mode;
                let z = state.function.zones[self.selected_zone];
                if let Some(m) = effect_cards(ui, cur_mode, Color32::from_rgb(z.r, z.g, z.b), z.colorful, self.tab_changed_at) {
                    if self.sync_all_zones {
                        for z in &mut state.function.zones {
                            z.mode = m;
                        }
                    } else {
                        state.function.zones[self.selected_zone].mode = m;
                    }
                    trigger_apply_fn = true;
                }
            });

            // Right: brightness, speed, colour
            card().show(&mut cols[1], |ui| {
                let mut zone = state.function.zones[self.selected_zone];
                ui.spacing_mut().slider_width = (ui.available_width() - 70.0).max(120.0);

                section_title(ui, "Brightness");
                let mut pct = zone.brightness_pct();
                if ui.add(egui::Slider::new(&mut pct, 0..=100).suffix("%")).changed() {
                    zone.set_brightness_pct(pct);
                    trigger_debounced = true;
                }
                ui.add_space(6.0);

                section_title(ui, "Speed");
                // Display 1 (slow) .. 6 (fast); keyboard stores it inverted 6..1
                let mut ui_speed = 7u8.saturating_sub(zone.speed.clamp(1, 6));
                if ui.add(egui::Slider::new(&mut ui_speed, 1..=6).show_value(false)).changed() {
                    zone.speed = 7u8.saturating_sub(ui_speed);
                    trigger_debounced = true;
                }
                ui.horizontal(|ui| {
                    ui.label(RichText::new("Slow").size(11.5).color(t().muted));
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.add_space(62.0);
                        ui.label(RichText::new("Fast").size(11.5).color(t().muted));
                    });
                });
                ui.add_space(6.0);

                section_title(ui, "Color");
                ui.add_space(4.0);
                {
                    ui.horizontal_wrapped(|ui| {
                        ui.spacing_mut().item_spacing.x = 10.0;
                        // First swatch = rainbow (the effect's own colours); any other swatch = one fixed colour
                        let (r, resp) = ui.allocate_exact_size(Vec2::splat(28.0), egui::Sense::click());
                        let hov = ui.ctx().animate_bool(resp.id, resp.hovered());
                        if zone.colorful {
                            ui.painter().circle_stroke(r.center(), 15.5, Stroke::new(2.0_f32, if t().moss { t().accent } else { Color32::WHITE }));
                        }
                        let rad = 11.0 + hov * 1.5;
                        let mut m = egui::Mesh::default();
                        m.colored_vertex(r.center(), Color32::from_gray(235));
                        for i in 0..=36 {
                            let a = i as f32 / 36.0;
                            m.colored_vertex(r.center() + Vec2::angled(a * std::f32::consts::TAU) * rad, egui::ecolor::Hsva::new(a, 0.85, 1.0, 1.0).into());
                            if i > 0 {
                                m.add_triangle(0, i, i + 1);
                            }
                        }
                        ui.painter().add(m);
                        if resp.on_hover_text("Rainbow: the effect's own colours").on_hover_cursor(egui::CursorIcon::PointingHand).clicked() && !zone.colorful {
                            zone.colorful = true;
                            trigger_apply_fn = true;
                        }
                        for sw in SWATCHES {
                            let c = Color32::from_rgb(sw[0], sw[1], sw[2]);
                            let (r, resp) = ui.allocate_exact_size(Vec2::splat(28.0), egui::Sense::click());
                            let selected = !zone.colorful && [zone.r, zone.g, zone.b] == *sw;
                            let hov = ui.ctx().animate_bool(resp.id, resp.hovered());
                            if selected {
                                ui.painter().circle_stroke(r.center(), 15.5, Stroke::new(2.0_f32, if t().moss { t().accent } else { Color32::WHITE }));
                            }
                            ui.painter().circle(r.center(), 11.0 + hov * 1.5, c, Stroke::new(1.0_f32, Color32::from_white_alpha(40)));
                            if resp.on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
                                zone.r = sw[0];
                                zone.g = sw[1];
                                zone.b = sw[2];
                                zone.colorful = false;
                                self.paint_color = *sw;
                                trigger_apply_fn = true;
                            }
                        }
                        let mut rgb = [zone.r, zone.g, zone.b];
                        if ui.color_edit_button_srgb(&mut rgb).on_hover_text("Pick any colour").changed() {
                            [zone.r, zone.g, zone.b] = rgb;
                            zone.colorful = false;
                            self.paint_color = rgb;
                            trigger_debounced = true;
                        }
                        let hex = if zone.colorful { "Rainbow".to_owned() } else { format!("#{:02X}{:02X}{:02X}", zone.r, zone.g, zone.b) };
                        ui.label(RichText::new(hex).monospace().size(12.0).color(t().muted));
                    });
                }

                if self.sync_all_zones {
                    for z in &mut state.function.zones {
                        *z = zone;
                    }
                } else {
                    state.function.zones[self.selected_zone] = zone;
                }

                if zone.mode == 0xFD {
                    ui.add_space(8.0);
                    ui.separator();
                    ui.label(RichText::new("Custom: click keys above to paint them").strong().color(t().violet));
                    ui.horizontal(|ui| {
                        ui.label("Brush");
                        ui.color_edit_button_srgb(&mut self.paint_color);
                        if ui.add(ghost_btn("Paint all")).clicked() {
                            trigger_paint_all = true;
                        }
                        if ui.add(ghost_btn("Clear all")).clicked() {
                            trigger_clear_all = true;
                        }
                    });
                }
            });
        });

        if trigger_apply_fn {
            self.pending_apply = None;
            self.apply_function();
        } else if trigger_debounced {
            self.pending_apply = Some(std::time::Instant::now());
        }
        if trigger_paint_all {
            if let Some(st) = self.state.as_mut() {
                for i in 0..LED_COUNT {
                    st.key_colors[i] = self.paint_color;
                }
            }
            self.apply_key_colors();
        }
        if trigger_clear_all {
            if let Some(st) = self.state.as_mut() {
                for c in &mut st.key_colors {
                    *c = [0, 0, 0];
                }
            }
            self.apply_key_colors();
        }
    }

    fn render_keys_tab(&mut self, ui: &mut egui::Ui) {
        let Some(st) = self.state.as_ref() else { return };
        let layer = self.active_layer;
        let changes = (0..MATRIX_SLOTS)
            .filter(|&s| ZEN65_KEYS.iter().any(|k| k.slot == s) && st.key_layers[layer][s] != st.default_layers[layer][s])
            .count();
        let cur_code = st.key_layers[layer][self.selected_slot];
        let def_code = st.default_layers[layer][self.selected_slot];
        let key_name = ZEN65_KEYS.iter().find(|k| k.slot == self.selected_slot).map(|k| k.label).unwrap_or("Key");
        let macro_names: Vec<String> = st.macros.iter().map(|m| m.name.clone()).collect();

        // One compact toolbar: layer switch | legend | selected key + resets
        let mut new_code: Option<[u8; 3]> = None;
        let mut reset_layer = false;
        let changed = cur_code != def_code;
        ui.horizontal(|ui| {
            section_title(ui, "Layer");
            for l in 0..4usize {
                if ui.add_sized([54.0, 32.0], chip(&format!("FN{l}"), self.active_layer == l)).clicked() {
                    self.active_layer = l;
                }
            }
            ui.add_space(14.0);
            let dot = |ui: &mut egui::Ui, c: Color32, text: String, tip: &str| {
                let (r, _) = ui.allocate_exact_size(Vec2::splat(10.0), egui::Sense::hover());
                ui.painter().circle_filled(r.center(), 4.0, c);
                ui.label(RichText::new(text).size(12.5).color(t().muted)).on_hover_text(tip);
            };
            dot(ui, t().accent, "Built-in".into(), "Orange labels: what the key does on this layer by default");
            dot(ui, t().violet, format!("Changed ({changes})"), "Violet keys: you changed what they do");

            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui.add(ghost_btn(&format!("Reset FN{layer}"))).on_hover_text("Restore every key on this layer to its default").clicked() {
                    reset_layer = true;
                }
                if ui.add_enabled(changed, ghost_btn("↺")).on_hover_text("Reset the selected key to its default").clicked() {
                    new_code = Some(def_code);
                }
                // Selected-key pill
                let col = if changed { t().violet } else { t().accent };
                egui::Frame::none()
                    .fill(t().card_fill)
                    .stroke(Stroke::new(1.0_f32, if t().moss { t().card_stroke } else { Color32::from_white_alpha(22) }))
                    .rounding(Rounding::same(10.0))
                    .inner_margin(egui::Margin::symmetric(12.0, 6.0))
                    .show(ui, |ui| {
                        // One label built from coloured runs, so it sizes to its text in any layout
                        let mut job = egui::text::LayoutJob::default();
                        let fmt = |c: Color32| egui::TextFormat { font_id: FontId::proportional(13.5), color: c, ..Default::default() };
                        job.append(key_name, 0.0, fmt(t().text));
                        job.append("  →  ", 0.0, fmt(t().muted));
                        job.append(&format_keycode(cur_code), 0.0, fmt(col));
                        ui.label(job).on_hover_text(if changed { format!("Changed. Default: {}", format_keycode(def_code)) } else { "Default".to_owned() });
                    });
            });
        });

        ui.add_space(8.0);
        self.render_keyboard_canvas(ui, false, false);
        ui.add_space(10.0);

        // Picker sources
        let kb = picker::keyboard();
        let media = picker::media();
        let func = picker::function();
        let mac = picker::macros(&macro_names);
        let mouse_sec = vec![picker::Section {
            title: "",
            keys: MOUSE_KEYS
                .iter()
                .map(|(l, c)| picker::PadKey { label: l.trim_start_matches("Mouse ").to_owned(), code: *c, x: 0.0, y: 0.0, w: 1.0, keywords: "mouse click button" })
                .collect(),
        }];
        let q = self.key_search.clone();

        ui.horizontal(|ui| {
            for (sub, name, secs) in [
                (KeySubTab::Keyboard, "Keyboard", &kb),
                (KeySubTab::Combo, "Shortcut", &kb),
                (KeySubTab::Media, "Media", &media),
                (KeySubTab::Mouse, "Mouse", &mouse_sec),
                (KeySubTab::Function, "Keyboard functions", &func),
                (KeySubTab::Macro, "Macros", &mac),
            ] {
                let label = if q.trim().is_empty() { name.to_owned() } else { format!("{name}  {}", picker::count_matches(secs, &q)) };
                if ui.add(chip(&label, self.key_subtab == sub)).clicked() {
                    self.key_subtab = sub;
                }
            }
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if !self.key_search.is_empty() && ui.add(ghost_btn("×")).clicked() {
                    self.key_search.clear();
                }
                ui.add(
                    egui::TextEdit::singleline(&mut self.key_search)
                        .id_salt("key_search") // stable id: the clear button appearing must not steal focus
                        .hint_text("🔍  Search keys — vol, f5, play…")
                        .desired_width(300.0)
                        .margin(Vec2::new(10.0, 7.0)),
                );
            });
        });
        ui.add_space(8.0);

        card().show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            let q = q.as_str();
            match self.key_subtab {
                KeySubTab::Keyboard => {
                    new_code = picker::render(ui, "kb", &kb, q, cur_code, &|_| true).or(new_code);
                }
                KeySubTab::Combo => {
                    ui.horizontal(|ui| {
                        ui.label(RichText::new("1. Hold").color(t().muted));
                        for (bit, name) in [(0x01u8, "Ctrl"), (0x02, "Shift"), (0x04, "Alt"), (0x08, "Win"), (0x10, "Right Ctrl"), (0x20, "Right Shift")] {
                            if ui.add(chip(name, self.combo_mods & bit != 0)).clicked() {
                                self.combo_mods ^= bit;
                            }
                        }
                        ui.add_space(12.0);
                        ui.label(RichText::new("2. then pick a key below").color(t().muted));
                    });
                    ui.add_space(8.0);
                    let mods = self.combo_mods;
                    let current = if cur_code[0] == 0x10 && cur_code[1] == mods { [0x10, 0, cur_code[2]] } else { [0xFF; 3] };
                    // Only plain keys can be combined with modifiers
                    if let Some(c) = picker::render(ui, "combo", &kb, q, current, &|k| k.code[1] == 0 && k.code[2] != 0) {
                        if mods != 0 {
                            new_code = Some([0x10, mods, c[2]]);
                        }
                    }
                    if mods == 0 {
                        ui.label(RichText::new("Choose at least one modifier first.").color(t().muted));
                    }
                }
                KeySubTab::Media => new_code = picker::render(ui, "media", &media, q, cur_code, &|_| true).or(new_code),
                KeySubTab::Mouse => new_code = picker::mouse(ui, q, cur_code).or(new_code),
                KeySubTab::Function => new_code = picker::render(ui, "fn", &func, q, cur_code, &|_| true).or(new_code),
                KeySubTab::Macro => {
                    if macro_names.is_empty() {
                        ui.label(RichText::new("No macros yet. Create one in the Macros tab, then assign it here.").color(t().muted));
                    } else {
                        new_code = picker::render(ui, "mac", &mac, q, cur_code, &|_| true).or(new_code);
                    }
                }
            }
        });

        if reset_layer {
            if let Some(st) = self.state.as_mut() {
                st.key_layers[self.active_layer] = st.default_layers[self.active_layer].clone();
            }
            self.apply_layer(self.active_layer);
        } else if let Some(code) = new_code {
            if let Some(st) = self.state.as_mut() {
                st.key_layers[self.active_layer][self.selected_slot] = code;
            }
            self.apply_layer(self.active_layer);
        }
    }

    fn render_macro_tab(&mut self, ui: &mut egui::Ui) {
        let Some(state) = self.state.as_mut() else {
            return;
        };
        let mut trigger_write = false;

        ui.columns(2, |cols| {
            card().show(&mut cols[0], |ui| {
                    ui.horizontal(|ui| {
                        ui.label(RichText::new("MACROS").strong().size(11.5).color(t().muted));
                        if ui.add(ghost_btn("+ New")).clicked() {
                            let idx = state.macros.len();
                            state.macros.push(MacroItem {
                                name: format!("M{idx}"),
                                actions: Vec::new(),
                            });
                            self.selected_macro = idx;
                        }
                        if !state.macros.is_empty() && ui.add(ghost_btn("Delete")).clicked() {
                            let idx = self.selected_macro.min(state.macros.len() - 1);
                            state.macros.remove(idx);
                            if self.selected_macro > 0 {
                                self.selected_macro -= 1;
                            }
                        }
                    });
                    ui.separator();
                    for i in 0..state.macros.len() {
                        let active = self.selected_macro == i;
                        let label = format!("{} ({} steps)", state.macros[i].name, state.macros[i].actions.len());
                        if ui.selectable_label(active, label).clicked() {
                            self.selected_macro = i;
                        }
                    }
                    ui.add_space(12.0);
                    if ui
                        .add(primary_btn("Save macros to keyboard"))
                        .clicked() {
                        trigger_write = true;
                    }
                });

            card().show(&mut cols[1], |ui| {
                    if let Some(m) = state.macros.get_mut(self.selected_macro) {
                        ui.label(RichText::new(format!("Edit {}", m.name)).strong().size(14.0));
                        ui.horizontal(|ui| {
                            egui::ComboBox::from_label("Key")
                                .selected_text(BASIC_KEYS[self.new_action_key_idx].0)
                                .show_ui(ui, |ui| {
                                    for (idx, (name, code)) in BASIC_KEYS.iter().enumerate() {
                                        if code[1] == 0 && code[2] != 0 {
                                            ui.selectable_value(&mut self.new_action_key_idx, idx, *name);
                                        }
                                    }
                                });
                            ui.add(egui::DragValue::new(&mut self.new_action_delay_ms).range(0..=5000).suffix(" ms"));
                            if ui.add(ghost_btn("+ Add key")).clicked() {
                                let usage = BASIC_KEYS[self.new_action_key_idx].1[2];
                                m.actions.push(MacroAction {
                                    delay_ms: self.new_action_delay_ms,
                                    is_press: true,
                                    action_type: 0,
                                    hid_usage: usage,
                                });
                                m.actions.push(MacroAction {
                                    delay_ms: self.new_action_delay_ms,
                                    is_press: false,
                                    action_type: 0,
                                    hid_usage: usage,
                                });
                            }
                        });
                        ui.separator();
                        let mut remove_idx = None;
                        egui::ScrollArea::vertical().max_height(260.0).show(ui, |ui| {
                            for (i, a) in m.actions.iter_mut().enumerate() {
                                ui.horizontal(|ui| {
                                    let kname = BASIC_KEYS
                                        .iter()
                                        .find(|(_, c)| c[0] == 0x10 && c[1] == 0 && c[2] == a.hid_usage)
                                        .map(|(n, _)| *n)
                                        .unwrap_or("?");
                                    ui.label(format!(
                                        "{i:2}. {} {kname}",
                                        if a.is_press { "DOWN" } else { "UP  " }
                                    ));
                                    ui.add(egui::DragValue::new(&mut a.delay_ms).range(0..=10000).suffix(" ms"));
                                    if ui.small_button("✕").clicked() {
                                        remove_idx = Some(i);
                                    }
                                });
                            }
                        });
                        if let Some(i) = remove_idx {
                            m.actions.remove(i);
                        }
                    } else {
                        ui.label("Select or add a macro on the left.");
                    }
                });
        });

        if trigger_write {
            self.apply_macros();
        }
    }

    fn render_other_tab(&mut self, ui: &mut egui::Ui) {
        let Some(state) = self.state.as_mut() else {
            return;
        };
        let mut trigger = false;
        let mut debounced = false;

        fn row(ui: &mut egui::Ui, title: &str, desc: &str, right: impl FnOnce(&mut egui::Ui)) {
            ui.horizontal(|ui| {
                ui.vertical(|ui| {
                    ui.spacing_mut().item_spacing.y = 2.0;
                    ui.label(RichText::new(title).size(14.5).color(t().text));
                    ui.label(RichText::new(desc).size(12.0).color(t().muted));
                });
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), right);
            });
            ui.add_space(4.0);
            ui.separator();
            ui.add_space(4.0);
        }

        let f = &mut state.function;
        ui.columns(2, |cols| {
            card().show(&mut cols[0], |ui| {
                section_title(ui, "Typing");
                ui.add_space(6.0);
                row(ui, "Mac mode", "Swap Win/Alt layout for macOS", |ui| trigger |= toggle(ui, &mut f.mac_mode).changed());
                row(ui, "Win lock", "Disable the Windows key (good for gaming)", |ui| trigger |= toggle(ui, &mut f.win_lock).changed());
                row(ui, "WASD ↔ arrows", "Use WASD as arrow keys", |ui| trigger |= toggle(ui, &mut f.wasd_swap).changed());
                row(ui, "Full N-key rollover", "Every key registers, even many at once", |ui| trigger |= toggle(ui, &mut f.anti_ghosting).changed());
            });
            cols[0].add_space(12.0);
            card().show(&mut cols[0], |ui| {
                section_title(ui, "Theme");
                ui.add_space(6.0);
                let prefs = &mut self.prefs;
                row(ui, "Theme", theme::THEMES[prefs.theme.min(theme::THEMES.len() - 1)].blurb, |ui| {
                    for (i, th) in theme::THEMES.iter().enumerate().rev() {
                        if ui.add(chip(th.name, prefs.theme == i)).clicked() && prefs.theme != i {
                            prefs.theme = i;
                            theme::set(i);
                            Self::apply_visuals(ui.ctx());
                            prefs.save(); // app-only setting, nothing is sent to the keyboard
                        }
                    }
                });
                let (anim, anim_tip) = if t().moss {
                    ("Falling leaves", "A few leaves drift down the page; click for a dewdrop and a breath of wind")
                } else if t().mist {
                    ("Fireflies", "Fireflies drift over the moonlit lake; click to scatter them")
                } else {
                    ("Starfield background", "Falling stars behind the app; click to send a shockwave")
                };
                row(ui, anim, anim_tip, |ui| {
                    if toggle(ui, &mut prefs.starfield).changed() {
                        prefs.save(); // app-only setting, nothing is sent to the keyboard
                    }
                });
            });
            card().show(&mut cols[1], |ui| {
                section_title(ui, "Response & power");
                ui.add_space(6.0);
                ui.label(RichText::new("Key sensitivity").size(14.5));
                ui.spacing_mut().slider_width = (ui.available_width() - 60.0).max(120.0);
                if ui.add(egui::Slider::new(&mut f.key_sensitivity, 0..=3).show_value(false)).changed() {
                    debounced = true;
                }
                ui.horizontal(|ui| {
                    ui.label(RichText::new("Fastest").size(11.5).color(t().muted));
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.add_space(52.0);
                        ui.label(RichText::new("Most stable").size(11.5).color(t().muted));
                    });
                });
                ui.add_space(10.0);
                let mut s1_min = (f.stage1_sleep_sec / 60).max(1);
                let mut s2_min = (f.stage2_sleep_sec / 60).max(1);
                row(ui, "Lights off after", "Idle time before the backlight turns off", |ui| {
                    if ui.add(egui::DragValue::new(&mut s1_min).range(1..=120).suffix(" min")).changed() {
                        f.stage1_sleep_sec = s1_min * 60;
                        debounced = true;
                    }
                });
                row(ui, "Deep sleep after", "Idle time before the keyboard sleeps", |ui| {
                    if ui.add(egui::DragValue::new(&mut s2_min).range(1..=120).suffix(" min")).changed() {
                        f.stage2_sleep_sec = s2_min * 60;
                        debounced = true;
                    }
                });
            });
        });

        if trigger {
            self.pending_apply = None;
            self.apply_function();
        } else if debounced {
            self.pending_apply = Some(std::time::Instant::now());
        }
    }

    fn render_log_tab(&mut self, ui: &mut egui::Ui) {
        egui::Frame::group(ui.style())
            .fill(t().key_side)
            .rounding(Rounding::same(8.0))
            .inner_margin(12.0)
            .show(ui, |ui| {
                ui.label(RichText::new("Recent HID Packet Trace (read-only view)").strong());
                ui.separator();
                let Some(client) = self.client.as_ref() else {
                    ui.label("Not connected.");
                    return;
                };
                egui::ScrollArea::vertical().max_height(460.0).show(ui, |ui| {
                    for e in client.logs.iter().rev() {
                        ui.label(
                            RichText::new(format!(
                                "[{} {}] cmd=0x{:02X} off=0x{:04X} len={:2}  {}",
                                e.ts_ms % 100_000, e.dir, e.cmd, e.offset, e.len, e.hex
                            ))
                            .monospace()
                            .size(11.5)
                            .color(if e.dir == "TX" { t().accent } else { t().text }),
                        );
                    }
                });
            });
    }
}

impl eframe::App for Zen65StudioApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        if let Some(dir) = self.snap_dir.clone() {
            let tabs = [
                (MainTab::Light, "ui_light.png"),
                (MainTab::Keys, "ui_keys.png"),
                (MainTab::Macro, "ui_macro.png"),
                (MainTab::Other, "ui_other.png"),
                (MainTab::Log, "ui_log.png"),
            ];
            let mut saved_img = None;
            ctx.input(|i| {
                for ev in &i.raw.events {
                    if let egui::Event::Screenshot { image, .. } = ev {
                        saved_img = Some(image.clone());
                    }
                }
            });
            if let Some(img) = saved_img {
                if let Some((_, fname)) = tabs.get(self.snap_step) {
                    let _ = std::fs::create_dir_all(&dir);
                    let rgba: Vec<u8> = img.pixels.iter().flat_map(|c| c.to_array()).collect();
                    let _ = image::save_buffer(
                        dir.join(fname),
                        &rgba,
                        img.width() as u32,
                        img.height() as u32,
                        image::ColorType::Rgba8,
                    );
                }
                self.snap_step += 1;
                self.snap_wait_frames = 0;
                if self.snap_step >= tabs.len() {
                    ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                }
            }
            if let Some((t, _)) = tabs.get(self.snap_step) {
                self.tab = *t;
                self.snap_wait_frames += 1;
                if self.snap_wait_frames == 3 {
                    ctx.send_viewport_cmd(egui::ViewportCommand::Screenshot);
                }
                ctx.request_repaint();
            }
        }

        // Flush debounced lighting/settings writes once the user stops dragging.
        if let Some(t) = self.pending_apply {
            if t.elapsed() >= APPLY_DEBOUNCE && !ctx.input(|i| i.pointer.any_down()) {
                self.pending_apply = None;
                self.apply_function();
            } else {
                ctx.request_repaint_after(std::time::Duration::from_millis(60));
            }
        }
        // Keyboard-side changes (Fn + key: effect, brightness, speed, Win lock…) aren't pushed to us,
        // so re-read the 64-byte settings block 4× a second (read-only, same read as on startup).
        // ponytail: polling; switch to device notifications if the firmware ever sends them.
        if self.snap_dir.is_none()
            && self.pending_apply.is_none()
            && self.last_sync.elapsed() >= std::time::Duration::from_millis(250)
            && self.last_write.elapsed() >= std::time::Duration::from_millis(800)
            && !ctx.input(|i| i.pointer.any_down())
        {
            self.last_sync = std::time::Instant::now();
            if let (Some(client), Some(state)) = (self.client.as_mut(), self.state.as_mut()) {
                if let Ok(f) = client.read_function() {
                    if f != state.function {
                        state.function = f;
                        self.set_ok("Updated from the keyboard.");
                    }
                }
            }
        }
        ctx.request_repaint_after(std::time::Duration::from_millis(250));
        // ponytail: packet log is a dev tool, hidden behind F12 instead of a tab.
        if ctx.input(|i| i.key_pressed(egui::Key::F12)) {
            self.tab = if self.tab == MainTab::Log { MainTab::Light } else { MainTab::Log };
        }

        let now = ctx.input(|i| i.time);

        // Real key presses → animate on-screen caps. Only while no text field is being edited.
        // We also swallow those key events so Space/Enter can't "click" a focused button
        // (that would send a write to the keyboard by accident).
        if !ctx.wants_keyboard_input() {
            ctx.input_mut(|i| {
                for ev in &i.events {
                    if let egui::Event::Key { key, physical_key, pressed, .. } = ev {
                        if let Some(u) = hid_usage(physical_key.unwrap_or(*key)) {
                            if *pressed {
                                self.held_keys.insert(u);
                            } else {
                                self.held_keys.remove(&u);
                            }
                        }
                    }
                }
                let m = i.modifiers;
                self.held_mods = (m.ctrl as u8) | (m.shift as u8) << 1 | (m.alt as u8) << 2;
                i.events.retain(|e| !matches!(e, egui::Event::Key { .. }));
            });
        }
        if ctx.input(|i| !i.focused) {
            self.held_keys.clear();
            self.held_mods = 0;
        }

        // Click feedback: Ember = ripple + shockwave pushing the stars; Moon Haze = rings on water
        let mist = theme::t().mist;
        let moss = theme::t().moss;
        let life = if mist || moss { 1.2 } else { 0.45 };
        if let Some(pos) = ctx.input(|i| if i.pointer.primary_pressed() { i.pointer.interact_pos() } else { None }) {
            self.ripples.push((pos, now));
            if self.prefs.starfield {
                if mist {
                    self.flies.scatter(pos)
                } else if theme::t().moss {
                    self.leaves.gust(pos)
                } else {
                    self.stars.shockwave(pos, now)
                }
            }
        }
        self.ripples.retain(|(_, t)| now - t < life);
        if !self.ripples.is_empty() {
            let p = ctx.layer_painter(egui::LayerId::new(egui::Order::Foreground, egui::Id::new("ripples")));
            for (pos, t) in &self.ripples {
                let k = ((now - t) / life) as f32;
                if mist {
                    crate::fx::water_ripple(&p, *pos, k);
                    continue;
                }
                if moss {
                    crate::fx::dew_ripple(&p, *pos, k);
                    continue;
                }
                let ease = 1.0 - (1.0 - k).powi(3);
                p.circle_stroke(*pos, 4.0 + 26.0 * ease, Stroke::new(2.0_f32 * (1.0 - k), theme::t().accent.gamma_multiply(0.8 * (1.0 - k))));
                p.circle_filled(*pos, 3.0 + 14.0 * ease, Color32::from_white_alpha((40.0 * (1.0 - k)) as u8));
            }
            ctx.request_repaint();
        }

        // Tab transition timing
        if self.tab != self.shown_tab {
            self.shown_tab = self.tab;
            self.tab_changed_at = now;
        }
        // Moon Haze: slower, calmer fade with no slide
        let tt = (((now - self.tab_changed_at) / if mist || moss { 0.5 } else { 0.25 }) as f32).clamp(0.0, 1.0);
        // Snapshot mode captures a few frames after switching, so skip the fade there.
        let tab_ease = if self.snap_dir.is_some() { 1.0 } else { 1.0 - (1.0 - tt).powi(3) };
        if tt < 1.0 {
            ctx.request_repaint();
        }

        self.render_status_bar(ctx);
        egui::CentralPanel::default()
            .frame(egui::Frame::central_panel(&ctx.style()).fill(t().bg_app).inner_margin(20.0))
            .show(ctx, |ui| {
                // Soft colour blobs behind the glass panels
                let r = ui.max_rect().expand(20.0);
                let bg = ui.painter();
                let th = t();
                if th.moss {
                    crate::fx::herbarium(bg, ctx.screen_rect());
                    if self.prefs.starfield {
                        self.leaves.update_and_paint(bg, ctx.screen_rect(), now);
                        ctx.request_repaint_after(std::time::Duration::from_millis(33));
                    }
                }
                if th.mist {
                    crate::fx::moonlit(bg, ctx.screen_rect(), now, self.prefs.starfield);
                    if self.prefs.starfield {
                        self.flies.update_and_paint(bg, ctx.screen_rect(), now);
                        ctx.request_repaint_after(std::time::Duration::from_millis(33)); // slow motion: 30 fps is plenty
                    }
                }
                for (c, center, rad) in if th.mist || th.moss { vec![] } else { vec![
                    (th.blobs[0], r.left_top() + Vec2::new(r.width() * 0.15, 90.0), 260.0),
                    (th.blobs[1], r.right_top() + Vec2::new(-r.width() * 0.12, r.height() * 0.45), 300.0),
                    (th.blobs[2], r.left_bottom() + Vec2::new(r.width() * 0.45, -40.0), 280.0),
                ] } {
                    // Many faint layers = smooth radial falloff without visible rings
                    for s in 0..40 {
                        let f = s as f32 / 40.0;
                        bg.circle_filled(center, rad * (1.0 - f * 0.95), c.gamma_multiply(th.blob_strength));
                    }
                }
                if self.prefs.starfield && !th.mist && !th.moss {
                    self.stars.update_and_paint(ui.painter(), ctx.screen_rect(), now);
                    crate::fx::keep_animating(ctx);
                }

                self.render_header(ui);
                ui.add_space(14.0);
                if self.state.is_none() {
                    ui.vertical_centered(|ui| {
                        ui.add_space(120.0);
                        ui.label(RichText::new("⌨").size(56.0).color(t().muted));
                        ui.label(RichText::new("Plug in your Zen65 with the USB cable").size(18.0).strong());
                        ui.label(RichText::new("Wireless (2.4G / Bluetooth) isn't supported for configuration yet.").color(t().muted));
                        ui.add_space(14.0);
                        if ui.add(primary_btn("Try again")).clicked() {
                            self.reconnect_and_read();
                        }
                    });
                    return;
                }
                // Fade + slide-up the new tab's content
                egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
                    ui.set_opacity(tab_ease);
                    ui.add_space(if mist || moss { 0.0 } else { 14.0 * (1.0 - tab_ease) });
                    match self.tab {
                        MainTab::Light => self.render_light_tab(ui),
                        MainTab::Keys => self.render_keys_tab(ui),
                        MainTab::Macro => self.render_macro_tab(ui),
                        MainTab::Other => self.render_other_tab(ui),
                        MainTab::Log => self.render_log_tab(ui),
                    }
                });
            });
    }
}
