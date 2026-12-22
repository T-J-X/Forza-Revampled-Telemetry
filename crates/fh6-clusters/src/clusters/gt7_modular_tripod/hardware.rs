//! The rendered hardware: one Blender plate per view from `assets/clusters/gt7_modular_tripod/`
//! (recipe `tools/asset-forge/src/recipes/gt7_modular_tripod.rs`) and the suggested-gear box,
//! each rendered with its key light at rest and swung to both sides, cross-faded by the virtual
//! light, and the procedural parts drawn where a file is missing.
use super::geom::{self, arc, band, Geom, BAR_W, BOX_R, LENSES};
use super::look::{self, Look};
use fh6_kit::cluster::Setup;
use fh6_kit::{vec2, Affine, BlendMode, Gradient, ImageId, ImagePaint, Painter, Rect, Shape, Stroke, Vec2};

/// Renders of each part: the key light at rest, then swung to each side.
pub(super) const LIGHTS: usize = 3;
/// The key's rest azimuth and its swing (degrees, screen convention).
const REST_DEG: f32 = -135.0;
const SWING_DEG: f32 = 25.0;
/// A swing render under this weight is not drawn.
const FAINT: f32 = 0.003;

/// The fallback's faces and rims (relative luminance on black).
const FACE: f32 = 0.0045;
const FACE_LOW: f32 = 0.0016;
const RIM: f32 = 0.030;
const TRACK: f32 = 0.0116;
const LENS: f32 = 0.0105;
const SLOT: f32 = 0.0030;

type Renders = [Option<ImageId>; LIGHTS];

/// The loaded renders (`None` where a file is missing).
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub(super) struct Sprites {
    cockpit: Renders,
    hood: Renders,
    /// The empty gear box, and the lit one.
    slot: Renders,
    suggest: Renders,
}

/// Loads `assets/clusters/gt7_modular_tripod/<name>` when the assets folder holds it.
fn load(setup: &mut Setup<'_>, name: &str) -> Option<ImageId> {
    let path = setup.assets?.join("clusters").join("gt7_modular_tripod").join(name);
    if !path.is_file() {
        return None;
    }
    match setup.images.load_file(setup.device, setup.queue, &path, None) {
        Ok(image) => Some(image),
        Err(error) => {
            // The dash still draws: every render has a procedural stand-in.
            tracing::warn!(asset = %path.display(), %error, "a Gt7ModularTripod asset did not load");
            None
        }
    }
}

impl Sprites {
    /// Loads every render once.
    pub fn load(setup: &mut Setup<'_>) -> Self {
        let mut s = Self::default();
        for k in 0..LIGHTS {
            s.cockpit[k] = load(setup, &format!("plate_cockpit_{k}.png"));
            s.hood[k] = load(setup, &format!("plate_hood_{k}.png"));
            s.slot[k] = load(setup, &format!("box_{k}.png"));
            s.suggest[k] = load(setup, &format!("suggest_{k}.png"));
        }
        s
    }

    /// Draws the view's plate over its frame, or the procedural parts without it.
    pub fn plate(&self, p: &mut Painter<'_>, g: &Geom, look: &Look, w: &[f32; LIGHTS]) {
        let set = if g.hood { &self.hood } else { &self.cockpit };
        if !blend(p, set, g.frame, w) {
            fallback_plate(p, g, look);
        }
    }

    /// Draws the gear box on `face`: its dark slot, then `level` of it lit from the gear's side.
    pub fn gear_box(&self, p: &mut Painter<'_>, face: Rect, level: f32, look: &Look, w: &[f32; LIGHTS]) {
        let frame = geom::box_frame(face);
        if level < 1.0 && !blend(p, &self.slot, frame, w) {
            fallback_box(p, face, look, false);
        }
        if level > 0.0 {
            p.scoped(|p| {
                if level < 1.0 {
                    let lit = Rect::from_points(frame.min, vec2(face.min.x + face.width() * level, frame.max.y));
                    p.clip(lit, 0.0);
                }
                if !blend(p, &self.suggest, frame, w) {
                    fallback_box(p, face, look, true);
                }
            });
        }
    }
}

