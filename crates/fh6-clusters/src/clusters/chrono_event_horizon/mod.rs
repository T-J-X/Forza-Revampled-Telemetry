//! Chrono Event Horizon (`ClusterTheme::ChronoEventHorizon`), catalog row 22.
//! Sci-Fi category, Sci-Fi family, cockpit.
//!
//! **First build (CLUSTER_PROMPT step 5).** A Schwarzschild black hole seen at 84°: the
//! accretion disk's lensed primary image (the arch over the shadow and the near band in front
//! of it), the secondary image under the shadow and the photon ring, drawn as Keplerian-sheared
//! filaments from tables computed once ([`lens`]). The disk is the tach: its light runs from
//! the near band's left, out round the left tip, over the arch and down to the right, to the
//! revs (RESEARCH.md §12.1 #5). The gear sits in the shadow, the speed and the logo zone float
//! on black, and fifteen pods ride a fixed path over the arch. The reference look is the
//! lit-disk plate (`D:\FH6\dashes\chrono_event_horizon\masters\chrono_event_horizon_lit_disk\`,
//! stage 4 passed 2026-12-16); nothing baked draws the figure.
//!
//! Zones (local 4K px around the anchor (1920, 1835)):
//!
//! | Zone | Where |
//! |---|---|
//! | hole centre | (0, 20) |
//! | r_s | 44.26 × m px, m = 0.90 + 0.25 × rpm fraction (shadow Ø 207 to 265) |
//! | disk | r 3 to 10.81 / m r_s: the outer edge pinned at 500 px unlensed half-width |
//! | secondary image | r 3 to 6 r_s |
//! | gear | cap 160, centred in the shadow |
//! | shift pods | 15 × 34 × 28 px on the m = 1.15 visible rim (r 10.47) offset 37 px, 13° to 167° |
//! | speed | centre (600, −215), cap 96; unit at (690, −122) |
//! | logo zone | (−720, −250, 280, 64) |

pub mod lens;

use crate::catalog::Category;
use crate::common::hero_gear::HeroGear;
use crate::common::label::{logo_zone, LogoVariant};
use crate::common::shift::{PodShape, PodStyle};
use crate::common::speed::TabularSpeed;
use crate::common::type_sets::TypeSet;
use crate::common::ShiftLights;
use fh6_kit::cluster::Setup;
use fh6_kit::math::finite_or;
use fh6_kit::{
    vec2, Align, BlendMode, Cluster, FontId, FrameInput, Gradient, LayerOptions, Layout, Logo, Painter, Palette, Rect,
    Shape, Spring, Stroke, TextStyle, VAlign, Vec2,
};
use lens::{Disk, DiskSpec, Ring};
use std::f32::consts::TAU;

/// The hole's centre, 20 px below the anchor (RESEARCH.md §12 #4).
const HOLE: Vec2 = Vec2 { x: 0.0, y: 20.0 };

/// One Schwarzschild radius at m = 1, in local px (§11.4).
const RS_PX: f32 = 44.26;

/// Mass scale at idle and its rise to the limiter (§12.1 #2).
const M_IDLE: f32 = 0.90;
const M_SPAN: f32 = 0.25;

/// The mass scale the shift-pod path is fixed at (§12 #9).
const M_POD_PATH: f32 = 1.15;

/// The disk's outer edge is pinned at 500 px half-width (§11.4 item 2): r_out = 10.81 / m r_s,
/// so the hole grows into a disk of fixed size.
const R_OUT_M1: f32 = 10.81;

/// The disk tables' inputs (§12 #1, #7): the primary annuli reach r_out at the smallest m.
const SPEC: DiskSpec = DiskSpec {
    inclination_deg: 84.0,
    primary: (3.0, 12.02),
    secondary: (3.0, 6.0),
    rings: (28, 8),
    phis: 360,
    doppler_p: 0.512,
};

/// Filaments: their width in px, and how many per annulus at r = 1 r_s (more further out).
const FILAMENT_W: f32 = 3.0;
const CHUNKS_BASE: usize = 8;
const CHUNKS_PER_RS: f32 = 1.6;

