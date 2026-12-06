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
    /// "Sương trăng" style: pill buttons, fog cards, pebble keys, line-art caps, moon + drifting mist
    /// background with water-ripple clicks. false = Ember's glass + starfield.
    pub mist: bool,
    /// "Nhà kính thảo mộc": light paper buttons, stone keys on a dark moss plate, falling leaves
    pub moss: bool,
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

pub const THEMES: [Theme; 3] = [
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
        mist: false,
        moss: false,
        plate_outer: rgb(27, 29, 37),
        plate_stroke: rgb(52, 56, 70),
        plate_inner: rgb(10, 11, 15),
        pick_face: rgb(42, 46, 60),
        pick_face_cur: rgb(92, 52, 30),
        pick_face_hover: rgb(60, 66, 86),
        mouse_cur: rgb(120, 62, 30),
    },
    // Moon Haze (@heydamir gradient 03: #3A404E #A19E99 #E1D8C7 #747883 #222836), "sương trăng":
    // a quiet lake at night. Fog-translucent surfaces with cream hairlines, moon-cream active pills.
    Theme {
        name: "Moon Haze",
        blurb: "Moonlit lake, fireflies drifting",
        accent: rgb(225, 216, 199),
        on_accent: rgb(34, 40, 54),
        bg_app: rgb(34, 40, 54),
        bg_deep: rgb(30, 35, 47),
        card_fill: rgba(44, 50, 64, 170),
        card_stroke: rgba(225, 216, 199, 26),
        bg_key: rgb(52, 58, 72),
        bg_key_hover: rgb(66, 72, 87),
        key_side: rgb(28, 32, 43),
        key_face: rgb(74, 79, 92),
        key_face_hover: rgb(88, 93, 106),
        key_highlight: rgb(120, 122, 128),
        border: rgb(70, 76, 92),
        text: rgb(236, 229, 216),
        muted: rgb(161, 158, 153),
        violet: rgb(176, 168, 212),
        violet_text: rgb(226, 221, 244),
        glass_top: rgba(92, 98, 114, 150),
        glass_bot: rgba(38, 43, 56, 215),
        act_top: rgba(156, 146, 126, 232),
        act_bot: rgba(74, 72, 70, 238),
        act_border: rgba(240, 230, 206, 200),
        btn_text: rgb(214, 208, 198),
        btn_text_hover: rgb(244, 238, 226),
        act_text: rgb(248, 240, 224),
        glow: 0.22,
        blobs: [rgb(225, 216, 199), rgb(161, 158, 153), rgb(58, 64, 78)],
        blob_strength: 0.10,
        mist: true,
        moss: false,
        plate_outer: rgba(80, 86, 100, 70),
        plate_stroke: rgba(225, 216, 199, 40),
        plate_inner: rgba(20, 24, 33, 90),
        pick_face: rgba(90, 96, 112, 120),
        pick_face_cur: rgba(128, 122, 112, 220),
        pick_face_hover: rgba(120, 126, 142, 160),
        mouse_cur: rgba(128, 122, 112, 220),
    },
    // Moss Light (@heydamir gradient 06), light "herbarium" style. All five stops are used:
    //   0%  #DFE3D4 paper  -> cards, buttons, text on CTA (main)
    //  25%  #A7B79C sage   -> app background, keycap sides
    //  50%  #5E765E moss   -> secondary text, icons, idle toggles
    //  75%  #223225 forest -> CTA / active / text / keyboard plate (main)
    // 100%  #080D09 night  -> plate well behind the keys, strongest text
    Theme {
        name: "Moss Light",
        blurb: "Paper and forest green",
        accent: rgb(34, 50, 37),
        on_accent: rgb(223, 227, 212),
        bg_app: rgb(167, 183, 156),
        bg_deep: rgb(240, 242, 234),
        card_fill: rgb(223, 227, 212),
        card_stroke: rgba(94, 118, 94, 90),
        bg_key: rgb(240, 242, 234),
        bg_key_hover: rgb(208, 216, 198),
        key_side: rgb(167, 183, 156),
        key_face: rgb(233, 236, 226),
        key_face_hover: rgb(245, 247, 240),
        key_highlight: rgb(255, 255, 255),
        border: rgb(124, 145, 120),
        text: rgb(34, 50, 37),
        muted: rgb(94, 118, 94),
        violet: rgb(124, 98, 176),
        violet_text: rgb(84, 58, 140),
        glass_top: rgb(232, 236, 225),
        glass_bot: rgb(244, 246, 239),
        act_top: rgb(34, 50, 37),
        act_bot: rgb(34, 50, 37),
        act_border: rgb(8, 13, 9),
        btn_text: rgb(34, 50, 37),
        btn_text_hover: rgb(8, 13, 9),
        act_text: rgb(223, 227, 212),
        glow: 0.0,
        blobs: [rgb(167, 183, 156), rgb(94, 118, 94), rgb(255, 255, 255)],
        blob_strength: 0.0,
        mist: false,
        moss: true,
        plate_outer: rgb(34, 50, 37),
        plate_stroke: rgba(0, 0, 0, 0),
        plate_inner: rgb(14, 22, 16),
        pick_face: rgb(240, 242, 234),
        pick_face_cur: rgb(34, 50, 37),
        pick_face_hover: rgb(250, 251, 247),
        mouse_cur: rgb(34, 50, 37),
    },
];

static CURRENT: AtomicUsize = AtomicUsize::new(0);

pub fn t() -> &'static Theme {
    &THEMES[CURRENT.load(Ordering::Relaxed).min(THEMES.len() - 1)]
}

pub fn set(i: usize) {
    CURRENT.store(i.min(THEMES.len() - 1), Ordering::Relaxed);
}
