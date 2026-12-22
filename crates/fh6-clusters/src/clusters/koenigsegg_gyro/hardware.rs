//! The metal round the glass, rendered in Blender (`tools/asset-forge/src/recipes/koenigsegg_gyro.rs`):
//! the G-meter, which hangs level left of the frame with its pendulum in it; the frame, which turns with
//! the wheel; and the hub's ring in front of the open recess. Each is rendered in several lights, and the
//! drive chooses between them: [`VirtualLight`](crate::common::VirtualLight) swings the lamps, and what
//! turns under them (the frame, the pendulum) shows them from its own side.
//!
//! On black glass the legs run out over the last 27 px above the floor; the frame's own sprite goes on
//! below it, because that line stays level while the frame turns.
use fh6_core::config::LogoZone;
use fh6_kit::cluster::Setup;
use fh6_kit::{
    vec2, BlendMode, Cap, Color, Gradient, ImageId, ImagePaint, Logo, Painter, Palette, Rect, Shadow, Shape, Stroke,
    TextStyle, Vec2,
};

use super::geom::{Geom, SIDES};
use super::screen::Colors;
use super::KoenigseggGyro;
use crate::common::face_light;

/// Where the sprites lie, in local px round the frame's pivot (the recipe's `sprites`).
const METER: [f32; 4] = [-608.0, -108.0, 266.0, 216.0];
const FRAME: [f32; 4] = [-388.0, -274.0, 776.0, 604.0];
const RING: [f32; 4] = [-256.0, 205.0, 512.0, 80.0];
/// The G-meter's middle, where the pendulum hangs, and the side of the pendulum's sprite.
const HANG: Vec2 = Vec2 { x: -500.0, y: 0.0 };
const PENDULUM: f32 = 144.0;
/// The pendulum's bar.
const BAR: Vec2 = Vec2 { x: 16.0, y: 132.0 };

/// The level line the metal ends on, and where it begins to run out.
const FLOOR: f32 = 285.0;
const FADE: f32 = 258.0;
/// Half the frame's width, with its edge pixel.
const HALF: f32 = 380.0;
/// How far the frame's picture reaches under the glass, where nothing of it shows.
const UNDER: f32 = 3.0;

/// The hub's ring: its middle, and the line on its polished shoulder that is steep enough (47 to 60
/// degrees) to look down on the screen, 9.5 to 10.7 px inside the ring's outline.
const RING_AT: Vec2 = Vec2 { x: 0.0, y: 669.0 };
const RING_R: f32 = 448.0;
const SHOULDER: f32 = RING_R - 10.1;
const SHOULDER_WIDE: f32 = 1.2;
/// The share of the screen's light that the shoulder gives back. Real chrome mirrors over half of it,
/// but no glint on the metal may pass 0.35 (Lead · Design, 2026-12-22), a white cell's neither.
const CHROME: f32 = 0.34;

/// The light's rest key and the swing to the outer ones (degrees).
const REST_DEG: f32 = -135.0;
const SWING_DEG: f32 = 25.0;
/// How far the room turns with the light between two pictures of the frame (the recipe's `SLIDE`,
/// degrees).
const SLIDE_DEG: f32 = 3.0;
/// The pendulum's first picture and the step to the next (the recipe's `TURNS`, degrees).
const TURN_DEG: [f32; 2] = [-70.0, 35.0];

/// 95th percentile and brightest light of each part as rendered: the highest reading over its three
/// pictures, by the plate gate (this dash's `ASSETS.md`) and by the pre-check, whichever is stricter.
const METER_LIGHT: [f32; 2] = [0.254, 0.305];
const FRAME_LIGHT: [f32; 2] = [0.172, 0.309];
const RING_LIGHT: [f32; 2] = [0.195, 0.266];

/// The renders of each part. A set counts only when it is whole.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub(super) struct Art {
    meter: Option<[ImageId; 3]>,
    pendulum: Option<[ImageId; 5]>,
    frame: Option<[ImageId; 3]>,
    ring: Option<[ImageId; 3]>,
}

impl Art {
    pub fn load(setup: &mut Setup<'_>) -> Self {
        Self {
            meter: load_set(setup, "meter"),
            pendulum: load_set(setup, "pendulum"),
            frame: load_set(setup, "frame"),
            ring: load_set(setup, "ring"),
        }
    }
}

/// `<name>_0.png` and on, if all of them are there.
fn load_set<const N: usize>(setup: &mut Setup<'_>, name: &str) -> Option<[ImageId; N]> {
    let ids: Vec<ImageId> = (0..N).map_while(|i| load(setup, &format!("{name}_{i}.png"))).collect();
    ids.try_into().ok()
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

/// Two pictures of a set, and how far the light has gone from the first to the second.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Mix {
    pair: [usize; 2],
    share: f32,
}

