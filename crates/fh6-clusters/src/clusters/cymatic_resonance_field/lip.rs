//! The lip ring: the plate's own sand lip (the lab plate has one, so the sand stays on), made of
//! smoked glass with light cells inside it. It is the dash's one rev instrument (rev-limiter
//! spec RL1, RL2): two arms of `CELLS` cells each start at the front of the plate, nearest the
//! driver, climb both sides and meet at the back rim, right under the gear (RL20).
//!
//! Four states (RL4), all read from [`Signals`] (RL8):
//! - rest and build-up: an arm cell lights when the rpm reaches its share of idle..limiter, with
//!   0 ms attack and the tokens' short release. Below stage 1 a lit cell is the primary held at
//!   the static cap (RL18); from stage 1 of the shift rpm it takes the stage colour;
//! - shift: from `shift_rpm` every cell shows the shift colour, steady and never lifted towards
//!   white (RL5, RL11), released `hysteresis_rpm` under it (RL10) and held while an engine
//!   bounces off its limiter;
//! - limiter: only the jewel strobes (RL13), a white stone at the seam under the gear (RL20),
//!   dark until then and without a glow, in the driver's own limiter style. The ring drops to
//!   half the shift's light and stays there while [`Signals::limiter_held`] lasts, so the limiter
//!   is another picture than the shift, and a darker one (RL4, RL11, RL14). The sand's steady
//!   warming is drawn by the cluster.
//!
//! With [`Signals::no_shift_cue`] (the top gear) there is no stage colour and no shift look: the
//! arms fill in the quiet primary, and on the limiter the jewel shows alone (RL17).
use fh6_kit::{
    vec2, Bloom, Color, LayerOptions, LimiterStyle, Painter, Palette, Rect, Shape, Signals, Strobe, StrobeClock,
    TextStyle, Vec2,
};

/// Cells per arm.
pub const CELLS: usize = 24;
/// The jewel at the seam: its width and corner radius. It is as high as the lip and 1 px more
/// (board r1.2: 28 x 17 px in the cockpit, 28 x 14 px in the hood).
const JEWEL_W: f32 = 28.0;
const JEWEL_CORNER: f32 = 3.0;
/// The ring's light on the limiter, as a share of the shift's: with a full ring the limiter was
/// the brighter of the two (Orchestrator · Psychedelic, 2026-12-22, RL11).
const HELD_LIGHT: f32 = 0.5;
/// The glow of the lit cells, as wide as on board r1.3. With the tokens' strength of 0.8 it was
/// three times as bright, and its tail ran on past the envelope.
const GLOW: Bloom = Bloom {
    threshold: 0.7,
    intensity: 0.3,
};
/// The gap between cells, as a share of a cell's arc.
const GAP: f32 = 0.16;
/// Base-edge samples per cell.
const SEG: usize = 4;
/// Release time constant of the cells (tokens: release <= 50 ms), and how near its target a level
/// lands on it.
const RELEASE_TAU: f32 = 0.025;
const SNAP: f32 = 1e-4;
/// Relative luminance of a cell lit below stage 1 and of the unlit glass, the printed red and
/// the ticks: all under the static cap of 0.20 (RL18).
const QUIET_LUMINANCE: f32 = 0.18;
const UNLIT_LUMINANCE: f32 = 0.006;
const PRINTED_RED_LUMINANCE: f32 = 0.07;
const TICK_LUMINANCE: f32 = 0.14;
/// From the lip to the nearest ink of every numeral (px): 11 px beyond the end of a tick, a third
/// of a numeral's height.
pub const NUMERAL_GAP: f32 = 20.0;
/// Two numerals stand at least this many cap heights apart up the ring's side. Where every
/// thousand would stand closer, on an engine that revs past about 11,000, every other one goes.
const NUMERAL_PITCH: f32 = 1.3;
/// How wide the ink of each numeral is in Inter Tight 600 (cap heights).
const NUMERAL_W: [f32; 21] = [
    0.77, 0.42, 0.69, 0.73, 0.78, 0.70, 0.74, 0.68, 0.74, 0.74, 1.31, 0.95, 1.24, 1.28, 1.32, 1.26, 1.28, 1.20, 1.28,
    1.28, 1.56,
];
const LABELS: [&str; 21] = [
    "0", "1", "2", "3", "4", "5", "6", "7", "8", "9", "10", "11", "12", "13", "14", "15", "16", "17", "18", "19", "20",
];
/// Below this the packet carries no usable limiter (as [`fh6_kit::cluster::MIN_LIMITER_RPM`]).
const MIN_LIMITER_RPM: f32 = 1000.0;

