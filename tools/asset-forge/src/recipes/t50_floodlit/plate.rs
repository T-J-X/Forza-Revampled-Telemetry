//! T50Floodlit's static hardware, plate v4 from board v5 (R0 PASS 2026-12-22), modelled as one
//! scene at true heights: the pod (tube, notched band with its key block, the light line on its crest,
//! black inner wall, the conical wall, turned face, gear cap), the lamp window at twelve o'clock, the
//! panel under it, and the wings either side: a padded leather brow, suede on the hood's underside, the
//! vent, a satin bar, the black screen in its tray, a bright rail, the strut that carries the pod, a
//! suede sill with two rows of thread and the switch block. The wings are built for the right side and
//! mirrored for the left. Outlines and measurements follow the board, which measured them on the car's
//! photos (`references\`).
//!
//! Local px round the dial centre, x right, y down, z towards the driver.
use super::sculpt::Seg::{C, L, Q};
use super::sculpt::{
    append, bounds, cast, closed, ease, empty, flip, inner, lerp, near, net, plateau, polar, resample, round_over,
    rrect, sweep, Curve, Edge, Pad, P2,
};
use crate::hero::geom::{Mesh, Profile, ProfilePoint};
use crate::hero::mat::Mat;
use crate::hero::part::Part;
use std::f32::consts::TAU;
use std::path::Path;

/// The outer radius of the pod's notched band.
pub const RIM: f32 = 264.4;
/// The outer radius of the turned face, where the conical wall meets it.
pub const FACE: f32 = 207.0;
/// The conical wall's outer radius, under the lip.
pub const WALL: f32 = 230.4;
/// The gear cap's radius.
pub const CAP: f32 = 80.0;
/// The scale's raised blocks, inner and outer radius.
pub const BLOCK: [f32; 2] = [190.0, 217.0];
/// Nothing of a wing stands inside this radius, which the pod's ring covers.
const CLEAR: f32 = 246.0;

/// The leather brow.
const BROW: Curve = Curve(
    [186.0, -208.0],
    &[
        C([212.0, -234.0], [236.0, -243.0], [268.0, -242.0]),
        C([420.0, -238.0], [556.6, -224.0], [643.3, -200.0]),
        C([703.7, -182.0], [737.6, -146.0], [741.4, -100.0]),
        L([742.4, -82.0]),
        C([741.4, -58.0], [731.0, -47.0], [714.1, -47.0]),
        L([671.6, -47.0]),
        C([650.9, -47.0], [641.5, -58.0], [635.8, -78.0]),
        C([618.8, -134.0], [573.6, -166.0], [509.4, -179.0]),
        C([426.0, -193.0], [330.0, -199.0], [250.0, -200.0]),
        L([186.0, -200.0]),
    ],
);
/// The brow's lower edge, where the suede starts.
const BROW_LOW: Curve = Curve(
    [150.0, -200.0],
    &[
        L([250.0, -200.0]),
        C([330.0, -199.0], [426.0, -193.0], [509.4, -179.0]),
        C([573.6, -166.0], [618.8, -134.0], [635.8, -78.0]),
    ],
);
/// The hood's underside.
const ROOF: Curve = Curve(
    [150.0, -201.0],
    &[
        L([250.0, -201.0]),
        C([330.0, -200.0], [426.0, -194.0], [509.4, -180.0]),
        C([573.6, -167.0], [618.8, -135.0], [635.8, -79.0]),
        L([639.6, -62.0]),
        L([620.7, -62.0]),
        C([605.6, -114.0], [562.2, -146.0], [501.9, -159.0]),
        C([420.0, -173.0], [330.0, -179.0], [250.0, -180.0]),
        L([150.0, -180.0]),
    ],
);
/// The underside's lower edge, where the vent's frame starts.
const ROOF_LOW: Curve = Curve(
    [150.0, -180.0],
    &[
        L([250.0, -180.0]),
        C([330.0, -179.0], [420.0, -173.0], [501.9, -159.0]),
        C([562.2, -146.0], [605.6, -114.0], [620.7, -62.0]),
    ],
);
/// The vent's frame and its opening.
const FRAME: Curve = Curve(
    [150.0, -182.0],
    &[
        L([250.0, -182.0]),
        C([330.0, -181.0], [420.0, -175.0], [501.9, -161.0]),
        C([564.1, -148.0], [607.5, -116.0], [622.6, -62.0]),
        L([150.0, -62.0]),
    ],
);
const VENT: Curve = Curve(
    [264.0, -155.0],
    &[
        C([340.0, -154.0], [424.0, -148.0], [492.0, -137.0]),
        C([549.0, -126.0], [586.8, -104.0], [600.0, -75.0]),
        Q([603.7, -66.0], [592.4, -66.0]),
        L([262.0, -66.0]),
        Q([246.0, -66.0], [248.0, -80.0]),
        L([252.0, -145.0]),
        Q([253.0, -155.0], [264.0, -155.0]),
    ],
);
/// The suede sill under the rail.
const SILL: Curve = Curve(
    [222.0, 270.0],
    &[
        L([727.0, 270.0]),
        Q([743.0, 270.0], [741.0, 283.0]),
        L([737.0, 298.0]),
        Q([733.0, 311.0], [719.0, 311.0]),
        L([266.0, 311.0]),
        Q([250.0, 311.0], [240.0, 299.0]),
    ],
);
/// The strut's centre line, from the pod down to the rail's foot.
const STRUT: [P2; 2] = [[176.0, 200.0], [231.6, 266.0]];
/// The switch caps' centres.
pub const CAPS: [P2; 3] = [[691.0, 25.0], [713.0, 115.0], [698.0, 205.0]];
/// How far a cap's foot stands from its top on the screen: the row leans out of the panel.
pub const LEAN: P2 = [-33.0, -21.0];

