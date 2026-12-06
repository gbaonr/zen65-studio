//! Visual effects: animated starfield background with shooting stars and click shockwaves,
//! plus a small vertical-gradient helper used for glass sheens.

use eframe::egui::{self, Color32, Mesh, Painter, Pos2, Rect, Stroke, Vec2};

/// Tiny xorshift RNG (ponytail: no `rand` dependency for decorative randomness).
struct Rng(u64);
impl Rng {
    fn next(&mut self) -> f32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 40) as f32 / (1u64 << 24) as f32
    }
    fn range(&mut self, a: f32, b: f32) -> f32 {
        a + (b - a) * self.next()
    }
}

struct Star {
    p: Pos2,
    v: Vec2,
    base_v: Vec2,
    r: f32,
    phase: f32,
    tint: Color32,
}

struct Meteor {
    p: Pos2,
    v: Vec2,
    life: f32,
    max_life: f32,
}

struct Shock {
    c: Pos2,
    t: f64,
}

pub struct Starfield {
    rng: Rng,
    stars: Vec<Star>,
    meteors: Vec<Meteor>,
    shocks: Vec<Shock>,
    area: Rect,
    next_meteor: f64,
    last_t: f64,
}

const STAR_COUNT: usize = 170;
const SHOCK_RADIUS: f32 = 280.0;
const SHOCK_FORCE: f32 = 1100.0;
const SHOCK_LIFE: f64 = 0.7;

impl Starfield {
    pub fn new() -> Self {
        Self {
            rng: Rng(0x9E37_79B9_7F4A_7C15),
            stars: Vec::new(),
            meteors: Vec::new(),
            shocks: Vec::new(),
            area: Rect::NOTHING,
            next_meteor: 1.0,
            last_t: 0.0,
        }
    }

    fn spawn_star(&mut self, area: Rect, anywhere: bool) -> Star {
        let depth = self.rng.next(); // 0 = far, 1 = near
        let speed = 6.0 + 26.0 * depth;
        let base_v = Vec2::new(self.rng.range(-3.0, 3.0), speed);
        let tints = [
            Color32::from_rgb(255, 255, 255),
            Color32::from_rgb(200, 215, 255),
            Color32::from_rgb(255, 214, 180),
            Color32::from_rgb(210, 190, 255),
        ];
        let tint = tints[(self.rng.next() * tints.len() as f32) as usize % tints.len()];
        let y = if anywhere { self.rng.range(area.top(), area.bottom()) } else { area.top() - 4.0 };
        Star {
            p: Pos2::new(self.rng.range(area.left(), area.right()), y),
            v: base_v,
            base_v,
            r: 0.5 + 1.4 * depth * depth + self.rng.next() * 0.3,
            phase: self.rng.range(0.0, std::f32::consts::TAU),
            tint,
        }
    }

    /// A click (or any impulse) at `c`: pushes nearby stars outward.
    pub fn shockwave(&mut self, c: Pos2, now: f64) {
        for s in &mut self.stars {
            let d = s.p - c;
            let dist = d.length().max(1.0);
            if dist < SHOCK_RADIUS {
                let k = 1.0 - dist / SHOCK_RADIUS;
                s.v += d / dist * SHOCK_FORCE * k * k;
            }
        }
        for m in &mut self.meteors {
            let d = m.p - c;
            let dist = d.length().max(1.0);
            if dist < SHOCK_RADIUS {
                m.v += d / dist * SHOCK_FORCE * 0.6 * (1.0 - dist / SHOCK_RADIUS);
            }
        }
        self.shocks.push(Shock { c, t: now });
    }

