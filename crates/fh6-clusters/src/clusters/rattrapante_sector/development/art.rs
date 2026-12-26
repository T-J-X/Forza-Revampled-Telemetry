//! The rendered hardware: Blender sprites from `assets/clusters/rattrapante_sector/` (recipe
//! `tools/asset-forge/src/recipes/rattrapante_sector.rs`), one texel per local 4K px.
//!
//! A part that stands still has three renders, the key light at rest (−135°) and at the two ends
//! of the virtual light's swing. A part that turns has five, 30° apart in its own frame, and the
//! two nearest to "light angle − turn" are cross-faded, so its highlight stays on the light's
//! side while it turns. The sprite frames live in [`super::geom`]; keep both in step with the
//! recipe.

use super::geom::{kit_angle, Geom};
use super::tiles::{whole_row, Area, Tiles};
use fh6_kit::cluster::Setup;
use fh6_kit::{
    deg, vec2, Affine, BlendMode, Cap, Color, Gradient, ImageId, ImagePaint, Painter, Rect, Shape, Vec2, View,
};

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
    /// The shadow the split hand throws on the main hand close under it.
    pub split_near: Option<ImageId>,
    pub setting: Fixed,
    /// What the sapphire reflects, on black: added to what is under it.
    pub crystal: Fixed,
    pub glow: Lights,
    /// What the track holds back of the light under it.
    pub track_shade: Option<ImageId>,
}

/// What the lamps throw on the metal round them, as rendered: grey on black, for the lamp's colour.
#[derive(Debug, Clone, Copy, Default)]
pub struct Lights {
    /// From the track up to the shift point, and from the red sector.
    pub shift: Option<ImageId>,
    pub red: Option<ImageId>,
    /// The sapphire's bevel alight, and its setting.
    pub lens: Option<ImageId>,
    /// The double baton's blocks of lume, and their light on the gold and the track.
    pub inlay: Option<ImageId>,
    /// The main hand's lume and its slot's edge.
    pub lume: Option<ImageId>,
}

/// Every rendered part.
#[derive(Debug, Clone, Copy, Default)]
pub struct Art {
    cockpit: ViewArt,
    hood: ViewArt,
    pub movement: MovementArt,
}