/// The materials. The metals keep their real colour and the scene is exposed a stop and a half down,
/// so a broad source still models every surface; a darkened metal under full light reads flat.
pub mod m {
    use crate::hero::mat::Mat;
    use serde_json::json;
    use std::path::Path;

    fn metal(name: &str, color: [f32; 3], rough: f32, finish: &str, grain: f32) -> Mat {
        Mat::new("metal", name)
            .color(color)
            .rough(rough)
            .set("finish", finish)
            .set("grain", grain)
    }
    fn blasted(name: &str, color: [f32; 3], rough: f32) -> Mat {
        metal(name, color, rough, "bead", 1.2)
    }
    fn polished(name: &str, color: [f32; 3], rough: f32) -> Mat {
        metal(name, color, rough, "polished", 1.0)
    }
    fn paint(name: &str, color: [f32; 3], rough: f32, spec: f32) -> Mat {
        Mat::new("dielectric", name).color(color).rough(rough).set("spec", spec)
    }

    /// The pod's outer tube.
    pub fn tube() -> Mat {
        blasted("tube", [0.045, 0.0465, 0.0525], 0.42)
    }
    /// The inner wall between the crest and the glass: nearly black on the car.
    pub fn wall() -> Mat {
        blasted("wall", [0.016, 0.017, 0.019], 0.42)
    }
    /// The thin light line on the pod's crest.
    pub fn line() -> Mat {
        polished("line", [0.62, 0.63, 0.65], 0.20)
    }
    /// The notched band round it, and its smooth key block at twelve.
    pub fn band() -> Mat {
        polished("band", [0.40, 0.415, 0.44], 0.27)
    }
    /// See [`band`].
    pub fn key() -> Mat {
        polished("key", [0.34, 0.355, 0.38], 0.30)
    }
    /// The panel under the dial, between the struts.
    pub fn shroud() -> Mat {
        paint("shroud", [0.030, 0.031, 0.035], 0.48, 0.45)
    }
    /// The bright seat of the lamp window.
    pub fn lip() -> Mat {
        polished("lip", [0.30, 0.305, 0.325], 0.16)
    }
    /// Gaps, seats and everything that must stay dark.
    pub fn black() -> Mat {
        paint("black", [0.008, 0.008, 0.009], 0.75, 0.2)
    }
    /// The conical wall the lamps wash.
    pub fn cone() -> Mat {
        paint("cone", [0.055, 0.056, 0.060], 0.42, 0.5)
    }
    /// The glass's ground edge.
    pub fn edge() -> Mat {
        polished("edge", [0.30, 0.305, 0.325], 0.16)
    }
    /// The turned face. The cuts are real ([`super::face_profile`]), so the library's own grain is
    /// stretched until it is flat, and the shine lies across the cuts, as on turned metal.
    pub fn face() -> Mat {
        metal("face", [0.30, 0.31, 0.335], 0.20, "spun", 4000.0)
            .set("aniso", 1.0)
            .set("across", true)
    }
    /// The gear cap and its chamfer.
    pub fn cap() -> Mat {
        metal("cap", [0.1125, 0.1155, 0.1275], 0.34, "spun", 0.8).set("aniso", 0.9)
    }
    /// See [`cap`].
    pub fn cap_edge() -> Mat {
        polished("cap_edge", [0.40, 0.405, 0.42], 0.15)
    }
    /// The scale's raised blocks and their chamfers.
    pub fn block() -> Mat {
        blasted("block", [0.10, 0.103, 0.112], 0.34)
    }
    /// See [`block`].
    pub fn block_edge() -> Mat {
        polished("block_edge", [0.62, 0.63, 0.65], 0.22)
    }
    /// The navy leather of the brow. At this size the car's hide shows no grain (photo 08), only a
    /// lit crest, so it is a smooth skin; its folds are modelled.
    pub fn leather() -> Mat {
        paint("leather", [0.012, 0.025, 0.072], 0.36, 0.5)
    }
    /// The suede, tinted: `nap` is the neutral ComfyUI texture, whose mid grey is 0.214 linear.
    fn suede(name: &str, nap: &Path, tint: [f32; 3]) -> Mat {
        Mat::new("leather", name)
            .color(tint.map(|v| v * 0.214))
            .rough(0.92)
            .set("texture", nap.to_string_lossy().replace('\\', "/"))
            .set("tile_px", super::NAP_TILE)
            .set("tint", json!(tint))
            .set("grain", 1.0)
            .set("sheen", 0.45)
    }
    /// Black suede on the hood's underside.
    pub fn roof(nap: &Path) -> Mat {
        suede("roof", nap, [0.146, 0.156, 0.187])
    }
    /// Blue suede on the sill.
    pub fn sill(nap: &Path) -> Mat {
        suede("sill", nap, [0.063, 0.1725, 0.525])
    }
    /// The sill's thread.
    pub fn thread() -> Mat {
        paint("thread", [0.05, 0.10, 0.22], 0.6, 0.3)
    }
    /// The vent's frame, and the bright edge of its lip and vanes.
    pub fn satin() -> Mat {
        blasted("satin", [0.150, 0.156, 0.174], 0.40)
    }
    /// See [`satin`].
    pub fn satin_edge() -> Mat {
        polished("satin_edge", [0.30, 0.305, 0.325], 0.20)
    }
    /// The bar over the screen.
    pub fn bar() -> Mat {
        metal("bar", [0.34, 0.35, 0.38], 0.30, "linear", 0.8).set("aniso", 0.7)
    }
    /// The bright rail under it.
    pub fn rail() -> Mat {
        metal("rail", [0.55, 0.56, 0.59], 0.28, "linear", 0.8).set("aniso", 0.7)
    }
    /// The strut and its chamfers.
    pub fn strut() -> Mat {
        blasted("strut", [0.42, 0.43, 0.455], 0.32)
    }
    /// See [`strut`].
    pub fn strut_edge() -> Mat {
        polished("strut_edge", [0.80, 0.82, 0.84], 0.16)
    }
    /// The tray the screen sits in.
    pub fn tray() -> Mat {
        blasted("tray", [0.030, 0.031, 0.035], 0.42)
    }
    /// The unlit screen: anti-glare black, so the OLED stays off where nothing is drawn.
    pub fn screen() -> Mat {
        paint("screen", [0.0006, 0.0006, 0.0008], 0.5, 0.04)
    }
    /// The screen's chamfer.
    pub fn screen_edge() -> Mat {
        polished("screen_edge", [0.10, 0.102, 0.11], 0.22)
    }
    /// The switch block's cast aluminium.
    pub fn alu() -> Mat {
        blasted("alu", [0.60, 0.625, 0.665], 0.30)
    }
    /// The black plate the switches stand on.
    pub fn plate() -> Mat {
        blasted("plate", [0.117, 0.120, 0.133], 0.40)
    }
    /// A switch cap's ribbed grip.
    pub fn grip() -> Mat {
        polished("grip", [0.140, 0.143, 0.157], 0.32)
    }
    /// Its top edge.
    pub fn grip_edge() -> Mat {
        polished("grip_edge", [0.20, 0.204, 0.22], 0.22)
    }
    /// Its recessed face.
    pub fn grip_face() -> Mat {
        metal("grip_face", [0.10, 0.103, 0.112], 0.34, "spun", 0.8)
            .set("aniso", 1.0)
            .set("across", true)
    }
    /// The ring lit white at the grip's foot. The studio is exposed 1.6 stops down, so this comes
    /// out near 0.28, under the static cap.
    pub fn ring_light() -> Mat {
        crate::hero::mat::emissive([0.90, 0.95, 1.0], 0.9).named("ring_light")
    }
    /// The small red-brown dot on it (photo 08).
    pub fn dot() -> Mat {
        paint("dot", [0.110, 0.052, 0.042], 0.4, 0.4)
    }
    /// The unlit lens of the twelve o'clock lamp.
    pub fn lens() -> Mat {
        paint("lens", [0.020, 0.021, 0.024], 0.12, 0.5)
            .set("coat", 0.6)
            .set("coat_rough", 0.05)
    }
    /// The same lens lit from behind.
    pub fn lens_lit() -> Mat {
        crate::hero::mat::emissive([1.0, 1.0, 1.0], 1.0).named("lens_lit")
    }
    /// The tyre lamp's red glass, unlit.
    pub fn jewel() -> Mat {
        paint("jewel", [0.16, 0.045, 0.026], 0.10, 0.5)
            .set("coat", 1.0)
            .set("coat_rough", 0.03)
    }
    /// The same lamp lit.
    pub fn jewel_lit() -> Mat {
        crate::hero::mat::led_cap([1.0, 0.13, 0.02], 6.0).named("jewel_lit")
    }
    /// The needle's white flanks, the grey ridge between them and the red tip (photo 01). They are
    /// painted: the car's needle is as bright as the print, and milled metal is not.
    pub fn needle() -> Mat {
        paint("needle", [0.80, 0.81, 0.82], 0.45, 0.5)
    }
    /// See [`needle`].
    pub fn needle_ridge() -> Mat {
        paint("needle_ridge", [0.26, 0.27, 0.28], 0.45, 0.5)
    }
    /// See [`needle`].
    pub fn needle_tip() -> Mat {
        paint("needle_tip", [0.737, 0.018, 0.010], 0.45, 0.3)
    }
}

