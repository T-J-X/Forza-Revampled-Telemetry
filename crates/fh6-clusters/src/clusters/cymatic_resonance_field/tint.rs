//! The sand's colour (board r1.3; Lead · Design's points 3, 6 and 7). It is nearly white and leans
//! a little to the palette; on the limiter it turns to the ring's own orange; and the ring lights
//! the outer end of every bar in the colour of the cells there. Colour maths only, so it is
//! tested without a card.
use super::lip::{at_luminance, RingGeom, CELLS};
use core::f32::consts::PI;
use fh6_kit::color::{Oklab, Oklch};
use fh6_kit::{vec2, Color, Palette, Vec2};

/// Relative luminance of the sand's brightest glint. The figure tells the revs, so it is a live
/// reading and may go to 0.50 (rev-limiter spec RL18).
const GLINT: f32 = 0.50;
/// How far the sand leans from the ink to the palette's primary.
const LEAN: f32 = 0.18;
/// The limiter's sand: its glint (a lighter orange is salmon) and how far its hue lies from the
/// ring's towards yellow (degrees), for a light orange looks pinker than a deep one.
const HOT_GLINT: f32 = 0.38;
const HOT_TURN: f32 = 2.3;
/// Under this OKLCH chroma a colour has no hue.
pub const NEUTRAL: f32 = 0.04;
/// Full colour arrives just before the sand stops at 0.97 R. Keep the
/// six intervals at 0.02 R so adjacent edges remain distinct at 80 degrees.
const REACH: f32 = 0.83;
const FULL: f32 = 0.95;
/// Steps between the two.
const STEPS: usize = 6;
/// Past the edge of every picture of the sand (share of the plate's radius).
const RIM: f32 = 1.06;
/// The most cells beside one piece. Every pixel of a polygon's box costs its whole outline, so
/// many short ones are cheaper than a few long ones.
const SPAN: usize = 4;
/// The corners of a piece: two to a cell along both its arcs, so that they miss the curve by a
/// third of a pixel at most.
const CORNERS: usize = 2 * (2 * SPAN + 1);

/// The sand's own colour, off the limiter.
#[must_use]
pub fn cool(palette: &Palette) -> Color {
    at_luminance(palette.roles.ink.lerp(palette.primary, LEAN), GLINT)
}

/// The sand's own colour on the limiter: the most colourful orange (or whatever the shift colour
/// is) of its lightness.
#[must_use]
pub fn hot(shift: Color) -> Color {
    let hue = shift.to_oklch();
    if hue.c < NEUTRAL {
        return at_luminance(shift, HOT_GLINT);
    }
    let of = |l: f32| {
        let (r, g, b) = Oklch::new(l, 0.4, hue.h + HOT_TURN).to_linear_rgb_clipped();
        Color::linear(r, g, b, 1.0)
    };
    let (mut lo, mut hi) = (0.0_f32, 1.0_f32);
    for _ in 0..16 {
        let mid = (lo + hi) * 0.5;
        if of(mid).luminance() < HOT_GLINT {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    of(lo)
}

/// `a` on its way to `b` (`w` 0..=1). Between hues that lie across the wheel the first goes grey
/// before the second comes: the straight way from white sand to an orange ring leads through pink.
#[must_use]
pub fn mix(a: Color, b: Color, w: f32) -> Color {
    let lab = |c: Color| Oklab::from_linear_rgb(c.r, c.g, c.b);
    let (p, q) = (lab(a), lab(b));
    let (stay, come) = if p.a * q.a + p.b * q.b < 0.0 {
        ((1.0 - 3.0 * w).max(0.0), w.powf(0.8))
    } else {
        (1.0 - w, w)
    };
    let (r, g, b) = Oklab {
        l: p.l + (q.l - p.l) * w,
        a: p.a * stay + q.a * come,
        b: p.b * stay + q.b * come,
    }
    .to_linear_rgb();
    Color::linear(r.clamp(0.0, 1.0), g.clamp(0.0, 1.0), b.clamp(0.0, 1.0), 1.0)
}

/// Sand in the full light of a cell of colour `c`: its hue, as light as the sand's glint or as
/// the colour goes. `None` for a dark cell.
fn lit_by(c: Color) -> Option<Color> {
    let (light, peak) = (c.luminance(), c.r.max(c.g).max(c.b));
    (light > 1e-4).then(|| c.with_alpha(1.0).intensity((GLINT / light).min(1.0 / peak)))
}

/// A part of the plate whose sand has one colour.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Piece {
    /// From and to (shares of the plate's radius).
    radii: [f32; 2],
    /// From and to, in cells of an arm: the part lies on both arms.
    cells: [usize; 2],
    pub tint: Color,
}

impl Piece {
    /// Whether it is the whole plate.
    #[must_use]
    pub fn whole(&self) -> bool {
        self.cells == [0, CELLS]
    }
}

/// The plate's edge round the origin as the driver sees it, at every half cell of the left arm
/// from the front to the back. The pieces are cut in the picture's own pixels and not in the
/// plate's plane: under a squash the kit takes a picture's half-size copy.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Edge([Vec2; 2 * CELLS + 1]);

impl Edge {
    /// The edge of a plate of radius `a` tilted to `tilt_cos`.
    #[must_use]
    pub fn new(a: f32, tilt_cos: f32) -> Self {
        Self(core::array::from_fn(|i| {
            let (sin, cos) = RingGeom::phi(i as f32 / (2 * CELLS) as f32, 1.0).sin_cos();
            vec2(cos * a, sin * a * tilt_cos)
        }))
    }

    /// The outline of a piece that is not the whole plate on arm `side` (+1 the driver's left, -1
    /// the right): its corners, and how many of them count.
    #[must_use]
    pub fn outline(&self, piece: &Piece, side: f32) -> ([Vec2; CORNERS], usize) {
        let mut corners = [Vec2::ZERO; CORNERS];
        let [from, to] = piece.cells.map(|k| 2 * k);
        let [inner, outer] = piece.radii;
        let along = &self.0[from..=to.min(from + 2 * SPAN)];
        let n = along.len();
        for (i, p) in along.iter().enumerate() {
            let p = vec2(p.x * side, p.y);
            corners[i] = p * outer;
            corners[2 * n - 1 - i] = p * inner;
        }
        // A piece that begins in the middle of the plate has one corner there.
        (corners, if inner > 0.0 { 2 * n } else { n + 1 })
    }
}

/// What colour the sand has at each place on the plate.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Tints {
    own: Color,
    /// In front of each cell of an arm, from `REACH` outwards; `None` where no cell near is lit.
    ring: [Option<[Color; STEPS + 1]>; CELLS],
}