    /// Advance the simulation and paint it. Call once per frame, behind everything else.
    pub fn update_and_paint(&mut self, painter: &Painter, area: Rect, now: f64) {
        if self.area != area || self.stars.is_empty() {
            self.area = area;
            self.stars.clear();
            for _ in 0..STAR_COUNT {
                let s = self.spawn_star(area, true);
                self.stars.push(s);
            }
        }
        let dt = ((now - self.last_t) as f32).clamp(0.0, 0.05);
        self.last_t = now;
        let t = now as f32;

        // Stars: ease back to their drift velocity, move, recycle when off-screen
        let ease = (dt * 1.6).min(1.0);
        for i in 0..self.stars.len() {
            let s = &mut self.stars[i];
            s.v += (s.base_v - s.v) * ease;
            s.p += s.v * dt;
            let out = !area.expand(20.0).contains(s.p);
            if out {
                self.stars[i] = self.spawn_star(area, false);
            }
        }
        for s in &self.stars {
            let tw = 0.55 + 0.45 * (t * (0.8 + s.r) + s.phase).sin();
            let a = (tw * (0.35 + 0.4 * s.r)).clamp(0.0, 1.0);
            if s.r > 1.3 {
                painter.circle_filled(s.p, s.r * 3.0, s.tint.gamma_multiply(a * 0.08));
            }
            painter.circle_filled(s.p, s.r, s.tint.gamma_multiply(a));
        }

        // Shooting stars ("sao rơi")
        if now >= self.next_meteor {
            self.next_meteor = now + self.rng.range(1.2, 3.5) as f64;
            let speed = self.rng.range(520.0, 820.0);
            let ang = self.rng.range(0.55, 0.9); // radians below horizontal, falling left→right
            let life = self.rng.range(0.8, 1.4);
            let p = Pos2::new(self.rng.range(area.left() - 100.0, area.right() * 0.8), self.rng.range(area.top() - 40.0, area.center().y));
            self.meteors.push(Meteor { p, v: Vec2::new(ang.cos(), ang.sin()) * speed, life, max_life: life });
        }
        self.meteors.retain(|m| m.life > 0.0);
        for m in &mut self.meteors {
            m.life -= dt;
            m.p += m.v * dt;
            let k = (m.life / m.max_life).clamp(0.0, 1.0);
            let fade = (k * (1.0 - k) * 4.0).min(1.0); // fade in and out
            let dir = m.v.normalized();
            let len = 110.0;
            // Trail: segments getting thinner/dimmer toward the tail
            for seg in 0..10 {
                let a0 = seg as f32 / 10.0;
                let a1 = (seg + 1) as f32 / 10.0;
                let p0 = m.p - dir * len * a0;
                let p1 = m.p - dir * len * a1;
                let alpha = fade * (1.0 - a0) * 0.9;
                painter.line_segment([p0, p1], Stroke::new(2.2 * (1.0 - a0) + 0.3, Color32::from_rgb(255, 230, 205).gamma_multiply(alpha)));
            }
            painter.circle_filled(m.p, 6.0, Color32::from_rgb(255, 170, 110).gamma_multiply(0.15 * fade));
            painter.circle_filled(m.p, 1.8, Color32::WHITE.gamma_multiply(fade));
        }

        // Shockwave rings
        self.shocks.retain(|s| now - s.t < SHOCK_LIFE);
        for s in &self.shocks {
            let k = ((now - s.t) / SHOCK_LIFE) as f32;
            let e = 1.0 - (1.0 - k).powi(3);
            let r = 8.0 + (SHOCK_RADIUS * 0.75) * e;
            painter.circle_stroke(s.c, r, Stroke::new(3.0 * (1.0 - k) + 0.5, Color32::from_rgb(255, 140, 70).gamma_multiply(0.55 * (1.0 - k))));
            painter.circle_stroke(s.c, r * 0.7, Stroke::new(1.5 * (1.0 - k), Color32::from_rgb(190, 160, 255).gamma_multiply(0.35 * (1.0 - k))));
            painter.circle_filled(s.c, 4.0 + 10.0 * e, Color32::WHITE.gamma_multiply(0.18 * (1.0 - k)));
        }
    }
}