/// Points per filament (a polyline of at most 8 segments stays cheap).
const CHUNK_POINTS: usize = 7;
/// The longest filament segment on screen, px.
const SEGMENT_PX: f32 = 7.0;
/// The soft body under the lit runs (board §12.6): width and share of the run's light, more
/// on the approaching side.
const BODY_W: f32 = 14.0;
const BODY_BASE: f32 = 0.16;
const BODY_APPROACH: f32 = 0.22;

/// Disk light: the lit floor and the flux curve; the hot inner edge; the rest light under the
/// 0.20 static cap; the exposure that brings the lit peak to about 1 (the plate's values).
const LIT_FLOOR: f32 = 0.35;
const FLUX_GAMMA: f32 = 0.85;
const HOT_GAIN: f32 = 0.9;
const REST_BASE: f32 = 0.10;
const REST_FLUX: f32 = 0.06;
const REST_GAIN: f32 = 0.95;
const EXPOSURE: f32 = 0.95;
const APPROACH_WHITE: f32 = 0.8;

/// Lead · Design stage 4 (a): where the light goes white the grain fades to one smooth level.
const CORE_FADE: f32 = 1.4;
const CORE_LEVEL: f32 = 0.62;

/// The disk dims to this share once the first shift stage lights (§12 #11).
const STAGE_DIM: f32 = 0.6;

/// Orbit advection per metre travelled, in units of r_s / c (frozen when parked).
const ADVECT_PER_M: f32 = 0.25;

/// Shift pods (§12 #9).
const PODS: u32 = 15;
const POD_PX: f32 = 34.0;
const POD_OFFSET: f32 = 37.0;
const POD_FROM_DEG: f32 = 13.0;
const POD_TO_DEG: f32 = 167.0;

/// Gear cap height (§12.1 #3).
const GEAR_CAP: f32 = 160.0;

/// Speed, unit and logo zone.
const SPEED_AT: Vec2 = Vec2 { x: 600.0, y: -215.0 };
const SPEED_CAP: f32 = 96.0;
const UNIT_AT: Vec2 = Vec2 { x: 690.0, y: -122.0 };
const UNIT_CAP: f32 = 30.0;
const LOGO_ZONE: Rect = Rect {
    min: Vec2 { x: -720.0, y: -250.0 },
    max: Vec2 { x: -440.0, y: -186.0 },
};

/// Static ink of the unit and the unpassed numerals: luminance 0.198, under the 0.20 cap.
const STATIC_INK: f32 = 0.198;

/// Numerals on the rim (§12.2): cap 30, unpassed ink 0.5, passed 1.0, with a soft knockout.
const NUMERAL_CAP: f32 = 30.0;
const NUMERAL_KNOCKOUT: f32 = 30.0;

/// One filament: an arc of an annulus that moves with the orbit.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Chunk {
    /// Index into the primary (or, past the primary count, the secondary) annuli.
    ring: u16,
    /// Orbit angle of its start at τ = 0.
    phi0: f32,
    /// Angular length.
    span: f32,
    /// Its share of the light (the procedural grain).
    grain: f32,
    /// Polylines it is drawn as, so no segment is longer than about 7 px at the largest m
    /// (the underside image sweeps fast where it wraps under the shadow).
    pieces: u8,
}

/// A small seeded hash (no state; the same disk every run).
fn hash01(mut x: u32) -> f32 {
    x ^= x >> 16;
    x = x.wrapping_mul(0x7feb_352d);
    x ^= x >> 15;
    x = x.wrapping_mul(0x846c_a68b);
    x ^= x >> 16;
    (x >> 8) as f32 / (1u32 << 24) as f32
}