impl Tints {
    /// Sand of the colour `own`, in the light of a ring whose `cell` k (0 at the front, on both
    /// arms) has that colour or is dark.
    #[must_use]
    pub fn new(own: Color, cell: impl Fn(usize) -> Option<Color>) -> Self {
        let cells: [Option<Color>; CELLS] = core::array::from_fn(|k| cell(k).and_then(lit_by));
        // A cell lights the sand in front of its neighbours too, half as much.
        let near = |k: usize| [cells[k.saturating_sub(1)], cells[k], cells[(k + 1).min(CELLS - 1)]];
        let mut ring = [None; CELLS];
        for k in 0..CELLS {
            ring[k] = if k > 0 && near(k) == near(k - 1) {
                ring[k - 1]
            } else {
                Self::fan(own, near(k))
            };
        }
        Self { own, ring }
    }

    /// The sand's colour away from the ring.
    #[must_use]
    pub fn own(&self) -> Color {
        self.own
    }

    /// The colours from `REACH` outwards in the light of a cell and its two neighbours.
    fn fan(own: Color, near: [Option<Color>; 3]) -> Option<[Color; STEPS + 1]> {
        let (mut share, mut light) = (0.0, [0.0_f32; 3]);
        for (c, weight) in near.into_iter().zip([0.25_f32, 0.5, 0.25]) {
            let Some(c) = c else { continue };
            share += weight;
            for (sum, v) in light.iter_mut().zip([c.r, c.g, c.b]) {
                *sum += weight * v;
            }
        }
        if share <= 0.0 {
            return None;
        }
        let light = Color::linear(light[0] / share, light[1] / share, light[2] / share, 1.0);
        Some(core::array::from_fn(|i| {
            let x = (i as f32 + 0.5) / STEPS as f32;
            let weight = if i < STEPS { x * x * (3.0 - 2.0 * x) } else { 1.0 };
            mix(own, light, share * weight)
        }))
    }

    /// The colour of the sand at `p` on the unit disc (y towards the driver).
    #[must_use]
    pub fn at(&self, p: Vec2) -> Color {
        let r = p.length();
        if r < REACH {
            return self.own;
        }
        // The arms are mirror images: 0 at the front, 1 at the back.
        let cell = (p.x.abs().atan2(p.y) / PI * CELLS as f32) as usize;
        let step = ((r - REACH) / (FULL - REACH) * STEPS as f32) as usize;
        self.ring[cell.min(CELLS - 1)].map_or(self.own, |fan| fan[step.min(STEPS)])
    }