/// Draws `set[0]` over `rect` at one minus the swing and each swing render added at its own
/// weight, so the weights sum to one coverage and no soft edge is counted twice. False when the
/// rest render is missing.
fn blend(p: &mut Painter<'_>, set: &Renders, rect: Rect, w: &[f32; LIGHTS]) -> bool {
    let Some(rest) = set[0] else {
        return false;
    };
    let swings = || set.iter().zip(w).skip(1).filter(|(_, w)| **w > FAINT);
    let swing: f32 = swings().filter(|(i, _)| i.is_some()).map(|(_, w)| *w).sum();
    if swing < 1.0 {
        p.scoped(|p| {
            p.set_opacity(1.0 - swing);
            p.fill(&Shape::rect(rect), ImagePaint::new(rest, rect));
        });
    }
    for (image, weight) in swings() {
        if let Some(image) = image {
            p.scoped(|p| {
                p.set_blend(BlendMode::Add);
                p.set_opacity(*weight);
                p.fill(&Shape::rect(rect), ImagePaint::new(*image, rect));
            });
        }
    }
    true
}

/// Weights of the renders (rest, −25°, +25°) for the virtual light's `angle` (radians). The rest
/// entry only marks its slot: [`blend`] gives it what the swings leave.
pub(super) fn light_weights(angle: f32) -> [f32; LIGHTS] {
    let d = (angle.to_degrees() - REST_DEG) / SWING_DEG;
    if !d.is_finite() {
        return [1.0, 0.0, 0.0];
    }
    let d = d.clamp(-1.0, 1.0);
    [1.0, (-d).max(0.0), d.max(0.0)]
}

/// The windows in a dial's face, from its centre: the logo's (also its zone), the odometer's
/// and the drivetrain's.
pub(super) fn logo_window(g: &Geom) -> Rect {
    let k = g.k();
    Rect::from_xywh(g.speedo.x - 98.0 * k, g.speedo.y - 47.0 * k, 196.0 * k, 40.0 * k)
}

pub(super) fn odometer_window(g: &Geom) -> Rect {
    let k = g.k();
    Rect::from_xywh(g.speedo.x - 62.0 * k, g.speedo.y + 78.0 * k, 124.0 * k, 31.0 * k)
}

pub(super) fn drive_window(g: &Geom) -> Rect {
    let k = g.k();
    Rect::from_center_size(g.tach() + vec2(-72.0, -22.0) * k, vec2(56.0, 26.0) * k)
}

/// The lamps' centres: three under each dial.
pub(super) fn lamp_at(g: &Geom, i: usize) -> Vec2 {
    let (dial, place) = if i < 3 { (g.speedo, i) } else { (g.tach(), i - 3) };
    vec2(dial.x + (place as f32 - 1.0) * g.lamps.pitch, g.lamps.y)
}

/// Every static part as dark hardware with a thin rim, so the dash reads without its renders.
fn fallback_plate(p: &mut Painter<'_>, g: &Geom, look: &Look) {
    let rim = look.grey(RIM);
    let thin = Stroke::rim_px(1.2);
    let glass = |r: Rect| {
        Gradient::linear(r.min, vec2(r.min.x, r.max.y))
            .stop(0.0, look.grey(FACE))
            .stop(1.0, look.grey(FACE_LOW))
    };
    let r = g.dial_r;
    for c in [g.speedo, g.tach()] {
        let face = Gradient::radial(c + vec2(-0.16, -0.24) * r, r * 1.25)
            .stop(0.0, look.grey(FACE))
            .stop(1.0, look.grey(FACE_LOW));
        p.fill(&Shape::circle(c, r + 1.0), face);
        let (from, to) = (geom::START_DEG, geom::START_DEG + geom::SWEEP_DEG);
        p.fill(&arc(c, r + 2.0, 1.6, from, to), rim);
        p.fill(&band(c, r - 8.5, r - 3.0, from, to), look.grey(TRACK));
    }
    let slot = look.grey(SLOT);
    let k = g.k();
    for (window, radius) in [
        (logo_window(g), 9.0 * k),
        (odometer_window(g), 6.0 * k),
        (drive_window(g), 13.0 * k),
    ] {
        p.fill(&Shape::round_rect(window, radius), slot);
        p.stroke(&Shape::round_rect(window, radius), look.grey(look::DOT), thin);
    }
    let lamps = g.lamps;
    for i in 0..super::lamps::LAMPS {
        let c = lamp_at(g, i);
        p.fill(&Shape::circle(c, lamps.r), slot);
        p.stroke(&Shape::circle(c, lamps.r), look.grey(look::BRACKET), thin);
    }
    let pod = g.pod.outline();
    let box_of_pod = Rect::from_xywh(-g.pod.w * 0.5, g.pod.top, g.pod.w, g.pod.h);
    p.fill(&Shape::Polygon { points: &pod }, glass(box_of_pod));
    p.stroke(&Shape::Polygon { points: &pod }, look.grey(TRACK), thin);
    for i in 0..LENSES {
        let (top, lean) = g.pod.lens(i);
        p.fill(&lens(top, lean, g.pod.lens_h, vec2(0.0, 0.0)), look.grey(LENS));
    }
    let m = &g.mfd;
    p.fill(&Shape::round_rect(m.window, 16.0), glass(m.window));
    p.stroke(&Shape::round_rect(m.window, 16.0), look.grey(TRACK), thin);
    for side in [-1.0, 1.0] {
        let c = vec2(side * m.button_x, m.title_y - 7.0);
        p.fill(&Shape::circle(c, 15.0), slot);
        p.stroke(&Shape::circle(c, 15.0), look.grey(look::BRACKET), thin);
        let bar = m.bar(side);
        debug_assert!((bar.width() - BAR_W).abs() < 0.01);
        p.fill(&Shape::round_rect(bar, 2.0), slot);
        p.stroke(&Shape::round_rect(bar, 2.0), look.grey(look::BED), thin);
    }
}

