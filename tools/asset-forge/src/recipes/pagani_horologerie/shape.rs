//! The metal of the Pagani Utopia's binnacle, in local 4K px round the cockpit anchor (y down, z up).
//!
//! The layout is board v4.4's (`D:\FH6\dashes\pagani_horologerie\boards\v4.4`), measured on daylight
//! photos of real cars (`references\SOURCES.md` names them): the machined lines, 6 px apart (reference
//! 01), the dials' collar with one slim lip between two satin slopes (A3, A4, B2), the brow's dropped
//! ends beside the screws (A1, A4, D1), the body screws (A4, D1), the porthole's bolted plate, its
//! four-spoked wheel and domed cap (C2, C3, D1, G1), the dials' pins at 9 and 3 o'clock, the blank
//! almond plate over the hub (A8, A9, C3) and the slotted hand with its white baton and looped
//! counterweight (A2, A3, A8 and RM Sotheby's close-up of a speedometer).
//!
//! Nothing here knows Blender: every piece is a mesh plus the names of its finishes ([`Finish`]), so
//! the shapes can be tested, and previewed on the CPU, on their own.
use crate::hero::geom::Mesh;
use crate::hero::sculpt::{
    cast, ease, grid, marks, sweep, tangent, towards, turned, Lettering, Path, Piece, Rail, Stop,
};
use std::f32::consts::{FRAC_PI_2, PI, TAU};

/// The height of the machined face (the tops of its ribs).
pub const FACE: f32 = 14.0;
/// How deep the dials' printed rings lie under 0, so that the collar throws its shadow on them. On the car
/// the glass stands about a third of the ring's radius over the print (G1, C3).
const DEEP: f32 = 26.0;
/// The driver's eye: the point of the binnacle it looks at (local px) and how far away it is. The camera is
/// parallel, so a flat face mirrors one spot of the room and reads as one even grey; an eye sees each part of
/// it under another angle. [`seen`] leans every piece by half that angle.
pub const EYE: [f32; 3] = [0.0, -60.0, 2400.0];
/// The body's shoulder: how wide a band along its outline falls off, and by how much at the outline (px). A
/// face that is flat up to its edge looks cut out of card. This one turns through the lights before it ends,
/// and the crescent outside a dial is all shoulder, so one broad light slides over it from top to bottom.
const SHOULDER: [f32; 2] = [46.0, 11.0];
/// The same round a button, whose lobe has no room for more; and how far from the button's middle the one
/// begins and ends to pass into the other.
const LOBE_SHOULDER: [f32; 2] = [26.0, 5.0];
const LOBE_ENDS: [f32; 2] = [50.0, 120.0];
/// The left dial's centre; the right one is its mirror image.
pub const DIAL: [f32; 2] = [-459.0, 17.0];
/// The printed ring's outside, and the foot of the dial's rim.
pub const RING: f32 = 168.0;
/// The collar on the car (A3, by radius): a dark bevel up from the ring to here, a satin slope up to
/// the lip, one slim polished lip, a satin slope down, and a thin shadow where it meets the body.
const WALL: f32 = 174.0;
const LIP: [f32; 2] = [181.4, 186.0];
const COLLAR: f32 = 194.6;
/// How far it stands over the body's face at its foot; the face is cut to this radius, under the
/// collar, so that every line runs up to the collar's wall; and the room it asks of its neighbours.
const SEAT: f32 = 4.6;
const BORE: f32 = 193.8;
const GAP: f32 = 195.4;
/// The silver centre, and the turned step its two screws sit on.
pub const CENTRE: f32 = 96.0;
const STEP: f32 = 82.0;
/// Where the numerals' ring steps up to the ticks' ring.
const TICKS: f32 = 138.4;
/// The two pins on the printed ring, from the pivot at 9 and 3 o'clock.
const PIN: f32 = 116.4;
/// The needle's hub.
pub const HUB: f32 = 29.0;
/// The porthole below the pivot (from the pivot), and the hole in its bolted plate.
pub const PORT: [f32; 2] = [0.0, 122.0];
pub const PORT_R: f32 = 37.0;
/// The plate's top arc round the hole, the lean of its flared sides (degrees) and its foot along the
/// dial's wall.
const BELL_R: f32 = 52.0;
const BELL_LEAN: f32 = 22.0;
const BELL_FOOT: f32 = 167.0;
/// Its two screws (from the pivot, either side).
const BELL_SCREW: [f32; 2] = [57.0, 145.5];
/// The middle of the gilt wheel in the porthole's well (from the hole's middle).
const TRAIN: [f32; 2] = [-7.0, 30.0];
/// The left button, the smooth land round its gap, and its lobe of the body.
pub const BUTTON: [f32; 2] = [-634.0, 192.0];
const BUTTON_R: f32 = 30.0;
/// Where the button's turned face ends and its shoulder is over: 0.78 of it is face, as on A10.
const BUTTON_FACE: f32 = 21.2;
const BUTTON_EDGE: f32 = 27.2;
const BUTTON_LAND: f32 = 33.0;
const BUTTON_LOBE: f32 = 45.0;
/// The two engraved words: text, side, the angle of its middle round the dial (degrees clockwise
/// from 12 o'clock) and half the angle of its smooth pad.
const WORDS: [(&str, f32, f32, f32); 2] = [("LIFTER", -1.0, 225.0, 9.8), ("SOFT", 1.0, 135.0, 6.9)];
/// The words' baseline and the pads' outside, from the dial's centre.
const WORD_R: f32 = 212.5;
const PAD_R: f32 = 215.5;
/// The body's lobe round the dial, its top arc and its bottom line.
const LOBE: [f32; 2] = [-470.0, 12.0];
const LOBE_R: f32 = 222.0;
const ARCH_TOP: f32 = -300.0;
const BASE: f32 = 234.0;
/// The body's screws (left half) and their heads.
const SCREWS: [[f32; 2]; 2] = [[-482.0, -199.0], [-258.0, 199.0]];
const SCREW_R: f32 = 11.5;
const SINK_R: f32 = 13.0;
/// Rays of the dials' smooth turned parts (under 2 px apart at the collar), and of the faces that
/// carry the lathe's marks.
const RAYS: usize = 720;
const FACE_RAYS: usize = 120;
/// The lathe's marks: how far apart and how steep they are on the buttons and the gilt wheel, on the
/// silver centre and its hub, and on the printed ring. A render px is half a px here, so its pixel filter
/// takes furrows this fine as one: no rings (A8, A9 show none), only the fan of light they add up to. The
/// silver's flanks are shallower: from 0.45 on, its bright wedges mirror the whole key light, stand far
/// over the grade's knee and end in one even tone.
const TURNED: [f32; 2] = [0.18, 0.56];
const TURNED_SILVER: [f32; 2] = [0.18, 0.40];
const TURNED_PRINT: [f32; 2] = [0.18, 0.26];
/// The machined lines: their pitch, how far the rib between two of them is crowned, and a line's own
/// width ([`own`] varies it), its depth and the run of its walls. On the car dark and light stripes are
/// about equally wide (A4, A5, A10). The ribs stay almost flat, or one flank of each mirrors a lamp and
/// the face reads as bright lines on grey; and a line's floor is as dull as the cutter leaves it
/// ([`Finish::Groove`]), because a clean cut in metal this bright throws its light back out and shows
/// no darker than the ribs.
pub const PITCH: f32 = 6.0;
const CROWN: f32 = 0.12;
const CUT: f32 = 1.8;
const CUT_DEEP: f32 = 1.2;
const CUT_WALL: f32 = 0.45;
/// How much longer the macro's grain is drawn along the lines than across them: the cutter's streaks.
const STREAK: f32 = 6.0;
/// The words' pads take the macro this many times finer and this much shallower than the lines: a
/// satin blast, smooth beside the lines (A5, A10).
const PAD_GRAIN: [f32; 2] = [4.0, 0.48];
/// How far a pad reaches under the ribs beside it. The lines keep their full depth up to the pad and stop
/// at its upright side, as on the car (A5, A10): a line that ran out in depth caught the light on its last
/// slope and ended in a bright dot.
const PAD_UNDER: f32 = 0.4;
/// The lips of the screen and of the warning-light windows.
const SCREEN_LIP: f32 = 11.0;
const WINDOW_LIP: f32 = 9.0;
/// Their profile: how wide the polished chamfer is and how far it leans (degrees) at its two edges, how
/// steep the wall behind it stands, how deep the ledge lies, and how wide the screen's second chamfer is
/// (A7; the windows have none, A4). On the car such a lip shines along one side and at a corner and is
/// nearly black on the others, 0.02 to 0.06 beside metal of 0.5 (A4, A7). A roll that starts flat finds a
/// lamp whichever way it faces and draws a white line all round, and a slope of 45 degrees shows the
/// opposite lip's view of the lamp overhead.
const LIP_WIDE: f32 = 2.0;
const LIP_LEAN: [f32; 2] = [40.0, 43.0];
const LIP_STEEP: f32 = 64.0;
const LIP_DEEP: f32 = 6.0;
const SCREEN_LAND: f32 = 1.0;
/// The screen's half width, its top at the middle and at the corners, and its bottom.
const SCREEN: [f32; 4] = [221.0, -266.0, -246.0, 160.0];
/// The crossbar through the screen: its middle line and its radius.
const BAR: [f32; 2] = [-174.5, 7.5];
/// The brow's top edge: its height at the middle, its radius, how far it reaches past the screw's
/// middle, and the radii of the round it comes down in and of the claw that round closes in.
const BROW_TOP: f32 = -317.5;
const BROW_R: f32 = 2140.0;
const BROW_REACH: f32 = 53.0;
const BROW_SHOULDER: f32 = 50.0;
const BROW_CLAW: f32 = 5.0;
/// How far the brow stands over the face along its lower edge, and how much higher its rim lies (px). It
/// throws its shadow on the face, and its own face turns from 40 degrees at the lower edge to level at the
/// rim, so a lamp runs along it. A steeper one mirrored the metal under it and read as smoked plastic.
const VISOR: [f32; 2] = [24.0, 14.0];
/// The pitch of its weave (px), and how far a rib stands up. The ribs run down to the right (A4); a deeper
/// weave throws every lamp about and leaves no line of light along the lacquer.
const TWILL: f32 = 3.1;
const TWILL_HIGH: f32 = 0.17;

/// What a piece is made of.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Finish {
    /// The body's face: natural aluminium, milled in fine upright lines.
    Milled,
    /// The floor of a milled line: the same metal, dull from the cutter.
    Groove,
    /// Polished aluminium: edges, lips, bevels.
    Polished,
    /// The crossbar, a rod polished softer than the lips, so its light runs round it (D2).
    Rod,
    /// The dials' lip, polished a little softer.
    Lip,
    /// The wall and the ledge inside an opening, dark satin. No brushed lines: their mirror image in the
    /// polished edges beside them is a row of dots.
    Ledge,
    /// A wall in its own shadow.
    Wall,
    /// No light at all: the screen and the gaps.
    Black,
    /// The warning lights' dark glass.
    Glass,
    /// The printed ring, satin black.
    Print,
    /// The ticks' ring, turned a little brighter.
    Ticks,
    /// The rim's inner slope, dark satin.
    Bevel,
    /// The collar, light satin.
    Collar,
    /// The silver centre and the buttons, spun.
    Silver,
    /// The hub's face, turned, cooler than the silver round it (A8, A9), and rolled edges.
    Steel,
    Rolled,
    /// The blank plate over the hub.
    Almond,
    /// The porthole's bolted plate, bead-blasted: darker than the silver, much lighter than the print.
    Blasted,
    /// The gear train.
    Train,
    /// The gilt wheel deep in the porthole.
    Gilt,
    /// The brow's carbon, whose weave is in the mesh, and the plain lacquer of its rim.
    Carbon,
    Lacquer,
    /// The lettering's black filling.
    Ink,
    /// The hand's metal.
    Blade,
    /// The hand's white baton.
    Lume,
}