/// Where the ring sits: the plate's centre, the lip's radius, the tilt's vertical squash and the
/// lip's face height (local px).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RingGeom {
    pub center: Vec2,
    pub r: f32,
    pub tilt_cos: f32,
    pub h: f32,
}

impl RingGeom {
    /// The point of the lip's foot at `phi` (radians; π/2 is the front, nearest the driver).
    #[must_use]
    pub fn foot(&self, phi: f32) -> Vec2 {
        vec2(
            self.center.x + self.r * phi.cos(),
            self.center.y + self.r * self.tilt_cos * phi.sin(),
        )
    }

    /// The angle of arm position `u` (0 at the front, 1 at the back) on arm `side` (+1 the
    /// driver's left, -1 the right).
    #[must_use]
    pub fn phi(u: f32, side: f32) -> f32 {
        core::f32::consts::FRAC_PI_2 + side * core::f32::consts::PI * u
    }

    /// The jewel's box: over the seam where the arms meet, under the gear.
    #[must_use]
    pub fn jewel(&self) -> Rect {
        let seam = self.foot(Self::phi(1.0, 1.0));
        Rect::from_center_size(seam - vec2(0.0, self.h * 0.5), vec2(JEWEL_W, self.h + 1.0))
    }

    /// The outward screen direction of the ellipse at `phi`.
    #[must_use]
    pub fn normal(&self, phi: f32) -> Vec2 {
        vec2(phi.cos(), phi.sin() / self.tilt_cos.max(1e-3)).normalize_or_zero()
    }
}

/// The ring's state.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Lip {
    /// The arms' fill, 0..=1 over idle..limiter, and where it is going.
    level: f32,
    target: f32,
    idle: f32,
    limiter: f32,
    shift_rpm: f32,
    /// No stage colours and no shift look ([`Signals::no_shift_cue`]).
    no_cue: bool,
    shift: bool,
    /// The limiter's look holds.
    held: bool,
    /// The jewel's light, 0..=1, and whether it changes by itself.
    jewel: f32,
    flickers: bool,
    clock: StrobeClock,
}

impl Lip {
    /// Advances with this frame's signals.
    pub fn update(&mut self, sig: &Signals, hysteresis_rpm: f32, t: f32, dt: f32, style: LimiterStyle) {
        let fin = |v: f32| if v.is_finite() { v } else { 0.0 };
        let rpm = fin(sig.rpm).max(0.0);
        let limiter = if fin(sig.limiter_rpm) >= MIN_LIMITER_RPM {
            fin(sig.limiter_rpm)
        } else {
            fin(sig.max_rpm)
        };
        let idle = fin(sig.idle_rpm).clamp(0.0, (limiter - 1.0).max(0.0));
        self.idle = idle;
        self.limiter = limiter;
        self.shift_rpm = fin(sig.shift_rpm);
        let span = limiter - idle;
        self.target = if span >= 1.0 {
            ((fin(sig.light_rpm()) - idle) / span).clamp(0.0, 1.0)
        } else {
            0.0
        };
        if self.target < self.level {
            let k = 1.0 - (-dt.max(0.0) / RELEASE_TAU).exp();
            self.level += (self.target - self.level) * k;
        }
        if self.level - self.target < SNAP {
            self.level = self.target;
        }
        self.held = sig.on_limiter || sig.limiter_held;
        self.no_cue = sig.no_shift_cue;
        self.shift = if self.no_cue {
            false
        } else if self.held {
            true
        } else if self.shift_rpm < 1.0 || rpm < self.shift_rpm - fin(hysteresis_rpm).max(0.0) {
            false
        } else {
            self.shift || rpm >= self.shift_rpm
        };
        self.clock.update(sig.limiter_light_on(style), dt);
        self.jewel = Strobe::LIMITER.limiter_light(&self.clock, t, style);
        self.flickers = self.clock.running() && style != LimiterStyle::Steady;
    }

    /// True while the ring changes between packets.
    #[must_use]
    pub fn animating(&self) -> bool {
        self.flickers || self.level > self.target
    }

