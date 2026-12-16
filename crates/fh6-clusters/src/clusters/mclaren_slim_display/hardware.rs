//! The rendered hardware: Blender sprites from `assets/clusters/mclaren_slim_display/` (recipe
//! `tools/asset-forge/src/recipes/mclaren_slim_display.rs`, plates v3.2, Asset check Check 2 and
//! Lead · Design stage 4 PASS on 2026-12-16), each static part rendered at the virtual light's
//! rest azimuth and its ±25° swing and cross-faded by it, the needle at eight key azimuths, the
//! fold-only face at the unfold's four key frames; and the procedural fallbacks drawn when a file
//! is missing.
//!
//! The frames below are the sprites' rectangles in hood-local px (round the hood anchor, 1 image
//! px per local px; the needle at 2 image px per local px), exactly the recipe's `*_FRAME`
//! constants: keep them in step.
use core::f32::consts::FRAC_PI_2;
use fh6_kit::cluster::Setup;
use fh6_kit::{Color, ImageId, ImagePaint, Painter, Rect, Shape, Vec2};

/// Key azimuths of the static parts (rest, −25°, +25°).
pub(super) const AZIMUTHS: usize = 3;
/// The needle is rendered every 45° all the way round from −135°.
pub(super) const NEEDLE_AZIMUTHS: usize = 8;
const NEEDLE_STEP_DEG: f32 = 45.0;
/// The light's rest azimuth and its swing (degrees, screen convention).
const REST_DEG: f32 = -135.0;
const SWING_DEG: f32 = 25.0;
/// The fold-only face's key frames: the board's vertical scale k at f1..f4 (ease of 0.2, 0.45,
/// 0.7 and 0.9 on the board's ease-in-out).
pub(super) const FACE_KEYS: [f32; 4] = [0.08, 0.405, 0.82, 0.98];

/// Sprite frames (hood-local x, y, w, h), the recipe's `RING_FRAME` (round the ring centre),
/// `NEEDLE_FRAME` (round the pivot), `STRIP_FRAME`, `SPEED_FRAME` and `FACE_FRAME`.
pub(super) const RING_FRAME: [f32; 4] = [-134.0, -134.0, 268.0, 262.0];
pub(super) const NEEDLE_FRAME: [f32; 4] = [-8.0, -128.0, 16.0, 48.0];
pub(super) const STRIP_FRAME: [f32; 4] = [-612.0, -212.0, 1224.0, 114.0];
pub(super) const SPEED_FRAME: [f32; 4] = [162.0, 22.0, 186.0, 92.0];
pub(super) const FACE_FRAME: [f32; 4] = [-800.0, -114.0, 1600.0, 294.0];

/// Every loaded sprite (`None` when its file is missing).
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub(super) struct Sprites {
    ring: [Option<ImageId>; AZIMUTHS],
    strip: [Option<ImageId>; AZIMUTHS],
    speed: [Option<ImageId>; AZIMUTHS],
    needle: [Option<ImageId>; NEEDLE_AZIMUTHS],
    face: [Option<ImageId>; 4],
}

/// Loads `clusters/mclaren_slim_display/<name>` under `assets/`, when the folder holds it.
fn load(setup: &mut Setup<'_>, name: &str) -> Option<ImageId> {
    let mut path = setup.assets?.to_path_buf();
    path.push("clusters");
    path.push("mclaren_slim_display");
    path.push(name);
    if !path.is_file() {
        return None;
    }
    match setup.images.load_file(setup.device, setup.queue, &path, None) {
        Ok(image) => Some(image),
        Err(error) => {
            // The dash still draws: every sprite has a procedural fallback.
            tracing::warn!(asset = %path.display(), %error, "a MclarenSlimDisplay asset did not load");
            None
        }
    }
}

impl Sprites {
    /// Loads every sprite once.
    pub fn load(setup: &mut Setup<'_>) -> Self {
        fn set<const N: usize>(setup: &mut Setup<'_>, stem: &str) -> [Option<ImageId>; N] {
            let mut out = [None; N];
            for (k, slot) in out.iter_mut().enumerate() {
                *slot = load(setup, &format!("{stem}_{k}.png"));
            }
            out
        }
        let mut face = [None; 4];
        for (k, slot) in face.iter_mut().enumerate() {
            *slot = load(setup, &format!("fold_face_f{}_0.png", k + 1));
        }
        Self {
            ring: set(setup, "ring"),
            strip: set(setup, "strip"),
            speed: set(setup, "speed_box"),
            needle: set(setup, "needle"),
            face,
        }
    }