/// One piece: where it stands and what its material slots 0, 2 and 3 are made of. (Slot 1 stays
/// empty, see [`crate::hero::sculpt`].)
#[derive(Debug, Clone, PartialEq)]
pub struct Cut {
    /// Its name.
    pub name: String,
    /// Where its own origin stands.
    pub at: [f32; 2],
    /// The shape.
    pub mesh: Mesh,
    /// The finishes of slots 0, 2 and 3.
    pub of: [Finish; 3],
}

impl Cut {
    fn new(name: &str, at: [f32; 2], mesh: Mesh, of: [Finish; 3]) -> Self {
        Self {
            name: name.into(),
            at,
            mesh,
            of,
        }
    }

    /// One finish all over; walls ([`cast`]'s slot 2) in shadow.
    fn plain(name: &str, at: [f32; 2], mesh: Mesh, of: Finish) -> Self {
        Self::new(name, at, mesh, [of, Finish::Wall, Finish::Wall])
    }

    /// The piece's bounding box `[x0, y0, x1, y1]` in local px.
    #[cfg(test)]
    #[must_use]
    pub fn bounds(&self) -> [f32; 4] {
        let start = [f32::MAX, f32::MAX, f32::MIN, f32::MIN];
        self.mesh.verts.iter().fold(start, |b, v| {
            let (x, y) = (v[0] + self.at[0], v[1] + self.at[1]);
            [b[0].min(x), b[1].min(y), b[2].max(x), b[3].max(y)]
        })
    }
}

/// The pieces as the driver's eye sees them: the whole binnacle bent into a dome so shallow that no edge moves
/// (the camera looks straight down on it), whose slope at a point is half the angle under which [`EYE`] sees
/// that point. A mirror there shows the eye the same spot of the room as the flat one shows a real driver.
fn seen(mut cuts: Vec<Cut>) -> Vec<Cut> {
    let [x, y, far] = EYE;
    for c in &mut cuts {
        for v in &mut c.mesh.verts {
            let off = [v[0] + c.at[0] - x, v[1] + c.at[1] - y];
            v[2] -= (off[0] * off[0] + off[1] * off[1]) / (4.0 * far);
        }
    }
    cuts
}

/// How far the face lies under its own height at `(x, y)`, on its way down to the outline ([`SHOULDER`]).
fn fall(body: &Path, x: f32, y: f32) -> f32 {
    let from_button = (x.abs() + BUTTON[0]).hypot(y - BUTTON[1]);
    let k = ease(LOBE_ENDS[0], LOBE_ENDS[1], from_button);
    let [wide, deep] = [0, 1].map(|i| LOBE_SHOULDER[i] + k * (SHOULDER[i] - LOBE_SHOULDER[i]));
    deep * (1.0 - body.distance(x, y) / wide).clamp(0.0, 1.0).powi(2)
}

/// The pieces with the body's shoulder: whatever stands on the face near the outline bends down with it, so
/// nothing loses its seat. The brow hangs free over the edge, and the dials' turned rings are set into the
/// body with a wall 6 px deep: both stay as they are.
fn shouldered(mut cuts: Vec<Cut>, body: &Path) -> Vec<Cut> {
    let stiff = |name: &str| ["brow", "rpm_", "speed_"].iter().any(|s| name.starts_with(s));
    for c in cuts.iter_mut().filter(|c| !stiff(&c.name)) {
        let [x, y] = c.at;
        for v in &mut c.mesh.verts {
            v[2] -= fall(body, v[0] + x, v[1] + y);
        }
    }
    cuts
}

/// The mirror image about x = 0.
fn mirrored(mut m: Mesh) -> Mesh {
    for v in &mut m.verts {
        v[0] = -v[0];
    }
    for f in &mut m.faces {
        f.reverse();
    }
    m
}

/// The arc over the screen, tangent to both dials' lobes: its centre and radius.
fn arch() -> ([f32; 2], f32) {
    let v = LOBE[1] - ARCH_TOP;
    let r = (LOBE[0] * LOBE[0] + v * v - LOBE_R * LOBE_R) / (2.0 * (v - LOBE_R));
    ([0.0, ARCH_TOP + r], r)
}

/// The body's outline: the arc over the screen, a lobe round each dial and each button, and the
/// crescent cut out below the screen.
#[must_use]
pub fn outline() -> Path {
    const FILLET: f32 = 24.0;
    const CUT_TOP: f32 = 180.0;
    const CUT_R: f32 = 680.0;
    const CORNER: f32 = 40.0;
    let (a, ra) = arch();
    // The fillets between the dial's lobe and the button's touch both, 24 px off each.
    let (da, db) = (LOBE_R + FILLET, BUTTON_LOBE + FILLET);
    let (dx, dy) = (BUTTON[0] - LOBE[0], BUTTON[1] - LOBE[1]);
    let d = dx.hypot(dy);
    let (toward, half) = (dy.atan2(dx), ((d * d + da * da - db * db) / (2.0 * d * da)).acos());
    let off = |t: f32| [LOBE[0] + da * t.cos(), LOBE[1] + da * t.sin()];
    let (waist, notch) = (off(toward + half), off(toward - half));
    let m = [0.0, CUT_TOP + CUT_R];
    let ky = BASE - CORNER;
    let k = [-((CUT_R + CORNER).powi(2) - (m[1] - ky).powi(2)).sqrt(), ky];
    let shoulder = towards(a, LOBE, ra);
    let arc = Piece::arc;
    Path::symmetric(vec![
        arc(m, CUT_R, [0.0, CUT_TOP], towards(m, k, CUT_R), false),
        arc(k, CORNER, towards(k, m, CORNER), [k[0], BASE], true),
        Piece::Line {
            from: [k[0], BASE],
            to: [LOBE[0], BASE],
        },
        arc(LOBE, LOBE_R, [LOBE[0], BASE], towards(LOBE, notch, LOBE_R), true),
        arc(
            notch,
            FILLET,
            towards(notch, LOBE, FILLET),
            towards(notch, BUTTON, FILLET),
            false,
        ),
        arc(
            BUTTON,
            BUTTON_LOBE,
            towards(BUTTON, notch, BUTTON_LOBE),
            towards(BUTTON, waist, BUTTON_LOBE),
            true,
        ),
        arc(
            waist,
            FILLET,
            towards(waist, BUTTON, FILLET),
            towards(waist, LOBE, FILLET),
            false,
        ),
        arc(LOBE, LOBE_R, towards(LOBE, waist, LOBE_R), shoulder, true),
        arc(a, ra, shoulder, [0.0, ARCH_TOP], true),
    ])
}

/// The screen's opening: square below, its top an arc.
#[must_use]
pub fn screen() -> Path {
    const TOP_R: f32 = 22.0;
    const BOTTOM_R: f32 = 12.0;
    let [half, top, corner, bottom] = SCREEN;
    let sag = corner - top;
    let r = (half * half + sag * sag) / (2.0 * sag);
    let c = [0.0, top + r];
    let kx = -half + TOP_R;
    let k = [kx, c[1] - ((r - TOP_R).powi(2) - kx * kx).sqrt()];
    let q = [-half + BOTTOM_R, bottom - BOTTOM_R];
    Path::symmetric(vec![
        Piece::Line {
            from: [0.0, bottom],
            to: [q[0], bottom],
        },
        Piece::arc(q, BOTTOM_R, [q[0], bottom], [-half, q[1]], true),
        Piece::Line {
            from: [-half, q[1]],
            to: [-half, k[1]],
        },
        Piece::arc(k, TOP_R, [-half, k[1]], towards(k, c, -TOP_R), true),
        Piece::arc(c, r, towards(k, c, -TOP_R), [0.0, top], true),
    ])
}

/// The left warning-light window: under the arc, beside the screen, its lower corner cut round by
/// the dial.
#[must_use]
pub fn window() -> Path {
    const X: [f32; 2] = [-390.0, -268.0];
    const UNDER_ARCH: f32 = 27.0;
    const TOP_R: f32 = 14.0;
    const LOW_R: [f32; 2] = [6.0, 9.0];
    const DIAL_R: f32 = 204.0;
    let (a, ra) = arch();
    let rt = ra - UNDER_ARCH;
    let under_arch = |x: f32| [x, a[1] - ((rt - TOP_R).powi(2) - x * x).sqrt()];
    let round_dial = |x: f32, r: f32| [x, DIAL[1] - ((DIAL_R + r).powi(2) - (x - DIAL[0]).powi(2)).sqrt()];
    let (tl, tr) = (under_arch(X[0] + TOP_R), under_arch(X[1] - TOP_R));
    let (br, bl) = (
        round_dial(X[1] - LOW_R[1], LOW_R[1]),
        round_dial(X[0] + LOW_R[0], LOW_R[0]),
    );
    let arc = Piece::arc;
    Path {
        pieces: vec![
            arc(a, rt, towards(a, tl, rt), towards(a, tr, rt), true),
            arc(tr, TOP_R, towards(a, tr, rt), [X[1], tr[1]], true),
            Piece::Line {
                from: [X[1], tr[1]],
                to: [X[1], br[1]],
            },
            arc(br, LOW_R[1], [X[1], br[1]], towards(br, DIAL, LOW_R[1]), true),
            arc(
                DIAL,
                DIAL_R,
                towards(DIAL, br, DIAL_R),
                towards(DIAL, bl, DIAL_R),
                false,
            ),
            arc(bl, LOW_R[0], towards(bl, DIAL, LOW_R[0]), [X[0], bl[1]], true),
            Piece::Line {
                from: [X[0], bl[1]],
                to: [X[0], tl[1]],
            },
            arc(tl, TOP_R, [X[0], tl[1]], towards(a, tl, rt), true),
        ],
    }
}

/// The carbon brow (A1, A4, D1): a band over the arc whose top edge comes round in one sweep at each
/// end and closes in a claw beside the screw. Its lower edge runs concentric with the arc, turns
/// down round the screw and meets the claw.
#[must_use]
pub fn brow() -> Path {
    // The metal left free over the screw's middle, and the round of the lower edge beside it.
    const OVER: f32 = 14.0;
    const ROUND: f32 = 20.0;
    // Where on the shoulder the claw sits (degrees clockwise from 3 o'clock).
    const CLAW_AT: f32 = 150.0;
    let (a, _) = arch();
    let s = SCREWS[0];
    let low = (s[0] - a[0]).hypot(s[1] - a[1]) + OVER;
    let (turn, hollow) = (towards(a, s, low), towards(a, s, low - ROUND));
    let b = [0.0, BROW_TOP + BROW_R];
    let hx = s[0] - BROW_REACH + BROW_SHOULDER;
    let h = [hx, b[1] - ((BROW_R - BROW_SHOULDER).powi(2) - hx * hx).sqrt()];
    let (sin, cos) = CLAW_AT.to_radians().sin_cos();
    let on_shoulder = |r: f32| [h[0] + r * cos, h[1] + r * sin];
    let claw = on_shoulder(BROW_SHOULDER - BROW_CLAW);
    let (leave, meet) = tangent(hollow, -ROUND, claw, BROW_CLAW);
    let arc = Piece::arc;
    Path::symmetric(vec![
        arc(a, low, [0.0, a[1] - low], turn, false),
        arc(hollow, ROUND, turn, leave, false),
        Piece::Line { from: leave, to: meet },
        arc(claw, BROW_CLAW, meet, on_shoulder(BROW_SHOULDER), true),
        arc(
            h,
            BROW_SHOULDER,
            on_shoulder(BROW_SHOULDER),
            towards(b, h, BROW_R),
            true,
        ),
        arc(b, BROW_R, towards(b, h, BROW_R), [0.0, BROW_TOP], true),
    ])
}

