//! The picture of the driven road as strips of `road.ktx2`: the hillside, the guard stones, the
//! lamps' light on the asphalt, the asphalt itself, and the lamp lines over it.
//!
//! The road is painted from its oldest end to the car, eight pieces at a time, so newer road lies
//! over older road wherever the two cross in the picture. The stones between the lens and the
//! road follow a little later. The lamp lines come last of all, or just before newer road hides
//! them. A piece of road is known by the number of its newer place.
use super::atlas::{self, Cell, Scale, Width, EXPOSURE, HILL, LAMP, LANE, SIZE, SLIDE, STONE, STRENGTH};
use super::lens::View;
use super::light::{Lamps, Place, Side};
use super::road::{Road, Spot};
use fh6_kit::{vec2, Color, RibbonNode, Vec2};
use std::ops::Range;

/// What the strips are drawn with.
pub trait Ink {
    /// The next cross-section of the strip.
    fn to(&mut self, node: RibbonNode);
    /// The strip ends here.
    fn lift(&mut self);
    /// Whether the strips from here on lie over the picture like a second exposure.
    fn expose(&mut self, twice: bool);
}

/// Most cross-sections in one picture.
pub const NODES: usize = 4096;
/// Pieces painted at a time, one layer after the other.
const BLOCK: usize = 8;
/// The near stones follow the road at this distance (m), and the lamp lines at this one.
const STONES_FOLLOW: f32 = 18.0;
const LAMPS_FOLLOW: f32 = 42.0;
/// The two sides of the road. Metres to the driver's left are positive.
const SIDES: [(Side, f32); 2] = [(Side::Left, 1.0), (Side::Right, -1.0)];
/// Brightest road the light pictures are made for.
const FRESH: f32 = 0.80;
/// The asphalt lets half of the light through on average, so the light under it is as much
/// brighter.
const THROUGH: f32 = 0.5;
/// A guard stone (m): one in every so many, the gap between two, its height and thickness, and the
/// height its picture shows, a strip of its top included.
const PITCH: f32 = 10.0;
const GAP: f32 = 1.5;
const HIGH: f32 = 0.95;
const THICK: f32 = 0.614;
const SHOWN: f32 = HIGH + 0.14;
/// Mean of a lit face and of a top in the stones' pictures, and of the hillside in its own.
const FACE: f32 = 0.43;
const TOP: f32 = 0.30;
const SLOPE: f32 = 0.5;
/// Texels a metre of the hatching, and half the metres it is wide.
const HATCH: f32 = 16.0;
const HATCH_HALF: f32 = 4.5;
/// The nose of a sliding car runs half the split to one side of the middle, its tail to the other.
const AXLES: [f32; 2] = [0.5, -0.5];
/// The lamps: metres from the middle of the car, and over the road.
const LAMP_OUT: f32 = 0.72;
const LAMP_UP: f32 = 0.66;
/// From so many px a metre up a pair of lamps has two lines.
const PAIR: f32 = 1.6;

/// A point of the road in the picture: local px, and how far it is from the lens (m).
type At = (Vec2, f32);

/// A cross-section: the texels it reads, and in which light.
fn cross(ends: [At; 2], column: f32, rows: [f32; 2], light: [f32; 3], cover: f32) -> RibbonNode {
    RibbonNode {
        ends: ends.map(|e| e.0),
        depth: ends.map(|e| e.1),
        uv: rows.map(|row| vec2(column / SIZE[0], row / SIZE[1])),
        tint: Color {
            r: light[0] * cover,
            g: light[1] * cover,
            b: light[2] * cover,
            a: cover,
        },
    }
}

/// How far the lens stands outside this edge of the road, as a share of its distance. Below 0 it
/// sees the side of a stone that faces the road.
fn outside(s: &Spot, side: f32) -> f32 {
    let (left, ahead) = s.lens();
    (side * left - s.shot.half) / (left * left + ahead * ahead).sqrt().max(1e-3)
}

/// The light on the side of a stone that faces the road, or on its back.
fn stone(s: &Spot, edge: usize, near: bool) -> [f32; 3] {
    if near {
        s.place.stone_away()
    } else {
        s.place.stone(SIDES[edge].0)
    }
}

/// What stands beside an edge of the road at one place.
#[derive(Debug, Clone, Copy, Default)]
struct Beside {
    /// See [`outside`].
    outside: f32,
    /// The light on the side of a stone that the lens sees, and on the slope.
    stone: [f32; 3],
    slope: [f32; 3],
}

impl Beside {
    fn of(s: &Spot) -> [Self; 2] {
        let outside = SIDES.map(|(_, side)| outside(s, side));
        if s.place.cover <= 0.0 {
            return outside.map(|outside| Self {
                outside,
                ..Self::default()
            });
        }
        let slope = s.place.verge();
        std::array::from_fn(|e| {
            let faces = ((outside[e] + 0.45) / 0.45).clamp(0.0, 1.0).powi(2);
            Self {
                outside: outside[e],
                stone: stone(s, e, outside[e] > 0.0),
                slope: slope.map(|v| v * faces),
            }
        })
    }
}

/// Light on the road at one place, from edge to edge.
struct Pool {
    cell: Cell,
    column: f32,
    width: Width,
    /// Metres from the middle of the road to the middle of the picture, and whether it is mirrored.
    middle: f32,
    mirrored: bool,
    light: [f32; 3],
    cover: f32,
}

/// The tiles of the picture, 32 px each, that something touches.
#[derive(Debug, Clone, Copy, Default)]
struct Tiles([u64; 20]);

impl Tiles {
    fn add(&mut self, lo: Vec2, hi: Vec2) {
        let at = |v: f32, last: usize| ((v / 32.0).max(0.0) as usize).min(last);
        let (from, to) = (at(lo.x, 63), at(hi.x, 63));
        let columns = (u64::MAX >> (63 - to)) & (u64::MAX << from);
        for row in &mut self.0[at(lo.y, 19)..=at(hi.y, 19)] {
            *row |= columns;
        }
    }

    fn meets(&self, other: &Self) -> bool {
        self.0.iter().zip(&other.0).any(|(a, b)| a & b != 0)
    }
}

/// Paints the road that `view` sees.
pub fn paint(ink: &mut impl Ink, road: &Road, view: &View) {
    let spots = road.spots();
    if spots.len() < 2 {
        return;
    }
    let p = Picture::new(spots, view);
    let last = p.affordable();
    p.hillside(ink, 0..last);
    // The pieces from here on are painted: road, near stones, lamp lines.
    let (mut road, mut near, mut lamps) = (last, last, last);
    // The pieces from here on have lamp lines that newer road may hide, in these tiles.
    let (mut ripe, mut waiting) = (last, Tiles::default());
    while road > 0 {
        let block = p.block(road);
        let stones = if spots[block.start].goes_on && block.start > 0 {
            p.behind(near, spots[block.start].back + STONES_FOLLOW)..near
        } else {
            block.start..near
        };
        let next = p.behind(ripe, spots[road].back + LAMPS_FOLLOW);
        for i in next..ripe {
            p.tiles(i, true, &mut waiting);
        }
        ripe = next;
        let mut covers = Tiles::default();
        for i in block.start..stones.end.max(block.end) {
            if block.contains(&i) || stones.contains(&i) {
                p.tiles(i, false, &mut covers);
            }
        }
        if waiting.meets(&covers) {
            p.lamps(ink, ripe..lamps);
            (lamps, waiting) = (ripe, Tiles::default());
        }
        p.stones(ink, block.clone(), false);
        p.light(ink, block.clone());
        p.asphalt(ink, block.clone());
        p.burn(ink, block.clone());
        p.upshifts(ink, block.clone());
        p.stones(ink, stones.clone(), true);
        (road, near) = (block.start, stones.start);
    }
    p.lamps(ink, 0..lamps);
}

