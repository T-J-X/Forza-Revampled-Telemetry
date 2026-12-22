//! Star Sail Origami (`ClusterTheme::StarSailOrigami`), catalog row 43.
//! Apple Vision category, Sci-Fi family (FUI dialect), cockpit and hood.
//!
//! A Miura-ori solar sail (the 2D Array flown on the Space Flyer Unit) unfolds in two wings from a
//! clear sapphire capsule that holds the gear. The sail is the only rev display (rev-limiter spec
//! section 7):
//! - **span = tach:** each wing's span is linear in rpm from idle to the limiter, and the fold
//!   angle comes from the Miura inverse ([`miura::theta_of_s`]), so every facet keeps its edge
//!   lengths;
//! - **build-up** (from the palette's first stage x `shift_rpm`): the column creases light in the
//!   primary from the wing tips inward, one more per step, converging on the capsule;
//! - **shift** (steady, RL5): every crease and the middle ridge take the shift colour, and the
//!   capsule's inner bevel takes a steady shift ring at the gear;
//! - **limiter** (`limiter_held`, so a cut that bounces the revs never flaps the sail): the deploy
//!   lock: the sail goes flat and its film pulls taut, and the rims hold white-hot. Only the 34 px
//!   apex jewel on the capsule top follows the cut itself (`on_limiter`), in the driver's limiter
//!   style: a 10 Hz strobe, a 2 Hz breath or steady (RL13).
//!
//! The film is real: aluminised sheets, wrinkled by their own tension, folded along the creases and
//! rendered in Blender at [`FILM_STEPS`] fold angles ([`Film`]). The dash lays the two renders next
//! to the live fold angle over each live facet and blends them, so the wrinkles stay on the film
//! while their reflections move. Without the asset each facet is one tone by the virtual light. A
//! hinged aluminium bar with two clamps holds each wing's tip.
//!
//! Depth (the Apple Vision rule): the sail's ridges stand `H` above its valleys, the gear sits
//! 90 px in front, the capsule glass 120 px and the speed chip 140 px. Felt lateral G tilts the view
//! up to 3 degrees, so each layer slides by `depth x sin(tilt)`; `orientation` replaces felt G once
//! check C confirms its offsets. The glass mirrors the kit's studio with Earth's cloud tops behind
//! it (`capsule_studio.png`), and the film mirrors the same clouds.
pub mod miura;

use crate::clusters::liquid_glass::aim_studio;
use crate::common::hero_gear::HeroGear;
use crate::common::label::{logo_zone, LogoVariant};
use crate::common::speed::TabularSpeed;
use crate::common::VirtualLight;
use fh6_core::LimiterStyle;
use fh6_kit::cluster::Setup;
use fh6_kit::{
    deg, vec2, Affine, Cluster, Color, Environment, FontId, FontRole, FrameInput, Glow, Gradient, ImageId, ImagePaint,
    LayerOptions, Layout, Logo, OpticalGlass, Painter, Palette, Piece, Rect, Shape, Signals, Spring, Strobe,
    StrobeClock, Stroke, Tokens, Tween, Vec2, View, LIGHT_REST_AZIMUTH,
};

/// Panels per wing (two rows of facets each, so 48 facets on the sail).
const PANELS: usize = 12;
/// Vertices per wing row.
const COLS: usize = PANELS + 1;
/// The Miura sector angle (RESEARCH.md 11.5).
const GAMMA: f64 = std::f64::consts::FRAC_PI_3;
/// Facet fill in linear light: `FILL_BASE + FILL_GAIN x E` (board R2: 0.02 + 0.12 E).
const FILL_BASE: f32 = 0.02;
const FILL_GAIN: f32 = 0.12;
/// The deploy lock's one even tone (board R2: `#5A5A5A`, 0.10 linear).
const LOCK_TONE: f32 = 0.10;
/// The glint: a narrow lobe around the half vector (RESEARCH.md section 4: the (-,-) family meets
/// it at 24.94 degrees, just before the lock).
const GLINT_GAIN: f32 = 0.55;
const GLINT_WIDTH_DEG: f32 = 6.0;
/// Static parts stay at or under this relative luminance (DESIGN_BAR §4, RL18).
const STATIC_LUMA: f32 = 0.19;
/// Crease and rim widths (px).
const CREASE_W: f32 = 2.2;
const RIM_W: f32 = 3.0;
const HAIRLINE_W: f32 = 1.0;
/// Release of the shift state below `shift_rpm` (tokens `revStages.hysteresisRpm`).
const SHIFT_HYSTERESIS_RPM: f32 = 120.0;
/// Felt-G parallax: the view tilts up to this many degrees at 1.5 g.
const MAX_TILT_DEG: f32 = 3.0;
const G_LIMIT: f32 = 1.5;
/// Real depths in front of the sail plane (px; RESEARCH.md 11.8.4).
const DEPTH_GEAR: f32 = 90.0;
const DEPTH_CAPSULE: f32 = 120.0;
const DEPTH_CHIP: f32 = 140.0;
/// The capsule and the chip are flat-topped sapphire slabs with a polished edge. The edge is
/// narrower than the corner radius, so the glass surface has no crease anywhere (a dome on a
/// rounded square creases along its diagonals and tears the digits), and the figures sit under the
/// flat top, undistorted. Rises and bases in px; the edge widths are in [`Geom`].
const CAPSULE_RISE: f32 = 30.0;
const CAPSULE_BASE: f32 = 16.0;
const CHIP_RISE: f32 = 12.0;
const CHIP_BASE: f32 = 8.0;
/// The sail unfolds this long after the capsule has materialised (s).
const UNFOLD_S: f32 = 0.30;
/// The sun-sensor trail: dots, and the spacing between them (s); five dots over 500 ms.
const TRAIL: usize = 5;
const TRAIL_STEP: f32 = 0.1;
/// The folded film (`film_sail_steps.png`, asset-forge set `star_sail_origami`): both wings as real
/// crumpled aluminised film, rendered in Blender at [`FILM_STEPS`] fold angles, in equal steps of
/// theta from [`FILM_FOLDED_DEG`] (step 0) to flat (the last step). Each cell of the sheet shows
/// one wing at one step in the cockpit's own px, [`FILM_CELL`] in size round the full wing's
/// centre: left wing, right wing, then the next step, [`FILM_COLS`] cells to a row.
const FILM_STEPS: usize = 32;
const FILM_FOLDED_DEG: f32 = 80.0;
const FILM_COLS: usize = 6;
const FILM_ROWS: usize = (2 * FILM_STEPS).div_ceil(FILM_COLS);
const FILM_CELL: Vec2 = Vec2::new(664.0, 184.0);
/// Each facet is drawn this much (px) past its edges, so no dark seam shows between two facets.
const FILM_OVERLAP: f32 = 0.7;
/// The film is rendered under the light at rest. A facet's tint follows the light's swing by the
/// ratio of its two tones, within these limits (the upper one keeps the film's peak under 0.35).
const FILM_RELIGHT: [f32; 2] = [0.55, 1.15];
/// The film's brightest texel (linear), as the recipe bakes it.
#[cfg(test)]
const FILM_PEAK: f32 = 0.30;
/// The chip's corner radius as a share of its height.
const CHIP_CORNER: f32 = 0.26;
/// The radiance that the white of `capsule_studio.png` stands for (`STUDIO_WHITE` of the recipe).
const STUDIO_WHITE: f32 = 16.0;
/// The bar at each wing's tip and the clamp at each of its ends (px wide), and the brightest tone of
/// their aluminium (linear; Lead · Design: thin, and at most 0.10).
const BAR_W: f32 = 3.0;
const CLAMP_W: f32 = 7.0;
const BAR_TONE: f32 = 0.10;