/// The brow's edge in two parts: its rim (the top edge down to both claws) and its lower edge.
fn brow_edges(whole: &Path) -> (Path, Path) {
    let p = &whole.pieces;
    let n = p.len();
    let rim = p[3..n - 3].to_vec();
    let lower = p[..3].iter().chain(&p[n - 3..]).copied().collect();
    (Path { pieces: rim }, Path { pieces: lower })
}

/// The porthole's bolted plate round one dial's pivot: a round top concentric with the hole, straight
/// flared sides, and a foot along the dial's wall.
#[must_use]
pub fn bell() -> Path {
    const CORNER: f32 = 5.0;
    let (s, c) = BELL_LEAN.to_radians().sin_cos();
    // The left side: its outward normal, and its run down to the wall.
    let (n, down) = ([-c, -s], [-s, c]);
    let along = |r: f32, u: f32| [PORT[0] + n[0] * r + down[0] * u, PORT[1] + n[1] * r + down[1] * u];
    // The corner's fillet: 5 px in from the side and from the foot.
    let q = along(BELL_R - CORNER, 0.0);
    let half = q[0] * down[0] + q[1] * down[1];
    let rest = q[0] * q[0] + q[1] * q[1] - (BELL_FOOT - CORNER).powi(2);
    let u = -half + (half * half - rest).max(0.0).sqrt();
    let k = along(BELL_R - CORNER, u);
    let o = [0.0, 0.0];
    let side = along(BELL_R, u);
    Path::symmetric(vec![
        Piece::arc(o, BELL_FOOT, [0.0, BELL_FOOT], towards(o, k, BELL_FOOT), true),
        Piece::arc(k, CORNER, towards(o, k, BELL_FOOT), side, true),
        Piece::Line {
            from: side,
            to: along(BELL_R, 0.0),
        },
        Piece::arc(PORT, BELL_R, along(BELL_R, 0.0), [0.0, PORT[1] - BELL_R], true),
    ])
}

/// A rolled edge: up the wall from `foot`, then a quarter ellipse `w` px wide and `h` px high to the
/// flat at `top`. The wall is slot 2, the roll slot 0.
fn rolled(foot: f32, top: f32, w: f32, h: f32) -> Vec<Rail> {
    const N: usize = 10;
    let mut r = vec![Rail::sharp(0.0, foot, 2)];
    r.extend((0..=N).map(|k| {
        let (s, c) = (FRAC_PI_2 * k as f32 / N as f32).sin_cos();
        Rail::soft(w * (1.0 - c), top - h + h * s, 0)
    }));
    r
}

/// The body's outer edge: rolled over, a flat rail, then a fine groove before the ribs start.
fn edge(path: &Path) -> Mesh {
    let top = FACE + 0.4;
    let mut r = rolled(-7.5, top, 5.5, 6.4);
    r.extend([
        Rail::sharp(6.2, top, 2),
        Rail::sharp(6.5, FACE - 2.2, 2),
        Rail::soft(8.4, FACE - 2.2, 2),
    ]);
    sweep(&path.walk(1.5), &r, |_| [1.0, 0.0])
}

/// How far the chamfer has dropped `x` px from its upper edge: it leans a little more on its way down.
fn dip(x: f32) -> f32 {
    let lean = LIP_LEAN[0] + (LIP_LEAN[1] - LIP_LEAN[0]) * (x / LIP_WIDE).min(1.0) / 2.0;
    x * lean.to_radians().tan()
}

/// The share of a lip `w` px wide that fits between an opening's edge and the left dial's gap: `at`
/// is a point of the edge, `out` the way out of the opening.
fn lip_share(at: [f32; 2], out: [f32; 2], w: f32) -> f32 {
    let to = [DIAL[0] - at[0], DIAL[1] - at[1]];
    let q = to[0].hypot(to[1]);
    let cos = (out[0] * to[0] + out[1] * to[1]) / q.max(1e-3);
    if cos <= 0.0 {
        1.0
    } else {
        ((q - GAP - 0.6) / (w * cos)).clamp(0.2, 1.0)
    }
}

/// The lip round an opening, read from the face to the hole: a narrow polished chamfer, a steep wall and
/// a ledge, both dark satin, a second chamfer `land` px wide at the ledge's end (none at 0), and the
/// hole's wall. `share` narrows it.
fn opening(path: &Path, w: f32, land: f32, share: impl Fn(&Stop) -> f32) -> Mesh {
    const END: f32 = 0.35;
    let ledge = FACE - LIP_DEEP;
    let foot = w - LIP_WIDE - (LIP_DEEP - dip(LIP_WIDE)) / LIP_STEEP.to_radians().tan();
    let mut r = vec![
        Rail::sharp(-w, FACE - 3.5, 2),
        Rail::sharp(-w, FACE, 0),
        Rail::soft(-w + LIP_WIDE / 2.0, FACE - dip(LIP_WIDE / 2.0), 0),
        Rail::sharp(-w + LIP_WIDE, FACE - dip(LIP_WIDE), 3),
        Rail::sharp(-foot, ledge, 3),
    ];
    if land > 0.0 {
        r.push(Rail::sharp(-END - land, ledge, 0));
        r.push(Rail::soft(-END - land / 2.0, ledge - dip(land / 2.0), 0));
    }
    r.extend([
        Rail::sharp(-END, ledge - dip(land), 2),
        Rail::sharp(0.0, ledge - 3.0, 2),
        Rail::soft(0.0, -7.0, 2),
    ]);
    sweep(&path.walk(1.0), &r, |s| [share(s), 0.0])
}

/// How much wider or narrower than the mean line `k` is cut (0.9 to 1.1): thin dark lines at one rhythm on
/// smooth, even ribs, as on the car (A4, A5, A10). With four times that spread the face read as wood.
fn own(k: i32) -> f32 {
    0.9 + 0.2 * (k.cast_unsigned().wrapping_mul(0x9E37_79B1) % 1009) as f32 / 1008.0
}

/// Half the width of line `k`, and of its floor.
fn cut(k: i32) -> [f32; 2] {
    let half = CUT / 2.0 * own(k);
    [half, (half - CUT_WALL).max(0.15)]
}

/// The line nearest to `x` and how far `x` lies from its middle.
fn nearest(x: f32) -> (i32, f32) {
    let k = (x / PITCH).round();
    (k as i32, (x - k * PITCH).abs())
}

/// The height of the machined face at `x`, below the ribs' tops.
fn rib(x: f32) -> f32 {
    let (k, off) = nearest(x);
    let [half, floor] = cut(k);
    let line = ((half - off) / (half - floor)).clamp(0.0, 1.0);
    -CROWN * (1.0 - 2.0 * off / PITCH).powi(2) - CUT_DEEP * line
}

/// How far a point lies inside a smooth pad, the strip along the collar that the lines leave free for
/// a word (A5): positive on the pad, its outer corners rounded.
fn pad(word: usize, x: f32, y: f32) -> f32 {
    const CORNER: f32 = 9.0;
    let (_, side, mid, half) = WORDS[word];
    let (dx, dy) = (x - side * -DIAL[0], y - DIAL[1]);
    let r = dx.hypot(dy);
    let off = (dx.atan2(-dy).to_degrees() - mid + 540.0).rem_euclid(360.0) - 180.0;
    let (out, end) = (PAD_R - r, (half - off.abs()).to_radians() * r);
    if out < CORNER && end < CORNER {
        CORNER - (CORNER - out).hypot(CORNER - end)
    } else {
        out.min(end)
    }
}

/// The machined face, cut round every opening: the field of upright lines, then the two words' smooth
/// pads. `relief` is the milling macro's own height.
fn face(relief: &dyn Fn(f32, f32) -> f32) -> [Mesh; 3] {
    let (body, sight, glass) = (outline(), screen(), window());
    let [x0, y0, x1, y1] = body.bounds();
    let (first, last) = ((x0 / PITCH).floor() as i32, (x1 / PITCH).ceil() as i32);
    // Grid lines on both edges of each line's walls, one close outside, and three on the rib.
    let xs: Vec<f32> = (first..=last)
        .flat_map(|k| {
            let [half, floor] = cut(k);
            [
                -half - 0.25,
                -half,
                -floor,
                floor,
                half,
                half + 0.25,
                PITCH / 3.0,
                PITCH / 2.0,
                PITCH / 1.5,
            ]
            .map(|d| k as f32 * PITCH + d)
        })
        .collect();
    // Every opening is the same on both sides, so the left half stands for both.
    let field = |x: f32, y: f32| {
        let x = -x.abs();
        let far = |p: [f32; 2], r: f32| (x - p[0]).hypot(y - p[1]) - r;
        let window = {
            let d = -glass.distance(x, y);
            let w = if (0.0..WINDOW_LIP + 1.0).contains(&d) {
                // The lip is as wide here as on the normal through this point.
                let e = 0.05;
                let g = [
                    glass.distance(x - e, y) - glass.distance(x + e, y),
                    glass.distance(x, y - e) - glass.distance(x, y + e),
                ];
                let l = g[0].hypot(g[1]).max(1e-6);
                let out = [g[0] / l, g[1] / l];
                WINDOW_LIP * lip_share([x - out[0] * d, y - out[1] * d], out, WINDOW_LIP)
            } else {
                WINDOW_LIP
            };
            d - w + 0.5
        };
        if window + far(DIAL, GAP) < 2.0 {
            // Between the window's lip and the dial's collar no metal is left.
            return -1.0;
        }
        (body.distance(x, y) - 7.6)
            .min(-sight.distance(x, y) - SCREEN_LIP + 0.5)
            .min(window)
            .min(far(DIAL, BORE))
            .min(far(BUTTON, BUTTON_LAND - 0.4))
            .min(far(SCREWS[0], SINK_R - 0.4))
            .min(far(SCREWS[1], SINK_R - 0.4))
    };
    let lines = cast(
        &xs,
        &grid(y0, y1, 2.0),
        FACE - 5.5,
        |x, y| field(x, y).min(-pad(0, x, y)).min(-pad(1, x, y)),
        |x, y| FACE + rib(x) + relief(x, y / STREAK),
        |x, _| {
            let (k, off) = nearest(x);
            if off < cut(k)[0] {
                3
            } else {
                0
            }
        },
    );
    let smooth = |k: usize| {
        let (_, side, mid, half) = WORDS[k];
        let ends = [mid - half, mid + half].map(f32::to_radians);
        let across = |f: fn(f32) -> f32, c: f32, sign: f32| {
            let at = ends.map(|a| [BORE, PAD_R + 1.0].map(|r| c + sign * r * f(a)));
            let all = at.concat();
            let (a, b) = all.iter().fold((f32::MAX, f32::MIN), |(a, b), &v| (a.min(v), b.max(v)));
            grid(a - 1.0, b + 1.0, 0.5)
        };
        cast(
            &across(f32::sin, side * -DIAL[0], 1.0),
            &across(f32::cos, DIAL[1], -1.0),
            FACE - 5.5,
            |x, y| field(x, y).min(pad(k, x, y) + PAD_UNDER),
            |x, y| FACE - 0.03 + PAD_GRAIN[1] * relief(PAD_GRAIN[0] * x, PAD_GRAIN[0] * y),
            |_, _| 0,
        )
    };
    [lines, smooth(0), smooth(1)]
}

