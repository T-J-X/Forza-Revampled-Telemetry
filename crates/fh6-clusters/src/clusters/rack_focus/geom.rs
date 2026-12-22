//! Where everything stands: one table per view. The coordinates are those of the scenes the
//! hardware is rendered in (`tools/asset-forge/src/recipes/rack_focus/`), so a number here is the
//! same number there; [`Geom::drop`] moves the scene to the view's anchor.
//!
//! The barrel lies on the axis y = [`AXIS`] in every view. Its parts are placed along it from the
//! middle, before [`Rail::zoom`].
use super::revs::PODS;
use fh6_kit::math::{vec2, Rect, Vec2};
use fh6_kit::{Layout, View};

/// The barrel's axis.
pub(super) const AXIS: f32 = -256.0;
/// A lamp window in the barrel, the strobe jewel's sprite and a telltale's.
pub(super) const POD: Vec2 = vec2(62.0, 38.0);
pub(super) const POD_SPRITE: Vec2 = vec2(144.0, 96.0);
pub(super) const JEWEL_SPRITE: f32 = 42.0;
pub(super) const LAMP_SPRITE: f32 = 38.0;
/// The iris ring: its left edge, its radius, the middle of its figures and the end of its marks.
pub(super) const IRIS_X: f32 = -492.0;
pub(super) const IRIS_R: f32 = 43.0;
pub(super) const IRIS_FIGURE: f32 = 29.3;
pub(super) const IRIS_MARK: f32 = 64.0;
/// One step of the drive ring in its strip.
pub(super) const DRIVE_CELL: Vec2 = vec2(75.0, 96.0);
/// A tyre seat, and the lit field in it.
pub(super) const SEAT: Vec2 = vec2(74.0, 40.0);
pub(super) const SEAT_FIELD: Vec2 = vec2(64.0, 30.0);

/// Text on a baseline: where it starts, ends or is centred, and its cap height.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Spot {
    pub at: Vec2,
    pub cap: f32,
}

/// Plane 0's hardware.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Rail {
    pub picture: Rect,
    pub zoom: f32,
    /// The left edge of a step of the drive ring.
    pub drive: f32,
}

/// The rev bar.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Bar {
    /// The picture of the bar all lit.
    pub lit: Rect,
    pub x: f32,
    pub pitch: f32,
    pub cell: Vec2,
    pub y: f32,
    /// The numerals' baseline and cap height.
    pub numerals: Option<(f32, f32)>,
    /// The shift mark.
    pub mark: (f32, f32),
}

impl Bar {
    /// Where share `t` of the bar stands.
    pub(super) fn at(&self, t: f32) -> f32 {
        self.x + self.pitch * super::revs::CELLS as f32 * t
    }
}

/// The dish the G coin rolls in.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Dish {
    pub center: Vec2,
    pub radius: f32,
    /// Px for 1 g, and the coin's radius.
    pub per_g: f32,
    pub coin: f32,
}

/// The two pedal slots, throttle first. The figures end at `values`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Pedals {
    pub at: [Vec2; 2],
    pub size: Vec2,
    pub values: Option<[Spot; 2]>,
}

/// What only the full layouts have room for.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Tiles {
    pub ticks: &'static [Rect],
    /// The first tile: its label, its right edge, and the line under it.
    pub first: Vec2,
    pub first_right: f32,
    pub gap: Vec2,
    pub gap_ends: bool,
    /// The tyres: FL, FR, RL, RR, their label, and where F and R stand.
    pub seats: [Vec2; 4],
    pub tyres: Vec2,
    pub axles: f32,
    pub g_label: Option<Vec2>,
    pub input_label: Option<Vec2>,
}

/// The warning lamps: lenses with a name beside each, or the names themselves.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) enum Lamps {
    Lenses([Vec2; 4]),
    Names { first: Vec2, pitch: f32, cap: f32 },
}

