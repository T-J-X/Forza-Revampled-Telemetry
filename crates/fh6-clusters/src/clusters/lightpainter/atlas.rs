//! Where each picture of the road lies in `road.ktx2`, and what its two axes mean.
//!
//! The recipe (`tools/asset-forge/src/recipes/lightpainter.rs`) writes the same numbers as
//! `road_atlas.json`; a test holds this table against that file.

/// A picture in the texture (texels), without the margin round it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Cell {
    /// Left edge.
    pub x: f32,
    /// Top edge.
    pub y: f32,
    /// Width.
    pub w: f32,
    /// Height.
    pub h: f32,
}

const fn cell(x: u16, y: u16, w: u16, h: u16) -> Cell {
    Cell {
        x: x as f32,
        y: y as f32,
        w: w as f32,
        h: h as f32,
    }
}

/// The recipe draws no picture for this pair of densities: the lens never sees both ways large.
const NONE: Cell = cell(0, 0, 0, 0);

/// Width and height of the texture.
pub const SIZE: [f32; 2] = [2048.0, 1875.0];

/// Texels a metre along the road's surface, finest first.
pub const ALONG: [f32; 5] = [24.0, 12.0, 6.0, 3.0, 1.5];
/// The same across it.
pub const ACROSS: [f32; 4] = [16.0, 8.0, 4.0, 2.0];
/// Texels a metre along the guard stones, and along the hillside.
pub const STONE: [f32; 4] = [24.0, 12.0, 6.0, 3.0];
/// See [`STONE`].
pub const HILL: [f32; 3] = [12.0, 6.0, 3.0];
/// Half widths (m) that the road's three surfaces are drawn for.
pub const HALF: [f32; 3] = [2.63, 3.77, 5.40];
/// The bends to the left (1/m) that the light is worked out for; to the right it is mirrored.
pub const BENDS: [f32; 17] = [
    0.0,
    0.001_029_7,
    0.003_121_46,
    0.005_971_79,
    0.009_462_51,
    0.013_522_66,
    0.018_103_07,
    0.023_166_85,
    0.028_684_95,
    0.034_633_64,
    0.040_993_05,
    0.047_746_17,
    0.054_878_24,
    0.062_376_29,
    0.070_228_77,
    0.078_425_3,
    0.086_956_52,
];

/// What the columns of a light picture stand for: exposure (stops), or a strength.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Scale {
    /// The value at the left edge.
    low: f32,
    /// Columns for each step of 1.
    px: f32,
}

/// Light on the road, lamp lines, and stop light.
pub const EXPOSURE: Scale = Scale { low: -9.0, px: 8.0 };
/// See [`EXPOSURE`].
pub const LAMP: Scale = Scale { low: -9.0, px: 6.0 };
/// See [`EXPOSURE`].
pub const STRENGTH: Scale = Scale { low: 0.0, px: 12.0 };

/// The road's width in a light picture: metres to each side of its middle row, and rows a metre.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Width {
    /// Metres from the middle to the first and to the last row.
    pub half: f32,
    /// Rows a metre.
    pub px: f32,
}

/// Light under a car that runs straight, and the wider pictures for a sliding car.
pub const LANE: Width = Width { half: 6.6, px: 5.0 };
/// See [`LANE`].
pub const SLIDE: Width = Width { half: 13.0, px: 3.0 };

impl Cell {
    /// The column of a value on this picture's scale, well inside the picture.
    #[must_use]
    pub fn column(&self, scale: Scale, value: f32) -> f32 {
        self.x + ((value - scale.low) * scale.px).clamp(0.6, self.w - 0.6)
    }

    /// The row of a place `across` metres from the middle, inside the picture.
    #[must_use]
    pub fn row(&self, width: Width, across: f32) -> f32 {
        self.y + ((width.half + across) * width.px).clamp(0.5, self.h - 0.5)
    }
}

