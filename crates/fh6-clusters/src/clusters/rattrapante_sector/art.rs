//! The rendered hardware: Blender sprites from `assets/clusters/rattrapante_sector/` (recipe
//! `tools/asset-forge/src/recipes/rattrapante_sector.rs`), one texel per local 4K px.
//!
//! A part that stands still has three renders, the key light at rest (−135°) and at the two ends
//! of the virtual light's swing. A part that turns has five, 30° apart in its own frame, and the
//! two nearest to "light angle − turn" are cross-faded, so its highlight stays on the light's
//! side while it turns. The sprite frames live in [`super::geom`]; keep both in step with the
//! recipe.

use fh6_kit::cluster::Setup;
use fh6_kit::BlendMode;
use fh6_kit::{deg, vec2, Color, ImageId, ImagePaint, Painter, Rect, Shape, Vec2, View};

/// Key azimuths of a part that stands still (degrees, screen convention).
pub const FIXED_DEG: [f32; 3] = [-135.0, -160.0, -110.0];
/// Key azimuths of a part that turns, in the part's own frame.
pub const TURNING_DEG: [f32; 5] = [-60.0, -90.0, -120.0, -150.0, -180.0];
/// A render this faint is not drawn.
const MIN_WEIGHT: f32 = 0.004;
/// Copies of a hand that add up to the ramp its root fades out on.
const ROOT_LAYERS: u32 = 8;

/// A part that stands still.
pub type Fixed = Option<[ImageId; 3]>;
/// A part that turns.
pub type Turning = Option<[ImageId; 5]>;

/// The parts both views have.
#[derive(Debug, Clone, Copy, Default)]
pub struct ViewArt {
    pub plate: Fixed,
    pub baton: Turning,
    pub hand: Turning,
    pub split: Turning,
    /// Soft black silhouettes of both hands, for the shadows they throw.
    pub hand_shadow: Option<ImageId>,
    pub split_shadow: Option<ImageId>,
    pub setting: Fixed,
    /// What the sapphire reflects, on black: added to what is under it.
    pub crystal: Fixed,
}

/// Every rendered part.
#[derive(Debug, Clone, Copy, Default)]
pub struct Art {
    cockpit: ViewArt,
    hood: ViewArt,
    pub movement: MovementArt,
}

/// The cockpit's movement.
#[derive(Debug, Clone, Copy, Default)]
pub struct MovementArt {
    pub chrono: Fixed,
    pub split: Turning,
    pub lever_l: Fixed,
    pub lever_r: Fixed,
    pub column: Turning,
    pub column_screw: Fixed,
    pub bridge: Fixed,
    /// Soft black silhouettes, drawn under the parts that move.
    pub split_shadow: Option<ImageId>,
    pub lever_l_shadow: Option<ImageId>,
    pub lever_r_shadow: Option<ImageId>,
}

/// Loads one file of this dash's asset folder; `None` when there is none.
fn load(setup: &mut Setup<'_>, name: &str) -> Option<ImageId> {
    let path = setup.assets?.join("clusters").join("rattrapante_sector").join(name);
    if !path.is_file() {
        return None;
    }
    match setup.images.load_file(setup.device, setup.queue, &path, None) {
        Ok(id) => Some(id),
        Err(error) => {
            // The dash still draws: every part has a vector fallback.
            tracing::warn!(asset = %path.display(), %error, "a RattrapanteSector asset did not load");
            None
        }
    }
}

/// Loads `<stem>_k0.png` and on; `None` unless every one of them is there.
fn keys<const N: usize>(setup: &mut Setup<'_>, stem: &str) -> Option<[ImageId; N]> {
    let mut out = [None; N];
    for (k, slot) in out.iter_mut().enumerate() {
        *slot = Some(load(setup, &format!("{stem}_k{k}.png"))?);
    }
    let first = out.first().copied().flatten()?;
    Some(out.map(|id| id.unwrap_or(first)))
}