impl Mix {
    /// Between the rest key (picture 0) and an outer one: 1 at a `swing` of -1, 2 at a swing of 1.
    fn key(swing: f32) -> Self {
        let swing = super::finite(swing).clamp(-1.0, 1.0);
        Self {
            pair: [0, if swing < 0.0 { 1 } else { 2 }],
            share: swing.abs(),
        }
    }

    /// The frame's pictures while the light has `turned` from its rest key and the frame leans by
    /// `lean` (degrees). A part turned one way under a still light is the light turned the other way,
    /// so the room stays where it is.
    fn leaning(turned: f32, lean: f32) -> Self {
        Self::key(turned / SWING_DEG - lean / SLIDE_DEG)
    }

    /// Between the two pictures on either side of the pendulum's turn.
    fn turn(deg: f32) -> Self {
        let at = ((super::finite(deg) - TURN_DEG[0]) / TURN_DEG[1]).clamp(0.0, 4.0);
        let first = (at as usize).min(3);
        Self {
            pair: [first, first + 1],
            share: at - first as f32,
        }
    }

    /// Lays the two pictures over `rect`, each cut to its own `parts`, at `level` of their light. The
    /// first covers what lies below and the second only adds its light, so nothing shines through while
    /// one turns into the other.
    fn lay<const N: usize>(self, p: &mut Painter<'_>, set: &[ImageId; N], rect: Rect, parts: [&[Rect]; 2], level: f32) {
        for (i, share, cover) in [(0, 1.0 - self.share, 1.0), (1, self.share, 0.0)] {
            let light = level * share;
            let Some(image) = set.get(self.pair[i]) else { continue };
            if cover == 0.0 && light < 0.002 {
                continue;
            }
            let tint = Color {
                r: light,
                g: light,
                b: light,
                a: cover,
            };
            let paint = ImagePaint::new(*image, rect).tint(tint);
            for part in parts[i] {
                p.fill(&Shape::rect(*part), paint);
            }
        }
    }
}

/// The frame's picture round the glass: above it, below it, left and right. The two pictures of a mix
/// meet differently: the first covers, so its parts overlap by a pixel and leave no seam when the
/// frame turns; the second adds light, so its parts only touch.
fn round_the_glass(glass: Rect) -> [[Rect; 4]; 2] {
    let all = rect(FRAME);
    let (hole, end) = (glass.expand(-UNDER), all.max);
    [1.0, 0.0].map(|lap| {
        [
            Rect::from_points(all.min, vec2(end.x, hole.min.y)),
            Rect::from_points(vec2(all.min.x, hole.max.y), end),
            Rect::from_points(vec2(all.min.x, hole.min.y - lap), vec2(hole.min.x, hole.max.y + lap)),
            Rect::from_points(vec2(hole.max.x, hole.min.y - lap), vec2(end.x, hole.max.y + lap)),
        ]
    })
}

/// The feet of the legs between the fade's first line and the floor, for a frame turned by `angle`:
/// level lines between the frame's two outer edges.
fn feet(angle: f32) -> [Vec2; 4] {
    let (s, c) = angle.sin_cos();
    let at = |side: f32, y: f32| {
        let down = (y - side * HALF * s) / c;
        vec2(side * HALF * c - down * s, y)
    };
    [at(-1.0, FADE), at(1.0, FADE), at(1.0, FLOOR), at(-1.0, FLOOR)]
}

/// The driver's own name for the crown, where the car carries the model's: not while the panel under
/// the band shows it already.
fn crown_name(logo: &Logo) -> Option<&str> {
    let name = logo.custom_name.trim();
    let brand = logo.image.is_some() || !logo.brand_name.trim().is_empty();
    (logo.zone == LogoZone::Brand && brand && !name.is_empty()).then_some(name)
}

/// Where the ring's shoulder shows what stands `x` px beside the middle of the screen (radians from the
/// top of the ring).
fn on_shoulder(x: f32) -> f32 {
    (x / SHOULDER).clamp(-1.0, 1.0).asin()
}

fn rect([x, y, w, h]: [f32; 4]) -> Rect {
    Rect::from_xywh(x, y, w, h)
}

impl KoenigseggGyro {
    /// How far the light has swung from its rest key, from one outer key (-1) to the other (1).
    pub(super) fn swing(&self) -> f32 {
        super::finite((self.light.angle().to_degrees() - REST_DEG) / SWING_DEG).clamp(-1.0, 1.0)
    }