/// Px of the board one repeat of the suede covers: more than a sill is long, so none repeats.
pub const NAP_TILE: f32 = 760.0;

/// A small seeded generator (mulberry32), so every build cuts the same grooves.
struct Rand(u32);

impl Rand {
    fn roll(&mut self) -> f32 {
        self.0 = self.0.wrapping_add(0x6D2B_79F5);
        let mut t = self.0;
        t = (t ^ (t >> 15)).wrapping_mul(t | 1);
        t ^= t.wrapping_add((t ^ (t >> 7)).wrapping_mul(t | 61));
        (t ^ (t >> 14)) as f32 / 4_294_967_296.0
    }
}

/// The turned face: flat under the gear cap, then lathe cuts of uneven width, finer than a pixel of
/// the screen. Each is a shallow scallop whose slope runs evenly from side to side and is steep
/// enough to mirror a lamp 40 degrees up, so a lamp makes one streak towards itself and an equal one
/// opposite. Coarser cuts show at 1:1 as steps along the streak, which the car does not have.
pub fn face_profile() -> Profile {
    const PARTS: i32 = 5;
    let mut q = Rand(72);
    let mut p = Profile::new();
    let mut at = |r: f32, z: f32, sharp: bool| p.points.push(ProfilePoint { r, z, mat: 0, sharp });
    let mut r = 60.0;
    at(0.0, 0.0, false);
    at(r, 0.0, false);
    while r < FACE - 0.7 {
        let pitch = lerp(0.35, 0.7, q.roll());
        let slope = 0.8 * lerp(0.8, 1.0, q.roll());
        for k in 1..=PARTS {
            let u = k as f32 / PARTS as f32 - 0.5;
            at(r + pitch * (u + 0.5), -slope * pitch * (0.25 - u * u), k == PARTS);
        }
        r += pitch;
    }
    at(FACE, 0.0, false);
    p
}

/// How many places the band's notches keep: 2.25 degrees apart (photo 08, unrolled).
const NOTCHES: i16 = 160;
/// Places either side of twelve o'clock that the smooth key block takes.
const KEY_PLACES: i16 = 3;