/// The road of one frame, ready to paint.
struct Picture<'a> {
    view: &'a View,
    spots: &'a [Spot],
    /// The road's edges at each place, the driver's left one first, and what stands beside them.
    edges: [[At; 2]; Road::MOST],
    beside: [[Beside; 2]; Road::MOST],
    /// The lines of the front lamps, then of the rear ones, the driver's left one first.
    rails: [[[Rail; Road::MOST]; 2]; 2],
    /// How much light the front and the rear lamps left at each place.
    lamps: [[Lamps; Road::MOST]; 2],
}

impl<'a> Picture<'a> {
    fn new(spots: &'a [Spot], view: &'a View) -> Self {
        let mut edges = [[(Vec2::ZERO, 0.0); 2]; Road::MOST];
        let mut beside = [[Beside::default(); 2]; Road::MOST];
        for ((e, b), s) in edges.iter_mut().zip(&mut beside).zip(spots) {
            *e = SIDES.map(|(_, side)| s.at(view, side * s.shot.half, 0.0));
            *b = Beside::of(s);
        }
        let mut p = Self {
            view,
            spots,
            edges,
            beside,
            rails: [[[Rail::default(); Road::MOST]; 2]; 2],
            lamps: [[Lamps::OUT; Road::MOST]; 2],
        };
        for (axle, half) in AXLES.into_iter().enumerate() {
            // Without a slide the rear lamps run on the lines of the front ones.
            if axle == 1 && !(0..spots.len() - 1).any(|i| p.parted(i)) {
                continue;
            }
            for (level, s) in p.lamps[axle].iter_mut().zip(spots) {
                *level = s.place.lamps(axle == 0);
            }
            p.rails[axle] = [LAMP_OUT, -LAMP_OUT].map(|out| rail(view, spots, half, out));
        }
        p
    }

    /// Whether the rear lamps have lines of their own on a piece.
    fn parted(&self, i: usize) -> bool {
        self.most(i, |s| s.place.slide) >= Place::PARTED
    }

    /// The oldest place that there is room for: a list that runs full would lose the newest road.
    fn affordable(&self) -> usize {
        let mut left = NODES as f32;
        let pieces = (0..self.spots.len() - 1).take_while(|i| {
            left -= self.cost(*i);
            left > 0.0
        });
        pieces.count()
    }

    /// About how many cross-sections a piece takes, and rather too many than too few. Fitted to
    /// what 42 roads took, from a quiet pass to two kilometres of chicanes.
    fn cost(&self, i: usize) -> f32 {
        let s = &self.spots[i];
        if !s.goes_on {
            return 0.0;
        }
        let large = |scale: f32, nodes: f32| if s.scale > scale { nodes } else { 0.0 };
        let on = |share: f32, nodes: f32| if share > 0.0 { nodes } else { 0.0 };
        // The surfaces and one line for the lamps; the slope and the second line; the stones near
        // the lens, with the ends that the lamps meet; the light that burns through.
        5.1 + large(PAIR, 3.2)
            + large(2.6, 1.7 + 1.1 * self.long(i) / PITCH)
            + large(4.0, 1.6)
            + on(s.place.shift, 7.4)
            + on(s.place.slide, 3.9)
            + on(s.place.red - 0.02, 5.0)
    }

    /// The mean of a value over a piece.
    fn mean(&self, i: usize, f: impl Fn(&Spot) -> f32) -> f32 {
        0.5 * (f(&self.spots[i]) + f(&self.spots[i + 1]))
    }

    /// The most of a value in a piece.
    fn most(&self, i: usize, f: impl Fn(&Spot) -> f32) -> f32 {
        f(&self.spots[i]).max(f(&self.spots[i + 1]))
    }

    /// Metres of road in a piece.
    fn long(&self, i: usize) -> f32 {
        self.spots[i + 1].back - self.spots[i].back
    }

    /// Px a metre along one edge of a piece.
    fn along(&self, i: usize, edge: usize) -> f32 {
        (self.edges[i][edge].0 - self.edges[i + 1][edge].0).length() / self.long(i).max(1e-3)
    }

    /// The next pieces to paint: up to eight before `end`, and none beyond a gap, for what comes
    /// after one can lie anywhere in the picture.
    fn block(&self, end: usize) -> Range<usize> {
        let most = end.saturating_sub(BLOCK);
        let gap = (most..end).rev().find(|i| !self.spots[*i].goes_on);
        gap.unwrap_or(most)..end
    }

    /// The first of the pieces before `end` that lies `back` metres or more behind the car.
    fn behind(&self, end: usize, back: f32) -> usize {
        let newer = self.spots[..end].iter().rev().take_while(|s| s.back >= back);
        end - newer.count()
    }

    /// The tiles that a piece can touch: its lamp lines, or its road and stones.
    fn tiles(&self, i: usize, lamps: bool, tiles: &mut Tiles) {
        if !self.spots[i].goes_on {
            return;
        }
        let (mut lo, mut hi) = (Vec2::splat(f32::MAX), Vec2::splat(f32::MIN));
        for p in self.edges[i].iter().chain(&self.edges[i + 1]) {
            (lo, hi) = (lo.min(p.0), hi.max(p.0));
        }
        let scale = self.most(i, |s| s.scale);
        let (side, up) = if lamps {
            let out = self.most(i, |s| 0.5 * s.shot.split.abs() + LAMP_OUT - s.shot.half);
            let thick = Self::thick(scale);
            (out.max(0.0) * scale + thick, LAMP_UP * scale + thick)
        } else {
            ((THICK + 0.05) * scale, 1.2 * scale)
        };
        tiles.add(vec2(lo.x - side, lo.y - up), vec2(hi.x + side, hi.y + side));
    }

    /// Lays one layer over `pieces`, the oldest first. `picture` says what a piece reads, or that
    /// it has nothing of this layer, and `cross` is the cross-section at a place with the metres
    /// its texture has come to. Textures run on along the road and start again every `period`.
    fn lay<K: Copy + PartialEq>(
        &self,
        ink: &mut impl Ink,
        pieces: Range<usize>,
        period: f32,
        picture: impl Fn(usize) -> Option<K>,
        cross: impl Fn(usize, K, f32) -> RibbonNode,
    ) {
        let mut open: Option<(K, f32)> = None;
        for i in pieces.rev() {
            let Some(key) = self.spots[i].goes_on.then(|| picture(i)).flatten() else {
                if open.take().is_some() {
                    ink.lift();
                }
                continue;
            };
            let from = match open {
                Some((was, metre)) if was == key && metre < period - 0.01 => metre,
                before => {
                    if before.is_some() {
                        ink.lift();
                    }
                    let metre = self.spots[i + 1].along % period;
                    ink.to(cross(i + 1, key, metre));
                    metre
                }
            };
            let metre = from + self.long(i);
            ink.to(cross(i, key, metre));
            open = Some((key, metre));
        }
        if open.is_some() {
            ink.lift();
        }
    }

    /// The slope on both sides, which catches a little of the light.
    fn hillside(&self, ink: &mut impl Ink, pieces: Range<usize>) {
        /// It runs this far out and down (m).
        const TO: [f32; 2] = [5.0, -2.4];
        /// Less light than this does not show, nor does it on smaller road (px a metre).
        const LEAST: f32 = 0.0017;
        const SMALL: f32 = 1.5;
        /// So much of the way to where the feet of neighbouring places would meet.
        const ROOM: f32 = 0.85;
        for (e, (_, side)) in SIDES.into_iter().enumerate() {
            // Inside a tight bend the slope is shorter, or it would fold over itself.
            let bend = |i: usize| {
                let goes = self.spots[i].goes_on;
                if goes {
                    side * self.spots[i].turn(&self.spots[i + 1])
                } else {
                    0.0
                }
            };
            let reach = |i: usize| {
                let bend = bend(i).max(i.checked_sub(1).map_or(0.0, bend));
                ((ROOM / bend.max(1e-3) - self.spots[i].shot.half) / TO[0]).clamp(0.05, 1.0)
            };
            let light = |i: usize| self.beside[i][e].slope;
            self.lay(
                ink,
                pieces.clone(),
                Spot::PERIOD,
                |i| {
                    let shows = self.mean(i, |s| s.scale) > SMALL && light(i)[0].max(light(i + 1)[0]) > LEAST;
                    shows.then(|| atlas::pick(&HILL, self.along(i, e)))
                },
                |i, level, metre| {
                    let (s, c) = (&self.spots[i], atlas::VERGE[level]);
                    let far = reach(i);
                    let foot = s.at(self.view, side * (s.shot.half + TO[0] * far), TO[1] * far);
                    let rows = [c.y + 0.5, c.y + c.h - 0.5];
                    let light = light(i).map(|v| v / SLOPE);
                    cross(
                        [self.edges[i][e], foot],
                        c.x + metre * HILL[level],
                        rows,
                        light,
                        s.place.lasts(),
                    )
                },
            );
        }
    }