    /// The ring plate round the ring centre `c`. False when its file is missing.
    pub fn draw_ring(&self, p: &mut Painter<'_>, c: Vec2, w: [f32; 3]) -> bool {
        blend(p, &self.ring, frame_at(RING_FRAME, c), &w)
    }

    /// The strip housing (carbon rim, hinge knuckles). False when its file is missing.
    pub fn draw_strip(&self, p: &mut Painter<'_>, w: [f32; 3]) -> bool {
        blend(p, &self.strip, frame_at(STRIP_FRAME, Vec2::ZERO), &w)
    }

    /// The speed box's anodised bezel. False when its file is missing.
    pub fn draw_speed(&self, p: &mut Painter<'_>, w: [f32; 3]) -> bool {
        blend(p, &self.speed, frame_at(SPEED_FRAME, Vec2::ZERO), &w)
    }

    /// True when every needle render loaded.
    pub fn has_needle(&self) -> bool {
        self.needle.iter().all(Option::is_some)
    }

    /// The needle about `pivot` at `angle` (radians, clockwise from 3 o'clock), lit for the
    /// light at `light`. False when a render is missing.
    pub fn draw_needle(&self, p: &mut Painter<'_>, pivot: Vec2, angle: f32, light: f32) -> bool {
        if !self.has_needle() {
            return false;
        }
        let rect = frame_at(NEEDLE_FRAME, pivot);
        let turn = angle + FRAC_PI_2;
        let w = needle_weights(light - turn);
        p.scoped(|p| {
            p.rotate_about(turn, pivot);
            let mut first = true;
            for (k, image) in self.needle.iter().enumerate() {
                let (Some(image), weight) = (image, w[k]) else {
                    continue;
                };
                if weight <= 0.003 {
                    continue;
                }
                p.scoped(|p| {
                    if !first {
                        p.set_opacity(weight.min(1.0));
                    }
                    p.fill(&Shape::rect(rect), ImagePaint::new(*image, rect));
                });
                first = false;
            }
        });
        true
    }

    /// The fold-only face at vertical scale `k` (the body's projected height share), at
    /// `alpha`: the two nearest key renders, each stretched about the hinge (`hinge_y`) to `k`,
    /// cross-faded. False when a render is missing.
    pub fn draw_face(&self, p: &mut Painter<'_>, hinge_y: f32, k: f32, alpha: f32) -> bool {
        if self.face.iter().any(Option::is_none) || alpha <= 0.003 || k <= 0.0 {
            return self.face.iter().all(Option::is_some);
        }
        let (lo, hi, f) = face_pair(k);
        for (i, weight) in [(lo, 1.0 - f), (hi, f)] {
            let Some(Some(image)) = self.face.get(i) else {
                continue;
            };
            if weight <= 0.003 {
                continue;
            }
            let base = frame_at(FACE_FRAME, Vec2::ZERO);
            let s = (k / FACE_KEYS[i]).clamp(0.0, 4.0);
            let top = hinge_y + (base.min.y - hinge_y) * s;
            let bottom = hinge_y + (base.max.y - hinge_y) * s;
            let rect = Rect::from_xywh(base.min.x, top, base.width(), (bottom - top).max(0.0));
            p.scoped(|p| {
                p.set_opacity((alpha * weight).clamp(0.0, 1.0));
                p.fill(&Shape::rect(rect), ImagePaint::new(*image, rect));
            });
        }
        true
    }
}

/// The face keys either side of `k` and the share of the upper one.
pub(super) fn face_pair(k: f32) -> (usize, usize, f32) {
    let k = if k.is_finite() { k } else { 1.0 };
    if k <= FACE_KEYS[0] {
        return (0, 0, 0.0);
    }
    for i in 0..FACE_KEYS.len() - 1 {
        let (a, b) = (FACE_KEYS[i], FACE_KEYS[i + 1]);
        if k <= b {
            return (i, i + 1, ((k - a) / (b - a)).clamp(0.0, 1.0));
        }
    }
    let last = FACE_KEYS.len() - 1;
    (last, last, 0.0)
}

/// A frame `[x, y, w, h]` offset to `c`.
fn frame_at(f: [f32; 4], c: Vec2) -> Rect {
    Rect::from_xywh(c.x + f[0], c.y + f[1], f[2], f[3])
}