/// The coarsest density that still has three quarters of the texels the screen shows a metre. The
/// densities run from fine to coarse; the finest one serves whatever is closer still.
#[must_use]
pub fn pick(densities: &[f32], shown: f32) -> usize {
    let fine = densities.iter().filter(|d| **d >= 0.75 * shown).count();
    fine.saturating_sub(1)
}

/// The surface of a road of this half width (m), for so many px a metre along and px from edge to
/// edge: the picture and its texels a metre along.
#[must_use]
pub fn road(half: f32, along: f32, wide: f32) -> (Cell, f32) {
    /// Half widths at which the next surface takes over.
    const NEXT: [f32; 2] = [3.15, 4.50];
    let class = NEXT.iter().filter(|w| half >= **w).count();
    let rows = &ROAD[class];
    let (a, want) = (pick(&ALONG, along), pick(&ACROSS, wide / (2.0 * HALF[class])));
    let drawn = |v: &usize| rows[a][*v].w > 0.0;
    // The nearest finer picture there is, or else the finest.
    let v = (0..=want).rev().find(drawn).or_else(|| (want..4).find(drawn));
    (rows[a][v.unwrap_or(want)], ALONG[a])
}

/// The picture for a bend of the road (1/m, + to the left).
#[must_use]
pub fn bend(kappa: f32) -> usize {
    let k = kappa.abs();
    let over = BENDS.iter().filter(|b| **b < k).count().min(BENDS.len() - 1);
    let under = over.saturating_sub(1);
    if k - BENDS[under] < BENDS[over] - k {
        under
    } else {
        over
    }
}