    /// True on the limiter, and while the engine bounces off it.
    #[must_use]
    pub fn held(&self) -> bool {
        self.held
    }

    /// True in the shift state.
    #[cfg(test)]
    #[must_use]
    pub fn shifting(&self) -> bool {
        self.shift
    }

    /// The arms' fill, 0..=1.
    #[cfg(test)]
    #[must_use]
    pub fn level(&self) -> f32 {
        self.level
    }

    /// The jewel's light: white, or `None` while it is dark.
    #[must_use]
    pub fn jewel(&self, palette: &Palette) -> Option<Color> {
        (self.jewel > 0.0).then(|| palette.roles.ink.with_alpha(1.0).fade(self.jewel))
    }

    /// The rpm at the middle of cell `k`.
    #[must_use]
    pub fn cell_rpm(&self, k: usize) -> f32 {
        self.idle + (k as f32 + 0.5) / CELLS as f32 * (self.limiter - self.idle)
    }

    /// The colour of cell `k` (each arm's cell `k` is the same), or `None` when it is dark.
    #[must_use]
    pub fn color(&self, k: usize, palette: &Palette) -> Option<Color> {
        if self.shift {
            let light = if self.held { HELD_LIGHT } else { 1.0 };
            return Some(palette.shift.with_alpha(1.0).intensity(light));
        }
        let lit = self.level > 0.0 && self.level >= (k as f32 + 0.5) / CELLS as f32 - 1e-4;
        if !lit {
            return None;
        }
        let f = if self.shift_rpm >= 1.0 && !self.no_cue {
            self.cell_rpm(k) / self.shift_rpm
        } else {
            0.0
        };
        if f >= palette.stages[0] {
            Some(palette.rev_stage(f.min(0.999)))
        } else {
            Some(at_luminance(palette.primary, QUIET_LUMINANCE))
        }
    }

    /// Fills `out` with the outline of cell `k` on arm `side`: the foot along the plate's rim,
    /// then the top edge `g.h` above it.
    fn cell(g: &RingGeom, k: usize, side: f32, out: &mut [Vec2; 2 * (SEG + 1)]) {
        let u0 = (k as f32 + GAP * 0.5) / CELLS as f32;
        let u1 = (k as f32 + 1.0 - GAP * 0.5) / CELLS as f32;
        for i in 0..=SEG {
            let p = g.foot(RingGeom::phi(u0 + (u1 - u0) * i as f32 / SEG as f32, side));
            out[i] = p;
            out[2 * SEG + 1 - i] = p - vec2(0.0, g.h);
        }
    }

    /// The glass and its edge (only when `glass`: the rendered plate carries its own), the printed
    /// red zone, the 1000 rpm ticks and the limiter mark (all static).
    pub fn draw_body(&self, p: &mut Painter<'_>, g: &RingGeom, palette: &Palette, glass: bool) {
        let ink = palette.roles.ink.with_alpha(1.0);
        let smoke = at_luminance(ink, UNLIT_LUMINANCE);
        let red = at_luminance(palette.roles.warning.with_alpha(1.0), PRINTED_RED_LUMINANCE);
        let edge = at_luminance(ink, TICK_LUMINANCE);
        let mut pts = [Vec2::ZERO; 2 * (SEG + 1)];
        for side in [1.0_f32, -1.0] {
            for k in 0..CELLS {
                Self::cell(g, k, side, &mut pts);
                if glass {
                    p.fill(&Shape::Polygon { points: &pts }, smoke);
                    p.fill(
                        &Shape::Polyline {
                            points: &pts[SEG + 1..],
                            width: 1.0,
                            closed: false,
                        },
                        edge.fade(0.6),
                    );
                }
                if self.shift_rpm >= 1.0 && self.cell_rpm(k) >= self.shift_rpm {
                    p.fill(
                        &Shape::Polyline {
                            points: &pts[..=SEG],
                            width: 3.0,
                            closed: false,
                        },
                        red,
                    );
                }
            }
        }
        // 1000 rpm ticks on the top edge of both arms.
        let span = self.limiter - self.idle;
        if span >= 1.0 {
            let mut rpm = (self.idle / 1000.0).ceil() * 1000.0;
            while rpm <= self.limiter && rpm < 30_000.0 {
                let u = (rpm - self.idle) / span;
                for side in [1.0_f32, -1.0] {
                    let f = g.foot(RingGeom::phi(u, side)) - vec2(0.0, g.h + 2.0);
                    p.fill(&Shape::line(f, f - vec2(0.0, 7.0), 2.0), edge);
                }
                rpm += 1000.0;
            }
        }
        // The limiter mark: where the arms meet, under the gear.
        let back = g.foot(RingGeom::phi(1.0, 1.0)) - vec2(0.0, g.h + 3.0);
        p.fill(&Shape::line(back, back - vec2(0.0, 8.0), 3.0), red);
    }