    /// The metal behind the glass and round it, on the frame's pivot.
    pub(super) fn draw_hardware(&self, p: &mut Painter<'_>, g: &Geom) {
        let light = self.light.angle();
        let turned = light.to_degrees() - REST_DEG;
        let still = Mix::key(self.swing());
        self.draw_meter(p, still, light);
        self.draw_frame(p, g, turned);
        let level = face_light::metal(self.face, RING_LIGHT[0], RING_LIGHT[1]);
        match &self.art.ring {
            Some(set) => still.lay(p, set, rect(RING), [&[rect(RING)]; 2], level),
            None => fallback_ring(p, &self.palette),
        }
        self.mirror_screen(p, g);
    }

    /// The ring's shoulder looks down on the screen over it: the speed's tile and the POWER and BOOST
    /// cells, lit ones included, drawn together into a line (photo 02).
    fn mirror_screen(&self, p: &mut Painter<'_>, g: &Geom) {
        let c = Colors::new(&self.palette, self.face, g);
        let Some(fan) = g.fans[0] else { return };
        p.scoped(|p| {
            p.set_blend(BlendMode::Add);
            let mut line = |from: f32, to: f32, color: Color| {
                if to > from {
                    let start = from - core::f32::consts::FRAC_PI_2;
                    let arc = Shape::arc(RING_AT, SHOULDER, SHOULDER_WIDE, start, to - from, Cap::Butt);
                    p.fill(&arc, color.intensity(CHROME));
                }
            };
            let tile = on_shoulder(g.speed_tile.outer);
            line(-tile, tile, c.tile);
            let light = self.cell_light(c.ink);
            let across = |deg: f32| on_shoulder(fan.r[1] * deg.to_radians().sin());
            let (foot, top) = (across(fan.foot), across(g.fan_top));
            for (side, share) in SIDES
                .into_iter()
                .zip([self.motion.power.share(), self.motion.boost.share()])
            {
                let head = across(fan.foot - share * (fan.foot - g.fan_top));
                for (from, to, color) in [(foot, head, light), (head, top, c.fan)] {
                    if side > 0.0 {
                        line(from, to, color);
                    } else {
                        line(-to, -from, color);
                    }
                }
            }
        });
    }

    /// The G-meter: its housing, and the pendulum over the shadow it throws on the face.
    fn draw_meter(&self, p: &mut Painter<'_>, still: Mix, light: f32) {
        let level = face_light::metal(self.face, METER_LIGHT[0], METER_LIGHT[1]);
        match &self.art.meter {
            Some(set) => still.lay(p, set, rect(METER), [&[rect(METER)]; 2], level),
            None => fallback_meter(p, &self.palette),
        }
        let angle = self.motion.pendulum.angle();
        p.scoped(|p| {
            p.translate(HANG);
            p.rotate_about(angle, Vec2::ZERO);
            // Away from the key light, seen from the turned bar.
            let (s, c) = (light - angle).sin_cos();
            let bar = Shape::round_rect(Rect::from_center_size(Vec2::ZERO, BAR), 2.0);
            p.shadow(&bar, Shadow::new(vec2(-c, -s) * 3.0, 2.5, Color::BLACK.fade(0.5)));
            let all = Rect::from_center_size(Vec2::ZERO, Vec2::splat(PENDULUM));
            match &self.art.pendulum {
                Some(set) => Mix::turn(angle.to_degrees()).lay(p, set, all, [&[all]; 2], level),
                None => fallback_pendulum(p, &self.palette),
            }
        });
    }

    /// The frame at its turn, cut level at the floor, with the driver's name in its crown.
    fn draw_frame(&self, p: &mut Painter<'_>, g: &Geom, turned: f32) {
        let angle = self.motion.frame.angle();
        p.scoped(|p| {
            p.clip(
                Rect::from_points(vec2(g.bounds.min.x, g.bounds.min.y), vec2(g.bounds.max.x, FLOOR)),
                0.0,
            );
            p.scoped(|p| {
                p.rotate_about(angle, Vec2::ZERO);
                match &self.art.frame {
                    Some(set) => {
                        let parts = round_the_glass(g.glass);
                        let level = face_light::metal(self.face, FRAME_LIGHT[0], FRAME_LIGHT[1]);
                        let mix = Mix::leaning(turned, angle.to_degrees());
                        mix.lay(p, set, rect(FRAME), [&parts[0], &parts[1]], level);
                    }
                    None => fallback_frame(p, &self.palette, g),
                }
                if let Some(name) = crown_name(&self.logo) {
                    self.engrave(p, name);
                }
            });
            let out = [0.0, 0.156, 0.5, 0.844, 1.0];
            let ramp = out
                .iter()
                .enumerate()
                .fold(Gradient::linear(vec2(0.0, FADE), vec2(0.0, FLOOR)), |ramp, (i, k)| {
                    ramp.stop(i as f32 * 0.25, Color::BLACK.fade(*k))
                });
            p.fill(&Shape::Polygon { points: &feet(angle) }, ramp);
        });
    }