/// A lens as a slim bar with round ends: its top centre, its lean, its height, and how far the
/// bar stands inside it (across, along).
pub(super) fn lens(top: Vec2, lean: f32, height: f32, inset: Vec2) -> Shape<'static> {
    let w = geom::LENS_W - 2.0 * inset.x;
    let down = Vec2::from_angle(lean + core::f32::consts::FRAC_PI_2);
    let end = inset.y + w * 0.5;
    Shape::line(top + down * end, top + down * (height - end), w)
}

/// The lit key's share of the warning red: deep enough that the white digit clears 4.5:1 (the
/// recipe's enamel takes the same share).
const BOX_RED: f32 = 0.78;

/// The gear box as a flat key: dark, or lit in the warning colour.
fn fallback_box(p: &mut Painter<'_>, face: Rect, look: &Look, lit: bool) {
    if lit {
        let red = Gradient::linear(face.min, vec2(face.min.x, face.max.y))
            .stop(0.0, look.warning.intensity(BOX_RED))
            .stop(1.0, look.warning.intensity(BOX_RED * 0.5));
        p.fill(&Shape::round_rect(face, BOX_R), red);
    } else {
        p.fill(&Shape::round_rect(face, BOX_R), look.grey(SLOT));
        p.stroke(
            &Shape::round_rect(face, BOX_R),
            look.grey(look::DOT),
            Stroke::rim_px(1.2),
        );
    }
}

/// The hood's daylight pools: a feathered black under every piece (shadows, not a panel), drawn
/// first so a white bonnet never shows through the thin parts. Nothing over black.
pub(super) fn pools(p: &mut Painter<'_>, g: &Geom, look: &Look) {
    let pool = |c: Vec2, r: f32| {
        Gradient::radial(c, r)
            .stop(0.0, look.black.with_alpha(0.93))
            .stop(0.62, look.black.with_alpha(0.85))
            .stop(1.0, look.black.with_alpha(0.0))
    };
    let r = g.dial_r + 110.0;
    for c in [g.speedo, g.tach()] {
        p.fill(&Shape::circle(c, r), pool(c, r));
    }
    // The middle piece is wider than high: the same pool, squashed.
    p.scoped(|p| {
        p.transform(&Affine::scale_xy(1.0, 300.0 / 560.0));
        p.fill(&Shape::circle(Vec2::ZERO, 560.0), pool(Vec2::ZERO, 560.0));
    });
}

/// The kerb half-ring of radius `r` on one side of the pod (`-1.0` left, `1.0` right).
pub(super) fn kerb_ring(g: &Geom, side: f32, r: f32) -> Shape<'static> {
    let from = if side < 0.0 { 180.0 } else { 0.0 };
    arc(g.pod.kerb(side), r, 1.6, from, from + 180.0)
}

/// The arrow on a page button, pointing outward.
pub(super) fn button_arrow(g: &Geom, side: f32) -> [Vec2; 3] {
    let c = vec2(side * g.mfd.button_x, g.mfd.title_y - 7.0);
    [
        c + vec2(5.0 * side, 0.0),
        c + vec2(-4.0 * side, -6.5),
        c + vec2(-4.0 * side, 6.5),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_rest_render_carries_the_light_at_rest_and_the_swings_add_up() {
        assert_eq!(light_weights(REST_DEG.to_radians()), [1.0, 0.0, 0.0]);
        let w = light_weights((REST_DEG - SWING_DEG).to_radians());
        assert!((w[1] - 1.0).abs() < 1e-4 && w[2] == 0.0);
        let w = light_weights((REST_DEG + 2.0 * SWING_DEG).to_radians());
        assert!(w[1] == 0.0 && (w[2] - 1.0).abs() < 1e-4);
        assert_eq!(light_weights(f32::NAN), [1.0, 0.0, 0.0]);
    }
}
