use eframe::egui::{self, Color32, FontId, Pos2, Rect, RichText, Rounding, Stroke, Vec2};

use crate::hid_client::{DeviceState, Zen65Client};
use crate::layout::{
    format_keycode, BASIC_KEYS, FUNCTION_KEYS, LED_MODES, MEDIA_KEYS, MOUSE_KEYS, ZEN65_KEYS,
};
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

const ACCENT: Color32 = Color32::from_rgb(255, 112, 40);
const BG_APP: Color32 = Color32::from_rgb(13, 14, 19);
const BG_CARD: Color32 = Color32::from_rgb(21, 23, 30);
const BG_KEY: Color32 = Color32::from_rgb(34, 37, 48);
const BG_KEY_HOVER: Color32 = Color32::from_rgb(46, 50, 66);
const KEY_SIDE: Color32 = Color32::from_rgb(20, 22, 29);
const KEY_FACE: Color32 = Color32::from_rgb(40, 44, 57);
const KEY_FACE_HOVER: Color32 = Color32::from_rgb(54, 59, 77);
const KEY_HIGHLIGHT: Color32 = Color32::from_rgb(70, 76, 96);
const BORDER_SUBTLE: Color32 = Color32::from_rgb(38, 42, 55);
const TEXT_PRIMARY: Color32 = Color32::from_rgb(232, 235, 243);
const TEXT_MUTED: Color32 = Color32::from_rgb(130, 137, 156);
const CUSTOM_VIOLET: Color32 = Color32::from_rgb(167, 139, 250);
const OK_GREEN: Color32 = Color32::from_rgb(52, 211, 153);
const ERR_RED: Color32 = Color32::from_rgb(248, 113, 113);
/// ponytail: debounce for sliders/color picker so dragging doesn't flood the keyboard with writes.
const APPLY_DEBOUNCE: std::time::Duration = std::time::Duration::from_millis(300);

fn mix(a: Color32, b: Color32, t: f32) -> Color32 {
    let l = |x: u8, y: u8| (x as f32 + (y as f32 - x as f32) * t.clamp(0.0, 1.0)) as u8;
    Color32::from_rgb(l(a.r(), b.r()), l(a.g(), b.g()), l(a.b(), b.b()))
}

fn card() -> egui::Frame {
    egui::Frame::none()
        .fill(BG_CARD)
        .stroke(Stroke::new(1.0_f32, BORDER_SUBTLE))
        .rounding(Rounding::same(12.0))
        .inner_margin(16.0)
}

fn section_title(ui: &mut egui::Ui, text: &str) {
    ui.label(RichText::new(text.to_uppercase()).size(11.5).strong().color(TEXT_MUTED));
}

fn ghost_btn(text: &str) -> egui::Button<'static> {
    egui::Button::new(RichText::new(text.to_owned()).size(13.0).color(TEXT_PRIMARY))
        .fill(BG_CARD)
        .stroke(Stroke::new(1.0_f32, BORDER_SUBTLE))
        .rounding(Rounding::same(8.0))
        .min_size(Vec2::new(0.0, 32.0))
}

fn primary_btn(text: &str) -> egui::Button<'static> {
    egui::Button::new(RichText::new(text.to_owned()).size(13.5).strong().color(Color32::WHITE))
        .fill(ACCENT)
        .rounding(Rounding::same(8.0))
        .min_size(Vec2::new(0.0, 34.0))
}

/// iOS-style switch with an animated knob.
fn toggle(ui: &mut egui::Ui, on: &mut bool) -> egui::Response {
    let (rect, mut resp) = ui.allocate_exact_size(Vec2::new(40.0, 22.0), egui::Sense::click());
    if resp.clicked() {
        *on = !*on;
        resp.mark_changed();
    }
    let t = ui.ctx().animate_bool(resp.id, *on);
    let p = ui.painter();
    p.rect_filled(rect, Rounding::same(11.0), mix(BG_KEY_HOVER, ACCENT, t));
    let x = egui::lerp(rect.left() + 11.0..=rect.right() - 11.0, t);
    p.circle_filled(Pos2::new(x, rect.center().y), 8.0, Color32::WHITE);
    resp.on_hover_cursor(egui::CursorIcon::PointingHand)
}