    /// `name` cut into the crown: dark in the cut, its lower edge catching the light.
    fn engrave(&self, p: &mut Painter<'_>, name: &str) {
        const WIDEST: f32 = 440.0;
        const CAP: f32 = 20.0;
        let mut style = TextStyle::new(self.faces.wide, CAP);
        style.tracking = 0.065;
        let wide = p.measure(name, &style).width;
        if wide > WIDEST {
            style.cap = CAP * WIDEST / wide;
        }
        for (dy, color) in [
            (-1.2, Color::BLACK),
            (1.3, self.palette.roles.ink.intensity(0.22)),
            (0.0, self.palette.roles.ink.intensity(0.003)),
        ] {
            p.text(vec2(0.0, -228.0 + dy), name, &style.paint(color));
        }
    }
}

/// The G-meter's housing without its render.
fn fallback_meter(p: &mut Painter<'_>, pal: &Palette) {
    let ink = pal.roles.ink;
    p.fill(&Shape::circle(HANG, 100.0), ink.intensity(0.02));
    p.stroke(&Shape::circle(HANG, 100.0), ink.intensity(0.15), Stroke::rim_px(2.0));
    p.fill(&Shape::circle(HANG, 66.0), pal.accent.intensity(0.15));
}

/// The pendulum without its render, hanging straight from the origin.
fn fallback_pendulum(p: &mut Painter<'_>, pal: &Palette) {
    let ink = pal.roles.ink;
    p.fill(
        &Shape::round_rect(Rect::from_center_size(Vec2::ZERO, BAR), 2.0),
        ink.intensity(0.22),
    );
    p.fill(&Shape::line(vec2(-64.0, 0.0), vec2(64.0, 0.0), 2.0), Color::BLACK);
    p.fill(&Shape::circle(Vec2::ZERO, 7.0), ink.intensity(0.06));
}

/// The frame without its render: a dark body with a thin bright edge, its legs run on under the floor.
fn fallback_frame(p: &mut Painter<'_>, pal: &Palette, g: &Geom) {
    let ink = pal.roles.ink;
    let body = Shape::round_rect(
        Rect::from_points(vec2(1.0 - HALF, -266.0), vec2(HALF - 1.0, 340.0)),
        34.0,
    );
    p.fill(&body, ink.intensity(0.006));
    p.stroke(&body, ink.intensity(0.15), Stroke::rim_px(2.0));
    let lip = Shape::round_rect(g.glass.expand(11.0), g.corner_r + 8.0);
    p.stroke(&lip, ink.intensity(0.10), Stroke::rim_px(1.5));
}

