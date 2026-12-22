//! The metal round the glass. **For now it is board v3's**, frame and G-meter, set to the size of the
//! new glass: a part out of Blender waits until its render has passed (Lead · Design, 2026-12-22).
//! Then board v5 final's frame, hub ring, G-meter and pendulum replace this file.
use fh6_kit::cluster::Setup;
use fh6_kit::{vec2, BlendMode, Color, ImageId, ImagePaint, Painter, Palette, Rect, Shape, Stroke, TextStyle, Vec2};

use super::geom::{Geom, SIDES};
use super::KoenigseggGyro;

/// Board v3's screen and its middle, in that board's px.
const W: f32 = 660.0;
const H: f32 = 0.6 * W;
const C: Vec2 = Vec2 { x: 0.0, y: -23.0 };
/// The frame sprite's side, and the G-meter's place and radius.
const FRAME_SIDE: f32 = 930.7;
const GC: Vec2 = Vec2 { x: -488.0, y: -23.0 };
const GR: f32 = 88.0;
/// The hub under the post, round the pivot: its arc's top, the chord it ends at, and half of that.
const HUB_TOP: f32 = 0.5 * H + 8.0;
const HUB_BOT: f32 = 248.0;
const HUB_HALF: f32 = 140.0;
/// Relative light of the G-meter's print.
const STATIC_LIME: f32 = 0.27;

/// The key azimuths' swing (degrees) round the rest key (the recipe's renders).
const REST_DEG: f32 = -135.0;
const SWING_DEG: f32 = 25.0;

/// The frame sprite and the G-meter plate at the light's three keys.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub(super) struct Art {
    plate: [Option<ImageId>; 3],
    frame: [Option<ImageId>; 3],
}

impl Art {
    pub fn load(setup: &mut Setup<'_>) -> Self {
        let mut art = Self::default();
        for k in 0..3 {
            art.plate[k] = load(setup, &format!("plate_cockpit_k{k}.png"));
            art.frame[k] = load(setup, &format!("frame_k{k}.png"));
        }
        art
    }
}

fn load(setup: &mut Setup<'_>, name: &str) -> Option<ImageId> {
    let path = setup.assets?.join("clusters/koenigsegg_gyro").join(name);
    if !path.is_file() {
        return None;
    }
    match setup.images.load_file(setup.device, setup.queue, &path, None) {
        Ok(image) => Some(image),
        Err(error) => {
            tracing::warn!(asset = %path.display(), %error, "a KoenigseggGyro asset did not load");
            None
        }
    }
}

/// Cross-fades the three keys over `rect` with the light's azimuth; false without the rest key.
fn blend(p: &mut Painter<'_>, set: &[Option<ImageId>; 3], rect: Rect, weights: [f32; 2]) -> bool {
    let Some(base) = set[0] else {
        return false;
    };
    let swing = (weights[0] + weights[1]).min(1.0);
    if swing < 1.0 {
        p.scoped(|p| {
            p.set_opacity(1.0 - swing);
            p.fill(&Shape::rect(rect), ImagePaint::new(base, rect));
        });
    }
    for (image, weight) in set.iter().skip(1).zip(weights) {
        if let Some(image) = image {
            if weight > 0.003 {
                p.scoped(|p| {
                    p.set_blend(BlendMode::Add);
                    p.set_opacity(weight.min(1.0));
                    p.fill(&Shape::rect(rect), ImagePaint::new(*image, rect));
                });
            }
        }
    }
    true
}

/// The weights of the two swing keys (−25°, +25°) for the light's `angle` (radians).
fn swing_weights(angle: f32) -> [f32; 2] {
    let d = (angle.to_degrees() - REST_DEG) / SWING_DEG;
    if !d.is_finite() {
        return [0.0, 0.0];
    }
    let d = d.clamp(-1.0, 1.0);
    [(-d).max(0.0), d.max(0.0)]
}

impl KoenigseggGyro {
    /// The G-meter, which hangs level, and the frame, which turns with the wheel, behind the glass and
    /// round the pivot.
    pub(super) fn draw_hardware(&self, p: &mut Painter<'_>, g: &Geom) {
        let (pal, weights) = (&self.palette, swing_weights(self.light.angle()));
        p.scoped(|p| {
            p.scale(g.glass.width() / W);
            p.translate(-C);
            let plate = Rect::from_xywh(-720.0, -320.0, 1440.0, 560.0);
            if !blend(p, &self.art.plate, plate, weights) {
                fallback_plate(p, pal);
            }
            self.draw_gmeter(p, pal);
            p.rotate_about(self.motion.frame.angle(), C);
            let frame = Rect::from_center_size(C, Vec2::splat(FRAME_SIDE));
            if !blend(p, &self.art.frame, frame, weights) {
                fallback_frame(p, pal);
            }
        });
    }