/// Fill `r` with a vertical gradient (no rounding: callers inset it from rounded corners).
pub fn vgrad(p: &Painter, r: Rect, top: Color32, bottom: Color32) {
    let mut m = Mesh::default();
    m.colored_vertex(r.left_top(), top);
    m.colored_vertex(r.right_top(), top);
    m.colored_vertex(r.left_bottom(), bottom);
    m.colored_vertex(r.right_bottom(), bottom);
    m.add_triangle(0, 1, 2);
    m.add_triangle(1, 3, 2);
    p.add(m);
}

/// Keep egui ticking for the animated background (~60 fps).
pub fn keep_animating(ctx: &egui::Context) {
    ctx.request_repaint_after(std::time::Duration::from_millis(16));
}

/// Rounded rectangle filled with a smooth vertical gradient (anti-aliased edges).
/// Tessellates a white rounded rect, then recolours each vertex by its height.
pub fn rounded_vgrad(p: &Painter, r: Rect, rounding: egui::Rounding, top: Color32, bottom: Color32) {
    use egui::epaint::{RectShape, TessellationOptions, Tessellator};
    let mut tess = Tessellator::new(p.ctx().pixels_per_point(), TessellationOptions::default(), [1, 1], vec![]);
    let mut mesh = Mesh::default();
    tess.tessellate_rect(&RectShape::filled(r, rounding, Color32::WHITE), &mut mesh);
    let h = r.height().max(1.0);
    for v in &mut mesh.vertices {
        let t = ((v.pos.y - r.top()) / h).clamp(0.0, 1.0);
        let c = top.lerp_to_gamma(bottom, t);
        // Feathered edge vertices carry coverage in alpha: keep it.
        v.color = c.gamma_multiply(v.color.a() as f32 / 255.0);
    }
    p.add(mesh);
}

/// Paint `text` centred at `pos`, shrinking the font (down to `min`) and finally eliding with "…"
/// so it never spills outside `max_w`.
pub fn fit_text(p: &Painter, pos: Pos2, align: egui::Align2, text: &str, max_w: f32, size: f32, min: f32, color: Color32) {
    let mut s = size;
    loop {
        let g = p.layout_no_wrap(text.to_owned(), egui::FontId::proportional(s), color);
        if g.size().x <= max_w || s <= min {
            if g.size().x <= max_w {
                p.galley(align.anchor_size(pos, g.size()).min, g, color);
                return;
            }
            break;
        }
        s -= 0.5;
    }
    // Still too wide at min size: elide
    let mut chars: Vec<char> = text.chars().collect();
    while chars.len() > 1 {
        chars.pop();
        let t: String = chars.iter().collect::<String>() + "…";
        let g = p.layout_no_wrap(t, egui::FontId::proportional(min), color);
        if g.size().x <= max_w {
            p.galley(align.anchor_size(pos, g.size()).min, g, color);
            return;
        }
    }
}


/// Smooth radial glow (triangle fan: colour at the centre fading to transparent). No banding,
/// unlike stacking many faint circles.
pub fn radial_glow(p: &Painter, c: Pos2, radius: f32, color: Color32) {
    glow_ellipse(p, c, Vec2::splat(radius), color);
}

/// Elliptical version of `radial_glow` (radii `r.x`, `r.y`).
pub fn glow_ellipse(p: &Painter, c: Pos2, r: Vec2, color: Color32) {
    let mut m = Mesh::default();
    m.colored_vertex(c, color);
    let n = 72;
    for i in 0..=n {
        let a = i as f32 / n as f32 * std::f32::consts::TAU;
        m.colored_vertex(c + Vec2::new(a.cos() * r.x, a.sin() * r.y), Color32::TRANSPARENT);
        if i > 0 {
            m.add_triangle(0, i, i + 1);
        }
    }
    p.add(m);
}