/// The pod's light band: a narrow face tilted outwards, with a small square notch at every place.
fn band() -> Mesh {
    // Degrees from a place, its notch's edges doubled, and the band's section.
    const STEPS: [f32; 10] = [-0.75, -0.42, -0.33, -0.27, 0.0, 0.27, 0.33, 0.42, 0.75, 1.125];
    const SECTION: [P2; 9] = [
        [257.6, 66.0],
        [258.1, 66.6],
        [259.35, 65.95],
        [259.6, 65.8],
        [262.7, 64.1],
        [262.95, 63.95],
        [263.9, 63.4],
        [RIM, 62.6],
        [RIM, -60.0],
    ];
    let turn = 360.0 / f32::from(NOTCHES);
    let rows: Vec<Vec<[f32; 3]>> = (0..NOTCHES)
        .flat_map(|k| STEPS.map(|s| (k, s)))
        .map(|(k, s)| {
            let cut = s.abs() < 0.3 && k > KEY_PLACES && k < NOTCHES - KEY_PLACES;
            SECTION
                .iter()
                .enumerate()
                .map(|(j, &[r, z])| {
                    let [x, y] = polar(r, f32::from(k) * turn + s);
                    [x, y, if cut && (3..=4).contains(&j) { z - 3.2 } else { z }]
                })
                .collect()
        })
        .collect();
    let mut m = net(&rows, true, |_| 0, |j| j == 3 || j == 4);
    m.smooth = false;
    m
}

/// The smooth block that keys the band at twelve o'clock, and the dark gap at each of its ends.
fn key() -> [Mesh; 2] {
    let o = rrect(-28.0, -265.8, 28.0, -256.4, 0.8);
    let block = cast(
        bounds(&o, 1.0),
        0.4,
        40.0,
        |x, y| inner(&o, x, y),
        |_, y, d| 64.6 + (y + 266.0) * 0.36 + round_over(d, 0.9),
        |_| 0,
    );
    let mut gaps = empty();
    for x in [-29.4, 29.4] {
        let o = rrect(x - 1.5, -265.4, x + 1.5, -256.6, 0.4);
        let gap = cast(
            bounds(&o, 1.0),
            0.5,
            40.0,
            |x, y| inner(&o, x, y),
            |_, _, _| 66.9,
            |_| 0,
        );
        append(&mut gaps, gap);
    }
    [block, gaps]
}

/// The pod without its gear cap. Its face is flat here: the housing is cut out over the dial, and the
/// lamps' streaks are a picture of [`face`] alone.
pub fn pod() -> Vec<Part> {
    let o = [0.0, 0.0];
    let housing = Profile::new()
        .sharp(257.4, -60.0, 3)
        .sharp(257.4, 64.6, 3)
        .sharp(256.4, 64.2, 3)
        .round(255.9, 68.6, 2, 0.3)
        .round(255.2, 70.4, 2, 0.6)
        .round(254.2, 70.4, 2, 0.6)
        .round(253.4, 69.2, 1, 0.4)
        .round(241.4, 62.4, 1, 0.6)
        .round(240.6, 60.6, 1, 0.5)
        .round(236.2, 58.6, 1, 0.6)
        .sharp(235.2, 56.0, 3)
        .sharp(235.2, 40.0, 3)
        .build();
    let glass = Profile::new()
        .sharp(232.6, 40.0, 1)
        .round(232.6, 57.4, 0, 0.4)
        .round(231.3, 58.2, 0, 0.5)
        .round(230.6, 57.2, 0, 0.3)
        .sharp(230.2, 54.0, 1)
        .build();
    let cone = Profile::new()
        .sharp(WALL, 56.0, 0)
        .sharp(FACE + 1.2, 1.6, 0)
        .sharp(FACE, -0.2, 1)
        .sharp(FACE - 1.5, -1.4, 1)
        .build();
    let flat = Profile::new().sharp(0.0, 0.0, 0).sharp(FACE, 0.0, 0).build();
    let [block, gaps] = key();
    vec![
        Part::lathe(
            "housing",
            o,
            0.0,
            housing,
            vec![m::tube(), m::wall(), m::line(), m::black()],
        ),
        Part::lathe("glass_edge", o, 0.0, glass, vec![m::edge(), m::black()]),
        Part::lathe("cone", o, 0.0, cone, vec![m::cone(), m::black()]),
        Part::mesh("band", o, 0.0, band(), vec![m::band()]),
        Part::mesh("key", o, 0.0, block, vec![m::key(), m::key(), m::black()]),
        Part::mesh("key_gaps", o, 0.0, gaps, vec![m::black(), m::black(), m::black()]),
        Part::lathe("face_flat", o, 0.0, flat, vec![m::face()]),
    ]
}

/// The turned face with its lathe cuts, and nothing round it: the wall would keep a lamp that stands
/// far off away from the half of the face under it.
pub fn face() -> Part {
    Part::lathe("face", [0.0, 0.0], 0.0, face_profile(), vec![m::face()])
}

/// The panel under the dial, between the struts: a shallow vault that falls away towards the driver
/// (photo 08).
pub fn shroud() -> Part {
    // Its upper edge is hidden under the pod's tube.
    let mut o: Vec<P2> = (0_u8..=20).map(|k| polar(250.0, 138.0 + 4.2 * f32::from(k))).collect();
    o.extend([[-234.0, 265.5], [234.0, 265.5]]);
    let o = closed(o);
    let mesh = cast(
        bounds(&o, 2.0),
        1.6,
        -30.0,
        |x, y| inner(&o, x, y),
        |x, y, _| {
            let (u, v) = (x / 230.0, (y - 196.0) / 70.0);
            let bend = 252.0 - 5.0 * (1.0 - u * u);
            10.0 - 10.0 * v * v - 7.0 * u * u - 0.55 * (y - bend).max(0.0)
        },
        |_| 0,
    );
    Part::mesh(
        "shroud",
        [0.0, 0.0],
        0.0,
        mesh,
        vec![m::shroud(), m::shroud(), m::black()],
    )
}

