//! The rendered hardware: Blender sprites from `assets/clusters/skyline_r34_mfd/` (recipe
//! `tools/asset-forge/src/recipes/skyline_r34_mfd.rs`), each rendered at the virtual light's rest
//! azimuth and its ±25° swing and cross-faded by it, with a procedural fallback for every one.
//!
//! The frames below are the sprites' rectangles in local 4K px round each part's centre (1 image px
//! per local px after the recipe's box filter); keep them in step with the recipe.
use core::f32::consts::FRAC_PI_2;
use fh6_kit::cluster::Setup;
use fh6_kit::{Color, ImageId, ImagePaint, Painter, Rect, Shape, Vec2};

/// Key azimuths of the plates: rest, then the light's −25° and +25° swing.
const AZIMUTHS: usize = 3;
/// The needle is rendered every 45° all the way round, because it turns under the light.
const NEEDLE_AZIMUTHS: usize = 8;
const NEEDLE_STEP_DEG: f32 = 45.0;
/// The light's rest azimuth and swing (degrees, screen convention).
const REST_DEG: f32 = -135.0;
const SWING_DEG: f32 = 25.0;

/// A static part.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Part {
    /// The tach face (grey print, tinted to the face colour).
    TachFace,
    /// The tach ring and the gear window's frame.
    TachBezel,
    /// The tach hub cap.
    Hub,
    /// The MFD tile pod.
    PodTile,
    /// The small G pod.
    PodG,
    /// The speed window's frame.
    SpeedFrame,
    /// The mini speedometer's face (grey print, tinted).
    MiniFace,
    /// The mini speedometer's bezel and hub.
    MiniBezel,
    /// A shift lamp's smoked cap.
    LampCap,
}

impl Part {
    /// The sprite's frame round the part's centre (x, y, w, h in local px).
    pub(super) const fn frame(self) -> (f32, f32, f32, f32) {
        match self {
            Part::TachFace => (-230.0, -230.0, 460.0, 460.0),
            Part::TachBezel => (-248.0, -248.0, 496.0, 496.0),
            Part::Hub => (-34.0, -34.0, 68.0, 68.0),
            Part::PodTile => (-226.0, -131.0, 452.0, 262.0),
            Part::PodG => (-96.0, -81.0, 192.0, 162.0),
            Part::SpeedFrame => (-176.0, -81.0, 352.0, 162.0),
            Part::MiniFace => (-62.0, -62.0, 124.0, 124.0),
            Part::MiniBezel => (-72.0, -72.0, 144.0, 144.0),
            Part::LampCap => (-20.0, -20.0, 40.0, 40.0),
        }
    }

    const fn stem(self) -> &'static str {
        match self {
            Part::TachFace => "tach_face",
            Part::TachBezel => "tach_bezel",
            Part::Hub => "hub",
            Part::PodTile => "pod_tile",
            Part::PodG => "pod_g",
            Part::SpeedFrame => "speed_frame",
            Part::MiniFace => "mini_face",
            Part::MiniBezel => "mini_bezel",
            Part::LampCap => "lamp_cap",
        }
    }

    const ALL: [Part; 9] = [
        Part::TachFace,
        Part::TachBezel,
        Part::Hub,
        Part::PodTile,
        Part::PodG,
        Part::SpeedFrame,
        Part::MiniFace,
        Part::MiniBezel,
        Part::LampCap,
    ];

    const fn index(self) -> usize {
        self as usize
    }
}

/// The needle sprite points up from its pivot: x −12..12, y −210..52 (tip 204, tail 42).
pub(super) const NEEDLE_FRAME: (f32, f32, f32, f32) = (-12.0, -210.0, 24.0, 262.0);

/// Every loaded sprite (`None` when its file is missing).
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub(super) struct Sprites {
    parts: [[Option<ImageId>; AZIMUTHS]; 9],
    needle: [Option<ImageId>; NEEDLE_AZIMUTHS],
}

/// Loads `assets/clusters/skyline_r34_mfd/<name>` when the assets folder holds it.
fn load(setup: &mut Setup<'_>, name: &str) -> Option<ImageId> {
    let mut path = setup.assets?.to_path_buf();
    path.push("clusters");
    path.push("skyline_r34_mfd");
    path.push(name);
    if !path.is_file() {
        return None;
    }
    match setup.images.load_file(setup.device, setup.queue, &path, None) {
        Ok(image) => Some(image),
        Err(error) => {
            // The dash still draws: every sprite has a procedural fallback.
            tracing::warn!(asset = %path.display(), %error, "a SkylineR34Mfd asset did not load");
            None
        }
    }
}