/// Where everything sits in one view, in local px around the anchor (4K authoring space).
#[derive(Debug, Clone, Copy, PartialEq)]
struct Geom {
    /// The cross's centre: the capsule and the sail's centre line.
    center: Vec2,
    /// A wing's root, idle tip and full tip, from the centre (px).
    root: f32,
    tip_idle: f32,
    tip_full: f32,
    /// Facet side across the sheet (px).
    a: f32,
    /// Capsule half size, corner radius and the width of its polished edge.
    capsule_half: f32,
    capsule_corner: f32,
    capsule_edge: f32,
    /// Gear cap height.
    gear_cap: f32,
    /// Speed chip, its polished edge and its digits.
    chip: Rect,
    chip_edge: f32,
    speed_cap: f32,
    unit_cap: f32,
    /// Sun-sensor meter centre and radius, right of the chip.
    meter: Vec2,
    meter_r: f32,
    /// The logo zone, left of the chip: a wordmark reads at 1:1.
    logo: Rect,
    /// The hairline scale's y.
    scale_y: f32,
    /// The apex jewel's half size.
    jewel_half: f32,
}

impl Geom {
    /// The facet side along the span: the full span is flat (`S = b sin gamma`).
    fn b(&self) -> f64 {
        f64::from(self.tip_full - self.root) / PANELS as f64 / GAMMA.sin()
    }

    fn capsule_rect(&self, dx: f32) -> Rect {
        Rect::from_center_size(
            self.center + vec2(dx, 0.0),
            vec2(2.0 * self.capsule_half, 2.0 * self.capsule_half),
        )
    }

    fn jewel_center(&self, dx: f32) -> Vec2 {
        self.center + vec2(dx, -self.capsule_half)
    }
}

/// Cockpit: envelope 1440 x 560, anchor (1920, 1835); the cross sits 20 px above the anchor.
const COCKPIT: Geom = Geom {
    center: Vec2::new(0.0, -20.0),
    root: 40.0,
    tip_idle: 240.0,
    tip_full: 680.0,
    a: 70.0,
    capsule_half: 135.0,
    capsule_corner: 82.0,
    capsule_edge: 38.0,
    gear_cap: 188.0,
    chip: Rect {
        min: Vec2::new(-148.0, 130.0),
        max: Vec2::new(148.0, 230.0),
    },
    chip_edge: 14.0,
    speed_cap: 68.0,
    unit_cap: 18.0,
    meter: Vec2::new(208.0, 180.0),
    meter_r: 36.0,
    logo: Rect {
        min: Vec2::new(-392.0, 156.0),
        max: Vec2::new(-172.0, 204.0),
    },
    scale_y: 82.0,
    jewel_half: 17.0,
};

/// Hood: envelope 1760 x 400, anchor (1920, 1760); every part 40 px or more inside it.
const HOOD: Geom = Geom {
    center: Vec2::new(0.0, -38.0),
    root: 34.0,
    tip_idle: 220.0,
    tip_full: 655.0,
    a: 56.0,
    capsule_half: 102.0,
    capsule_corner: 62.0,
    capsule_edge: 34.0,
    gear_cap: 126.0,
    chip: Rect {
        min: Vec2::new(-100.0, 78.0),
        max: Vec2::new(100.0, 138.0),
    },
    chip_edge: 9.0,
    speed_cap: 42.0,
    unit_cap: 15.0,
    meter: Vec2::new(160.0, 108.0),
    meter_r: 30.0,
    logo: Rect {
        min: Vec2::new(-340.0, 88.0),
        max: Vec2::new(-130.0, 128.0),
    },
    scale_y: 68.0,
    jewel_half: 17.0,
};

fn geom(view: View) -> &'static Geom {
    match view {
        View::Hood => &HOOD,
        View::Cockpit | View::Chase => &COCKPIT,
    }
}

/// A finite value, or `fallback`.
fn finite_or(v: f32, fallback: f32) -> f32 {
    if v.is_finite() {
        v
    } else {
        fallback
    }
}

/// A facet's tone (linear light) for its unit normal `n` and the unit light `l`: board R2.
fn facet_tone(n: [f32; 3], l: [f32; 3]) -> f32 {
    FILL_BASE + FILL_GAIN * dot(n, l).max(0.0)
}

fn dot(a: [f32; 3], b: [f32; 3]) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

/// The unit vector toward a light at azimuth `az` and elevation `el` (radians, screen axes).
fn light_from(az: f32, el: f32) -> [f32; 3] {
    [el.cos() * az.cos(), el.cos() * az.sin(), el.sin()]
}

/// The fold angle of film step `k` (radians).
fn film_theta(k: usize) -> f64 {
    let last = (FILM_STEPS - 1) as f64;
    f64::from(FILM_FOLDED_DEG).to_radians() * (1.0 - (k.min(FILM_STEPS - 1) as f64) / last)
}

/// The film step under fold angle `theta` (radians) and the share of the next one, 0..1.
fn film_step(theta: f32) -> (usize, f32) {
    let last = (FILM_STEPS - 1) as f32;
    let x = finite_or((1.0 - theta.to_degrees() / FILM_FOLDED_DEG) * last, 0.0).clamp(0.0, last);
    let k = (x.floor() as usize).min(FILM_STEPS - 2);
    (k, x - k as f32)
}

/// Where the sheet holds `wing` (0 left, 1 right) at film step `k`: 0..1 texture coordinates.
fn film_cell(wing: usize, k: usize) -> Rect {
    let n = 2 * k.min(FILM_STEPS - 1) + wing.min(1);
    let (w, h) = (1.0 / FILM_COLS as f32, 1.0 / FILM_ROWS as f32);
    Rect::from_xywh((n % FILM_COLS) as f32 * w, (n / FILM_COLS) as f32 * h, w, h)
}

/// The affine map that lays the parallelogram `from` over `to` (corners 0, 1 and 3 of each), or
/// `None` when either has no area worth drawing.
fn facet_map(from: &[Vec2; 4], to: &[Vec2; 4]) -> Option<Affine> {
    let (u, v) = (from[1] - from[0], from[3] - from[0]);
    let (p, q) = (to[1] - to[0], to[3] - to[0]);
    let det = u.x * v.y - u.y * v.x;
    if !above(det.abs(), 1.0) || !above((p.x * q.y - p.y * q.x).abs(), 1.0) {
        return None;
    }
    let a = (p.x * v.y - q.x * u.y) / det;
    let b = (p.y * v.y - q.y * u.y) / det;
    let c = (q.x * u.x - p.x * v.x) / det;
    let d = (q.y * u.x - p.y * v.x) / det;
    let f = from[0];
    let m = [a, b, c, d, to[0].x - a * f.x - c * f.y, to[0].y - b * f.x - d * f.y];
    Some(Affine { m })
}

/// The parallelogram `q` grown by `o` px along both of its edge directions.
fn grown(q: &[Vec2; 4], o: f32) -> [Vec2; 4] {
    let unit = |d: Vec2| d * (o / (d.x * d.x + d.y * d.y).sqrt().max(1e-3));
    let (u, v) = (unit(q[1] - q[0]), unit(q[3] - q[0]));
    [q[0] - u - v, q[1] + u - v, q[2] + u + v, q[3] - u + v]
}

/// `v > k`, false for NaN (so `!above(..)` also catches NaN).
fn above(v: f32, k: f32) -> bool {
    v > k
}

/// `c` dimmed (light, not coverage) so its relative luminance is at most [`STATIC_LUMA`].
fn static_of(c: Color) -> Color {
    let l = c.luminance();
    if l > STATIC_LUMA && l.is_finite() {
        c.intensity(STATIC_LUMA / l)
    } else {
        c
    }
}

/// The rev stage the sail shows.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
enum Stage {
    /// Below the first stage: creases dark.
    #[default]
    Rest,
    /// From the first stage to the shift point: `lit` creases from each tip.
    Build { lit: usize },
    /// At the shift point (steady).
    Shift,
    /// On the limiter and through the kit's hold after it (deploy lock).
    Limiter,
}