/// One view.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Geom {
    /// The stem of the view's pictures.
    pub stem: &'static str,
    /// How far the scene moves down to the anchor.
    pub drop: f32,
    pub rail: Rail,
    pub stone: Rect,
    pub wells: Rect,
    /// The stone's face, for the plain one.
    pub face: Rect,
    /// Centred on `at.x`.
    pub gear: Spot,
    /// Ends at `at.x`.
    pub speed: Spot,
    pub unit: Spot,
    pub unit_starts: bool,
    /// The steady shift cue under the gear.
    pub cue: Rect,
    pub bar: Bar,
    pub dish: Dish,
    pub g: Spot,
    pub g_unit: Spot,
    pub pedals: Pedals,
    pub tiles: Option<Tiles>,
    pub lamps: Lamps,
    /// The car's brand and the driver's name.
    pub brand: Rect,
    pub brand_cap: f32,
}

impl Geom {
    /// The view's table. A cockpit whose envelope is the compact box gets the compact layout.
    pub(super) fn of(layout: &Layout) -> &'static Self {
        match layout.view {
            View::Hood => &HOOD,
            View::Cockpit | View::Chase if layout.envelope.width() <= COMPACT_WIDTH => &COMPACT,
            View::Cockpit | View::Chase => &COCKPIT,
        }
    }

    pub(super) fn all() -> [&'static Self; 3] {
        [&COCKPIT, &HOOD, &COMPACT]
    }
}

/// Where pod `i` stands along the barrel: five each side of the jewel.
pub(super) fn pod_x(i: usize) -> f32 {
    let k = i as f32 - (PODS as f32 - 1.0) * 0.5;
    72.0 * k + 22.0 * k.signum()
}

/// The compact box, the size of a car's own instrument recess.
const COMPACT_WIDTH: f32 = 1200.0;

const fn spot(x: f32, y: f32, cap: f32) -> Spot {
    Spot { at: vec2(x, y), cap }
}

const fn xywh(x: f32, y: f32, w: f32, h: f32) -> Rect {
    Rect {
        min: vec2(x, y),
        max: vec2(x + w, y + h),
    }
}

const COCKPIT: Geom = Geom {
    stem: "cockpit",
    drop: 0.0,
    rail: Rail {
        picture: xywh(-664.0, -304.0, 1328.0, 96.0),
        zoom: 1.0,
        drive: -567.0,
    },
    stone: xywh(-704.0, -262.0, 1408.0, 502.0),
    wells: xywh(-670.0, -170.0, 1248.0, 280.0),
    face: xywh(-700.0, -256.0, 1400.0, 490.0),
    gear: spot(-404.0, 60.0, 250.0),
    speed: spot(-40.0, 60.0, 112.0),
    unit: spot(-45.0, 100.0, 20.0),
    unit_starts: false,
    cue: xywh(-476.0, 81.0, 144.0, 10.0),
    bar: Bar {
        lit: xywh(-672.0, 141.0, 1344.0, 32.0),
        x: -660.0,
        pitch: 22.0678,
        cell: vec2(18.07, 14.0),
        y: 157.0,
        numerals: Some((194.0, 20.0)),
        mark: (138.0, 36.0),
    },
    dish: Dish {
        center: vec2(136.0, 45.0),
        radius: 60.0,
        per_g: 36.0,
        coin: 5.5,
    },
    g: spot(318.0, 61.0, 44.0),
    g_unit: spot(323.0, 61.0, 16.0),
    pedals: Pedals {
        at: [vec2(399.0, 49.0), vec2(439.0, 49.0)],
        size: vec2(16.0, 84.0),
        values: Some([spot(572.0, 42.0, 44.0), spot(572.0, 102.0, 44.0)]),
    },
    tiles: Some(Tiles {
        ticks: &[
            xywh(60.0, -200.0, 284.0, 150.0),
            xywh(360.0, -200.0, 284.0, 150.0),
            xywh(60.0, -34.0, 284.0, 158.0),
            xywh(360.0, -34.0, 284.0, 158.0),
        ],
        first: vec2(76.0, -174.0),
        first_right: 328.0,
        gap: vec2(76.0, -70.0),
        gap_ends: false,
        seats: [
            vec2(423.0, -145.0),
            vec2(525.0, -145.0),
            vec2(423.0, -97.0),
            vec2(525.0, -97.0),
        ],
        tyres: vec2(376.0, -176.0),
        axles: 578.0,
        g_label: Some(vec2(76.0, -10.0)),
        input_label: Some(vec2(376.0, -10.0)),
    }),
    lamps: Lamps::Lenses([
        vec2(-650.0, -150.0),
        vec2(-650.0, -80.0),
        vec2(-650.0, -10.0),
        vec2(-650.0, 60.0),
    ]),
    brand: xywh(429.0, -278.0, 196.0, 44.0),
    brand_cap: 26.0,
};

