//! The lip ring: the plate's own sand lip (the lab plate has one, so the sand stays on), made of
//! smoked glass with light cells inside it. It is the dash's one rev instrument (rev-limiter
//! spec RL1, RL2): two arms of `CELLS` cells each start at the front of the plate, nearest the
//! driver, climb both sides and meet at the back rim, right under the gear (RL20).
//!
//! Four states (RL4), all read from [`Signals`] (RL8):
//! - rest and build-up: an arm cell lights when the rpm reaches its share of idle..limiter, with
//!   0 ms attack and the tokens' short release. Below stage 1 a lit cell is the primary held at
//!   the static cap (RL18); from stage 1 of the shift rpm it takes the stage colour;
//! - shift: from `shift_rpm` every cell shows the steady shift lamp ([`Palette::shift_lamp`],
//!   RL5, RL11), released `hysteresis_rpm` under it (RL10); never when `no_shift_cue` (RL17);
//! - limiter: only [`Signals::on_limiter`] strobes (10 Hz, lit on its first frame; the 2 Hz
//!   breath with reduced flash), in the ink colour, and only the last `STROBE_CELLS` of each arm,
//!   which meet beside the gear (RL20) and stay inside the 42 px strip height near the back of
//!   the ellipse (RL13; the whole ring ran 114 px tall at its sides in the flash audit of
//!   2026-12-16). The rest of the ring holds the steady shift lamp, so the limiter is a different
//!   picture from the shift (RL4, RL14). The sand's steady warming is drawn by the cluster.
use fh6_kit::{vec2, Color, LayerOptions, Painter, Palette, Shape, Signals, Strobe, StrobeClock, TextStyle, Vec2};

/// Cells per arm.
pub const CELLS: usize = 24;
/// Cells per arm that strobe on the limiter: the last 30° of each arm, beside the gear.
pub const STROBE_CELLS: usize = 4;
/// The gap between cells, as a share of a cell's arc.
const GAP: f32 = 0.16;
/// Base-edge samples per cell.
const SEG: usize = 4;
/// Release time constant of the cells (tokens: release <= 50 ms).
const RELEASE_TAU: f32 = 0.025;
/// Relative luminance of a cell lit below stage 1 and of the unlit glass, the printed red and
/// the ticks: all under the static cap of 0.20 (RL18).
const QUIET_LUMINANCE: f32 = 0.18;
const UNLIT_LUMINANCE: f32 = 0.006;
const PRINTED_RED_LUMINANCE: f32 = 0.05;
const TICK_LUMINANCE: f32 = 0.12;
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

    /// The outward screen direction of the ellipse at `phi`.
    #[must_use]
    pub fn normal(&self, phi: f32) -> Vec2 {
        vec2(phi.cos(), phi.sin() / self.tilt_cos.max(1e-3)).normalize_or_zero()
    }
}

/// The ring's state.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Lip {
    /// The arms' fill, 0..=1 over idle..limiter.
    level: f32,
    idle: f32,
    limiter: f32,
    shift_rpm: f32,
    shift: bool,
    on_limiter: bool,
    strobe_on: bool,
    breath: f32,
    clock: StrobeClock,
}

impl Lip {
    /// Advances with this frame's signals.
    pub fn update(&mut self, sig: &Signals, hysteresis_rpm: f32, t: f32, dt: f32, reduced_flash: bool) {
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
        let target = if span >= 1.0 {
            ((rpm - idle) / span).clamp(0.0, 1.0)
        } else {
            0.0
        };
        if target >= self.level {
            self.level = target;
        } else {
            let k = 1.0 - (-dt.max(0.0) / RELEASE_TAU).exp();
            self.level += (target - self.level) * k;
        }
        self.on_limiter = sig.on_limiter;
        let hysteresis = fin(hysteresis_rpm).max(0.0);
        self.shift = if sig.no_shift_cue {
            false
        } else if self.shift_rpm < 1.0 {
            sig.on_limiter
        } else if sig.on_limiter || rpm >= self.shift_rpm {
            true
        } else if rpm < self.shift_rpm - hysteresis {
            false
        } else {
            self.shift
        };
        self.clock.update(self.on_limiter, dt);
        self.strobe_on = Strobe::LIMITER.lit(&self.clock);
        self.breath = Strobe::breath(t);
        if reduced_flash {
            self.strobe_on = true;
        } else {
            self.breath = 1.0;
        }
    }

