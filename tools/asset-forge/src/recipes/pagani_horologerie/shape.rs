//! The metal of the Pagani Utopia's binnacle, in local 4K px round the cockpit anchor (y down, z up).
//!
//! The layout is board v4.0's (`D:\FH6\dashes\pagani_horologerie\boards\v4.0\hw50.mjs`), measured on
//! daylight photos of real cars. Five forms the board leaves open come straight from the photos
//! (`references\SOURCES.md` names them): the brow's dropped ends beside the screws (A1, A4, D1), the
//! size of the body screws (A4, D1), the porthole's bolted plate (A2, C2, D2), the dials' pins at 9 and
//! 3 o'clock and the slotted hand with its white baton and looped counterweight (A2, A3, A8 and RM
//! Sotheby's close-up of a speedometer).
//!
//! Nothing here knows Blender: every piece is a mesh plus the names of its finishes ([`Finish`]), so
//! the shapes can be tested, and previewed on the CPU, on their own.
use crate::hero::geom::Mesh;
use crate::hero::sculpt::{cast, ease, grid, sweep, tangent, towards, turned, Lettering, Path, Piece, Rail, Stop};
use std::f32::consts::{FRAC_PI_2, PI, TAU};

/// The height of the machined face (the tops of its ribs). The dials' printed rings lie at 0.
pub const FACE: f32 = 14.0;
/// The left dial's centre; the right one is its mirror image.
pub const DIAL: [f32; 2] = [-459.0, 17.0];
/// The printed ring's outside, and the foot of the dial's rim.
pub const RING: f32 = 168.0;
/// The rim's polished lip runs from here to [`LIP`].
const WALL: f32 = 176.0;
/// The lip's outside (the dial's nominal size on the car: 376 px across).
const LIP: f32 = 188.0;
/// The collar's foot, and the black gap round it.
const COLLAR: f32 = 196.0;
const GAP: f32 = 199.4;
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
pub const PORT_R: f32 = 38.0;
/// The plate's top arc round the hole, the lean of its flared sides (degrees) and its foot along the
/// dial's wall.
const BELL_R: f32 = 55.5;
const BELL_LEAN: f32 = 22.0;
const BELL_FOOT: f32 = 167.0;
/// Its two screws (from the pivot, either side).
const BELL_SCREW: [f32; 2] = [59.0, 146.5];
/// The left button, the smooth land round its gap, and its lobe of the body.
pub const BUTTON: [f32; 2] = [-634.0, 192.0];
const BUTTON_R: f32 = 30.0;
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
/// Rays of the dials' turned parts (under 2 px apart at the collar).
const RAYS: usize = 720;
/// The machined lines: pitch, half a rib's width, the slope of its side, how far it is crowned and
/// how deep the line is cut.
pub const PITCH: f32 = 8.0;
const RIB: f32 = 3.1;
const RIB_SIDE: f32 = 0.35;
pub const CROWN: f32 = 0.8;
const CUT: f32 = 1.4;
/// The lips of the screen and of the warning-light windows.
const SCREEN_LIP: f32 = 11.0;
const WINDOW_LIP: f32 = 9.0;
/// The screen's half width, its top at the middle and at the corners, and its bottom.
const SCREEN: [f32; 4] = [221.0, -266.0, -246.0, 160.0];
/// The crossbar through the screen: its middle line and its radius.
const BAR: [f32; 2] = [-174.5, 5.5];
/// The brow's top edge: its height at the middle, its radius, how far it reaches past the screw's
/// middle, and the radii of the round it comes down in and of the claw that round closes in.
const BROW_TOP: f32 = -317.5;
const BROW_R: f32 = 2140.0;
const BROW_REACH: f32 = 53.0;
const BROW_SHOULDER: f32 = 50.0;
const BROW_CLAW: f32 = 5.0;