/// The filaments of every annulus, seeded.
fn build_chunks(disk: &Disk) -> Vec<Chunk> {
    let mut out = Vec::new();
    let rings = disk.primary.iter().chain(&disk.secondary);
    for (ri, ring) in rings.enumerate() {
        let n = CHUNKS_BASE + (ring.r * CHUNKS_PER_RS) as usize;
        let step = TAU / n as f32;
        // The ring's fastest screen sweep, in r_s per radian of orbit angle.
        let dphi = TAU / ring.pos.len().max(1) as f32;
        let sweep = ring
            .pos
            .windows(2)
            .fold(0.0_f32, |m, w| m.max((w[1] - w[0]).length() / dphi));
        let rs_max = RS_PX * (M_IDLE + M_SPAN);
        for k in 0..n {
            let seed = (ri as u32) * 1009 + k as u32 * 31 + 7;
            let jitter = (hash01(seed) - 0.5) * 0.5 * step;
            let span = step * (0.45 + 0.45 * hash01(seed ^ 0x9e37));
            // Lanes: a few bright runs among dimmer ones (the plate's lane contrast).
            let g = hash01(seed ^ 0x51ed);
            let grain = 0.25 + 0.75 * g * g;
            let seg = SEGMENT_PX * (CHUNK_POINTS - 1) as f32;
            let pieces = (sweep * span * rs_max / seg).ceil().clamp(1.0, 8.0) as u8;
            out.push(Chunk {
                ring: ri as u16,
                phi0: k as f32 * step + jitter,
                span,
                grain,
                pieces,
            });
        }
    }
    out
}

/// The outer radius at mass scale `m`, in r_s.
fn r_out(m: f32) -> f32 {
    R_OUT_M1 / m.max(0.1)
}

/// The visible rim at mass scale `m`: the annulus about 0.35 r_s inside r_out, where the edge's
/// fade is half done.
fn rim_ring(disk: &Disk, m: f32) -> Option<&Ring> {
    let want = r_out(m) - 0.35;
    disk.primary
        .iter()
        .filter(|r| r.r <= want + 0.2)
        .min_by(|a, b| (a.r - want).abs().total_cmp(&(b.r - want).abs()))
}

/// Pod height as a share of its width.
const POD_ASPECT: f32 = 0.82;

/// The shift pods' centres on the fixed path over the arch.
fn pod_centres(outer: &Ring) -> [Vec2; PODS as usize] {
    let mut out = [Vec2::ZERO; PODS as usize];
    let n = outer.pos.len().saturating_sub(1);
    for (k, c) in out.iter_mut().enumerate() {
        let t = k as f32 / (PODS - 1) as f32;
        let theta = (POD_FROM_DEG + (POD_TO_DEG - POD_FROM_DEG) * t).to_radians();
        // The outer rim's radius in that direction, from the arch's points (y < 0, above).
        let mut best = (f32::MAX, 0.0_f32);
        for p in outer.pos.iter().take(n) {
            if p.y >= 0.0 {
                continue;
            }
            let a = (-p.y).atan2(p.x);
            let d = (a - theta).abs();
            if d < best.0 {
                best = (d, p.length());
            }
        }
        let dir = vec2(theta.cos(), -theta.sin());
        *c = HOLE + dir * (best.1 * RS_PX * M_POD_PATH + POD_OFFSET);
    }
    out
}

/// The faces this cluster sets (resolved once; a user display font replaces the gear).
#[derive(Debug, Clone, Copy, PartialEq)]
struct Faces {
    gear: FontId,
    figures: FontId,
    numeral: FontId,
    label: FontId,
    wordmark: FontId,
    role_display: FontId,
}

/// Chrono Event Horizon.
#[derive(Debug)]
pub struct ChronoEventHorizon {
    disk: &'static Disk,
    chunks: Vec<Chunk>,
    pods: [Vec2; PODS as usize],
    faces: Faces,
    palette: Palette,
    logo: Logo,
    /// The lit share of the tach outline (honest: follows the revs on the needle spring).
    lit: Spring,
    lit_target: f32,
    /// The mass scale m.
    mass: Spring,
    mass_target: f32,
    /// Orbit time, advanced by the distance travelled.
    tau: f32,
    moving: bool,
    max_rpm: f32,
    unit: &'static str,
    shift: ShiftLights,
    gear: HeroGear,
    speed: TabularSpeed,
}