/// The gear cap, a low spun disc of radius `r` with a polished chamfer.
pub fn cap(r: f32) -> Part {
    let p = Profile::new()
        .sharp(r, -1.0, 1)
        .round(r, 1.2, 1, 0.5)
        .round(r - 6.0, 6.0, 1, 1.0)
        .round(r - 7.4, 5.6, 0, 0.6)
        .round(r - 9.0, 4.9, 0, 0.6)
        .sharp(0.0, 4.9, 0)
        .build();
    Part::lathe("gear_cap", [0.0, 0.0], 0.0, p, vec![m::cap(), m::cap_edge()])
}

/// The small lamp over the gear at `at`, where the car keeps its oil lamp: a domed lens in a dark
/// turned seat, unlit or lit.
pub fn tell_tale(name: &str, at: P2, lit: bool) -> Vec<Part> {
    let seat = Profile::new()
        .sharp(9.4, -1.0, 1)
        .round(9.4, 1.8, 0, 0.5)
        .round(8.2, 2.2, 0, 0.4)
        .sharp(7.5, 0.4, 1)
        .sharp(0.0, 0.4, 1)
        .build();
    let mut dome = Profile::new();
    for k in 0..=10 {
        let r = 7.4 * (1.0 - k as f32 / 10.0);
        let z = 0.6 + 2.6 * (1.0 - (r / 7.4).powi(2)).sqrt();
        dome.points.push(ProfilePoint {
            r,
            z,
            mat: 0,
            sharp: false,
        });
    }
    let lens = if lit { m::jewel_lit() } else { m::jewel() };
    vec![
        Part::lathe(&format!("seat_{name}"), at, 0.0, seat, vec![m::tube(), m::black()]),
        Part::lathe(&format!("lens_{name}"), at, 0.0, dome, vec![lens]),
    ]
}

/// An arc-shaped block round twelve o'clock: half its angle, its radii, its foot and top, and the
/// radius of its rounded top edge.
fn window(half: f32, r: [f32; 2], z: [f32; 2], round: f32) -> Mesh {
    let arc = |r: f32, back: bool| {
        (0..=12).map(move |k| {
            let t = k as f32 / 12.0;
            polar(r, lerp(-half, half, if back { 1.0 - t } else { t }))
        })
    };
    let o = closed(arc(r[1], false).chain(arc(r[0], true)).collect());
    cast(
        bounds(&o, 1.0),
        0.35,
        z[0],
        |x, y| inner(&o, x, y),
        |_, _, d| z[1] + round_over(d, round),
        |_| 0,
    )
}

/// The lamp window cut into the satin ring at twelve o'clock; `lit` swaps the lens for its light.
pub fn lamp_window(lit: bool) -> Vec<Part> {
    let o = [0.0, 0.0];
    let lens = if lit { m::lens_lit() } else { m::lens() };
    let part = |name: &str, mesh: Mesh, mat: Mat| Part::mesh(name, o, 0.0, mesh, vec![mat, m::black(), m::black()]);
    vec![
        part("lamp_frame", window(4.9, [239.5, 253.5], [60.0, 71.6], 1.0), m::black()),
        part("lamp_lip", window(4.45, [240.8, 252.2], [60.0, 72.2], 0.8), m::lip()),
        part("lamp_lens", window(4.0, [242.0, 251.0], [60.0, 72.0], 2.4), lens),
    ]
}

/// One raised block of the scale at twelve o'clock: 9.8 px wide and 20 px high, a bar from the wall
/// across the rail, with a narrow bevel round its dark steel top.
pub fn block() -> Mesh {
    let [r0, r1] = BLOCK;
    let o = resample(&rrect(-4.9, -r1, 4.9, -r0, 1.2), 160);
    plateau(&o, &[(0.0, -1.0, 2, true), (0.0, 18.8, 1, true), (1.2, 20.0, 0, true)])
}

/// A wing part over `o` that stops at the pod's ring: its height and slot at `(x, y, d)`.
fn body(o: &[P2], step: f32, floor: f32, height: impl Fn(f32, f32, f32) -> f32) -> Mesh {
    cast(
        bounds(o, 2.0),
        step,
        floor,
        |x, y| inner(o, x, y).min(x.hypot(y) - CLEAR),
        height,
        |_| 0,
    )
}

/// The brow's fan of fine creases on the inside of its bend, as a depth (px).
fn creases(x: f32, y: f32) -> f32 {
    let (dx, dy) = (x - 519.0, y + 58.0);
    let r = dx.hypot(dy);
    let a = dy.atan2(dx).to_degrees();
    if !(112.0..=152.0).contains(&r) || !(-82.0..=-12.0).contains(&a) {
        return 0.0;
    }
    let lines: f32 = (0..15)
        .map(|k| {
            let k = k as f32;
            let centre = -78.0 + 61.0 * k / 14.0 + 1.6 * (k * 2.7).sin();
            let width = 1.5 * (0.75 + 0.35 * (k * 1.9).sin());
            (-((a - centre).to_radians() * r / width).powi(2)).exp()
        })
        .sum();
    lines * ease((r - 113.0) / 9.0) * ease((150.0 - r) / 20.0)
}

fn brow() -> Mesh {
    let o = BROW.outline(3.0);
    let pad = Pad::new(&o, 2.5, 900);
    body(&o, 1.6, 20.0, |x, y, d| {
        40.0 + 1.15 * pad.at(x, y) - 0.85 * creases(x, y) * (d / 4.0).clamp(0.0, 1.0)
    })
}

