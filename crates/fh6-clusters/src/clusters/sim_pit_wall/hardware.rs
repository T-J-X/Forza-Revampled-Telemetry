//! The hardware: the Blender plate and the parts that ride on it
//! (`assets/clusters/sim_pit_wall/`, recipe `tools/asset-forge/src/recipes/sim_pit_wall.rs`). Each
//! picture is lit from the virtual light's rest azimuth and from its swing to each side, and the
//! three are cross-faded by the light. A picture that is missing is drawn as plain metal instead.
use super::geom::{bench, gg, rect, rect_at, rev, PLATE};
use super::ink::Inks;
use fh6_kit::cluster::Setup;
use fh6_kit::{vec2, BlendMode, Color, Gradient, ImageId, ImagePaint, Painter, Rect, Shadow, Shape, Vec2};

/// The light's rest azimuth and its swing (degrees, screen convention), as the pictures are lit.
const REST_DEG: f32 = -135.0;
const SWING_DEG: f32 = 25.0;
/// A picture with a smaller share than this is not drawn.
const LEAST_SHARE: f32 = 0.003;
/// How far a shadow falls for each px of height, under a light 38° above the panel.
const SHADOW_REACH: f32 = 1.28;
/// How high the arms' rods and carriages stand over what they cast their shadow on (px), and how
/// dark and soft a carriage's shadow is.
const ROD_HEIGHT: f32 = 3.3;
const CARRIAGE_HEIGHT: f32 = 4.5;
const CARRIAGE_SHADE: f32 = 0.84;
const CARRIAGE_BLUR: f32 = 1.8;

/// One part, lit from the rest azimuth and from each side.
type Lit = [Option<ImageId>; 3];

/// Loads `assets/clusters/sim_pit_wall/<name>` when the assets folder is known and holds it.
fn load(setup: &mut Setup<'_>, name: &str) -> Option<ImageId> {
    let path = setup.assets?.join("clusters").join("sim_pit_wall").join(name);
    if !path.is_file() {
        return None;
    }
    match setup.images.load_file(setup.device, setup.queue, &path, None) {
        Ok(image) => Some(image),
        Err(error) => {
            tracing::warn!(asset = %path.display(), %error, "a SimPitWall asset did not load");
            None
        }
    }
}

/// Where the light stands on this frame.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Light {
    /// The shares of the pictures lit from the two sides; the rest picture has what is left.
    sides: [f32; 2],
    /// Where a shadow falls, per px of height.
    fall: Vec2,
}

impl Light {
    /// The light from `angle` (radians, screen convention).
    pub fn new(angle: f32) -> Self {
        let rest = REST_DEG.to_radians();
        let angle = if angle.is_finite() { angle } else { rest };
        let swing = ((angle.to_degrees() - REST_DEG) / SWING_DEG).clamp(-1.0, 1.0);
        Self {
            sides: [(-swing).max(0.0), swing.max(0.0)],
            fall: Vec2::from_angle(angle) * -SHADOW_REACH,
        }
    }

    /// Where the shadow of something `height` px up falls.
    fn shadow(&self, height: f32) -> Vec2 {
        self.fall * height
    }

    /// Where the shadow of an arm's rods falls.
    pub fn rod_shadow(&self) -> Vec2 {
        self.shadow(ROD_HEIGHT)
    }
}

/// Draws a part that stands still, with nothing of the dash under it: the shares of the three
/// pictures add up to one, so no soft edge is counted twice. False when it is missing.
fn draw_still(p: &mut Painter<'_>, part: &Lit, area: Rect, light: &Light) -> bool {
    let Some(rest) = part[0] else { return false };
    let sides = part[1..].iter().zip(light.sides);
    let shown = |(image, share): (&Option<ImageId>, f32)| (*image).filter(|_| share > LEAST_SHARE).map(|i| (i, share));
    let swung: f32 = sides.clone().filter_map(shown).map(|(_, share)| share).sum();
    if swung < 1.0 {
        p.scoped(|p| {
            p.set_opacity(1.0 - swung);
            p.fill(&Shape::rect(area), ImagePaint::new(rest, area));
        });
    }
    for (image, share) in sides.filter_map(shown) {
        p.scoped(|p| {
            p.set_blend(BlendMode::Add);
            p.set_opacity(share);
            p.fill(&Shape::rect(area), ImagePaint::new(image, area));
        });
    }
    true
}

/// Draws a part that moves over live drawing: it stays solid while the light swings, because the
/// side pictures lie over the rest one. False when it is missing.
fn draw_moving(p: &mut Painter<'_>, part: &Lit, area: Rect, light: &Light) -> bool {
    let Some(rest) = part[0] else { return false };
    p.fill(&Shape::rect(area), ImagePaint::new(rest, area));
    for (image, share) in part[1..].iter().zip(light.sides) {
        if let Some(image) = image.filter(|_| share > LEAST_SHARE) {
            p.scoped(|p| {
                p.set_opacity(share);
                p.fill(&Shape::rect(area), ImagePaint::new(image, area));
            });
        }
    }
    true
}