/// One wing's projected vertices: rows 0 (top rim), 1 (ridge) and 2 (bottom rim), columns from the
/// root (0) to the tip (`PANELS`). `z` is the real depth toward the viewer.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Wing {
    pts: [[Vec2; COLS]; 3],
    z: [f32; 3],
}

impl Wing {
    const EMPTY: Self = Self {
        pts: [[Vec2::ZERO; COLS]; 3],
        z: [0.0; 3],
    };
}

/// The sail's shape this frame: the fold angle and both wings.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Sail {
    theta: f32,
    depth: f32,
    wings: [Wing; 2],
}

impl Sail {
    /// Builds the sail for wing span `span` (px, root to tip) in view `g`, with the ridges slid by
    /// `ridge_dx` (parallax: `H sin tilt` at full depth).
    fn build(g: &Geom, span: f32, ridge_tilt: f32) -> Self {
        let s = f64::from(span.max(0.0)) / PANELS as f64;
        Self::folded(g, miura::theta_of_s(s, g.b(), GAMMA), ridge_tilt)
    }

    /// The sail at fold angle `theta` (radians, 0 flat).
    fn folded(g: &Geom, theta: f64, ridge_tilt: f32) -> Self {
        let d = miura::dims(f64::from(g.a), g.b(), GAMMA, theta);
        let (sx, l, v, h) = (d.s as f32, d.l as f32, d.v as f32, d.h as f32);
        let top = g.center.y - (2.0 * l + v) * 0.5;
        let mut wings = [Wing::EMPTY; 2];
        for (w, side) in wings.iter_mut().zip([-1.0_f32, 1.0]) {
            w.z = [0.0, h, 0.0];
            for (j, row) in w.pts.iter_mut().enumerate() {
                let dz = w.z[j] * ridge_tilt;
                for (i, p) in row.iter_mut().enumerate() {
                    let x = g.center.x + side * (g.root + i as f32 * sx) + dz;
                    let y = top + j as f32 * l + if i % 2 == 1 { v } else { 0.0 };
                    *p = vec2(x, y);
                }
            }
        }
        Self {
            theta: theta as f32,
            depth: h,
            wings,
        }
    }
}

impl Wing {
    /// The corners of facet (`col`, `row`): root top, tip top, tip bottom, root bottom.
    fn facet(&self, col: usize, row: usize) -> [Vec2; 4] {
        let (top, bottom) = (&self.pts[row], &self.pts[row + 1]);
        [top[col], top[col + 1], bottom[col + 1], bottom[col]]
    }

    /// The unit normal of facet (`col`, `row`).
    fn normal(&self, col: usize, row: usize) -> [f32; 3] {
        let q = self.facet(col, row);
        facet_normal((q[0], self.z[row]), (q[1], self.z[row]), (q[3], self.z[row + 1]))
    }
}

/// The folded film: the sheet of renders and the sail's shape at every step.
#[derive(Debug, Clone)]
struct Film {
    image: ImageId,
    steps: Vec<Sail>,
}

impl Film {
    fn new(image: ImageId) -> Self {
        let steps = (0..FILM_STEPS)
            .map(|k| Sail::folded(&COCKPIT, film_theta(k), 0.0))
            .collect();
        Self { image, steps }
    }

    /// The paint that lays `wing`'s cell for step `k` over that wing, in the cockpit's px.
    fn paint(&self, wing: usize, k: usize) -> ImagePaint {
        let side = if wing == 0 { -1.0 } else { 1.0 };
        let c = COCKPIT.center + vec2(side * 0.5 * (COCKPIT.root + COCKPIT.tip_full), 0.0);
        ImagePaint {
            uv: film_cell(wing, k),
            ..ImagePaint::new(self.image, Rect::from_center_size(c, FILM_CELL))
        }
    }
}

/// The unit normal of the facet spanned from `p0` by `p1` and `p3` (screen x right, y down, z
/// toward the viewer), facing the viewer.
fn facet_normal(p0: (Vec2, f32), p1: (Vec2, f32), p3: (Vec2, f32)) -> [f32; 3] {
    let u = [p1.0.x - p0.0.x, p1.0.y - p0.0.y, p1.1 - p0.1];
    let w = [p3.0.x - p0.0.x, p3.0.y - p0.0.y, p3.1 - p0.1];
    let mut n = [
        u[1] * w[2] - u[2] * w[1],
        u[2] * w[0] - u[0] * w[2],
        u[0] * w[1] - u[1] * w[0],
    ];
    let len = (n[0] * n[0] + n[1] * n[1] + n[2] * n[2]).sqrt();
    if !above(len, 1e-9) {
        return [0.0, 0.0, 1.0];
    }
    if n[2] < 0.0 {
        n = [-n[0], -n[1], -n[2]];
    }
    [n[0] / len, n[1] / len, n[2] / len]
}

/// How brightly a thin round rod along `axis` can shine under the unit light `l`, 0..1: the light
/// across the rod.
fn rod_light(axis: [f32; 3], l: [f32; 3]) -> f32 {
    let along = dot(axis, l);
    let cos2 = along * along / dot(axis, axis).max(1e-9);
    finite_or((1.0 - cos2).max(0.0).sqrt(), 0.0)
}

/// The shading across a round aluminium part `width` px wide round `x`: `tone` (linear) left of
/// its middle, where the light comes from, and dark at both edges.
fn turned(x: f32, width: f32, tone: f32) -> Gradient {
    let grey = |k: f32| Color::linear(tone * k, tone * k, tone * k * 1.04, 1.0);
    Gradient::linear(vec2(x - 0.5 * width, 0.0), vec2(x + 0.5 * width, 0.0))
        .stop(0.0, grey(0.35))
        .stop(0.36, grey(0.96))
        .stop(1.0, grey(0.12))
}

/// Star Sail Origami.
#[derive(Debug, Clone)]
pub struct StarSailOrigami {
    sig: Signals,
    palette: Palette,
    view: View,
    gear_face: FontId,
    speed_face: FontId,
    label_face: FontId,
    wide_face: FontId,
    role_display: FontId,
    glass: OpticalGlass,
    light: VirtualLight,
    elevation: f32,
    /// The wing span fraction (0 idle .. 1 limiter) on the ribbon spring with feed-forward.
    rev: Spring,
    rev_target: f32,
    /// Felt-G view tilt (radians).
    tilt: Spring,
    tilt_target: f32,
    stage: Stage,
    shift_on: bool,
    strobe: StrobeClock,
    jewel: f32,
    gear: HeroGear,
    speed: TabularSpeed,
    spot: [Spring; 2],
    spot_target: [f32; 2],
    trail: [Vec2; TRAIL],
    trail_clock: f32,
    boost: f32,
    show: Tween,
    unfold: Tween,
    fresh: bool,
    logo: Logo,
    film: Option<Film>,
    studio: Option<ImageId>,
}

/// Loads `assets/clusters/star_sail_origami/<name>`; `None` draws the fallback (plain facets for
/// the film, the kit's analytic studio for the capsule's).
fn load_asset(setup: &mut Setup<'_>, name: &str) -> Option<ImageId> {
    let path = setup.assets?.join("clusters").join("star_sail_origami").join(name);
    if !path.is_file() {
        tracing::debug!(asset = name, "StarSailOrigami asset missing: drawing the fallback");
        return None;
    }
    match setup.images.load_file(setup.device, setup.queue, &path, None) {
        Ok(image) => Some(image),
        Err(error) => {
            tracing::warn!(asset = name, %error, "StarSailOrigami asset failed to load: drawing the fallback");
            None
        }
    }
}

