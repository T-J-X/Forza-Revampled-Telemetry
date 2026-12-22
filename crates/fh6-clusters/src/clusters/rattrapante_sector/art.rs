//! The rendered hardware: Blender sprites from `assets/clusters/rattrapante_sector/` (recipe
//! `tools/asset-forge/src/recipes/rattrapante_sector.rs`), one texel per local 4K px.
//!
//! A part that stands still has three renders, the key light at rest (−135°) and at the two ends
//! of the virtual light's swing. A part that turns has five, 30° apart in its own frame, and the
//! two nearest to "light angle − turn" are cross-faded, so its highlight stays on the light's
//! side while it turns. The sprite frames live in [`super::geom`]; keep both in step with the
//! recipe.

use super::tiles::{whole_row, Tiles};
use fh6_kit::cluster::Setup;
use fh6_kit::{deg, vec2, Affine, BlendMode, Color, ImageId, ImagePaint, Painter, Rect, Shape, Vec2, View};

/// Key azimuths of a part that stands still (degrees, screen convention).
pub const FIXED_DEG: [f32; 3] = [-135.0, -160.0, -110.0];
/// Key azimuths of a part that turns, in the part's own frame.
pub const TURNING_DEG: [f32; 5] = [-60.0, -90.0, -120.0, -150.0, -180.0];
/// A render this faint is not drawn.
const MIN_WEIGHT: f32 = 0.004;
/// The steps a hand's root fades out in.
const FADE_STEPS: u32 = 8;
/// Further than any part of a view lies from its pivot (px).
const REACH: f32 = 2000.0;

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
    /// The wheels' teeth as they look when they pass faster than the eye follows.
    pub chrono_teeth: Fixed,
    pub split_teeth: Turning,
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
                chrono_teeth: keys(setup, "wheel_chrono_teeth"),
                split_teeth: keys(setup, "wheel_split_teeth"),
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

/// `image` over `rect`, `weight` of it.
fn paint(image: ImageId, rect: Rect, weight: f32) -> ImagePaint {
    ImagePaint::new(image, rect).tint(Color::WHITE.fade(weight.min(1.0)))
}

fn sprite(p: &mut Painter<'_>, image: ImageId, rect: Rect, weight: f32) {
    if weight > MIN_WEIGHT {
        p.fill(&Shape::rect(rect), paint(image, rect, weight));
    }
}

/// As [`sprite`], but only where the picture shows something.
fn tiled(p: &mut Painter<'_>, image: ImageId, rect: Rect, tiles: &Tiles, weight: f32) {
    if weight > MIN_WEIGHT {
        for tile in tiles.iter() {
            p.fill(&Shape::rect(*tile), paint(image, rect, weight));
        }
    }
}

/// As [`tiled`], with the picture turned about `at.pivot` and moved by `at.shift` under tiles that
/// stand still.
fn tiled_turned(p: &mut Painter<'_>, image: ImageId, rect: Rect, tiles: &Tiles, at: Turned, weight: f32) {
    if weight <= MIN_WEIGHT {
        return;
    }
    let to = Affine::rotate_about(deg(at.turn), at.pivot).then(&Affine::translate(at.shift));
    let back = Affine::translate(-at.shift).then(&Affine::rotate_about(deg(-at.turn), at.pivot));
    // The soft edges of the piece that fills a tile fall outside it.
    let slack = 2.0 * p.device_px();
    for tile in tiles.iter() {
        let own = back.apply_rect(tile).expand(slack).intersect(&rect);
        if own.is_empty() {
            continue;
        }
        p.scoped(|p| {
            p.clip(*tile, 0.0);
            p.transform(&to);
            p.fill(&Shape::rect(own), paint(image, rect, weight));
        });
    }
}

/// The renders for a light at `light` of a part that stands still, and how much of each: the one
/// for the light at rest whole, the end the light leans to over it.
fn leaning(set: &[ImageId; 3], light: f32) -> [(ImageId, f32); 2] {
    let lean = ((light - FIXED_DEG[0]) / 25.0).clamp(-1.0, 1.0);
    [(set[0], 1.0), (if lean < 0.0 { set[1] } else { set[2] }, lean.abs())]
}