/// A patch of a path's inside, `inset` px in from it, its top at `height(x, y)` (at most `z`).
fn patch(path: &Path, inset: f32, z: f32, height: impl Fn(f32, f32) -> f32) -> Mesh {
    let [x0, y0, x1, y1] = path.bounds();
    cast(
        &grid(x0 - 1.0, x1 + 1.0, 4.0),
        &grid(y0 - 1.0, y1 + 1.0, 4.0),
        z - 0.5,
        |x, y| path.distance(x, y) - inset,
        height,
        |_, _| 0,
    )
}

/// A turned face from `a` to `b` (radius, height) between crisp edges, the last one into `next`'s slot.
fn face_to(a: [f32; 2], b: [f32; 2], [pitch, steep]: [f32; 2], slot: u8, next: u8) -> Vec<Rail> {
    let mut r = marks(a, b, pitch, steep, slot);
    if let Some(first) = r.first_mut() {
        first.sharp = true;
    }
    if let Some(last) = r.last_mut() {
        (last.sharp, last.slot) = (true, next);
    }
    r
}

/// A flat disc at height `z`.
fn disc(r: f32, z: f32) -> Mesh {
    turned(&[Rail::soft(0.0, z, 0), Rail::soft(r, z, 0)], None, 128)
}

/// The brow, a visor that stands out over the face ([`VISOR`]), so it keeps the light off the metal under
/// it (A4, A7): its rolled edge; its inside, a band of carbon that curves from the lower edge up to the
/// rim; and the raised rim along the top and round the dropped ends (slot 3, plain lacquer as on A4),
/// one band drawn along the outline, which thins out into both claws.
fn carbon() -> [Mesh; 3] {
    const ROLL: f32 = 3.0;
    // The band, by its distance from the outline where it is full: the lacquer ends at 7.4.
    const BAND: [f32; 13] = [3.0, 3.8, 4.6, 5.5, 6.2, 7.0, 7.4, 8.0, 8.7, 9.4, 10.1, 10.8, 11.5];
    let whole = brow();
    let (rim, lower) = brow_edges(&whole);
    let stops = rim.walk(0.8);
    let tip = stops.first().map_or([0.0; 2], |s| s.at);
    // How wide and high the band is here, and how far across it a point lies.
    let full = |x: f32, y: f32| 0.15 + 0.85 * ease(8.0, 60.0, (x.abs() - tip[0].abs()).hypot(y - tip[1]));
    let across = |x: f32, y: f32| {
        let o = rim.distance(x, y).abs();
        o.min(ROLL) + (o - ROLL).max(0.0) / full(x, y)
    };
    let top = |x: f32, y: f32| {
        let (o, l) = (rim.distance(x, y).abs(), lower.distance(x, y).abs());
        let u = across(x, y);
        let crest = (5.0 - u).max(0.0);
        let wall = 6.0 * full(x, y) * (1.0 - ease(5.5, 10.5, u));
        // Steep off the face, level at the rim, and lower towards the claws.
        let (low, reach) = (1.0 - l / (o + l).max(1e-3), (x.abs() - tip[0].abs()).hypot(y - tip[1]));
        let [stand, rise] = VISOR;
        let out = 0.2 + 0.8 * ease(0.0, 90.0, reach);
        FACE + 2.0 + out * (stand + rise * (1.0 - low * low)) + wall - 0.12 * crest * crest
    };
    let edge = sweep(&whole.walk(1.0), &rolled(-14.0, 0.0, ROLL, 4.0), |s| {
        let p = [s.at[0] + s.inward[0] * ROLL, s.at[1] + s.inward[1] * ROLL];
        [1.0, top(p[0], p[1])]
    });
    let [x0, y0, x1, y1] = whole.bounds();
    let inside = cast(
        &grid(x0, x1, 0.5),
        &grid(y0, y1, 0.5),
        FACE - 6.0,
        // The weave starts just under the band's foot, and there is none under the rest of it.
        |x, y| (whole.distance(x, y) - ROLL + 0.1).min((across(x, y) - 9.3) * full(x, y)),
        |x, y| top(x, y) + twill(x, y) * ease(9.3, 12.0, across(x, y)),
        |_, _| 0,
    );
    let rows: Vec<Vec<[f32; 3]>> = stops
        .iter()
        .map(|s| {
            BAND.map(|b| {
                let r = ROLL + (b - ROLL) * full(s.at[0], s.at[1]);
                let p = [s.at[0] + s.inward[0] * r, s.at[1] + s.inward[1] * r];
                // Its foot dives into the weave, so the two meet in one clean line.
                let over = 0.08 - 0.45 * (b - BAND[9]).max(0.0);
                [p[0], p[1], top(p[0], p[1]) + over]
            })
            .to_vec()
        })
        .collect();
    let slots: Vec<u8> = BAND[..12].iter().map(|&b| if b < 7.4 { 3 } else { 0 }).collect();
    let mut band = loft(&rows, &slots);
    band.smooth = true;
    [edge, inside, band]
}

/// The height of the brow's weave: the fine diagonal ribs of a 2x2 twill, [`TWILL`] px apart (A4: ten
/// ribs over 31 px).
fn twill(x: f32, y: f32) -> f32 {
    let u = ((x - y) * std::f32::consts::FRAC_1_SQRT_2 / TWILL).rem_euclid(1.0);
    TWILL_HIGH * (u * PI).sin()
}

/// The crossbar: half a rod, its ends let into the screen's lip.
fn crossbar() -> Mesh {
    const N: usize = 28;
    let ([y, r], end) = (BAR, SCREEN[0] + 5.5);
    // Pieces of a few px, so that [`seen`] can lean them.
    let xs = grid(-end, end, 6.0);
    let mut m = Mesh {
        smooth: true,
        ..Mesh::default()
    };
    for k in 0..=N {
        let (s, c) = (PI * (k as f32 / N as f32)).sin_cos();
        m.verts.extend(xs.iter().map(|&x| [x, y - r * c, FACE - 7.0 + r * s]));
    }
    let wide = xs.len() as u32;
    for k in 0..N as u32 {
        for i in 0..wide - 1 {
            let a = k * wide + i;
            m.faces.push(vec![a, a + 1, a + wide + 1, a + wide]);
            m.mats.push(0);
        }
    }
    m
}

/// A domed screw head of radius `r`, `h` px high over its rim, on its own zero. `open` is the drive:
/// how far a point is outside the slot or the socket (px).
fn screw(r: f32, h: f32, open: impl Fn(f32, f32) -> f32) -> Mesh {
    let g = grid(-r - 0.2, r + 0.2, 0.3);
    cast(
        &g,
        &g,
        -2.0,
        |x, y| (r - x.hypot(y)).min(open(x, y)),
        |x, y| h * (1.0 - (x.hypot(y) / r * 0.92).powi(2)).max(0.0).sqrt(),
        |_, _| 0,
    )
}

/// A hexagon socket, `a` px from its middle to its flats.
fn socket(a: f32) -> impl Fn(f32, f32) -> f32 {
    move |x, y| {
        let (p, q) = (0.5 * x, 0.866 * y);
        x.abs().max((p + q).abs()).max((p - q).abs()) - a
    }
}

/// A socket screw of radius `r` in its burred hole, on a surface at height `z`: the hole, then the
/// head, whose hexagon is `hex` px from its middle to its flats.
fn bolt(r: f32, z: f32, hex: f32) -> [Mesh; 2] {
    let sink = [
        Rail::soft(0.0, z + 0.2, 2),
        Rail::sharp(r + 0.7, z + 0.2, 0),
        Rail::sharp(r + 1.1, z + 0.6, 0),
        Rail::soft(r + 1.7, z - 0.1, 0),
    ];
    [turned(&sink, None, 96), lifted(screw(r, 2.0, socket(hex)), z + 0.1)]
}

/// `m` lifted by `z`.
fn lifted(mut m: Mesh, z: f32) -> Mesh {
    for v in &mut m.verts {
        v[2] += z;
    }
    m
}