    /// The guard stones behind the road, which show their lit side, or those between the lens and
    /// the road, which show their back.
    fn stones(&self, ink: &mut impl Ink, pieces: Range<usize>, near: bool) {
        /// Smaller near stones than this (px a metre) are left out.
        const SMALL: f32 = 2.6;
        /// Edge on there is nothing to see of a stone.
        const EDGE_ON: f32 = 0.05;
        /// From this luminance on the light presses the grain of a stone together.
        const STRONG: f32 = 0.56;
        let [low, high] = if near {
            [(THICK, 0.0), (THICK, SHOWN)]
        } else {
            [(0.0, 0.0), (0.05, SHOWN)]
        };
        for (e, (_, side)) in SIDES.into_iter().enumerate() {
            let scale = |i: usize| {
                let out = 0.5 * (self.beside[i][e].outside + self.beside[i + 1][e].outside);
                let scale = self.mean(i, |s| s.scale);
                let shows = out.abs() > EDGE_ON && (out > 0.0) == near && (!near || scale > SMALL);
                (shows && self.most(i, |s| s.place.cover) > 0.0).then_some(scale)
            };
            for i in pieces.clone().rev() {
                if self.spots[i].goes_on && scale(i).is_some_and(|s| s > SMALL) {
                    self.stone_ends(ink, i, side, near);
                }
            }
            self.lay(
                ink,
                pieces.clone(),
                Spot::PERIOD,
                |i| {
                    let level = atlas::pick(&STONE, (0.8 * scale(i)?).max(0.7 * self.along(i, e)));
                    let light = |i: usize| luminance(self.stone(i, e, near));
                    let strong = !near && 0.5 * (light(i) + light(i + 1)) > STRONG;
                    Some((if near { 2 } else { usize::from(strong) }, level))
                },
                |i, (picture, level), metre| {
                    let (s, c) = (&self.spots[i], atlas::STONES[picture][level]);
                    let ends = [low, high].map(|(out, up)| s.at(self.view, side * (s.shot.half + out), up));
                    let mean = if near { TOP } else { FACE };
                    let light = self.stone(i, e, near).map(|v| v / mean);
                    let cover = solid(s.place.cover, near);
                    cross(ends, c.x + metre * STONE[level], [c.y, c.y + c.h], light, cover)
                },
            );
        }
    }

    /// The light on one side of the stones at a place.
    fn stone(&self, i: usize, edge: usize, near: bool) -> [f32; 3] {
        let b = &self.beside[i][edge];
        if (b.outside > 0.0) == near {
            b.stone
        } else {
            stone(&self.spots[i], edge, near)
        }
    }

    /// The ends of the stones that meet the lamps head on, where the lens can see them.
    fn stone_ends(&self, ink: &mut impl Ink, i: usize, side: f32, near: bool) {
        /// So much of an end shines (m): its corners are round.
        const WIDE: f32 = 0.48;
        const ROUND: f32 = 0.07;
        let (older, newer) = (&self.spots[i + 1], &self.spots[i]);
        let (from, long) = (older.along, self.long(i));
        let mut at = ((from - 0.5 * GAP) / PITCH).ceil() * PITCH + 0.5 * GAP;
        while at < from + long {
            let k = (at - from) / long;
            let s = older.towards(newer, k);
            let (left, ahead) = s.lens();
            if ahead < -1e-3 {
                // The stone before it hides the rest.
                let shows = WIDE.min(GAP * (left - side * s.shot.half).abs() / -ahead);
                let rim = 0.5 * (THICK - WIDE);
                let out = if near {
                    [THICK - rim, THICK - rim - shows]
                } else {
                    [rim, rim + shows]
                };
                let corner = |out: f32, up: f32| s.at(self.view, side * (s.shot.half + out), up);
                let up = HIGH - ROUND;
                let [a, b] = out.map(|out| [corner(out, 0.0), corner(out, up)]);
                let high = (a[1].0 - a[0].0).length() / HIGH;
                let wide = (b[0].0 - a[0].0).length() / WIDE;
                let level = atlas::pick(&STONE, (0.8 * high).max(0.7 * wide));
                let c = atlas::STONES[1][level];
                let metre = (at + 1.0 + if side > 0.0 { 3.7 } else { 0.0 }) % Spot::PERIOD;
                let rows = [c.y, c.y + c.h * HIGH / SHOWN];
                let (old, new) = (older.place.stone_end(), newer.place.stone_end());
                let light = std::array::from_fn(|n| (old[n] + (new[n] - old[n]) * k) / FACE);
                let cover = older.place.cover + (newer.place.cover - older.place.cover) * k;
                for (ends, metre) in [(a, metre), (b, metre + WIDE)] {
                    ink.to(cross(ends, c.x + metre * STONE[level], rows, light, solid(cover, near)));
                }
                ink.lift();
            }
            at += PITCH;
        }
    }

    /// Lays light on the road.
    fn pool<K: Copy + PartialEq>(
        &self,
        ink: &mut impl Ink,
        pieces: Range<usize>,
        picture: impl Fn(usize) -> Option<K>,
        pool: impl Fn(&Spot, K) -> Pool,
    ) {
        self.lay(ink, pieces, f32::INFINITY, picture, |i, key, _| {
            let s = &self.spots[i];
            let p = pool(s, key);
            let rows = SIDES.map(|(_, side)| {
                let across = side * s.shot.half - p.middle;
                p.cell.row(p.width, if p.mirrored { -across } else { across })
            });
            cross(self.edges[i], p.column, rows, p.light, p.cover)
        });
    }

    /// The bend of a piece: its picture, and whether that is mirrored.
    fn bend(&self, i: usize) -> (usize, bool) {
        let bend = self.mean(i, |s| s.shot.bend);
        (atlas::bend(bend), bend < 0.0)
    }

    /// The light on the road under its surface: head lamps, tail lamps, stop lamps, and the
    /// hatching between the two trails of a slide.
    fn light(&self, ink: &mut impl Ink, pieces: Range<usize>) {
        /// Less than this does not show.
        const LEAST: f32 = 0.02;
        let lamps = |s: &Spot| [s.place.peak / FRESH / THROUGH; 3];
        let shift = |s: &Spot| s.place.shift_colour().map(|v| v / THROUGH);
        let straight = |cells: &'static [Cell; 17], s: &Spot, (bend, mirrored): (usize, bool), light, cover| Pool {
            cell: cells[bend],
            column: cells[bend].column(EXPOSURE, s.place.tone),
            width: LANE,
            middle: 0.0,
            mirrored,
            light,
            cover,
        };
        // The nose of a sliding car is half the split to one side, its tail to the other.
        let aside = |cell: Cell, scale: Scale, value: f32, middle: f32, light, cover| Pool {
            cell,
            column: cell.column(scale, value),
            width: SLIDE,
            middle,
            mirrored: false,
            light,
            cover,
        };
        let lit = |i: usize| self.most(i, |s| s.place.seen) > 0.0;
        let sliding = |i: usize| lit(i) && self.most(i, |s| s.place.slide) > 0.01;
        let shifting = |i: usize| lit(i) && self.most(i, |s| s.place.shift) > LEAST;
        let runs = |i: usize| self.spots[i].place.slide.min(self.spots[i + 1].place.slide) < 0.99;
        let all = || pieces.clone();