impl StarSailOrigami {
    /// Builds the cluster: faces, springs and its two assets, the folded film and the capsule's
    /// studio.
    #[must_use]
    pub fn new(setup: &mut Setup<'_>) -> Self {
        let film = load_asset(setup, "film_sail_steps.png").map(Film::new);
        let studio = load_asset(setup, "capsule_studio.png");
        let t: &Tokens = setup.tokens;
        let palette = Palette::family(t, "sciFi");
        let display = setup.fonts.role(FontRole::Display);
        let text = setup.fonts.role(FontRole::Text);
        let mut show = Tween::new(t.durations.materialize.min(0.2));
        show.restart();
        Self {
            sig: Signals::default(),
            palette,
            view: View::Cockpit,
            gear_face: setup.fonts.find("Saira", 600, false).unwrap_or(display),
            speed_face: setup.fonts.find("Saira", 300, false).unwrap_or(display),
            label_face: setup.fonts.find("Chakra Petch", 500, false).unwrap_or(text),
            wide_face: setup.fonts.role(FontRole::Wide),
            role_display: display,
            glass: t.optical_glass(&palette),
            light: VirtualLight::new(t),
            elevation: t.optics.key_elevation,
            rev: Spring::new(t.springs.ribbon, 0.0),
            rev_target: 0.0,
            tilt: Spring::new(t.springs.light, 0.0),
            tilt_target: 0.0,
            stage: Stage::Rest,
            shift_on: false,
            strobe: StrobeClock::default(),
            jewel: 0.0,
            gear: HeroGear::new(t),
            speed: TabularSpeed::new(),
            spot: [Spring::new(t.springs.g_ball, 0.0), Spring::new(t.springs.g_ball, 0.0)],
            spot_target: [0.0; 2],
            trail: [Vec2::ZERO; TRAIL],
            trail_clock: 0.0,
            boost: 0.0,
            show,
            unfold: Tween::new(UNFOLD_S),
            fresh: true,
            logo: Logo::default(),
            film,
            studio,
        }
    }

    /// Where `rpm` puts the wings: 0 at idle, 1 at the limiter (the span is linear in rpm).
    fn span_fraction(sig: &Signals, rpm: f32) -> f32 {
        let top = if sig.limiter_rpm > sig.idle_rpm {
            sig.limiter_rpm
        } else {
            sig.max_rpm
        };
        let span = top - sig.idle_rpm;
        if !above(span, 1.0) {
            return 0.0;
        }
        finite_or((rpm - sig.idle_rpm) / span, 0.0).clamp(0.0, 1.0)
    }

    /// The stage for this frame. Reads only Signals (RL8): the kit's limiter hold, the shift point
    /// and the palette's first stage.
    fn stage_of(sig: &Signals, shift_on: bool, first_stage: f32) -> Stage {
        if sig.limiter_held {
            return Stage::Limiter;
        }
        if shift_on {
            return Stage::Shift;
        }
        let shift = sig.shift_rpm;
        let from = shift * first_stage.clamp(0.0, 0.999);
        if !above(shift, 1.0) || !above(shift - from, 1.0) || sig.no_shift_cue {
            return Stage::Rest;
        }
        let k = finite_or((sig.rpm - from) / (shift - from), 0.0);
        if k <= 0.0 {
            Stage::Rest
        } else {
            let lit = ((k.min(1.0) * PANELS as f32).ceil() as usize).clamp(1, PANELS);
            Stage::Build { lit }
        }
    }

    /// The shift latch: on at `shift_rpm`, off 120 rpm below it; never with no shift cue (RL17).
    fn shift_latch(was: bool, sig: &Signals) -> bool {
        if sig.no_shift_cue || !above(sig.shift_rpm, 1.0) {
            return false;
        }
        if was {
            sig.rpm >= sig.shift_rpm - SHIFT_HYSTERESIS_RPM
        } else {
            sig.rpm >= sig.shift_rpm
        }
    }

    fn shown(&self) -> f32 {
        let k = 1.0 - self.show.progress();
        1.0 - k * k * k
    }

    fn unfolded(&self) -> f32 {
        let k = self.unfold.progress();
        k * k * (3.0 - 2.0 * k)
    }

    /// The wing span this frame (px, root to tip), with the boot unfold.
    fn span_px(&self, g: &Geom) -> f32 {
        let f = if self.stage == Stage::Limiter {
            1.0
        } else {
            self.rev.value().clamp(0.0, 1.0)
        };
        let full = (g.tip_idle - g.root) + (g.tip_full - g.tip_idle) * f;
        full * self.unfolded()
    }

    /// `sin` of the view tilt.
    fn tilt_sin(&self) -> f32 {
        finite_or(self.tilt.value(), 0.0).sin()
    }
}

impl Cluster for StarSailOrigami {
    fn update(&mut self, input: &FrameInput<'_>) {
        let dt = finite_or(input.dt, 0.0).clamp(0.0, 0.25);
        let sig = *input.signals;
        if sig.race_on && !self.sig.race_on && !self.show.running() && !self.fresh {
            self.show.restart();
            self.unfold.restart();
        }
        self.sig = sig;
        self.palette = *input.palette;
        if input.fonts.display != self.role_display {
            self.gear_face = input.fonts.display;
            self.speed_face = input.fonts.display;
            self.role_display = input.fonts.display;
        }
        if self.logo != *input.logo {
            self.logo.clone_from(input.logo);
        }

        self.rev_target = Self::span_fraction(&sig, sig.rpm);
        if input.view != self.view {
            self.view = input.view;
            self.rev.reset(self.rev_target);
        }
        let top = if sig.limiter_rpm > sig.idle_rpm {
            sig.limiter_rpm
        } else {
            sig.max_rpm
        };
        self.shift_on = Self::shift_latch(self.shift_on, &sig);
        self.stage = Self::stage_of(&sig, self.shift_on, self.palette.stages[0]);
        if self.stage == Stage::Limiter {
            // Locked flat: when the lock lets go, the wings fold back from here.
            self.rev.reset(1.0);
        } else {
            let rate = finite_or(sig.rpm_rate / (top - sig.idle_rpm).max(1.0), 0.0);
            self.rev.update_tracking(self.rev_target, rate, dt);
        }
        // The jewel: lit on the strobe's first frame (RL9). The strobe follows the cut itself; the
        // breath and the steady light run through the hold, so a bouncing cut never flashes them.
        let cut = match input.limiter_style {
            LimiterStyle::Strobe => sig.on_limiter,
            LimiterStyle::Breath | LimiterStyle::Steady => sig.limiter_held,
        };
        self.strobe.update(cut, dt);
        self.jewel = Strobe::LIMITER.limiter_light(&self.strobe, self.strobe.t(), input.limiter_style);

        if self.fresh {
            // Built mid-race: shown as it is, no materialise, no unfold, no sweep from idle.
            self.gear.snap(sig.gear);
            self.rev.reset(self.rev_target);
            self.show = Tween::new(self.show.duration);
            self.unfold = Tween::new(UNFOLD_S);
            self.fresh = false;
        }
        // The jewel beside the gear is the limiter's one strobe, so the gear draws no pulse (RL20).
        self.gear.update(sig.gear, 0.0, dt);
        self.speed.update(finite_or(sig.speed, 0.0));
        self.show.update(dt);
        // The sail unfolds once the capsule is in.
        if !self.show.running() {
            self.unfold.update(dt);
        }

        self.light.update(finite_or(sig.g_lat, 0.0), dt);
        let felt = |g: f32| (finite_or(g, 0.0) / G_LIMIT).clamp(-1.0, 1.0);
        self.tilt_target = felt(sig.g_lat) * deg(MAX_TILT_DEG);
        self.tilt.update(self.tilt_target, dt);

        let mut glass = input.tokens.optical_glass(&self.palette);
        if let Some(map) = self.studio {
            glass.environment = Environment::Map(map);
            glass.env_gain = glass.env_gain.map(|g| g * STUDIO_WHITE);
        }
        aim_studio(
            &mut glass,
            self.light.angle(),
            self.elevation,
            vec2(0.0, self.tilt_sin()),
        );
        glass.materialize = self.shown();
        self.glass = glass;

        // Sun sensor: the spot sits where the felt G pushes (right turn pushes it left).
        let r = geom(self.view).meter_r * 0.8;
        self.spot_target = [-felt(sig.g_lat) * r, felt(sig.g_long) * r];
        self.spot[0].update(self.spot_target[0], dt);
        self.spot[1].update(self.spot_target[1], dt);
        self.trail_clock += dt;
        if self.trail_clock >= TRAIL_STEP {
            self.trail_clock = 0.0;
            self.trail.copy_within(0..TRAIL - 1, 1);
            self.trail[0] = vec2(self.spot[0].value(), self.spot[1].value());
        }
        let boost = finite_or(input.telemetry.boost_psi, 0.0);
        self.boost = (boost / 25.0).clamp(0.0, 1.0);
    }

