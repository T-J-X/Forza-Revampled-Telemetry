//! AmgMbuxClassic's plates, and the red light that falls on them.
//!
//! The dial faces, the ring and the centre page's picture are stills made by `tools/asset-forge`
//! (`recipes/amg_mbux_classic.rs`), one texel per 4K px, round a dial's centre or the cockpit
//! anchor. The car shows them on a screen, so their light stands still. A file that is missing is
//! drawn plainly.

use super::draw::{band, dyed, open, soft, thin, turned, upright, STOPS};
use super::geom::*;
use super::AmgMbuxClassic;
use crate::common::face_light;
use fh6_kit::cluster::Setup;
use fh6_kit::color::srgb_to_linear;
use fh6_kit::{vec2, Color, Gradient, ImageId, ImagePaint, Painter, Rect, Shape, Vec2};

/// The folder under `assets/`.
const DIR: &str = "clusters/amg_mbux_classic";

/// Where a face and a ring lie round a dial's centre, in 4K px.
const FACE: Rect = square(226.0);
const RING: Rect = square(233.0);
/// The ring's 95th percentile and its brightest highlight, measured on `ring.png` (its own light,
/// without its coverage).
const RING_P95: f32 = 0.624;
const RING_PEAK: f32 = 0.701;

/// The light of what lies under the needle's red light, by the degrees from twelve o'clock, alike on
/// both sides: the ring's two bands and the wall of the glass inside them. Measured on the plates;
/// the plain ring takes its light from here too.
const LAND: ByAngle = [(60.0, 0.60), (85.0, 0.255), (128.0, 0.23), (RING_END, 0.09)];
const CHAMFER: ByAngle = [(8.0, 0.52), (57.0, 0.45), (76.0, 0.10), (86.0, 0.008)];
const WALL: ByAngle = [(0.0, 0.068), (60.0, 0.045), (88.0, 0.016), (93.0, 0.002)];
type ByAngle = [(f32, f32); 4];
/// The glass lights the upper half of a face, this many degrees to each side; its light where the
/// fine lines run (the median, measured on both faces).
pub(super) const GLASS_END: f32 = 88.0;
const GLASS: f32 = 0.012;

/// The needle's red light: how far it reaches along the ring (degrees each way), and the pool on
/// the face round the needle's tip (its centre and its radius).
const HALO: f32 = 25.0;
const POOL_AT: f32 = 204.0;
const POOL_R: f32 = 62.0;
/// Half the angle the pool covers seen from the dial's centre, with a little to spare (degrees).
const POOL_SPAN: f32 = 18.0;
/// The star on the ring at the needle's tip.
const STAR_AT: f32 = 207.0;
/// Its wide red glow and its white core: blur, spread and opacity where the frame is open, and where
/// a pixel is covered. They are the board's two blurs (4 at 0.6, 2 at 0.9), fitted through the kit's
/// last step; for every share between, a straight mix of the two rows keeps within 8 of 255 levels.
const STAR_OPEN: [[f32; 3]; 2] = [[3.65, -1.32, 0.68], [1.79, -0.85, 0.83]];
const STAR_COVERED: [[f32; 3]; 2] = [[4.07, -5.0, 0.61], [2.12, -1.89, 1.0]];
/// Points along each side of the red crescent.
const CRESCENT: usize = 13;

const fn square(half: f32) -> Rect {
    Rect {
        min: Vec2::new(-half, -half),
        max: Vec2::new(half, half),
    }
}

/// Which dial.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Dial {
    Speed,
    Revs,
}

/// The plates whose files are there.
#[derive(Debug, Clone, Copy, Default)]
pub(super) struct Plates {
    face_speed: Option<ImageId>,
    face_revs: Option<ImageId>,
    ring: Option<ImageId>,
    land: Option<ImageId>,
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
            face_speed: load("face_speedo.png"),
            face_revs: load("face_tach.png"),
            ring: load("ring.png"),
            land: load("page_land.png"),
        }
    }
}

impl Plates {
    /// Whether the page's landscape is there.
    pub fn has_land(&self) -> bool {
        self.land.is_some()
    }

    /// The light of the glass under the fine lines, or none where the face is drawn plainly.
    pub fn glass(&self) -> f32 {
        if self.face_speed.is_some() {
            GLASS
        } else {
            0.0
        }
    }
}