    /// The lit cells: a soft cell of light with a brighter core inside the glass, spilling as
    /// bloom onto the rim (RL3); over them the jewel, which has no glow.
    pub fn draw_light(&self, p: &mut Painter<'_>, g: &RingGeom, palette: &Palette) {
        if (0..CELLS).any(|k| self.color(k, palette).is_some()) {
            self.draw_cells(p, g, palette);
        }
        if let Some(white) = self.jewel(palette) {
            p.fill(&Shape::round_rect(g.jewel(), JEWEL_CORNER), white);
        }
    }

    fn draw_cells(&self, p: &mut Painter<'_>, g: &RingGeom, palette: &Palette) {
        let mut pts = [Vec2::ZERO; 2 * (SEG + 1)];
        let glow = LayerOptions {
            bloom: Some(GLOW),
            ..LayerOptions::default()
        };
        p.layer(glow, |p| {
            for side in [1.0_f32, -1.0] {
                for k in 0..CELLS {
                    let Some(color) = self.color(k, palette) else {
                        continue;
                    };
                    Self::cell(g, k, side, &mut pts);
                    p.fill(&Shape::Polygon { points: &pts }, color.intensity(0.55));
                    // The core: the middle half of the face at full strength.
                    let mut core = pts;
                    for i in 0..=SEG {
                        let (foot, top) = (pts[i], pts[2 * SEG + 1 - i]);
                        core[i] = foot.lerp(top, 0.25);
                        core[2 * SEG + 1 - i] = foot.lerp(top, 0.75);
                    }
                    p.fill(&Shape::Polygon { points: &core }, color);
                }
            }
        });
    }

    /// The thousands that have a numeral, and its box, `cap` high: on the left arm, outside the lip.
    /// One that would touch `gear` is left out, for its tick stays.
    pub fn numerals(&self, g: &RingGeom, cap: f32, gear: Rect) -> impl Iterator<Item = (usize, Rect)> {
        let (g, idle, limiter) = (*g, self.idle, self.limiter);
        let span = limiter - idle;
        // They are closest at the ring's side, where the arm runs straight up the screen.
        let pitch = g.r * g.tilt_cos * core::f32::consts::PI * 1000.0 / span.max(1.0);
        let step = if pitch < NUMERAL_PITCH * cap { 2 } else { 1 };
        let shown = if span < 1.0 || cap <= 0.0 { 0 } else { LABELS.len() };
        (0..shown).step_by(step).filter_map(move |n| {
            let rpm = n as f32 * 1000.0;
            if rpm < idle || rpm > limiter {
                return None;
            }
            let phi = RingGeom::phi((rpm - idle) / span, 1.0);
            let edge = g.foot(phi) - vec2(0.0, if phi.sin() < 0.0 { g.h } else { 0.0 });
            let (out, size) = (g.normal(phi), vec2(NUMERAL_W[n], 1.0) * cap);
            let area = Rect::from_center_size(edge + out * way_out(out, size * 0.5, NUMERAL_GAP), size);
            (!touch(&area, &gear)).then_some((n, area))
        })
    }

    /// Draws the numerals clear of `gear`: those the revs have passed in `lit`.
    pub fn draw_numerals(&self, p: &mut Painter<'_>, g: &RingGeom, style: &TextStyle, gear: Rect, ink: [Color; 2]) {
        let [lit, unlit] = ink;
        let level_rpm = self.idle + self.level * (self.limiter - self.idle);
        for (n, area) in self.numerals(g, style.cap, gear) {
            let ink = if n as f32 * 1000.0 <= level_rpm + 0.5 {
                lit
            } else {
                unlit
            };
            p.text(area.center(), LABELS[n], &style.paint(ink));
        }
    }
}