/// The top of the hub's ring without its render.
fn fallback_ring(p: &mut Painter<'_>, pal: &Palette) {
    p.scoped(|p| {
        p.clip(rect(RING), 0.0);
        let ring = Shape::circle(RING_AT, RING_R);
        p.fill(&ring, pal.roles.ink.intensity(0.012));
        p.stroke(&ring, pal.roles.ink.intensity(0.15), Stroke::rim_px(2.0));
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::clusters::koenigsegg_gyro::geom::FULL;

    #[test]
    fn a_light_between_two_keys_mixes_them_and_no_third() {
        for (swing, pair, share) in [
            (0.0, [0, 2], 0.0),
            (-1.0, [0, 1], 1.0),
            (0.5, [0, 2], 0.5),
            (7.0, [0, 2], 1.0),
        ] {
            assert_eq!(Mix::key(swing), Mix { pair, share }, "{swing}");
        }
        assert_eq!(Mix::key(f32::NAN).share, 0.0);
    }

    #[test]
    fn the_screen_in_the_ring_stays_under_the_glints_cap() {
        // White is the brightest a cell can be; the shoulder itself is nearly black there (0.004).
        assert!(Color::WHITE.intensity(CHROME).luminance() + 0.004 <= 0.35);
    }

    /// The room turns by [`SLIDE_DEG`] between the frame's pictures. Drawn at the frame's lean it must
    /// stand still for the eye while the light does, and swing no further than the pictures do.
    #[test]
    fn the_room_stands_still_while_the_frame_leans() {
        let seen = |turned: f32, lean: f32| {
            let room = [0.0, -SLIDE_DEG, SLIDE_DEG];
            let mix = Mix::leaning(turned, lean);
            room[mix.pair[0]] * (1.0 - mix.share) + room[mix.pair[1]] * mix.share + lean
        };
        for lean in [-3.0_f32, -1.0, 0.0, 2.0, 3.0] {
            assert!(seen(0.0, lean).abs() < 1e-5, "{lean}");
        }
        // The pictures end a degree before the frame's stops.
        for lean in [-4.0_f32, 4.0] {
            assert!((seen(0.0, lean) - lean.signum()).abs() < 1e-5, "{lean}");
        }
        for (turned, lean, room) in [
            (25.0, 0.0, 3.0),
            (-25.0, 0.0, -3.0),
            (12.5, 1.0, 1.5),
            (-12.5, -1.0, -1.5),
        ] {
            assert!((seen(turned, lean) - room).abs() < 1e-5, "{turned}, {lean}");
        }
    }

    #[test]
    fn the_pendulum_always_lies_between_two_of_its_pictures() {
        for (deg, pair, share) in [
            (0.0, [2, 3], 0.0),
            (-70.0, [0, 1], 0.0),
            (-52.5, [0, 1], 0.5),
            (70.0, [3, 4], 1.0),
            (200.0, [3, 4], 1.0),
        ] {
            let mix = Mix::turn(deg);
            assert_eq!(mix.pair, pair, "{deg}");
            assert!((mix.share - share).abs() < 1e-5, "{deg}: {mix:?}");
        }
        // No jump where one pair hands over to the next.
        for i in 0..1400 {
            let at = |deg: f32| {
                let m = Mix::turn(deg);
                m.pair[0] as f32 + m.share
            };
            let deg = -70.0 + i as f32 * 0.1;
            assert!((at(deg + 0.1) - at(deg)).abs() < 0.004, "{deg}");
        }
    }

    #[test]
    fn the_frames_parts_leave_no_gap_and_only_the_glass_out() {
        let [cover, add] = round_the_glass(FULL.glass);
        let inside = |r: &Rect, q: Vec2| q.x > r.min.x && q.x < r.max.x && q.y > r.min.y && q.y < r.max.y;
        let all = rect(FRAME);
        for y in 0..604 {
            for x in (0..776).step_by(5) {
                let q = all.min + vec2(x as f32 + 0.5, y as f32 + 0.5);
                let hole = q.x.abs() < 317.0 && q.y.abs() < 189.0;
                let count = |parts: &[Rect; 4]| parts.iter().filter(|r| inside(r, q)).count();
                assert_eq!(count(&add), usize::from(!hole), "{q:?}");
                assert!(count(&cover) >= usize::from(!hole), "{q:?}");
            }
        }
        // What the hole leaves out lies under the glass, its rounded corners included.
        let corner = UNDER.hypot(UNDER) - FULL.corner_r * (core::f32::consts::SQRT_2 - 1.0);
        assert!(corner > 0.5, "{corner}");
    }

    #[test]
    fn the_feet_end_level_and_as_wide_as_the_legs() {
        for deg in [-4.0_f32, 0.0, 4.0] {
            let a = deg.to_radians();
            let [l0, r0, r1, l1] = feet(a);
            assert_eq!([l0.y, r0.y, r1.y, l1.y], [FADE, FADE, FLOOR, FLOOR]);
            // Turned back, all four lie on the frame's outer edges.
            for (q, side) in [(l0, -1.0), (r0, 1.0), (r1, 1.0), (l1, -1.0)] {
                let x = q.x * a.cos() + q.y * a.sin();
                assert!((x - side * HALF).abs() < 1e-2, "{deg}: {q:?}");
            }
        }
    }

    #[test]
    fn the_crown_carries_the_name_only_while_the_panel_does_not() {
        let logo = |zone, brand: &str, name: &str| Logo {
            zone,
            brand_name: brand.to_owned(),
            custom_name: name.to_owned(),
            ..Logo::default()
        };
        assert_eq!(crown_name(&logo(LogoZone::Brand, "Koenigsegg", " TJX ")), Some("TJX"));
        for (zone, brand, name) in [
            (LogoZone::Name, "Koenigsegg", "TJX"),
            (LogoZone::Both, "Koenigsegg", "TJX"),
            (LogoZone::Brand, "", "TJX"),
            (LogoZone::Brand, "Koenigsegg", "  "),
        ] {
            assert_eq!(crown_name(&logo(zone, brand, name)), None, "{zone:?} {brand} {name}");
        }
    }
}