/// What a piece is made of.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Finish {
    /// The body's face: natural aluminium, milled in fine upright lines.
    Milled,
    /// Polished aluminium: edges, lips, bevels, the crossbar.
    Polished,
    /// The ledge inside an opening.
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
    /// The hub's face, spun steel.
    Steel,
    /// The porthole's bolted plate, bead-blasted.
    Blasted,
    /// The gear train.
    Train,
    /// The gilt cock under the wheel.
    Gilt,
    /// The brow's carbon.
    Carbon,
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
    /// Its turn (degrees clockwise on screen); the mesh is drawn turned back by as much.
    pub turn: f32,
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
            turn: 0.0,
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
            let p = unturned([v[0], v[1]], -self.turn);
            let (x, y) = (p[0] + self.at[0], p[1] + self.at[1]);
            [b[0].min(x), b[1].min(y), b[2].max(x), b[3].max(y)]
        })
    }
}

/// `p` turned `deg` degrees counter-clockwise on screen round the origin: where a point has to sit on
/// a part that is turned `deg` clockwise to land at `p`.
#[must_use]
pub fn unturned(p: [f32; 2], deg: f32) -> [f32; 2] {
    let (s, c) = deg.to_radians().sin_cos();
    [p[0] * c + p[1] * s, -p[0] * s + p[1] * c]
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

/// The lip round an opening, read from the face to the hole: a rolled polished shoulder, a dark
/// ledge 6 px down, a bright land, and the wall. `share` narrows it.
fn opening(path: &Path, w: f32, share: impl Fn(&Stop) -> f32) -> Mesh {
    const N: usize = 10;
    let at = |t: f32| -w * (1.0 - t);
    let mut r = vec![Rail::sharp(at(0.0), FACE - 3.5, 2), Rail::sharp(at(0.0), FACE, 0)];
    r.extend((1..N).map(|k| {
        let (s, c) = (FRAC_PI_2 * k as f32 / N as f32).sin_cos();
        Rail::soft(at(0.52 * s), FACE - 6.0 * (1.0 - c), 0)
    }));
    r.extend([
        Rail::sharp(at(0.52), FACE - 6.0, 3),
        Rail::sharp(at(0.76), FACE - 6.0, 0),
        Rail::soft(at(0.80), FACE - 5.2, 0),
        Rail::sharp(at(0.85), FACE - 4.4, 0),
        Rail::sharp(at(0.92), FACE - 4.4, 0),
        Rail::soft(at(0.97), FACE - 5.4, 0),
        Rail::sharp(at(1.0), FACE - 7.4, 2),
        Rail::soft(at(1.0), -7.0, 2),
    ]);
    sweep(&path.walk(1.0), &r, |s| [share(s), 0.0])
}

/// The height of the upright lines over their rib's top, at `x`, for ribs crowned by `crown`.
fn rib(x: f32, crown: f32) -> f32 {
    let d = ((x / PITCH).rem_euclid(1.0) - 0.5).abs() * PITCH;
    if d <= RIB {
        -crown * (d / RIB).powi(2)
    } else {
        -crown - CUT * ((d - RIB) / RIB_SIDE).min(1.0)
    }
}

/// How far a point lies inside a smooth pad, the strip along the collar that the lines leave free for
/// a word (A5): positive on the pad, its outer corners rounded.
fn pad(word: usize, x: f32, y: f32) -> f32 {
    const CORNER: f32 = 3.0;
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
/// pads. `relief` is the milling macro's own height. The meshes are drawn a quarter turn back, so a
/// part turned by 90 degrees has the brushed finish's grain upright.
fn face(relief: &dyn Fn(f32, f32) -> f32, crown: f32) -> [Mesh; 3] {
    // Grid lines run along every edge of every rib.
    const ACROSS: [f32; 9] = [
        -RIB - RIB_SIDE,
        -RIB,
        -RIB + 0.25,
        -RIB * 0.5,
        0.0,
        RIB * 0.5,
        RIB - 0.25,
        RIB,
        RIB + RIB_SIDE,
    ];
    let (body, sight, glass) = (outline(), screen(), window());
    let [x0, y0, x1, y1] = body.bounds();
    let (first, last) = ((x0 / PITCH).floor() as i32, (x1 / PITCH).ceil() as i32);
    let xs: Vec<f32> = (first..last)
        .flat_map(|k| ACROSS.map(|d| (k as f32 + 0.5) * PITCH + d))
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
        let gap = far(DIAL, GAP);
        if window + gap < 2.0 {
            // Between the window's lip and the dial's gap no metal is left.
            return -1.0;
        }
        (body.distance(x, y) - 7.6)
            .min(-sight.distance(x, y) - SCREEN_LIP + 0.5)
            .min(window)
            .min(gap)
            .min(far(BUTTON, BUTTON_LAND - 0.4))
            .min(far(SCREWS[0], SINK_R - 0.4))
            .min(far(SCREWS[1], SINK_R - 0.4))
    };
    let lines = cast(
        &xs,
        &grid(y0, y1, 2.0),
        FACE - 5.5,
        |x, y| field(x, y).min(-pad(0, x, y)).min(-pad(1, x, y)),
        |x, y| FACE + rib(x, crown) + relief(x, y),
        |_, _| 0,
    );
    let smooth = |k: usize| {
        let (_, side, mid, half) = WORDS[k];
        let ends = [mid - half, mid + half].map(f32::to_radians);
        let across = |f: fn(f32) -> f32, c: f32, sign: f32| {
            let at = ends.map(|a| [GAP, PAD_R + 1.0].map(|r| c + sign * r * f(a)));
            let all = at.concat();
            let (a, b) = all.iter().fold((f32::MAX, f32::MIN), |(a, b), &v| (a.min(v), b.max(v)));
            grid(a - 1.0, b + 1.0, 0.5)
        };
        cast(
            &across(f32::sin, side * -DIAL[0], 1.0),
            &across(f32::cos, DIAL[1], -1.0),
            FACE - 5.5,
            |x, y| field(x, y).min(pad(k, x, y)),
            |x, y| FACE + relief(x, y),
            |_, _| 0,
        )
    };
    [lines, smooth(0), smooth(1)].map(|mut m| {
        for v in &mut m.verts {
            let q = unturned([v[0], v[1]], 90.0);
            (v[0], v[1]) = (q[0], q[1]);
        }
        m
    })
}

/// A flat patch of a path's inside at height `z`, `inset` px in from it.
fn patch(path: &Path, inset: f32, z: f32) -> Mesh {
    let [x0, y0, x1, y1] = path.bounds();
    cast(
        &grid(x0 - 1.0, x1 + 1.0, 4.0),
        &grid(y0 - 1.0, y1 + 1.0, 4.0),
        z - 0.5,
        |x, y| path.distance(x, y) - inset,
        |_, _| z,
        |_, _| 0,
    )
}

/// A flat disc at height `z`.
fn disc(r: f32, z: f32) -> Mesh {
    turned(&[Rail::soft(0.0, z, 0), Rail::soft(r, z, 0)], None, 128)
}

/// The brow: its rolled edge, and its inside, a raised rim along the top and round the dropped ends
/// with a hollow that slopes down to the lower edge.
fn carbon() -> [Mesh; 2] {
    const ROLL: f32 = 3.0;
    let whole = brow();
    let (rim, lower) = brow_edges(&whole);
    let top = |x: f32, y: f32| {
        let (o, l) = (rim.distance(x, y).abs(), lower.distance(x, y).abs());
        let crest = (5.0 - o).max(0.0);
        FACE + 2.0 + 3.0 * l / (o + l).max(1e-3) + 6.0 * (1.0 - ease(5.5, 10.5, o)) - 0.12 * crest * crest
    };
    let edge = sweep(&whole.walk(1.0), &rolled(-14.0, 0.0, ROLL, 4.0), |s| {
        let p = [s.at[0] + s.inward[0] * ROLL, s.at[1] + s.inward[1] * ROLL];
        [1.0, top(p[0], p[1])]
    });
    let [x0, y0, x1, y1] = whole.bounds();
    let inside = cast(
        &grid(x0, x1, 1.0),
        &grid(y0, y1, 0.5),
        FACE - 6.0,
        |x, y| whole.distance(x, y) - ROLL + 0.1,
        top,
        |_, _| 0,
    );
    [edge, inside]
}

/// The crossbar: half a rod, its ends let into the screen's lip.
fn crossbar() -> Mesh {
    const N: usize = 28;
    let ([y, r], end) = (BAR, SCREEN[0] + 5.5);
    let mut m = Mesh {
        smooth: true,
        ..Mesh::default()
    };
    for k in 0..=N {
        let (s, c) = (PI * (k as f32 / N as f32)).sin_cos();
        for x in [-end, end] {
            m.verts.push([x, y - r * c, FACE - 6.0 + r * s]);
        }
    }
    for k in 0..N as u32 {
        m.faces.push(vec![2 * k, 2 * k + 1, 2 * k + 3, 2 * k + 2]);
        m.mats.push(0);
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

/// A driver's slot `w` px wide, turned `deg`.
fn slot(w: f32, deg: f32) -> impl Fn(f32, f32) -> f32 {
    move |x, y| unturned([x, y], deg)[1].abs() - w * 0.5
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
        out.push(Cut::new(&format!("{tag}_{name}"), at, mesh, of));
    };
    // The ring, the ticks' ring a step higher, and the black gap round the centre.
    let bore = Some((PORT, PORT_R + 3.0));
    let ring = [
        Rail::sharp(CENTRE - 2.0, -1.5, 2),
        Rail::sharp(CENTRE + 4.2, -1.5, 2),
        Rail::sharp(CENTRE + 4.8, 0.0, 0),
        Rail::sharp(TICKS, 0.0, 3),
        Rail::sharp(TICKS + 1.0, 1.2, 3),
        Rail::soft(RING + 0.6, 1.2, 3),
    ];
    add("ring", at, turned(&ring, bore, RAYS), [Print, Black, Ticks]);
    // The rim: a satin slope up from the ring, a fine chamfer and line, and the polished lip.
    const N: usize = 24;
    let mut rim = vec![
        Rail::soft(RING - 0.4, 0.6, 3),
        Rail::soft(169.6, 5.2, 3),
        Rail::soft(172.6, 13.2, 3),
        Rail::sharp(WALL, 21.5, 0),
        Rail::sharp(WALL + 1.2, 23.2, 2),
        Rail::sharp(WALL + 1.8, 22.4, 0),
    ];
    let (mid, half) = ((WALL + 1.8 + LIP) * 0.5, (LIP - WALL - 1.8) * 0.5);
    rim.extend((1..=N).map(|k| {
        let (s, c) = (PI * k as f32 / N as f32).sin_cos();
        Rail::soft(mid - half * c, 21.5 + 4.5 * s, 0)
    }));
    add("rim", at, turned(&rim, None, RAYS), [Polished, Wall, Bevel]);
    // The collar falls away to the black gap.
    let mut collar: Vec<Rail> = (0..=12)
        .map(|k| {
            let (s, c) = (FRAC_PI_2 * k as f32 / 12.0).sin_cos();
            Rail::soft(LIP + 0.3 + (COLLAR - LIP - 0.3) * s, 10.5 + 10.5 * c, 0)
        })
        .collect();
    collar.extend([Rail::sharp(COLLAR, 8.8, 2), Rail::soft(GAP + 0.6, 8.8, 2)]);
    add("collar", at, turned(&collar, None, RAYS), [Collar, Black, Black]);
    // The centre: a spun face, the turned step, an outer land and a polished bevel.
    let centre = [
        Rail::soft(0.0, 10.4, 0),
        Rail::sharp(STEP - 0.6, 10.4, 2),
        Rail::sharp(STEP - 0.6, 9.2, 2),
        Rail::sharp(STEP + 0.6, 9.2, 2),
        Rail::sharp(STEP + 0.6, 10.9, 0),
        Rail::sharp(CENTRE - 6.5, 10.9, 3),
        Rail::sharp(CENTRE - 0.8, 7.0, 2),
        Rail::soft(CENTRE - 0.8, -1.5, 2),
    ];
    add("centre", at, turned(&centre, bore, RAYS), [Silver, Wall, Polished]);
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
    // The porthole: a dark floor under a plate bolted to the dial, with a polished hole.
    const TOP: f32 = 18.0;
    let hole = [at[0] + PORT[0], at[1] + PORT[1]];
    add("port_floor", hole, disc(PORT_R + 3.0, 2.0), [Wall, Wall, Wall]);
    let plate = bell();
    let foot = sweep(&plate.walk(0.8), &rolled(1.4, TOP, 3.0, 3.2), |_| [1.0, 0.0]);
    add("port_edge", at, foot, [Blasted, Wall, Wall]);
    let [x0, y0, x1, y1] = plate.bounds();
    let flat = cast(
        &grid(x0, x1, 0.8),
        &grid(y0, y1, 0.8),
        TOP - 1.5,
        |x, y| (plate.distance(x, y) - 2.9).min((x - PORT[0]).hypot(y - PORT[1]) - PORT_R - 2.5),
        |_, _| TOP,
        |_, _| 0,
    );
    add("port_plate", at, flat, [Blasted, Wall, Wall]);
    let mut lip = vec![Rail::sharp(PORT_R, 2.0, 2)];
    lip.extend((0..=8).map(|k| {
        let (s, c) = (FRAC_PI_2 * k as f32 / 8.0).sin_cos();
        Rail::soft(PORT_R + 2.6 * (1.0 - c), TOP - 2.4 + 2.5 * s, 0)
    }));
    add("port_lip", hole, turned(&lip, None, 256), [Polished, Wall, Wall]);
    for s in [-1.0, 1.0] {
        let p = [at[0] + s * BELL_SCREW[0], at[1] + BELL_SCREW[1]];
        let name = if s < 0.0 { "l" } else { "r" };
        add(
            &format!("port_sink_{name}"),
            p,
            disc(5.4, TOP + 0.05),
            [Black, Black, Black],
        );
        let head = lifted(screw(4.6, 1.8, socket(1.8)), TOP);
        add(&format!("port_screw_{name}"), p, head, [Polished, Black, Black]);
    }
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
/// the machined face, `crown` how far its ribs are crowned ([`CROWN`]).
#[must_use]
pub fn binnacle(relief: &dyn Fn(f32, f32) -> f32, crown: f32) -> Vec<Cut> {
    use Finish::*;
    let o = [0.0, 0.0];
    let (body, sight, glass) = (outline(), screen(), window());
    let mut cuts = vec![
        Cut::plain("floor", o, patch(&body, 3.0, -7.5), Black),
        Cut::plain("edge", o, edge(&body), Polished),
        Cut::new(
            "screen_lip",
            o,
            opening(&sight, SCREEN_LIP, |_| 1.0),
            [Polished, Wall, Ledge],
        ),
        Cut::plain("crossbar", o, crossbar(), Polished),
    ];
    let lip = opening(&glass, WINDOW_LIP, |s| {
        lip_share(s.at, [-s.inward[0], -s.inward[1]], WINDOW_LIP)
    });
    let pane = patch(&glass, -0.3, FACE - 8.5);
    let machined = face(relief, crown).into_iter().zip(["face", "pad_lifter", "pad_soft"]);
    cuts.extend(machined.map(|(m, name)| Cut {
        turn: 90.0,
        ..Cut::plain(name, o, m, Milled)
    }));
    cuts.extend([
        Cut::new("window_lip_l", o, lip.clone(), [Polished, Wall, Ledge]),
        Cut::new("window_lip_r", o, mirrored(lip), [Polished, Wall, Ledge]),
        Cut::plain("window_l", o, pane.clone(), Glass),
        Cut::plain("window_r", o, mirrored(pane), Glass),
    ]);
    // The buttons: a spun disc inside a fine dark ring and a polished bevel, in a black gap.
    let button = [
        Rail::soft(0.0, FACE + 3.0, 0),
        Rail::sharp(19.8, FACE + 3.0, 2),
        Rail::sharp(19.8, FACE + 1.8, 2),
        Rail::sharp(21.0, FACE + 1.8, 2),
        Rail::sharp(21.0, FACE + 3.0, 0),
        Rail::sharp(23.4, FACE + 3.0, 3),
        Rail::sharp(26.6, FACE, 2),
        Rail::soft(26.6, FACE - 5.0, 2),
    ];
    let land = [
        Rail::sharp(BUTTON_R, FACE - 5.0, 2),
        Rail::sharp(BUTTON_R, FACE - 0.6, 0),
        Rail::soft(BUTTON_R + 0.3, FACE + 0.1, 0),
        Rail::soft(BUTTON_R + 0.9, FACE + 0.4, 0),
        Rail::soft(BUTTON_LAND - 0.9, FACE + 0.4, 0),
        Rail::soft(BUTTON_LAND - 0.3, FACE + 0.1, 0),
        Rail::soft(BUTTON_LAND, FACE - 0.9, 0),
    ];
    for side in [-1.0_f32, 1.0] {
        let name = if side < 0.0 { "l" } else { "r" };
        let at = [side * -BUTTON[0], BUTTON[1]];
        cuts.push(Cut::plain(
            &format!("button_land_{name}"),
            at,
            turned(&land, None, 256),
            Polished,
        ));
        cuts.push(Cut::plain(
            &format!("button_gap_{name}"),
            at,
            disc(BUTTON_R + 0.6, FACE - 4.6),
            Black,
        ));
        cuts.push(Cut::new(
            &format!("button_{name}"),
            at,
            turned(&button, None, 256),
            [Silver, Wall, Polished],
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
    let [edge, inside] = carbon();
    cuts.push(Cut::plain("brow_edge", o, edge, Carbon));
    cuts.push(Cut::plain("brow", o, inside, Carbon));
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
    const BATON: f32 = 3.5;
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
        |x, y| 2.9 - 1.1 * (1.0 - (baton(x, y) / 1.1).clamp(0.0, 1.0)).powi(2),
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

/// The needle's hub: a spun steel cap with a polished bevel.
#[must_use]
pub fn hub() -> Vec<Cut> {
    let cap = [
        Rail::soft(0.0, 5.6, 0),
        Rail::soft(12.0, 5.5, 0),
        Rail::sharp(HUB - 4.4, 5.1, 3),
        Rail::sharp(HUB - 0.4, 2.0, 2),
        Rail::soft(HUB - 0.4, 0.0, 2),
    ];
    vec![Cut::new(
        "hub",
        [0.0, 0.0],
        turned(&cap, None, 256),
        [Finish::Steel, Finish::Wall, Finish::Polished],
    )]
}

/// The wheel's teeth, and its tip.
pub const TEETH: usize = 30;
pub const WHEEL_R: f32 = 35.0;

/// The porthole's open wheel (C2): thirty slim teeth, a thin rim, and five spokes that flare into
/// the rim and the hub.
#[must_use]
pub fn wheel() -> Vec<Cut> {
    const ROOT: f32 = 30.2;
    const RIM: f32 = 27.4;
    const HUB_R: f32 = 7.0;
    const SPOKES: f32 = 5.0;
    let field = |x: f32, y: f32| {
        let (r, a) = (x.hypot(y), x.atan2(-y));
        // The tooth's flank: 0 at the gap's middle, 1 at the tooth's.
        let t = 1.0 - 2.0 * ((a / TAU * TEETH as f32).rem_euclid(1.0) - 0.5).abs();
        let teeth = ROOT + (WHEEL_R - ROOT) * ((t - 0.42) / 0.26).clamp(0.0, 1.0) - r;
        let sector = TAU / SPOKES;
        let off = (a + 0.2).rem_euclid(sector) - sector * 0.5;
        let half = 1.05 + 2.4 * ((HUB_R - r) / 3.4).exp() + 1.8 * ((r - RIM) / 1.7).exp();
        let spoke = if off.cos() > 0.0 {
            (half - (r * off.sin()).abs()).min(RIM + 1.0 - r)
        } else {
            -1.0
        };
        teeth.min(r - RIM).max(spoke).max(HUB_R - r)
    };
    let g = grid(-WHEEL_R - 0.6, WHEEL_R + 0.6, 0.3);
    let m = cast(
        &g,
        &g,
        0.0,
        field,
        |x, y| 2.2 - 0.9 * (1.0 - (field(x, y) / 0.8).clamp(0.0, 1.0)).powi(2),
        |_, _| 0,
    );
    vec![Cut::plain("wheel", [0.0, 0.0], m, Finish::Train)]
}

/// What stands over the wheel (C2, D2): its polished bearing on a dark seat, the next wheel's beside
/// it, and a gilt cock that reaches in from below.
#[must_use]
pub fn bearing() -> Vec<Cut> {
    use Finish::*;
    let o = [0.0, 0.0];
    let next = [16.3, -1.5];
    let seat = |r: f32| {
        turned(
            &[
                Rail::soft(0.0, 4.0, 0),
                Rail::sharp(r - 0.8, 4.0, 0),
                Rail::sharp(r, 3.2, 2),
                Rail::soft(r, 0.5, 2),
            ],
            None,
            96,
        )
    };
    const N: usize = 10;
    let cap: Vec<Rail> = (0..=N)
        .map(|k| {
            let (s, c) = (FRAC_PI_2 * k as f32 / N as f32).sin_cos();
            Rail::soft(5.6 * s, 4.0 + 3.6 * c, 0)
        })
        .collect();
    // The cock is cut round by the hole it stands in.
    let finger = Path::rounded(&[
        ([-7.5, 20.0], 5.5),
        ([6.0, 20.0], 5.5),
        ([8.0, 42.0], 1.0),
        ([-9.5, 42.0], 1.0),
    ]);
    let field = |x: f32, y: f32| finger.distance(x, y).min(PORT_R - 0.4 - x.hypot(y));
    let cock = cast(
        &grid(-10.0, 9.0, 0.3),
        &grid(19.0, 38.0, 0.3),
        0.5,
        field,
        |x, y| 4.6 - 1.4 * (1.0 - (field(x, y) / 1.6).clamp(0.0, 1.0)).powi(2),
        |_, _| 0,
    );
    vec![
        Cut::plain("cock", o, cock, Gilt),
        Cut::plain("seat", o, seat(10.4), Blasted),
        Cut::plain("cap", o, turned(&cap, None, 96), Polished),
        Cut::plain("next_seat", next, seat(7.4), Blasted),
        Cut::new(
            "next_cap",
            next,
            lifted(screw(6.2, 2.4, slot(1.4, 35.0)), 4.6),
            [Polished, Black, Black],
        ),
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

    /// Every mesh is sound: indices in range, one material a face, no slot 1, no lost numbers.
    #[test]
    fn every_piece_is_a_sound_mesh() {
        let cuts: Vec<Cut> = [binnacle(&no_relief, CROWN), needle(), hub(), wheel(), bearing()].concat();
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

    /// The face carries the lines, and is cut wherever something else stands.
    #[test]
    fn the_face_has_its_lines_and_its_openings() {
        let cuts = binnacle(&no_relief, CROWN);
        let Some(f) = cuts.iter().find(|c| c.name == "face") else {
            unreachable!("no face");
        };
        let tops: Vec<[f32; 3]> = f
            .mesh
            .verts
            .iter()
            .map(|v| {
                let p = unturned([v[0], v[1]], -90.0);
                [p[0], p[1], v[2]]
            })
            .collect();
        assert!(tops.len() > 40_000, "{}", tops.len());
        for v in &tops {
            let x = -v[0].abs();
            assert!(screen().distance(x, v[1]) < -SCREEN_LIP + 0.7, "{v:?}");
            assert!((x - DIAL[0]).hypot(v[1] - DIAL[1]) > GAP - 0.1, "{v:?}");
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
                let q = unturned([v[0], v[1]], -90.0);
                assert!(pad(k, q[0], q[1]) > -0.05, "{name}: {q:?}");
            }
        }
        assert!(rib(4.0, CROWN).abs() < 1e-6 && (rib(0.0, CROWN) + CROWN + CUT).abs() < 1e-6);
        assert!((rib(12.0, CROWN) - rib(4.0, CROWN)).abs() < 1e-6);
    }

    /// The milling macro moves the ribs by its own small height and nothing else.
    #[test]
    fn the_milling_macro_only_moves_the_ribs() {
        let (flat, milled) = (binnacle(&no_relief, CROWN), binnacle(&|_, _| 0.1, CROWN));
        for (a, b) in flat.iter().zip(&milled) {
            if a.name == "face" || a.name.starts_with("pad_") {
                let up = a
                    .mesh
                    .verts
                    .iter()
                    .zip(&b.mesh.verts)
                    .map(|(p, q)| q[2] - p[2])
                    .fold(0.0_f32, f32::max);
                assert!((up - 0.1).abs() < 1e-3);
            } else {
                assert_eq!(a, b, "{}", a.name);
            }
        }
    }

    #[test]
    fn the_wheel_has_its_teeth_and_the_needle_its_length() {
        let w = &wheel()[0].mesh;
        let far = w.verts.iter().map(|v| v[0].hypot(v[1])).fold(0.0_f32, f32::max);
        assert!((far - WHEEL_R).abs() < 0.1, "{far}");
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