impl ChronoEventHorizon {
    /// Builds the cluster: the disk tables (once per process), its filaments and the faces.
    #[must_use]
    pub fn new(setup: &mut Setup<'_>) -> Self {
        let t = setup.tokens;
        let disk = Disk::shared(&SPEC);
        let chunks = build_chunks(disk);
        let pods = rim_ring(disk, M_POD_PATH).map_or([Vec2::ZERO; PODS as usize], pod_centres);
        let set = TypeSet::of(Category::SciFi).resolve(setup.fonts);
        let display = setup.fonts.role(fh6_kit::FontRole::Display);
        let faces = Faces {
            gear: setup.fonts.find("Saira Condensed", 700, false).unwrap_or(set.hero),
            // The board's speed: Saira Light at cap 96.
            figures: setup.fonts.find("Saira", 300, false).unwrap_or(set.figures),
            numeral: setup.fonts.find("Chakra Petch", 600, false).unwrap_or(set.label),
            label: set.label,
            wordmark: set.wordmark,
            role_display: display,
        };
        Self {
            disk,
            chunks,
            pods,
            faces,
            palette: Palette::family(t, "sciFi"),
            logo: Logo::default(),
            lit: Spring::new(t.springs.needle, 0.0),
            lit_target: 0.0,
            mass: Spring::new(t.springs.ribbon, M_IDLE),
            mass_target: M_IDLE,
            tau: 0.0,
            moving: false,
            max_rpm: 0.0,
            unit: "MPH",
            shift: ShiftLights::new(PODS),
            gear: HeroGear::new(t),
            speed: TabularSpeed::new(),
        }
    }

    fn rs(&self) -> f32 {
        RS_PX * self.mass.value().max(0.1)
    }

    /// The light of a point of a primary or secondary annulus: (intensity, whiteness).
    fn light(ring: &Ring, j: usize, lit: bool, r_cut: f32) -> (f32, f32) {
        let beam = ring.beam.get(j).copied().unwrap_or(1.0);
        let r = ring.r;
        // The outer edge fades over 0.9 r_s; the secondary image fades at both ends and is
        // dimmer (the recipe's 0.55).
        let fade_out = match ring.image {
            lens::Image::Primary => ((r_cut - r) / 0.9).clamp(0.0, 1.0),
            lens::Image::Secondary => {
                ((r - SPEC.secondary.0 as f32) / 0.5)
                    .min((SPEC.secondary.1 as f32 - r) / 0.9)
                    .clamp(0.0, 1.0)
                    * 0.55
            }
        };
        if lit {
            let base = LIT_FLOOR + (1.0 - LIT_FLOOR) * ring.flux.max(0.0).powf(FLUX_GAMMA);
            let hot = (4.0 - r).clamp(0.0, 1.0);
            let appr = ring.approach.get(j).copied().unwrap_or(0.0);
            let white = (0.85 * hot + APPROACH_WHITE * appr).min(1.0);
            (base * (1.0 + HOT_GAIN * hot) * beam * fade_out, white)
        } else {
            let rest = (REST_BASE + REST_FLUX * ring.flux.max(0.0).powf(0.6)) * beam * fade_out * REST_GAIN;
            (rest, 0.0)
        }
    }