/// One dial at `side` (-1 left, 1 right): the printed ring, the rim, the collar, the silver centre
/// and the porthole's plate.
fn dial(side: f32, out: &mut Vec<Cut>) {
    use Finish::*;
    let tag = if side < 0.0 { "rpm" } else { "speed" };
    let at = [side * -DIAL[0], DIAL[1]];
    let mut add = |name: &str, at: [f32; 2], mesh: Mesh, of: [Finish; 3]| {
        // Heights below are over the printed ring; the rim and the collar reach up to the body's face.
        let mesh = if matches!(name, "rim" | "collar") {
            mesh
        } else {
            lifted(mesh, -DEEP)
        };
        out.push(Cut::new(&format!("{tag}_{name}"), at, mesh, of));
    };
    // The ring, the ticks' ring a step higher, and the black gap round the centre.
    let bore = Some((PORT, PORT_R + 3.0));
    let mut ring = vec![Rail::soft(CENTRE - 2.0, -1.5, 2), Rail::soft(CENTRE + 4.2, -1.5, 2)];
    ring.extend(face_to([CENTRE + 4.8, 0.0], [TICKS, 0.0], TURNED_PRINT, 0, 0));
    ring.extend(face_to([TICKS + 1.0, 1.2], [RING + 0.6, 1.2], TURNED_PRINT, 3, 3));
    let ring = turned(&ring, bore, FACE_RAYS);
    add("ring", at, ring, [Print, Black, Ticks]);
    // The rim: a dark bevel up from the ring.
    let rim = [
        Rail::soft(RING - 0.4, 0.6 - DEEP, 3),
        Rail::soft(169.8, 3.8 - DEEP, 3),
        Rail::soft(172.2, 10.5 - DEEP / 2.0, 3),
        Rail::soft(WALL + 0.1, 14.2 + SEAT, 3),
    ];
    add("rim", at, turned(&rim, None, RAYS), [Polished, Wall, Bevel]);
    add("collar", at, turned(&collar(), None, RAYS), [Collar, Black, Lip]);
    // The centre: the hand's black shaft hole, which the hub covers, a turned face, a fine step, a
    // turned land and a polished bevel rolled over its edge.
    let mut centre = vec![Rail::soft(0.0, 10.4, 2)];
    centre.extend(face_to([HUB - 7.0, 10.4], [STEP - 0.6, 10.4], TURNED_SILVER, 0, 2));
    centre.extend([Rail::soft(STEP - 0.6, 9.2, 2), Rail::soft(STEP + 0.6, 9.2, 2)]);
    centre.extend(face_to([STEP + 0.6, 10.9], [CENTRE - 6.4, 10.9], TURNED_SILVER, 0, 0));
    let centre = turned(&centre, bore, FACE_RAYS);
    add("centre", at, centre, [Silver, Wall, Wall]);
    let mut bevel: Vec<Rail> = (0..=8)
        .map(|k| {
            let t = k as f32 / 8.0;
            Rail::soft(CENTRE - 6.5 + 5.7 * t, 10.9 - 1.6 * t - 2.6 * t * t, 0)
        })
        .collect();
    bevel.extend([Rail::sharp(CENTRE - 0.8, 6.7, 2), Rail::soft(CENTRE - 0.8, -1.5, 2)]);
    add("centre_bevel", at, turned(&bevel, bore, RAYS), [Polished, Wall, Wall]);
    add("almond", [at[0], at[1] - 45.0], almond(), [Almond, Wall, Wall]);
    // Its two screws stand on the step, and the two pins outside them on the print.
    for (s, end) in [(-1.0, "l"), (1.0, "r")] {
        for (name, r, [sink, head]) in [
            ("", STEP + 2.5, bolt(6.2, 10.9, 2.7)),
            ("pin_", PIN, bolt(5.0, 0.0, 2.3)),
        ] {
            let p = [at[0] + s * r, at[1]];
            add(&format!("sink_{name}{end}"), p, sink, [Polished, Black, Black]);
            add(&format!("screw_{name}{end}"), p, head, [Polished, Black, Black]);
        }
    }
    // The porthole: a deep dark well with a gilt wheel of the train at its bottom (C2), under a satin
    // plate bolted to the dial, a little crowned.
    const TOP: f32 = 18.0;
    let hole = [at[0] + PORT[0], at[1] + PORT[1]];
    add("port_floor", hole, disc(PORT_R + 3.0, -6.0), [Wall, Wall, Wall]);
    add("port_train", hole, train(), [Gilt, Wall, Wall]);
    // Its web is turned, so the light fans out over it as on the other wheels.
    let web = turned(&face_to([5.6, -3.0], [12.8, -3.0], TURNED, 0, 0), None, FACE_RAYS);
    add(
        "port_web",
        [hole[0] + TRAIN[0], hole[1] + TRAIN[1]],
        web,
        [Gilt, Wall, Wall],
    );
    let plate = bell();
    let fall = |x: f32, y: f32| -0.0014 * ((x - PORT[0]).powi(2) + (y - PORT[1] + 18.0).powi(2));
    let foot = sweep(&plate.walk(0.8), &rolled(1.4, TOP, 3.0, 3.2), |s| {
        [1.0, fall(s.at[0] + 3.0 * s.inward[0], s.at[1] + 3.0 * s.inward[1])]
    });
    add("port_edge", at, foot, [Blasted, Wall, Wall]);
    let [x0, y0, x1, y1] = plate.bounds();
    let flat = cast(
        &grid(x0, x1, 0.8),
        &grid(y0, y1, 0.8),
        TOP - 1.5,
        |x, y| (plate.distance(x, y) - 2.9).min((x - PORT[0]).hypot(y - PORT[1]) - PORT_R - 1.5),
        |x, y| TOP + fall(x, y),
        |_, _| 0,
    );
    add("port_plate", at, flat, [Blasted, Wall, Wall]);
    // Its hole has a plain chamfer: a crescent of light on one side, and no bright ring (C2, C3, D2).
    let lip = [
        Rail::sharp(PORT_R, 2.0, 2),
        Rail::sharp(PORT_R, TOP - 1.7, 0),
        Rail::sharp(PORT_R + 1.2, TOP - 0.5, 3),
        Rail::soft(PORT_R + 1.7, TOP - 0.1, 3),
    ];
    add("port_lip", hole, turned(&lip, None, 256), [Polished, Wall, Blasted]);
    for s in [-1.0, 1.0] {
        let p = [at[0] + s * BELL_SCREW[0], at[1] + BELL_SCREW[1]];
        let name = if s < 0.0 { "l" } else { "r" };
        add(
            &format!("port_sink_{name}"),
            p,
            disc(4.9, TOP + 0.05),
            [Black, Black, Black],
        );
        let head = lifted(screw(4.6, 1.8, socket(1.8)), TOP);
        add(&format!("port_screw_{name}"), p, head, [Polished, Black, Black]);
    }
}

/// The dial's collar from its foot on the rim outwards: a satin slope (slot 0), the slim lip leaning
/// out (slot 3), a satin slope down, and an upright wall that stands on the body's face.
fn collar() -> Vec<Rail> {
    const TOP: f32 = 20.6 + SEAT;
    const LEAN: f32 = 0.4;
    const FOOT: f32 = 10.8 + SEAT;
    // The lip's rails across its width: flat out to here, then edges of a third of a pixel. A softer edge
    // turns past the level and mirrors the lamp overhead whichever way it faces, so the lip never goes
    // dark on one side as the car's does (A3).
    const FLAT: f32 = 0.85;
    const ACROSS: [f32; 13] = [
        -1.0, -0.95, -0.9, -FLAT, -0.8, -0.4, 0.0, 0.4, 0.8, FLAT, 0.9, 0.95, 1.0,
    ];
    let [start, end] = LIP;
    let mut r: Vec<Rail> = (0..=8)
        .map(|k| {
            let t = k as f32 / 8.0;
            Rail::soft(WALL + (start - WALL) * t, 14.0 + SEAT + 7.0 * t - 0.9 * t * t, 0)
        })
        .collect();
    r.extend(ACROSS.iter().enumerate().map(|(k, u)| {
        let at = start + (end - start) * (u + 1.0) / 2.0;
        let roll = (u.abs() - FLAT).max(0.0) / (1.0 - FLAT);
        let z = TOP - LEAN * (at - start) - 0.5 * roll * roll;
        match k {
            0 => Rail::sharp(at, z, 3),
            12 => Rail::sharp(at, z, 0),
            _ => Rail::soft(at, z, 3),
        }
    }));
    let (z, run) = (TOP - LEAN * (end - start) - 0.5, COLLAR - end);
    let (a, b) = (0.62, (z - FOOT - 0.62 * run) / (run * run));
    r.extend((1..12).map(|k| {
        let t = run * k as f32 / 12.0;
        Rail::soft(end + t, z - a * t - b * t * t, 0)
    }));
    r.extend([Rail::sharp(COLLAR, FOOT, 0), Rail::soft(COLLAR, FACE - 6.0, 0)]);
    r
}

/// The pointed almond plate over a hub, 93 by 17 px, round its own middle. The car's carries its
/// maker's name; ours stays blank.
fn almond() -> Mesh {
    const HALF: [f32; 2] = [46.5, 8.5];
    let r = (HALF[0] * HALF[0] + HALF[1] * HALF[1]) / (2.0 * HALF[1]);
    let field = |x: f32, y: f32| {
        let far = r - HALF[1];
        (r - x.hypot(y - far)).min(r - x.hypot(y + far))
    };
    cast(
        &grid(-47.0, 47.0, 0.4),
        &grid(-9.0, 9.0, 0.25),
        10.2,
        field,
        |x, y| {
            let d = field(x, y);
            let edge = 0.9 * (1.0 - (d / 0.9).clamp(0.0, 1.0)).powi(2) + 0.6 * ease(1.4, 2.0, d);
            11.8 - edge - 0.5 * (y / HALF[1]).powi(2) - 0.7 * (x / HALF[0]).powi(2)
        },
        |_, _| 0,
    )
}

/// The gilt wheel at the bottom of the porthole's well, cut round by it.
fn train() -> Mesh {
    const AT: [f32; 2] = TRAIN;
    let field = |x: f32, y: f32| {
        let (dx, dy) = (x - AT[0], y - AT[1]);
        let t = 1.0 - 2.0 * ((dx.atan2(-dy) / TAU * 34.0).rem_euclid(1.0) - 0.5).abs();
        (17.4 + 2.2 * ((t - 0.4) / 0.3).clamp(0.0, 1.0) - dx.hypot(dy)).min(PORT_R + 1.0 - x.hypot(y))
    };
    cast(
        &grid(-28.0, 14.0, 0.3),
        &grid(9.0, 40.0, 0.3),
        -6.0,
        field,
        |x, y| {
            let r = (x - AT[0]).hypot(y - AT[1]);
            let edge = 0.9 * (1.0 - (field(x, y) / 0.9).clamp(0.0, 1.0)).powi(2);
            -2.4 - edge - 0.9 * ease(13.4, 12.6, r) * ease(5.0, 5.8, r)
        },
        |_, _| 0,
    )
}

/// A word engraved along its dial's collar, the letters' feet away from the dial's centre: seriffed
/// capitals 10 px high, as on the car (A5, C2). The font's lightest weight is thickened by a fine
/// outline, so its hairlines still stand 1 px wide.
fn word(text: &str, side: f32, mid: f32) -> Mesh {
    const R: f32 = WORD_R;
    let c = [side * -DIAL[0], DIAL[1]];
    let at = |deg: f32| {
        let (s, k) = deg.to_radians().sin_cos();
        [c[0] + R * s, c[1] - R * k]
    };
    let (p, q) = (at(mid + 25.0), at(mid - 25.0));
    let pad = 16.0;
    let bounds = [
        p[0].min(q[0]) - pad,
        p[1].min(q[1]) - pad,
        p[0].max(q[0]) + pad,
        p[1].max(q[1]) + pad,
    ];
    let body = format!(
        r##"<path id="a" d="M{} {}A{R} {R} 0 0 0 {} {}" fill="none"/><text font-family="STIX Two Text" font-size="15.2" letter-spacing="2" stroke="#fff" stroke-width="0.4" text-anchor="middle"><textPath xlink:href="#a" startOffset="50%">{text}</textPath></text>"##,
        p[0], p[1], q[0], q[1]
    );
    // Clear of the milling macro's highest bump.
    Lettering::new(bounds, &body).paint(FACE + 0.45)
}