impl Art {
    /// Loads every sprite once.
    #[must_use]
    pub fn load(setup: &mut Setup<'_>) -> Self {
        let view = |setup: &mut Setup<'_>, v: &str| ViewArt {
            plate: keys(setup, &format!("plate_{v}")),
            baton: keys(setup, &format!("baton_{v}")),
            hand: keys(setup, &format!("hand_{v}")),
            split: keys(setup, &format!("split_{v}")),
            hand_shadow: load(setup, &format!("hand_{v}_shadow.png")),
            split_shadow: load(setup, &format!("split_{v}_shadow.png")),
            setting: keys(setup, &format!("setting_{v}")),
            crystal: keys(setup, &format!("crystal_{v}")),
        };
        Self {
            cockpit: view(setup, "cockpit"),
            hood: view(setup, "hood"),
            movement: MovementArt {
                chrono: keys(setup, "wheel_chrono"),
                split: keys(setup, "wheel_split"),
                lever_l: keys(setup, "lever_l"),
                lever_r: keys(setup, "lever_r"),
                column: keys(setup, "column_wheel"),
                column_screw: keys(setup, "column_screw"),
                bridge: keys(setup, "bridge"),
                split_shadow: load(setup, "wheel_split_shadow.png"),
                lever_l_shadow: load(setup, "lever_l_shadow.png"),
                lever_r_shadow: load(setup, "lever_r_shadow.png"),
            },
        }
    }

    /// The parts of a view (chase uses the hood's).
    #[must_use]
    pub fn of(&self, view: View) -> &ViewArt {
        match view {
            View::Cockpit => &self.cockpit,
            _ => &self.hood,
        }
    }
}

/// The two renders to draw for a light at `light` degrees, and how much of the second lies over
/// the first. `azimuths` run one way, in even steps.
fn nearest(azimuths: &[f32], light: f32) -> (usize, usize, f32) {
    let n = azimuths.len();
    if n < 2 {
        return (0, 0, 0.0);
    }
    let step = azimuths[1] - azimuths[0];
    let at = ((light - azimuths[0]) / step).clamp(0.0, (n - 1) as f32);
    let i = (at.floor() as usize).min(n - 2);
    (i, i + 1, at - i as f32)
}

fn sprite(p: &mut Painter<'_>, image: ImageId, rect: Rect, weight: f32) {
    if weight > MIN_WEIGHT {
        p.fill(
            &Shape::rect(rect),
            ImagePaint::new(image, rect).tint(Color::WHITE.fade(weight.min(1.0))),
        );
    }
}

/// Draws a part that stands still: its render for the light at rest, with the end the light leans
/// to over it.
pub fn fixed(p: &mut Painter<'_>, set: &[ImageId; 3], rect: Rect, light: f32) {
    let lean = ((light - FIXED_DEG[0]) / 25.0).clamp(-1.0, 1.0);
    sprite(p, set[0], rect, 1.0);
    sprite(p, if lean < 0.0 { set[1] } else { set[2] }, rect, lean.abs());
}

/// As [`fixed`], turned by `turn` degrees about `pivot`: for a lever that moves a few degrees.
pub fn fixed_turned(p: &mut Painter<'_>, set: &[ImageId; 3], rect: Rect, light: f32, pivot: Vec2, turn: f32) {
    p.scoped(|p| {
        p.rotate_about(deg(turn), pivot);
        fixed(p, set, rect, light);
    });
}

/// Draws a part turned by `turn` degrees about `pivot`, lit for a light that stays at `light`: the
/// render on one side whole, the one on the other side over it.
pub fn turning(p: &mut Painter<'_>, set: &[ImageId; 5], rect: Rect, light: f32, pivot: Vec2, turn: f32) {
    let (a, b, k) = nearest(&TURNING_DEG, light - turn);
    p.scoped(|p| {
        p.rotate_about(deg(turn), pivot);
        sprite(p, set[a], rect, 1.0);
        sprite(p, set[b], rect, k);
    });
}

/// Calls its argument with every angle a part is drawn at.
pub type Angles<'a> = dyn FnMut(&mut dyn FnMut(f32)) + 'a;

