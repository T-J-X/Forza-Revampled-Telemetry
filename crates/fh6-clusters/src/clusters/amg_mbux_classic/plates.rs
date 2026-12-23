//! AmgMbuxClassic's display, and the two needles that stand over it.
//!
//! The display is a still made by `tools/asset-forge` (`recipes/amg_mbux_classic.rs`), one texel per
//! 4K px: a metal frame, the black glass with the landscape behind it, and for each dial a machined rim
//! with a well under it. A second still holds the same without the frame. A needle and the light it
//! throws on its dial are two more, at twice the size because they turn, and in white because their
//! colour is the palette's. A file that is missing is drawn plainly.

use super::draw::{band, ramp, thin, turned, upright, STOPS};
use super::geom::*;
use super::AmgMbuxClassic;
use fh6_kit::cluster::Setup;
use fh6_kit::color::linear_to_srgb;
use fh6_kit::{vec2, BlendMode, Color, Glow, Gradient, ImageId, ImagePaint, Painter, Rect, Shape, Vec2};

/// The folder under `assets/`.
const DIR: &str = "clusters/amg_mbux_classic";

/// Where the display lies round the cockpit anchor (4K px).
const DISPLAY: Rect = Rect {
    min: Vec2::new(-720.0, -320.0),
    max: Vec2::new(720.0, 240.0),
};
/// Where the needle and its light lie round a dial's centre while the needle points up. The needle in
/// its file ends over the face; it is drawn a tenth longer, so that its point reaches the rim's lip.
const NEEDLE: Rect = px(-8.0, -230.0, 16.0, 150.6);
const LIGHT: Rect = px(-110.0, -236.0, 220.0, 176.0);
/// How bright the two are drawn, over the light in their files.
const NEEDLE_LEVEL: f32 = 1.35;
const LIGHT_LEVEL: f32 = 1.0;

/// The clear pane lights the upper half of a face, this many degrees to each side; its light where the
/// fine lines run (the median, measured on both faces).
pub(super) const GLASS_END: f32 = 88.0;
const GLASS: f32 = 0.012;

/// The glow of the blade on what is round it: how far it spreads (dial units) and its light at the
/// blade. Its white core makes it paler than the blade itself. It ends over the face, because the car
/// shows no glow outside its ring.
const HALO: [[f32; 2]; 2] = [[5.9, 0.105], [15.0, 0.026]];
const HALO_OUT: f32 = 196.5;
/// The width of the white core where the needle begins to show and at its tip (dial units).
const CORE_WIDTH: [f32; 2] = [1.0, 1.75];
/// The star at its point: its white (how far out in dial units, at which board opacity), which has the
/// size and the soft edge it has on photos 01 and 02, and its level flare, how far to each side and how
/// strong. The flare lies between those of the two photos, which their cameras made.
const STAR: [[f32; 2]; 7] = [
    [0.0, 1.0],
    [1.5, 1.0],
    [2.25, 0.906],
    [3.0, 0.735],
    [3.75, 0.485],
    [4.7, 0.22],
    [STAR_R, 0.0],
];
const STAR_R: f32 = 5.6;
/// The red round it: the disc it comes from, its light, and how far it spreads (dial units), both fitted
/// to the board's blurred disc.
const STAR_RED: [f32; 3] = [2.9, 0.456, 2.16];
const FLARE: f32 = 26.0;
const FLARE_LIGHT: f32 = 0.55;
/// The needle stands above its dial, so its shadow falls away from the film's key light: how far (dial
/// units) and which way (board degrees), how soft and how dark it is.
const SHADOW: f32 = 19.2;
const SHADOW_TO: f32 = 135.0;
const SHADOW_SOFT: f32 = 3.1;
const SHADOW_DARK: f32 = 0.33;
/// The needle's red in the polished lip of its rim, measured on the car's ring: how far it reaches to
/// each side (degrees), its light beside the needle, and how that dies away (the angle, its share).
const RED_REACH: f32 = 22.0;
const RED_LIGHT: f32 = 0.64;
const RED_FALL: [[f32; 2]; 4] = [[3.0, 0.955], [8.0, 0.707], [14.0, 0.293], [RED_REACH, 0.0]];
/// It lies between these two radii, and narrows to the outer one at its ends. The lip's own light goes
/// on in a thin line past it, which takes a share of the red.
const RED_IN: f32 = 217.2 / K;
const RED_OUT: f32 = 221.4 / K;
const RED_NARROW: f32 = 3.8 / K;
const LINE_WIDE: f32 = 1.0 / K;
const LINE_RED: f32 = 0.55;
/// How much of the lip's own light the red takes away where it is strong.
const RED_COVER: f32 = 0.90;
/// Points along each side of the red.
const RED_POINTS: usize = 13;