fn chip(text: &str, active: bool) -> egui::Button<'static> {
    egui::Button::new(
        RichText::new(text.to_owned())
            .size(13.0)
            .color(if active { Color32::WHITE } else { TEXT_PRIMARY }),
    )
    .fill(if active { ACCENT } else { BG_KEY })
    .stroke(Stroke::new(1.0_f32, if active { ACCENT } else { BORDER_SUBTLE }))
    .rounding(Rounding::same(8.0))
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
}

impl Zen65StudioApp {
    pub fn new(cc: &eframe::CreationContext<'_>, snap_dir: Option<std::path::PathBuf>) -> Self {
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
        };
        app.reconnect_and_read();
        app
    }

    fn configure_theme(ctx: &egui::Context) {
        let mut visuals = egui::Visuals::dark();
        visuals.window_fill = BG_APP;
        visuals.panel_fill = BG_APP;
        visuals.extreme_bg_color = Color32::from_rgb(12, 13, 18);
        visuals.widgets.noninteractive.bg_fill = BG_CARD;
        visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0_f32, BORDER_SUBTLE);
        visuals.widgets.inactive.bg_fill = BG_KEY;
        visuals.widgets.inactive.bg_stroke = Stroke::new(1.0_f32, BORDER_SUBTLE);
        visuals.widgets.hovered.bg_fill = BG_KEY_HOVER;
        visuals.widgets.hovered.bg_stroke = Stroke::new(1.0_f32, ACCENT);
        visuals.widgets.active.bg_fill = ACCENT;
        visuals.selection.bg_fill = ACCENT;
        visuals.widgets.noninteractive.fg_stroke = Stroke::new(1.0_f32, TEXT_PRIMARY);
        visuals.widgets.inactive.fg_stroke = Stroke::new(1.0_f32, TEXT_PRIMARY);
        visuals.widgets.hovered.fg_stroke = Stroke::new(1.0_f32, Color32::WHITE);
        for w in [
            &mut visuals.widgets.inactive,
            &mut visuals.widgets.hovered,
            &mut visuals.widgets.active,
            &mut visuals.widgets.open,
        ] {
            w.rounding = Rounding::same(8.0);
            w.expansion = 0.0;
        }
        visuals.slider_trailing_fill = true;
        visuals.window_rounding = Rounding::same(12.0);
        visuals.selection.stroke = Stroke::new(1.0_f32, Color32::WHITE);
        ctx.set_visuals(visuals);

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

    fn render_header(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            // Logo mark: small orange keycap + wordmark
            let (r, _) = ui.allocate_exact_size(Vec2::new(30.0, 30.0), egui::Sense::hover());
            ui.painter().rect_filled(r, Rounding::same(8.0), mix(ACCENT, Color32::BLACK, 0.35));
            ui.painter().rect_filled(
                Rect::from_min_max(r.min + Vec2::new(3.0, 2.0), r.max - Vec2::new(3.0, 6.0)),
                Rounding::same(6.0),
                ACCENT,
            );
            ui.painter().text(r.center() - Vec2::new(0.0, 2.0), egui::Align2::CENTER_CENTER, "Z", FontId::proportional(15.0), Color32::WHITE);
            ui.add_space(4.0);
            ui.vertical(|ui| {
                ui.spacing_mut().item_spacing.y = 0.0;
                ui.label(RichText::new("Zen65 Studio").size(18.0).strong().color(TEXT_PRIMARY));
                let (txt, col) = match &self.state {
                    Some(st) => (format!("• Connected · USB · firmware {:04X}", st.basic_info.fw_rev), OK_GREEN),
                    None => ("• Not connected".to_owned(), ERR_RED),
                };
                ui.label(RichText::new(txt).size(11.5).color(col));
            });

            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui.add(ghost_btn("Restore…")).on_hover_text("Load a backup file and write it to the keyboard").clicked() {
                    self.restore_backup_dialog();
                }
                if ui.add(ghost_btn("Backup…")).on_hover_text("Save the keyboard's current config to a file").clicked() {
                    self.save_backup_dialog();
                }
                if self.initial_backup.is_some()
                    && ui
                        .add(ghost_btn("↺ Undo all"))
                        .on_hover_text("Restore the config the keyboard had when this app opened")
                        .clicked()
                {
                    if let Some(b) = self.initial_backup.clone() {
                        self.restore_from_backup(b, "initial session snapshot");
                    }
                }
                if ui.add(ghost_btn("⟳ Reload")).on_hover_text("Read the config again from the keyboard").clicked() {
                    self.refresh_from_keyboard();
                }
            });
        });

        ui.add_space(12.0);
        // Segmented tab bar
        egui::Frame::none()
            .fill(BG_CARD)
            .stroke(Stroke::new(1.0_f32, BORDER_SUBTLE))
            .rounding(Rounding::same(12.0))
            .inner_margin(4.0)
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 4.0;
                    for (t, label) in [
                        (MainTab::Light, "💡  Lighting"),
                        (MainTab::Keys, "⌨  Keys & Layers"),
                        (MainTab::Macro, "⏺  Macros"),
                        (MainTab::Other, "⚙  Settings"),
                    ] {
                        let active = self.tab == t;
                        let btn = egui::Button::new(
                            RichText::new(label)
                                .size(14.0)
                                .color(if active { Color32::WHITE } else { TEXT_MUTED }),
                        )
                        .fill(if active { ACCENT } else { Color32::TRANSPARENT })
                        .stroke(Stroke::NONE)
                        .rounding(Rounding::same(9.0));
                        if ui.add_sized([150.0, 34.0], btn).clicked() {
                            self.tab = t;
                        }
                    }
                });
            });
    }

    fn render_status_bar(&mut self, ctx: &egui::Context) {
        egui::TopBottomPanel::bottom("status")
            .frame(egui::Frame::none().fill(BG_CARD).inner_margin(egui::Margin::symmetric(16.0, 7.0)))
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    let (icon, col) = if self.status_is_err { ("⚠", ERR_RED) } else { ("✔", OK_GREEN) };
                    if !self.status_msg.is_empty() {
                        ui.label(RichText::new(icon).color(col).size(12.5));
                        ui.label(RichText::new(&self.status_msg).color(if self.status_is_err { ERR_RED } else { TEXT_MUTED }).size(12.5));
                    }
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        let txt = if self.pending_apply.is_some() {
                            "Saving to keyboard…"
                        } else if self.tab == MainTab::Macro {
                            "Macros are written when you press \"Save macros to keyboard\""
                        } else {
                            "Changes save to the keyboard automatically"
                        };
                        ui.label(RichText::new(txt).color(TEXT_MUTED).size(11.5));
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
        let unit = (avail_w - pad * 2.0) / 16.0;
        let key_h = unit.clamp(36.0, 58.0);
        let gap = 5.0;
        let total_h = 5.0 * key_h + pad * 2.0;

        let (outer_rect, _) = ui.allocate_exact_size(Vec2::new(avail_w, total_h), egui::Sense::hover());
        let painter = ui.painter_at(outer_rect.expand(4.0));
        // Case: drop shadow, body, inner plate
        painter.rect_filled(outer_rect.translate(Vec2::new(0.0, 4.0)), Rounding::same(16.0), Color32::from_black_alpha(90));
        painter.rect(outer_rect, Rounding::same(16.0), Color32::from_rgb(27, 29, 37), Stroke::new(1.0_f32, Color32::from_rgb(52, 56, 70)));
        painter.rect_filled(outer_rect.shrink(9.0), Rounding::same(10.0), Color32::from_rgb(10, 11, 15));

        // Underglow preview (lighting tab only): approximates the zone colour, not the exact animation.
        let zone = state.function.zones[self.selected_zone];
        let glow_alpha = (zone.brightness_pct() as f32 / 100.0) * 0.85;
        let lit = show_glow && glow_alpha > 0.02;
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

            let hover_t = ui.ctx().animate_bool(egui::Id::new(("zen_hover", k.slot)), resp.hovered());
            let press = if resp.is_pointer_button_down_on() { 1.5 } else { 0.0 };

            // Light bleeding from under the keycap
            if let Some(g) = glow {
                let a = if has_led { 0.9 } else { glow_alpha };
                for (grow, alpha) in [(4.0, 0.10), (2.0, 0.22), (0.5, 0.45)] {
                    painter.rect_filled(rect.expand(grow), Rounding::same(8.0), g.gamma_multiply(alpha * a));
                }
            }

            // Keycap: darker skirt, lighter top face, thin highlight on the top edge
            painter.rect_filled(rect, Rounding::same(7.0), KEY_SIDE);
            let mut face_col = mix(KEY_FACE, KEY_FACE_HOVER, hover_t);
            if let Some(g) = glow {
                face_col = mix(face_col, g, if has_led { 0.35 } else { 0.12 * glow_alpha });
            }
            if is_selected {
                face_col = mix(face_col, ACCENT, 0.25);
            }
            let face = Rect::from_min_max(
                rect.min + Vec2::new(3.5, 2.0 + press),
                rect.max - Vec2::new(3.5, 6.0 - press),
            );
            painter.rect_filled(face, Rounding::same(5.0), face_col);
            painter.line_segment(
                [face.left_top() + Vec2::new(5.0, 1.0), face.right_top() + Vec2::new(-5.0, 1.0)],
                Stroke::new(1.0_f32, mix(KEY_HIGHLIGHT, Color32::WHITE, hover_t * 0.2)),
            );
            if is_selected {
                painter.rect_stroke(rect.expand(1.5), Rounding::same(8.0), Stroke::new(2.0_f32, ACCENT));
            } else if is_custom_key {
                painter.rect_stroke(rect, Rounding::same(7.0), Stroke::new(1.2_f32, CUSTOM_VIOLET));
            }

            let top_label = k.label;
            let bind_label = format_keycode(cur_code);
            let show_bind = bind_label != top_label && bind_label != "—";
            let label_col = if let (Some(g), false) = (glow, has_led) { mix(TEXT_PRIMARY, g, 0.25) } else { TEXT_PRIMARY };
            let size = if top_label.chars().count() <= 2 { 14.0 } else { 11.5 };
            let center = face.center() - Vec2::new(0.0, if show_bind { 6.0 } else { 0.0 });
            painter.text(center, egui::Align2::CENTER_CENTER, top_label, FontId::proportional(size), label_col);
            if show_bind {
                painter.text(
                    Pos2::new(face.center().x, face.bottom() - 4.0),
                    egui::Align2::CENTER_BOTTOM,
                    bind_label,
                    FontId::proportional(10.0),
                    if is_custom_key { CUSTOM_VIOLET } else { ACCENT },
                );
            }
            if is_custom_key {
                painter.circle_filled(Pos2::new(face.right() - 5.0, face.top() + 5.0), 2.5, CUSTOM_VIOLET);
            }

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
                        ui.checkbox(&mut self.sync_all_zones, RichText::new("All zones").size(12.5).color(TEXT_MUTED));
                    });
                });
                ui.add_space(8.0);
                let cur_mode = state.function.zones[self.selected_zone].mode;
                let gap = 8.0;
                let bw = ((ui.available_width() - gap * 3.0) / 4.0).floor();
                egui::Grid::new("led_modes_grid").spacing([gap, gap]).show(ui, |ui| {
                    for (i, (m_val, m_name)) in LED_MODES.iter().enumerate() {
                        let label = if *m_val == 0xFD { "Custom" } else { m_name.trim_start_matches("Mode ") };
                        if ui.add_sized([bw, 36.0], chip(label, cur_mode == *m_val)).on_hover_text(*m_name).clicked() {
                            if self.sync_all_zones {
                                for z in &mut state.function.zones {
                                    z.mode = *m_val;
                                }
                            } else {
                                state.function.zones[self.selected_zone].mode = *m_val;
                            }
                            trigger_apply_fn = true;
                        }
                        if (i + 1) % 4 == 0 {
                            ui.end_row();
                        }
                    }
                });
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
                    ui.label(RichText::new("Slow").size(11.5).color(TEXT_MUTED));
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.add_space(62.0);
                        ui.label(RichText::new("Fast").size(11.5).color(TEXT_MUTED));
                    });
                });
                ui.add_space(6.0);

                ui.horizontal(|ui| {
                    section_title(ui, "Color");
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if toggle(ui, &mut zone.colorful).changed() {
                            trigger_apply_fn = true;
                        }
                        ui.label(RichText::new("Rainbow").size(12.5).color(TEXT_MUTED));
                    });
                });
                ui.add_space(4.0);
                ui.add_enabled_ui(!zone.colorful, |ui| {
                    ui.horizontal_wrapped(|ui| {
                        ui.spacing_mut().item_spacing.x = 10.0;
                        for sw in SWATCHES {
                            let c = Color32::from_rgb(sw[0], sw[1], sw[2]);
                            let (r, resp) = ui.allocate_exact_size(Vec2::splat(28.0), egui::Sense::click());
                            let selected = [zone.r, zone.g, zone.b] == *sw;
                            let hov = ui.ctx().animate_bool(resp.id, resp.hovered());
                            if selected {
                                ui.painter().circle_stroke(r.center(), 15.5, Stroke::new(2.0_f32, Color32::WHITE));
                            }
                            ui.painter().circle(r.center(), 11.0 + hov * 1.5, c, Stroke::new(1.0_f32, Color32::from_white_alpha(40)));
                            if resp.on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
                                zone.r = sw[0];
                                zone.g = sw[1];
                                zone.b = sw[2];
                                self.paint_color = *sw;
                                trigger_apply_fn = true;
                            }
                        }
                        let mut rgb = [zone.r, zone.g, zone.b];
                        if ui.color_edit_button_srgb(&mut rgb).on_hover_text("Pick any colour").changed() {
                            [zone.r, zone.g, zone.b] = rgb;
                            self.paint_color = rgb;
                            trigger_debounced = true;
                        }
                        ui.label(RichText::new(format!("#{:02X}{:02X}{:02X}", zone.r, zone.g, zone.b)).monospace().size(12.0).color(TEXT_MUTED));
                    });
                });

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
                    ui.label(RichText::new("Custom: click keys above to paint them").strong().color(CUSTOM_VIOLET));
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
        ui.horizontal(|ui| {
            section_title(ui, "Layer");
            for l in 0..4usize {
                if ui.add_sized([56.0, 32.0], chip(&format!("FN{l}"), self.active_layer == l)).clicked() {
                    self.active_layer = l;
                }
            }
            ui.add_space(16.0);
            if let Some(st) = self.state.as_ref() {
                let cur = format_keycode(st.key_layers[self.active_layer][self.selected_slot]);
                let def = format_keycode(st.default_layers[self.active_layer][self.selected_slot]);
                let key_name = ZEN65_KEYS
                    .iter()
                    .find(|k| k.slot == self.selected_slot)
                    .map(|k| k.label)
                    .unwrap_or("Slot");
                ui.label(RichText::new(key_name).strong().color(ACCENT));
                ui.label(RichText::new(format!("= {cur}   (default: {def})")).color(TEXT_MUTED));
            }
        });

        ui.add_space(8.0);
        self.render_keyboard_canvas(ui, false, false);
        ui.add_space(12.0);

        let mut new_code: Option<[u8; 3]> = None;
        let mut reset_layer = false;

        ui.horizontal(|ui| {
            for (st, name) in [
                (KeySubTab::Keyboard, "Keyboard"),
                (KeySubTab::Combo, "Combo"),
                (KeySubTab::Media, "Media"),
                (KeySubTab::Mouse, "Mouse"),
                (KeySubTab::Function, "Function"),
                (KeySubTab::Macro, "Macro"),
            ] {
                if ui.add(chip(name, self.key_subtab == st)).clicked() {
                    self.key_subtab = st;
                }
            }

            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui.add(ghost_btn("Reset layer")).clicked() {
                    reset_layer = true;
                }
                if ui.add(ghost_btn("Reset key")).clicked() {
                    if let Some(s) = self.state.as_ref() {
                        new_code = Some(s.default_layers[self.active_layer][self.selected_slot]);
                    }
                }
            });
        });

        ui.add_space(8.0);
        card()
            .show(ui, |ui| {
                ui.set_min_width(ui.available_width());
                egui::ScrollArea::vertical().max_height(210.0).show(ui, |ui| match self.key_subtab {
                    KeySubTab::Keyboard => {
                        ui.horizontal_wrapped(|ui| {
                            for (label, code) in BASIC_KEYS {
                                if ui.add_sized([68.0, 26.0], egui::Button::new(*label)).clicked() {
                                    new_code = Some(*code);
                                }
                            }
                        });
                    }
                    KeySubTab::Combo => {
                        ui.horizontal(|ui| {
                            ui.label("Modifiers:");
                            for (bit, name) in [
                                (0x01u8, "LCtrl"),
                                (0x02, "LShift"),
                                (0x04, "LAlt"),
                                (0x08, "LWin"),
                                (0x10, "RCtrl"),
                                (0x20, "RShift"),
                            ] {
                                let mut on = (self.combo_mods & bit) != 0;
                                if ui.checkbox(&mut on, name).changed() {
                                    if on {
                                        self.combo_mods |= bit;
                                    } else {
                                        self.combo_mods &= !bit;
                                    }
                                }
                            }
                        });
                        ui.add_space(6.0);
                        ui.horizontal_wrapped(|ui| {
                            for (label, code) in BASIC_KEYS.iter().filter(|(_, c)| c[1] == 0 && c[2] != 0) {
                                if ui.add_sized([62.0, 26.0], egui::Button::new(*label)).clicked() {
                                    new_code = Some([0x10, self.combo_mods, code[2]]);
                                }
                            }
                        });
                    }
                    KeySubTab::Media => {
                        ui.horizontal_wrapped(|ui| {
                            for (label, code) in MEDIA_KEYS {
                                if ui.add_sized([96.0, 28.0], egui::Button::new(*label)).clicked() {
                                    new_code = Some(*code);
                                }
                            }
                        });
                    }
                    KeySubTab::Mouse => {
                        ui.horizontal_wrapped(|ui| {
                            for (label, code) in MOUSE_KEYS {
                                if ui.add_sized([110.0, 28.0], egui::Button::new(*label)).clicked() {
                                    new_code = Some(*code);
                                }
                            }
                        });
                    }
                    KeySubTab::Function => {
                        ui.horizontal_wrapped(|ui| {
                            for (label, code) in FUNCTION_KEYS {
                                if ui.add_sized([92.0, 28.0], egui::Button::new(*label)).clicked() {
                                    new_code = Some(*code);
                                }
                            }
                        });
                    }
                    KeySubTab::Macro => {
                        let count = self.state.as_ref().map(|s| s.macros.len()).unwrap_or(0);
                        if count == 0 {
                            ui.label("No macros defined yet. Create one in the Macro tab.");
                        } else {
                            ui.horizontal_wrapped(|ui| {
                                for i in 0..count {
                                    if ui
                                        .add_sized([90.0, 28.0], egui::Button::new(format!("Macro M{i}")))
                                        .clicked()
                                    {
                                        new_code = Some([0x60, 0x00, i as u8]);
                                    }
                                }
                            });
                        }
                    }
                });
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
                        ui.label(RichText::new("MACROS").strong().size(11.5).color(TEXT_MUTED));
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
                    ui.label(RichText::new(title).size(14.5).color(TEXT_PRIMARY));
                    ui.label(RichText::new(desc).size(12.0).color(TEXT_MUTED));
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
            card().show(&mut cols[1], |ui| {
                section_title(ui, "Response & power");
                ui.add_space(6.0);
                ui.label(RichText::new("Key sensitivity").size(14.5));
                ui.spacing_mut().slider_width = (ui.available_width() - 60.0).max(120.0);
                if ui.add(egui::Slider::new(&mut f.key_sensitivity, 0..=3).show_value(false)).changed() {
                    debounced = true;
                }
                ui.horizontal(|ui| {
                    ui.label(RichText::new("Fastest").size(11.5).color(TEXT_MUTED));
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.add_space(52.0);
                        ui.label(RichText::new("Most stable").size(11.5).color(TEXT_MUTED));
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
            .fill(BG_CARD)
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
                            .color(if e.dir == "TX" { ACCENT } else { TEXT_PRIMARY }),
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
        // ponytail: packet log is a dev tool, hidden behind F12 instead of a tab.
        if ctx.input(|i| i.key_pressed(egui::Key::F12)) {
            self.tab = if self.tab == MainTab::Log { MainTab::Light } else { MainTab::Log };
        }

        self.render_status_bar(ctx);
        egui::CentralPanel::default()
            .frame(egui::Frame::central_panel(&ctx.style()).fill(BG_APP).inner_margin(20.0))
            .show(ctx, |ui| {
                self.render_header(ui);
                ui.add_space(14.0);
                if self.state.is_none() {
                    ui.vertical_centered(|ui| {
                        ui.add_space(120.0);
                        ui.label(RichText::new("⌨").size(56.0).color(TEXT_MUTED));
                        ui.label(RichText::new("Plug in your Zen65 with the USB cable").size(18.0).strong());
                        ui.label(RichText::new("Wireless (2.4G / Bluetooth) isn't supported for configuration yet.").color(TEXT_MUTED));
                        ui.add_space(14.0);
                        if ui.add(primary_btn("Try again")).clicked() {
                            self.reconnect_and_read();
                        }
                    });
                    return;
                }
                egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| match self.tab {
                    MainTab::Light => self.render_light_tab(ui),
                    MainTab::Keys => self.render_keys_tab(ui),
                    MainTab::Macro => self.render_macro_tab(ui),
                    MainTab::Other => self.render_other_tab(ui),
                    MainTab::Log => self.render_log_tab(ui),
                });
            });
    }
}