    /// True while the ring changes between packets.
    #[must_use]
    pub fn animating(&self) -> bool {
        self.on_limiter || (self.level > 0.0 && self.level < 1.0)
    }

    /// True on the limiter.
    #[must_use]
    pub fn on_limiter(&self) -> bool {
        self.on_limiter
    }

    /// True in the shift state.
    #[cfg(test)]
    #[must_use]
    pub fn shifting(&self) -> bool {
        self.shift
    }

    /// The rpm at the middle of cell `k`.
    #[must_use]
    pub fn cell_rpm(&self, k: usize) -> f32 {
        self.idle + (k as f32 + 0.5) / CELLS as f32 * (self.limiter - self.idle)
    }

    /// The colour of cell `k` (each arm's cell `k` is the same), or `None` when it is dark.
    #[must_use]
    pub fn color(&self, k: usize, palette: &Palette) -> Option<Color> {
        if self.on_limiter && k >= CELLS - STROBE_CELLS {
            return self
                .strobe_on
                .then(|| palette.roles.ink.with_alpha(1.0).fade(self.breath));
        }
        if self.shift {
            return Some(palette.shift_lamp());
        }
        let lit = self.level > 0.0 && self.level >= (k as f32 + 0.5) / CELLS as f32 - 1e-4;
        if !lit {
            return None;
        }
        let f = if self.shift_rpm >= 1.0 {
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

    /// The glass (only when `glass`: the rendered plate carries its own), the printed red zone,
    /// the 1000 rpm ticks and the limiter mark (all static).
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
                }
                p.fill(
                    &Shape::Polyline {
                        points: &pts[SEG + 1..],
                        width: 1.0,
                        closed: false,
                    },
                    edge.fade(0.6),
                );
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
                    let f = g.foot(RingGeom::phi(u, side)) - vec2(0.0, g.h + 1.0);
                    p.fill(&Shape::line(f, f - vec2(0.0, 6.0), 2.0), edge);
                }
                rpm += 1000.0;
            }
        }
        // The limiter mark: where the arms meet, under the gear.
        let back = g.foot(RingGeom::phi(1.0, 1.0)) - vec2(0.0, g.h + 2.0);
        p.fill(&Shape::line(back, back - vec2(0.0, 10.0), 3.0), red);
    }

    /// The lit cells: a soft cell of light with a brighter core inside the glass, spilling as
    /// bloom onto the rim (RL3).
    pub fn draw_light(&self, p: &mut Painter<'_>, g: &RingGeom, palette: &Palette) {
        let any = (0..CELLS).any(|k| self.color(k, palette).is_some());
        if !any {
            return;
        }
        let mut pts = [Vec2::ZERO; 2 * (SEG + 1)];
        p.layer(LayerOptions::bloom(), |p| {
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

    /// The thousands on the left arm, outside the lip (none when `cap` is 0).
    pub fn draw_numerals(&self, p: &mut Painter<'_>, g: &RingGeom, style: &TextStyle, lit: Color, unlit: Color) {
        const LABELS: [&str; 21] = [
            "0", "1", "2", "3", "4", "5", "6", "7", "8", "9", "10", "11", "12", "13", "14", "15", "16", "17", "18",
            "19", "20",
        ];
        let span = self.limiter - self.idle;
        if span < 1.0 || style.cap <= 0.0 {
            return;
        }
        let gap = 22.0 + style.cap * 0.6;
        let level_rpm = self.idle + self.level * span;
        for (n, label) in LABELS.iter().enumerate() {
            let rpm = n as f32 * 1000.0;
            if rpm < self.idle || rpm > self.limiter {
                continue;
            }
            let phi = RingGeom::phi((rpm - self.idle) / span, 1.0);
            let mut at = g.foot(phi) + g.normal(phi) * gap;
            if phi.sin() < 0.0 {
                at.y -= g.h;
            }
            let ink = if rpm <= level_rpm + 0.5 { lit } else { unlit };
            p.text(at, label, &style.paint(ink));
        }
    }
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
            l.update(s, 120.0, i as f32 * DT, DT, false);
        }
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
        lim.update(&sig(8680.0, true), 120.0, 0.0, DT, false);
        let limiter = look(&lim, &pal);
        assert!(rest.iter().all(Option::is_none), "nothing lit at idle");
        assert!(build.iter().any(Option::is_some) && build.iter().any(Option::is_none));
        assert!(shift.iter().all(Option::is_some), "the shift lights every cell");
        assert!(
            limiter.iter().all(Option::is_some),
            "the strobe's first frame is lit (RL9)"
        );
        for (a, b) in [(&rest, &build), (&build, &shift), (&shift, &limiter)] {
            assert_ne!(a, b);
        }
    }

    #[test]
    fn the_shift_is_steady_and_only_the_limiter_strobes() {
        let pal = palette();
        let mut l = Lip::default();
        // Held between the shift point and the limiter for 2 s: never dark, never the limiter.
        let first = {
            l.update(&sig(8500.0, false), 120.0, 0.0, DT, false);
            look(&l, &pal)
        };
        for i in 1..120 {
            l.update(&sig(8500.0, false), 120.0, i as f32 * DT, DT, false);
            assert_eq!(look(&l, &pal), first, "frame {i}: the shift state is steady (RL5, RL7)");
        }
        // On the limiter the cells beside the gear go dark within the first 0.1 s (10 Hz); the
        // rest of the ring never does and holds the shift lamp.
        let mut dark = false;
        for i in 0..8 {
            l.update(&sig(8680.0, true), 120.0, i as f32 * DT, DT, false);
            let cells = look(&l, &pal);
            dark |= cells[CELLS - STROBE_CELLS..].iter().all(Option::is_none);
            assert_eq!(
                &cells[..CELLS - STROBE_CELLS],
                &first[..CELLS - STROBE_CELLS],
                "frame {i}"
            );
        }
        assert!(dark, "the limiter strobes");
    }

    #[test]
    fn the_strobe_beside_the_gear_fits_the_strip_height() {
        // RL13: what strobes is no taller than 42 px, the lip's face and its curve together, in
        // both views (the cluster's COCKPIT and HOOD lips).
        for (r, tilt_cos, h) in [(568.0_f32, 0.241_922_f32, 16.0_f32), (508.0, 0.173_648, 13.0)] {
            let g = RingGeom {
                center: Vec2::ZERO,
                r,
                tilt_cos,
                h,
            };
            let mut pts = [Vec2::ZERO; 2 * (SEG + 1)];
            let (mut lo, mut hi) = (f32::MAX, f32::MIN);
            for side in [1.0_f32, -1.0] {
                for k in CELLS - STROBE_CELLS..CELLS {
                    Lip::cell(&g, k, side, &mut pts);
                    for q in &pts {
                        lo = lo.min(q.y);
                        hi = hi.max(q.y);
                    }
                }
            }
            assert!(hi - lo <= 42.0, "r {r}: {} px", hi - lo);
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
        let [r, g, b, _] = pal.shift_lamp().to_srgb8();
        let cells = look(&l, &pal);
        assert!(cells.iter().any(Option::is_some), "the build-up still shows");
        assert!(cells.iter().all(|c| *c != Some([r, g, b])), "never the shift lamp");
    }

    #[test]
    fn the_limiter_implies_the_shift_at_every_osd_shift_point() {
        for pct in [0.80_f32, 0.97, 1.00] {
            let mut s = sig(8680.0, true);
            s.shift_rpm = (8700.0 * pct).min(0.985 * 8700.0);
            let mut l = Lip::default();
            l.update(&s, 120.0, 0.0, DT, false);
            assert!(l.shifting() && l.on_limiter(), "shift point {pct} (RL6)");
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
            l.update(&s, 120.0, 0.0, DT, false);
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