impl AmgMbuxClassic {
    /// A dial's face with its glass, and the ring round it. In px round the dial's centre.
    pub(super) fn draw_dial(&self, p: &mut Painter<'_>, dial: Dial) {
        let ink = &self.inks;
        p.scoped(|p| {
            p.scale(K);
            self.draw_star_outside(p, dial);
        });
        let face = match dial {
            Dial::Speed => self.plates.face_speed,
            Dial::Revs => self.plates.face_revs,
        };
        match face {
            Some(face) => p.image(FACE, face),
            None => p.fill(
                &Shape::circle(Vec2::ZERO, FACE_R * K),
                Gradient::radial(Vec2::ZERO, FACE_R * K)
                    .stop(0.55, ink.black)
                    .stop(1.0, ink.hairline.intensity(0.006)),
            ),
        }
        let level = face_light::metal(self.face_light, RING_P95, RING_PEAK);
        match self.plates.ring {
            Some(ring) => {
                let paint = ImagePaint::new(ring, RING).tint(Color::WHITE.intensity(level));
                p.fill(&Shape::rect(RING), paint);
            }
            None => p.scoped(|p| {
                // Its two bands and how bright each is, by the degrees from 12 o'clock.
                p.scale(K);
                let lit = |stops: ByAngle| {
                    let stops = stops.map(|(a, l)| (a, ink.live.intensity(l * level)));
                    let (left, right) = (stops.iter().rev(), stops.iter());
                    left.map(|&(a, c)| (-a, c))
                        .chain(right.copied())
                        .fold(Gradient::conic(Vec2::ZERO, kit_angle(-RING_END)), |g, (a, c)| {
                            g.stop((a + RING_END) / 360.0, c)
                        })
                };
                p.fill(&band(RING_IN, RING_LAND, -RING_END, RING_END), lit(LAND));
                p.fill(&band(RING_LAND, RING_R, -RING_END, RING_END), lit(CHAMFER));
            }),
        }
    }

    /// The centre page's picture. The dials are drawn over its ends.
    pub(super) fn draw_page_ground(&self, p: &mut Painter<'_>) {
        if let Some(land) = self.plates.land {
            p.image(PAGE_LAND, land);
        }
    }

    /// The needle's red light: a pool on the face round its tip, the blade's own glow, and a
    /// crescent along the ring. It lies over the hairlines and under everything else that is live.
    /// `level` is the hairlines'.
    pub(super) fn draw_halo(&self, p: &mut Painter<'_>, deg: f32, level: f32) {
        let ink = &self.inks;
        turned(p, deg, |p| {
            let pool = Gradient::radial(vec2(0.0, -POOL_AT), POOL_R)
                .stop(0.0, thin(ink.lit, 0.34))
                .stop(0.45, thin(ink.red, 0.13))
                .stop(1.0, Color::TRANSPARENT);
            p.scoped(|p| {
                p.set_opacity(srgb_to_linear(level));
                p.fill(&band(POOL_AT - POOL_R, FACE_R, -POOL_SPAN, POOL_SPAN), pool);
            });
            let blade = upright(0.0, NEEDLE_OUT - 1.0, NEEDLE_IN + 24.0, 8.0, 8.0);
            soft(p, &blade, 2.72, -0.4, ink.red.fade(0.108));
            // The crescent: red on the glass's wall, against the ring's inner edge, and weaker on the
            // ring, where it dyes the metal.
            let glow = |color: Color, opacity: f32, power: f32, under: &ByAngle, light: f32| {
                (0..=6).fold(Gradient::conic(Vec2::ZERO, kit_angle(-HALO)), |g, i| {
                    let t = i as f32 / 6.0;
                    let near = 1.0 - (2.0 * t - 1.0).abs();
                    let under = light * at(under, deg + (2.0 * t - 1.0) * HALO);
                    g.stop(t * 2.0 * HALO / 360.0, dyed(color, opacity * near.powf(power), under))
                })
            };
            let [from, to] = reach(deg);
            if to > from {
                let points = &crescent([from, to]);
                p.fill(&Shape::Polygon { points }, glow(ink.red, 0.95, 0.75, &WALL, 1.0));
                let metal = face_light::metal(self.face_light, RING_P95, RING_PEAK);
                let land = glow(ink.lit, 0.45, 1.0, &LAND, metal);
                p.fill(&band(CRESCENT_OUT, RING_LAND, from, to), land);
                let chamfer = glow(ink.lit, 0.45, 1.0, &CHAMFER, metal);
                p.fill(&band(RING_LAND, RING_R, from, to), chamfer);
            }
        });
    }