/// Draws a part that stands still.
pub fn fixed(p: &mut Painter<'_>, set: &[ImageId; 3], rect: Rect, light: f32) {
    for (image, weight) in leaning(set, light) {
        sprite(p, image, rect, weight);
    }
}

/// As [`fixed`], for a large part of which only `tiles` show something.
pub fn fixed_tiled(p: &mut Painter<'_>, set: &[ImageId; 3], rect: Rect, tiles: &Tiles, light: f32) {
    for (image, weight) in leaning(set, light) {
        tiled(p, image, rect, tiles, weight);
    }
}

/// As [`fixed`], turned by `turn` degrees about `pivot`: for a lever that moves a few degrees.
/// `share` of 1 is all of it.
pub fn fixed_turned(p: &mut Painter<'_>, set: &[ImageId; 3], rect: Rect, light: f32, at: Turned, share: f32) {
    p.scoped(|p| {
        p.rotate_about(deg(at.turn), at.pivot);
        for (image, weight) in leaning(set, light) {
            sprite(p, image, rect, share * weight);
        }
    });
}

/// How a part that turns stands: its centre, its turn (degrees), and how far it is moved after.
#[derive(Debug, Clone, Copy)]
pub struct Turned {
    pub pivot: Vec2,
    pub turn: f32,
    pub shift: Vec2,
}

impl Turned {
    /// Turned by `turn` degrees about `pivot`.
    pub fn about(pivot: Vec2, turn: f32) -> Self {
        Self {
            pivot,
            turn,
            shift: Vec2::ZERO,
        }
    }

    /// Where its shadow lies, thrown away from the light by `throw` px on the screen.
    fn thrown(self, light: f32, throw: f32) -> Self {
        let a = light.to_radians();
        Self {
            shift: vec2(-a.cos(), -a.sin()) * throw,
            ..self
        }
    }
}

/// Draws a turning part, lit for a light that stays at `light`: the render on one side whole, the
/// one on the other side over it.
pub fn turning(p: &mut Painter<'_>, set: &[ImageId; 5], rect: Rect, light: f32, at: Turned) {
    let (a, b, k) = nearest(&TURNING_DEG, light - at.turn);
    p.scoped(|p| {
        p.rotate_about(deg(at.turn), at.pivot);
        sprite(p, set[a], rect, 1.0);
        sprite(p, set[b], rect, k);
    });
}