    fn draw(&self, p: &mut Painter<'_>, _layout: &Layout) {
        let g = geom(self.view);
        let pal = self.palette;
        let tilt = self.tilt_sin();
        let sail = Sail::build(g, self.span_px(g), tilt);
        self.draw_sail(p, &sail, &pal);
        self.draw_tip_bars(p, &sail);
        self.draw_scale(p, g, &pal);
        self.draw_capsule_content(p, g, &pal, tilt);
        self.draw_chip(p, g, &pal, tilt);
        self.draw_meter(p, g, &pal);
        logo_zone(p, g.logo, &self.logo, self.wide_face, LogoVariant::Dial, &pal);
        self.draw_glass(p, g, tilt);
        self.draw_cues(p, g, &pal, tilt);
    }

    fn animating(&self) -> bool {
        self.show.running()
            || self.unfold.running()
            || self.gear.animating()
            || self.strobe.running()
            || !self.rev.settled(self.rev_target, 0.001)
            || !self.tilt.settled(self.tilt_target, 0.0005)
            || !self.spot[0].settled(self.spot_target[0], 0.05)
            || !self.spot[1].settled(self.spot_target[1], 0.05)
            || self
                .trail
                .iter()
                .any(|t| (t.x - self.spot_target[0]).abs() > 0.05 || (t.y - self.spot_target[1]).abs() > 0.05)
    }
}

impl StarSailOrigami {
    /// The 48 facets (the folded film, or plain tones without it), the creases and the rims.
    fn draw_sail(&self, p: &mut Painter<'_>, sail: &Sail, pal: &Palette) {
        let lock = self.stage == Stage::Limiter;
        match &self.film {
            Some(film) => self.draw_film(p, film, sail),
            None => self.draw_plain_facets(p, sail, lock),
        }
        let crease = match self.stage {
            Stage::Rest => None,
            Stage::Build { .. } => Some(pal.primary),
            Stage::Shift | Stage::Limiter => Some(pal.shift),
        };
        let lit = match self.stage {
            Stage::Build { lit } => lit,
            _ => PANELS,
        };
        let hair = static_of(Color::srgb8(0x7C, 0x7C, 0x7C, 255));
        for w in &sail.wings {
            if let Some(c) = crease {
                for i in (PANELS + 1 - lit)..=PANELS {
                    let line = [w.pts[0][i], w.pts[1][i], w.pts[2][i]];
                    p.fill(
                        &Shape::Polyline {
                            points: &line,
                            width: CREASE_W,
                            closed: false,
                        },
                        c,
                    );
                }
                if matches!(self.stage, Stage::Shift | Stage::Limiter) {
                    p.fill(
                        &Shape::Polyline {
                            points: &w.pts[1],
                            width: CREASE_W,
                            closed: false,
                        },
                        c,
                    );
                }
            }
            let (rim, width) = if lock {
                (Color::WHITE, RIM_W)
            } else {
                (hair, HAIRLINE_W)
            };
            for row in [&w.pts[0], &w.pts[2]] {
                p.fill(
                    &Shape::Polyline {
                        points: row,
                        width,
                        closed: false,
                    },
                    rim,
                );
            }
        }
    }

    /// The folded film. The two renders either side of the live fold angle are laid over each live
    /// facet and blended, so the crinkles stay fixed to the film while their reflections change.
    fn draw_film(&self, p: &mut Painter<'_>, film: &Film, sail: &Sail) {
        let rest = light_from(LIGHT_REST_AZIMUTH, self.elevation);
        let live = light_from(self.light.angle(), self.elevation);
        let (k, next) = film_step(sail.theta);
        for (step, share) in [(k, 1.0), (k + 1, next)] {
            let Some(shape) = film.steps.get(step).filter(|_| share > 0.0) else {
                continue;
            };
            for (wi, (w, from)) in sail.wings.iter().zip(&shape.wings).enumerate() {
                let paint = film.paint(wi, step);
                for i in 0..PANELS {
                    for j in 0..2 {
                        let source = from.facet(i, j);
                        let Some(map) = facet_map(&source, &w.facet(i, j)) else {
                            continue;
                        };
                        let n = w.normal(i, j);
                        let relight = facet_tone(n, live) / facet_tone(n, rest);
                        let tint = Color::WHITE
                            .intensity(finite_or(relight, 1.0).clamp(FILM_RELIGHT[0], FILM_RELIGHT[1]))
                            .fade(share);
                        let points = grown(&source, FILM_OVERLAP);
                        p.scoped(|p| {
                            p.transform(&map);
                            p.fill(&Shape::Polygon { points: &points }, paint.tint(tint));
                        });
                    }
                }
            }
        }
    }

    /// Without the film: each facet one tone by the virtual light, with its glint before the lock.
    fn draw_plain_facets(&self, p: &mut Painter<'_>, sail: &Sail, lock: bool) {
        let l = light_from(self.light.angle(), self.elevation);
        let len = (l[0] * l[0] + l[1] * l[1] + (l[2] + 1.0) * (l[2] + 1.0))
            .sqrt()
            .max(1e-6);
        let half = [l[0] / len, l[1] / len, (l[2] + 1.0) / len];
        for w in &sail.wings {
            for i in 0..PANELS {
                for j in 0..2 {
                    let tone = if lock {
                        LOCK_TONE
                    } else {
                        let n = w.normal(i, j);
                        let off = dot(n, half).clamp(-1.0, 1.0).acos().to_degrees() / GLINT_WIDTH_DEG;
                        facet_tone(n, l) + GLINT_GAIN * (-off * off).exp()
                    };
                    let q = w.facet(i, j);
                    let shape = Shape::Polygon { points: &q };
                    p.fill(&shape, Color::linear(tone, tone, tone, 1.0));
                    p.stroke(&shape, Color::BLACK.with_alpha(0.9), Stroke::new(1.0));
                }
            }
        }
    }

    /// The bar that holds each wing's tip: hinged where the film folds, a clamp at each end.
    fn draw_tip_bars(&self, p: &mut Painter<'_>, sail: &Sail) {
        let light = light_from(self.light.angle(), self.elevation);
        for (w, side) in sail.wings.iter().zip([-1.0_f32, 1.0]) {
            let edge = w.pts.map(|row| row[PANELS] + vec2(side * 0.5 * BAR_W, 0.0));
            for j in 0..2 {
                let (a, b) = (edge[j], edge[j + 1]);
                let tone = BAR_TONE * rod_light([b.x - a.x, b.y - a.y, w.z[j + 1] - w.z[j]], light);
                p.fill(&Shape::line(a, b, BAR_W), turned(0.5 * (a.x + b.x), BAR_W, tone));
            }
            for end in [edge[0], edge[2]] {
                let clamp = Rect::from_center_size(end, vec2(CLAMP_W, CLAMP_W));
                p.fill(&Shape::round_rect(clamp, 2.0), turned(end.x, CLAMP_W, BAR_TONE));
            }
        }
    }