/// Every piece of the binnacle's plate. `relief` is the milling macro's own height (px) at a point of
/// the machined face.
#[must_use]
pub fn binnacle(relief: &dyn Fn(f32, f32) -> f32) -> Vec<Cut> {
    use Finish::*;
    /// The black floor, under the deepest piece.
    const UNDER: f32 = -8.0 - DEEP;
    let o = [0.0, 0.0];
    let (body, sight, glass) = (outline(), screen(), window());
    let mut cuts = vec![
        Cut::plain("floor", o, patch(&body, 3.0, UNDER, |_, _| UNDER), Black),
        Cut::plain("edge", o, edge(&body), Polished),
        Cut::new(
            "screen_lip",
            o,
            opening(&sight, SCREEN_LIP, SCREEN_LAND, |_| 1.0),
            [Polished, Wall, Ledge],
        ),
        Cut::plain("crossbar", o, crossbar(), Rod),
    ];
    let lip = opening(&glass, WINDOW_LIP, 0.0, |s| {
        lip_share(s.at, [-s.inward[0], -s.inward[1]], WINDOW_LIP)
    });
    // The glass leans back towards its foot, so the studio's light runs out down it (A4).
    let [_, y0, _, y1] = glass.bounds();
    let pane = patch(&glass, -0.3, FACE - 8.5, |_, y| {
        let t = (y - y0) / (y1 - y0);
        FACE - 8.5 - (y1 - y0) * (0.01 * t + 0.075 * t * t)
    });
    let machined = face(relief).into_iter().zip(["face", "pad_lifter", "pad_soft"]);
    cuts.extend(machined.map(|(m, name)| Cut::new(name, o, m, [Milled, Wall, Groove])));
    cuts.extend([
        Cut::new("window_lip_l", o, lip.clone(), [Polished, Wall, Ledge]),
        Cut::new("window_lip_r", o, mirrored(lip), [Polished, Wall, Ledge]),
        Cut::plain("window_l", o, pane.clone(), Glass),
        Cut::plain("window_r", o, mirrored(pane), Glass),
    ]);
    // The buttons (A10): a turned disc, a fine dark groove and a broad shoulder that rolls over into a
    // narrow gap. The hole has a polished chamfer, which only catches the light on the side that faces
    // it, and a smooth land outside.
    let mut button = vec![Rail::soft(0.0, FACE + 3.0, 0)];
    button.extend(face_to([0.4, FACE + 3.0], [BUTTON_FACE, FACE + 3.0], TURNED, 0, 2));
    button.push(Rail::soft(BUTTON_FACE, FACE + 1.6, 2));
    button.push(Rail::soft(BUTTON_FACE + 0.9, FACE + 1.6, 2));
    let mut skirt = vec![Rail::sharp(BUTTON_FACE + 0.9, FACE + 1.6, 2)];
    skirt.extend((0..=12).map(|k| {
        let t = k as f32 / 12.0;
        let z = FACE + 2.8 - 0.5 * t - 3.6 * (1.0 - (1.0 - t.powi(4)).sqrt());
        Rail::soft(BUTTON_FACE + 0.9 + (BUTTON_EDGE - BUTTON_FACE - 0.9) * t, z, 0)
    }));
    skirt.extend([
        Rail::sharp(BUTTON_EDGE, FACE - 1.4, 2),
        Rail::soft(BUTTON_EDGE, FACE - 5.0, 2),
    ]);
    let land = [
        Rail::sharp(BUTTON_R - 0.6, FACE - 5.0, 2),
        Rail::sharp(BUTTON_R - 0.6, FACE - 1.5, 0),
        Rail::sharp(BUTTON_R + 0.7, FACE - 0.1, 3),
        Rail::soft(BUTTON_LAND - 0.4, FACE - 0.1, 3),
        Rail::soft(BUTTON_LAND, FACE - 0.9, 3),
    ];
    for side in [-1.0_f32, 1.0] {
        let name = if side < 0.0 { "l" } else { "r" };
        let at = [side * -BUTTON[0], BUTTON[1]];
        cuts.push(Cut::new(
            &format!("button_land_{name}"),
            at,
            turned(&land, None, 256),
            [Polished, Wall, Milled],
        ));
        cuts.push(Cut::plain(
            &format!("button_gap_{name}"),
            at,
            disc(BUTTON_R + 0.6, FACE - 4.6),
            Black,
        ));
        cuts.push(Cut::plain(
            &format!("button_{name}"),
            at,
            turned(&button, None, FACE_RAYS),
            Silver,
        ));
        cuts.push(Cut::plain(
            &format!("button_skirt_{name}"),
            at,
            turned(&skirt, None, 256),
            Lip,
        ));
        for (k, p) in SCREWS.iter().enumerate() {
            let at = [side * -p[0], p[1]];
            cuts.push(Cut::plain(
                &format!("sink_{name}{k}"),
                at,
                disc(SINK_R, FACE - 3.0),
                Black,
            ));
            cuts.push(Cut::new(
                &format!("screw_{name}{k}"),
                at,
                lifted(screw(SCREW_R, 5.0, socket(4.8)), FACE - 2.8),
                [Polished, Black, Black],
            ));
        }
        dial(side, &mut cuts);
    }
    for (text, side, mid, _) in WORDS {
        cuts.push(Cut::plain(&text.to_lowercase(), o, word(text, side, mid), Ink));
    }
    let [edge, inside, rim] = carbon();
    cuts.push(Cut::plain("brow_edge", o, edge, Lacquer));
    cuts.push(Cut::new("brow", o, inside, [Carbon, Wall, Lacquer]));
    cuts.push(Cut::new("brow_rim", o, rim, [Carbon, Wall, Lacquer]));
    seen(shouldered(cuts, &body))
}

/// The rolled edge the screen has when the driver turns the housing off (TJX, 2026-12-22: "It doesn't always
/// need a frame"): its width, its fall, and its slope where it begins. It turns through the key's mirror
/// angle, so a line of light runs along it.
const ROLL: [f32; 3] = [9.0, 9.0, 0.15];
/// Its render's frame: x, y, width, height (local px).
pub const SCREEN_ALONE: [f32; 4] = [-244.0, -289.0, 488.0, 472.0];

/// The side of a dial's frame without the housing, round the dial's centre (local px).
pub const DIAL_ALONE: f32 = 400.0;

/// Where the frame of a dial's render without the housing begins: `side` -1 left, 1 right (local px).
#[must_use]
pub fn dial_alone_at(side: f32) -> [f32; 2] {
    [side * -DIAL[0] - DIAL_ALONE / 2.0, DIAL[1] - DIAL_ALONE / 2.0]
}

/// One dial without the housing, as it stands in the binnacle. It is no cut-out of the plate: there the
/// brow throws its shape into the collar, and the body's lines end against it (Asset check, 2026-12-23).
#[must_use]
pub fn dial_alone(side: f32) -> Vec<Cut> {
    let mut cuts = Vec::new();
    dial(side, &mut cuts);
    seen(cuts)
}

/// The screen without the housing: its lip, its crossbar and its black ground as they stand in the binnacle,
/// and a rolled edge of its own outside.
pub fn screen_alone() -> Vec<Cut> {
    let mut cuts = binnacle(&|_, _| 0.0);
    cuts.retain(|c| c.name == "screen_lip" || c.name == "crossbar");
    let sight = screen();
    let [wide, high, start] = ROLL;
    let mut roll = vec![Rail::sharp(-SCREEN_LIP - wide, FACE - high - 5.0, 2)];
    roll.extend((0..=12).map(|k| {
        let out = wide * (1.0 - k as f32 / 12.0);
        let z = FACE - start * out - (high - start * wide) * (out / wide).powi(2);
        match k {
            0 | 12 => Rail::sharp(-SCREEN_LIP - out, z, 0),
            _ => Rail::soft(-SCREEN_LIP - out, z, 0),
        }
    }));
    let o = [0.0, 0.0];
    cuts.extend(seen(vec![
        Cut::plain(
            "screen_ground",
            o,
            patch(&sight, -0.5, -8.0, |_, _| -8.0),
            Finish::Black,
        ),
        Cut::plain(
            "screen_roll",
            o,
            sweep(&sight.walk(1.0), &roll, |_| [1.0, 0.0]),
            Finish::Collar,
        ),
    ]));
    cuts
}

/// Joins rows of points into a strip: `slots[k]` is the material of the band between points `k` and
/// `k + 1` of every row. Flat facets.
fn loft(rows: &[Vec<[f32; 3]>], slots: &[u8]) -> Mesh {
    let mut m = Mesh::default();
    let n = slots.len() + 1;
    for r in rows {
        m.verts.extend(r.iter().take(n));
    }
    for a in 0..rows.len().saturating_sub(1) {
        for (k, &slot) in slots.iter().enumerate() {
            let (p, q) = ((a * n + k) as u32, ((a + 1) * n + k) as u32);
            m.faces.push(vec![p, p + 1, q + 1, q]);
            m.mats.push(slot);
        }
    }
    m
}

/// Where the hand's open slot ends, where its white baton starts, and its tip (px from the pivot).
const NEEDLE_SLOT: f32 = 73.0;
const NEEDLE_LIT: f32 = 101.0;
pub const NEEDLE_TIP: f32 = 148.0;

/// The hand, pointing up from its pivot: two bevelled bars from the hub with the dial showing between
/// them, a slim neck where they join, a white baton from there to the tip, and a looped
/// counterweight.
#[must_use]
pub fn needle() -> Vec<Cut> {
    use Finish::*;
    // Half the width of the two bars, their slot, the neck and the baton.
    const BARS: f32 = 4.5;
    const SLOT: f32 = 1.5;
    const NECK: f32 = 2.3;
    const BATON: f32 = 4.0;
    const RIDGE: f32 = 0.45;
    const FINE: f32 = 0.25;
    let o = [0.0, 0.0];
    let xs = grid(-5.0, 5.0, FINE);
    let bars = |x: f32, y: f32| {
        let r = -y;
        let half = BARS + (NECK - BARS) * ease(NEEDLE_SLOT + 1.0, NEEDLE_SLOT + 12.0, r);
        let off = r - r.clamp(HUB - 12.0, NEEDLE_SLOT - SLOT);
        (half - x.abs())
            .min(NEEDLE_LIT + 4.0 - r)
            .min(r - HUB + 9.0)
            .min(x.hypot(off) - SLOT)
    };
    let metal = cast(
        &xs,
        &grid(-NEEDLE_LIT - 4.5, 9.5 - HUB, FINE),
        0.0,
        bars,
        |x, y| 0.5 + (1.15 * bars(x, y).max(0.0)).min(1.9),
        |_, _| 0,
    );
    // The baton's corners are rounded by a pixel.
    let baton = |x: f32, y: f32| {
        let (mid, half) = ((NEEDLE_LIT + NEEDLE_TIP) * 0.5, (NEEDLE_TIP - NEEDLE_LIT) * 0.5);
        let (dx, dy) = (x.abs() - BATON + 1.0, (y + mid).abs() - half + 1.0);
        1.0 - dx.max(0.0).hypot(dy.max(0.0)) - dx.max(dy).min(0.0)
    };
    let white = cast(
        &xs,
        &grid(-NEEDLE_TIP - 0.5, 0.5 - NEEDLE_LIT, FINE),
        0.6,
        baton,
        // Two facets that meet in a ridge, so that one side takes the light and the other loses it.
        |x, _| 3.0 - RIDGE * x.abs(),
        |_, _| 0,
    );
    // The loop: round wire bent to a trapezoid, from the hub's edge to 54.5 px behind the pivot.
    let ring = Path::rounded(&[
        ([-9.0, 28.6], 6.0),
        ([9.0, 28.6], 6.0),
        ([11.0, 54.5], 7.5),
        ([-11.0, 54.5], 7.5),
    ]);
    let wire: Vec<Rail> = (0..=14)
        .map(|k| {
            let (s, c) = (PI * k as f32 / 14.0).sin_cos();
            Rail::soft(1.9 * (1.0 - c), 2.2 * s, 0)
        })
        .collect();
    let neck: Vec<Vec<[f32; 3]>> = [20.0, 30.5]
        .iter()
        .map(|&y| vec![[-3.4, y, 0.0], [-2.2, y, 1.6], [2.2, y, 1.6], [3.4, y, 0.0]])
        .collect();
    vec![
        Cut::plain("bars", o, metal, Blade),
        Cut::plain("baton", o, white, Lume),
        Cut::plain("loop", o, sweep(&ring.walk(0.6), &wire, |_| [1.0, 0.0]), Polished),
        Cut::plain("neck", o, loft(&neck, &[0, 0, 0]), Polished),
    ]
}