    /// Hands `each` the parts of the plate that have one colour. They meet without a gap or an
    /// overlap, so a picture of the sand drawn part by part in added light has no seams.
    pub fn pieces(&self, mut each: impl FnMut(Piece)) {
        if self.ring.iter().all(Option::is_none) {
            let (radii, cells, tint) = ([0.0, RIM], [0, CELLS], self.own);
            return each(Piece { radii, cells, tint });
        }
        let mut piece = |radii, [from, to]: [usize; 2], tint| {
            for start in (from..to).step_by(SPAN) {
                let cells = [start, (start + SPAN).min(to)];
                each(Piece { radii, cells, tint });
            }
        };
        piece([0.0, REACH], [0, CELLS], self.own);
        let radius = |i: usize| REACH + (FULL - REACH) * i as f32 / STEPS as f32;
        let mut from = 0;
        for to in 1..=CELLS {
            if to < CELLS && self.ring[to] == self.ring[from] {
                continue;
            }
            match &self.ring[from] {
                None => piece([REACH, RIM], [from, to], self.own),
                Some(fan) => {
                    for (i, &tint) in fan.iter().enumerate() {
                        let end = if i < STEPS { radius(i + 1) } else { RIM };
                        piece([radius(i), end], [from, to], tint);
                    }
                }
            }
            from = to;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use fh6_kit::shape::polygon_distance;
    use fh6_kit::Tokens;

    fn palette() -> Palette {
        Palette::family(&Tokens::default(), "fluidGenerative")
    }

    /// The ring of the build-up at 7,900 rpm: blue, green, amber, red, then dark.
    fn build_up(pal: &Palette) -> impl Fn(usize) -> Option<Color> + '_ {
        |k| match k {
            0..=16 => Some(at_luminance(pal.primary, 0.18)),
            17..=18 => Some(pal.rev_stage(pal.stages[0])),
            19..=20 => Some(pal.rev_stage(pal.stages[1])),
            21 => Some(pal.rev_stage(pal.stages[2])),
            _ => None,
        }
    }

    #[test]
    fn the_limiters_sand_is_the_rings_orange() {
        let pal = palette();
        let sand = hot(pal.shift).to_oklch();
        // Lead · Design: about 40 degrees, and never the salmon of a lighter one.
        assert!((38.0..=42.0).contains(&sand.h), "{sand:?}");
        assert!(sand.c > 0.15, "{sand:?}");
        assert!((hot(pal.shift).luminance() - HOT_GLINT).abs() < 0.005);
        // A white shift colour of the driver's own stays white.
        assert!(hot(Color::WHITE).to_oklch().c < 0.01);
    }

    #[test]
    fn the_sand_never_turns_pink_on_its_way_to_the_ring() {
        let pal = palette();
        let own = cool(&pal);
        for ring in [
            pal.shift,
            pal.rev_stage(pal.stages[0]),
            pal.rev_stage(pal.stages[1]),
            pal.rev_stage(pal.stages[2]),
            hot(pal.shift),
            pal.primary,
        ] {
            let ring = lit_by(ring).unwrap();
            let ends = [own.to_oklch(), ring.to_oklch()];
            assert!(Oklch::hue_distance(mix(own, ring, 1.0).to_oklch().h, ends[1].h) < 0.5);
            // Between two neighbours on the wheel every hue is one of theirs.
            if Oklch::hue_distance(ends[0].h, ends[1].h) < 120.0 {
                continue;
            }
            // How much colour lies beside both hues; 0.02 is the least that an eye tells apart.
            let astray = |way: &dyn Fn(f32) -> Color| {
                let beside = |i: usize| {
                    let c = way(i as f32 / 50.0).to_oklch();
                    let off = ends.map(|e| Oklch::hue_distance(e.h, c.h)).into_iter();
                    c.c * off.fold(90.0, f32::min).to_radians().sin()
                };
                (0..=50).map(beside).fold(0.0, f32::max)
            };
            let (ours, straight) = (astray(&|w| mix(own, ring, w)), astray(&|w| own.lerp(ring, w)));
            assert!(ours < 0.010, "{ring:?}: {ours}");
            assert!(
                straight > 0.010,
                "{ring:?}: mixing the light itself strays by {straight}"
            );
        }
    }

    #[test]
    fn a_live_reading_stays_under_half_the_white() {
        let pal = palette();
        for own in [cool(&pal), hot(pal.shift)] {
            for tints in [
                Tints::new(own, |_| None),
                Tints::new(own, build_up(&pal)),
                Tints::new(own, |_| Some(pal.shift)),
                Tints::new(own, |_| Some(Color::WHITE)),
            ] {
                tints.pieces(|piece| assert!(piece.tint.luminance() <= 0.505, "{piece:?}"));
            }
        }
    }

    #[test]
    fn the_pieces_tile_the_plate_and_agree_with_the_grains() {
        let pal = palette();
        for tints in [
            Tints::new(cool(&pal), |_| None),
            Tints::new(cool(&pal), build_up(&pal)),
            Tints::new(cool(&pal), |_| Some(pal.shift)),
        ] {
            let mut pieces = Vec::new();
            tints.pieces(|piece| pieces.push(piece));
            assert!(pieces.len() < 100, "{}", pieces.len());
            // Every spot lies in one piece, and a grain in flight has the colour of the sand there.
            for i in 0..4_000 {
                let (r, a) = (((i * 7919) % 4_000) as f32 / 4_000.0, i as f32 * 0.618_034 * 2.0 * PI);
                let p = vec2(a.cos(), a.sin()) * r;
                let u = p.x.abs().atan2(p.y) / PI * CELLS as f32;
                let here: Vec<_> = pieces
                    .iter()
                    .filter(|q| {
                        (q.radii[0]..q.radii[1]).contains(&r)
                            && (q.cells[0] as f32 <= u && (u < q.cells[1] as f32 || q.cells[1] == CELLS))
                    })
                    .collect();
                let edge = pieces
                    .iter()
                    .any(|q| q.radii.iter().any(|e| (e - r).abs() < 1e-4) || (u - u.round()).abs() < 1e-3);
                assert!(edge || here.len() == 1, "{p:?}: {here:?}");
                assert!(edge || here[0].tint == tints.at(p), "{p:?}");
            }
        }
    }

    #[test]
    fn the_outlines_add_up_to_the_whole_picture() {
        let pal = palette();
        for (a, tilt) in [(564.0, 0.241_922), (504.0, 0.173_648)] {
            let edge = Edge::new(a, tilt);
            for tints in [
                Tints::new(cool(&pal), build_up(&pal)),
                Tints::new(cool(&pal), |_| Some(pal.shift)),
            ] {
                let (mut outlines, mut corners) = (Vec::new(), Vec::new());
                tints.pieces(|piece| {
                    assert!(!piece.whole());
                    for side in [1.0, -1.0] {
                        let (points, n) = edge.outline(&piece, side);
                        corners.extend_from_slice(&points[..n]);
                        outlines.push(points[..n].to_vec());
                    }
                });
                let mut looked = 0;
                for i in 0..1_500 {
                    let (r, phi) = ((i as f32 / 1_500.0).sqrt() * a, i as f32 * 2.399_963);
                    let p = vec2(phi.cos() * r, phi.sin() * r * tilt);
                    // Where three pieces or more meet, a pixel takes a little from each.
                    if corners.iter().any(|&c| (c - p).length() < 1.5) {
                        continue;
                    }
                    looked += 1;
                    let cover = |o: &Vec<Vec2>| (0.5 - polygon_distance(o, p)).clamp(0.0, 1.0);
                    let sum: f32 = outlines.iter().map(cover).sum();
                    assert!((sum - 1.0).abs() < 2e-3, "{p:?}: {sum}");
                }
                assert!(looked > 1_000, "{looked}");
            }
        }
    }

    #[test]
    fn the_ring_lights_the_outer_third_of_a_bar_and_leaves_the_rest() {
        let pal = palette();
        let own = cool(&pal);
        let tints = Tints::new(own, |_| Some(pal.shift));
        // A bar runs from 0.67 to 0.97 of the radius.
        for r in [0.0, 0.67, 0.79] {
            assert_eq!(tints.at(vec2(r, 0.0)), own);
        }
        let end = tints.at(vec2(0.0, 0.95)).to_oklch();
        assert!(Oklch::hue_distance(end.h, pal.shift.to_oklch().h) < 1.0, "{end:?}");
        // A dark ring gives no light, and bad telemetry no wrong index.
        assert_eq!(Tints::new(own, |_| None).at(vec2(0.0, -0.95)), own);
        assert_eq!(tints.at(vec2(f32::NAN, 1.0)), tints.at(vec2(f32::NAN, 1.0)));
    }
}