        self.pool(
            ink,
            all(),
            |i| (lit(i) && runs(i)).then(|| self.bend(i)),
            |s, bend| straight(&atlas::LIGHT[1], s, bend, lamps(s), 1.0),
        );
        self.pool(
            ink,
            all(),
            |i| sliding(i).then_some(()),
            |s, ()| {
                let (middle, cover) = (0.5 * s.shot.split, s.place.slide);
                aside(atlas::FRONT[1], EXPOSURE, s.place.tone, middle, lamps(s), cover)
            },
        );
        self.pool(
            ink,
            all(),
            |i| (shifting(i) && runs(i)).then(|| self.bend(i)),
            |s, bend| straight(&atlas::LIGHT[0], s, bend, shift(s), s.place.shift),
        );
        self.pool(
            ink,
            all(),
            |i| (shifting(i) && sliding(i)).then_some(()),
            |s, ()| {
                let (middle, cover) = (0.5 * s.shot.split, s.place.shift * s.place.slide);
                aside(atlas::FRONT[0], EXPOSURE, s.place.tone, middle, shift(s), cover)
            },
        );
        let red = |i: usize| lit(i) && self.most(i, |s| s.place.red * (1.0 - s.place.slide)) > LEAST;
        self.pool(
            ink,
            all(),
            |i| red(i).then_some(()),
            |s, ()| Pool {
                cell: atlas::RED,
                column: atlas::RED.column(STRENGTH, s.place.red),
                width: LANE,
                middle: 0.0,
                mirrored: false,
                light: [1.0; 3],
                cover: 1.0 - s.place.slide,
            },
        );
        let tail = |s: &Spot| s.place.slide * (1.0 - s.shot.brake);
        let tails = |i: usize| (sliding(i) && self.most(i, tail) > LEAST).then(|| self.mean(i, |s| s.shot.split) < 0.0);
        self.pool(ink, all(), tails, |s, mirrored| Pool {
            mirrored,
            ..aside(
                atlas::TAIL,
                EXPOSURE,
                s.place.tone,
                -0.5 * s.shot.split,
                lamps(s),
                tail(s),
            )
        });
        let rear = |i: usize| sliding(i) && self.most(i, |s| s.place.rear) > LEAST;
        self.pool(
            ink,
            all(),
            |i| rear(i).then_some(()),
            |s, ()| {
                let (middle, cover) = (-0.5 * s.shot.split, s.place.slide);
                aside(atlas::REAR, STRENGTH, s.place.rear, middle, [1.0; 3], cover)
            },
        );
        self.lay(
            ink,
            all(),
            16.0,
            |i| sliding(i).then_some(()),
            |i, (), metre| {
                let (s, c) = (&self.spots[i], atlas::HATCH);
                let half = 0.5 * s.shot.split;
                let ends = [half, -half].map(|across| s.at(self.view, across, 0.0));
                let wide = half.abs().min(HATCH_HALF - 0.03) * HATCH;
                let middle = c.y + HATCH_HALF * HATCH;
                cross(
                    ends,
                    c.x + metre * HATCH,
                    [middle + wide, middle - wide],
                    [1.0; 3],
                    s.place.hatch(),
                )
            },
        );
    }

    /// The asphalt: it takes light away.
    fn asphalt(&self, ink: &mut impl Ink, pieces: Range<usize>) {
        self.lay(
            ink,
            pieces,
            Spot::PERIOD,
            |i| {
                if self.most(i, |s| s.place.cover) <= 0.0 {
                    return None;
                }
                let ([a, b], [c, d]) = (self.edges[i].map(|e| e.0), self.edges[i + 1].map(|e| e.0));
                let (along, over) = ((a + b - c - d) * 0.5, (a + c - b - d) * 0.5);
                let length = along.length().max(1e-6);
                // Its width as the lens sees it, square to the road.
                let wide = (along.x * over.y - along.y * over.x).abs() / length;
                let (cell, density) = atlas::road(
                    self.mean(i, |s| s.shot.half),
                    length / self.long(i),
                    wide.max(0.5 * over.length()),
                );
                Some((cell, density))
            },
            |i, (c, density), metre| {
                let cover = self.spots[i].place.cover;
                cross(self.edges[i], c.x + metre * density, [c.y + c.h, c.y], [1.0; 3], cover)
            },
        );
    }

    /// Strong light burns through the asphalt.
    fn burn(&self, ink: &mut impl Ink, pieces: Range<usize>) {
        /// Weaker light (stops) does not, and on smaller road (px a metre) it does not show.
        const WEAK: f32 = -1.8;
        const SMALL: [f32; 2] = [4.0, 5.5];
        const LEAST: f32 = 0.02;
        let open = |s: &Spot| {
            let large = ((s.scale - SMALL[0]) / (SMALL[1] - SMALL[0])).clamp(0.0, 1.0);
            (1.0 - s.shot.glow.clamp(0.0, 1.0)) * large
        };
        for (warm, light) in [(1, None), (0, Some(()))] {
            let part = |s: &Spot| open(s) * if warm == 1 { 1.0 - s.place.shift } else { s.place.shift };
            let light = |s: &Spot| match light {
                None => [s.place.peak / FRESH; 3],
                Some(()) => s.place.shift_colour(),
            };
            let on = |i: usize, share: &dyn Fn(&Spot) -> f32| {
                self.most(i, |s| s.place.tone) > WEAK && self.most(i, share) > LEAST
            };
            let runs = |s: &Spot| part(s) * (1.0 - s.place.slide);
            self.pool(
                ink,
                pieces.clone(),
                |i| on(i, &runs).then(|| self.bend(i)),
                |s, (bend, mirrored)| Pool {
                    cell: atlas::BURN[warm][bend],
                    column: atlas::BURN[warm][bend].column(EXPOSURE, s.place.tone),
                    width: LANE,
                    middle: 0.0,
                    mirrored,
                    light: light(s),
                    cover: runs(s),
                },
            );
            let slides = |s: &Spot| part(s) * s.place.slide;
            self.pool(
                ink,
                pieces.clone(),
                |i| on(i, &slides).then_some(()),
                |s, ()| Pool {
                    cell: atlas::FRONT_BURN[warm],
                    column: atlas::FRONT_BURN[warm].column(EXPOSURE, s.place.tone),
                    width: SLIDE,
                    middle: 0.5 * s.shot.split,
                    mirrored: false,
                    light: light(s),
                    cover: slides(s),
                },
            );
        }
    }

    /// An upshift paints one line across the road.
    fn upshifts(&self, ink: &mut impl Ink, pieces: Range<usize>) {
        /// Half its length (m), its share of the road's width, and its light: warm white.
        const HALF: f32 = 0.272;
        const WIDE: f32 = 0.92;
        const WARM: [f32; 3] = [0.88, 0.763, 0.485];
        for i in pieces.rev().filter(|i| self.spots[*i].upshift) {
            let s = &self.spots[i];
            if s.place.lasts() < 0.05 || !s.goes_on {
                continue;
            }
            let [a, b] = [0.5 * (1.0 + WIDE), 0.5 * (1.0 - WIDE)]
                .map(|k| self.edges[i][1].0 + (self.edges[i][0].0 - self.edges[i][1].0) * k);
            let older = self.edges[i + 1].map(|e| e.0);
            let along = (self.edges[i][0].0 + self.edges[i][1].0 - older[0] - older[1]) * 0.5;
            let per = along.length() / self.long(i).max(1e-3);
            let step = along * ((HALF * per * 2.0).max(1.5) * 0.5 / along.length().max(1e-6)) * 2.0;
            let thin = (HALF * 2.0 * per / 1.5).min(1.0).powf(1.5);
            let colour = s.place.shift_colour();
            let light = std::array::from_fn(|n| WARM[n] * (1.0 - s.place.shift) + colour[n] * s.place.shift);
            let cover = s.place.lasts() * thin * s.place.open_light();
            let c = atlas::MARK;
            // Its rows lie along the road: the line is soft before and behind.
            for (p, column) in [(a, c.x + 1.0), (b, c.x + c.w - 1.0)] {
                let ends = [(p - step, 1.0), (p + step, 1.0)];
                ink.to(cross(ends, column, [c.y + 0.5, c.y + c.h - 0.5], light, cover));
            }
            ink.lift();
        }
    }

    /// Half the width of a lamp line's picture (px).
    fn thick(scale: f32) -> f32 {
        2.6 * (0.55 * scale).max(1.7)
    }

    /// The lines that the lamps themselves draw: they add to the picture and cover nothing.
    fn lamps(&self, ink: &mut impl Ink, pieces: Range<usize>) {
        /// The parts of a line, the exposure (stops) under which each is out, and whether it takes
        /// the shift colour.
        type Part = (&'static [Cell; 3], fn(&Lamps) -> f32, f32, bool);
        const PARTS: [Part; 5] = [
            (&atlas::GLOW, |l| l.glow, -5.6, true),
            (&atlas::STOP, |l| l.stop, -8.9, false),
            (&atlas::EMBER, |l| l.ember, -5.0, false),
            (&atlas::WHITE, |l| l.white, -8.6, false),
            (&atlas::HOT, |l| l.hot, -8.6, false),
        ];
        /// Brightest line the pictures are made for.
        const BRIGHT: f32 = 0.85;
        if pieces.is_empty() {
            return;
        }
        ink.expose(true);
        for (axle, (rails, lamps)) in self.rails.iter().zip(&self.lamps).enumerate() {
            let parted = |i: usize| axle == 0 || self.parted(i);
            if !pieces.clone().any(parted) {
                continue;
            }
            for (hand, rail) in rails.iter().enumerate() {
                for (cells, level, out, shift) in PARTS {
                    self.lay(
                        ink,
                        pieces.clone(),
                        f32::INFINITY,
                        |i| {
                            let on = level(&lamps[i]).max(level(&lamps[i + 1])) > out;
                            // Far away the pair is one line.
                            let own = hand == 0 || self.most(i, |s| s.scale) >= PAIR;
                            let thick = Self::thick(self.mean(i, |s| s.scale));
                            (on && own && parted(i)).then(|| [15.0, 7.0].iter().filter(|t| thick <= **t).count())
                        },
                        |i, size, _| {
                            let (s, c) = (&self.spots[i], cells[size]);
                            let light = if shift { s.place.shift_hue() } else { [1.0; 3] };
                            let light = light.map(|v| v * s.place.line / BRIGHT);
                            let column = c.column(LAMP, level(&lamps[i]));
                            cross(rail[i].ends(), column, rail[i].rows(&c), light, s.place.film)
                        },
                    );
                }
            }
        }
        ink.expose(false);
    }
}