/// The needle's hub: a turned steel cap with a rolled edge.
#[must_use]
pub fn hub() -> Vec<Cut> {
    let mut face = vec![Rail::soft(0.0, 5.6, 0)];
    face.extend(face_to([0.4, 5.6], [HUB - 3.0, 5.3], TURNED_SILVER, 0, 0));
    let edge = [
        Rail::soft(HUB - 3.1, 5.3, 0),
        Rail::soft(HUB - 2.3, 5.0, 0),
        Rail::soft(HUB - 1.4, 4.3, 0),
        Rail::soft(HUB - 0.8, 3.4, 0),
        Rail::sharp(HUB - 0.4, 2.2, 2),
        Rail::soft(HUB - 0.4, 0.0, 2),
    ];
    let o = [0.0, 0.0];
    vec![
        Cut::plain("hub", o, turned(&face, None, FACE_RAYS), Finish::Steel),
        Cut::plain("hub_edge", o, turned(&edge, None, 256), Finish::Rolled),
    ]
}

/// The wheel's teeth, and its tip.
pub const TEETH: usize = 30;
pub const WHEEL_R: f32 = 32.0;

/// The porthole's open wheel (C2, D1, G1): thirty slim teeth, a thin rim, and four spokes that flare
/// into the rim and the hub.
#[must_use]
pub fn wheel() -> Vec<Cut> {
    const ROOT: f32 = 28.4;
    const RIM: f32 = 25.0;
    const HUB_R: f32 = 9.6;
    const SPOKES: f32 = 4.0;
    let field = |x: f32, y: f32| {
        let (r, a) = (x.hypot(y), x.atan2(-y));
        // The tooth's flank: 0 at the gap's middle, 1 at the tooth's.
        let t = 1.0 - 2.0 * ((a / TAU * TEETH as f32).rem_euclid(1.0) - 0.5).abs();
        let teeth = ROOT + (WHEEL_R - ROOT) * ((t - 0.46) / 0.2).clamp(0.0, 1.0) - r;
        let sector = TAU / SPOKES;
        let off = (a + 0.35).rem_euclid(sector) - sector * 0.5;
        let half = 2.2 + 2.4 * ((HUB_R - r) / 1.9).exp() + 2.4 * ((r - RIM) / 1.6).exp();
        let spoke = if off.cos() > 0.0 {
            (half - (r * off.sin()).abs()).min(RIM + 1.0 - r)
        } else {
            -1.0
        };
        teeth.min(r - RIM).max(spoke).max(HUB_R - r)
    };
    let g = grid(-WHEEL_R - 0.6, WHEEL_R + 0.6, 0.25);
    let m = cast(
        &g,
        &g,
        0.0,
        field,
        |x, y| 3.0 - 1.1 * (1.0 - (field(x, y) / 1.1).clamp(0.0, 1.0)).powi(2),
        |_, _| 0,
    );
    vec![Cut::plain("wheel", [0.0, 0.0], m, Finish::Train)]
}

/// How far the wheel's bearing reaches from its axis.
pub const BEARING_R: f32 = 11.0;