/// As [`turning`], for a large part of which only `tiles` show, `share` of it.
pub fn turning_tiled(
    p: &mut Painter<'_>,
    set: &[ImageId; 5],
    rect: Rect,
    tiles: &Tiles,
    light: f32,
    at: Turned,
    share: f32,
) {
    let (a, b, k) = nearest(&TURNING_DEG, light - at.turn);
    tiled_turned(p, set[a], rect, tiles, at, share);
    tiled_turned(p, set[b], rect, tiles, at, share * k);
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

/// How a hand stands: its frame at 12 o'clock, the pivot, its turn (degrees), the rows of the screen
/// over which its root leaves (top and foot), and how far it leaves: 1 is gone at the foot, 0 not at
/// all.
#[derive(Debug, Clone, Copy)]
pub struct Pose {
    pub rect: Rect,
    pub pivot: Vec2,
    pub turn: f32,
    pub fade: [f32; 2],
    pub leaves: f32,
}

impl Pose {
    /// The part of the frame that covers the hand between two rows of the screen: in the hand's
    /// own frame a row is slanted, so it reaches `slack` px past both ends of both.
    fn between(&self, [top, foot]: [f32; 2], slack: f32) -> Rect {
        let (s, c) = self.turn.to_radians().sin_cos();
        let tilt = 0.5 * self.rect.width() * s.abs();
        let near = (self.pivot.y - foot - tilt) / c.max(0.1) - slack;
        let far = (self.pivot.y - top + tilt) / c.max(0.1) + slack;
        Rect {
            min: vec2(self.rect.min.x, self.pivot.y - far),
            max: vec2(self.rect.max.x, self.pivot.y - near),
        }
        .intersect(&self.rect)
    }
}

/// Draws one render of a hand; `weight` says how much of it lies where a given share of the hand
/// is left. Its root leaves in steps that stand on whole pixel rows, so each pixel is painted once.
fn rooted(p: &mut Painter<'_>, image: ImageId, pose: Pose, weight: &dyn Fn(f32) -> f32) {
    let turned = |p: &mut Painter<'_>, own: Rect, weight: f32| {
        p.rotate_about(deg(pose.turn), pose.pivot);
        p.fill(&Shape::rect(own), paint(image, pose.rect, weight));
    };
    if pose.leaves <= 0.0 {
        if weight(1.0) > MIN_WEIGHT {
            p.scoped(|p| turned(p, pose.rect, weight(1.0)));
        }
        return;
    }
    let to = p.current_transform();
    let slack = 2.0 * p.device_px();
    let [top, foot] = pose.fade;
    let step = |k: u32| whole_row(&to, top + (foot - top) * k as f32 / FADE_STEPS as f32);
    let mut strip = |rows: [f32; 2], left: f32| {
        let own = pose.between(rows, slack);
        if rows[1] > rows[0] && !own.is_empty() && weight(left) > MIN_WEIGHT {
            p.scoped(|p| {
                let side = vec2(REACH, 0.0);
                let [a, b] = rows.map(|y| vec2(pose.pivot.x, y));
                p.clip(Rect::from_points(a - side, b + side), 0.0);
                turned(p, own, weight(left));
            });
        }
    };
    strip([step(0) - REACH, step(0)], 1.0);
    for k in 0..FADE_STEPS {
        let gone = pose.leaves.min(1.0) * (k as f32 + 0.5) / FADE_STEPS as f32;
        strip([step(k), step(k + 1)], 1.0 - gone);
    }
}

/// Draws a hand (see [`turning`]).
pub fn hand(p: &mut Painter<'_>, set: &[ImageId; 5], pose: Pose, light: f32) {
    let (a, b, k) = nearest(&TURNING_DEG, light - pose.turn);
    // Where only `left` of the hand is left, the two still make up that much together.
    rooted(p, set[a], pose, &|left| {
        left * (1.0 - k) / (1.0 - k * left).max(MIN_WEIGHT)
    });
    rooted(p, set[b], pose, &|left| left * k);
}

/// Draws a hand's soft shadow, thrown away from the light by `throw` px on the screen. It needs no
/// fade: under the root there is nothing for it to fall on but the foot of the shift counter.
pub fn hand_shadow(p: &mut Painter<'_>, image: ImageId, pose: Pose, light: f32, throw: f32) {
    shadow(p, image, pose.rect, light, Turned::about(pose.pivot, pose.turn), throw);
}

/// Draws what the sapphire reflects over what is under it.
pub fn reflection(p: &mut Painter<'_>, set: &[ImageId; 3], rect: Rect, tiles: &Tiles, light: f32) {
    let [(rest, _), (end, lean)] = leaning(set, light);
    p.scoped(|p| {
        p.set_blend(BlendMode::Add);
        tiled(p, rest, rect, tiles, 1.0 - lean);
        tiled(p, end, rect, tiles, lean);
    });
}

/// Draws a part's soft shadow: its silhouette turned with it, then thrown away from the light by
/// `throw` px on the screen.
pub fn shadow(p: &mut Painter<'_>, image: ImageId, rect: Rect, light: f32, at: Turned, throw: f32) {
    p.scoped(|p| {
        p.translate(at.thrown(light, throw).shift);
        p.rotate_about(deg(at.turn), at.pivot);
        sprite(p, image, rect, 1.0);
    });
}

/// As [`shadow`], for a large part of which only `tiles` show.
pub fn shadow_tiled(
    p: &mut Painter<'_>,
    image: ImageId,
    rect: Rect,
    tiles: &Tiles,
    light: f32,
    at: Turned,
    throw: f32,
) {
    tiled_turned(p, image, rect, tiles, at.thrown(light, throw), 1.0);
}