/// `x`, `y`, width and height in 4K px round a dial's centre, in the dial's units.
const fn px(x: f32, y: f32, w: f32, h: f32) -> Rect {
    Rect {
        min: Vec2::new(x / K, y / K),
        max: Vec2::new((x + w) / K, (y + h) / K),
    }
}

/// The stills whose files are there.
#[derive(Debug, Clone, Copy, Default)]
pub(super) struct Plates {
    framed: Option<ImageId>,
    open: Option<ImageId>,
    needle: Option<ImageId>,
    light: Option<ImageId>,
}

impl Plates {
    pub fn load(setup: &mut Setup<'_>) -> Self {
        let mut load = |name: &str| -> Option<ImageId> {
            let path = setup.assets?.join(DIR).join(name);
            if !path.is_file() {
                return None;
            }
            match setup.images.load_file(setup.device, setup.queue, &path, None) {
                Ok(id) => Some(id),
                Err(e) => {
                    // The plain drawing takes over; say why once, at start-up.
                    tracing::warn!("AmgMbuxClassic: {name} did not load ({e}); drawing without it");
                    None
                }
            }
        };
        Self {
            framed: load("plate.png"),
            open: load("plate_open.png"),
            needle: load("needle.png"),
            light: load("glow.png"),
        }
    }

    /// The display's still, with the outside frame or without it.
    fn display(&self, frame: bool) -> Option<ImageId> {
        if frame {
            self.framed
        } else {
            self.open
        }
    }

    /// The light of the glass under the fine lines, or none where the faces are drawn plainly.
    pub fn glass(&self, frame: bool) -> f32 {
        self.display(frame).map_or(0.0, |_| GLASS)
    }
}

impl AmgMbuxClassic {
    /// The display: the dials' faces in their wells and the page's picture between them, all of it behind
    /// one glass in a metal frame, or without that frame. It rests under Face light's lowest caps as it
    /// is, which the recipe measures, so no choice dims it.
    pub(super) fn draw_display(&self, p: &mut Painter<'_>) {
        if let Some(still) = self.plates.display(self.housing) {
            p.image(DISPLAY, still);
            return;
        }
        let ink = &self.inks;
        if self.housing {
            let slab = Rect::from_xywh(-712.0, -312.0, 1424.0, 544.0);
            p.fill(&Shape::round_rect(slab, 36.0), ink.black.with_alpha(0.92));
        }
        for centre in [SPEEDO, TACH] {
            p.scoped(|p| {
                p.translate(centre);
                p.scale(K);
                let face = Gradient::radial(Vec2::ZERO, FACE_R)
                    .stop(0.55, ink.black)
                    .stop(1.0, ink.hairline.intensity(0.006));
                p.fill(&Shape::circle(Vec2::ZERO, FACE_R), face);
                p.fill(&band(RIM_R - 7.0, RIM_R, -180.0, 180.0), ink.live.intensity(0.05));
            });
        }
    }

    /// What a needle at `deg` does to its dial: the light it throws on the face, on the well's wall and in
    /// the polished lip over its tip, its shadow, and the glow of its blade. All of it lies over the
    /// hairlines and under everything else that is live. `level` is the share of its light that shows.
    pub(super) fn draw_needle_light(&self, p: &mut Painter<'_>, deg: f32, level: f32) {
        let ink = &self.inks;
        turned(p, deg, |p| {
            p.scoped(|p| {
                p.set_blend(BlendMode::Add);
                if let Some(light) = self.plates.light {
                    let paint = ImagePaint::new(light, LIGHT).tint(ink.lit.fade(LIGHT_LEVEL * level));
                    p.fill(&Shape::rect(LIGHT), paint);
                }
                for [sigma, light] in HALO {
                    let blade = upright(0.0, NEEDLE_IN, HALO_OUT, 1.0, 1.0);
                    p.glow(&blade, along_the_blade(ink.haze.fade(light * level)), spread(sigma));
                }
            });
            let [from, to] = red_from_to(deg);
            p.fill(
                &Shape::Polygon {
                    points: &red_shape(from, to),
                },
                red_paint(ink.lit, level, RED_COVER),
            );
            p.scoped(|p| {
                p.set_blend(BlendMode::Add);
                let line = band(RED_OUT, RED_OUT + LINE_WIDE, from, to);
                p.fill(&line, red_paint(ink.lit, LINE_RED * level, 0.0));
            });
            p.translate(polar(SHADOW, SHADOW_TO - deg));
            let blade = upright(0.0, NEEDLE_IN, shadow_end(deg), 0.5, 0.5);
            let shade = along_the_blade(ink.black.with_alpha(SHADOW_DARK));
            p.glow(&blade, shade, spread(SHADOW_SOFT));
        });
    }

