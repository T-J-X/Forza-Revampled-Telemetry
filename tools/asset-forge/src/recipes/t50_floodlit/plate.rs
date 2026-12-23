//! T50Floodlit's static hardware, plate v4 from board v5 (R0 PASS 2026-12-22), modelled as one
//! scene at true heights: the pod (tube, notched band with its key block, the smooth roll inside it,
//! black inner wall, the conical wall, turned face, gear cap), the lamp window at twelve o'clock, the
//! panel under it, and the wings either side: a padded leather brow, suede on the hood's underside, the
//! pressed panel round the vent, which goes on as the bar over the screen, the black screen in its tray,
//! the rail under it with the strut that carries the pod, a suede sill with two rows of thread and the
//! switch block. The wings are built for the right side and mirrored for the left. Outlines and
//! measurements follow the board, which measured them on the car's photos (`references\`).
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

/// The leather brow. Its end at the pod is a blunt point, sewn to the pod's shoulder (photo 08).
const BROW: Curve = Curve(
    [211.0, -213.0],
    &[
        C([214.0, -222.0], [232.0, -240.0], [262.0, -242.4]),
        C([420.0, -238.0], [556.6, -224.0], [643.3, -200.0]),
        C([703.7, -182.0], [737.6, -146.0], [741.4, -100.0]),
        L([742.4, -82.0]),
        C([741.4, -58.0], [731.0, -47.0], [714.1, -47.0]),
        L([671.6, -47.0]),
        C([650.9, -47.0], [641.5, -58.0], [635.8, -78.0]),
        C([618.8, -134.0], [573.6, -166.0], [509.4, -179.0]),
        C([426.0, -193.0], [330.0, -199.0], [250.0, -200.0]),
        L([228.0, -200.0]),
        C([219.0, -200.0], [212.0, -206.0], [211.0, -213.0]),
    ],
);
/// The upper edge of the pod's leather shoulder, from behind the rim to the brow's crest (photo 08).
const SHOULDER_TOP: Curve = Curve(
    [110.0, -209.0],
    &[
        C([130.0, -214.0], [160.0, -224.0], [190.0, -232.5]),
        C([208.0, -236.5], [230.0, -239.8], [256.0, -242.2]),
    ],
);
/// The shoulder. It runs on under the brow's end and behind the rim.
const SHOULDER: Curve = Curve(
    [110.0, -209.0],
    &[
        C([130.0, -214.0], [160.0, -224.0], [190.0, -232.5]),
        C([208.0, -236.5], [230.0, -239.8], [256.0, -242.2]),
        L([262.0, -226.0]),
        L([256.0, -201.0]),
        L([110.0, -201.0]),
    ],
);
/// How the shoulder leans, by px below y = -243: up to the windscreen, which lights it right to its top
/// edge, then rolling under itself into the dark (photo 08: ten times darker 12 px further down).
const SHOULDER_LEAN: [P2; 8] = [
    [0.0, 40.0],
    [9.0, 34.0],
    [17.0, 30.0],
    [25.0, 25.0],
    [31.0, 14.0],
    [36.0, -2.0],
    [41.0, -20.0],
    [44.0, -28.0],
];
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
/// The panel round the vent, which goes on below it as the bar over the screen.
const PANEL: Curve = Curve(
    [150.0, -182.0],
    &[
        L([250.0, -182.0]),
        C([330.0, -181.0], [420.0, -175.0], [501.9, -161.0]),
        C([564.1, -148.0], [607.5, -116.0], [622.6, -62.0]),
        L([630.0, -62.0]),
        Q([642.0, -62.0], [642.0, -50.0]),
        L([642.0, -36.0]),
        L([150.0, -36.0]),
    ],
);
/// The vent's opening. Its end at the pod is as round as the car's (photo 08).
const VENT: Curve = Curve(
    [280.0, -154.6],
    &[
        C([340.0, -154.0], [424.0, -148.0], [492.0, -137.0]),
        C([549.0, -126.0], [586.8, -104.0], [600.0, -75.0]),
        Q([603.7, -65.0], [591.0, -65.0]),
        L([273.0, -65.0]),
        Q([247.0, -65.0], [247.0, -92.0]),
        L([249.0, -126.0]),
        Q([251.0, -155.0], [280.0, -154.6]),
    ],
);
/// The suede strip under the rail.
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
/// How deep the brow's deepest folds are (px).
const FOLD: f32 = 0.75;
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
    /// Its grain is finer than a pixel, as on photos 02 and 08: coarser grain looks like leather.
    fn blasted(name: &str, color: [f32; 3], rough: f32) -> Mat {
        metal(name, color, rough, "bead", 0.5)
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
    /// The rim from the outside in: a machined edge, the blasted band with its notches, a dark crest that
    /// faces the driver, and a polished roll down to the inner wall.
    pub fn band_edge() -> Mat {
        polished("band_edge", [0.49, 0.50, 0.525], 0.20)
    }
    /// See [`band_edge`].
    pub fn band() -> Mat {
        blasted("band", [0.18, 0.186, 0.197], 0.36)
    }
    /// See [`band_edge`].
    pub fn crest() -> Mat {
        blasted("crest", [0.165, 0.17, 0.18], 0.30)
    }
    /// See [`band_edge`].
    pub fn roll() -> Mat {
        polished("roll", [0.41, 0.42, 0.44], 0.18)
    }
    /// The smooth key block at twelve o'clock.
    pub fn key() -> Mat {
        polished("key", [0.15, 0.157, 0.17], 0.34)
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
        polished("edge", [0.05, 0.051, 0.055], 0.24)
    }
    /// The turned face. The cuts are real ([`super::face_profile`]), so the library's own grain is
    /// stretched until it is flat, and the shine lies across the cuts, as on turned metal.
    pub fn face() -> Mat {
        metal("face", [0.30, 0.31, 0.335], 0.20, "spun", 4000.0)
            .set("aniso", 1.0)
            .set("across", true)
    }
    /// The gear cap's top, turned steel. It is dark because it faces the driver and not a lamp.
    pub fn cap() -> Mat {
        metal("cap", [0.46, 0.47, 0.50], 0.40, "spun", 0.8)
            .set("aniso", 1.0)
            .set("across", true)
    }
    /// The gear cap's satin edge.
    pub fn cap_side() -> Mat {
        polished("cap_side", [0.40, 0.405, 0.42], 0.30)
    }
    /// The polished edge of a knob and of the switch plate.
    pub fn cap_edge() -> Mat {
        polished("cap_edge", [0.40, 0.405, 0.42], 0.15)
    }
    /// The scale's raised blocks, their edges and their inner ends.
    pub fn block() -> Mat {
        blasted("block", [0.22, 0.225, 0.24], 0.34)
    }
    /// See [`block`].
    pub fn block_edge() -> Mat {
        polished("block_edge", [0.69, 0.70, 0.72], 0.34)
    }
    /// See [`block`].
    pub fn block_end() -> Mat {
        blasted("block_end", [0.33, 0.34, 0.36], 0.50)
    }
    /// The navy leather of the brow. At this size the car's hide shows no grain (photo 08), only a
    /// lit crest, so it is a smooth skin; its folds are modelled.
    pub fn leather() -> Mat {
        paint("leather", [0.012, 0.025, 0.072], 0.50, 0.5)
    }
    /// The same hide drawn tight over the pod's shoulder, where it shines.
    pub fn shoulder() -> Mat {
        paint("shoulder", [0.012, 0.025, 0.072], 0.34, 1.0)
    }
    /// The suede, tinted: `nap` is the neutral ComfyUI texture, whose mid grey is 0.214 linear.
    fn suede(name: &str, nap: &Path, tint: [f32; 3], sheen: f32) -> Mat {
        Mat::new("leather", name)
            .color(tint.map(|v| v * 0.214))
            .rough(0.92)
            .set("texture", nap.to_string_lossy().replace('\\', "/"))
            .set("tile_px", super::NAP_TILE)
            .set("tint", json!(tint))
            .set("grain", 1.0)
            .set("sheen", sheen)
    }
    /// Black suede on the hood's underside.
    pub fn roof(nap: &Path) -> Mat {
        suede("roof", nap, [0.146, 0.156, 0.187], 0.45)
    }
    /// Blue suede on the sill. The car's is a strong blue (photo 02: hue 203, saturation 0.9), so it
    /// has no sheen, which would lay grey over it.
    pub fn sill(nap: &Path) -> Mat {
        suede("sill", nap, [0.011, 0.212, 0.549], 0.0)
    }
    /// The sill's thread.
    pub fn thread() -> Mat {
        paint("thread", [0.05, 0.10, 0.22], 0.6, 0.3)
    }
    /// The vent's frame, and the bright edge of its lip and vanes.
    pub fn satin() -> Mat {
        blasted("satin", [0.080, 0.083, 0.093], 0.46)
    }
    /// See [`satin`].
    pub fn satin_edge() -> Mat {
        polished("satin_edge", [0.20, 0.204, 0.22], 0.30)
    }
    /// The frame round the screens: bar, rail and strut are one blasted plate.
    pub fn blast() -> Mat {
        blasted("blast", [0.14, 0.144, 0.156], 0.42)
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
    /// Its recessed face: matt and dark on every key, so that the white symbol stands out (photo 02).
    pub fn grip_face() -> Mat {
        paint("grip_face", [0.034, 0.035, 0.038], 0.6, 0.3)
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

/// How far the rim leans away from the dial, by the distance from its outer edge (px, degrees). Solved
/// under the final light against photo 08 at 6x (`look\rim8draw.py`): the edge and the band mirror the
/// windows, the crest mirrors the dark cabin, and the roll inside it catches the passenger's side.
const RIM_LEAN: [P2; 12] = [
    [0.0, 48.0],
    [0.2, 36.0],
    [0.8, 30.5],
    [3.9, 25.0],
    [6.8, 19.0],
    [7.6, 14.0],
    [8.8, 8.0],
    [10.0, 2.0],
    [11.6, -5.0],
    [13.4, -10.0],
    [14.8, -12.5],
    [16.0, -12.5],
];
/// Where the notched band ends and the crest begins (radius, px).
const CREST_EDGE: f32 = 257.6;

/// The rim's height by radius.
fn rim_height() -> impl Fn(f32) -> f32 {
    let section = Section::new(&RIM_LEAN);
    move |r| 62.6 + section.at(RIM - r)
}

/// How many places the band's notches keep: 2.25 degrees apart (photo 08, unrolled).
const NOTCHES: i16 = 160;
/// Places either side of twelve o'clock that the smooth key block takes.
const KEY_PLACES: i16 = 3;

/// The pod's light band: a narrow face tilted outwards, with a small square notch at every place.
fn band() -> Mesh {
    // Degrees from a place, its notch's edges doubled.
    const STEPS: [f32; 10] = [-0.75, -0.42, -0.33, -0.27, 0.0, 0.27, 0.33, 0.42, 0.75, 1.125];
    const DEPTH: f32 = 3.2;
    let z = rim_height();
    // The section from the crest outwards: radius, height, and how deep a notch cuts there.
    let mut section = vec![[CREST_EDGE, z(CREST_EDGE) - 0.6, 0.0]];
    section.extend([CREST_EDGE, 258.4, 259.0].map(|r| [r, z(r), 0.0]));
    section.extend([259.1, 260.0, 261.0, 262.0, 262.7].map(|r| [r, z(r), DEPTH]));
    section.extend([262.8, 263.2, 263.6, 263.9, 264.2, RIM].map(|r| [r, z(r), 0.0]));
    section.push([RIM, -60.0, 0.0]);
    let turn = 360.0 / f32::from(NOTCHES);
    let places: Vec<(f32, bool)> = (0..NOTCHES)
        .flat_map(|k| STEPS.map(|s| (k, s)))
        .map(|(k, s)| {
            let cut = s.abs() < 0.3 && k > KEY_PLACES && k < NOTCHES - KEY_PLACES;
            (f32::from(k) * turn + s, cut)
        })
        .collect();
    let rows: Vec<Vec<[f32; 3]>> = places
        .iter()
        .map(|&(at, cut)| {
            section
                .iter()
                .map(|&[r, z, depth]| {
                    let [x, y] = polar(r, at);
                    [x, y, if cut { z - depth } else { z }]
                })
                .collect()
        })
        .collect();
    let mut m = net(&rows, true, |j| if section[j][0] > 263.5 { 2 } else { 0 }, |_| false);
    m.smooth = false;
    // Every face that touches a notch's floor is dark: a bright wall in it reads as a bead of light.
    let n = places.len();
    let low = |i: usize, j: usize| places[i % n].1 && section[j][2] > 0.0;
    for (f, slot) in m.mats.iter_mut().enumerate() {
        let (i, j) = (f % n, f / n);
        if low(i, j) || low(i + 1, j) || low(i, j + 1) || low(i + 1, j + 1) {
            *slot = 1;
        }
    }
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
    // The crest and the polished roll in steps of 0.4 px, then the dark wall. A point's metal runs from it
    // to the next point.
    let z = rim_height();
    let mut housing = Profile::new().sharp(CREST_EDGE, -60.0, 3);
    for k in 0..20_u8 {
        let r = CREST_EDGE - 0.4 * f32::from(k);
        let mat = if k < 12 { 0 } else { 2 };
        housing.points.push(ProfilePoint {
            r,
            z: z(r),
            mat,
            sharp: k == 0,
        });
    }
    let housing = housing
        .round(249.6, z(249.6), 1, 0.3)
        .round(241.4, 61.4, 1, 0.6)
        .round(240.6, 59.8, 1, 0.5)
        .round(236.2, 58.0, 1, 0.6)
        .sharp(235.2, 55.5, 3)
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
            vec![m::crest(), m::wall(), m::roll(), m::black()],
        ),
        Part::lathe("glass_edge", o, 0.0, glass, vec![m::edge(), m::black()]),
        Part::lathe("cone", o, 0.0, cone, vec![m::cone(), m::black()]),
        Part::mesh("band", o, 0.0, band(), vec![m::band(), m::black(), m::band_edge()]),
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

/// The gear cap, a low disc of radius `r`: a grooved top inside a satin edge 6 px wide, which leans so
/// that it shows the driver the hidden lamp under the lip.
pub fn cap(r: f32) -> Part {
    let [lamp, height, _] = super::NEAR;
    let sight = (height - 3.0).atan2(lamp + 3.0 - r);
    // A little steeper than a mirror would stand: the shine is then as wide as on the board.
    let lean = 0.5 * (std::f32::consts::FRAC_PI_2 - sight) + 2.4_f32.to_radians();
    let top = 1.2 + 6.0 * lean.tan();
    let p = Profile::new()
        .sharp(r, -1.0, 1)
        .round(r, 1.2, 1, 0.5)
        .round(r - 6.0, top, 1, 1.0)
        .round(r - 7.4, top - 0.4, 0, 0.6)
        .round(r - 9.0, top - 1.1, 0, 0.6)
        .sharp(0.0, top - 1.1, 0)
        .build();
    Part::lathe("gear_cap", [0.0, 0.0], 0.0, p, vec![m::cap(), m::cap_side()])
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
/// across the rail. As on photo 01 its dark steel top, a little lighter towards its inner end, lies
/// between thin bright edges, and light reaches its end face: a bevel here, as the view is straight down.
/// Slots: the top, the edges, the end, the sides.
pub fn block() -> Mesh {
    const HALF: f32 = 4.9;
    const EDGE: f32 = 1.5;
    const TOP: f32 = 20.0;
    const STEPS: i32 = 24;
    let [r0, r1] = BLOCK;
    // The top's inner half rises by up to 8 degrees, so that it mirrors the wall behind it.
    let rise = |y: f32| 0.95 * ((y + 0.5 * (r0 + r1)) / 13.5).clamp(0.0, 1.0).powi(2);
    let end = -r0 - 3.2;
    let (from, to) = (-r1 + EDGE, end - EDGE);
    // One station a row, from the wall inward: y, half the top's width, the height of the top and of the
    // foot of its edges.
    let mut rows = vec![[-r1, HALF, TOP - EDGE, TOP - EDGE]];
    rows.extend((0..=STEPS).map(|i| {
        let y = lerp(from, to, i as f32 / STEPS as f32);
        [y, HALF - EDGE, TOP + rise(y), TOP - EDGE + rise(y)]
    }));
    let foot = TOP - EDGE + rise(end);
    rows.push([end, HALF, foot, foot]);
    rows.push([-r0, HALF, foot - 3.7, foot - 3.7]);
    let mut m = empty();
    m.smooth = false;
    for [y, w, z, rim] in &rows {
        m.verts.extend([
            [-HALF, *y, -1.0],
            [-HALF, *y, *rim],
            [-w, *y, *z],
            [*w, *y, *z],
            [HALF, *y, *rim],
            [HALF, *y, -1.0],
        ]);
    }
    let last = rows.len() - 2;
    for i in 0..=last {
        for j in 0..5 {
            let side = j == 0 || j == 4;
            if i == last && (j == 1 || j == 3) {
                continue; // the edges end where the bevel starts
            }
            let a = (6 * i + j) as u32;
            m.faces.push(vec![a, a + 1, a + 7, a + 6]);
            m.mats.push(match (side, i == last, j == 2 && i > 0 && i + 1 < last) {
                (true, ..) => 3,
                (_, true, _) => 2,
                (.., true) => 0,
                _ => 1,
            });
        }
    }
    m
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

/// A number in 0 to 1 that looks random, the same for the same `k`.
pub fn chance(k: f32) -> f32 {
    ((k * 12.9898 + 4.1414).sin() * 43_758.547).rem_euclid(1.0)
}

/// How far the hide is drawn in at one place of the brow, 0 to about 1. Round the inside of its bend it
/// is gathered into some eighty hair-fine folds of uneven width, depth and length, which thin out along
/// the straight (photo 02 at 3x). `from_edge` is the distance from the brow's inner edge. Each `hide`
/// has folds of its own.
fn folds(x: f32, y: f32, from_edge: f32, hide: u8) -> f32 {
    const COUNT: u8 = 84;
    let (dx, dy) = (x - 519.0, y + 58.0);
    let a = dy.atan2(dx).to_degrees();
    if from_edge > 80.0 || !(-119.0..=-1.0).contains(&a) {
        return 0.0;
    }
    let r = dx.hypot(dy);
    let last = f32::from(COUNT - 1);
    let own = 331.0 * f32::from(hide);
    let chance = |k: f32| chance(k + own);
    let depth: f32 = (0..COUNT)
        .map(|k| {
            let k = f32::from(k);
            let centre = -116.0 + 112.0 * k / last + 0.9 * (chance(k) - 0.5);
            let across = (a - centre).to_radians() * r / (0.75 + 0.4 * chance(k + 50.0));
            let length = 24.0 + 56.0 * chance(k + 130.0);
            let deep = 0.3 + 0.7 * chance(k + 90.0);
            let ends = ease((k + 3.0) / 26.0) * ease((last + 3.0 - k) / 9.0);
            deep * ends * (-across * across).exp() * ease((length - from_edge) / (0.7 * length))
        })
        .sum();
    depth * ease(from_edge / 4.0)
}

fn brow(hide: u8) -> Mesh {
    let o = BROW.outline(3.0);
    let low = BROW_LOW.points(4.0);
    let pad = Pad::new(&o, 2.5, 900);
    body(&o, 0.6, 20.0, |x, y, d| {
        let fold = FOLD * folds(x, y, near(&low, x, y), hide) * (d / 3.0).clamp(0.0, 1.0);
        40.0 + 1.15 * pad.at(x, y) - fold
    })
}

/// The pod's leather shoulder. It lies lower than the brow's end, which stands on it.
fn shoulder() -> Mesh {
    let (o, top) = (SHOULDER.outline(3.0), SHOULDER_TOP.points(3.0));
    let lean = Section::new(&SHOULDER_LEAN);
    body(&o, 0.6, 0.0, |x, y, _| {
        17.0 + lean.at(y + 243.0) + round_over(near(&top, x, y), 1.0)
    })
}

/// The underside lies back under the leather's edge, in its shadow, and slopes down to the vent.
fn roof() -> Mesh {
    let o = ROOF.outline(3.0);
    let (top, foot) = (BROW_LOW.points(4.0), ROOF_LOW.points(4.0));
    body(&o, 1.6, 0.0, |x, y, _| {
        let (p, q) = (near(&top, x, y), near(&foot, x, y));
        16.0 + 6.0 * ease(q / (p + q + 0.01))
    })
}

/// How far the frame's metal leans towards the opening beside it: px from the opening, degrees. The
/// brightness across the car's bar, strut and vent lip on photo 08, solved for these angles under the
/// light of [`super::film`]. Each starts with a small round edge.
const BAR_LEAN: [P2; 12] = [
    [0.0, 60.0],
    [1.2, 6.0],
    [2.0, 4.5],
    [5.0, 3.1],
    [8.0, 0.0],
    [11.0, -1.0],
    [14.0, -1.8],
    [17.0, -2.8],
    [21.0, -3.4],
    [25.0, -5.9],
    [29.0, -8.0],
    [45.0, 0.0],
];
/// See [`BAR_LEAN`]: the strut is rounder and falls off faster.
const STRUT_LEAN: [P2; 10] = [
    [0.0, 60.0],
    [0.8, 22.0],
    [1.5, 16.0],
    [4.5, 10.2],
    [7.5, 6.0],
    [10.5, 3.4],
    [14.0, 1.4],
    [20.0, -0.8],
    [26.0, -6.7],
    [31.0, -10.0],
];
/// See [`BAR_LEAN`]: over the vent the panel slopes into the opening and stays dark.
const LIP_LEAN: [P2; 5] = [[0.0, 60.0], [1.2, 13.9], [34.0, 13.9], [50.0, 7.0], [90.0, 7.0]];

/// The height of a surface that leans as such a table says, px above the opening's edge.
struct Section(Vec<f32>);

impl Section {
    /// Table steps in one px.
    const FINE: f32 = 8.0;

    fn new(lean: &[P2]) -> Self {
        let last = lean.last().copied().unwrap_or_default();
        let mut z = 0.0;
        let heights = (0..=(last[0] * Self::FINE) as usize).map(|k| {
            let at = (k as f32 + 0.5) / Self::FINE;
            let deg = lean.windows(2).find(|w| at <= w[1][0]).map_or(last[1], |w| {
                lerp(w[0][1], w[1][1], (at - w[0][0]) / (w[1][0] - w[0][0]))
            });
            let here = z;
            z += deg.to_radians().tan() / Self::FINE;
            here
        });
        Self(heights.collect())
    }

    /// The height `d` px from the opening; past the table's end it stays level.
    fn at(&self, d: f32) -> f32 {
        let last = self.0.len().saturating_sub(1);
        let u = (d.max(0.0) * Self::FINE).min(last as f32);
        let k = u as usize;
        let get = |k: usize| self.0.get(k.min(last)).copied().unwrap_or_default();
        lerp(get(k), get(k + 1), u.fract())
    }
}

/// The small round edge of the frame on every side but the opening's: `foot` px from it.
fn foot_edge(foot: f32) -> f32 {
    round_over(foot.max(0.0), 1.0) - 1.0
}

/// The panel round the vent and the bar over the screen: one pressed part, which leans one way over
/// the opening and the other way under it.
fn panel() -> Mesh {
    let (o, v) = (PANEL.outline(3.0), VENT.outline(1.5));
    let (bar, lip) = (Section::new(&BAR_LEAN), Section::new(&LIP_LEAN));
    let lit = |x: f32, y: f32| -inner(&v, x, y);
    cast(
        bounds(&o, 2.0),
        0.6,
        -44.0,
        |x, y| inner(&o, x, y).min(lit(x, y)).min(x.hypot(y) - CLEAR),
        |x, y, _| {
            let d = lit(x, y);
            // Measured 12 px up and down, or every facet of the opening's round corners shows as a ray.
            let over = ease(0.5 - (lit(x, y + 12.0) - lit(x, y - 12.0)) / 48.0);
            8.0 + lerp(bar.at(d), lip.at(d) - 6.0, over) + foot_edge((-36.0 - y).min(642.0 - x))
        },
        |_| 0,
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
        (-1.7, 0.0, 1, true),
        (-0.9, 1.0, 1, true),
        (0.9, 1.0, 1, true),
        (1.7, 0.0, 0, true),
        (1.7, -44.0, 0, true),
    ];
    let mut all = empty();
    all.smooth = false;
    for x in [319.0, 420.0, 521.0] {
        append(&mut all, sweep(&[[x, -164.0], [x, -58.0]], &SECTION, false));
    }
    all
}

/// The greater of two distances, with the corner between them rounded over some `k` px.
pub(super) fn round_max(a: f32, b: f32, k: f32) -> f32 {
    let h = (k - (a - b).abs()).max(0.0) / k;
    a.max(b) + h * h * k / 4.0
}

/// Distance towards the screen from the strut's centre line, in dial pixels.
fn strut_offset(x: f32, y: f32) -> f32 {
    let [a, b] = STRUT;
    let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
    ((x - a[0]) * dy - (y - a[1]) * dx) / dx.hypot(dy)
}

/// Distances inside the light edge and the two edges that roll into shade.
/// The mesh and the lighting use the same section, including the curved join.
pub(super) fn rail_edges(x: f32, y: f32) -> [f32; 3] {
    let off = strut_offset(x, y);
    [round_max(15.0 - off, y - 251.0, 16.0), off + 15.0, 266.0 - y]
}

/// The strut that carries the pod and the rail under the screen, joined by a round corner and cut
/// off level with the rail's foot.
fn rail() -> Mesh {
    let lit = |x: f32, y: f32| rail_edges(x, y)[0];
    let foot = |x: f32, y: f32| {
        let [_, side, bottom] = rail_edges(x, y);
        side.min(bottom).min(640.0 - x)
    };
    let (bar, round) = (Section::new(&BAR_LEAN), Section::new(&STRUT_LEAN));
    cast(
        [90.0, 170.0, 642.0, 268.0],
        0.5,
        0.0,
        |x, y| lit(x, y).min(foot(x, y)).min(x.hypot(y) - CLEAR),
        |x, y, _| {
            let strut = ease((15.0 - strut_offset(x, y) - (y - 251.0)) / 24.0 + 0.5);
            let d = lit(x, y);
            14.0 + lerp(bar.at(d), round.at(d), strut) + foot_edge(foot(x, y))
        },
        |_| 0,
    )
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

/// The outline of the strip under the rail, a point every `step` px.
pub fn strip_outline(step: f32) -> Vec<P2> {
    SILL.outline(step)
}

/// The strip's stand-in: it keeps the strip's place and gives the rail its shade. The strip that is seen
/// has a scene of its own ([`super::strip`]).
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

/// The cast nacelle, the polished lip and the black plate of the switch block. The lip is swept along
/// the plate's wave: cut on a grid, its shine broke into steps. It stands over the plate's edge.
fn switch_block() -> [Mesh; 3] {
    const LIP: [Edge; 8] = [
        (0.9, 10.0, 0, false),
        (0.9, 21.8, 0, false),
        (0.75, 22.5, 0, false),
        (0.4, 23.0, 0, false),
        (0.0, 23.2, 0, false),
        (-0.4, 23.1, 0, false),
        (-0.65, 22.8, 0, false),
        (-0.75, 22.0, 0, false),
    ];
    let (cast_body, plate) = (carrier(9.0, 1.0), switch_plate());
    let mut wave = resample(&plate, 1000);
    let n = wave.len();
    // The outline has a point per px of height, so its flat parts have corners: wear them off.
    for _ in 0..6 {
        wave = (0..n)
            .map(|i| {
                let (a, b, c) = (wave[(i + n - 1) % n], wave[i], wave[(i + 1) % n]);
                [0_usize, 1].map(|k| 0.25 * a[k] + 0.5 * b[k] + 0.25 * c[k])
            })
            .collect();
    }
    [
        body(&cast_body, 1.0, 0.0, |_, _, d| 9.0 + 11.0 * round_over(d, 10.0) / 10.0),
        sweep(&wave, &LIP, true),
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
        ("brow", brow(0), vec![m::leather(), m::leather(), m::leather()]),
        (
            "shoulder",
            shoulder(),
            vec![m::shoulder(), m::shoulder(), m::shoulder()],
        ),
        ("roof", roof(), vec![m::roof(nap), m::roof(nap), m::roof(nap)]),
        ("panel", panel(), vec![m::blast(), m::blast(), m::black()]),
        ("cavity", cavity(), vec![m::black()]),
        ("vanes", vanes(), vec![m::satin(), m::satin_edge()]),
        ("rail", rail(), vec![m::blast(), m::blast(), m::black()]),
        ("screen", screen(), vec![m::screen(), m::screen_edge(), m::black()]),
        ("tray", tray(), vec![m::tray(), m::tray(), m::black()]),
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
    for (name, mut mesh, mats) in right {
        // Two hides never fold alike.
        let left = flip(if name == "brow" { brow(1) } else { mesh.clone() });
        // A pattern lies in its part's own px, and the wings' suedes are about one tile apart: the right
        // ones hang from an origin a quarter of a tile lower, or the right sill repeats the left one.
        let own = if matches!(name, "roof" | "sill") {
            0.25 * NAP_TILE
        } else {
            0.0
        };
        for v in &mut mesh.verts {
            v[1] -= own;
        }
        parts.push(Part::mesh(&format!("{name}_r"), [0.0, own], 0.0, mesh, mats.clone()));
        parts.push(Part::mesh(&format!("{name}_l"), [0.0, 0.0], 0.0, left, mats));
    }
    parts
}