impl Sprites {
    /// Loads every sprite once.
    pub fn load(setup: &mut Setup<'_>) -> Self {
        let mut s = Self::default();
        for part in Part::ALL {
            for (k, slot) in s.parts[part.index()].iter_mut().enumerate() {
                *slot = load(setup, &format!("{}_{k}.png", part.stem()));
            }
        }
        for (k, slot) in s.needle.iter_mut().enumerate() {
            *slot = load(setup, &format!("needle_{k}.png"));
        }
        s
    }

    /// Draws `part` centred at `c`, tinted, cross-faded with the light weights `w`. False when
    /// its file is missing (draw the fallback).
    pub fn draw(&self, p: &mut Painter<'_>, part: Part, c: Vec2, tint: Color, w: [f32; 3]) -> bool {
        let (x, y, fw, fh) = part.frame();
        let rect = Rect::from_xywh(c.x + x, c.y + y, fw, fh);
        let set = &self.parts[part.index()];
        let Some(base) = set[0] else {
            return false;
        };
        p.fill(&Shape::rect(rect), ImagePaint::new(base, rect).tint(tint));
        for (image, &weight) in set.iter().zip(&w).skip(1) {
            if let Some(image) = image {
                if weight > 0.003 {
                    p.scoped(|p| {
                        p.set_opacity(weight.min(1.0));
                        p.fill(&Shape::rect(rect), ImagePaint::new(*image, rect).tint(tint));
                    });
                }
            }
        }
        true
    }

    /// Draws the tach needle about `pivot` at screen `angle`, tinted, lit for the light's `light`
    /// angle. False when a file is missing.
    pub fn draw_needle(&self, p: &mut Painter<'_>, pivot: Vec2, angle: f32, light: f32, tint: Color) -> bool {
        if self.needle.iter().any(Option::is_none) {
            return false;
        }
        let (x, y, fw, fh) = NEEDLE_FRAME;
        let rect = Rect::from_xywh(pivot.x + x, pivot.y + y, fw, fh);
        // The sprite points up (−90°); turn it to `angle`.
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
                    p.fill(&Shape::rect(rect), ImagePaint::new(*image, rect).tint(tint));
                });
                first = false;
            }
        });
        true
    }
}

/// Weights of the plate renders (rest, −25°, +25°) for the virtual light's `angle` (radians): the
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
/// frame: the lower neighbour at full weight, the upper on top at the fraction between them.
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn plate_weights_follow_the_swing() {
        assert_eq!(light_weights(REST_DEG.to_radians()), [1.0, 0.0, 0.0]);
        let left = light_weights((REST_DEG - SWING_DEG).to_radians());
        assert!((left[1] - 1.0).abs() < 1e-5 && left[2] == 0.0);
        assert_eq!(light_weights(f32::NAN), [1.0, 0.0, 0.0]);
    }

    #[test]
    fn needle_weights_pick_the_two_nearest_renders() {
        let w = needle_weights(REST_DEG.to_radians());
        assert!((w[0] - 1.0).abs() < 1e-5 && w[1] < 1e-5);
        let w = needle_weights((REST_DEG + NEEDLE_STEP_DEG * 2.5).to_radians());
        assert!((w[2] - 1.0).abs() < 1e-5 && (w[3] - 0.5).abs() < 1e-4);
        let w = needle_weights((REST_DEG + NEEDLE_STEP_DEG * 7.25).to_radians());
        assert!((w[0] - 1.0).abs() < 1e-5 && (w[7] - 0.75).abs() < 1e-4);
    }

    #[test]
    fn sprite_frames_match_the_recipe() {
        // The recipe renders a face of radius R in a square of 2R + 8, a bezel of outer radius
        // R in 2R + 16, a hub of radius r in 2r + 12, and pods with 6 px round them.
        let g = &super::super::GEOM;
        assert_eq!(Part::TachFace.frame().2, 2.0 * g.face_r + 8.0);
        assert_eq!(Part::TachBezel.frame().2, 2.0 * g.ring_r + 16.0);
        assert_eq!(Part::Hub.frame().2, 2.0 * g.hub_r + 12.0);
        assert_eq!(Part::PodTile.frame().2, g.tile_size.x + 12.0);
        assert_eq!(Part::PodTile.frame().3, g.tile_size.y + 12.0);
        assert_eq!(Part::PodG.frame().2, g.gpod_size.x + 12.0);
        assert_eq!(Part::SpeedFrame.frame().2, g.speed_size.x + 12.0);
        assert_eq!(Part::MiniFace.frame().2, 2.0 * g.mini_face + 8.0);
        assert_eq!(Part::MiniBezel.frame().2, 2.0 * g.mini_outer + 12.0);
        let (_, y, _, fh) = NEEDLE_FRAME;
        assert_eq!(-y, g.needle_tip + 6.0);
        assert_eq!(y + fh, g.needle_tail + 10.0);
    }
}