/// The line that one lamp draws, as far as the road goes.
fn rail(view: &View, spots: &[Spot], axle: f32, out: f32) -> [Rail; Road::MOST] {
    let mut line = [Rail::default(); Road::MOST];
    for (rail, s) in line.iter_mut().zip(spots) {
        let one = s.scale < PAIR;
        rail.at = s.at(view, axle * s.shot.split + if one { 0.0 } else { out }, LAMP_UP).0;
        rail.thick = Picture::thick(s.scale) * if one { 1.1 } else { 1.0 };
        rail.room = [rail.thick; 2];
    }
    let runs = |i: usize| spots[i].goes_on && i + 1 < spots.len();
    for i in 0..spots.len() {
        let newer = if i > 0 && runs(i - 1) { i - 1 } else { i };
        let older = if runs(i) { i + 1 } else { i };
        line[i].side = (line[newer].at - line[older].at).perp().normalize_or_zero();
    }
    // Inside a tight bend both sides would meet: the line ends just before that.
    for i in (0..spots.len()).filter(|i| runs(*i)) {
        let (way, turn) = (line[i].at - line[i + 1].at, line[i].side - line[i + 1].side);
        let bend = turn.dot(way) / way.dot(way).max(1e-6);
        if bend != 0.0 {
            let (inside, room) = (usize::from(bend > 0.0), 0.9 / bend.abs());
            for rail in &mut line[i..=i + 1] {
                rail.room[inside] = rail.room[inside].min(room);
            }
        }
    }
    line
}

/// The line of a lamp at one place.
#[derive(Debug, Clone, Copy, Default)]
struct Rail {
    at: Vec2,
    /// Square to the line, 1 px long.
    side: Vec2,
    /// Half the width of its picture (px), and as much of it as there is room for on each side.
    thick: f32,
    room: [f32; 2],
}

impl Rail {
    fn ends(&self) -> [At; 2] {
        let [a, b] = self.room;
        [(self.at + self.side * a, 1.0), (self.at - self.side * b, 1.0)]
    }

    /// The rows of a picture at both ends.
    fn rows(&self, c: &Cell) -> [f32; 2] {
        let [a, b] = self.room.map(|room| 0.5 * c.h * room / self.thick.max(1e-6));
        let middle = c.y + 0.5 * c.h;
        [middle - a, middle + b]
    }
}

/// A near stone is never clear: the lit road behind it would shine through.
fn solid(cover: f32, near: bool) -> f32 {
    if cover > 0.97 || near && cover > 0.02 {
        1.0
    } else {
        cover
    }
}

/// Relative luminance of a linear colour (Rec. 709).
fn luminance(c: [f32; 3]) -> f32 {
    0.2126 * c[0] + 0.7152 * c[1] + 0.0722 * c[2]
}

#[cfg(test)]
mod tests {
    use super::super::atlas::{ALONG, BURN, HATCH, HILL, LIGHT, ROAD, STONE, STONES, VERGE};
    use super::super::drive::{Drive, CRUISE, PASS, SHIFT, VIEWS};
    use super::super::light::Look;
    use super::super::road::Spot;
    use super::*;

    /// One strip, and whether it lies over the picture like a second exposure.
    struct Strip {
        twice: bool,
        nodes: Vec<RibbonNode>,
    }

    #[derive(Default)]
    struct List {
        strips: Vec<Strip>,
        open: bool,
        twice: bool,
    }

    impl Ink for List {
        fn to(&mut self, node: RibbonNode) {
            if !self.open {
                let twice = self.twice;
                self.strips.push(Strip {
                    twice,
                    nodes: Vec::new(),
                });
                self.open = true;
            }
            self.strips.last_mut().unwrap().nodes.push(node);
        }

        fn lift(&mut self) {
            self.open = false;
        }

        fn expose(&mut self, twice: bool) {
            assert!(!self.open, "a strip changes its blend");
            self.twice = twice;
        }
    }

    impl Strip {
        /// Where the lamp itself runs through a node of its line: at the middle of the picture.
        fn lamp(&self, n: usize) -> Vec2 {
            use atlas::{EMBER, GLOW, HOT, STOP, WHITE};
            let cells = [WHITE, HOT, EMBER, STOP, GLOW].concat();
            let cell = cells[self.one_of(&cells, 0.0).expect("a lamp")];
            let (_, [a, b]) = self.texels(n);
            let ends = self.nodes[n].ends;
            ends[0] + (ends[1] - ends[0]) * ((cell.y + 0.5 * cell.h - a) / (b - a))
        }

        /// Column and rows of a node, in texels.
        fn texels(&self, n: usize) -> (f32, [f32; 2]) {
            let uv = self.nodes[n].uv;
            assert!((uv[0].x - uv[1].x).abs() < 1e-7, "a column of the picture");
            (uv[0].x * SIZE[0], uv.map(|uv| uv.y * SIZE[1]))
        }

        fn lies_in(&self, cell: &Cell, past: f32) -> bool {
            (0..self.nodes.len()).all(|n| {
                let (x, rows) = self.texels(n);
                let on = |v: f32, from: f32, long: f32| v > from - 0.02 && v < from + long + 0.02;
                on(x, cell.x, cell.w + past) && rows.iter().all(|y| on(*y, cell.y, cell.h))
            })
        }