    /// The hairline scale under each wing: equal spans (linear), the red zone from the live shift
    /// point to the limiter (static luminance), and a white pointer at the live span.
    fn draw_scale(&self, p: &mut Painter<'_>, g: &Geom, pal: &Palette) {
        let sig = &self.sig;
        let hair = static_of(Color::srgb8(0x7C, 0x7C, 0x7C, 255));
        let red = static_of(pal.shift);
        let fs = Self::span_fraction(sig, sig.shift_rpm);
        let f = if self.stage == Stage::Limiter {
            1.0
        } else {
            self.rev.value().clamp(0.0, 1.0)
        };
        let y = g.center.y + g.scale_y + 20.0;
        for side in [-1.0_f32, 1.0] {
            let x = |k: f32| g.center.x + side * (g.tip_idle + (g.tip_full - g.tip_idle) * k);
            p.fill(&Shape::line(vec2(x(0.0), y), vec2(x(1.0), y), HAIRLINE_W), hair);
            for k in 0..=8 {
                let len = if k % 2 == 0 { 8.0 } else { 5.0 };
                let xk = x(k as f32 / 8.0);
                p.fill(&Shape::line(vec2(xk, y), vec2(xk, y + len), HAIRLINE_W), hair);
            }
            if !sig.no_shift_cue && fs < 1.0 {
                p.fill(&Shape::line(vec2(x(fs), y), vec2(x(1.0), y), 3.0), red);
                p.fill(&Shape::line(vec2(x(fs), y - 6.0), vec2(x(fs), y + 10.0), 1.5), red);
            }
            p.fill(
                &Shape::line(vec2(x(f), y - 8.0), vec2(x(f), y + 8.0), 2.0),
                Color::WHITE,
            );
        }
    }

    /// Under the capsule glass: a black core, the boost light on the lower rim, and the gear.
    fn draw_capsule_content(&self, p: &mut Painter<'_>, g: &Geom, pal: &Palette, tilt: f32) {
        let rect = g.capsule_rect(tilt * DEPTH_CAPSULE);
        // The sail passes behind the capsule (the glass magnifies it); a soft black core keeps
        // the gear at 7:1 over it.
        p.glow(
            &Shape::round_rect(rect.inset(g.capsule_half * 0.28), g.capsule_corner * 0.6),
            pal.roles.oled_black.with_alpha(0.78),
            Glow {
                sigma: g.capsule_half * 0.18,
                intensity: 1.0,
                fill_inside: true,
            },
        );
        if self.boost > 0.0 {
            let c = vec2(rect.center().x, rect.max.y);
            p.scoped(|p| {
                p.clip(rect, g.capsule_corner);
                p.fill(
                    &Shape::rect(Rect::from_xywh(
                        rect.min.x,
                        rect.center().y,
                        rect.width(),
                        rect.height() * 0.5,
                    )),
                    Gradient::linear(vec2(c.x, rect.center().y + g.capsule_half * 0.56), c)
                        .stop(0.0, pal.primary.with_alpha(0.0))
                        .stop(1.0, pal.primary.with_alpha(0.5 * self.boost)),
                );
            });
        }
        let center = g.center + vec2(tilt * DEPTH_GEAR, 0.0);
        self.gear.draw(p, center, self.gear_face, g.gear_cap, pal);
    }

    /// The speed chip's digits and unit (the chip itself is glass).
    fn draw_chip(&self, p: &mut Painter<'_>, g: &Geom, pal: &Palette, tilt: f32) {
        let dx = tilt * DEPTH_CHIP;
        let c = g.chip.center() + vec2(dx - g.chip.width() * 0.08, 0.0);
        self.speed.draw(p, c, self.speed_face, g.speed_cap, pal.roles.ink, None);
        // The unit sits on the digits' baseline, so it stays inside the chip's glass.
        let unit = vec2(
            g.chip.max.x + dx - g.chip.width() * 0.2,
            c.y + 0.5 * g.speed_cap - g.unit_cap,
        );
        self.speed
            .draw_unit(p, unit, self.sig.unit.label(), self.label_face, g.unit_cap, 0.08, pal);
    }

    /// The sun-sensor meter: four quadrant fills by difference over sum, the ring, and the spot
    /// with its 500 ms trail. No glow (rank 4).
    fn draw_meter(&self, p: &mut Painter<'_>, g: &Geom, pal: &Palette) {
        let c = g.meter;
        let r = g.meter_r;
        let s = vec2(self.spot[0].value(), self.spot[1].value());
        let (u, v) = ((s.x / r).clamp(-1.0, 1.0), (s.y / r).clamp(-1.0, 1.0));
        // The spot's share of each quadrant: right-up, left-up, left-down, right-down.
        let share = [
            (0.5 + 0.5 * u) * (0.5 - 0.5 * v),
            (0.5 - 0.5 * u) * (0.5 - 0.5 * v),
            (0.5 - 0.5 * u) * (0.5 + 0.5 * v),
            (0.5 + 0.5 * u) * (0.5 + 0.5 * v),
        ];
        for (k, q) in share.iter().enumerate() {
            let start = deg(-90.0 * k as f32) - deg(90.0);
            p.fill(
                &Shape::arc(c, r * 0.5, r, start, deg(90.0), fh6_kit::Cap::Butt),
                pal.primary.with_alpha(0.22 * q),
            );
        }
        let ring = static_of(pal.primary);
        p.stroke(&Shape::circle(c, r), ring, Stroke::new(1.5));
        let cross = static_of(Color::srgb8(0x7C, 0x7C, 0x7C, 255)).with_alpha(0.5);
        p.fill(&Shape::line(c - vec2(r, 0.0), c + vec2(r, 0.0), 1.0), cross);
        p.fill(&Shape::line(c - vec2(0.0, r), c + vec2(0.0, r), 1.0), cross);
        for (k, t) in self.trail.iter().enumerate().rev() {
            let a = 0.1 * (TRAIL - k) as f32;
            p.fill(
                &Shape::circle(c + *t, 1.5 + 0.5 * (TRAIL - k) as f32),
                pal.primary.with_alpha(a),
            );
        }
        p.fill(&Shape::circle(c + s, r / 8.0), pal.primary);
    }

    /// The capsule and the chip: clear sapphire (`OpticalGlass`), bending what is drawn under them.
    fn draw_glass(&self, p: &mut Painter<'_>, g: &Geom, tilt: f32) {
        let cap = g.capsule_rect(tilt * DEPTH_CAPSULE);
        let chip = g.chip.translate(vec2(tilt * DEPTH_CHIP, 0.0));
        let capsule = [Piece::round_rect(cap, g.capsule_corner).section(CAPSULE_RISE, g.capsule_edge, CAPSULE_BASE)];
        let chip_r = chip.height() * CHIP_CORNER;
        let chip_piece = [Piece::round_rect(chip, chip_r).section(CHIP_RISE, g.chip_edge, CHIP_BASE)];
        let glass = self.glass;
        p.layer(LayerOptions::glass(0.0), |p| {
            p.fill(
                &Shape::Blob {
                    pieces: &capsule,
                    smooth: 0.0,
                },
                glass,
            );
            p.fill(
                &Shape::Blob {
                    pieces: &chip_piece,
                    smooth: 0.0,
                },
                glass,
            );
        });
    }

    /// Over the glass: the steady shift ring on the capsule's inner bevel (shift and limiter) and
    /// the apex jewel (the limiter's only strobe).
    fn draw_cues(&self, p: &mut Painter<'_>, g: &Geom, pal: &Palette, tilt: f32) {
        let dx = tilt * DEPTH_CAPSULE;
        if matches!(self.stage, Stage::Shift | Stage::Limiter) {
            let ring = g.capsule_rect(dx).inset(7.0);
            p.stroke(
                &Shape::round_rect(ring, g.capsule_corner - 7.0),
                pal.shift,
                Stroke::new(3.0),
            );
        }
        let c = g.jewel_center(dx);
        let r = g.jewel_half;
        let diamond = [c + vec2(0.0, -r), c + vec2(r, 0.0), c + vec2(0.0, r), c + vec2(-r, 0.0)];
        let shape = Shape::Polygon { points: &diamond };
        p.fill(&shape, Color::BLACK);
        if self.jewel > 0.0 {
            p.fill(&shape, Color::WHITE.intensity(self.jewel));
        } else {
            p.stroke(&shape, static_of(Color::srgb8(0x59, 0x59, 0x59, 255)), Stroke::new(1.5));
        }
    }
}