const HOOD: Geom = Geom {
    stem: "hood",
    drop: 82.0,
    rail: Rail {
        picture: xywh(-864.0, -302.0, 1728.0, 94.0),
        ..COCKPIT.rail
    },
    stone: xywh(-880.0, -262.0, 1760.0, 360.0),
    wells: xywh(-842.0, -200.0, 1466.0, 240.0),
    face: xywh(-876.0, -256.0, 1752.0, 348.0),
    gear: spot(-120.0, -34.0, 168.0),
    speed: spot(186.0, -34.0, 96.0),
    unit: spot(198.0, -34.0, 20.0),
    unit_starts: true,
    cue: xywh(-178.0, -18.0, 116.0, 9.0),
    bar: Bar {
        lit: xywh(-432.0, 22.0, 864.0, 30.0),
        x: -420.0,
        pitch: 14.05,
        cell: vec2(11.05, 12.0),
        y: 37.0,
        numerals: Some((70.0, 16.0)),
        mark: (20.0, 34.0),
    },
    dish: Dish {
        center: vec2(560.0, -137.0),
        ..COCKPIT.dish
    },
    g: spot(816.0, -115.0, 44.0),
    g_unit: spot(821.0, -115.0, 16.0),
    pedals: Pedals {
        at: [vec2(513.0, -12.0), vec2(553.0, -12.0)],
        size: COCKPIT.pedals.size,
        values: Some([spot(686.0, -20.0, 44.0), spot(686.0, 40.0, 44.0)]),
    },
    tiles: Some(Tiles {
        ticks: &[],
        first: vec2(-837.0, -178.0),
        first_right: -520.0,
        gap: vec2(-520.0, -118.0),
        gap_ends: true,
        seats: [
            vec2(-800.0, -51.0),
            vec2(-698.0, -51.0),
            vec2(-800.0, -3.0),
            vec2(-698.0, -3.0),
        ],
        tyres: vec2(-837.0, -84.0),
        axles: -645.0,
        g_label: None,
        input_label: None,
    }),
    lamps: Lamps::Lenses([
        vec2(-410.0, -166.0),
        vec2(-410.0, -119.0),
        vec2(-410.0, -72.0),
        vec2(-410.0, -25.0),
    ]),
    brand: xywh(629.0, -278.0, 196.0, 44.0),
    brand_cap: 26.0,
};

const COMPACT: Geom = Geom {
    stem: "compact",
    drop: 44.0,
    rail: Rail {
        picture: xywh(-560.0, -308.0, 1120.0, 104.0),
        zoom: 1.08,
        drive: 420.0,
    },
    stone: xywh(-600.0, -262.0, 1200.0, 488.0),
    wells: xywh(50.0, -158.0, 492.0, 200.0),
    face: xywh(-600.0, -256.0, 1200.0, 482.0),
    gear: spot(-424.0, 60.0, 208.0),
    speed: spot(-56.0, 60.0, 116.0),
    unit: spot(-58.0, -84.0, 42.0),
    unit_starts: false,
    cue: xywh(-494.0, 71.0, 140.0, 10.0),
    bar: Bar {
        lit: xywh(-554.0, 150.0, 1104.0, 42.0),
        x: -540.0,
        pitch: 18.0,
        cell: vec2(14.0, 22.0),
        y: 171.0,
        numerals: None,
        mark: (148.0, 46.0),
    },
    dish: Dish {
        center: vec2(150.0, -58.0),
        radius: 96.0,
        per_g: 57.6,
        coin: 10.0,
    },
    g: spot(398.0, -40.0, 60.0),
    g_unit: spot(398.0, 18.0, 42.0),
    pedals: Pedals {
        at: [vec2(456.0, -58.0), vec2(514.0, -58.0)],
        size: vec2(26.0, 134.0),
        values: None,
    },
    tiles: None,
    lamps: Lamps::Names {
        first: vec2(-536.0, 141.0),
        pitch: 128.0,
        cap: 42.0,
    },
    brand: xywh(170.0, 92.0, 370.0, 54.0),
    brand_cap: 42.0,
};