    /// The filaments of the disk, additive, the lit ones in the bloom layer.
    fn draw_disk(&self, p: &mut Painter<'_>, pal: &Palette, pass: Pass) {
        let rs = self.rs();
        let lit_share = self.lit.value().clamp(0.0, 1.0);
        let dim = if self.shift.level() > 0.0 { STAGE_DIM } else { 1.0 };
        let primaries = self.disk.primary.len();
        let r_cut = r_out(self.mass.value());
        let mut pts = [Vec2::ZERO; CHUNK_POINTS];
        for c in &self.chunks {
            let ri = usize::from(c.ring);
            let ring = if ri < primaries {
                &self.disk.primary[ri]
            } else {
                match self.disk.secondary.get(ri - primaries) {
                    Some(r) => r,
                    None => continue,
                }
            };
            let phi = c.phi0 + lens::omega(f64::from(ring.r)) as f32 * self.tau;
            let (_, mid, _) = ring.at(phi + 0.5 * c.span);
            let s = ring.s.get(mid).copied().unwrap_or(-1.0);
            let on_tach = s >= 0.0;
            let lit = on_tach && s <= lit_share;
            if lit != matches!(pass, Pass::Lit | Pass::Body) {
                continue;
            }
            if ring.r > r_cut {
                continue;
            }
            let (light, white) = Self::light(ring, mid, lit, r_cut);
            let fade = (white * CORE_FADE).min(1.0) * (light * 2.0).min(1.0);
            let grain = c.grain * (1.0 - fade) + CORE_LEVEL * fade;
            let level = (light * grain * EXPOSURE * dim).min(1.2);
            if level < 0.004 {
                continue;
            }
            let (width, level, white) = if matches!(pass, Pass::Body) {
                let appr = ring.approach.get(mid).copied().unwrap_or(0.0);
                (
                    BODY_W,
                    level * (BODY_BASE + BODY_APPROACH * appr),
                    (white + 0.6).min(1.0),
                )
            } else {
                (FILAMENT_W, level, white)
            };
            let colour = pal.primary.lerp(pal.roles.ink, white.min(1.0)).intensity(level);
            let pieces = usize::from(c.pieces.max(1));
            let piece = c.span / pieces as f32;
            for q in 0..pieces {
                let a0 = phi + piece * q as f32;
                for (k, pt) in pts.iter_mut().enumerate() {
                    let a = a0 + piece * k as f32 / (CHUNK_POINTS - 1) as f32;
                    *pt = HOLE + ring.at(a).0 * rs;
                }
                p.fill(
                    &Shape::Polyline {
                        points: &pts,
                        width,
                        closed: false,
                    },
                    colour,
                );
            }
        }
    }

    /// The point of the outer rim at tach position `s`, if the rim has one.
    fn rim_at(&self, s: f32) -> Option<Vec2> {
        let outer = rim_ring(self.disk, self.mass.value())?;
        let n = outer.pos.len().saturating_sub(1);
        let mut best: Option<(f32, usize)> = None;
        for (j, &sj) in outer.s.iter().enumerate().take(n) {
            if sj < 0.0 {
                continue;
            }
            let d = (sj - s).abs();
            if best.is_none_or(|(bd, _)| d < bd) {
                best = Some((d, j));
            }
        }
        best.map(|(_, j)| HOLE + outer.pos[j] * self.rs())
    }

    fn draw_numerals(&self, p: &mut Painter<'_>, pal: &Palette, part: Numerals) {
        if self.max_rpm < 1000.0 {
            return;
        }
        let step = if self.max_rpm > 10_000.0 { 2000.0 } else { 1000.0 };
        let lit_share = self.lit.value().clamp(0.0, 1.0);
        let mut k = 1u32;
        while (k as f32) * step <= self.max_rpm + 1.0 && k < 20 {
            let s = k as f32 * step / self.max_rpm;
            if let Some(at) = self.rim_at(s) {
                if part == Numerals::Ink {
                    let ink = if s <= lit_share { 1.0 } else { 0.5 };
                    let mut label = fh6_kit::StackStr::<4>::new();
                    let _ =
                        std::fmt::Write::write_fmt(&mut label, format_args!("{}", (k as f32 * step / 1000.0) as u32));
                    p.text(
                        at,
                        label.as_str(),
                        &TextStyle::new(self.faces.numeral, NUMERAL_CAP)
                            .paint(pal.roles.ink.intensity(ink))
                            .align(Align::Center, VAlign::CapMiddle),
                    );
                    k += 1;
                    continue;
                }
                p.fill(
                    &Shape::circle(at, NUMERAL_KNOCKOUT),
                    Gradient::radial(at, NUMERAL_KNOCKOUT)
                        .stop(0.0, pal.roles.oled_black)
                        .stop(0.6, pal.roles.oled_black.with_alpha(0.85))
                        .stop(1.0, pal.roles.oled_black.with_alpha(0.0)),
                );
            }
            k += 1;
        }
        // The lit edge's bead on the outer rim.
        if part == Numerals::Ink && lit_share > 0.0 && lit_share < 1.0 {
            if let Some(at) = self.rim_at(lit_share) {
                p.fill(&Shape::circle(at, 5.5), pal.roles.ink);
            }
        }
    }
}