/// Draws the same turning part at many angles. `each` calls its argument with every angle, once a
/// render: all copies of one render make one run, which the kit merges into one draw.
pub fn turning_run(
    p: &mut Painter<'_>,
    set: &[ImageId; 5],
    rect: Rect,
    light: f32,
    pivot: Vec2,
    each: &mut Angles<'_>,
) {
    for (i, image) in set.iter().enumerate() {
        each(&mut |turn| {
            let (a, b, k) = nearest(&TURNING_DEG, light - turn);
            let weight = if a == i {
                1.0
            } else if b == i {
                k
            } else {
                return;
            };
            p.scoped(|p| {
                p.rotate_about(deg(turn), pivot);
                sprite(p, *image, rect, weight);
            });
        });
    }
}

/// Draws `image` over a hand's frame, whole from `root[1]` px out from the pivot and fading to
/// nothing at `root[0]`: copies of it, each shorter at the root than the one under it, that add up
/// to a ramp. They share one image, so the kit merges them into one draw.
fn rooted(p: &mut Painter<'_>, image: ImageId, rect: Rect, pivot: Vec2, root: [f32; 2], weight: f32) {
    if weight <= MIN_WEIGHT {
        return;
    }
    let [gone, solid] = root;
    let layers = if solid > gone { ROOT_LAYERS } else { 1 };
    let mut covered = 0.0;
    for k in 0..layers {
        let end = pivot.y - gone - (solid - gone) * k as f32 / layers as f32;
        let bottom = end.min(rect.max.y);
        if bottom <= rect.min.y {
            return;
        }
        let want = weight.min(1.0) * (k + 1) as f32 / layers as f32;
        let alpha = (want - covered) / (1.0 - covered);
        covered = want;
        p.fill(
            &Shape::rect(Rect::from_points(rect.min, vec2(rect.max.x, bottom))),
            ImagePaint::new(image, rect).tint(Color::WHITE.fade(alpha)),
        );
    }
}

/// How a hand stands: its frame at 12 o'clock, the pivot, its turn (degrees), and the radii where
/// its root is gone and where it is whole (equal: no fade).
#[derive(Debug, Clone, Copy)]
pub struct Pose {
    pub rect: Rect,
    pub pivot: Vec2,
    pub turn: f32,
    pub root: [f32; 2],
}

/// Draws a hand (see [`turning`]).
pub fn hand(p: &mut Painter<'_>, set: &[ImageId; 5], pose: Pose, light: f32) {
    let (a, b, k) = nearest(&TURNING_DEG, light - pose.turn);
    p.scoped(|p| {
        p.rotate_about(deg(pose.turn), pose.pivot);
        rooted(p, set[a], pose.rect, pose.pivot, pose.root, 1.0);
        rooted(p, set[b], pose.rect, pose.pivot, pose.root, k);
    });
}

/// Draws a hand's soft shadow, thrown away from the light by `throw` px on the screen.
pub fn hand_shadow(p: &mut Painter<'_>, image: ImageId, pose: Pose, light: f32, throw: f32) {
    let a = light.to_radians();
    p.scoped(|p| {
        p.translate(vec2(-a.cos(), -a.sin()) * throw);
        p.rotate_about(deg(pose.turn), pose.pivot);
        rooted(p, image, pose.rect, pose.pivot, pose.root, 1.0);
    });
}

/// Draws what the sapphire reflects over what is under it.
pub fn reflection(p: &mut Painter<'_>, set: &[ImageId; 3], rect: Rect, light: f32) {
    let lean = ((light - FIXED_DEG[0]) / 25.0).clamp(-1.0, 1.0);
    p.scoped(|p| {
        p.set_blend(BlendMode::Add);
        sprite(p, set[0], rect, 1.0 - lean.abs());
        sprite(p, if lean < 0.0 { set[1] } else { set[2] }, rect, lean.abs());
    });
}

/// Draws a part's soft shadow: its silhouette turned with it about `pivot`, then thrown away from
/// the light by `throw` px on the screen.
pub fn shadow(p: &mut Painter<'_>, image: ImageId, rect: Rect, pivot: Vec2, turn: f32, light: f32, throw: f32) {
    let a = light.to_radians();
    p.scoped(|p| {
        p.translate(vec2(-a.cos(), -a.sin()) * throw);
        p.rotate_about(deg(turn), pivot);
        sprite(p, image, rect, 1.0);
    });
}