/// The cockpit's movement. The arms and the blades are left, then right.
#[derive(Debug, Clone, Copy, Default)]
pub struct MovementArt {
    /// The split-seconds wheel's teeth, and how they look when they pass faster than the eye follows.
    pub teeth: Fixed,
    pub teeth_blur: Fixed,
    pub pins: Turning,
    pub arms: [Fixed; 2],
    pub blades: [Fixed; 2],
    pub column: Turning,
    pub column_screw: Fixed,
    pub bridge: Fixed,
    /// The rim of the dash's own case.
    pub case: Fixed,
    /// Soft black silhouettes, drawn under the parts that move.
    pub arm_shadows: [Option<ImageId>; 2],
    pub blade_shadows: [Option<ImageId>; 2],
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
            split_near: load(setup, &format!("split_{v}_near.png")),
            glow: Lights {
                shift: load(setup, &format!("spill_shift_{v}.png")),
                red: load(setup, &format!("spill_red_{v}.png")),
                lens: load(setup, &format!("spill_lens_{v}.png")),
                inlay: load(setup, &format!("spill_inlay_{v}.png")),
                lume: load(setup, &format!("spill_lume_{v}.png")),
            },
            track_shade: load(setup, &format!("track_shade_{v}.png")),
        };
        let pair = |setup: &mut Setup<'_>, stem: &str| ["l", "r"].map(|side| keys(setup, &format!("{stem}_{side}")));
        let dark = |setup: &mut Setup<'_>, stem: &str| {
            ["l", "r"].map(|side| load(setup, &format!("{stem}_{side}_shadow.png")))
        };
        Self {
            cockpit: view(setup, "cockpit"),
            hood: view(setup, "hood"),
            movement: MovementArt {
                teeth: keys(setup, "wheel_teeth"),
                teeth_blur: keys(setup, "wheel_teeth_blur"),
                pins: keys(setup, "wheel_pins"),
                arms: pair(setup, "arm"),
                blades: pair(setup, "blade"),
                column: keys(setup, "column_wheel"),
                column_screw: keys(setup, "column_screw"),
                bridge: keys(setup, "bridge"),
                case: keys(setup, "case"),
                arm_shadows: dark(setup, "arm"),
                blade_shadows: dark(setup, "blade"),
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

/// The one light on the metal: where its key stands (degrees, screen convention), and how much of a
/// part's light is shown. That is 1 for what moves with the car, and less for what stands still when
/// the driver has turned the Face light down.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Key {
    pub deg: f32,
    pub level: f32,
}

impl Key {
    /// The way a shadow falls that is `throw` px long on the screen.
    #[must_use]
    pub fn throw(self, throw: f32) -> Vec2 {
        let a = self.deg.to_radians();
        vec2(-a.cos(), -a.sin()) * throw
    }

    /// The tint of a picture of which `weight` is drawn.
    fn tint(self, weight: f32) -> Color {
        Color::WHITE.intensity(self.level).fade(weight.min(1.0))
    }
}

/// `image` over `rect`, tinted.
fn paint(image: ImageId, rect: Rect, tint: Color) -> ImagePaint {
    ImagePaint::new(image, rect).tint(tint)
}

fn sprite(p: &mut Painter<'_>, image: ImageId, rect: Rect, key: Key, weight: f32) {
    if weight > MIN_WEIGHT {
        p.fill(&Shape::rect(rect), paint(image, rect, key.tint(weight)));
    }
}

/// As [`sprite`], but only where the picture shows something.
fn tiled(p: &mut Painter<'_>, image: ImageId, rect: Rect, tiles: &Tiles, tint: Color) {
    if tint.a > MIN_WEIGHT {
        for tile in tiles.iter() {
            p.fill(&Shape::rect(*tile), paint(image, rect, tint));
        }
    }
}

/// As [`tiled`], with the picture turned about `at.pivot` under tiles that stand still.
fn tiled_turned(p: &mut Painter<'_>, image: ImageId, rect: Rect, tiles: &Tiles, at: Turned, tint: Color) {
    if tint.a <= MIN_WEIGHT {
        return;
    }
    let to = Affine::rotate_about(deg(at.turn), at.pivot);
    let back = Affine::rotate_about(deg(-at.turn), at.pivot);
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
            p.fill(&Shape::rect(own), paint(image, rect, tint));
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
pub fn fixed(p: &mut Painter<'_>, set: &[ImageId; 3], rect: Rect, key: Key) {
    for (image, weight) in leaning(set, key.deg) {
        sprite(p, image, rect, key, weight);
    }
}

/// As [`fixed`], for a large part of which only `tiles` show something.
pub fn fixed_tiled(p: &mut Painter<'_>, set: &[ImageId; 3], rect: Rect, tiles: &Tiles, key: Key) {
    for (image, weight) in leaning(set, key.deg) {
        tiled(p, image, rect, tiles, key.tint(weight));
    }
}

/// How a part that turns stands: its centre and its turn (degrees).
#[derive(Debug, Clone, Copy)]
pub struct Turned {
    pub pivot: Vec2,
    pub turn: f32,
}

/// As [`fixed`], turned: for a part that moves a few degrees.
pub fn fixed_turned(p: &mut Painter<'_>, set: &[ImageId; 3], rect: Rect, key: Key, at: Turned) {
    p.scoped(|p| {
        p.rotate_about(deg(at.turn), at.pivot);
        fixed(p, set, rect, key);
    });
}

/// As [`fixed_tiled`], with the picture turned under its tiles, `share` of it.
pub fn fixed_turned_tiled(
    p: &mut Painter<'_>,
    set: &[ImageId; 3],
    rect: Rect,
    tiles: &Tiles,
    key: Key,
    at: Turned,
    share: f32,
) {
    for (image, weight) in leaning(set, key.deg) {
        tiled_turned(p, image, rect, tiles, at, key.tint(share * weight));
    }
}

/// Draws a turning part, lit for a light that stays where it is: the render on one side whole, the
/// one on the other side over it.
pub fn turning(p: &mut Painter<'_>, set: &[ImageId; 5], rect: Rect, key: Key, at: Turned) {
    let (a, b, k) = nearest(&TURNING_DEG, key.deg - at.turn);
    p.scoped(|p| {
        p.rotate_about(deg(at.turn), at.pivot);
        sprite(p, set[a], rect, key, 1.0);
        sprite(p, set[b], rect, key, k);
    });
}

/// Calls its argument with every angle a part is drawn at.
pub type Angles<'a> = dyn FnMut(&mut dyn FnMut(f32)) + 'a;

/// Draws the same turning part at many angles. `each` calls its argument with every angle, once a
/// render: all copies of one render make one run, which the kit merges into one draw.
pub fn turning_run(p: &mut Painter<'_>, set: &[ImageId; 5], rect: Rect, key: Key, pivot: Vec2, each: &mut Angles<'_>) {
    for (i, image) in set.iter().enumerate() {
        each(&mut |turn| {
            let (a, b, k) = nearest(&TURNING_DEG, key.deg - turn);
            let weight = if a == i {
                1.0
            } else if b == i {
                k
            } else {
                return;
            };
            p.scoped(|p| {
                p.rotate_about(deg(turn), pivot);
                sprite(p, *image, rect, key, weight);
            });
        });
    }
}

/// How a hand stands: its frame at 12 o'clock, the pivot, its turn (degrees), the rows of the screen
/// over which its root runs into the shade (top and foot), and how far it does: 1 is dark at the foot,
/// 0 not at all.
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

/// Draws one picture of a hand in `color`; `weight` says how much of it lies where the hand covers a
/// given share of what is behind it. Its root runs into the shade in steps that stand on whole pixel
/// rows, so each pixel is painted once.
fn rooted(p: &mut Painter<'_>, image: ImageId, pose: Pose, color: Color, weight: &dyn Fn(f32) -> f32) {
    let turned = |p: &mut Painter<'_>, own: Rect, light: f32, weight: f32| {
        p.rotate_about(deg(pose.turn), pose.pivot);
        let color = color.intensity(light).fade(weight.min(1.0));
        p.fill(&Shape::rect(own), paint(image, pose.rect, color));
    };
    if pose.leaves <= 0.0 {
        if weight(1.0) > MIN_WEIGHT {
            p.scoped(|p| turned(p, pose.rect, 1.0, weight(1.0)));
        }
        return;
    }
    let to = p.current_transform();
    let slack = 2.0 * p.device_px();
    let [top, foot] = pose.fade;
    let step = |k: u32| whole_row(&to, top + (foot - top) * k as f32 / FADE_STEPS as f32);
    let mut strip = |rows: [f32; 2], [light, cover]: [f32; 2]| {
        let own = pose.between(rows, slack);
        if rows[1] > rows[0] && !own.is_empty() && weight(cover) > MIN_WEIGHT {
            p.scoped(|p| {
                let side = vec2(REACH, 0.0);
                let [a, b] = rows.map(|y| vec2(pose.pivot.x, y));
                p.clip(Rect::from_points(a - side, b + side), 0.0);
                turned(p, own, light, weight(cover));
            });
        }
    };
    strip([step(0) - REACH, step(0)], [1.0, 1.0]);
    for k in 0..FADE_STEPS {
        let gone = [
            1.0 - left_after((k as f32 + 0.5) / FADE_STEPS as f32),
            1.0 - cover_in(k),
        ];
        strip([step(k), step(k + 1)], gone.map(|g| 1.0 - pose.leaves.min(1.0) * g));
    }
}

/// How much of what lies behind it a hand still covers in step `k` of its fade: all of it down to the
/// last step, so that no numeral shines through a hand that stands in the shade (Lead · Design's R0 of
/// board v4.1). The last step takes the end off, so that no cut edge shows over a bright bonnet.
fn cover_in(k: u32) -> f32 {
    if k + 1 < FADE_STEPS {
        1.0
    } else {
        0.5
    }
}

/// The light left of a hand where the share `t` of its fade has passed. An even fall in light looks
/// like a cut at the end; this one falls evenly to the eye.
fn left_after(t: f32) -> f32 {
    (1.0 - t).clamp(0.0, 1.0).powf(2.2)
}

/// Draws a hand (see [`turning`]).
pub fn hand(p: &mut Painter<'_>, set: &[ImageId; 5], pose: Pose, key: Key) {
    let (a, b, k) = nearest(&TURNING_DEG, key.deg - pose.turn);
    // Where the hand covers only `c` of what is behind it, the two still make up that much together.
    rooted(p, set[a], pose, Color::WHITE, &|c| {
        c * (1.0 - k) / (1.0 - k * c).max(MIN_WEIGHT)
    });
    rooted(p, set[b], pose, Color::WHITE, &|c| c * k);
}

/// Adds the light on a hand in `color`, from a picture with the hand's own frame, whose black is
/// nothing.
pub fn hand_light(p: &mut Painter<'_>, image: ImageId, pose: Pose, color: Color) {
    p.scoped(|p| {
        p.set_blend(BlendMode::Screen);
        rooted(p, image, pose, color, &|c| c);
    });
}

/// Where the light stands brightest along a hand, in parts of its length from the root: at the two ends of
/// [`RUN_OVER`], degrees the hand has turned against the light.
const RUN: [f32; 2] = [0.5, 0.93];
const RUN_OVER: [f32; 2] = [-60.0, 40.0];
/// How much light is left on a hand at the light's end towards its root, and towards its tip, which reads.
const RUN_ENDS: [f32; 2] = [0.45, 0.8];
/// How far the light reaches to either side of its brightest place, in parts of the hand's length.
const RUN_HALF: f32 = 0.42;

/// Where along a hand that stands at `turn` the light is brightest, from 0 at its root to 1 at its tip. A
/// hand is sprung along its length, so the light runs out along it as it turns up the scale, and back as it
/// falls; when the light itself leans, it moves the same way.
pub fn run(key: Key, turn: f32) -> f32 {
    let against = turn - (key.deg - FIXED_DEG[0]);
    let t = (against - RUN_OVER[0]) / (RUN_OVER[1] - RUN_OVER[0]);
    RUN[0] + (RUN[1] - RUN[0]) * t.clamp(0.0, 1.0)
}

/// A ramp along the hand from `from` to `to`: `ends` at its two ends and beyond, `lit` in the middle, and
/// between them the light falls as a cosine does.
fn swell(from: Vec2, to: Vec2, ends: [Color; 2], lit: Color) -> Gradient {
    (0..=6u8).fold(Gradient::linear(from, to), |g, i| {
        let t = f32::from(i) / 6.0;
        let k = 0.5 - 0.5 * (std::f32::consts::TAU * t).cos();
        let end = if i < 3 { ends[0] } else { ends[1] };
        g.stop(t, end.lerp(lit, k))
    })
}

/// Lets the light run along a hand that is drawn already: where it has left, the hand is darker. `outline` is
/// the hand's own, at 12 o'clock; `reach` where its root and its tip lie from the pivot.
pub fn light_along(p: &mut Painter<'_>, outline: &[Vec2], reach: [f32; 2], pose: Pose, key: Key) {
    let length = reach[1] - reach[0];
    let at = reach[0] + length * run(key, pose.turn);
    let place = |r: f32| vec2(pose.pivot.x, pose.pivot.y - r);
    let ends = RUN_ENDS.map(|k| Color::WHITE.intensity(k));
    let light = swell(
        place(at - RUN_HALF * length),
        place(at + RUN_HALF * length),
        ends,
        Color::WHITE,
    );
    p.scoped(|p| {
        p.rotate_about(deg(pose.turn), pose.pivot);
        p.set_blend(BlendMode::Multiply);
        p.fill(&Shape::Polygon { points: outline }, light);
    });
}

/// How long the gleam on a polished ridge is, to either side of its middle (px), and how much light it adds.
const GLEAM_HALF: f32 = 34.0;
const GLEAM: f32 = 0.14;

/// The short gleam on the lit flank of a polished hand, where the light stands brightest: `across` is the
/// flank, from its edge to the ridge (px from the hand's middle).
pub fn gleam(p: &mut Painter<'_>, across: [f32; 2], reach: [f32; 2], pose: Pose, key: Key) {
    let at = reach[0] + (reach[1] - reach[0]) * run(key, pose.turn);
    let place = |x: f32, r: f32| vec2(pose.pivot.x + x, pose.pivot.y - r);
    let (near, far) = (at - GLEAM_HALF, at + GLEAM_HALF);
    let dark = Color::WHITE.intensity(0.0);
    let light = swell(
        place(0.0, near),
        place(0.0, far),
        [dark; 2],
        Color::WHITE.intensity(GLEAM),
    );
    let flank = Rect::from_points(place(across[0], far), place(across[1], near));
    p.scoped(|p| {
        p.rotate_about(deg(pose.turn), pose.pivot);
        p.set_blend(BlendMode::Screen);
        p.fill(&Shape::rect(flank), light);
    });
}

/// Draws a hand's soft shadow, thrown away from the light by `throw` px on the dial, and from
/// `well[0]` px round the pivot inwards, where the dial is open, by `well[1]` px on what lies deeper. It
/// needs no fade: a dial this dark shows no end of it.
pub fn hand_shadow(p: &mut Painter<'_>, image: ImageId, pose: Pose, key: Key, throw: f32, well: Option<[f32; 2]>) {
    let edge = well.map_or(REACH, |[r, _]| pose.pivot.y - r);
    p.scoped(|p| {
        // In the hand's own frame, where its picture stands upright.
        p.rotate_about(deg(pose.turn), pose.pivot);
        let own = Affine::rotate(deg(-pose.turn));
        let mut fall = |throw: f32, [top, foot]: [f32; 2]| {
            let at = pose.rect.translate(own.apply(key.throw(throw)));
            let seen = Rect {
                min: vec2(at.min.x, at.min.y.max(top)),
                max: vec2(at.max.x, at.max.y.min(foot)),
            };
            if !seen.is_empty() {
                p.fill(&Shape::rect(seen), paint(image, at, Color::WHITE));
            }
        };
        fall(throw, [-REACH, edge]);
        if let Some([_, deeper]) = well {
            fall(deeper, [edge, REACH]);
        }
    });
}

/// Draws the shadow a hand throws, `throw` px long, on what lies close under it: only within
/// `under`, an outline in the frame of a part that is turned by `turn` degrees about the same pivot.
pub fn shadow_on<const N: usize>(
    p: &mut Painter<'_>,
    image: ImageId,
    pose: Pose,
    key: Key,
    throw: f32,
    (under, turn): ([Vec2; N], f32),
) {
    // Drawn in the hand's own frame, where its picture stands upright.
    let into = Affine::rotate_about(deg(turn - pose.turn), pose.pivot);
    let points = under.map(|q| into.apply(q));
    let away = Affine::rotate(deg(-pose.turn)).apply(key.throw(throw));
    p.scoped(|p| {
        p.rotate_about(deg(pose.turn), pose.pivot);
        p.fill(
            &Shape::Polygon { points: &points },
            paint(image, pose.rect.translate(away), Color::WHITE),
        );
    });
}

/// Draws what the sapphire reflects over what is under it.
pub fn reflection(p: &mut Painter<'_>, set: &[ImageId; 3], rect: Rect, tiles: &Tiles, key: Key) {
    let [(rest, _), (end, lean)] = leaning(set, key.deg);
    p.scoped(|p| {
        p.set_blend(BlendMode::Add);
        tiled(p, rest, rect, tiles, key.tint(1.0 - lean));
        tiled(p, end, rect, tiles, key.tint(lean));
    });
}

/// Draws the light a lamp of `color` throws on the metal round it: only on `areas`, or all of the
/// picture where there are none.
pub fn light(p: &mut Painter<'_>, image: ImageId, rect: Rect, areas: &[Area], color: Color) {
    let tiles = (!areas.is_empty()).then(|| Tiles::new(&p.current_transform(), rect, areas, 15));
    p.scoped(|p| {
        p.set_blend(BlendMode::Screen);
        match &tiles {
            Some(tiles) => tiled(p, image, rect, tiles, color),
            None => p.fill(&Shape::rect(rect), paint(image, rect, color)),
        }
    });
}

/// Where the shift's lamp began when its light on the metal was rendered (dial degrees, the recipe's
/// `BUILD`). It ended at 12 o'clock.
const LAMP_RENDERED_FROM: f32 = -6.2;
/// How far past the lamp's end at 12 o'clock its light on the metal runs out (dial degrees).
const LIGHT_RUNS_OUT: f32 = 0.6;

/// The light of a shift lamp that is lit from `from` to `to` (dial degrees), in pieces of the rendered
/// light: where each is seen, and how far the picture turns for it. The rail mirrors the lamp, so the
/// light ends where the lamp ends. An engine that idles high has a longer lamp than the rendered one:
/// its far half is the picture's far half, turned out to the lamp's end.
fn pieces(from: f32, to: f32) -> [(f32, f32, f32); 2] {
    let from = from.max(1.5 * LAMP_RENDERED_FROM);
    let seam = if from < LAMP_RENDERED_FROM {
        0.5 * LAMP_RENDERED_FROM
    } else {
        from
    };
    let end = if to < 0.0 { to } else { LIGHT_RUNS_OUT };
    [(from, seam.min(end), from - LAMP_RENDERED_FROM), (seam, end, 0.0)]
}

/// Draws the light that the shift's lamp, lit over `lit` (dial degrees), throws on the metal round it.
pub fn mirrored(p: &mut Painter<'_>, image: ImageId, g: &Geom, lit: [f32; 2], color: Color) {
    let (near, far) = (-g.shift_light.max.y, -g.shift_light.min.y);
    let light = paint(image, g.placed(g.shift_light), color);
    for (a, b, turn) in pieces(lit[0], lit[1]) {
        if b - a > 0.01 {
            p.scoped(|p| {
                p.set_blend(BlendMode::Screen);
                p.rotate_about(deg(turn), g.pivot());
                let (mid, width) = (0.5 * (near + far), far - near);
                let piece = Shape::arc(g.pivot(), mid, width, kit_angle(a - turn), deg(b - a), Cap::Butt);
                p.fill(&piece, light);
            });
        }
    }
}

/// Draws a part's soft shadow: its silhouette turned with it, then thrown away from the light by
/// `throw` px on the screen.
pub fn shadow(p: &mut Painter<'_>, image: ImageId, rect: Rect, key: Key, at: Turned, throw: f32) {
    p.scoped(|p| {
        p.translate(key.throw(throw));
        p.rotate_about(deg(at.turn), at.pivot);
        p.fill(&Shape::rect(rect), paint(image, rect, Color::WHITE));
    });
}

#[cfg(test)]
mod tests {
    use super::super::geom::{case, mech, Scale, COCKPIT, HOOD};
    use super::super::lights::BUILD_FROM;
    use super::super::METAL;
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
            check(&format!("plate_{v}"), 3, g.plate_frame);
            check(&format!("baton_{v}"), 5, g.baton_frame);
            check(&format!("hand_{v}"), 5, g.hand_frame);
            check(&format!("split_{v}"), 5, g.split_frame);
            check(&format!("setting_{v}"), 3, g.lens_frame);
            check(&format!("crystal_{v}"), 3, g.lens_frame);
        }
        let square = |half: f32| Rect::from_center_size(Vec2::ZERO, vec2(2.0 * half, 2.0 * half));
        check("wheel_teeth", 3, mech::TEETH);
        check("wheel_teeth_blur", 3, mech::TEETH);
        check("wheel_pins", 5, mech::PINS);
        for (side, [arm, blade]) in ["l", "r"].iter().zip([0, 1].map(|i| [mech::ARMS[i], mech::BLADES[i]])) {
            check(&format!("arm_{side}"), 3, arm.rect);
            check(&format!("blade_{side}"), 3, blade.rect);
        }
        check("column_wheel", 5, square(mech::COLUMN_HALF));
        check("column_screw", 3, square(mech::COLUMN_SCREW_HALF));
        check("bridge", 3, mech::BRIDGE);
        check("case", 3, case::FRAME);
        for (v, g) in [("cockpit", COCKPIT), ("hood", HOOD)] {
            for (stem, frame) in [
                ("spill_shift", g.shift_light),
                ("spill_red", g.red_light),
                ("spill_lens", g.lens_frame),
                ("spill_inlay", g.inlay_light),
                ("spill_lume", g.hand_frame),
                ("track_shade", g.shade_frame),
            ] {
                let want = (frame.width().round() as u32, frame.height().round() as u32);
                assert_eq!(size(&format!("{stem}_{v}.png")), want, "{stem}_{v}");
            }
            assert_eq!(size(&format!("split_{v}_near.png")), size(&format!("split_{v}_k0.png")));
        }
        for v in ["cockpit", "hood"] {
            let (w, h) = size(&format!("split_{v}_k0.png"));
            let wider = w + 2 * super::super::SPLIT_SHADOW_PAD as u32;
            assert_eq!(size(&format!("split_{v}_shadow.png")), (wider, h), "split_{v}");
        }
        for stem in ["hand_cockpit", "hand_hood", "arm_l", "arm_r", "blade_l", "blade_r"] {
            assert_eq!(
                size(&format!("{stem}_shadow.png")),
                size(&format!("{stem}_k0.png")),
                "{stem}"
            );
        }
    }

    #[test]
    fn the_light_on_the_rail_ends_where_its_lamp_ends() {
        for g in [COCKPIT, HOOD] {
            // From an electric motor without an idle to a diesel that idles at a quarter of its shift point.
            for (idle, shift, limit) in [
                (0.0, 17000.0, 18000.0),
                (900.0, 7760.0, 8000.0),
                (1050.0, 4200.0, 4500.0),
            ] {
                let from = Scale::new(idle, shift, limit).on(g.fan).angle(BUILD_FROM * shift);
                for to in [0.9 * from, 0.4 * from, 0.0] {
                    let [first, second] = pieces(from, to);
                    let seen = [first, second].into_iter().filter(|(a, b, _)| b > a);
                    let mut at = from;
                    for (a, b, turn) in seen {
                        assert!((a - at).abs() < 1e-4, "a gap at {a}, lamp {from} to {to}");
                        at = b;
                        // Each piece shows a stretch of the picture that has the lamp's light in it.
                        assert!(a - turn > LAMP_RENDERED_FROM - 1e-4 && b - turn <= LIGHT_RUNS_OUT);
                    }
                    assert_eq!(at, if to < 0.0 { to } else { LIGHT_RUNS_OUT });
                }
            }
        }
    }

    #[test]
    fn the_lamps_rendered_light_begins_and_ends_where_the_code_thinks() {
        for (v, g) in [("cockpit", COCKPIT), ("hood", HOOD)] {
            let im = RgbaImage::load_png(&file(&format!("spill_shift_{v}.png"))).expect("a picture");
            let mut ends = [f32::MAX, f32::MIN];
            for (i, px) in im.pixels.chunks_exact(4).enumerate() {
                if px[0].max(px[1]).max(px[2]) > 128 {
                    let at = vec2(
                        (i % im.width as usize) as f32 + 0.5,
                        (i / im.width as usize) as f32 + 0.5,
                    );
                    let at = at + g.shift_light.min;
                    let a = at.x.atan2(-at.y).to_degrees();
                    ends = [ends[0].min(a), ends[1].max(a)];
                }
            }
            assert!((ends[0] - LAMP_RENDERED_FROM).abs() < 0.15, "{v}: {ends:?}");
            assert!(ends[1].abs() < 0.15, "{v}: {ends:?}");
        }
    }

    #[test]
    fn the_metal_is_as_bright_as_measured() {
        // The still parts under every light they are rendered for: what Face light turns down.
        let mut worst = [0.0f32; 2];
        for (stem, keys) in [
            ("plate_cockpit", 3),
            ("plate_hood", 3),
            ("baton_cockpit", 5),
            ("baton_hood", 5),
            ("setting_cockpit", 3),
            ("setting_hood", 3),
            ("wheel_teeth", 3),
            ("wheel_teeth_blur", 3),
            ("wheel_pins", 5),
            ("arm_l", 3),
            ("arm_r", 3),
            ("blade_l", 3),
            ("blade_r", 3),
            ("column_wheel", 5),
            ("column_screw", 3),
            ("bridge", 3),
            ("case", 3),
        ] {
            for k in 0..keys {
                let im = RgbaImage::load_png(&file(&format!("{stem}_k{k}.png"))).expect("a picture");
                let solid = im.pixels.chunks_exact(4).filter(|px| px[3] > 127);
                let mut light: Vec<f32> = solid
                    .map(|px| Color::srgb8(px[0], px[1], px[2], 255).luminance())
                    .collect();
                light.sort_by(f32::total_cmp);
                worst[0] = worst[0].max(light[light.len() * 95 / 100]);
                worst[1] = worst[1].max(light[light.len() - 1]);
            }
        }
        for (measured, stated) in worst.iter().zip(METAL) {
            assert!(
                (measured - stated).abs() < 0.003,
                "measured {worst:?}, METAL is {METAL:?}"
            );
        }
    }

    #[test]
    fn the_last_step_of_a_hands_fade_is_all_but_dark() {
        let last = left_after((FADE_STEPS as f32 - 0.5) / FADE_STEPS as f32);
        assert!(last < 0.01, "{last}");
        assert_eq!((left_after(0.0), left_after(1.0)), (1.0, 0.0));
    }

    #[test]
    fn a_hand_in_the_shade_still_covers_every_numeral() {
        for g in [COCKPIT, HOOD] {
            let [top, foot] = g.hand_fade;
            let row = |k: u32| top + (foot - top) * k as f32 / FADE_STEPS as f32;
            // The foot of the lowest numeral stands 4 px over the envelope's edge, give or take half a px.
            for k in (0..FADE_STEPS).filter(|&k| row(k) < g.env.max.y - 4.5) {
                assert_eq!(cover_in(k), 1.0, "step {k} from row {}", row(k));
            }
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
    fn the_dial_and_its_rim_leave_no_gap_between_them() {
        let kept = painted(case::FRAME, &Tiles::new(&Affine::IDENTITY, case::FRAME, &case::RIM, 30));
        let w = case::FRAME.width() as usize;
        for k in 0..3 {
            let [rim, dial] = ["case", "plate_cockpit"].map(|stem| {
                let name = format!("{stem}_k{k}.png");
                RgbaImage::load_png(&file(&name)).expect("a picture").pixels
            });
            let rows = rim
                .chunks_exact(4 * w)
                .zip(dial.chunks_exact(4 * w))
                .zip(kept.chunks_exact(w));
            for (y, ((rim, dial), kept)) in rows.enumerate() {
                let cover = |x: usize| {
                    let [rim, dial] = [rim, dial].map(|row| f32::from(row[4 * x + 3]) / 255.0);
                    rim + dial * (1.0 - rim)
                };
                let whole = |x: &usize| cover(*x) > 0.97;
                let inside = (0..w).find(whole).zip((0..w).rev().find(whole));
                for x in 0..w {
                    assert!(
                        kept[x] || rim[4 * x + 3] <= 2,
                        "key {k}: the rim at {x}, {y} lies outside its tiles"
                    );
                    if inside.is_some_and(|(from, to)| (from..=to).contains(&x)) {
                        assert!(cover(x) > 0.97, "key {k}: a gap at {x}, {y}: {}", cover(x));
                    }
                }
            }
        }
    }

    #[test]
    fn nothing_a_picture_shows_lies_outside_its_tiles() {
        for (v, g) in [("cockpit", COCKPIT), ("hood", HOOD)] {
            let lens = g.placed(g.lens_frame);
            let cut = |frame: Rect, areas: &[Area]| Tiles::new(&Affine::IDENTITY, frame, areas, 30);
            let plate = painted(g.plate_frame, &cut(g.plate_frame, g.plate));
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
    fn the_light_runs_out_along_a_hand_as_it_turns_up_and_never_jumps() {
        for light in [-160.0f32, -135.0, -110.0] {
            let key = Key { deg: light, level: 1.0 };
            let at = |turn: i32| run(key, turn as f32);
            for turn in -55..35 {
                let step = at(turn + 1) - at(turn);
                assert!((0.0..=0.005).contains(&step), "{light}, {turn}: {step}");
                assert!((RUN[0]..=RUN[1]).contains(&at(turn)));
            }
        }
        // A hand that turns with the light keeps its light where it is.
        let [a, b] = [(-135.0, -20.0), (-120.0, -5.0)].map(|(deg, turn)| run(Key { deg, level: 1.0 }, turn));
        assert!((a - b).abs() < 1e-6, "{a} {b}");
    }

    #[test]
    fn a_hand_is_brightest_where_the_light_stands_and_its_tip_stays_well_lit() {
        let ends = RUN_ENDS.map(|k| Color::WHITE.intensity(k));
        let ramp = swell(vec2(0.0, 0.0), vec2(0.0, 1.0), ends, Color::WHITE);
        let level = |t: f32| ramp.sample(t).luminance();
        assert!((level(0.0) - RUN_ENDS[0]).abs() < 1e-3);
        assert!((level(0.5) - 1.0).abs() < 1e-3);
        assert!((level(1.0) - RUN_ENDS[1]).abs() < 1e-3);
        // From its root to its brightest place it doubles, as a hand in the film's light does.
        assert!(level(0.5) / level(0.0) >= 2.0);
        for turn in -55..=0 {
            let key = Key {
                deg: -135.0,
                level: 1.0,
            };
            let past = (1.0 - run(key, turn as f32)) / (2.0 * RUN_HALF) + 0.5;
            assert!(level(past.min(1.0)) >= 0.78, "{turn}: {}", level(past.min(1.0)));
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