/// The pictures of the hardware (`None` where a file is missing).
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub(super) struct Hardware {
    plate: Lit,
    arm: Lit,
    pen: Lit,
    slide: Lit,
    tip: Lit,
}

impl Hardware {
    /// Loads every picture once.
    pub fn load(setup: &mut Setup<'_>) -> Self {
        let mut part = |name: &str| [0, 1, 2].map(|key| load(setup, &format!("{name}_{key}.png")));
        Self {
            plate: part("plate"),
            arm: part("arm"),
            pen: part("pen"),
            slide: part("slide"),
            tip: part("tip"),
        }
    }

    /// Everything that stands still: the rev recorder's beam, bed, pipe and rail, the g-g
    /// recorder's tray and rulers, and the report's clamp bar.
    pub fn plate(&self, p: &mut Painter<'_>, inks: &Inks, light: &Light) {
        if !draw_still(p, &self.plate, rect(PLATE), light) {
            plain_plate(p, inks);
        }
    }

    /// The rev arm at `x`.
    pub fn arm(&self, p: &mut Painter<'_>, x: f32, inks: &Inks, light: &Light) {
        let at = vec2(x, 0.0);
        if !draw_moving(p, &self.arm, rect_at(at, rev::ARM), light) {
            for rod in [-6.0, 6.0] {
                plain_rod(p, at + vec2(rod, 0.0), [-262.0, -190.0], 4.0, inks);
            }
            plain_block(p, rect_at(at, [-15.0, -269.0, 30.0, 9.0]), 2.6, STEEL, inks);
            plain_block(p, rect_at(at, [-14.0, -196.0, 28.0, 8.0]), 2.6, STEEL, inks);
        }
    }

    /// The power pen's carriage on the rev arm, its tip at `at`.
    pub fn pen(&self, p: &mut Painter<'_>, at: Vec2, inks: &Inks, light: &Light) {
        carriage_shadow(p, rect_at(at, rev::PEN_BODY), light);
        if !draw_moving(p, &self.pen, rect_at(at, rev::PEN_CARRIAGE), light) {
            plain_block(p, rect_at(at, rev::PEN_BODY), 3.2, STEEL, inks);
            plain_bush(p, at, rev::TIP_R + 0.8, inks);
        }
    }

    /// The g-g recorder's slide, its rod at `x`.
    pub fn slide(&self, p: &mut Painter<'_>, x: f32, inks: &Inks, light: &Light) {
        let at = vec2(x, 0.0);
        if !draw_moving(p, &self.slide, rect_at(at, gg::SLIDE), light) {
            plain_rod(p, at, [-83.0, 223.0], 4.0, inks);
            plain_block(p, rect_at(at, [-24.0, -84.0, 33.0, 9.0]), 2.6, STEEL, inks);
            plain_block(p, rect_at(at, [-9.0, 219.0, 18.0, 9.0]), 2.4, STEEL, inks);
        }
    }

    /// The g-g pen's carriage on the slide's rod, at `at`.
    pub fn tip(&self, p: &mut Painter<'_>, at: Vec2, inks: &Inks, light: &Light) {
        carriage_shadow(p, rect_at(at, gg::TIP_BODY), light);
        if !draw_moving(p, &self.tip, rect_at(at, gg::TIP), light) {
            plain_block(p, rect_at(at, [-16.0, -3.5, 12.0, 7.0]), 1.5, STEEL, inks);
            plain_block(p, rect_at(at, gg::TIP_BODY), 3.6, STEEL, inks);
            plain_bush(p, at - vec2(gg::ROD, 0.0), gg::TIP_R + 0.6, inks);
        }
    }
}

/// The shadow under a carriage, on whatever the pen has drawn there.
fn carriage_shadow(p: &mut Painter<'_>, body: Rect, light: &Light) {
    let color = Color::BLACK.with_alpha(CARRIAGE_SHADE);
    p.shadow(
        &Shape::round_rect(body, 3.2),
        Shadow::new(light.shadow(CARRIAGE_HEIGHT), CARRIAGE_BLUR, color),
    );
}

/// The light a plain metal face gives off at its top, middle and bottom, and at the brightest
/// point of its top edge.
struct Metal {
    face: [f32; 3],
    edge: f32,
}

const TITANIUM: Metal = Metal {
    face: [0.052, 0.032, 0.014],
    edge: 0.30,
};
const CAST: Metal = Metal {
    face: [0.050, 0.022, 0.012],
    edge: 0.14,
};
const RAIL: Metal = Metal {
    face: [0.068, 0.036, 0.010],
    edge: 0.18,
};
const STEEL: Metal = Metal {
    face: [0.190, 0.100, 0.045],
    edge: 0.0,
};
/// The unlit light pipe and an arm's rod across their width, the granite, and the sunk tapes.
const DARK_PIPE: [f32; 5] = [0.003, 0.034, 0.010, 0.004, 0.012];
const ROD: [f32; 5] = [0.014, 0.300, 0.110, 0.030, 0.060];
const STONE: f32 = 0.022;
const TAPE: f32 = 0.0013;
const BRONZE: f32 = 0.16;