/// Surface of the road: half width class, density along ([`ALONG`]), halvings of the rows across.
#[rustfmt::skip]
pub const ROAD: [[[Cell; 4]; 5]; 3] = [
    [
        [NONE, cell(6, 830, 1920, 44), cell(6, 1252, 1920, 22), cell(6, 1456, 1920, 11)],
        [cell(6, 424, 960, 88), cell(535, 760, 960, 44), cell(957, 1212, 960, 22), cell(6, 1477, 960, 11)],
        [cell(24, 522, 480, 88), cell(1526, 760, 480, 44), cell(997, 1316, 480, 22), cell(997, 1477, 480, 11)],
        [cell(1082, 522, 240, 88), cell(1526, 938, 240, 44), cell(24, 1348, 240, 22), cell(1779, 1431, 240, 11)],
        [NONE, cell(1815, 938, 120, 44), cell(602, 1348, 120, 22), NONE],
    ],
    [
        [NONE, cell(6, 620, 1920, 60), cell(6, 1172, 1920, 30), cell(6, 1406, 1920, 15)],
        [cell(6, 196, 960, 120), cell(6, 690, 960, 60), cell(464, 992, 960, 30), cell(6, 1431, 960, 15)],
        [cell(997, 196, 480, 120), cell(24, 760, 480, 60), cell(1455, 992, 480, 30), cell(997, 1431, 480, 15)],
        [cell(1526, 196, 240, 120), cell(1660, 522, 240, 60), cell(517, 1212, 240, 30), cell(1744, 1348, 240, 15)],
        [NONE, cell(1815, 196, 120, 60), cell(806, 1212, 120, 30), NONE],
    ],
    [
        [NONE, cell(6, 326, 1920, 88), cell(6, 884, 1920, 44), cell(6, 1284, 1920, 22)],
        [cell(6, 10, 960, 176), cell(979, 424, 960, 88), cell(6, 938, 960, 44), cell(6, 1316, 960, 22)],
        [cell(997, 10, 480, 176), cell(553, 522, 480, 88), cell(997, 938, 480, 44), cell(1526, 1316, 480, 22)],
        [cell(1526, 10, 240, 176), cell(1371, 522, 240, 88), cell(24, 992, 240, 44), cell(313, 1348, 240, 22)],
        [NONE, cell(1815, 10, 120, 88), cell(313, 992, 120, 44), NONE],
    ],
];
/// Guard stones by density: the lit side, the same in strong light, the side away from the lamps.
#[rustfmt::skip]
pub const STONES: [[Cell; 4]; 3] = [
    [
        cell(6, 1046, 1920, 32), cell(753, 1348, 960, 16), cell(1514, 1477, 480, 8), cell(1022, 1498, 240, 4),
    ],
    [
        cell(6, 1088, 1920, 32), cell(6, 1380, 960, 16), cell(12, 1498, 480, 8), cell(1287, 1498, 240, 4),
    ],
    [
        cell(6, 1130, 1920, 32), cell(979, 1380, 960, 16), cell(517, 1498, 480, 8), cell(1552, 1498, 240, 4),
    ],
];
/// The hillside by density.
#[rustfmt::skip]
pub const VERGE: [Cell; 3] = [
    cell(979, 690, 960, 60), cell(6, 1212, 480, 30), cell(1508, 1431, 240, 15),
];
/// The lamps' light on the road by bend ([`BENDS`]): neutral for the shift colour, and warm.
#[rustfmt::skip]
pub const LIGHT: [[Cell; 17]; 2] = [
    [
        cell(1955, 1661, 88, 66), cell(2, 1728, 88, 66), cell(95, 1728, 88, 66), cell(188, 1728, 88, 66),
        cell(281, 1728, 88, 66), cell(374, 1728, 88, 66), cell(467, 1728, 88, 66), cell(560, 1728, 88, 66),
        cell(653, 1728, 88, 66), cell(746, 1728, 88, 66), cell(839, 1728, 88, 66), cell(932, 1728, 88, 66),
        cell(1025, 1728, 88, 66), cell(1118, 1728, 88, 66), cell(1211, 1728, 88, 66), cell(1304, 1728, 88, 66),
        cell(1397, 1728, 88, 66),
    ],
    [
        cell(833, 1516, 88, 66), cell(926, 1516, 88, 66), cell(1019, 1516, 88, 66), cell(1112, 1516, 88, 66),
        cell(1205, 1516, 88, 66), cell(1298, 1516, 88, 66), cell(1391, 1516, 88, 66), cell(1484, 1516, 88, 66),
        cell(1577, 1516, 88, 66), cell(1670, 1516, 88, 66), cell(1763, 1516, 88, 66), cell(1856, 1516, 88, 66),
        cell(1949, 1516, 88, 66), cell(2, 1661, 88, 66), cell(95, 1661, 88, 66), cell(188, 1661, 88, 66),
        cell(281, 1661, 88, 66),
    ],
];
/// What of it burns through the surface.
#[rustfmt::skip]
pub const BURN: [[Cell; 17]; 2] = [
    [
        cell(1490, 1728, 88, 66), cell(1583, 1728, 88, 66), cell(1676, 1728, 88, 66), cell(1769, 1728, 88, 66),
        cell(1862, 1728, 88, 66), cell(1955, 1728, 88, 66), cell(2, 1795, 88, 66), cell(95, 1795, 88, 66),
        cell(188, 1795, 88, 66), cell(281, 1795, 88, 66), cell(374, 1795, 88, 66), cell(467, 1795, 88, 66),
        cell(560, 1795, 88, 66), cell(653, 1795, 88, 66), cell(746, 1795, 88, 66), cell(839, 1795, 88, 66),
        cell(932, 1795, 88, 66),
    ],
    [
        cell(374, 1661, 88, 66), cell(467, 1661, 88, 66), cell(560, 1661, 88, 66), cell(653, 1661, 88, 66),
        cell(746, 1661, 88, 66), cell(839, 1661, 88, 66), cell(932, 1661, 88, 66), cell(1025, 1661, 88, 66),
        cell(1118, 1661, 88, 66), cell(1211, 1661, 88, 66), cell(1304, 1661, 88, 66), cell(1397, 1661, 88, 66),
        cell(1490, 1661, 88, 66), cell(1583, 1661, 88, 66), cell(1676, 1661, 88, 66), cell(1769, 1661, 88, 66),
        cell(1862, 1661, 88, 66),
    ],
];
/// The pool under the nose of a sliding car, neutral and warm.
#[rustfmt::skip]
pub const FRONT: [Cell; 2] = [
    cell(420, 1516, 88, 78), cell(327, 1516, 88, 78),
];
/// What of it burns through the surface.
#[rustfmt::skip]
pub const FRONT_BURN: [Cell; 2] = [
    cell(606, 1516, 88, 78), cell(513, 1516, 88, 78),
];
/// The tail lamps' light under a sliding car.
pub const TAIL: Cell = cell(699, 1516, 88, 78);
/// Stop light under a car that runs straight.
pub const RED: Cell = cell(1025, 1795, 36, 66);
/// Stop light under the tail of a sliding car.
pub const REAR: Cell = cell(792, 1516, 36, 78);
/// The hatching between the two trails of a slide.
pub const HATCH: Cell = cell(2, 1516, 320, 144);
/// The line that an upshift draws across the road.
pub const MARK: Cell = cell(1746, 1795, 8, 24);
/// Head lamps, thick to thin.
#[rustfmt::skip]
pub const WHITE: [Cell; 3] = [
    cell(1066, 1795, 63, 48), cell(1406, 1795, 63, 24), cell(1759, 1795, 63, 12),
];
/// Their core at the shift.
#[rustfmt::skip]
pub const HOT: [Cell; 3] = [
    cell(1134, 1795, 63, 48), cell(1474, 1795, 63, 24), cell(1827, 1795, 63, 12),
];
/// Position lamps.
#[rustfmt::skip]
pub const EMBER: [Cell; 3] = [
    cell(1202, 1795, 63, 48), cell(1542, 1795, 63, 24), cell(1895, 1795, 63, 12),
];
/// Stop lamps.
#[rustfmt::skip]
pub const STOP: [Cell; 3] = [
    cell(1270, 1795, 63, 48), cell(1610, 1795, 63, 24), cell(1963, 1795, 63, 12),
];
/// The glow the shift colour tints.
#[rustfmt::skip]
pub const GLOW: [Cell; 3] = [
    cell(1338, 1795, 63, 48), cell(1678, 1795, 63, 24), cell(2, 1862, 63, 12),
];