    /// The white star where the needle meets the ring, as far as the dial reaches.
    pub(super) fn draw_star(&self, p: &mut Painter<'_>, deg: f32) {
        p.scoped(|p| {
            p.clip(square(RING_R), RING_R);
            self.star(p, deg, 1.0);
        });
    }

    /// The star's light beyond the ring, where the frame is open; the dial is drawn over the rest of
    /// it.
    fn draw_star_outside(&self, p: &mut Painter<'_>, dial: Dial) {
        let (deg, centre) = (
            self.points_at(dial),
            match dial {
                Dial::Speed => SPEEDO,
                Dial::Revs => TACH,
            },
        );
        self.star(p, deg, self.covered(centre + polar(STAR_AT * K, deg)));
    }

    /// The star over a ground that covers `share` of a pixel. Its two flares keep level and upright.
    fn star(&self, p: &mut Painter<'_>, deg: f32, share: f32) {
        let ink = &self.inks;
        p.scoped(|p| {
            p.translate(polar(STAR_AT, deg));
            for ((radius, [sigma, spread, opacity]), color) in star_glows(share).into_iter().zip([ink.lit, ink.star]) {
                soft(
                    p,
                    &Shape::circle(Vec2::ZERO, radius),
                    sigma,
                    spread,
                    color.fade(opacity),
                );
            }
            for (half, thick, opacity) in [(vec2(34.0, 0.0), 1.6, 0.8), (vec2(0.0, 15.0), 1.4, 0.7)] {
                // It fades evenly from the middle to both of its ends.
                let paint = (0..STOPS).fold(Gradient::radial(Vec2::ZERO, half.length()), |g, i| {
                    let t = i as f32 / (STOPS - 1) as f32;
                    let opacity = opacity * (1.0 - t);
                    g.stop(
                        t,
                        if share < 1.0 {
                            open(ink.star, opacity, share, 0.0)
                        } else {
                            // The ring is bright: this only adds to it.
                            thin(ink.star, opacity)
                        },
                    )
                });
                p.fill(&Shape::line(-half, half, thick), paint);
            }
            p.fill(&Shape::circle(Vec2::ZERO, 3.2), ink.star);
        });
    }
}

/// The star's two glows over a ground that covers `share` of a pixel: the disc's radius, then its
/// blur, spread and opacity.
fn star_glows(share: f32) -> [(f32, [f32; 3]); 2] {
    std::array::from_fn(|i| {
        let settings = std::array::from_fn(|k| STAR_OPEN[i][k] + (STAR_COVERED[i][k] - STAR_OPEN[i][k]) * share);
        ([11.0, 5.0][i], settings)
    })
}

/// The crescent's outer edge lies just under the ring's inner one.
const CRESCENT_OUT: f32 = RING_IN + 0.3;

/// The light in a table at `deg` from twelve o'clock.
fn at(lights: &ByAngle, deg: f32) -> f32 {
    along(lights, deg.abs())
}

/// The degrees either side of a needle at `deg` that its red light reaches along the ring. It ends
/// where the ring does.
fn reach(deg: f32) -> [f32; 2] {
    [(-RING_END - deg).max(-HALO), (RING_END - deg).min(HALO)]
}

/// The outline of the red crescent on the face, for a needle that points straight up: widest at the
/// needle.
fn crescent([from, to]: [f32; 2]) -> [Vec2; 2 * CRESCENT] {
    let mut outline = [Vec2::ZERO; 2 * CRESCENT];
    for i in 0..CRESCENT {
        let d = from + (to - from) * i as f32 / (CRESCENT - 1) as f32;
        let near = (1.0 - d.abs() / HALO).max(0.0);
        outline[i] = polar(CRESCENT_OUT, d);
        outline[2 * CRESCENT - 1 - i] = polar(CRESCENT_OUT - 1.6 - 5.4 * near.powf(0.8), d);
    }
    outline
}

#[cfg(test)]
mod tests {
    use super::*;
    use fh6_kit::color::linear_to_srgb;