/// Moon Haze background ("sương trăng"): night-lake gradient, a soft moon top-right and, when
/// `animate`, slow mist bands drifting sideways. Cheap: a handful of meshes per frame.
pub fn moonlit(p: &Painter, area: Rect, now: f64, animate: bool) {
    let sky_top = Color32::from_rgb(58, 64, 78); // #3A404E
    let lake = Color32::from_rgb(34, 40, 54); // #222836
    vgrad(p, area, sky_top, lake);
    let cream = Color32::from_rgb(225, 216, 199);
    // Moonlight pouring in from beyond the top-right corner (no disc: it read as a button)
    let mc = Pos2::new(area.right() - 60.0, area.top() - 80.0);
    radial_glow(p, mc, 900.0, cream.gamma_multiply(0.10));
    radial_glow(p, mc, 340.0, cream.gamma_multiply(0.14));
    // Cool lavender-grey haze rising from the lower left (#747883)
    radial_glow(p, Pos2::new(area.left() + 120.0, area.bottom() + 60.0), 620.0, Color32::from_rgb(116, 120, 131).gamma_multiply(0.16));
    let t = if animate { now as f32 } else { 0.0 };
    // Mist: wide, flat glows drifting slowly left/right at different speeds
    let bands = [(0.32, 0.05, 520.0, 0.07), (0.58, -0.035, 640.0, 0.06), (0.84, 0.025, 700.0, 0.075)];
    for (k, (fy, speed, rx, a)) in bands.iter().enumerate() {
        let drift = (t * speed + k as f32 * 2.1).sin() * area.width() * 0.25;
        let c = Pos2::new(area.center().x + drift, area.top() + area.height() * fy);
        glow_ellipse(p, c, Vec2::new(*rx, 70.0), Color32::from_rgb(200, 198, 196).gamma_multiply(*a));
    }
}

/// Moon Haze click: rings spreading on water (flattened ellipses), `k` = 0..1 of its life.
pub fn water_ripple(p: &Painter, c: Pos2, k: f32) {
    ripple_rings(p, c, k, Color32::from_rgb(225, 216, 199), 0.42);
}

/// Moss Light click: a dewdrop landing, round rings in moss green.
pub fn dew_ripple(p: &Painter, c: Pos2, k: f32) {
    if k < 0.15 {
        p.circle_filled(c, 3.5 * (1.0 - k / 0.15) + 1.0, Color32::from_rgb(34, 50, 37).gamma_multiply(0.8));
    }
    ripple_rings(p, c, k, Color32::from_rgb(34, 50, 37), 1.0);
}

/// Three staggered rings growing from `c`; `flat` squashes them vertically (1.0 = circles).
fn ripple_rings(p: &Painter, c: Pos2, k: f32, cream: Color32, flat: f32) {
    for ring in 0..3 {
        let kk = k * 1.25 - ring as f32 * 0.14;
        if !(0.0..=1.0).contains(&kk) {
            continue;
        }
        let e = 1.0 - (1.0 - kk).powi(2);
        let r = Vec2::new(6.0 + 46.0 * e, (6.0 + 46.0 * e) * flat);
        let n = 48;
        let pts: Vec<Pos2> = (0..n).map(|i| {
            let a = i as f32 / n as f32 * std::f32::consts::TAU;
            c + Vec2::new(a.cos() * r.x, a.sin() * r.y)
        }).collect();
        p.add(egui::Shape::closed_line(pts, Stroke::new(1.4 * (1.0 - kk) + 0.3, cream.gamma_multiply(0.7 * (1.0 - kk)))));
    }
}

struct Fly {
    p: Pos2,
    v: Vec2,
    phase: f32,
    speed: f32,
}

/// Moon Haze's own animation: fireflies ("đom đóm") wandering over the lake, each pulsing
/// softly. A click scatters the nearby ones. ponytail: 46 particles, a few circles each.
pub struct Fireflies {
    rng: Rng,
    flies: Vec<Fly>,
    area: Rect,
    last_t: f64,
}