/// Every picture there is.
#[cfg(test)]
pub fn every_cell() -> Vec<Cell> {
    tests::all().into_iter().map(|(_, c)| c).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    pub fn all() -> Vec<(String, Cell)> {
        let mut out = Vec::new();
        for (class, rows) in ROAD.iter().enumerate() {
            for (a, row) in rows.iter().enumerate() {
                for (v, c) in row.iter().enumerate().filter(|(_, c)| **c != NONE) {
                    out.push((format!("road{class}{a}{v}"), *c));
                }
            }
        }
        let mut many = |name: &str, cells: &[Cell]| {
            out.extend(cells.iter().enumerate().map(|(i, c)| (format!("{name}{i}"), *c)));
        };
        for (side, cells) in ["in", "hot", "out"].iter().zip(&STONES) {
            many(&format!("wall_{side}"), cells);
        }
        for (warm, (light, burn)) in LIGHT.iter().zip(&BURN).enumerate() {
            many(&format!("light{warm}_"), light);
            many(&format!("burn{warm}_"), burn);
        }
        for (name, cells) in [
            ("white", &WHITE),
            ("hot", &HOT),
            ("ember", &EMBER),
            ("stop", &STOP),
            ("glow", &GLOW),
        ] {
            many(name, cells);
        }
        many("verge", &VERGE);
        many("front", &FRONT);
        many("front_burn", &FRONT_BURN);
        for (name, c) in [
            ("tail", TAIL),
            ("red", RED),
            ("rear", REAR),
            ("hatch", HATCH),
            ("mark", MARK),
        ] {
            out.push((name.to_owned(), c));
        }
        out
    }

    #[test]
    fn the_table_is_the_one_the_recipe_wrote() {
        let file: serde_json::Value = serde_json::from_str(include_str!(
            "../../../../../assets/clusters/lightpainter/road_atlas.json"
        ))
        .unwrap();
        let numbers = |v: &serde_json::Value| -> Vec<f32> {
            v.as_array()
                .unwrap()
                .iter()
                .map(|v| v.as_f64().unwrap() as f32)
                .collect()
        };
        assert_eq!(numbers(&file["size"]), SIZE);
        let cells = file["cells"].as_object().unwrap();
        assert_eq!(all().len(), cells.len());
        for (name, c) in all() {
            assert_eq!(numbers(&cells[&name]), [c.x, c.y, c.w, c.h], "{name}");
        }
        let meta = &file["meta"];
        let near = |v: &serde_json::Value, want: &[f32]| {
            let v = if v.is_array() {
                numbers(v)
            } else {
                vec![v.as_f64().unwrap() as f32]
            };
            assert!(
                v.len() == want.len() && v.iter().zip(want).all(|(a, b)| (a - b).abs() < 1e-6),
                "{v:?} {want:?}"
            );
        };
        near(&meta["road"]["along"], &ALONG);
        near(&meta["road"]["half"], &HALF);
        near(&meta["wall"]["density"], &STONE);
        near(&meta["verge"]["density"], &HILL);
        near(&meta["light"]["bends"], &BENDS);
        near(&meta["light"]["low"], &[EXPOSURE.low]);
        near(&meta["light"]["px"], &[EXPOSURE.px]);
        near(&meta["light"]["half"], &[LANE.half]);
        near(&meta["light"]["density"], &[LANE.px]);
        near(&meta["slide"]["half"], &[SLIDE.half]);
        near(&meta["slide"]["density"], &[SLIDE.px]);
        near(&meta["lamp"]["low"], &[LAMP.low]);
        near(&meta["lamp"]["px"], &[LAMP.px]);
        near(&meta["stop"]["low"], &[STRENGTH.low]);
        near(&meta["stop"]["px"], &[STRENGTH.px]);
    }

    #[test]
    fn a_density_keeps_three_quarters_of_what_the_screen_shows() {
        for (shown, want) in [
            (100.0, 0),
            (24.0, 0),
            (16.1, 0),
            (15.9, 1),
            (8.0, 2),
            (4.0, 3),
            (2.0, 4),
            (0.1, 4),
        ] {
            assert_eq!(pick(&ALONG, shown), want, "{shown} px a metre");
        }
    }

    #[test]
    fn every_road_has_a_surface_at_every_size() {
        for half in [1.8, 3.0, 3.2, 4.4, 4.6, 7.0] {
            for i in 0..60 {
                for j in 0..60 {
                    let (along, wide) = (0.2 * 1.12_f32.powi(i), 2.0 * 1.12_f32.powi(j));
                    let (c, density) = road(half, along, wide);
                    assert!(c.w > 0.0 && ALONG.contains(&density), "{half} {along} {wide}");
                    assert!((c.w - 80.0 * density).abs() < 1e-3, "eighty metres of it");
                }
            }
        }
    }

    #[test]
    fn a_bend_takes_the_nearest_picture_of_either_hand() {
        for (i, b) in BENDS.iter().enumerate() {
            assert_eq!((bend(*b), bend(-b)), (i, i));
            assert_eq!(bend(b + 1e-5), i);
        }
        assert_eq!(bend(0.0004), 0);
        assert_eq!(bend(0.0006), 1);
        assert_eq!(bend(9.0), 16);
    }

    #[test]
    fn a_value_off_the_scale_stays_inside_its_picture() {
        let c = LIGHT[1][3];
        for v in [-99.0, -9.0, 2.0, 99.0] {
            let x = c.column(EXPOSURE, v);
            assert!(x >= c.x + 0.5 && x <= c.x + c.w - 0.5, "{v}");
        }
        assert!((c.column(EXPOSURE, -1.0) - c.x - 64.0).abs() < 1e-4);
        for m in [-99.0, -6.6, 6.6, 99.0] {
            let y = c.row(LANE, m);
            assert!(y >= c.y + 0.5 && y <= c.y + c.h - 0.5, "{m}");
        }
        assert!((c.row(LANE, 0.0) - c.y - 33.0).abs() < 1e-4);
    }
}