/// The underside slopes from the leather down to the vent.
fn roof() -> Mesh {
    let o = ROOF.outline(3.0);
    let (top, foot) = (BROW_LOW.points(4.0), ROOF_LOW.points(4.0));
    body(&o, 1.6, 0.0, |x, y, _| {
        let (p, q) = (near(&top, x, y), near(&foot, x, y));
        18.0 + 30.0 * ease(q / (p + q + 0.01))
    })
}

/// The vent's satin frame. Its opening is 1.3 px wider than the vent, whose swept lip fills it.
fn frame() -> Mesh {
    let (o, v) = (FRAME.outline(3.0), VENT.outline(2.0));
    cast(
        bounds(&o, 2.0),
        1.2,
        -44.0,
        |x, y| inner(&o, x, y).min(-inner(&v, x, y) - 1.3).min(x.hypot(y) - CLEAR),
        |x, y, _| 14.0 + round_over(inner(&o, x, y).max(0.0), 2.6),
        |_| 0,
    )
}

fn vent_lip() -> Mesh {
    sweep(
        &resample(&VENT.outline(1.0), 900),
        &[
            (0.0, -44.0, 1, true),
            (0.0, 15.3, 0, true),
            (1.1, 17.0, 0, true),
            (1.7, 17.0, 0, true),
            (1.7, 10.0, 1, true),
        ],
        true,
    )
}

/// The black floor of the vent and its three thin vanes.
fn cavity() -> Mesh {
    Mesh {
        verts: [[236.0, -166.0], [612.0, -166.0], [612.0, -58.0], [236.0, -58.0]]
            .map(|p| [p[0], p[1], -44.0])
            .to_vec(),
        faces: vec![vec![3, 2, 1, 0]],
        mats: vec![0],
        smooth: false,
    }
}

fn vanes() -> Mesh {
    const SECTION: [Edge; 6] = [
        (-1.7, -44.0, 0, true),
        (-1.7, 5.0, 1, true),
        (-0.9, 6.0, 1, true),
        (0.9, 6.0, 1, true),
        (1.7, 5.0, 0, true),
        (1.7, -44.0, 0, true),
    ];
    let mut all = empty();
    all.smooth = false;
    for x in [319.0, 420.0, 521.0] {
        append(&mut all, sweep(&[[x, -164.0], [x, -58.0]], &SECTION, false));
    }
    all
}

/// A round bar over a rounded rectangle, `lift` px of padding per px of half width.
fn rod(o: &[P2], step: f32, base: f32, lift: f32) -> Mesh {
    let pad = Pad::new(o, step.max(1.0), 700);
    body(o, step, 0.0, |x, y, _| base + lift * pad.at(x, y))
}

/// The screen's outline: it follows the pod, then the strut, with round outer corners.
fn screen_outline() -> Vec<P2> {
    let r = RIM + 6.6;
    let [a, b] = STRUT;
    let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
    let l = dx.hypot(dy);
    let (nx, ny) = (dy / l, -dx / l);
    // The strut's edge, 21 px out from its centre line.
    let along = |t: f32| [a[0] + dx * t + nx * 21.0, a[1] + dy * t + ny * 21.0];
    let foot = along((248.0 - (a[1] + ny * 21.0)) / dy);
    let top = along(0.02);
    let mut p = vec![[(r * r - 34.0 * 34.0).sqrt(), -34.0], [608.0, -34.0]];
    let turn = |k: usize| (k as f32 * 11.25).to_radians().sin_cos();
    for k in 1..=8 {
        let (s, c) = turn(k);
        p.push([608.0 + 14.0 * s, -20.0 - 14.0 * c]);
    }
    p.push([622.0, 234.0]);
    for k in 1..=8 {
        let (s, c) = turn(k);
        p.push([608.0 + 14.0 * c, 234.0 + 14.0 * s]);
    }
    p.push(foot);
    p.push([top[0] + 6.0, top[1] + 4.0]);
    let mut y = (top[1] - 4.0).floor();
    while y > -34.0 {
        p.push([(r * r - y * y).sqrt(), y]);
        y -= 4.0;
    }
    closed(p)
}

fn screen() -> Mesh {
    plateau(
        &resample(&screen_outline(), 700),
        &[
            (0.0, 0.0, 2, true),
            (0.0, 8.6, 1, true),
            (1.4, 10.0, 1, true),
            (1.6, 10.0, 0, true),
        ],
    )
}

/// The tray behind the screen, cut off along the strut.
fn tray() -> Mesh {
    let o = rrect(150.0, -40.0, 632.0, 256.0, 4.0);
    let [a, b] = STRUT;
    let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
    let l = dx.hypot(dy);
    cast(
        bounds(&o, 2.0),
        4.0,
        -20.0,
        |x, y| {
            inner(&o, x, y)
                .min(((x - a[0]) * dy - (y - a[1]) * dx) / l + 4.0)
                .min(x.hypot(y) - CLEAR)
        },
        |_, _, _| 6.0,
        |_| 0,
    )
}

/// A shallow crown from `p` towards `q` (which it leaves out), `rise` px high at its middle.
fn crown(p: P2, q: P2, rise: f32) -> impl Iterator<Item = Edge> {
    let (dx, dz) = (q[0] - p[0], q[1] - p[1]);
    let l = dx.hypot(dz);
    (0..6).map(move |i| {
        let u = i as f32 / 6.0;
        let h = 4.0 * rise * u * (1.0 - u);
        (p[0] + dx * u - dz / l * h, p[1] + dz * u + dx / l * h, 0, i == 0)
    })
}