/// Which part of the numerals to draw: the knockouts go under the pods, the ink over them.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Numerals {
    Knockouts,
    Ink,
}

/// The disk's passes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Pass {
    Rest,
    /// The soft body under the lit runs.
    Body,
    Lit,
}

impl Cluster for ChronoEventHorizon {
    fn update(&mut self, input: &FrameInput<'_>) {
        let dt = finite_or(input.dt, 0.0).max(0.0);
        let sig = *input.signals;
        self.palette = *input.palette;
        if self.logo != *input.logo {
            self.logo.clone_from(input.logo);
        }
        if input.fonts.display != self.faces.role_display {
            self.faces.gear = input.fonts.display;
            self.faces.role_display = input.fonts.display;
        }
        let f = finite_or(sig.rpm_fraction, 0.0).clamp(0.0, 1.0);
        let rate = finite_or(sig.rpm_rate, 0.0) / finite_or(sig.max_rpm, 0.0).max(1.0);
        self.lit_target = f;
        self.lit.update_tracking(f, rate, dt);
        self.mass_target = M_IDLE + M_SPAN * f;
        self.mass.update(self.mass_target, dt);
        let v = finite_or(sig.speed_ms, 0.0).abs();
        self.moving = v > 0.5;
        if self.moving {
            self.tau = (self.tau + v * dt * ADVECT_PER_M) % 1.0e5;
        }
        self.max_rpm = finite_or(sig.max_rpm, 0.0).max(0.0);
        self.unit = sig.unit.label();
        self.shift.update_split(
            &sig,
            sig.on_limiter,
            input.tokens.rev_stages.hysteresis_rpm,
            &self.palette,
            input.t,
            dt,
            input.reduced_flash,
        );
        self.gear.update_on_limiter(sig.gear, sig.on_limiter, dt);
        self.speed.update(finite_or(sig.speed, 0.0));
    }

    fn draw(&self, p: &mut Painter<'_>, _layout: &Layout) {
        let pal = self.palette;
        let rs = self.rs();
        p.scoped(|p| {
            p.set_blend(BlendMode::Add);
            self.draw_disk(p, &pal, Pass::Rest);
        });
        p.layer(LayerOptions::bloom(), |p| {
            p.set_blend(BlendMode::Add);
            self.draw_disk(p, &pal, Pass::Body);
            self.draw_disk(p, &pal, Pass::Lit);
        });
        // The photon ring, 1.5 px.
        p.stroke(
            &Shape::circle(HOLE, lens::B_C as f32 * rs),
            pal.primary.lerp(pal.roles.ink, 0.5).intensity(0.30),
            Stroke::new(1.5),
        );
        self.draw_numerals(p, &pal, Numerals::Knockouts);
        // The gear in the shadow, cut out of the near band by a black copy behind it.
        self.gear
            .draw_with(p, HOLE, self.faces.gear, GEAR_CAP * 1.09, pal.roles.oled_black);
        self.gear.draw_with(p, HOLE, self.faces.gear, GEAR_CAP, pal.roles.ink);
        // The shift pods on their fixed path.
        let style = PodStyle {
            glow_sigma: 6.0,
            glow: 0.45,
            unlit_alpha: 14.0 / 255.0,
            unlit_rim: 0.08,
            ..PodStyle::default()
        }
        .with_shape(PodShape::RoundRect);
        self.shift
            .draw_at(p, &self.pods, vec2(POD_PX, POD_PX * POD_ASPECT), &pal, &style);
        self.draw_numerals(p, &pal, Numerals::Ink);
        // Speed, unit and the logo zone float on black.
        self.speed
            .draw(p, SPEED_AT, self.faces.figures, SPEED_CAP, pal.roles.ink, None);
        p.text(
            UNIT_AT,
            self.unit,
            &TextStyle::new(self.faces.label, UNIT_CAP)
                .paint(pal.roles.ink.intensity(STATIC_INK))
                .tracking(0.12)
                .align(Align::Center, VAlign::CapTop),
        );
        logo_zone(p, LOGO_ZONE, &self.logo, self.faces.wordmark, LogoVariant::Full, &pal);
    }