    /// The G-meter's ticks, "G" and pendulum, level over its rendered housing.
    fn draw_gmeter(&self, p: &mut Painter<'_>, pal: &Palette) {
        let pivot = GC + vec2(0.0, -GR * 0.28);
        let lime = pal.accent.intensity(STATIC_LIME);
        for g in [0.0_f32, 0.25, 0.5, 0.75, 1.0, 1.5] {
            let long = g == 0.0 || g == 1.0;
            let (reach, width) = if long { (0.74, 2.6) } else { (0.69, 1.6) };
            for side in SIDES {
                let (s, c) = g.atan().sin_cos();
                let dir = vec2(side * s, c);
                let tick = Shape::line(pivot + dir * (GR * 0.60), pivot + dir * (GR * reach), width);
                if g > 0.0 || side > 0.0 {
                    p.fill(&tick, lime);
                }
            }
        }
        let print = TextStyle::new(self.faces.print, 12.0).paint(lime);
        p.text(GC + vec2(0.0, -GR * 0.5), "G", &print);
        let (s, c) = self.motion.pendulum.angle().sin_cos();
        let bob = pivot + vec2(-s, c) * (GR * 0.52);
        let steel: Color = pal.roles.ink.intensity(0.75);
        p.fill(&Shape::line(pivot, bob, 2.4), steel);
        p.fill(&Shape::circle(bob, 7.0), pal.accent);
        p.fill(&Shape::circle(pivot, 4.5), steel);
    }
}

/// The G-meter's hardware without its render.
fn fallback_plate(p: &mut Painter<'_>, pal: &Palette) {
    let rim = pal.roles.ink.intensity(0.12);
    p.fill(&Shape::circle(GC, GR + 7.0), pal.roles.ink.intensity(0.01));
    p.stroke(&Shape::circle(GC, GR + 7.0), rim, Stroke::rim_px(2.0));
    p.stroke(&Shape::circle(GC, GR * 0.86), rim, Stroke::rim_px(1.5));
}

/// The frame without its render: a dark body with a thin bright edge, its post, and the hub's
/// top in front of the body's lower border.
fn fallback_frame(p: &mut Painter<'_>, pal: &Palette) {
    let ink = pal.roles.ink;
    let body = Rect::from_xywh(C.x - W * 0.56, C.y - H * 0.5 - 0.09 * W, W * 1.12, H + 0.13 * W);
    let post = Rect::from_xywh(C.x - W * 0.125, body.max.y - 8.0, W * 0.25, 0.03 * W + 8.0);
    for (r, radius) in [(post, 5.0), (body, 0.05 * W)] {
        let shape = Shape::round_rect(r, radius);
        p.fill(&shape, ink.intensity(0.006));
        p.stroke(&shape, ink.intensity(0.15), Stroke::rim_px(2.0));
    }
    let hub = hub_outline();
    let shape = Shape::Polygon { points: &hub };
    p.fill(&shape, ink.intensity(0.012));
    p.stroke(&shape, ink.intensity(0.15), Stroke::rim_px(2.0));
}

/// The hub's segment as a closed polygon, on the stack.
fn hub_outline() -> [Vec2; 17] {
    let s = HUB_BOT - HUB_TOP;
    let r = (HUB_HALF * HUB_HALF + s * s) / (2.0 * s);
    let cy = HUB_TOP + r;
    let t0 = (HUB_HALF / r).clamp(-1.0, 1.0).asin();
    let mut pts = [C; 17];
    for (i, q) in pts.iter_mut().enumerate() {
        let t = -t0 + 2.0 * t0 * i as f32 / 16.0;
        *q = C + vec2(r * t.sin(), cy - r * t.cos());
    }
    pts
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_fallback_hub_runs_from_its_arc_top_to_its_chord() {
        let hub = hub_outline();
        let top = hub.iter().map(|q| q.y - C.y).fold(f32::MAX, f32::min);
        assert!((top - HUB_TOP).abs() < 0.5, "{top}");
        for q in [hub[0], hub[16]] {
            assert!((q.y - C.y - HUB_BOT).abs() < 0.5, "{q:?}");
            assert!(((q.x - C.x).abs() - HUB_HALF).abs() < 0.5, "{q:?}");
        }
    }

    #[test]
    fn the_light_cross_fades_two_keys_at_most() {
        for (deg, want) in [
            (-135.0_f32, [0.0, 0.0]),
            (-160.0, [1.0, 0.0]),
            (-122.5, [0.0, 0.5]),
            (0.0, [0.0, 1.0]),
        ] {
            let got = swing_weights(deg.to_radians());
            assert!(
                got.iter().zip(want).all(|(a, b)| (a - b).abs() < 1e-3),
                "{deg}: {got:?}"
            );
        }
        assert_eq!(swing_weights(f32::NAN), [0.0, 0.0]);
    }
}