/// The strut from the rail up to the pod: two crowned faces that meet in a crisp ridge, cut off
/// level with the rail's foot.
fn strut() -> Mesh {
    let [a, b] = STRUT;
    let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
    let l = dx.hypot(dy);
    let (d, n) = ([dx / l, dy / l], [dy / l, -dx / l]);
    let mut section: Vec<Edge> = vec![(-15.0, 0.0, 2, true), (-15.0, 26.0, 1, true)];
    section.extend(crown([-13.6, 27.6], [-4.6, 31.0], 0.55));
    section.push((-4.6, 31.0, 1, true));
    section.extend(crown([-3.8, 31.4], [13.4, 27.6], 0.9));
    section.extend([(13.4, 27.6, 1, true), (15.0, 26.0, 2, true), (15.0, 0.0, 2, true)]);
    let up = [a[0] - dx * 0.25, a[1] - dy * 0.25];
    let start = |e: &Edge| [up[0] + n[0] * e.0, up[1] + n[1] * e.0, e.1];
    let end = |e: &Edge| {
        let p = [b[0] + n[0] * e.0, b[1] + n[1] * e.0];
        let t = (b[1] - p[1]) / d[1];
        [p[0] + d[0] * t, p[1] + d[1] * t, e.1]
    };
    let foot: Vec<[f32; 3]> = section.iter().map(end).collect();
    let rows: [Vec<[f32; 3]>; 2] = [section.iter().map(start).collect(), foot.clone()];
    let mut m = net(&rows, false, |j| section[j].2, |j| section[j].3);
    let first = m.verts.len() as u32;
    let count = foot.len() as u32;
    m.verts.extend(foot);
    m.faces.push((0..count).rev().map(|k| first + k).collect());
    m.mats.push(1);
    m
}

/// The padded sill with a seam sunk between its two rows of thread.
fn sill() -> Mesh {
    let o = SILL.outline(2.0);
    let pad = Pad::new(&o, 2.0, 700);
    body(&o, 1.2, 0.0, |x, y, _| {
        4.0 + 11.0 * (1.0 - (-pad.at(x, y) / 7.0).exp()) - 1.5 * (-((y - 287.4) / 1.5).powi(2)).exp()
    })
}

fn thread() -> Mesh {
    const SECTION: [Edge; 5] = [
        (-0.85, 14.0, 0, false),
        (-0.6, 15.3, 0, false),
        (0.0, 15.8, 0, false),
        (0.6, 15.3, 0, false),
        (0.85, 14.0, 0, false),
    ];
    let mut all = empty();
    for (y, from, to) in [(282.4, 236.0, 733.0), (292.4, 241.0, 730.0)] {
        let mut x: f32 = from;
        while x + 7.5 < to {
            let line = [(0.0, 0.0), (0.9, 0.25), (3.7, 0.35), (6.6, 0.25), (7.5, 0.0)].map(|(u, v)| [x + u, y - v]);
            append(&mut all, sweep(&line, &SECTION, false));
            x += 12.1;
        }
    }
    all
}

/// The distance to three lobes round the switch caps' feet, joined by smooth webs.
fn lobes(x: f32, y: f32, r: [f32; 3]) -> f32 {
    let mut d = f32::MAX;
    for (c, r) in CAPS.iter().zip(r) {
        let e = (x - c[0] - LEAN[0]).hypot(y - c[1] - LEAN[1]) - r;
        let h = (28.0 - (d - e).abs()).max(0.0) / 28.0;
        d = d.min(e) - h * h * 7.0;
    }
    d
}

/// The switch plate's outline grown by `grow` px, thinning to `web` px between the lobes: straight
/// on the inside, one smooth wave round the three switches on the outside.
fn carrier(grow: f32, web: f32) -> Vec<P2> {
    let foot = CAPS.map(|c| [c[0] + LEAN[0], c[1] + LEAN[1]]);
    let (y0, y1) = (foot[0][1] - 41.0 - grow, foot[2][1] + 41.0 + grow);
    let x0 = 632.0 - grow.min(1.0);
    let edge = |y: f32| {
        let r = [
            41.0 + lerp(grow, web, ease((y - foot[0][1] + 4.0) / 34.0)),
            41.0 + web,
            41.0 + lerp(grow, web, ease((foot[2][1] - y + 4.0) / 34.0)),
        ];
        let inside = foot
            .iter()
            .map(|f| f[0])
            .chain([664.0])
            .filter(|&x| lobes(x, y, r) <= 0.0)
            .reduce(f32::max);
        let Some(mut a) = inside else { return 640.0 };
        let mut b = 760.0;
        for _ in 0..30 {
            let mid = 0.5 * (a + b);
            if lobes(mid, y, r) <= 0.0 {
                a = mid;
            } else {
                b = mid;
            }
        }
        a
    };
    let turn = |k: usize| (k as f32 * 11.25).to_radians().sin_cos();
    let mut p: Vec<P2> = (0..=8)
        .map(|k| {
            let (s, c) = turn(k);
            [x0 + 13.0 - 13.0 * c, y0 + 13.0 - 13.0 * s]
        })
        .collect();
    let rows = (y1 - y0).floor() as usize;
    p.extend((0..=rows).map(|k| {
        let y = y0 + k as f32;
        [edge(y).max(x0 + 14.0), y]
    }));
    p.extend((0..=8).map(|k| {
        let (s, c) = turn(k);
        [x0 + 13.0 - 13.0 * s, y1 - 13.0 + 13.0 * c]
    }));
    closed(p)
}

/// The outline of the right row's plate, which carries the print round the switches' feet.
pub fn switch_plate() -> Vec<P2> {
    carrier(0.0, 0.0)
}

/// The cast nacelle, the polished lip and the black plate of the switch block.
fn switch_block() -> [Mesh; 3] {
    let (cast_body, lip, plate) = (carrier(9.0, 1.0), carrier(1.5, 1.5), switch_plate());
    [
        body(&cast_body, 1.0, 0.0, |_, _, d| 9.0 + 11.0 * round_over(d, 10.0) / 10.0),
        body(&lip, 0.7, 10.0, |_, _, d| 20.6 + round_over(d, 1.1)),
        body(&plate, 0.8, 10.0, |_, _, d| 22.0 + round_over(d, 0.8)),
    ]
}