#[cfg(test)]
mod tests {
    use super::*;
    use fh6_kit::Tokens;

    #[test]
    fn everything_stays_inside_the_view() {
        let t = Tokens::default();
        let compact = Rect::from_xywh(-600.0, -270.0, 1200.0, 540.0);
        let boxes = [t.layout.cockpit_envelope, t.layout.hood_envelope, compact];
        for (g, env) in Geom::all().into_iter().zip(boxes) {
            let down = vec2(0.0, g.drop);
            for r in [g.rail.picture, g.stone, g.wells, g.bar.lit, g.brand, g.cue] {
                let r = r.translate(down);
                assert!(
                    env.contains(r.min) && env.contains(r.max),
                    "{}: {r:?} in {env:?}",
                    g.stem
                );
            }
        }
    }

    #[test]
    fn each_readout_keeps_the_size_its_view_asks_for() {
        for g in Geom::all() {
            let compact = g.tiles.is_none();
            let (gear, speed) = if compact { (168.0, 84.0) } else { (168.0, 96.0) };
            assert!(g.gear.cap >= gear && g.speed.cap >= speed, "{}", g.stem);
            // Anything read in the compact box is 42 px or more.
            for s in [g.unit, g.g, g.g_unit] {
                assert!(!compact || s.cap >= 42.0, "{}: {s:?}", g.stem);
            }
        }
    }

    #[test]
    fn the_strobe_and_the_cue_keep_clear_of_the_gear() {
        for g in Geom::all() {
            let foot = g.gear.at.y;
            assert!(g.cue.min.y >= foot + 8.0, "{}: the cue under the gear", g.stem);
            assert!(
                (g.cue.center().x - g.gear.at.x).abs() < 1.0,
                "{}: and centred on it",
                g.stem
            );
            let jewel = AXIS + JEWEL_SPRITE * 0.5 * g.rail.zoom;
            assert!(jewel < foot - g.gear.cap, "{}: the jewel over the gear", g.stem);
        }
        const { assert!(JEWEL_SPRITE <= 42.0) };
    }

    #[test]
    fn pods_stand_five_each_side_of_the_jewel() {
        for i in 0..PODS {
            assert!((pod_x(i) + pod_x(PODS - 1 - i)).abs() < 1e-3);
        }
        assert!(pod_x(5) - POD.x * 0.5 > JEWEL_SPRITE * 0.5);
        assert!(pod_x(6) - pod_x(5) > POD.x, "the lamp windows keep apart");
    }

    #[test]
    fn the_bar_ends_inside_its_lit_picture() {
        for g in Geom::all() {
            let b = &g.bar;
            assert!(b.x >= b.lit.min.x + 4.0 && b.at(1.0) <= b.lit.max.x - 4.0, "{}", g.stem);
            assert!((b.y - b.lit.center().y).abs() < 0.51, "{}", g.stem);
        }
    }

    #[test]
    fn the_compact_box_gets_the_compact_layout() {
        let mut l = Layout::centered(vec2(1920.0, 1835.0), 1.0, (3840, 2160));
        l.envelope = Rect::from_xywh(-720.0, -320.0, 1440.0, 560.0);
        assert_eq!(Geom::of(&l).stem, "cockpit");
        l.envelope = Rect::from_xywh(-600.0, -270.0, 1200.0, 540.0);
        assert_eq!(Geom::of(&l).stem, "compact");
        l.view = View::Hood;
        assert_eq!(Geom::of(&l).stem, "hood");
    }
}