impl Fireflies {
    pub fn new() -> Self {
        Self { rng: Rng(0xD1B5_4A32_D192_ED03), flies: Vec::new(), area: Rect::NOTHING, last_t: 0.0 }
    }

    pub fn scatter(&mut self, c: Pos2) {
        for f in &mut self.flies {
            let d = f.p - c;
            let dist = d.length().max(1.0);
            if dist < 220.0 {
                f.v += d / dist * 260.0 * (1.0 - dist / 220.0);
            }
        }
    }

    pub fn update_and_paint(&mut self, p: &Painter, area: Rect, now: f64) {
        if self.area != area || self.flies.is_empty() {
            self.area = area;
            self.flies = (0..34)
                .map(|_| Fly {
                    p: Pos2::new(self.rng.range(area.left(), area.right()), self.rng.range(area.top(), area.bottom())),
                    v: Vec2::ZERO,
                    phase: self.rng.range(0.0, std::f32::consts::TAU),
                    speed: self.rng.range(8.0, 20.0),
                })
                .collect();
        }
        let dt = ((now - self.last_t) as f32).clamp(0.0, 0.1);
        self.last_t = now;
        let t = now as f32;
        let warm = Color32::from_rgb(236, 222, 150); // pale firefly yellow, warm against the slate
        for f in &mut self.flies {
            // Lazy wandering: heading turns slowly with time; click impulses fade out
            let a = (t * 0.25 + f.phase * 3.0).sin() * 2.2 + f.phase;
            let wander = Vec2::angled(a) * f.speed;
            f.v += (wander - f.v) * (dt * 1.2).min(1.0);
            f.p += f.v * dt;
            // Wrap around the edges
            if f.p.x < area.left() - 10.0 { f.p.x = area.right() + 5.0; }
            if f.p.x > area.right() + 10.0 { f.p.x = area.left() - 5.0; }
            if f.p.y < area.top() - 10.0 { f.p.y = area.bottom() + 5.0; }
            if f.p.y > area.bottom() + 10.0 { f.p.y = area.top() - 5.0; }
            // Slow breathing glow: mostly dim, brief bright moments
            let pulse = (0.5 + 0.5 * (t * 0.9 + f.phase * 5.0).sin()).powi(3);
            radial_glow(p, f.p, 7.0 + 9.0 * pulse, warm.gamma_multiply(0.10 + 0.40 * pulse));
            p.circle_filled(f.p, 1.2 + 0.6 * pulse, Color32::from_rgb(255, 250, 215).gamma_multiply(0.45 + 0.55 * pulse));
        }
    }
}

/// Moss Light background: herbarium paper (#DFE3D4) with a sage shade in the lower left, a soft
/// light patch upper right and a few engraved contour lines. Static: no per-frame cost but meshes.
pub fn herbarium(p: &Painter, area: Rect) {
    let paper = Color32::from_rgb(223, 227, 212);
    let sage = Color32::from_rgb(167, 183, 156); // 25%: the page itself
    let moss = Color32::from_rgb(94, 118, 94);
    vgrad(p, area, Color32::from_rgb(178, 193, 167), sage);
    radial_glow(p, Pos2::new(area.right() - 120.0, area.top() + 40.0), 560.0, paper.gamma_multiply(0.35));
    radial_glow(p, Pos2::new(area.left() + 80.0, area.bottom() + 40.0), 560.0, moss.gamma_multiply(0.22));
    // Engraved contour lines, like the margin of an old botanical plate
    for i in 0..7 {
        let base = area.bottom() - 40.0 - i as f32 * 22.0;
        let pts: Vec<Pos2> = (0..=48)
            .map(|j| {
                let x = area.left() + area.width() * j as f32 / 48.0;
                let u = j as f32 / 48.0;
                Pos2::new(x, base - (u * 5.0 + i as f32 * 0.7).sin() * 14.0 - u * 30.0)
            })
            .collect();
        p.add(egui::Shape::line(pts, Stroke::new(1.0_f32, Color32::from_rgb(34, 50, 37).gamma_multiply(0.10))));
    }
}

