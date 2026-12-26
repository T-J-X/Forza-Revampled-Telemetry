"""Writes the dash's plates.rs from the plates' table (scratch): python gen_plates.py plates.json plates.rs [haze rect]"""
import json, sys
T = json.load(open(sys.argv[1])); PARTS = "trunk arms boughs branches fibres buds strands crown rim".split()
WHAT = dict(trunk="Level 1, the trunk.", arms="Level 2, the two arms.", boughs="Level 3.", branches="Level 4.", fibres="Level 5, the last fibres.", buds="The sixteen terminal buds.",
            strands="The threads in the body's wall, round the gear.", crown="Every branchlet at once: the shift.", rim="The body's membrane: the limiter.")
def row(name, white=None):
    t = T.get(name, dict(rect=[-600, -300, 1200, 530], gain=1)); g = t["gain"] if white is None else white
    return 'plate("%s.png", [%s], %s)' % (name, ", ".join(map(str, t["rect"])), ("%.2f" % g).rstrip("0") + ("0" if ("%.2f" % g).rstrip("0").endswith(".") else ""))
L = "\n".join("    // %s\n    %s," % (WHAT[p], row("cell_light_"+p)) for p in PARTS)
C = "\n".join("    %s," % row("cell_core_"+p) for p in PARTS[:7])
R = "\n".join("    %s," % row("cell_rest_%d" % i, 1) for i in range(3))
haze = [int(v) for v in sys.argv[3].split(",")] if len(sys.argv) > 3 else [-600, -282, 1200, 504]
open(sys.argv[2], "w", encoding="utf-8", newline="\n").write('''//! Where each plate of the nerve cell sits (local px) and how much light it holds.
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
%s
];

/// The light of each part.
pub const LIGHT: [Plate; 9] = [
%s
];

/// The white-hot core of the first seven parts of [`LIGHT`].
pub const CORE: [Plate; 7] = [
%s
];

/// The limiter's one piece, on the membrane where the trunk enters.
pub const SPARK: Plate = %s;

/// The neuropil behind the crown, out of focus.
pub const HAZE: Plate = plate("neuropil_haze.png", [%s], 1.3);
''' % (R, L, C, row("cell_spark"), ", ".join(map(str, haze))))
print("missing:", [n for n in ["cell_light_"+p for p in PARTS]+["cell_core_"+p for p in PARTS[:7]]+["cell_rest_%d" % i for i in range(3)] if n not in T])