#[cfg(test)]
mod tests {
    use super::super::geom::{mech, COCKPIT, HOOD};
    use super::*;

    /// The width and height in a PNG's header.
    fn size(name: &str) -> (u32, u32) {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../assets/clusters/rattrapante_sector")
            .join(name);
        let bytes = std::fs::read(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
        let word = |at: usize| u32::from_be_bytes([bytes[at], bytes[at + 1], bytes[at + 2], bytes[at + 3]]);
        assert_eq!(&bytes[12..16], b"IHDR", "{name}");
        (word(16), word(20))
    }

    #[test]
    fn every_picture_has_the_size_of_its_frame() {
        // One texel per local px, so nothing the recipe renders is ever scaled.
        let check = |stem: &str, keys: usize, frame: Rect| {
            let want = (frame.width().round() as u32, frame.height().round() as u32);
            for k in 0..keys {
                assert_eq!(size(&format!("{stem}_k{k}.png")), want, "{stem}_k{k}");
            }
        };
        for (v, g) in [("cockpit", COCKPIT), ("hood", HOOD)] {
            check(&format!("plate_{v}"), 3, g.env);
            check(&format!("baton_{v}"), 5, g.baton_frame);
            check(&format!("hand_{v}"), 5, g.hand_frame);
            check(&format!("split_{v}"), 5, g.split_frame);
            check(&format!("setting_{v}"), 3, g.lens_frame);
            check(&format!("crystal_{v}"), 3, g.lens_frame);
        }
        let square = |half: f32| Rect::from_center_size(Vec2::ZERO, vec2(2.0 * half, 2.0 * half));
        check("wheel_chrono", 3, mech::CHRONO);
        check("wheel_split", 5, mech::SPLIT);
        check("lever_l", 3, mech::LEVER_L);
        check("lever_r", 3, mech::LEVER_R);
        check("column_wheel", 5, square(mech::COLUMN_HALF));
        check("column_screw", 3, square(mech::COLUMN_SCREW_HALF));
        check("bridge", 3, mech::BRIDGE);
        for stem in [
            "hand_cockpit",
            "split_cockpit",
            "hand_hood",
            "split_hood",
            "wheel_split",
            "lever_l",
            "lever_r",
        ] {
            assert_eq!(
                size(&format!("{stem}_shadow.png")),
                size(&format!("{stem}_k0.png")),
                "{stem}"
            );
        }
    }

    #[test]
    fn the_two_nearest_renders_are_picked_for_every_turn() {
        // A hand from −55° to +20° under the light's whole swing.
        for light in [-160.0f32, -135.0, -110.0] {
            for turn in -55..=20 {
                let want = light - turn as f32;
                let (a, b, k) = nearest(&TURNING_DEG, want);
                assert_eq!(b, a + 1);
                assert!((0.0..=1.0).contains(&k));
                let lit = TURNING_DEG[a] + (TURNING_DEG[b] - TURNING_DEG[a]) * k;
                let reach = want.clamp(-180.0, -60.0);
                assert!((lit - reach).abs() < 1e-3, "{want}: {lit}");
                // The renders cover every pose but the far end of a hard corner at idle.
                assert!(
                    (lit - want).abs() <= 5.0 + 1e-3,
                    "{want} is {} away",
                    (lit - want).abs()
                );
            }
        }
    }

    #[test]
    fn on_a_render_no_other_one_shows() {
        for (i, want) in TURNING_DEG.iter().enumerate() {
            let (a, b, k) = nearest(&TURNING_DEG, *want);
            // The upper render covers the lower one where it is whole.
            let shown = if k >= 1.0 - MIN_WEIGHT { b } else { a };
            assert_eq!(shown, i);
            assert!(k < MIN_WEIGHT || k > 1.0 - MIN_WEIGHT, "{want}: {k}");
        }
    }
}