#[cfg(test)]
mod tests {
    use super::super::geom::{mech, COCKPIT, HOOD};
    use super::super::tiles::Area;
    use super::*;
    use fh6_kit::testing::RgbaImage;
    use std::path::{Path, PathBuf};

    fn file(name: &str) -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../assets/clusters/rattrapante_sector")
            .join(name)
    }

    /// The width and height in a PNG's header.
    fn size(name: &str) -> (u32, u32) {
        let path = file(name);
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
        for teeth in ["", "_teeth"] {
            check(&format!("wheel_chrono{teeth}"), 3, mech::CHRONO);
            check(&format!("wheel_split{teeth}"), 5, mech::SPLIT);
        }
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
    fn a_hand_covers_the_rows_it_is_drawn_for() {
        for g in [COCKPIT, HOOD] {
            for turn in -55..=20 {
                let pose = Pose {
                    rect: g.placed(g.hand_frame),
                    pivot: g.pivot(),
                    turn: turn as f32,
                    fade: g.hand_fade,
                    leaves: 1.0,
                };
                let about = Affine::rotate_about(deg(turn as f32), pose.pivot);
                let rows = [g.hand_fade[0], g.hand_fade[0] + 4.0];
                let part = pose.between(rows, 0.0);
                for (u, v) in (0..=8).flat_map(|u| (0..=472).map(move |v| (u, v))) {
                    let at = pose.rect.at(u as f32 / 8.0, v as f32 / 472.0);
                    let y = about.apply(at).y;
                    if (rows[0]..=rows[1]).contains(&y) {
                        assert!(part.expand(0.01).contains(at), "{turn}: {at:?} not in {part:?}");
                    }
                }
                assert!(part.height() < 60.0, "{turn}: {part:?}");
            }
        }
    }

    /// The pixels of `frame` that `tiles` paint, row by row.
    fn painted(frame: Rect, tiles: &Tiles) -> Vec<bool> {
        let w = frame.width() as usize;
        let mut out = vec![false; w * frame.height() as usize];
        for t in tiles.iter() {
            let (from, to) = (t.min - frame.min, t.max - frame.min);
            for row in from.y as usize..to.y as usize {
                out[row * w + from.x as usize..row * w + to.x as usize].fill(true);
            }
        }
        out
    }

    #[test]
    fn nothing_a_picture_shows_lies_outside_its_tiles() {
        for (v, g) in [("cockpit", COCKPIT), ("hood", HOOD)] {
            let lens = g.placed(g.lens_frame);
            let cut = |frame: Rect, areas: &[Area]| Tiles::new(&Affine::IDENTITY, frame, areas, 30);
            // The setting and the bridge stand in the plate's picture too, for their shadows, but
            // their own pictures lie over them there.
            let mut plate = painted(g.env, &cut(g.env, g.plate));
            let bridge = [Area::Disc {
                center: mech::BRIDGE.center(),
                radius: REACH,
            }];
            let mut over = vec![cut(lens, &g.setting())];
            if g.mech {
                over.push(cut(mech::BRIDGE, &bridge));
            }
            for tiles in &over {
                for (whole, own) in plate.iter_mut().zip(painted(g.env, tiles)) {
                    *whole |= own;
                }
            }
            for (stem, kept) in [
                ("plate", plate),
                ("setting", painted(lens, &cut(lens, &g.setting()))),
                ("crystal", painted(lens, &cut(lens, &g.sapphire()))),
            ] {
                for k in 0..3 {
                    let name = format!("{stem}_{v}_k{k}.png");
                    let im = RgbaImage::load_png(&file(&name)).expect("a picture");
                    let lost = im.pixels.chunks_exact(4).zip(&kept).filter(|(px, kept)| {
                        // The crystal's black is nothing: the dash adds that picture.
                        let light = px[0].max(px[1]).max(px[2]);
                        !**kept && px[3] > 2 && (stem != "crystal" || light > 2)
                    });
                    assert_eq!(lost.count(), 0, "{name}");
                }
            }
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