    /// The needle: a blade of glowing acrylic with a white core, and a star at its point. Over a lit
    /// block it stands in a black key line.
    pub(super) fn draw_needle(&self, p: &mut Painter<'_>, deg: f32, keyed: bool) {
        let ink = &self.inks;
        turned(p, deg, |p| {
            if keyed {
                p.fill(&upright(0.0, ZONE_IN - 1.0, ZONE_OUT + 1.0, 10.0, 10.0), ink.black);
            }
            match self.plates.needle {
                Some(needle) => {
                    let body = ImagePaint::new(needle, NEEDLE).tint(ink.lit.intensity(NEEDLE_LEVEL));
                    p.fill(&Shape::rect(NEEDLE), body);
                }
                None => p.fill(
                    &upright(0.0, NEEDLE_IN, NEEDLE_OUT, 6.6, 3.8),
                    along_the_blade(ink.lit.intensity(0.4)),
                ),
            }
            // The core pales inwards more slowly than the blade shows, over the whole of its length.
            let hot = ramp(ink.core, NEEDLE_IN, NEEDLE_OUT, 0.0, |t| {
                linear_to_srgb(t * t * (3.0 - 2.0 * t))
            });
            p.fill(
                &upright(0.0, NEEDLE_IN, NEEDLE_OUT - 1.2, CORE_WIDTH[0], CORE_WIDTH[1]),
                hot,
            );
        });
        self.draw_star(p, deg);
    }

    /// The star at a needle's point. Its flare keeps level, as the camera sees it on the car.
    fn draw_star(&self, p: &mut Painter<'_>, deg: f32) {
        let ink = &self.inks;
        p.scoped(|p| {
            p.translate(polar(NEEDLE_OUT - 1.0, deg));
            let [disc, light, sigma] = STAR_RED;
            p.glow(&Shape::circle(Vec2::ZERO, disc), ink.lit.fade(light), spread(sigma));
            // It fades evenly from the middle to both of its ends.
            let half = vec2(FLARE, 0.0);
            let flare = (0..STOPS).fold(Gradient::radial(Vec2::ZERO, half.x), |g, i| {
                let t = i as f32 / (STOPS - 1) as f32;
                g.stop(t, thin(ink.star, FLARE_LIGHT * (1.0 - t)))
            });
            p.fill(&Shape::line(-half, half, 1.2), flare);
            let white = STAR.iter().fold(Gradient::radial(Vec2::ZERO, STAR_R), |g, [r, light]| {
                g.stop(r / STAR_R, thin(ink.star, *light))
            });
            p.fill(&Shape::circle(Vec2::ZERO, STAR_R), white);
        });
    }
}

/// `color` along a needle that points up, as its sprite shows: nothing where it begins, all of it 56
/// units on.
fn along_the_blade(color: Color) -> Gradient {
    ramp(color, NEEDLE_IN, NEEDLE_IN + 56.0, 0.0, |t| linear_to_srgb(t.powf(1.3)))
}

/// A soft light (or dark) round a shape and over it.
pub(super) fn spread(sigma: f32) -> Glow {
    Glow {
        sigma,
        intensity: 1.0,
        fill_inside: true,
    }
}

/// How far to each side of a needle at `deg` its red runs along the rim: to the small gauge at most.
fn red_from_to(deg: f32) -> [f32; 2] {
    let end = GAUGE_RIGHT - SLOT;
    [(-end - deg).max(-RED_REACH), (end - deg).min(RED_REACH)]
}

/// The outline of that red for a needle that points up, along its outer side and back along its inner.
fn red_shape(from: f32, to: f32) -> [Vec2; 2 * RED_POINTS] {
    std::array::from_fn(|i| {
        let back = i >= RED_POINTS;
        let step = if back { 2 * RED_POINTS - 1 - i } else { i };
        let deg = from + (to - from) * step as f32 / (RED_POINTS - 1) as f32;
        let r = if back {
            RED_IN + RED_NARROW * (deg / RED_REACH).powi(2)
        } else {
            RED_OUT
        };
        polar(r, deg)
    })
}

/// The red along the rim for a needle that points up: `color` at the share `level` of [`RED_LIGHT`],
/// which covers up to `cover` of what is under it.
fn red_paint(color: Color, level: f32, cover: f32) -> Gradient {
    let sides = RED_FALL.iter().rev().map(|[deg, share]| (-deg, share));
    let along = sides.chain(RED_FALL.iter().map(|[deg, share]| (*deg, share)));
    along.fold(Gradient::conic(Vec2::ZERO, kit_angle(-RED_REACH)), |g, (deg, share)| {
        let a = cover * level * (share / RED_FALL[1][1]).min(1.0);
        let ink = color.fade(RED_LIGHT * level * share);
        g.stop((deg + RED_REACH) / 360.0, Color { a, ..ink })
    })
}