/// A block of metal without its picture: a face that darkens downwards, and the light's pool on
/// its top edge, which is gone before both ends.
fn plain_block(p: &mut Painter<'_>, area: Rect, radius: f32, metal: Metal, inks: &Inks) {
    let mut face = Gradient::linear(area.min, vec2(area.min.x, area.max.y));
    for (i, light) in metal.face.into_iter().enumerate() {
        face = face.stop(i as f32 * 0.5, inks.metal(light));
    }
    p.fill(&Shape::round_rect(area, radius), face);
    if metal.edge > 0.0 {
        let edge = Rect::from_xywh(area.min.x + radius, area.min.y + 0.8, area.width() - 2.0 * radius, 1.4);
        let pool = Gradient::linear(edge.min, vec2(edge.max.x, edge.min.y))
            .stop(0.02, Color::TRANSPARENT)
            .stop(0.34, inks.metal(metal.edge))
            .stop(0.98, Color::TRANSPARENT);
        p.fill(&Shape::rect(edge), pool);
    }
}

/// `levels` of metal from edge to edge, for something round.
fn round(from: Vec2, to: Vec2, levels: [f32; 5], inks: &Inks) -> Gradient {
    let last = (levels.len() - 1) as f32;
    let mut face = Gradient::linear(from, to);
    for (i, light) in levels.into_iter().enumerate() {
        face = face.stop(i as f32 / last, inks.metal(light));
    }
    face
}

fn plain_rod(p: &mut Painter<'_>, at: Vec2, [top, bottom]: [f32; 2], width: f32, inks: &Inks) {
    let area = Rect::from_xywh(at.x - width * 0.5, at.y + top, width, bottom - top);
    p.fill(
        &Shape::rect(area),
        round(area.min, vec2(area.max.x, area.min.y), ROD, inks),
    );
}

/// The bronze bush that holds a pen, with a black bore of radius `bore`.
fn plain_bush(p: &mut Painter<'_>, at: Vec2, bore: f32, inks: &Inks) {
    p.fill(&Shape::circle(at, bore + 1.8), inks.metal(BRONZE));
    p.fill(&Shape::circle(at, bore), inks.black);
}

/// The still parts without the plate.
fn plain_plate(p: &mut Painter<'_>, inks: &Inks) {
    let tape = |p: &mut Painter<'_>, area| {
        p.fill(&Shape::round_rect(rect(area), 3.0), inks.metal(TAPE));
    };
    plain_block(p, rect(bench::BEAM), 6.0, TITANIUM, inks);
    tape(p, bench::BEAM_TAPE);
    for cheek in bench::CHEEKS {
        plain_block(p, rect(cheek), 5.0, CAST, inks);
    }
    let pipe = rect(bench::PIPE);
    p.fill(
        &Shape::rect(pipe),
        round(pipe.min, vec2(pipe.min.x, pipe.max.y), DARK_PIPE, inks),
    );
    plain_block(p, rect(bench::RAIL), 4.0, RAIL, inks);
    tape(p, bench::WINDOW);

    plain_block(p, rect(bench::TRAY), 6.0, CAST, inks);
    let bed = rect(gg::BED);
    p.fill(&Shape::round_rect(bed.expand(10.0), 2.0), inks.metal(STONE));
    p.fill(&Shape::rect(bed), inks.black);
    tape(p, bench::SIDE_TAPE);
    plain_block(p, rect(bench::TOP), 6.0, TITANIUM, inks);
    tape(p, bench::TOP_TAPE);

    plain_block(p, rect(bench::CLAMP), 6.0, TITANIUM, inks);
    tape(p, bench::CLAMP_TAPE);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn light(deg: f32) -> Light {
        Light::new(deg.to_radians())
    }

    #[test]
    fn the_light_picks_the_pictures_lit_from_its_side() {
        let near = |a: [f32; 2], b: [f32; 2]| a.iter().zip(b).all(|(a, b)| (a - b).abs() < 1.0e-4);
        assert!(near(light(REST_DEG).sides, [0.0, 0.0]));
        assert!(near(light(-160.0).sides, [1.0, 0.0]));
        assert!(near(light(-110.0).sides, [0.0, 1.0]));
        assert!(near(light(-122.5).sides, [0.0, 0.5]));
        assert!(near(light(-60.0).sides, [0.0, 1.0]));
        assert!(near(Light::new(f32::NAN).sides, [0.0, 0.0]));
    }

    #[test]
    fn a_shadow_falls_away_from_the_light() {
        // The light stands at the top left, so a shadow falls to the bottom right.
        let at_rest = light(REST_DEG).shadow(10.0);
        assert!((at_rest.x - 9.05).abs() < 0.01 && (at_rest.y - 9.05).abs() < 0.01);
        // From further left, it falls more to the right.
        let from_left = light(-160.0).shadow(10.0);
        assert!(from_left.x > at_rest.x && from_left.y < at_rest.y);
        // The rods' shadow is the board's: 3 px to the right.
        assert!((light(REST_DEG).rod_shadow().x - 3.0).abs() < 0.05);
    }
}