    /// The red light follows the ring: it touches the ring's inner edge, is widest at the needle,
    /// and stops where the ring ends.
    #[test]
    fn the_crescent_hugs_the_ring() {
        for deg in [A0, -60.0, 0.0, 44.0, A0 + SWEEP] {
            let [from, to] = reach(deg);
            assert!(
                deg + from >= -RING_END - 1e-3 && deg + to <= RING_END + 1e-3 && to > from,
                "{deg}"
            );
            let outline = crescent([from, to]);
            for i in 0..CRESCENT {
                let (outer, inner) = (outline[i].length(), outline[2 * CRESCENT - 1 - i].length());
                assert!((outer - CRESCENT_OUT).abs() < 1e-2);
                assert!((1.5..=7.1).contains(&(outer - inner)), "{} px", outer - inner);
            }
        }
        let at_top = crescent(reach(0.0));
        let wide = |i: usize| at_top[i].length() - at_top[2 * CRESCENT - 1 - i].length();
        assert!(wide(CRESCENT / 2) > 6.9 && wide(0) < 1.7 && wide(CRESCENT - 1) < 1.7);
    }

    /// On an open pixel and on a covered one the star's glow is the board's, seen through the kit's
    /// last step (`fs_resolve`): a red disc of 11 blurred by 4 at 0.6, a white one of 5 blurred by 2
    /// at 0.9 over it.
    #[test]
    fn the_star_glows_as_on_the_board() {
        // What is left of the two blurred discs at a distance from the star's middle.
        const BOARD: [(f32, [f32; 2]); 6] = [
            (4.0, [0.928, 0.623]),
            (6.0, [0.846, 0.261]),
            (8.0, [0.710, 0.053]),
            (11.0, [0.435, 0.001]),
            (14.0, [0.186, 0.0]),
            (18.0, [0.031, 0.0]),
        ];
        // The kit's shadow at `x` blurs from an edge (Abramowitz and Stegun 7.1.25).
        let left = |x: f32| {
            let t = 1.0 / (1.0 + 0.47047 * x.abs());
            let tail = 0.5 * (((0.747_855_6 * t - 0.095_879_8) * t + 0.348_024_2) * t) * (-x * x).exp();
            if x < 0.0 {
                1.0 - tail
            } else {
                tail
            }
        };
        let inks = [Color::rgb_u32(0xFF_2A_4D), Color::WHITE].map(|c| <[f32; 3]>::from(c.straight_rgb()));
        for share in [0.0, 0.12, 0.3, 0.6, 0.85, 1.0] {
            for (x, discs) in BOARD {
                let (mut cover, mut light, mut board) = (share, [0.0; 3], [0.0; 3]);
                for (i, (radius, [sigma, spread, opacity])) in star_glows(share).into_iter().enumerate() {
                    let ink = opacity * left((x - radius - spread) / (sigma * std::f32::consts::SQRT_2));
                    let drawn = discs[i] * [0.6, 0.9][i];
                    cover = cover * (1.0 - ink) + ink;
                    for c in 0..3 {
                        light[c] = light[c] * (1.0 - ink) + inks[i][c] * ink;
                        board[c] = board[c] * (1.0 - drawn) + linear_to_srgb(inks[i][c]) * drawn;
                    }
                }
                for (light, board) in light.into_iter().zip(board) {
                    let shown = linear_to_srgb((light / cover.max(1e-4)).min(1.0)) * cover;
                    assert!((shown - board).abs() < 0.045, "{share} {x}: {shown} {board}");
                }
            }
        }
    }

    /// A table of lights holds its first value up to its first angle and its last one from there on.
    #[test]
    fn the_lights_run_from_one_angle_to_the_next() {
        for table in [LAND, CHAMFER, WALL] {
            assert!(table.windows(2).all(|w| w[0].0 < w[1].0 && w[0].1 > w[1].1));
            for (deg, light) in table {
                assert!((at(&table, deg) - light).abs() < 1e-6 && (at(&table, -deg) - light).abs() < 1e-6);
            }
            assert!((at(&table, 0.0) - table[0].1).abs() < 1e-6);
            assert!((at(&table, 170.0) - table[3].1).abs() < 1e-6);
            let half = (table[1].0 + table[2].0) / 2.0;
            assert!((at(&table, half) - (table[1].1 + table[2].1) / 2.0).abs() < 1e-5);
        }
    }

    /// Every plate covers what it is meant to, and the page's picture runs on under both dials.
    #[test]
    fn the_plates_cover_their_parts() {
        assert!(FACE.width() * 0.5 > FACE_R * K && RING.width() * 0.5 > RING_R * K);
        const {
            assert!(PAGE_LAND.min.x < SPEEDO.x + RING_R * K && PAGE_LAND.max.x > TACH.x - RING_R * K);
            assert!(FACE_R < RING_IN && RING_IN < RING_LAND && RING_LAND < RING_R);
        }
    }
}