/// The wheel's bearing (C2, C3, D1, G1): a turned collar and one polished dome on the wheel's own
/// axis. Nothing else stands over the wheel.
#[must_use]
pub fn bearing() -> Vec<Cut> {
    const N: usize = 16;
    let o = [0.0, 0.0];
    let collar = [
        Rail::soft(0.0, 5.0, 0),
        Rail::sharp(9.6, 5.0, 0),
        Rail::soft(10.4, 4.6, 0),
        Rail::sharp(BEARING_R, 3.6, 2),
        Rail::soft(BEARING_R, 0.0, 2),
    ];
    let mut cap: Vec<Rail> = (0..=N)
        .map(|k| {
            let (s, c) = (FRAC_PI_2 * k as f32 / N as f32).sin_cos();
            Rail::soft(9.0 * s, 5.4 + 5.6 * c, 0)
        })
        .collect();
    cap.push(Rail::soft(9.0, 4.6, 0));
    vec![
        Cut::plain("bearing_collar", o, turned(&collar, None, 128), Finish::Rolled),
        Cut::plain("bearing_cap", o, turned(&cap, None, 128), Finish::Rolled),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::hero::frame;

    fn no_relief(_: f32, _: f32) -> f32 {
        0.0
    }

    /// Every path of the body runs on without a gap or a kink.
    #[test]
    fn the_paths_are_tangent_all_round_and_the_same_on_both_sides() {
        for (name, p, both) in [
            ("outline", outline(), true),
            ("screen", screen(), true),
            ("window", window(), false),
            ("brow", brow(), true),
            ("bell", bell(), true),
        ] {
            let stops = p.walk(1.0);
            for (i, a) in stops.iter().enumerate() {
                let b = stops[(i + 1) % stops.len()];
                let gap = (a.at[0] - b.at[0]).hypot(a.at[1] - b.at[1]);
                let turn = a.inward[0] * b.inward[0] + a.inward[1] * b.inward[1];
                assert!(
                    gap < 1.02 && turn > 0.995,
                    "{name} at {:?}: gap {gap}, turn {turn}",
                    a.at
                );
            }
            if both {
                for s in stops.iter().step_by(17) {
                    assert!(p.distance(-s.at[0], s.at[1]).abs() < 0.02, "{name} at {:?}", s.at);
                }
            }
        }
    }

    #[test]
    fn the_binnacle_and_its_brow_fit_the_envelope() {
        let [ex, ey, ew, eh] = frame::COCKPIT.envelope;
        for p in [outline(), brow()] {
            let [x0, y0, x1, y1] = p.bounds();
            assert!(
                x0 > ex && y0 > ey && x1 < ex + ew && y1 < ey + eh,
                "{x0} {y0} {x1} {y1}"
            );
        }
    }

    /// Board v4.0's numbers, and the brow's end beside the screw as on the car.
    #[test]
    fn the_layout_is_the_boards() {
        let (a, r) = arch();
        assert!((r - 1494.22).abs() < 0.01 && (a[1] - 1194.22).abs() < 0.01);
        let body = outline();
        // Points on the outline: the arc's top, the dial lobe's left, the button lobe's left.
        for p in [
            [0.0, -300.0],
            [-692.0, 12.0],
            [-679.0, 192.0],
            [-470.0, 234.0],
            [0.0, 180.0],
        ] {
            assert!(body.distance(p[0], p[1]).abs() < 0.1, "{p:?}");
        }
        assert!(screen().distance(0.0, -266.0).abs() < 0.01);
        assert!((screen().distance(0.0, -160.0) - 106.0).abs() < 0.2);
        // The brow comes down past the screw's middle, and leaves the screw free.
        let (b, s) = (brow(), SCREWS[0]);
        assert!(b.distance(s[0] - 40.0, s[1] + 10.0) > 0.0);
        assert!(b.distance(s[0], s[1]) < -SINK_R);
        // Its claw ends on the body, clear of the dial's gap.
        assert!(b.bounds()[3] < s[1] + 20.0);
        for p in b.walk(2.0) {
            assert!((-p.at[0].abs() - DIAL[0]).hypot(p.at[1] - DIAL[1]) > GAP + 5.0, "{p:?}");
        }
    }

    /// Nothing of the openings, screws and lobes runs into its neighbour.
    #[test]
    fn the_openings_leave_metal_between_them() {
        let (body, glass, sight) = (outline(), window(), screen());
        for s in glass.walk(1.0) {
            let k = lip_share(s.at, [-s.inward[0], -s.inward[1]], WINDOW_LIP);
            let p = [
                s.at[0] - s.inward[0] * WINDOW_LIP * k,
                s.at[1] - s.inward[1] * WINDOW_LIP * k,
            ];
            assert!((p[0] - DIAL[0]).hypot(p[1] - DIAL[1]) > GAP, "{p:?}");
            assert!(body.distance(p[0], p[1]) > 10.0, "{p:?}");
            assert!(sight.distance(p[0], p[1]) < -SCREEN_LIP - 8.0, "{p:?}");
        }
        for p in SCREWS {
            assert!(body.distance(p[0], p[1]) > SINK_R + 3.0, "{p:?}");
            assert!((p[0] - DIAL[0]).hypot(p[1] - DIAL[1]) > GAP + SINK_R + 3.0, "{p:?}");
        }
        // Lead · Design R3 item 4: the button stands on its own lobe of the body.
        assert!((body.distance(BUTTON[0], BUTTON[1]) - BUTTON_LOBE).abs() < 0.1);
    }

    /// The porthole's plate leaves the first and last ticks and the zero free, and holds its screws.
    #[test]
    fn the_bolted_plate_stays_off_the_scale() {
        let b = bell();
        let polar = |r: f32, deg: f32| {
            let (s, c) = deg.to_radians().sin_cos();
            [r * s, -r * c]
        };
        for deg in [-135.0, 135.0] {
            for r in [146.0, 150.0, 154.0] {
                let p = polar(r, deg);
                assert!(b.distance(p[0], p[1]) < -5.0, "tick at {deg}, {r}");
            }
        }
        for s in [-1.0, 1.0] {
            assert!(b.distance(s * BELL_SCREW[0], BELL_SCREW[1]) > 5.4 + 2.0);
        }
        // At its foot, where the dial's wall cuts it, the plate is still 6 px wide.
        assert!(b.distance(0.0, PORT[1]) > PORT_R + 6.0);
        assert!(b.bounds()[3] < RING);
    }

    /// The collar's lip is the car's: one slim band, higher than the slopes on both its sides, and the
    /// collar's wall stands on the body's face, deeper than the deepest line, and hides the face's cut.
    #[test]
    fn the_collar_has_one_slim_lip() {
        let c = collar();
        let lip: Vec<&Rail> = c.iter().filter(|r| r.slot == 3).collect();
        assert!((lip[0].at - LIP[0]).abs() < 1e-4 && lip.len() == 12);
        assert!((4.0..5.5).contains(&(LIP[1] - LIP[0])));
        let top = c.iter().map(|r| r.z).fold(0.0, f32::max);
        let last = c[c.len() - 1];
        assert!(last.at > BORE + 0.5 && last.z < FACE - CUT_DEEP - CROWN);
        assert!(c[c.len() - 2].at == last.at && c[c.len() - 2].z > FACE);
        for w in c[..c.len() - 1].windows(2) {
            assert!(w[1].at > w[0].at - 1e-4, "{} after {}", w[1].at, w[0].at);
            assert!(
                (w[1].z - w[0].z).abs() < 1.3,
                "a step of {} at {}",
                w[1].z - w[0].z,
                w[1].at
            );
            if w[0].at < LIP[0] - 1.0 {
                assert!(w[1].z > w[0].z && w[1].z < top + 1e-4);
            }
            if w[0].at >= LIP[1] {
                assert!(w[1].z < w[0].z);
            }
        }
    }

    /// The bend leans a point by half the angle under which the driver's eye sees it, and moves no edge.
    #[test]
    fn every_piece_leans_to_the_drivers_eye() {
        let flat = vec![Cut::plain("bar", [0.0, 0.0], crossbar(), Finish::Rod)];
        let bent = seen(flat.clone());
        for (a, b) in flat[0].mesh.verts.iter().zip(&bent[0].mesh.verts) {
            assert_eq!(a[..2], b[..2]);
        }
        let drop = |x: f32| (x - EYE[0]).powi(2) / (4.0 * EYE[2]);
        let slope = (drop(601.0) - drop(599.0)) / 2.0;
        assert!((slope - 0.5 * 600.0 / EYE[2]).abs() < 1e-3, "{slope}");
    }

    /// The almond stands on the silver centre, clear of the hub, the step and the screws.
    #[test]
    fn the_shoulder_falls_off_to_the_outline_and_leaves_the_brow() {
        let body = outline();
        let [left, ..] = body.bounds();
        let flat = |name: &str| {
            let mesh = Mesh {
                verts: [-0.5, 0.0, SHOULDER[0] / 2.0, SHOULDER[0], 60.0]
                    .map(|d| [left + d, LOBE[1], FACE])
                    .to_vec(),
                ..Mesh::default()
            };
            Cut::plain(name, [0.0, 0.0], mesh, Finish::Milled)
        };
        let cuts = shouldered(vec![flat("face"), flat("brow"), flat("rpm_collar")], &body);
        let drops = |c: &Cut| c.mesh.verts.iter().map(|v| FACE - v[2]).collect::<Vec<_>>();
        let [wide, deep] = SHOULDER;
        for (got, want) in drops(&cuts[0]).into_iter().zip([deep, deep, deep / 4.0, 0.0, 0.0]) {
            assert!((got - want).abs() < 0.02, "{got} {want}");
        }
        assert!(cuts[1..].iter().all(|c| drops(c).iter().all(|&d| d == 0.0)));
        // Round a button it is slighter, so the button's turned face stays all but flat.
        let button = [0.0, BUTTON_R].map(|r| fall(&body, BUTTON[0] - r, BUTTON[1]));
        assert!(button[0] == 0.0 && button[1] < 1.0, "{button:?}");
        // Where it runs under a dial's collar, the collar's wall reaches lower than the face.
        let foot = |a: f32| fall(&body, DIAL[0] + COLLAR * a.cos(), DIAL[1] + COLLAR * a.sin());
        let most = (0..360).map(|a| foot((a as f32).to_radians())).fold(0.0, f32::max);
        assert!(most > 1.0 && most < 5.0, "{most} {wide}");
    }

    #[test]
    fn the_almond_lies_on_the_silver() {
        for v in almond().verts {
            let r = v[0].hypot(v[1] - 45.0);
            assert!(r > HUB + 5.0 && r < STEP - 5.0, "{v:?}");
        }
    }

    /// Every mesh is sound: indices in range, one material a face, no slot 1, no lost numbers.
    #[test]
    fn every_piece_is_a_sound_mesh() {
        let mut alone = screen_alone();
        alone.retain(|c| c.name.starts_with("screen_") && c.name != "screen_lip");
        assert_eq!(alone.len(), 2);
        let cuts: Vec<Cut> = [binnacle(&no_relief), alone, needle(), hub(), wheel(), bearing()].concat();
        assert!(cuts.len() > 50);
        for c in &cuts {
            let n = c.mesh.verts.len() as u32;
            assert!(n > 3, "{} is empty", c.name);
            assert_eq!(c.mesh.faces.len(), c.mesh.mats.len(), "{}", c.name);
            assert!(c.mesh.mats.iter().all(|&m| m != 1 && m < 4), "{}", c.name);
            assert!(c.mesh.faces.iter().flatten().all(|&i| i < n), "{}", c.name);
            assert!(c.mesh.verts.iter().flatten().all(|v| v.is_finite()), "{}", c.name);
        }
        let names: std::collections::BTreeSet<&str> = cuts.iter().map(|c| c.name.as_str()).collect();
        assert_eq!(names.len(), cuts.len());
    }

    /// Without the housing the screen's own edge fits its render's frame and stays clear of both dials.
    #[test]
    fn without_the_housing_the_screen_stands_clear_of_the_dials() {
        let [x, y, w, h] = SCREEN_ALONE;
        for c in screen_alone() {
            for v in &c.mesh.verts {
                let (px, py) = (c.at[0] + v[0], c.at[1] + v[1]);
                assert!(px > x + 1.0 && px < x + w - 1.0, "{} at {px}", c.name);
                assert!(py > y + 1.0 && py < y + h - 1.0, "{} at {py}", c.name);
                assert!(
                    (px.abs() + DIAL[0]).hypot(py - DIAL[1]) > COLLAR + 15.0,
                    "{} at {px} {py}",
                    c.name
                );
            }
        }
    }

    /// Without the housing each dial is the binnacle's own, piece by piece, and fits its render's frame.
    #[test]
    fn without_the_housing_each_dial_is_the_binnacles_own() {
        let whole = binnacle(&no_relief);
        for (side, tag) in [(-1.0, "rpm_"), (1.0, "speed_")] {
            let ([x, y], alone) = (dial_alone_at(side), dial_alone(side));
            let own: Vec<_> = whole.iter().filter(|c| c.name.starts_with(tag)).collect();
            assert_eq!(own.len(), alone.len(), "{tag}");
            for (a, b) in own.iter().zip(&alone) {
                assert_eq!((&a.name, a.at, &a.mesh.verts), (&b.name, b.at, &b.mesh.verts));
                let [x0, y0, x1, y1] = b.bounds();
                assert!(x0 > x + 4.0 && y0 > y + 4.0, "{}: {x0} {y0}", b.name);
                assert!(
                    x1 < x + DIAL_ALONE - 4.0 && y1 < y + DIAL_ALONE - 4.0,
                    "{}: {x1} {y1}",
                    b.name
                );
            }
        }
    }

    /// The face carries the lines, and is cut wherever something else stands.
    #[test]
    fn the_face_has_its_lines_and_its_openings() {
        let cuts = binnacle(&no_relief);
        let Some(f) = cuts.iter().find(|c| c.name == "face") else {
            unreachable!("no face");
        };
        let tops = &f.mesh.verts;
        assert!(tops.len() > 40_000, "{}", tops.len());
        for v in tops {
            let x = -v[0].abs();
            assert!(screen().distance(x, v[1]) < -SCREEN_LIP + 0.7, "{v:?}");
            assert!((x - DIAL[0]).hypot(v[1] - DIAL[1]) > BORE - 0.1, "{v:?}");
            assert!((x - BUTTON[0]).hypot(v[1] - BUTTON[1]) > BUTTON_R - 0.1, "{v:?}");
        }
        // The lines leave the words' pads free, and the pads fill just that room. (The lines' coarser
        // grid cuts a pad's rounded corner by up to 0.11 px.)
        for (k, name) in ["pad_lifter", "pad_soft"].iter().enumerate() {
            assert!(tops.iter().all(|v| pad(k, v[0], v[1]) < 0.15), "{name}");
            let Some(p) = cuts.iter().find(|c| c.name == *name) else {
                unreachable!("no {name}");
            };
            let [x0, y0, x1, y1] = p.bounds();
            assert!(x1 - x0 > 40.0 && y1 - y0 > 30.0, "{name}: {x0} {y0} {x1} {y1}");
            for v in &p.mesh.verts {
                assert!(pad(k, v[0], v[1]) > -PAD_UNDER - 0.05, "{name}: {v:?}");
            }
        }
        // A rib's middle is the highest, every line is cut to one depth, and each has its own width: no
        // line is lost and no rib is thinner than the lines beside it.
        let wide: Vec<f32> = (0..40).map(|k| 2.0 * cut(k)[0]).collect();
        for (k, w) in wide.iter().enumerate() {
            assert!(rib((k as f32 + 0.5) * PITCH).abs() < 1e-3, "rib {k}");
            let deep = -rib(k as f32 * PITCH);
            assert!((deep - CUT_DEEP - CROWN).abs() < 1e-3, "line {k}: {deep}");
            assert!(
                (0.89 * CUT..1.11 * CUT).contains(w) && *w < PITCH / 2.0,
                "line {k}: {w}"
            );
        }
        assert!(wide.windows(2).filter(|w| (w[0] - w[1]).abs() > 0.05).count() > 25);
        // Only the lines are dull, and they cover as much of the face as they are wide.
        let dull = f.mesh.mats.iter().filter(|&&m| m == 3).count();
        assert!(dull * 5 > f.mesh.mats.len(), "{dull} of {}", f.mesh.mats.len());
        assert_eq!(f.of, [Finish::Milled, Finish::Wall, Finish::Groove]);
    }

    /// The milling macro moves the ribs by its own small height and nothing else.
    #[test]
    fn the_milling_macro_only_moves_the_ribs() {
        let (flat, milled) = (binnacle(&no_relief), binnacle(&|_, _| 0.1));
        for (a, b) in flat.iter().zip(&milled) {
            if a.name == "face" || a.name.starts_with("pad_") {
                let up = a
                    .mesh
                    .verts
                    .iter()
                    .zip(&b.mesh.verts)
                    .map(|(p, q)| q[2] - p[2])
                    .fold(0.0_f32, f32::max);
                let lift = if a.name == "face" { 0.1 } else { 0.1 * PAD_GRAIN[1] };
                assert!((up - lift).abs() < 1e-3, "{}: {up}", a.name);
            } else {
                assert_eq!(a, b, "{}", a.name);
            }
        }
    }

    #[test]
    fn the_wheel_has_its_teeth_and_the_needle_its_length() {
        let far = |cuts: &[Cut]| {
            let verts = cuts.iter().flat_map(|c| &c.mesh.verts);
            verts.map(|v| v[0].hypot(v[1])).fold(0.0_f32, f32::max)
        };
        assert!((far(&wheel()) - WHEEL_R).abs() < 0.1, "{}", far(&wheel()));
        assert!((far(&bearing()) - BEARING_R).abs() < 0.01 && WHEEL_R < PORT_R - 4.0);
        // Four spokes, a quarter turn apart, and nothing between them (the car: C2, C3, D1).
        let cuts = wheel();
        let metal_at = |turn: f32, near: f32| {
            let (s, c) = (turn * FRAC_PI_2 + 0.435).sin_cos();
            let p = [17.0 * s, -17.0 * c];
            let mut verts = cuts.iter().flat_map(|c| &c.mesh.verts);
            verts.any(|v| (v[0] - p[0]).hypot(v[1] - p[1]) < near)
        };
        assert!((0..4u8).all(|k| metal_at(f32::from(k), 0.3) && !metal_at(f32::from(k) + 0.5, 6.0)));
        let b = needle().iter().map(Cut::bounds).fold([0.0_f32; 4], |a, c| {
            [a[0].min(c[0]), a[1].min(c[1]), a[2].max(c[2]), a[3].max(c[3])]
        });
        assert!((b[1] + NEEDLE_TIP).abs() < 0.02 && (b[3] - 54.5).abs() < 0.1, "{b:?}");
        assert!((b[0] + b[2]).abs() < 0.1);
        // The dial shows between the bars, and the baton lies on the metal at its foot.
        let parts = needle();
        let on = |k: usize, x: f32, y: f32| {
            let verts = &parts[k].mesh.verts;
            verts.iter().any(|v| (v[0] - x).hypot(v[1] - y) < 0.3)
        };
        assert!(!on(0, 0.0, -50.0) && on(0, 3.0, -50.0) && on(0, 0.0, -90.0));
        assert!(on(0, 0.0, -NEEDLE_LIT - 2.0) && on(1, 0.0, -NEEDLE_LIT - 2.0));
    }
}
