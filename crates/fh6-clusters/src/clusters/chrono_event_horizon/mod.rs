//! Chrono Event Horizon (`ClusterTheme::ChronoEventHorizon`), catalog row 22.
//! Sci-Fi category, Sci-Fi family, cockpit.
//!
//! **First build (CLUSTER_PROMPT step 5).** A Schwarzschild black hole seen at 84°: the
//! accretion disk's lensed primary image (the arch over the shadow and the near band in front
//! of it), the secondary image under the shadow and the photon ring, drawn as adjoining lanes of gas
//! with Keplerian shear from tables computed once ([`lens`]). The disk is the tach: its light runs from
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

mod gas;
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
    vec2, Align, Cluster, FontId, FrameInput, Gradient, Layout, Logo, Painter, Palette, Rect, Shape, Spring, TextStyle,
    VAlign, Vec2,
};
use lens::{Disk, DiskSpec, Ring};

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

// Broad faint lanes alternate with thin emission peaks. Outside the hot
// inner radii, a typical 0.06 r_s crest projects to about one pixel at
// the crown. The Page-Thorne flux and the orbit use the physical radius.
// Keep the R9 overlay's physical contour at 3 + 19 * 9.02 / 28.
const RADII: &[f64] = &[
    3.0,
    3.105,
    3.38,
    3.59,
    3.785,
    3.92,
    4.04,
    4.115,
    4.39,
    4.425,
    4.7,
    4.79,
    5.23,
    5.29,
    5.43,
    5.49,
    5.97,
    6.04,
    6.33,
    6.49,
    6.525,
    7.07,
    7.18,
    7.44,
    7.495,
    7.97,
    8.02,
    8.25,
    8.75,
    8.81,
    9.120_714_285_714_286,
    9.34,
    9.665,
    10.29,
    10.385,
    10.77,
    11.465,
    11.52,
    12.02,
];

// The narrow paired boundaries resolve bright strands in the inverted image.
const LOWER_RADII: &[f64] = &[3., 3.24, 3.42, 3.79, 4.18, 4.28, 4.68, 4.76, 5.28, 5.38, 6.];

/// The disk tables' inputs (§12 #1, #7): the primary annuli reach r_out at the smallest m.
const SPEC: DiskSpec = DiskSpec {
    inclination_deg: 84.0,
    primary: (3.0, 12.02),
    secondary: (3.0, 6.0),
    rings: (RADII.len(), LOWER_RADII.len()),
    primary_radii: RADII,
    secondary_radii: LOWER_RADII,
    phis: 8192,
    doppler_p: 0.512,
};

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
    gas: &'static gas::Gas,
    pods: [Vec2; PODS as usize],
    faces: Faces,
    palette: Palette,
    logo: Logo,
    /// The light and bead use one packet value, including the kit's peak hold.
    lit: f32,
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
    /// Builds the cluster: the orbit and gas tables (once per process) and the faces.
    #[must_use]
    pub fn new(setup: &mut Setup<'_>) -> Self {
        let t = setup.tokens;
        // Discard the dense 8192-sample reference tables once their
        // bounded contours and the fixed overlay are ready.
        static OPTICS: std::sync::OnceLock<(gas::Gas, [Vec2; PODS as usize])> = std::sync::OnceLock::new();
        let (gas, pods) = OPTICS.get_or_init(|| {
            let disk = Disk::build(&SPEC);
            let pods = rim_ring(&disk, M_POD_PATH).map_or([Vec2::ZERO; PODS as usize], pod_centres);
            (gas::Gas::build(&disk), pods)
        });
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
            gas,
            pods: *pods,
            faces,
            palette: Palette::family(t, "sciFi"),
            logo: Logo::default(),
            lit: 0.,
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

    fn draw_numerals(&self, p: &mut Painter<'_>, pal: &Palette, part: Numerals) {
        if self.max_rpm < 1000.0 {
            return;
        }
        let step = if self.max_rpm > 10_000.0 { 2000.0 } else { 1000.0 };
        let lit_share = self.lit;
        let mut k = 1u32;
        while (k as f32) * step <= self.max_rpm + 1.0 && k < 20 {
            let s = k as f32 * step / self.max_rpm;
            let at = self.gas.rim(self.mass.value(), s);
            if part == Numerals::Ink {
                let ink = if s <= lit_share { 1.0 } else { 0.5 };
                let mut label = fh6_kit::StackStr::<4>::new();
                let _ = std::fmt::Write::write_fmt(&mut label, format_args!("{}", (k as f32 * step / 1000.0) as u32));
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
            k += 1;
        }
        // The lit edge's bead on the outer rim.
        if part == Numerals::Ink && lit_share > 0.0 && lit_share < 1.0 {
            let at = self.gas.rim(self.mass.value(), lit_share);
            p.fill(&Shape::circle(at, 5.5), pal.roles.ink);
        }
    }
}

/// Which part of the numerals to draw: the knockouts go under the pods, the ink over them.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Numerals {
    Knockouts,
    Ink,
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
        self.lit = if sig.max_rpm.is_finite() && sig.max_rpm > 0. {
            (finite_or(sig.light_rpm(), 0.) / sig.max_rpm).clamp(0., 1.)
        } else {
            f
        };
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
            sig.limiter_light_on(input.limiter_style),
            input.tokens.rev_stages.hysteresis_rpm,
            &self.palette,
            input.t,
            dt,
            input.limiter_style,
        );
        self.gear.update(sig.gear, 0., dt);
        self.speed.update(finite_or(sig.speed, 0.0));
    }

    fn draw(&self, p: &mut Painter<'_>, _layout: &Layout) {
        let pal = self.palette;
        self.gas.draw(p, &pal, self.mass.value(), self.lit, self.tau);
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
        self.moving || !self.mass.settled(self.mass_target, 1e-4) || self.shift.animating() || self.gear.animating()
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

    /// Research §11.4 measures the actual outer boundary before its fade.
    #[test]
    fn arch_top_matches_the_research() {
        let solver = lens::Solver::new();
        let psi = std::f64::consts::FRAC_PI_2 + SPEC.inclination_deg.to_radians();
        for (m, expected) in [(1.0, 260.0), (1.15, 278.0)] {
            let b = solver.image_b(f64::from(r_out(m)), psi, lens::Image::Primary);
            let top = b * f64::from(RS_PX * m);
            assert!((top - expected).abs() <= 2.0, "m {m} arch top {top}");
        }
    }
}