    fn animating(&self) -> bool {
        self.moving
            || !self.lit.settled(self.lit_target, 1e-4)
            || !self.mass.settled(self.mass_target, 1e-4)
            || self.shift.animating()
            || self.gear.animating()
    }
}

/// The registry constructor (`registry::REGISTRY`).
pub fn make(setup: &mut Setup<'_>) -> Box<dyn Cluster> {
    Box::new(ChronoEventHorizon::new(setup))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The cockpit envelope (local), with the hole 20 px below the anchor.
    const ENVELOPE: Rect = Rect {
        min: Vec2 { x: -720.0, y: -320.0 },
        max: Vec2 { x: 720.0, y: 240.0 },
    };

    #[test]
    fn pods_fit_the_envelope_and_span_the_chord() {
        let disk = Disk::shared(&SPEC);
        let outer = rim_ring(disk, M_POD_PATH).map(pod_centres);
        let Some(pods) = outer else {
            panic!("no outer ring");
        };
        let (hw, hh) = (POD_PX * 0.5, POD_PX * POD_ASPECT * 0.5);
        for c in pods {
            assert!(c.x - hw >= ENVELOPE.min.x && c.x + hw <= ENVELOPE.max.x, "{c:?}");
            assert!(c.y - hh >= ENVELOPE.min.y && c.y + hh <= ENVELOPE.max.y, "{c:?}");
        }
        let chord = (pods[PODS as usize - 1] - pods[0]).length();
        assert!(chord >= 730.0, "chord {chord}");
    }

    #[test]
    fn disk_fits_the_envelope_at_the_limiter() {
        let disk = Disk::shared(&SPEC);
        for m in [M_IDLE, M_IDLE + M_SPAN] {
            let rs = RS_PX * m;
            for ring in disk.primary.iter().chain(&disk.secondary).filter(|r| r.r <= r_out(m)) {
                for p in &ring.pos {
                    let q = HOLE + *p * rs;
                    assert!(
                        q.x >= ENVELOPE.min.x
                            && q.x <= ENVELOPE.max.x
                            && q.y >= ENVELOPE.min.y
                            && q.y <= ENVELOPE.max.y,
                        "m {m} r {} {:?} at {q:?}",
                        ring.r,
                        ring.image
                    );
                }
            }
        }
    }

    /// §11.4: the arch's top at m = 1.15 is 278 px above the hole (±4 px for the rim's fade).
    #[test]
    fn arch_top_matches_the_research() {
        let disk = Disk::shared(&SPEC);
        let Some(rim) = rim_ring(disk, 1.15) else {
            panic!("no rim");
        };
        let top = rim.pos.iter().fold(0.0_f32, |m, p| m.max(-p.y)) * RS_PX * 1.15;
        assert!((top - 278.0).abs() < 12.0, "arch top {top}");
    }

    #[test]
    fn rest_light_stays_under_the_static_cap() {
        let disk = Disk::shared(&SPEC);
        let pal_lum = 0.70; // #00F5D4's luminance
        for ring in disk.primary.iter().chain(&disk.secondary) {
            for j in 0..ring.pos.len() {
                let (l, _) = ChronoEventHorizon::light(ring, j, false, R_OUT_M1);
                assert!(
                    l * EXPOSURE * pal_lum <= 0.20,
                    "r {} j {j}: {}",
                    ring.r,
                    l * EXPOSURE * pal_lum
                );
            }
        }
    }
}