/// The three switch caps, after photo 09: a smooth black sleeve, a thin ring lit white at the foot
/// of a ribbed grip that leans out of the panel, a round rim and a recessed face.
fn knobs() -> Mesh {
    const RIBS: usize = 40;
    const CUTS: usize = 8;
    const HEIGHT: f32 = 46.0;
    // Radius, how much of a rib's cut it takes, height as a share of the whole, extra height.
    const SECTION: [[f32; 4]; 15] = [
        [18.5, 0.0, 0.0, 0.0],
        [18.5, 0.0, 0.26, 0.0],
        [22.6, 0.0, 0.28, 0.0],
        [23.0, 0.0, 0.31, 0.0],
        [23.4, 0.7, 0.33, 0.0],
        [25.2, 1.0, 0.50, 0.0],
        [25.6, 1.0, 0.90, 0.0],
        [26.0, 0.6, 0.955, 0.0],
        [26.0, 0.0, 0.985, 0.0],
        [24.6, 0.0, 1.0, 0.6],
        [23.4, 0.0, 1.0, 0.6],
        [22.2, 0.0, 1.0, -0.2],
        [21.6, 0.0, 1.0, -1.0],
        [21.0, 0.0, 1.0, -1.0],
        [0.0, 0.0, 1.0, -0.6],
    ];
    let slot = |j: usize| match j {
        0 | 1 | 10 | 11 => 2,
        2 => 4,
        3..=7 => 0,
        8 | 9 => 1,
        _ => 3,
    };
    let mut all = empty();
    for c in CAPS {
        let rows: Vec<Vec<[f32; 3]>> = (0..RIBS * CUTS)
            .map(|i| {
                let u = (i % CUTS) as f32 / CUTS as f32;
                let cut = 1.7 * if u < 0.5 { 0.0 } else { ((u - 0.5) * TAU).sin().max(0.0) };
                let (s, co) = (TAU * i as f32 / (RIBS * CUTS) as f32).sin_cos();
                SECTION
                    .iter()
                    .map(|&[r, share, f, up]| {
                        let r = r - cut * share;
                        [
                            c[0] + LEAN[0] * (1.0 - f) + r * s,
                            c[1] + LEAN[1] * (1.0 - f) - r * co,
                            22.0 + HEIGHT * f + up,
                        ]
                    })
                    .collect()
            })
            .collect();
        append(&mut all, net(&rows, true, slot, |j| matches!(j, 2 | 3 | 8 | 10 | 12)));
    }
    all
}

/// The dot on each switch cap.
fn marks() -> Mesh {
    let mut all = empty();
    for c in CAPS {
        let rows: Vec<Vec<[f32; 3]>> = (0..24)
            .map(|i| {
                let (s, co) = (TAU * i as f32 / 24.0).sin_cos();
                [[1.9, 0.0], [1.5, 0.7], [0.0, 0.9]]
                    .iter()
                    .map(|&[r, z]| [c[0] + r * s, c[1] - 15.0 - r * co, 67.0 + z])
                    .collect()
            })
            .collect();
        append(&mut all, net(&rows, true, |_| 0, |_| false));
    }
    all
}

/// Both wings; `nap` is the neutral suede texture.
pub fn wings(nap: &Path) -> Vec<Part> {
    let [nacelle, plate_lip, plate] = switch_block();
    let right: Vec<(&str, Mesh, Vec<Mat>)> = vec![
        ("brow", brow(), vec![m::leather(), m::leather(), m::leather()]),
        ("roof", roof(), vec![m::roof(nap), m::roof(nap), m::roof(nap)]),
        ("frame", frame(), vec![m::satin(), m::satin(), m::black()]),
        ("vent_lip", vent_lip(), vec![m::satin_edge(), m::black()]),
        ("cavity", cavity(), vec![m::black()]),
        ("vanes", vanes(), vec![m::satin(), m::satin_edge()]),
        (
            "bar",
            rod(&rrect(150.0, -62.0, 642.0, -36.0, 10.0), 1.1, 10.0, 1.0),
            vec![m::bar(), m::bar(), m::black()],
        ),
        (
            "rail",
            rod(&rrect(210.0, 251.0, 640.0, 266.0, 5.0), 0.8, 14.0, 1.05),
            vec![m::rail(), m::rail(), m::black()],
        ),
        ("screen", screen(), vec![m::screen(), m::screen_edge(), m::black()]),
        ("tray", tray(), vec![m::tray(), m::tray(), m::black()]),
        ("strut", strut(), vec![m::strut(), m::strut_edge(), m::black()]),
        ("sill", sill(), vec![m::sill(nap), m::sill(nap), m::sill(nap)]),
        ("thread", thread(), vec![m::thread()]),
        ("nacelle", nacelle, vec![m::alu(), m::alu(), m::black()]),
        (
            "plate_lip",
            plate_lip,
            vec![m::cap_edge(), m::cap_edge(), m::cap_edge()],
        ),
        ("plate", plate, vec![m::plate(), m::plate(), m::plate()]),
        (
            "knobs",
            knobs(),
            vec![m::grip(), m::grip_edge(), m::black(), m::grip_face(), m::ring_light()],
        ),
        ("marks", marks(), vec![m::dot()]),
    ];
    let mut parts = Vec::with_capacity(right.len() * 2);
    for (name, mesh, mats) in right {
        let left = flip(mesh.clone());
        parts.push(Part::mesh(&format!("{name}_r"), [0.0, 0.0], 0.0, mesh, mats.clone()));
        parts.push(Part::mesh(&format!("{name}_l"), [0.0, 0.0], 0.0, left, mats));
    }
    parts
}
