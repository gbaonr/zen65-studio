//! Colour themes. Every colour the UI paints comes from `t()`, the active theme.
//! A theme is only a palette (a few hundred bytes): switching costs no RAM or CPU.

use eframe::egui::Color32;
use std::sync::atomic::{AtomicUsize, Ordering};

pub struct Theme {
    pub name: &'static str,
    pub blurb: &'static str,
    pub accent: Color32,
    /// Knob / text drawn on top of an accent fill
    pub on_accent: Color32,
    pub bg_app: Color32,
    pub bg_deep: Color32,
    pub card_fill: Color32,
    pub card_stroke: Color32,
    pub bg_key: Color32,
    pub bg_key_hover: Color32,
    pub key_side: Color32,
    pub key_face: Color32,
    pub key_face_hover: Color32,
    pub key_highlight: Color32,
    pub border: Color32,
    pub text: Color32,
    pub muted: Color32,
    pub violet: Color32,
    pub violet_text: Color32,
    // Glass buttons: idle body, active body, active rim, text colours, accent glow strength
    pub glass_top: Color32,
    pub glass_bot: Color32,
    pub act_top: Color32,
    pub act_bot: Color32,
    pub act_border: Color32,
    pub btn_text: Color32,
    pub btn_text_hover: Color32,
    pub act_text: Color32,
    pub glow: f32,
    // Background: three soft light blobs + optional film grain
    pub blobs: [Color32; 3],
    pub blob_strength: f32,
    /// Flat style: sidebar navigation, no gloss/glow/3D keycaps, moon glow background
    pub flat: bool,
    // Keyboard plate and picker caps
    pub plate_outer: Color32,
    pub plate_stroke: Color32,
    pub plate_inner: Color32,
    pub pick_face: Color32,
    pub pick_face_cur: Color32,
    pub pick_face_hover: Color32,
    pub mouse_cur: Color32,
}

const fn rgb(r: u8, g: u8, b: u8) -> Color32 {
    Color32::from_rgb(r, g, b)
}
const fn rgba(r: u8, g: u8, b: u8, a: u8) -> Color32 {
    Color32::from_rgba_premultiplied(
        (r as u16 * a as u16 / 255) as u8,
        (g as u16 * a as u16 / 255) as u8,
        (b as u16 * a as u16 / 255) as u8,
        a,
    )
}

pub const THEMES: [Theme; 2] = [
    Theme {
        name: "Ember",
        blurb: "Midnight glass, warm orange",
        accent: rgb(255, 112, 40),
        on_accent: rgb(255, 255, 255),
        bg_app: rgb(13, 14, 19),
        bg_deep: rgb(12, 13, 18),
        card_fill: rgba(26, 28, 38, 190),
        card_stroke: rgba(255, 255, 255, 18),
        bg_key: rgb(34, 37, 48),
        bg_key_hover: rgb(46, 50, 66),
        key_side: rgb(20, 22, 29),
        key_face: rgb(40, 44, 57),
        key_face_hover: rgb(54, 59, 77),
        key_highlight: rgb(70, 76, 96),
        border: rgb(38, 42, 55),
        text: rgb(232, 235, 243),
        muted: rgb(130, 137, 156),
        violet: rgb(167, 139, 250),
        violet_text: rgb(226, 216, 255),
        glass_top: rgba(62, 67, 88, 150),
        glass_bot: rgba(28, 30, 41, 215),
        act_top: rgba(128, 62, 30, 225),
        act_bot: rgba(66, 32, 20, 235),
        act_border: rgba(255, 140, 80, 150),
        btn_text: rgb(196, 202, 218),
        btn_text_hover: rgb(236, 239, 246),
        act_text: rgb(255, 222, 198),
        glow: 0.16,
        blobs: [rgb(255, 112, 40), rgb(167, 139, 250), rgb(40, 140, 255)],
        blob_strength: 0.0035,
        flat: false,
        plate_outer: rgb(27, 29, 37),
        plate_stroke: rgb(52, 56, 70),
        plate_inner: rgb(10, 11, 15),
        pick_face: rgb(42, 46, 60),
        pick_face_cur: rgb(92, 52, 30),
        pick_face_hover: rgb(60, 66, 86),
        mouse_cur: rgb(120, 62, 30),
    },
    // Moon Haze (@heydamir gradient 03: #3A404E #A19E99 #E1D8C7 #747883 #222836), flat "night minimal" style:
    // matte slate surfaces separated by lightness only, cream accent, sidebar navigation, a moon in the corner.
    Theme {
        name: "Moon Haze",
        blurb: "Quiet, flat and moonlit",
        accent: rgb(225, 216, 199),
        on_accent: rgb(34, 40, 54),
        bg_app: rgb(27, 31, 40),
        bg_deep: rgb(22, 25, 33),
        card_fill: rgb(36, 41, 52),
        card_stroke: rgba(0, 0, 0, 0),
        bg_key: rgb(48, 54, 67),
        bg_key_hover: rgb(60, 66, 80),
        key_side: rgb(23, 26, 34),
        key_face: rgb(50, 56, 70),
        key_face_hover: rgb(62, 68, 83),
        key_highlight: rgb(78, 84, 99),
        border: rgb(52, 58, 72),
        text: rgb(232, 227, 216),
        muted: rgb(150, 148, 144),
        violet: rgb(176, 168, 212),
        violet_text: rgb(226, 221, 244),
        glass_top: rgb(46, 52, 65),
        glass_bot: rgb(58, 64, 79),
        act_top: rgb(70, 76, 92),
        act_bot: rgb(70, 76, 92),
        act_border: rgb(225, 216, 199),
        btn_text: rgb(196, 193, 186),
        btn_text_hover: rgb(232, 227, 216),
        act_text: rgb(246, 241, 230),
        glow: 0.0,
        blobs: [rgb(225, 216, 199), rgb(116, 120, 131), rgb(58, 64, 78)],
        blob_strength: 0.14,
        flat: true,
        plate_outer: rgb(36, 41, 52),
        plate_stroke: rgba(0, 0, 0, 0),
        plate_inner: rgb(29, 33, 43),
        pick_face: rgb(50, 56, 70),
        pick_face_cur: rgb(84, 88, 100),
        pick_face_hover: rgb(64, 70, 85),
        mouse_cur: rgb(96, 98, 106),
    },
];

static CURRENT: AtomicUsize = AtomicUsize::new(0);

pub fn t() -> &'static Theme {
    &THEMES[CURRENT.load(Ordering::Relaxed).min(THEMES.len() - 1)]
}

pub fn set(i: usize) {
    CURRENT.store(i.min(THEMES.len() - 1), Ordering::Relaxed);
}