/// How far along `out` (a unit vector) the middle of a box with these half sides lies when the box
/// is `gap` from where it set out.
fn way_out(out: Vec2, half: Vec2, gap: f32) -> f32 {
    let (x, y) = (out.x.abs().max(1e-4), out.y.abs().max(1e-4));
    let (side, end) = ((gap + half.x) / x, (gap + half.y) / y);
    if side * y <= half.y {
        return side;
    }
    if end * x <= half.x {
        return end;
    }
    // Nearest with a corner.
    let to = x * half.x + y * half.y;
    to + (to * to - half.x * half.x - half.y * half.y + gap * gap)
        .max(0.0)
        .sqrt()
}

/// Whether two boxes share any area.
fn touch(a: &Rect, b: &Rect) -> bool {
    let both = a.intersect(b);
    both.max.x > both.min.x && both.max.y > both.min.y
}

/// `c` scaled in linear light to relative luminance `l` (alpha 1).
#[must_use]
pub fn at_luminance(c: Color, l: f32) -> Color {
    let c = c.with_alpha(1.0);
    let lc = c.luminance();
    if lc > 1e-5 {
        c.intensity(l / lc)
    } else {
        c
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use fh6_kit::Tokens;

    const DT: f32 = 1.0 / 60.0;

    fn palette() -> Palette {
        Palette::family(&Tokens::default(), "fluidGenerative")
    }

    fn sig(rpm: f32, on_limiter: bool) -> Signals {
        Signals {
            rpm,
            max_rpm: 8700.0,
            limiter_rpm: 8700.0,
            idle_rpm: 800.0,
            shift_rpm: 8439.0,
            on_limiter,
            limiter_held: on_limiter,
            shift_fraction: rpm / 8439.0,
            ..Signals::default()
        }
    }

    /// The look of the ring as one value per state, for comparisons.
    fn look(l: &Lip, pal: &Palette) -> Vec<Option<[u8; 3]>> {
        (0..CELLS)
            .map(|k| {
                l.color(k, pal).map(|c| {
                    let [r, g, b, _] = c.to_srgb8();
                    [r, g, b]
                })
            })
            .collect()
    }

    fn run(l: &mut Lip, s: &Signals, frames: usize) {
        for i in 0..frames {
            l.update(s, 120.0, i as f32 * DT, DT, LimiterStyle::Strobe);
        }
    }

    /// The light of the whole ring with its jewel: luminance times area, over a cell's area.
    fn light(l: &Lip, pal: &Palette) -> f32 {
        let of = |c: Option<Color>| c.map_or(0.0, |c| c.luminance() * c.a);
        // A cell is 62 px of the cockpit's ring long.
        2.0 * (0..CELLS).map(|k| of(l.color(k, pal))).sum::<f32>() + of(l.jewel(pal)) * JEWEL_W / 62.0
    }

    #[test]
    fn the_four_states_are_four_pictures() {
        let pal = palette();
        let mut l = Lip::default();
        run(&mut l, &sig(800.0, false), 3);
        let rest = look(&l, &pal);
        run(&mut l, &sig(7900.0, false), 3);
        let build = look(&l, &pal);
        run(&mut l, &sig(8500.0, false), 3);
        let shift = look(&l, &pal);
        let mut lim = l;
        lim.update(&sig(8680.0, true), 120.0, 0.0, DT, LimiterStyle::Strobe);
        let limiter = look(&lim, &pal);
        assert!(rest.iter().all(Option::is_none), "nothing lit at idle");
        assert!(build.iter().any(Option::is_some) && build.iter().any(Option::is_none));
        assert!(shift.iter().all(Option::is_some), "the shift lights every cell");
        assert!(l.jewel(&pal).is_none(), "the jewel is dark at the shift");
        assert!(lim.jewel(&pal).is_some(), "the strobe's first frame is lit (RL9)");
        for (a, b) in [(&rest, &build), (&build, &shift), (&shift, &limiter)] {
            assert_ne!(a, b);
        }
    }

    #[test]
    fn the_shift_is_the_brightest_ring() {
        // RL11: the light of the whole rev element, summed over its area.
        let pal = palette();
        let mut l = Lip::default();
        l.update(&sig(8500.0, false), 120.0, 0.0, DT, LimiterStyle::Strobe);
        let shift = light(&l, &pal);
        l.update(&sig(8680.0, true), 120.0, DT, DT, LimiterStyle::Strobe);
        assert!(
            light(&l, &pal) < 0.75 * shift,
            "{} on the limiter, {shift}",
            light(&l, &pal)
        );
        for rpm in (800..8439).step_by(50) {
            let mut l = Lip::default();
            l.update(&sig(rpm as f32, false), 120.0, 0.0, DT, LimiterStyle::Strobe);
            assert!(light(&l, &pal) < shift, "{rpm} rpm: {} of {shift}", light(&l, &pal));
        }
    }

    #[test]
    fn the_shift_is_steady_and_only_the_jewel_strobes() {
        let pal = palette();
        let mut l = Lip::default();
        // Held between the shift point and the limiter for 2 s: never dark, never the limiter.
        l.update(&sig(8500.0, false), 120.0, 0.0, DT, LimiterStyle::Strobe);
        let first = look(&l, &pal);
        for i in 1..120 {
            l.update(&sig(8500.0, false), 120.0, i as f32 * DT, DT, LimiterStyle::Strobe);
            assert_eq!(look(&l, &pal), first, "frame {i}: the shift state is steady (RL5, RL7)");
            assert!(l.jewel(&pal).is_none(), "frame {i}");
        }
        // An engine that bounces off its limiter, 6 frames on it and 4 under the shift point: the
        // jewel goes dark and lit, the ring stands still at half its light.
        let half = Some(pal.shift.intensity(HELD_LIGHT));
        let (mut dark, mut lit) = (0, 0);
        for i in 0..60 {
            let on = i % 10 < 6;
            let mut s = sig(if on { 8680.0 } else { 8300.0 }, on);
            s.limiter_held = true;
            s.limiter_peak_rpm = 8690.0;
            l.update(&s, 120.0, i as f32 * DT, DT, LimiterStyle::Strobe);
            assert!((0..CELLS).all(|k| l.color(k, &pal) == half), "frame {i}");
            if l.jewel(&pal).is_some() {
                lit += 1;
            } else {
                dark += 1;
            }
        }
        assert!(dark >= 15 && lit >= 15, "{lit} frames lit, {dark} dark");
        // The end of the hold brings the build-up back on the same frame.
        l.update(&sig(6000.0, false), 120.0, 1.0, DT, LimiterStyle::Strobe);
        assert!(!l.held() && !l.shifting() && l.jewel(&pal).is_none());
    }

    #[test]
    fn the_jewel_fits_the_strip() {
        // RL13: what strobes is at most 42 px on its longest side, in both views (the cluster's
        // COCKPIT and HOOD lips), and stands on the seam.
        for (r, tilt_cos, h) in [(568.0_f32, 0.241_922_f32, 16.0_f32), (508.0, 0.173_648, 13.0)] {
            let g = RingGeom {
                center: Vec2::ZERO,
                r,
                tilt_cos,
                h,
            };
            let b = g.jewel();
            assert!(b.max.x - b.min.x <= 42.0 && b.max.y - b.min.y <= 42.0, "{b:?}");
            assert!((b.max.x + b.min.x).abs() < 1e-3, "{b:?}");
            assert!(b.contains(g.foot(RingGeom::phi(1.0, 1.0)) - vec2(0.0, h * 0.5)));
        }
    }

    #[test]
    fn a_fade_lands_on_its_target_and_the_ring_rests() {
        for hz in [60.0_f32, 120.0, 144.0] {
            let mut l = Lip::default();
            l.update(&sig(6000.0, false), 120.0, 0.0, 1.0 / hz, LimiterStyle::Strobe);
            assert!(!l.animating(), "{hz} Hz: up at once");
            for i in 0..(0.4 * hz) as usize {
                l.update(
                    &sig(3000.0, false),
                    120.0,
                    i as f32 / hz,
                    1.0 / hz,
                    LimiterStyle::Strobe,
                );
            }
            assert_eq!(l.level(), (3000.0 - 800.0) / 7900.0, "{hz} Hz");
            assert!(!l.animating(), "{hz} Hz: at a steady rpm the ring rests");
        }
    }

    #[test]
    fn the_shift_releases_under_its_hysteresis_and_never_shows_without_a_cue() {
        let pal = palette();
        let mut l = Lip::default();
        run(&mut l, &sig(8450.0, false), 2);
        assert!(l.shifting());
        run(&mut l, &sig(8439.0 - 60.0, false), 2);
        assert!(l.shifting(), "held inside the 120 rpm hysteresis");
        run(&mut l, &sig(8439.0 - 130.0, false), 1);
        assert!(!l.shifting(), "released on the crossing frame (RL10)");
        let mut top = sig(8500.0, false);
        top.no_shift_cue = true;
        run(&mut l, &top, 3);
        assert!(!l.shifting(), "no shift cue in the top gear (RL17)");
        // The arms fill in the quiet primary alone, also on the limiter; there the jewel shows.
        let quiet = at_luminance(pal.primary, QUIET_LUMINANCE);
        for on_limiter in [false, true] {
            top.on_limiter = on_limiter;
            top.limiter_held = on_limiter;
            l.update(&top, 120.0, 0.0, DT, LimiterStyle::Strobe);
            let cells: Vec<_> = (0..CELLS).filter_map(|k| l.color(k, &pal)).collect();
            assert!(
                cells.len() >= CELLS - 1 && cells.iter().all(|c| *c == quiet),
                "{cells:?}"
            );
            assert_eq!(l.jewel(&pal).is_some(), on_limiter);
        }
    }

    #[test]
    fn the_limiter_implies_the_shift_at_every_osd_shift_point() {
        for pct in [0.80_f32, 0.97, 1.00] {
            let mut s = sig(8680.0, true);
            s.shift_rpm = (8700.0 * pct).min(0.985 * 8700.0);
            let mut l = Lip::default();
            l.update(&s, 120.0, 0.0, DT, LimiterStyle::Strobe);
            assert!(l.shifting() && l.held(), "shift point {pct} (RL6)");
        }
    }

    #[test]
    fn the_zone_follows_the_car_at_any_limiter() {
        // RL15: the red zone starts at shift_rpm and the scale ends at limiter_rpm, never at a
        // rounded scale end.
        for limiter in [4500.0_f32, 7000.0, 7050.0, 8700.0, 9500.0, 12_000.0, 18_000.0, 21_000.0] {
            let mut s = sig(0.0, false);
            s.max_rpm = limiter;
            s.limiter_rpm = limiter;
            s.shift_rpm = limiter * 0.97;
            let mut l = Lip::default();
            l.update(&s, 120.0, 0.0, DT, LimiterStyle::Strobe);
            assert!((l.cell_rpm(CELLS - 1) - limiter).abs() < (limiter - 800.0) / CELLS as f32);
            let first_red = (0..CELLS).find(|&k| l.cell_rpm(k) >= s.shift_rpm);
            assert!(first_red.is_some(), "limiter {limiter}: a red zone exists");
            if let Some(k) = first_red {
                assert!(k == 0 || l.cell_rpm(k - 1) < s.shift_rpm);
            }
        }
    }

    #[test]
    fn hostile_signals_keep_the_ring_dark_and_finite() {
        let pal = palette();
        let mut l = Lip::default();
        let mut s = sig(f32::NAN, false);
        s.max_rpm = f32::INFINITY;
        s.limiter_rpm = f32::NAN;
        s.idle_rpm = -5.0;
        s.shift_rpm = f32::NAN;
        run(&mut l, &s, 3);
        assert!(look(&l, &pal).iter().all(Option::is_none));
        let g = RingGeom {
            center: vec2(0.0, 45.0),
            r: 568.0,
            tilt_cos: 0.24,
            h: 16.0,
        };
        let mut pts = [Vec2::ZERO; 2 * (SEG + 1)];
        Lip::cell(&g, CELLS - 1, -1.0, &mut pts);
        assert!(pts.iter().all(|p| p.x.is_finite() && p.y.is_finite()));
    }

    #[test]
    fn the_quiet_parts_stay_under_the_static_cap() {
        let pal = palette();
        for c in [
            at_luminance(pal.primary, QUIET_LUMINANCE),
            at_luminance(pal.roles.ink, UNLIT_LUMINANCE),
            at_luminance(pal.roles.warning, PRINTED_RED_LUMINANCE),
            at_luminance(pal.roles.ink, TICK_LUMINANCE),
        ] {
            assert!(c.luminance() <= 0.20 + 1e-4, "{c:?}");
        }
    }
}