struct Leaf {
    p: Pos2,
    spin: f32,
    phase: f32,
    size: f32,
    tint: Color32,
}

/// Moss Light's own animation: a few small leaves drifting down, swaying and turning.
/// ponytail: 14 leaves, one small polygon each.
pub struct Leaves {
    rng: Rng,
    leaves: Vec<Leaf>,
    area: Rect,
    last_t: f64,
}

impl Leaves {
    pub fn new() -> Self {
        Self { rng: Rng(0xA076_1D64_78BD_642F), leaves: Vec::new(), area: Rect::NOTHING, last_t: 0.0 }
    }

    fn spawn(&mut self, area: Rect, anywhere: bool) -> Leaf {
        let tints = [Color32::from_rgb(223, 227, 212), Color32::from_rgb(94, 118, 94), Color32::from_rgb(34, 50, 37)];
        Leaf {
            p: Pos2::new(self.rng.range(area.left(), area.right()), if anywhere { self.rng.range(area.top(), area.bottom()) } else { area.top() - 20.0 }),
            spin: self.rng.range(-1.2, 1.2),
            phase: self.rng.range(0.0, std::f32::consts::TAU),
            size: self.rng.range(8.0, 15.0),
            tint: tints[(self.rng.next() * 3.0) as usize % 3],
        }
    }

    /// A click nudges nearby leaves away, like a breath of wind.
    pub fn gust(&mut self, c: Pos2) {
        for l in &mut self.leaves {
            let d = l.p - c;
            let dist = d.length().max(1.0);
            if dist < 180.0 {
                l.p += d / dist * 40.0 * (1.0 - dist / 180.0);
                l.spin += 1.5 * d.x.signum();
            }
        }
    }

    pub fn update_and_paint(&mut self, p: &Painter, area: Rect, now: f64) {
        if self.area != area || self.leaves.is_empty() {
            self.area = area;
            self.leaves.clear();
            for _ in 0..14 {
                let l = self.spawn(area, true);
                self.leaves.push(l);
            }
        }
        let dt = ((now - self.last_t) as f32).clamp(0.0, 0.1);
        self.last_t = now;
        let t = now as f32;
        for i in 0..self.leaves.len() {
            let l = &mut self.leaves[i];
            l.p += Vec2::new((t * 0.8 + l.phase).sin() * 22.0, 18.0 + l.size) * dt;
            l.spin *= 1.0 - (dt * 0.3).min(1.0) * 0.1;
            if l.p.y > area.bottom() + 20.0 {
                self.leaves[i] = self.spawn(area, false);
            }
        }
        for l in &self.leaves {
            // Leaf: pointed ellipse, rotating and tilting (the x-scale "flips" it as it turns)
            let a = t * (0.6 + 0.3 * l.spin) + l.phase;
            let flip = (t * 0.9 + l.phase).cos().abs() * 0.7 + 0.3;
            let (sa, ca) = a.sin_cos();
            let pts: Vec<Pos2> = (0..16)
                .map(|j| {
                    let u = j as f32 / 16.0 * std::f32::consts::TAU;
                    let w = u.sin() * l.size * 0.42 * flip * (1.0 - 0.35 * u.cos().abs().powi(4));
                    let h = u.cos() * l.size;
                    l.p + Vec2::new(w * ca - h * sa, w * sa + h * ca)
                })
                .collect();
            p.add(egui::Shape::convex_polygon(pts, l.tint.gamma_multiply(0.6), Stroke::NONE));
            let tip = Vec2::new(-sa, ca) * l.size;
            p.line_segment([l.p - tip, l.p + tip], Stroke::new(0.8_f32, Color32::from_rgb(34, 50, 37).gamma_multiply(0.25)));
        }
    }
}