/// Draws `set[0]` over `rect`, then the swing renders on top at their weights.
fn blend(p: &mut Painter<'_>, set: &[Option<ImageId>], rect: Rect, w: &[f32]) -> bool {
    let Some(Some(base)) = set.first() else {
        return false;
    };
    p.fill(&Shape::rect(rect), ImagePaint::new(*base, rect));
    for (image, &weight) in set.iter().zip(w).skip(1) {
        if let Some(image) = image {
            if weight > 0.003 {
                p.scoped(|p| {
                    p.set_opacity(weight.min(1.0));
                    p.fill(&Shape::rect(rect), ImagePaint::new(*image, rect));
                });
            }
        }
    }
    true
}

/// Weights of the static renders (rest, −25°, +25°) for the light at `angle` (radians): the
/// rest render always at 1, a swing render on top in proportion to the swing.
pub(super) fn light_weights(angle: f32) -> [f32; 3] {
    let d = (angle.to_degrees() - REST_DEG) / SWING_DEG;
    if !d.is_finite() {
        return [1.0, 0.0, 0.0];
    }
    let d = d.clamp(-1.0, 1.0);
    [1.0, (-d).max(0.0), d.max(0.0)]
}

/// Weights of the eight needle renders for the light at `relative` radians in the needle's own
/// frame: the lower of the two neighbours at full weight, the upper on top at the fraction
/// between them.
pub(super) fn needle_weights(relative: f32) -> [f32; NEEDLE_AZIMUTHS] {
    let mut w = [0.0; NEEDLE_AZIMUTHS];
    let rel = if relative.is_finite() {
        relative
    } else {
        REST_DEG.to_radians()
    };
    let steps = ((rel.to_degrees() - REST_DEG) / NEEDLE_STEP_DEG).rem_euclid(NEEDLE_AZIMUTHS as f32);
    let lo = (steps.floor() as usize) % NEEDLE_AZIMUTHS;
    let hi = (lo + 1) % NEEDLE_AZIMUTHS;
    let f = steps - steps.floor();
    w[lo] = 1.0;
    w[hi] = f;
    // Draw order is by index, so when the upper neighbour comes first it carries the base.
    if hi < lo {
        w[hi] = 1.0;
        w[lo] = 1.0 - f;
    }
    w
}

/// The procedural needle: a tapered chrome blade with a black edge.
pub(super) fn fallback_needle(p: &mut Painter<'_>, pivot: Vec2, angle: f32, root: f32, tip: f32) {
    let a = Vec2::polar(pivot, root, angle);
    let b = Vec2::polar(pivot, tip, angle);
    p.fill(&Shape::line(a, b, 9.0), Color::BLACK);
    p.fill(&Shape::line(a, b, 6.0), Color::rgb_u32(0xC9CED4));
    p.fill(&Shape::line(a, b, 2.0), Color::rgb_u32(0xFFFFFF).with_alpha(0.8));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn light_and_needle_weights_pick_the_nearest_renders() {
        assert_eq!(light_weights(REST_DEG.to_radians()), [1.0, 0.0, 0.0]);
        let left = light_weights((REST_DEG - SWING_DEG).to_radians());
        assert!((left[1] - 1.0).abs() < 1e-5 && left[2] == 0.0);
        assert_eq!(light_weights(f32::NAN), [1.0, 0.0, 0.0]);
        let w = needle_weights((REST_DEG + NEEDLE_STEP_DEG * 2.5).to_radians());
        assert!((w[2] - 1.0).abs() < 1e-5 && (w[3] - 0.5).abs() < 1e-4);
        let w = needle_weights((REST_DEG + NEEDLE_STEP_DEG * 7.25).to_radians());
        assert!((w[0] - 1.0).abs() < 1e-5 && (w[7] - 0.75).abs() < 1e-4);
    }

    #[test]
    fn the_face_pair_brackets_the_fold_scale() {
        assert_eq!(face_pair(0.0), (0, 0, 0.0));
        let (lo, hi, f) = face_pair(0.6125);
        assert_eq!((lo, hi), (1, 2));
        assert!((f - 0.5).abs() < 1e-4);
        assert_eq!(face_pair(1.2), (3, 3, 0.0));
        assert_eq!(face_pair(f32::NAN), (3, 3, 0.0));
    }
}
