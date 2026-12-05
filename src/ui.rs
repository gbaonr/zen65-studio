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

const ACCENT: Color32 = Color32::from_rgb(255, 107, 26);
const BG_APP: Color32 = Color32::from_rgb(16, 18, 24);
const BG_CARD: Color32 = Color32::from_rgb(24, 27, 35);
const BG_KEY: Color32 = Color32::from_rgb(35, 39, 52);
const BG_KEY_HOVER: Color32 = Color32::from_rgb(48, 54, 72);
const BORDER_SUBTLE: Color32 = Color32::from_rgb(44, 49, 64);
const TEXT_PRIMARY: Color32 = Color32::from_rgb(235, 238, 246);
const TEXT_MUTED: Color32 = Color32::from_rgb(142, 149, 168);
const CUSTOM_VIOLET: Color32 = Color32::from_rgb(167, 139, 250);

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
        ctx.set_visuals(visuals);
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
            ui.label(
                RichText::new("ZEN65 STUDIO")
                    .font(FontId::proportional(20.0))
                    .strong()
                    .color(ACCENT),
            );
            ui.add_space(8.0);
            if let Some(st) = &self.state {
                let badge = format!(
                    "● Wired · VID {:04X}:PID {:04X} · FW {:04X}",
                    st.basic_info.vid, st.basic_info.pid, st.basic_info.fw_rev
                );
                ui.label(RichText::new(badge).color(Color32::from_rgb(52, 211, 153)).size(12.5));
            } else {
                ui.label(
                    RichText::new("● Disconnected")
                        .color(Color32::from_rgb(248, 113, 113))
                        .size(12.5),
                );
            }

            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui.button("Restore Backup...").clicked() {
                    self.restore_backup_dialog();
                }
                if ui.button("Save Backup...").clicked() {
                    self.save_backup_dialog();
                }
                if self.initial_backup.is_some()
                    && ui
                        .button("Revert Initial")
                        .on_hover_text("Restore configuration captured when app opened")
                        .clicked()
                {
                    if let Some(b) = self.initial_backup.clone() {
                        self.restore_from_backup(b, "initial session snapshot");
                    }
                }
                if ui.button("Read Keyboard").clicked() {
                    self.refresh_from_keyboard();
                }
            });
        });

        ui.add_space(6.0);
        ui.horizontal(|ui| {
            for (t, label) in [
                (MainTab::Light, "Light"),
                (MainTab::Keys, "Keys & Layers"),
                (MainTab::Macro, "Macro"),
                (MainTab::Other, "Other"),
                (MainTab::Log, "Packet Log"),
            ] {
                let active = self.tab == t;
                let btn = egui::Button::new(
                    RichText::new(label)
                        .color(if active { Color32::WHITE } else { TEXT_MUTED })
                        .strong(),
                )
                .fill(if active { ACCENT } else { BG_CARD })
                .rounding(Rounding::same(6.0));
                if ui.add_sized([118.0, 30.0], btn).clicked() {
                    self.tab = t;
                }
            }

            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if !self.status_msg.is_empty() {
                    let col = if self.status_is_err {
                        Color32::from_rgb(248, 113, 113)
                    } else {
                        TEXT_MUTED
                    };
                    ui.label(RichText::new(&self.status_msg).color(col).size(12.0));
                }
            });
        });
    }

    fn render_keyboard_canvas(&mut self, ui: &mut egui::Ui, show_custom_leds: bool) {
        let Some(state) = self.state.as_ref() else {
            return;
        };

        let avail_w = ui.available_width();
        let unit = (avail_w - 24.0) / 16.0;
        let key_h = (unit * 0.88).clamp(32.0, 52.0);
        let gap = 4.0;
        let total_h = 5.0 * key_h + 20.0;

        let (outer_rect, _) = ui.allocate_exact_size(Vec2::new(avail_w, total_h), egui::Sense::hover());
        let painter = ui.painter_at(outer_rect);
        painter.rect(
            outer_rect,
            Rounding::same(10.0),
            Color32::from_rgb(18, 20, 27),
            Stroke::new(1.0_f32, BORDER_SUBTLE),
        );

        let origin = outer_rect.min + Vec2::new(12.0, 10.0);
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

            let fill = if show_custom_leds && led_idx < LED_COUNT && led_rgb != [0, 0, 0] {
                Color32::from_rgb(
                    (led_rgb[0] as u16 / 2 + 24) as u8,
                    (led_rgb[1] as u16 / 2 + 24) as u8,
                    (led_rgb[2] as u16 / 2 + 24) as u8,
                )
            } else if is_selected {
                Color32::from_rgb(56, 34, 20)
            } else if resp.hovered() {
                BG_KEY_HOVER
            } else {
                BG_KEY
            };

            let stroke = if is_selected {
                Stroke::new(1.8_f32, ACCENT)
            } else if show_custom_leds && led_idx < LED_COUNT && led_rgb != [0, 0, 0] {
                Stroke::new(1.3_f32, Color32::from_rgb(led_rgb[0], led_rgb[1], led_rgb[2]))
            } else if is_custom_key {
                Stroke::new(1.2_f32, CUSTOM_VIOLET)
            } else {
                Stroke::new(1.0_f32, BORDER_SUBTLE)
            };

            painter.rect(rect, Rounding::same(5.0), fill, stroke);

            let top_label = k.label;
            let bind_label = format_keycode(cur_code);
            let show_bind = bind_label != top_label && bind_label != "—";

            painter.text(
                Pos2::new(rect.left() + 6.0, rect.top() + 5.0),
                egui::Align2::LEFT_TOP,
                top_label,
                FontId::proportional(11.0),
                TEXT_PRIMARY,
            );
            if show_bind {
                painter.text(
                    Pos2::new(rect.left() + 6.0, rect.bottom() - 5.0),
                    egui::Align2::LEFT_BOTTOM,
                    bind_label,
                    FontId::proportional(10.0),
                    if is_custom_key { CUSTOM_VIOLET } else { ACCENT },
                );
            }
            if is_custom_key {
                painter.circle_filled(Pos2::new(rect.right() - 6.0, rect.top() + 6.0), 2.5, CUSTOM_VIOLET);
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

        self.render_keyboard_canvas(ui, is_custom_mode);
        ui.add_space(10.0);

        let Some(state) = self.state.as_mut() else {
            return;
        };

        let mut trigger_apply_fn = false;
        let mut trigger_paint_all = false;
        let mut trigger_clear_all = false;

        ui.columns(2, |cols| {
            // Left: Mode grid
            egui::Frame::group(cols[0].style())
                .fill(BG_CARD)
                .rounding(Rounding::same(8.0))
                .inner_margin(12.0)
                .show(&mut cols[0], |ui| {
                    ui.horizontal(|ui| {
                        ui.label(RichText::new("LED Effect Mode").strong().size(14.0));
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            ui.checkbox(&mut self.sync_all_zones, "Sync all zones");
                        });
                    });
                    ui.add_space(6.0);
                    let cur_mode = state.function.zones[self.selected_zone].mode;
                    egui::Grid::new("led_modes_grid")
                        .spacing([6.0, 6.0])
                        .show(ui, |ui| {
                            for (i, (m_val, m_name)) in LED_MODES.iter().enumerate() {
                                let active = cur_mode == *m_val;
                                let btn = egui::Button::new(
                                    RichText::new(*m_name)
                                        .size(11.5)
                                        .color(if active { Color32::WHITE } else { TEXT_PRIMARY }),
                                )
                                .fill(if active { ACCENT } else { BG_KEY })
                                .rounding(Rounding::same(5.0));
                                if ui.add_sized([145.0, 28.0], btn).clicked() {
                                    if self.sync_all_zones {
                                        for z in &mut state.function.zones {
                                            z.mode = *m_val;
                                        }
                                    } else {
                                        state.function.zones[self.selected_zone].mode = *m_val;
                                    }
                                    trigger_apply_fn = true;
                                }
                                if (i + 1) % 3 == 0 {
                                    ui.end_row();
                                }
                            }
                        });
                });

            // Right: Brightness, Speed, Color, Custom RGB tools
            egui::Frame::group(cols[1].style())
                .fill(BG_CARD)
                .rounding(Rounding::same(8.0))
                .inner_margin(12.0)
                .show(&mut cols[1], |ui| {
                    ui.label(RichText::new("Brightness, Speed & Color").strong().size(14.0));
                    ui.add_space(8.0);

                    let mut zone = state.function.zones[self.selected_zone];
                    let mut pct = zone.brightness_pct();
                    let s_bright = ui.add(
                        egui::Slider::new(&mut pct, 0..=100)
                            .text("Brightness (%)")
                            .suffix("%"),
                    );
                    if s_bright.changed() {
                        zone.set_brightness_pct(pct);
                    }
                    if s_bright.drag_stopped() {
                        trigger_apply_fn = true;
                    }

                    // Display intuitive speed 1 (Slow) .. 6 (Quick) while storing inverted 6..1
                    let mut ui_speed = 7u8.saturating_sub(zone.speed.clamp(1, 6));
                    let s_speed = ui.add(egui::Slider::new(&mut ui_speed, 1..=6).text("Speed (1=Slow, 6=Quick)"));
                    if s_speed.changed() {
                        zone.speed = 7u8.saturating_sub(ui_speed);
                    }
                    if s_speed.drag_stopped() {
                        trigger_apply_fn = true;
                    }

                    ui.add_space(6.0);
                    if ui.checkbox(&mut zone.colorful, "Colorful (Rainbow mode)").changed() {
                        trigger_apply_fn = true;
                    }

                    ui.add_space(6.0);
                    ui.horizontal(|ui| {
                        ui.label("Color:");
                        let mut rgb = [zone.r, zone.g, zone.b];
                        if ui.color_edit_button_srgb(&mut rgb).changed() {
                            zone.r = rgb[0];
                            zone.g = rgb[1];
                            zone.b = rgb[2];
                            self.paint_color = rgb;
                            trigger_apply_fn = true;
                        }
                        ui.label(
                            RichText::new(format!("#{:02X}{:02X}{:02X}", zone.r, zone.g, zone.b))
                                .monospace()
                                .color(TEXT_MUTED),
                        );
                    });

                    ui.add_space(4.0);
                    ui.horizontal(|ui| {
                        for sw in SWATCHES {
                            let c = Color32::from_rgb(sw[0], sw[1], sw[2]);
                            let (r, resp) = ui.allocate_exact_size(Vec2::new(24.0, 20.0), egui::Sense::click());
                            ui.painter().rect(
                                r,
                                Rounding::same(4.0),
                                c,
                                Stroke::new(1.0_f32, BORDER_SUBTLE),
                            );
                            if resp.clicked() {
                                zone.r = sw[0];
                                zone.g = sw[1];
                                zone.b = sw[2];
                                self.paint_color = *sw;
                                trigger_apply_fn = true;
                            }
                        }
                    });

                    if self.sync_all_zones {
                        for z in &mut state.function.zones {
                            *z = zone;
                        }
                    } else {
                        state.function.zones[self.selected_zone] = zone;
                    }

                    ui.add_space(10.0);
                    ui.horizontal(|ui| {
                        if ui
                            .add(
                                egui::Button::new(RichText::new("Apply Lighting").color(Color32::WHITE).strong())
                                    .fill(ACCENT),
                            )
                            .clicked()
                        {
                            trigger_apply_fn = true;
                        }
                    });

                    if zone.mode == 0xFD {
                        ui.separator();
                        ui.label(
                            RichText::new("Custom Per-Key RGB (click keys above to paint)")
                                .strong()
                                .color(CUSTOM_VIOLET),
                        );
                        ui.horizontal(|ui| {
                            ui.label("Brush:");
                            ui.color_edit_button_srgb(&mut self.paint_color);
                            if ui.button("Paint All Keys").clicked() {
                                trigger_paint_all = true;
                            }
                            if ui.button("Clear All LEDs").clicked() {
                                trigger_clear_all = true;
                            }
                        });
                    }
                });
        });

        if trigger_apply_fn {
            self.apply_function();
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
            ui.label(RichText::new("Layer:").strong());
            for l in 0..4usize {
                let active = self.active_layer == l;
                let btn = egui::Button::new(format!("FN{l}"))
                    .fill(if active { ACCENT } else { BG_KEY });
                if ui.add(btn).clicked() {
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
                ui.label(format!(
                    "Selected: {key_name} (slot {}) · Current: {cur} · Default: {def}",
                    self.selected_slot
                ));
            }
        });

        ui.add_space(6.0);
        self.render_keyboard_canvas(ui, false);
        ui.add_space(8.0);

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
                let active = self.key_subtab == st;
                if ui
                    .add(egui::Button::new(name).fill(if active { ACCENT } else { BG_KEY }))
                    .clicked()
                {
                    self.key_subtab = st;
                }
            }

            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui.button("Reset Layer to Default").clicked() {
                    reset_layer = true;
                }
                if ui.button("Reset Key to Default").clicked() {
                    if let Some(s) = self.state.as_ref() {
                        new_code = Some(s.default_layers[self.active_layer][self.selected_slot]);
                    }
                }
            });
        });

        ui.add_space(6.0);
        egui::Frame::group(ui.style())
            .fill(BG_CARD)
            .rounding(Rounding::same(8.0))
            .inner_margin(10.0)
            .show(ui, |ui| {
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
            egui::Frame::group(cols[0].style())
                .fill(BG_CARD)
                .rounding(Rounding::same(8.0))
                .inner_margin(12.0)
                .show(&mut cols[0], |ui| {
                    ui.horizontal(|ui| {
                        ui.label(RichText::new("Macros").strong().size(14.0));
                        if ui.button("+ Add Macro").clicked() {
                            let idx = state.macros.len();
                            state.macros.push(MacroItem {
                                name: format!("M{idx}"),
                                actions: Vec::new(),
                            });
                            self.selected_macro = idx;
                        }
                        if !state.macros.is_empty() && ui.button("Delete").clicked() {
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
                        .add(
                            egui::Button::new(
                                RichText::new("Write Macros to Keyboard")
                                    .color(Color32::WHITE)
                                    .strong(),
                            )
                            .fill(ACCENT),
                        )
                        .clicked() {
                        trigger_write = true;
                    }
                });

            egui::Frame::group(cols[1].style())
                .fill(BG_CARD)
                .rounding(Rounding::same(8.0))
                .inner_margin(12.0)
                .show(&mut cols[1], |ui| {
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
                            if ui.button("+ Add Key Tap").clicked() {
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

        egui::Frame::group(ui.style())
            .fill(BG_CARD)
            .rounding(Rounding::same(8.0))
            .inner_margin(16.0)
            .show(ui, |ui| {
                ui.label(RichText::new("Keyboard & System Options").strong().size(15.0));
                ui.add_space(10.0);
                let f = &mut state.function;
                if ui.checkbox(&mut f.anti_ghosting, "Anti-Ghosting (Full N-Key Rollover)").changed() {
                    trigger = true;
                }
                if ui.checkbox(&mut f.mac_mode, "MAC Mode (WIN/MAC toggle)").changed() {
                    trigger = true;
                }
                if ui.checkbox(&mut f.win_lock, "Win Lock (disable Windows key)").changed() {
                    trigger = true;
                }
                if ui.checkbox(&mut f.wasd_swap, "Swap WASD and Arrow Keys").changed() {
                    trigger = true;
                }

                ui.add_space(8.0);
                let s = ui.add(
                    egui::Slider::new(&mut f.key_sensitivity, 0..=3)
                        .text("Key Sensitivity (0 = High / fastest, 3 = Low)"),
                );
                if s.drag_stopped() {
                    trigger = true;
                }

                let mut s1_min = (f.stage1_sleep_sec / 60).max(1);
                let mut s2_min = (f.stage2_sleep_sec / 60).max(1);
                ui.horizontal(|ui| {
                    ui.label("Stage 1 Sleep (backlight off):");
                    if ui.add(egui::DragValue::new(&mut s1_min).range(1..=120).suffix(" min")).changed() {
                        f.stage1_sleep_sec = s1_min * 60;
                    }
                });
                ui.horizontal(|ui| {
                    ui.label("Stage 2 Sleep (deep sleep):");
                    if ui.add(egui::DragValue::new(&mut s2_min).range(1..=120).suffix(" min")).changed() {
                        f.stage2_sleep_sec = s2_min * 60;
                    }
                });

                ui.add_space(10.0);
                if ui
                    .add(
                        egui::Button::new(
                            RichText::new("Apply System Settings")
                                .color(Color32::WHITE)
                                .strong(),
                        )
                        .fill(ACCENT),
                    )
                    .clicked() {
                    trigger = true;
                }
            });

        if trigger {
            self.apply_function();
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

        egui::CentralPanel::default()
            .frame(egui::Frame::central_panel(&ctx.style()).fill(BG_APP).inner_margin(14.0))
            .show(ctx, |ui| {
                self.render_header(ui);
                ui.separator();
                if self.state.is_none() {
                    ui.centered_and_justified(|ui| {
                        ui.vertical_centered(|ui| {
                            ui.label(RichText::new("Zen65 not detected over wired USB.").size(16.0));
                            ui.add_space(8.0);
                            if ui.button("Reconnect").clicked() {
                                self.reconnect_and_read();
                            }
                        });
                    });
                    return;
                }
                match self.tab {
                    MainTab::Light => self.render_light_tab(ui),
                    MainTab::Keys => self.render_keys_tab(ui),
                    MainTab::Macro => self.render_macro_tab(ui),
                    MainTab::Other => self.render_other_tab(ui),
                    MainTab::Log => self.render_log_tab(ui),
                }
            });
    }
}