        fn one_of<'a>(&self, cells: impl IntoIterator<Item = &'a Cell>, past: f32) -> Option<usize> {
            cells.into_iter().position(|c| c.w > 0.0 && self.lies_in(c, past))
        }
    }

    struct Scene {
        road: Road,
        view: View,
        list: List,
    }

    fn scene(drive: Drive, spec: &super::super::lens::Spec, look: &Look) -> Scene {
        let (road, view) = (drive.road(spec, look), drive.view(spec));
        let mut list = List::default();
        paint(&mut list, &road, &view);
        assert!(!list.open && !list.twice, "it ends as it began");
        Scene { road, view, list }
    }

    /// A pass with a slide through its last bend and its brakes on before it.
    fn slide() -> Drive {
        let spec = VIEWS[0];
        let mut d = Drive::new().drive(&PASS[..8], &spec);
        d.slip = 0.5;
        d.drive(
            &[
                (30.0, 0.0, 18.0, 1.0),
                (24.0, 1.0 / 16.0, 13.0, 0.0),
                (20.0, 1.0 / 30.0, 14.0, 0.6),
            ],
            &spec,
        )
    }

    fn scenes() -> Vec<Scene> {
        let mut out = Vec::new();
        for spec in VIEWS {
            for look in [CRUISE, SHIFT] {
                for legs in [7, 13, PASS.len()] {
                    out.push(scene(Drive::new().drive(&PASS[..legs], &spec), &spec, &look));
                }
            }
        }
        out.push(scene(slide(), &VIEWS[0], &CRUISE));
        out.push(scene(slide(), &VIEWS[0], &SHIFT));
        out
    }

    /// The road's edges at a place, the driver's left one first.
    fn edges(s: &Spot, view: &View) -> [Vec2; 2] {
        [1.0, -1.0].map(|side| s.at(view, side * s.shot.half, 0.0).0)
    }

    fn near(a: Vec2, b: Vec2) -> bool {
        (a - b).length() < 0.02
    }

    impl Scene {
        /// The places of the road that a strip runs over from edge to edge.
        fn places(&self, strip: &Strip) -> Option<Vec<usize>> {
            let at = |n: &RibbonNode| {
                self.road.spots().iter().position(|s| {
                    let e = edges(s, &self.view);
                    near(e[0], n.ends[0]) && near(e[1], n.ends[1])
                })
            };
            strip.nodes.iter().map(at).collect()
        }

        /// The strips of the asphalt, each with its place in the order, density and spots.
        fn surface(&self) -> Vec<(usize, f32, Vec<usize>)> {
            let cells: Vec<(f32, Cell)> = ROAD
                .iter()
                .flat_map(|c| {
                    c.iter()
                        .zip(ALONG)
                        .flat_map(|(row, d)| row.iter().map(move |c| (d, *c)))
                })
                .collect();
            let mut out = Vec::new();
            for (k, strip) in self.list.strips.iter().enumerate() {
                let Some(c) = strip.one_of(cells.iter().map(|c| &c.1), 3.0) else {
                    continue;
                };
                out.push((k, cells[c].0, self.places(strip).expect("places of the road")));
            }
            out
        }
    }

    #[test]
    fn every_strip_reads_one_picture_only() {
        let all = super::super::atlas::every_cell();
        for scene in scenes() {
            assert!(scene.list.strips.len() > 20);
            for strip in &scene.list.strips {
                assert!(strip.nodes.len() > 1, "a strip has a length");
                let hits = all.iter().filter(|c| strip.lies_in(c, 3.0)).count();
                assert_eq!(hits, 1, "{:?}", strip.texels(0));
            }
        }
    }

    #[test]
    fn all_of_the_road_that_shows_is_paved_once() {
        for scene in scenes() {
            let spots = scene.road.spots();
            let mut times = vec![0; spots.len()];
            for (_, _, places) in scene.surface() {
                for w in places.windows(2) {
                    assert_eq!(w[1] + 1, w[0], "from the older place to the newer one");
                    times[w[1]] += 1;
                }
            }
            for (i, s) in spots.iter().enumerate().filter(|(_, s)| s.goes_on) {
                let shows = s.place.cover.max(spots[i + 1].place.cover) > 0.0;
                assert_eq!(times[i], usize::from(shows), "{} m", s.back);
            }
        }
    }

    #[test]
    fn the_asphalt_stays_where_it_is() {
        for scene in scenes() {
            for (k, density, places) in scene.surface() {
                let strip = &scene.list.strips[k];
                let cells: Vec<Cell> = ROAD.iter().flatten().flatten().copied().collect();
                let cell = cells[strip.one_of(&cells, 3.0).unwrap()];
                for (n, i) in places.iter().enumerate() {
                    let metre = (strip.texels(n).0 - cell.x) / density;
                    let off = (metre - scene.road.spots()[*i].along).rem_euclid(Spot::PERIOD);
                    assert!(off.min(Spot::PERIOD - off) < 0.01, "{metre} at {i}");
                }
            }
        }
    }

    #[test]
    fn newer_road_lies_over_older_road() {
        for scene in scenes() {
            let order: Vec<usize> = scene.surface().into_iter().flat_map(|(_, _, p)| p).collect();
            assert!(order.windows(2).all(|w| w[1] <= w[0]), "{order:?}");
            // And the light of a piece lies under its own asphalt, but over that of older road.
            let surface = scene.surface();
            let mut under = 0;
            for (k, strip) in scene.list.strips.iter().enumerate() {
                if strip.one_of(LIGHT.iter().flatten(), 0.0).is_none() {
                    continue;
                }
                let lit = scene.places(strip).expect("light on the road");
                for (j, _, places) in &surface {
                    let (from, to) = (places[places.len() - 1].max(lit[lit.len() - 1]), places[0].min(lit[0]));
                    if from < to {
                        assert!(k < *j, "light over its own asphalt");
                        under += 1;
                    } else if places[places.len() - 1] >= lit[0] + BLOCK {
                        assert!(k > *j, "light under the asphalt of older road");
                    }
                }
            }
            assert!(under > 5, "{under}");
        }
    }

    #[test]
    fn a_stone_shows_the_lens_its_lit_side_or_its_back() {
        let (mut lit, mut back) = (0, 0);
        for scene in scenes() {
            let spots = scene.road.spots();
            for strip in &scene.list.strips {
                let Some(picture) = STONES.iter().position(|cells| strip.one_of(cells, 3.0).is_some()) else {
                    continue;
                };
                // Its foot stands at the edge of the road, or a stone's thickness out.
                let out = if picture == 2 { 0.614 } else { 0.0 };
                let foot = |s: &Spot, side: f32| s.at(&scene.view, side * (s.shot.half + out), 0.0).0;
                for n in strip.nodes.windows(2) {
                    let beside = |i: &usize, side: f32| {
                        near(foot(&spots[i + 1], side), n[0].ends[0]) && near(foot(&spots[*i], side), n[1].ends[0])
                    };
                    let Some((i, side)) = [1.0, -1.0]
                        .into_iter()
                        .find_map(|side| (0..spots.len() - 1).find(|i| beside(i, side)).map(|i| (i, side)))
                    else {
                        // The ends of the stones stand between two places.
                        assert_eq!((picture, strip.nodes.len()), (1, 2));
                        continue;
                    };
                    let over = [i, i + 1].map(|i| {
                        let (left, ahead) = spots[i].lens();
                        (side * left - spots[i].shot.half) / left.hypot(ahead)
                    });
                    if over.iter().all(|o| *o > 0.0) {
                        assert_eq!(picture, 2, "the lens stands behind it: {over:?}");
                        back += 1;
                    } else if over.iter().all(|o| *o < 0.0) {
                        assert!(picture < 2, "the lens stands on the road's side: {over:?}");
                        lit += 1;
                    }
                }
            }
        }
        assert!(lit > 200 && back > 100, "{lit} {back}");
    }

    #[test]
    fn stones_between_the_lens_and_the_road_come_after_it() {
        let mut seen = 0;
        for scene in scenes() {
            let (spots, surface) = (scene.road.spots(), scene.surface());
            for (k, strip) in scene.list.strips.iter().enumerate() {
                if strip.one_of(&STONES[2], 3.0).is_none() {
                    continue;
                }
                let foot = |s: &Spot, side: f32| s.at(&scene.view, side * (s.shot.half + 0.614), 0.0).0;
                let newest = strip.nodes[strip.nodes.len() - 1].ends[0];
                let i = spots
                    .iter()
                    .position(|s| [1.0, -1.0].iter().any(|side| near(foot(s, *side), newest)))
                    .expect("a stone beside the road");
                // The road beside it and the next 18 m towards the car, but for a gap in between.
                let end = (0..i).rev().find(|n| !spots[*n].goes_on).map_or(0, |n| n + 1);
                for (j, _, places) in &surface {
                    let newest = places[places.len() - 1];
                    if newest <= i && newest >= end && spots[newest].back > spots[i].back - 18.0 {
                        assert!(*j < k, "{} m before {} m", spots[i].back, spots[newest].back);
                        seen += 1;
                    }
                }
            }
        }
        assert!(seen > 50, "{seen}");
    }

    #[test]
    fn the_outside_of_a_bend_is_the_bright_side_of_its_light() {
        let spec = VIEWS[0];
        for hand in [1.0, -1.0] {
            let d = Drive::new().drive(&[(200.0, 0.0, 20.0, 0.0), (60.0, hand / 16.0, 13.0, 0.0)], &spec);
            let scene = scene(d, &spec, &CRUISE);
            let mut seen = 0;
            for strip in &scene.list.strips {
                let Some(b) = strip.one_of(&LIGHT[1], 0.0).filter(|b| *b > 8) else {
                    continue;
                };
                // The beam runs straight on, so the cells are bright towards their first row.
                let (_, [left, right]) = strip.texels(0);
                assert!((left - right) * hand > 5.0, "bend {b}: {left} {right}");
                seen += 1;
            }
            assert!(seen > 0);
        }
    }

    #[test]
    fn the_lamp_lines_run_over_the_road_at_the_height_of_the_lamps() {
        for scene in scenes() {
            let spots = scene.road.spots();
            let mut seen = 0;
            for strip in scene.list.strips.iter().filter(|s| s.twice) {
                for (i, n) in strip.nodes.iter().enumerate() {
                    let middle = strip.lamp(i);
                    let hit = spots.iter().any(|s| {
                        let axles = [0.5, -0.5].map(|k| k * s.shot.split);
                        let across = axles.into_iter().flat_map(|a| [a - 0.72, a, a + 0.72]);
                        across
                            .into_iter()
                            .any(|a| (s.at(&scene.view, a, 0.66).0 - middle).length() < 0.6)
                    });
                    assert!(hit, "{middle:?}");
                    assert_eq!(n.depth[0], n.depth[1]);
                    seen += 1;
                }
            }
            assert!(seen > 60, "{seen}");
        }
    }

    /// A car that turns round and round on the spot, three metres from the middle.
    fn doughnuts() -> Scene {
        let spec = VIEWS[0];
        let d = Drive::new().drive(&[(90.0, 0.0, 14.0, 0.0), (60.0, 1.0 / 3.0, 6.0, 0.0)], &spec);
        scene(d, &spec, &CRUISE)
    }

    #[test]
    fn no_strip_folds_over_itself() {
        // The ribbon draws nothing where two neighbouring cross-sections meet: a hole in the road.
        let folds = |a: &RibbonNode, b: &RibbonNode| {
            let off = |of: &RibbonNode, p: Vec2| (of.ends[1] - of.ends[0]).normalize_or_zero().cross(p - of.ends[0]);
            let meet = |of: &RibbonNode, by: &RibbonNode| {
                let [u, v] = by.ends.map(|p| off(of, p));
                u * v < 0.0 && u.abs().min(v.abs()) > 0.3
            };
            meet(a, b) && meet(b, a)
        };
        let mut found = Vec::new();
        for (at, scene) in scenes().into_iter().chain([doughnuts()]).enumerate() {
            for strip in &scene.list.strips {
                let count = strip.nodes.windows(2).filter(|w| folds(&w[0], &w[1])).count();
                if count > 0 {
                    found.push((at, count, strip.one_of(&VERGE, 3.0), strip.texels(0)));
                }
            }
        }
        assert!(
            found.is_empty(),
            "{} strips, the first {:?}",
            found.len(),
            &found[..found.len().min(12)]
        );
    }

    #[test]
    fn a_lamp_line_does_not_fold_over_itself() {
        let mut bent = 0;
        for scene in scenes() {
            for strip in scene.list.strips.iter().filter(|s| s.twice) {
                for (n, w) in strip.nodes.windows(2).enumerate() {
                    let way = strip.lamp(n + 1) - strip.lamp(n);
                    let steps = [0, 1].map(|e| (w[1].ends[e] - w[0].ends[e]).dot(way) / way.dot(way).max(1e-6));
                    assert!(
                        way.length() < 0.2 || steps.iter().all(|s| *s > 0.0),
                        "{steps:?} over {way:?}"
                    );
                    bent += usize::from(way.length() > 0.2 && steps.iter().any(|s| *s < 0.4));
                }
            }
        }
        assert!(bent > 10, "{bent}");
    }

    #[test]
    fn a_sliding_car_leaves_four_lines_and_two_pools() {
        let scene = scene(slide(), &VIEWS[0], &CRUISE);
        let spot = scene.road.spots()[2];
        assert!(spot.shot.split.abs() > 4.0, "{}", spot.shot.split);
        for axle in [0.5, -0.5] {
            for lamp in [0.72, -0.72] {
                let want = spot.at(&scene.view, axle * spot.shot.split + lamp, 0.66).0;
                let mut lines = scene.list.strips.iter().filter(|s| s.twice);
                let drawn = lines.any(|s| (0..s.nodes.len()).any(|n| (s.lamp(n) - want).length() < 0.6));
                assert!(drawn, "{axle} {lamp}");
            }
        }
        let has = |cell: Cell| scene.list.strips.iter().any(|s| s.lies_in(&cell, 0.0));
        assert!(has(atlas::FRONT[1]) && has(atlas::TAIL) && has(atlas::REAR) && has(HATCH));
        // The hatching lies between the two trails.
        let hatch = scene.list.strips.iter().find(|s| s.lies_in(&HATCH, 0.0)).unwrap();
        for n in &hatch.nodes {
            let hit = scene.road.spots().iter().any(|s| {
                let ends = [0.5, -0.5].map(|k| s.at(&scene.view, k * s.shot.split, 0.0).0);
                near(ends[0], n.ends[0]) && near(ends[1], n.ends[1])
            });
            assert!(hit);
        }
    }

    #[test]
    fn newer_road_hides_the_lamp_lines_of_a_leg_behind_it() {
        // Whether `p` lies inside the four corners, given in turn.
        let inside = |c: [Vec2; 4], p: Vec2| {
            let turn = |a: Vec2, b: Vec2| (b - a).x * (p - a).y - (b - a).y * (p - a).x;
            let t: Vec<f32> = (0..4).map(|k| turn(c[k], c[(k + 1) % 4])).collect();
            t.iter().all(|v| *v > 1.0) || t.iter().all(|v| *v < -1.0)
        };
        let mut hidden = 0;
        for scene in scenes() {
            let spots = scene.road.spots();
            let surface = scene.surface();
            for (k, strip) in scene.list.strips.iter().enumerate().filter(|(_, s)| s.twice) {
                for n in 0..strip.nodes.len() {
                    let middle = strip.lamp(n);
                    let of = |s: &&Spot| {
                        [-0.72, 0.0, 0.72].into_iter().any(|a| {
                            [0.5, -0.5]
                                .into_iter()
                                .any(|x| (s.at(&scene.view, a + x * s.shot.split, 0.66).0 - middle).length() < 0.02)
                        })
                    };
                    let Some(lamp) = spots.iter().find(of) else { continue };
                    for (j, _, places) in &surface {
                        for w in places.windows(2) {
                            let (old, new) = (&spots[w[0]], &spots[w[1]]);
                            let (a, b) = (edges(old, &scene.view), edges(new, &scene.view));
                            if !inside([a[0], a[1], b[1], b[0]], middle) || new.place.cover < 0.5 {
                                continue;
                            }
                            if lamp.back > old.back + 60.0 {
                                assert!(
                                    k < *j,
                                    "the line {} m back shines through the road {} m back",
                                    lamp.back,
                                    new.back
                                );
                                hidden += 1;
                            } else {
                                assert!(
                                    k > *j,
                                    "the line {} m back lies under its own road {} m back",
                                    lamp.back,
                                    new.back
                                );
                            }
                        }
                    }
                }
            }
        }
        assert!(hidden > 10, "{hidden}");
    }

    #[test]
    fn the_shift_colour_lies_on_the_newest_road_only() {
        let spec = VIEWS[0];
        let drive = || Drive::new().drive(&PASS, &spec);
        let neutral = |s: &Strip| s.one_of(LIGHT[0].iter().chain(&BURN[0]), 0.0).is_some();
        let calm = scene(drive(), &spec, &CRUISE);
        assert!(!calm.list.strips.iter().any(neutral));
        let now = scene(drive(), &spec, &SHIFT);
        let car = edges(&now.road.spots()[0], &now.view)[0];
        let (mut lit, mut at_the_car) = (0, false);
        for strip in now.list.strips.iter().filter(|s| neutral(s)) {
            for n in &strip.nodes {
                let hit = |s: &&Spot| near(edges(s, &now.view)[0], n.ends[0]);
                let spot = now.road.spots().iter().find(hit).expect("a place of the road");
                assert!(spot.back < 140.0, "{} m", spot.back);
                let c = n.tint;
                assert!(c.a < 0.03 || (c.b > c.r && c.r > c.g), "{c:?}");
                lit += 1;
            }
            at_the_car |= near(strip.nodes[strip.nodes.len() - 1].ends[0], car);
        }
        assert!(lit > 10 && at_the_car);
    }

    #[test]
    fn an_upshift_draws_a_line_across_the_road() {
        let spec = VIEWS[0];
        let mut d = Drive::new();
        d.shifts = 45.0;
        let scene = scene(d.drive(&PASS[..5], &spec), &spec, &CRUISE);
        let lines = scene
            .list
            .strips
            .iter()
            .filter(|s| s.lies_in(&atlas::MARK, 0.0))
            .count();
        let shifts = scene
            .road
            .spots()
            .iter()
            .filter(|s| s.upshift && s.place.seen > 0.1)
            .count();
        assert!(shifts > 2 && lines >= shifts, "{lines} for {shifts}");
        // From edge to edge, and soft before and behind: its rows lie along the road.
        for line in scene.list.strips.iter().filter(|s| s.lies_in(&atlas::MARK, 0.0)) {
            let (from, to) = (&line.nodes[0], &line.nodes[line.nodes.len() - 1]);
            let middle = |n: &RibbonNode| (n.ends[0] + n.ends[1]) * 0.5;
            let place = scene.road.spots().iter().filter(|s| s.upshift).min_by(|a, b| {
                let off = |s: &Spot| (s.at(&scene.view, 0.0, 0.0).0 - (middle(from) + middle(to)) * 0.5).length();
                off(a).total_cmp(&off(b))
            });
            let edges = edges(place.unwrap(), &scene.view);
            let wide = (middle(to) - middle(from))
                .dot((edges[1] - edges[0]).normalize_or_zero())
                .abs();
            let road = (edges[1] - edges[0]).length();
            assert!((0.85..1.0).contains(&(wide / road)), "{wide} px of {road}");
        }
    }

    #[test]
    fn the_end_of_a_stone_that_meets_the_lamps_shows_where_the_lens_can_see_it() {
        let mut seen = 0;
        for scene in scenes() {
            for strip in &scene.list.strips {
                let Some(l) = strip.one_of(&STONES[1], 3.0) else {
                    continue;
                };
                let metres = (strip.texels(strip.nodes.len() - 1).0 - strip.texels(0).0) / STONE[l];
                if strip.nodes.len() != 2 || metres > 0.6 {
                    continue;
                }
                // As high as a stone, and a part of its thickness wide.
                let up = strip
                    .nodes
                    .iter()
                    .map(|n| n.ends[0].y - n.ends[1].y)
                    .fold(f32::MAX, f32::min);
                let wide = (strip.nodes[0].ends[0] - strip.nodes[1].ends[0]).length();
                let scale = strip.nodes[0].depth[0];
                assert!(up > 0.0 && wide < up, "{up} {wide} at {scale} m");
                seen += 1;
            }
        }
        assert!(seen > 20, "{seen}");
    }

    #[test]
    fn the_hillside_falls_away_from_the_road_and_lies_under_everything() {
        for scene in scenes() {
            let hill = |s: &Strip| s.one_of(&VERGE, 3.0).is_some();
            let first = scene.list.strips.iter().position(|s| !hill(s)).unwrap();
            assert!(!scene.list.strips[first..].iter().any(hill));
            assert!(HILL.len() == VERGE.len());
        }
        assert!(scenes().iter().any(|s| s.list.strips[0].one_of(&VERGE, 3.0).is_some()));
    }

    /// Two kilometres of chicanes, sliding, braking and shifting all the way: every layer there
    /// is, on as many places as there can be.
    fn chicanes(spec: &super::super::lens::Spec, bend: f32, long: f32) -> Drive {
        let mut d = Drive::new();
        (d.slip, d.shifts) = (0.4, 21.0);
        let leg = |k: usize| (long, [bend, -1.1 * bend][k % 2], 17.0, 0.3 + 0.4 * (k % 2) as f32);
        let legs: Vec<_> = (0..(2100.0 / long) as usize).map(leg).collect();
        d.drive(&legs, spec)
    }

    #[test]
    fn the_car_is_never_left_out_however_much_there_is_to_paint() {
        for spec in VIEWS {
            for (bend, long) in [(0.06, 34.0), (0.09, 16.0), (0.03, 60.0)] {
                let scene = scene(chicanes(&spec, bend, long), &spec, &SHIFT);
                let nodes: usize = scene.list.strips.iter().map(|s| s.nodes.len()).sum();
                let oldest = scene.surface().first().map_or(0, |(_, _, p)| p[0]);
                let back = scene.road.spots()[oldest].back;
                assert!((NODES / 2..=NODES).contains(&nodes), "{nodes} for the last {back} m");
                assert!(back > 250.0, "{back} m");
                let car = edges(&scene.road.spots()[0], &scene.view)[0];
                let at_the_car =
                    |s: &Strip| s.lies_in(&atlas::FRONT[0], 0.0) && s.nodes.iter().any(|n| near(n.ends[0], car));
                assert!(scene.list.strips.iter().any(at_the_car), "the light at the car");
                assert!(scene.list.strips.last().unwrap().twice, "the lamps come last");
            }
        }
    }

    #[test]
    fn no_road_is_left_out_that_there_is_room_for() {
        for scene in scenes() {
            let nodes: usize = scene.list.strips.iter().map(|s| s.nodes.len()).sum();
            let picture = Picture::new(scene.road.spots(), &scene.view);
            let pieces = 0..scene.road.spots().len() - 1;
            let guess: f32 = pieces.map(|i| picture.cost(i)).sum();
            let off = guess / nodes as f32;
            assert!((1.0..1.2).contains(&off), "{guess} for {nodes}: {off}");
        }
    }

    #[test]
    fn an_ordinary_pass_takes_half_of_the_nodes_at_most() {
        for scene in scenes() {
            let nodes: usize = scene.list.strips.iter().map(|s| s.nodes.len()).sum();
            assert!(
                (300..=NODES / 2).contains(&nodes),
                "{nodes} for {}",
                scene.road.spots().len()
            );
        }
    }

    #[test]
    fn nothing_driven_draws_nothing() {
        let d = Drive::new();
        let mut list = List::default();
        paint(&mut list, &d.road(&VIEWS[0], &CRUISE), &d.view(&VIEWS[0]));
        assert!(list.strips.is_empty());
    }
}
