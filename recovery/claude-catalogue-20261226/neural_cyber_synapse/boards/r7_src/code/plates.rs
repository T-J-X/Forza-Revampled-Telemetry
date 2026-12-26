//! Where each plate of the nerve cell sits (local px) and how much light it holds.
//!
//! The recipe (`tools/asset-forge/src/recipes/neural_cyber_synapse/cell.rs`) prints these numbers
//! and writes them to the dash's `ASSETS.md`; `the_plates_are_the_size_the_dash_draws_them` checks
//! the sizes against the files.
use fh6_kit::Rect;

/// One plate.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Plate {
    /// File in `assets/clusters/neural_cyber_synapse/`.
    pub file: &'static str,
    /// Left, top, width and height (local px).
    at: [i16; 4],
    /// The rendered light that the plate stores as white.
    pub white: f32,
}

const fn plate(file: &'static str, at: [i16; 4], white: f32) -> Plate {
    Plate { file, at, white }
}

impl Plate {
    /// Its place (local px).
    #[must_use]
    pub fn rect(&self) -> Rect {
        let [x, y, w, h] = self.at.map(f32::from);
        Rect::from_xywh(x, y, w, h)
    }
}

/// The unlit cell: the rest key, then the keys at the two ends of the light's swing.
pub const REST: [Plate; 3] = [
    plate("cell_rest_0.png", [-602, -294, 1204, 526], 1.0),
    plate("cell_rest_1.png", [-600, -300, 1200, 530], 1.0),
    plate("cell_rest_2.png", [-600, -300, 1200, 530], 1.0),
];

/// The light of each part.
pub const LIGHT: [Plate; 9] = [
    // Level 1, the trunk.
    plate("cell_light_trunk.png", [-40, -132, 52, 94], 1.4),
    // Level 2, the two arms.
    plate("cell_light_arms.png", [-170, -232, 396, 244], 2.11),
    // Level 3.
    plate("cell_light_boughs.png", [-422, -286, 888, 158], 2.59),
    // Level 4.
    plate("cell_light_branches.png", [-522, -276, 1054, 152], 4.67),
    // Level 5, the last fibres.
    plate("cell_light_fibres.png", [-572, -286, 1162, 152], 5.92),
    // The sixteen terminal buds.
    plate("cell_light_buds.png", [-600, -294, 1200, 142], 3.83),
    // The threads in the body's wall, round the gear.
    plate("cell_light_strands.png", [-158, -152, 320, 364], 3.47),
    // Every branchlet at once: the shift.
    plate("cell_light_crown.png", [-600, -300, 1200, 530], 1.0),
    // The body's membrane: the limiter.
    plate("cell_light_rim.png", [-402, -74, 634, 302], 0.84),
];

/// The white-hot core of the first seven parts of [`LIGHT`].
pub const CORE: [Plate; 7] = [
    plate("cell_core_trunk.png", [-20, -114, 18, 52], 0.91),
    plate("cell_core_arms.png", [-130, -186, 302, 76], 1.71),
    plate("cell_core_boughs.png", [-390, -244, 824, 112], 2.3),
    plate("cell_core_branches.png", [-514, -242, 1030, 110], 4.92),
    plate("cell_core_fibres.png", [-570, -276, 1146, 140], 6.21),
    plate("cell_core_buds.png", [-598, -292, 1196, 140], 3.35),
    plate("cell_core_strands.png", [-148, -106, 286, 314], 4.16),
];

/// The limiter's one piece, on the membrane where the trunk enters.
pub const SPARK: Plate = plate("cell_spark.png", [-24, -88, 34, 42], 1.0);

/// The neuropil behind the crown, out of focus.
pub const HAZE: Plate = plate("neuropil_haze.png", [-600, -282, 1200, 504], 1.3);