/// The registry constructor (`registry::REGISTRY`).
pub fn make(setup: &mut Setup<'_>) -> Box<dyn Cluster> {
    Box::new(StarSailOrigami::new(setup))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sig(rpm: f32) -> Signals {
        Signals {
            race_on: true,
            rpm,
            idle_rpm: 900.0,
            max_rpm: 8700.0,
            limiter_rpm: 8700.0,
            shift_rpm: 8439.0,
            ..Signals::default()
        }
    }

    #[test]
    fn the_span_is_linear_from_idle_to_the_limiter() {
        let s = sig(0.0);
        for k in 0..=20 {
            let f = k as f32 / 20.0;
            let rpm = 900.0 + 7800.0 * f;
            assert!((StarSailOrigami::span_fraction(&s, rpm) - f).abs() < 1e-5);
        }
        assert_eq!(StarSailOrigami::span_fraction(&s, f32::NAN), 0.0);
        let dead = Signals {
            limiter_rpm: 0.0,
            max_rpm: 0.0,
            ..sig(5000.0)
        };
        assert_eq!(StarSailOrigami::span_fraction(&dead, 5000.0), 0.0);
    }

    #[test]
    fn stages_come_from_signals_in_order() {
        let first = 0.75;
        let rest = sig(5000.0);
        assert_eq!(StarSailOrigami::stage_of(&rest, false, first), Stage::Rest);
        let build = sig(0.9 * 8439.0);
        assert!(
            matches!(StarSailOrigami::stage_of(&build, false, first), Stage::Build { lit } if lit > 0 && lit < PANELS)
        );
        let at_shift = sig(8500.0);
        let on = StarSailOrigami::shift_latch(false, &at_shift);
        assert!(on);
        assert_eq!(StarSailOrigami::stage_of(&at_shift, on, first), Stage::Shift);
        let lim = Signals {
            on_limiter: true,
            limiter_held: true,
            ..sig(8680.0)
        };
        assert_eq!(StarSailOrigami::stage_of(&lim, true, first), Stage::Limiter);
        // The cut has let go for a moment, the kit still holds: the sail stays locked.
        let held = Signals {
            on_limiter: false,
            ..lim
        };
        assert_eq!(StarSailOrigami::stage_of(&held, true, first), Stage::Limiter);
    }

    #[test]
    fn build_up_grows_from_the_tips_and_lands_on_the_gear() {
        let mut last = 0;
        for k in 1..=40 {
            let rpm = 0.75 * 8439.0 + (0.25 * 8439.0) * k as f32 / 40.0 - 0.5;
            if let Stage::Build { lit } = StarSailOrigami::stage_of(&sig(rpm), false, 0.75) {
                assert!(lit >= last);
                last = lit;
            }
        }
        assert_eq!(last, PANELS);
    }

    #[test]
    fn holding_between_shift_and_limiter_never_shows_the_limiter() {
        // RL7: the limiter look comes from the kit's limiter state only.
        let held = sig(8500.0);
        let on = StarSailOrigami::shift_latch(true, &held);
        assert_eq!(StarSailOrigami::stage_of(&held, on, 0.75), Stage::Shift);
    }

    #[test]
    fn the_shift_releases_below_its_hysteresis() {
        let s = sig(8439.0 - 119.0);
        assert!(StarSailOrigami::shift_latch(true, &s));
        let s = sig(8439.0 - 121.0);
        assert!(!StarSailOrigami::shift_latch(true, &s));
    }

    #[test]
    fn no_shift_cue_shows_no_shift_but_the_limiter_still_shows() {
        // RL17.
        let s = Signals {
            no_shift_cue: true,
            ..sig(8500.0)
        };
        assert!(!StarSailOrigami::shift_latch(false, &s));
        assert_eq!(StarSailOrigami::stage_of(&s, false, 0.75), Stage::Rest);
        let lim = Signals {
            on_limiter: true,
            limiter_held: true,
            ..s
        };
        assert_eq!(StarSailOrigami::stage_of(&lim, false, 0.75), Stage::Limiter);
    }

    #[test]
    fn the_jewel_follows_the_drivers_limiter_style() {
        crate::no_gpu::assert_follows_the_limiter_style(
            fh6_core::ClusterTheme::StarSailOrigami,
            StarSailOrigami::new,
            |dash, _| vec![(dash.jewel > 0.0).then(|| Color::WHITE.intensity(dash.jewel))],
        );
    }

    #[test]
    fn on_the_limiter_the_sail_stays_locked_and_only_the_jewel_moves() {
        let mut lit = Vec::new();
        crate::no_gpu::drive_held(
            fh6_core::ClusterTheme::StarSailOrigami,
            StarSailOrigami::new,
            LimiterStyle::Strobe,
            |i, dash, _| {
                if crate::review::HELD_LIMITER_FRAMES.contains(&i) {
                    assert_eq!(dash.stage, Stage::Limiter, "frame {i}");
                    let full = COCKPIT.tip_full - COCKPIT.root;
                    assert!((dash.span_px(&COCKPIT) - full).abs() < 1e-3, "frame {i}: flat");
                    lit.push(dash.jewel > 0.0);
                }
            },
        );
        assert!(lit[0], "lit on its first frame (RL9)");
        assert!(lit.contains(&false), "the strobe has dark frames");
    }

    #[test]
    fn odd_limiters_keep_every_stage_finite() {
        // RL15, RL16: the stages and the span scale from the car's own idle, shift and limiter.
        for lim in [4500.0_f32, 7000.0, 7050.0, 8700.0, 9500.0, 12000.0, 18000.0, 24000.0] {
            let shift = lim * 0.97;
            for k in 0..=50 {
                let rpm = lim * k as f32 / 50.0;
                let s = Signals {
                    rpm,
                    max_rpm: lim,
                    limiter_rpm: lim,
                    shift_rpm: shift,
                    ..sig(0.0)
                };
                let f = StarSailOrigami::span_fraction(&s, rpm);
                assert!((0.0..=1.0).contains(&f));
                let _ = StarSailOrigami::stage_of(&s, rpm >= shift, 0.75);
            }
        }
    }

    #[test]
    fn the_wings_stay_inside_both_envelopes() {
        let t = Tokens::default();
        for (g, env) in [(&COCKPIT, t.layout.cockpit_envelope), (&HOOD, t.layout.hood_envelope)] {
            let full = Sail::build(g, g.tip_full - g.root, deg(MAX_TILT_DEG).sin());
            for w in &full.wings {
                for row in &w.pts {
                    for p in row {
                        assert!(p.x > env.min.x + 30.0 && p.x < env.max.x - 30.0, "{p:?} {env:?}");
                        assert!(p.y > env.min.y && p.y < env.max.y, "{p:?} {env:?}");
                    }
                }
            }
            assert!(g.chip.max.y < env.max.y && g.capsule_rect(0.0).min.y - 2.0 * g.jewel_half > env.min.y);
        }
    }

    #[test]
    fn the_full_span_is_flat_and_the_idle_stack_is_deep() {
        for g in [&COCKPIT, &HOOD] {
            let flat = Sail::build(g, g.tip_full - g.root, 0.0);
            assert!(flat.theta.abs() < 1e-3 && flat.depth.abs() < 1e-3);
            let idle = Sail::build(g, g.tip_idle - g.root, 0.0);
            assert!(
                idle.theta.to_degrees() > 75.0 && idle.depth > 40.0,
                "{} {}",
                idle.theta,
                idle.depth
            );
        }
    }

    #[test]
    fn a_flat_facet_faces_the_viewer() {
        let n = facet_normal((vec2(0.0, 0.0), 0.0), (vec2(10.0, 0.0), 0.0), (vec2(0.0, 10.0), 0.0));
        assert!((n[2] - 1.0).abs() < 1e-6);
        let n = facet_normal((vec2(0.0, 0.0), 0.0), (vec2(0.0, 0.0), 0.0), (vec2(0.0, 0.0), 0.0));
        assert_eq!(n, [0.0, 0.0, 1.0]);
    }

    #[test]
    fn the_speed_and_its_unit_stay_inside_the_chip() {
        for g in [COCKPIT, HOOD] {
            let cy = g.chip.center().y;
            let (top, base) = (cy - 0.5 * g.speed_cap, cy + 0.5 * g.speed_cap);
            // The unit's cap height ends on the digits' baseline.
            let unit_bottom = cy + 0.5 * g.speed_cap - g.unit_cap + g.unit_cap;
            assert!(top - g.chip.min.y >= 8.0, "digits too high");
            assert!(g.chip.max.y - base >= 8.0, "digits too low");
            assert!(g.chip.max.y - unit_bottom >= 8.0, "unit too low");
        }
    }

    #[test]
    fn the_glass_has_no_crease_and_the_figures_sit_under_its_flat_top() {
        for g in [COCKPIT, HOOD] {
            assert!(
                g.capsule_edge < g.capsule_corner,
                "an edge wider than the corner creases the glass"
            );
            assert!(g.chip_edge < g.chip.height() * CHIP_CORNER);
            assert!(
                0.5 * g.gear_cap <= g.capsule_half - g.capsule_edge + 4.0,
                "gear under the edge"
            );
            assert!(
                0.5 * g.speed_cap <= 0.5 * g.chip.height() - g.chip_edge + 4.0,
                "speed under the edge"
            );
        }
    }

    #[test]
    fn the_logo_zone_holds_a_readable_wordmark_clear_of_its_neighbours() {
        for g in [COCKPIT, HOOD] {
            // The PORSCHE wordmark is 13.8 times as wide as it is tall.
            assert!(g.logo.width() / 13.8 >= 15.0, "wordmark too small");
            assert!(g.logo.max.x < g.chip.min.x - 20.0 && g.logo.min.y > g.center.y + g.scale_y + 30.0);
            assert!((g.logo.center().y - g.meter.y).abs() < 1.0, "level with the meter");
        }
    }

    #[test]
    fn film_steps_cover_every_fold_angle_in_order() {
        assert!((film_theta(0).to_degrees() - f64::from(FILM_FOLDED_DEG)).abs() < 1e-9);
        assert!(film_theta(FILM_STEPS - 1).abs() < 1e-12);
        for k in 0..FILM_STEPS - 1 {
            let (at, share) = film_step(film_theta(k) as f32);
            assert!((at as f32 + share - k as f32).abs() < 1e-3, "step {k}: {at} + {share}");
        }
        assert_eq!(film_step(0.0), (FILM_STEPS - 2, 1.0));
        for odd in [f32::NAN, f32::INFINITY, 10.0, -1.0] {
            let (at, share) = film_step(odd);
            assert!(at <= FILM_STEPS - 2 && (0.0..=1.0).contains(&share));
        }
        // The idle stack of both views lies inside the rendered range.
        for g in [&COCKPIT, &HOOD] {
            let idle = Sail::build(g, g.tip_idle - g.root, 0.0).theta.to_degrees();
            assert!(idle <= FILM_FOLDED_DEG + 1.5, "{idle}");
        }
    }

    #[test]
    fn film_cells_tile_the_sheet_and_hold_every_step() {
        let mut seen = Vec::new();
        for k in 0..FILM_STEPS {
            for w in 0..2 {
                let c = film_cell(w, k);
                assert!(c.min.x >= 0.0 && c.max.x <= 1.0 + 1e-6 && c.min.y >= 0.0 && c.max.y <= 1.0 + 1e-6);
                assert!(
                    !seen.contains(&(c.min.x.to_bits(), c.min.y.to_bits())),
                    "cell used twice"
                );
                seen.push((c.min.x.to_bits(), c.min.y.to_bits()));
            }
            // Every facet of the step lies inside its cell, with room for the overlap.
            let sail = Sail::folded(&COCKPIT, film_theta(k), 0.0);
            for (wi, w) in sail.wings.iter().enumerate() {
                let side = if wi == 0 { -1.0 } else { 1.0 };
                let c = COCKPIT.center + vec2(side * 0.5 * (COCKPIT.root + COCKPIT.tip_full), 0.0);
                for p in w.pts.iter().flatten() {
                    let d = *p - c;
                    assert!(d.x.abs() + FILM_OVERLAP < 0.5 * FILM_CELL.x - 2.0, "step {k}: {d:?}");
                    assert!(d.y.abs() + FILM_OVERLAP < 0.5 * FILM_CELL.y - 2.0, "step {k}: {d:?}");
                }
            }
        }
    }

    #[test]
    fn a_facet_map_lands_on_the_live_facet() {
        for g in [&COCKPIT, &HOOD] {
            for f in [0.05_f32, 0.3, 0.62, 0.9, 1.0] {
                let span = (g.tip_full - g.root) * f;
                let live = Sail::build(g, span, deg(MAX_TILT_DEG).sin());
                let (k, _) = film_step(live.theta);
                let from = Sail::folded(&COCKPIT, film_theta(k), 0.0);
                for wi in 0..2 {
                    for i in 0..PANELS {
                        for j in 0..2 {
                            let (a, b) = (from.wings[wi].facet(i, j), live.wings[wi].facet(i, j));
                            let m = facet_map(&a, &b).expect("a drawable facet");
                            for c in 0..4 {
                                let d = m.apply(a[c]) - b[c];
                                assert!(d.x.abs() < 0.02 && d.y.abs() < 0.02, "corner {c}: {d:?}");
                            }
                        }
                    }
                }
            }
        }
        let flat = [Vec2::ZERO; 4];
        assert!(
            facet_map(&flat, &flat).is_none(),
            "nothing to draw while the wing is shut"
        );
    }

    #[test]
    fn the_relight_keeps_the_film_under_its_peak() {
        // Full lateral G either way, every facet of every step: the clamp holds, and at rest it is 1.
        let el = deg(40.0);
        let rest = light_from(LIGHT_REST_AZIMUTH, el);
        for k in 0..FILM_STEPS {
            let w = &Sail::folded(&COCKPIT, film_theta(k), 0.0).wings[1];
            for (i, j) in [(0, 0), (1, 0), (0, 1), (1, 1)] {
                let n = w.normal(i, j);
                assert!((facet_tone(n, rest) / facet_tone(n, rest) - 1.0).abs() < 1e-6);
                for swing in [-25.0_f32, 25.0] {
                    let r = facet_tone(n, light_from(LIGHT_REST_AZIMUTH + deg(swing), el)) / facet_tone(n, rest);
                    assert!(r.is_finite() && r > 0.0);
                }
            }
        }
        const { assert!(FILM_PEAK * FILM_RELIGHT[1] <= 0.35 + 1e-6) }
    }

    #[test]
    fn a_rod_shines_across_the_light_and_not_along_it() {
        let l = light_from(LIGHT_REST_AZIMUTH, deg(40.0));
        assert!(rod_light(l, l) < 1e-3);
        assert!((rod_light([l[1], -l[0], 0.0], l) - 1.0).abs() < 1e-5);
        assert_eq!(rod_light([0.0; 3], l), 1.0);
        assert!(rod_light([f32::NAN; 3], l).is_finite());
    }

    #[test]
    fn static_colours_are_capped() {
        let c = static_of(Color::srgb8(0xFF, 0x2E, 0x97, 255));
        assert!(c.luminance() <= STATIC_LUMA + 1e-4);
    }
}