/// How far out along a needle at `deg` its shadow may run, so that the shadow of its tip still falls on
/// the face, which ends at the foot of the well.
fn shadow_end(deg: f32) -> f32 {
    let last = FACE_R - SHADOW_SOFT;
    let along = SHADOW * (SHADOW_TO - deg).to_radians().cos();
    let end = (along * along + last * last - SHADOW * SHADOW).max(0.0).sqrt() - along;
    end.min(NEEDLE_OUT)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The needle's shadow falls down and to the right, and its end stays on the face.
    #[test]
    fn a_needles_shadow_stays_on_its_face() {
        let away = polar(SHADOW, SHADOW_TO);
        assert!(away.x > 13.0 && away.y > 13.0);
        let mut deg = A0;
        while deg <= A0 + SWEEP {
            let end = polar(shadow_end(deg), deg) + away;
            assert!(end.length() <= FACE_R - SHADOW_SOFT + 1e-2, "{deg}: {}", end.length());
            assert!(shadow_end(deg) > 170.0, "{deg}: {}", shadow_end(deg));
            deg += 1.0;
        }
    }

    /// The needle's red lies in the lip of the rim, between the well and the turned land, is widest at
    /// the needle, and ends where the small gauge begins.
    #[test]
    fn a_needles_red_hugs_the_rim() {
        const {
            assert!(RED_IN > FACE_R && RED_OUT + LINE_WIDE < RIM_R && RED_IN + RED_NARROW < RED_OUT);
        }
        for deg in [A0, -60.0, 0.0, 44.0, A0 + SWEEP] {
            let [from, to] = red_from_to(deg);
            assert!(from < -10.0 && to > 10.0 && to - from <= 2.0 * RED_REACH, "{deg}");
            assert!(deg + from > -GAUGE_RIGHT && deg + to < GAUGE_RIGHT, "{deg}");
            let outline = red_shape(from, to);
            for i in 0..RED_POINTS {
                let (outer, inner) = (outline[i].length(), outline[2 * RED_POINTS - 1 - i].length());
                assert!((outer - RED_OUT).abs() < 1e-2 && inner < outer && inner > RED_IN - 1e-2);
            }
        }
        let at_top = red_shape(-RED_REACH, RED_REACH);
        let wide = |i: usize| at_top[i].length() - at_top[2 * RED_POINTS - 1 - i].length();
        assert!(wide(RED_POINTS / 2) > 3.9 && wide(0) < 0.5 && wide(RED_POINTS - 1) < 0.5);
    }

    /// It dies away as on the car's ring. The four numbers are the means of both dials on photos 01 and
    /// 02, as shares of the light 3 degrees off the needle.
    #[test]
    fn a_needles_red_dies_away_as_on_the_car() {
        let red = red_paint(Color::WHITE, 1.0, RED_COVER);
        let light = |deg: f32| red.sample((deg + RED_REACH) / 360.0).r;
        for (deg, share) in [(6.0, 0.87), (10.0, 0.60), (15.0, 0.22), (20.0, 0.03)] {
            for side in [-deg, deg] {
                let is = light(side) / light(3.0);
                assert!((is - share).abs() < 0.07, "{side}: {is} for {share}");
            }
        }
        assert!(light(-RED_REACH) < 1e-3 && light(RED_REACH) < 1e-3 && light(90.0) < 1e-3);
    }

    /// The stills cover what they are meant to: the whole envelope, the whole needle, and its light as
    /// far as the rim.
    #[test]
    fn the_stills_cover_their_parts() {
        const {
            assert!(DISPLAY.min.x <= SPEEDO.x - RIM_R * K && DISPLAY.max.x >= TACH.x + RIM_R * K);
            assert!(NEEDLE.min.y < -NEEDLE_OUT && NEEDLE.max.y > -NEEDLE_IN);
            assert!(LIGHT.min.y < -RIM_R && LIGHT.max.y > -NEEDLE_IN);
            assert!(HALO_OUT < FACE_R && FACE_R < GAUGE_IN && GAUGE_OUT < RIM_R);
        }
    }

    /// A needle's point stands on the lip that it lights, and never on the small gauge.
    #[test]
    fn a_needles_point_stands_on_the_lip() {
        const {
            assert!(NEEDLE_OUT - 1.0 > RED_IN && NEEDLE_OUT - 1.0 < RED_OUT + LINE_WIDE);
            assert!(A0 + SWEEP + 10.0 < GAUGE_RIGHT);
        }
    }
}
