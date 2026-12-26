//! RattrapanteSector's bespoke assets (`assets/clusters/rattrapante_sector/`, ledger
//! `assets/clusters/rattrapante_sector/ASSETS.md`), set `rattrapante_sector`, plate v3: the
//! geometry of board v4 (2026-12-22; board, look tests and references in
//! `D:\FH6\dashes\rattrapante_sector\`), built as real watch hardware in the light of TJX's film.
//!
//! The dash is a split-seconds chronograph sector: the hands turn round a pivot hidden 640 px
//! under the cockpit anchor (644 in the hood) over a ±55 degree fan; 12 o'clock is the live shift
//! point and +20 degrees the limiter.
//!
//! - **ComfyUI ([`ply`]):** thin-ply carbon, the dash's bespoke texture, of which the movement's
//!   main plate is milled. The chapter track stays a plain satin flange, so that nothing lies
//!   behind its print (Lead · Design, 2026-12-22; Richard Mille's RM 50-03 has it so).
//! - **Blender, one plate per view:** everything that stands still: the turned black dial, on it the
//!   stepped titanium rail, the chapter track with its oxblood sector, the limiter's steel stop, the
//!   double baton at 12 o'clock and the shift counter; in the cockpit also the case's rim and, in the
//!   dial's machined opening 11 px down, the carbon plate and the split-seconds wheel's ring, which
//!   looks the same however far it has turned.
//! - **Blender, sprites out of the same scene ([`scene`]):** what moves or lies over something that
//!   moves: the hands, one applied baton (the dash sets one per 1,000 rpm of the car's own scale), the
//!   gear lens's setting and what its sapphire reflects, and in the cockpit the wheel's teeth and pins,
//!   both clamp arms with their blade springs, the column wheel with its screw and the bridge. What
//!   stands round each of them is there but not seen, so it is shaded and mirrored as in the car.
//!
//! A part that stands still is rendered for the key light at rest (−135 degrees) and at the ends
//! of the virtual light's swing (−160, −110). A part that turns is rendered for five keys 30
//! degrees apart in its own frame, and the dash cross-fades the two nearest to where the light is
//! for its present turn. Hand, baton, lens and wheel frames are relative to the pivot, the column
//! wheel's to its centre, the others to the anchor; `clusters/rattrapante_sector/geom.rs` holds
//! the same frames.
//!
//! The light is the film's ([`Rig::film`], skill `film-grade-hardware`) with two lamps of the dash's own
//! ([`light`]): real metal colours, exposed low ([`Exposure`]), so dark bodies with gleaming edges, and
//! nothing lifted afterwards. Only the glints roll off, under the caps of a dash that stays on the OLED.
//!
//! The lights are the dash's own draws, but what they do to the hardware is rendered: the track,
//! the inlay, the lume and the sapphire's bevel burn as lamps in a dark studio, and the light they
//! throw on the metal round them ships as grey pictures ([`Spill`]) that the dash tints.
//!
//! Not here: the printed railway, the rpm ticks and numerals (scaled to the car), every light
//! (build-up, shift, limiter, coach marks, inlay), the gear, the speed and the shot group: all are
//! the dash's own draws. A part that moves brings the soft picture of its shadow, which the dash
//! throws.
//!
//! `cargo run --release -p asset-forge -- --masters rattrapante_sector build --set rattrapante_sector`
//! (local card, under the local GPU lock). The cluster draws its vector hardware when the files
//! are missing.
mod metals;
mod parts;
mod ply;
mod scene;
mod shape;

use crate::ctx::Ctx;
use crate::error::{io_err, tool_err, Result};
use crate::hero::frame::{self, Frame};
use crate::hero::part::Part;
use crate::hero::rig::{Light, Rig};
use crate::hero::{Passes, Scene};
use crate::img::{self, Img};
use parts::{case, mech, Side, LIMIT};
use ply::PlyMap;
use scene::Piece;
use std::fmt::Write as _;

/// Output folder (repo-relative).
const DIR: &str = "assets/clusters/rattrapante_sector";
/// Cycles samples.
const SAMPLES: u32 = 256;
/// Masters render at 2 px per 4K px (A8) and are box-filtered to the 1:1 runtime files.
const MASTER: usize = 2;
/// The key's azimuths for a part that stands still, and for one that turns (in its own frame).
const STILL: [f32; 3] = [-135.0, -160.0, -110.0];
const TURNING: [f32; 5] = [-60.0, -90.0, -120.0, -150.0, -180.0];
/// A picture of lamps needs no key.
const DARK: [f32; 1] = [-135.0];
/// The exposure of a picture of lamps, in stops, and how strong they burn: just under white in a master.
const STOPS: f32 = -3.0;
const LAMP: f32 = 7.0;
/// Where the lights and the driver's eye aim, relative to the anchor (px), and how far away the eye is.
const AIM: [f32; 2] = [0.0, -40.0];
const EYE: f32 = 1300.0;
/// Where the box over the scene stands with the key at rest: its azimuth and how high (degrees).
const SKY: [f32; 2] = [-68.0, 81.0];

/// How a lit picture is exposed (stops), where its highlights start to roll off, and what they never reach
/// (linear luminance).
#[derive(Clone, Copy)]
struct Exposure {
    stops: f32,
    knee: f32,
    cap: f32,
    /// What no more than a twentieth of the picture may be brighter than.
    broad: f32,
    /// How many stops darker than this its master is rendered: a polished edge that mirrors a lamp is far
    /// brighter than the white of a file, and would lose the colour of its metal there.
    room: f32,
    /// The colour of that metal.
    tint: [f32; 3],
}
impl Exposure {
    const fn new(stops: f32, knee: f32, cap: f32) -> Self {
        Self {
            stops,
            knee,
            cap,
            broad: 1.0,
            room: 0.0,
            tint: [1.0; 3],
        }
    }
    const fn broad(mut self, level: f32) -> Self {
        self.broad = level;
        self
    }
    const fn room(mut self, stops: f32, tint: [f32; 3]) -> Self {
        self.room = stops;
        self.tint = tint;
        self
    }

    /// The light of a master's pixel as the picture shows it, its highlight rolled off as
    /// [`img::cap_highlights`] does.
    fn of_master(&self, px: [f32; 3]) -> [f32; 3] {
        /// Where a channel has reached the white of the file.
        const FULL: f32 = 0.985;
        let mut lin = px.map(img::srgb_decode);
        if lin.iter().any(|&v| v >= FULL) {
            // The channels that have not tell how strong the lamp is, and the metal gives the others.
            let lamp = (0..3).map(|c| lin[c] / self.tint[c]).fold(0.0_f32, f32::max);
            lin = self.tint.map(|t| t * lamp);
        }
        let lin = lin.map(|v| v * self.room.exp2());
        let y = 0.2126 * lin[0] + 0.7152 * lin[1] + 0.0722 * lin[2];
        if y <= self.knee {
            return lin;
        }
        let span = self.cap - self.knee;
        let rolled = self.knee + span * (1.0 - (-(y - self.knee) / span).exp());
        lin.map(|v| v * rolled / y)
    }
}
/// Rolls `im` off further where more than a twentieth of it is brighter than `broad`, so that this share
/// lies under it.
fn hold_broad(im: &mut Img, knee: f32, broad: f32) {
    let mut lit: Vec<f32> = im
        .data
        .chunks_exact(im.c)
        .filter(|p| p.get(3).is_none_or(|&a| a > 0.5))
        .map(|p| img::luma(p[0], p[1], p[2]))
        .collect();
    lit.sort_by(f32::total_cmp);
    let Some(&high) = lit.get(lit.len() * 19 / 20) else {
        return;
    };
    if high <= broad {
        return;
    }
    let (mut low, mut top) = (knee + 1e-3, 1.0_f32);
    for _ in 0..40 {
        let cap = 0.5 * (low + top);
        let span = cap - knee;
        if knee + span * (1.0 - (-(high - knee) / span).exp()) > broad {
            top = cap;
        } else {
            low = cap;
        }
    }
    img::cap_highlights(im, knee, low);
}
/// Metal as dark as the film's: at this size its brushed faces stand between 0.02 and 0.055 in both.
const METAL: Exposure = Exposure::new(-3.5, 0.12, 0.34).broad(BROAD);
/// The house level for what stands still.
const BROAD: f32 = 0.195;
/// The same for the batons and the gear's frame, whose long facets mirror the lamp itself at times.
const BATON: Exposure = METAL.room(2.5, metals::ROSE);
const FRAME: Exposure = METAL.room(3.5, [1.0; 3]);
/// The hands are what is read, so each stands in the exposure in which a glance finds it. They roll off late,
/// so that their light side stays twice as bright as their dark one.
const GOLD: Exposure = Exposure::new(-1.9, 0.42, 0.50).room(5.0, metals::HAND_GOLD_EDGE);
const BLUE: Exposure = Exposure::new(-0.4, 0.42, 0.50).room(4.5, metals::BLUED);
/// What the sapphire reflects lies over the gear, so it stays faint.
const GLASS: Exposure = Exposure::new(-5.5, 0.03, 0.07);

/// One view's geometry, in 4K px: board v4's, with 10 px of air between baton, numeral, lens and gear.
#[derive(Debug, Clone, Copy)]
struct View {
    /// File-name tag.
    tag: &'static str,
    /// The anchor's frame.
    anchor: &'static frame::Anchor,
    /// The pivot's distance under the anchor.
    piv: f32,
    /// The rail's outer radius and width.
    rail: [f32; 2],
    /// The chapter track: inner and outer radius.
    track: [f32; 2],
    /// Applied batons: inner and outer radius, width.
    baton: [f32; 3],
    /// The 12 o'clock double baton: bar width and the gap between the bars.
    double: [f32; 2],
    /// The sapphire gear lens: inner and outer radius, half angle (degrees).
    lens: [f32; 3],
    /// The hand's tip radius, and its root's (under the envelope).
    tip: f32,
    root: f32,
    /// The shift counter's centre, relative to the anchor.
    count: [f32; 2],
    /// The cockpit shows the movement.
    mech: bool,
}

/// Cockpit `[3]`, anchor (1920, 1835).
const COCKPIT: View = View {
    tag: "cockpit",
    anchor: &frame::COCKPIT,
    piv: mech::PIVOT,
    rail: [878.0, 22.0],
    track: [826.0, 852.0],
    baton: [794.0, 822.0, 14.0],
    double: [12.0, 4.0],
    lens: [500.0, 730.0, 13.0],
    tip: 842.0,
    root: 380.0,
    count: [-455.0, 170.0],
    mech: true,
};

/// Hood `[4]`, anchor (1920, 1760).
const HOOD: View = View {
    tag: "hood",
    anchor: &frame::HOOD,
    piv: 644.0,
    rail: [844.0, 20.0],
    track: [796.0, 820.0],
    baton: [766.0, 792.0, 12.0],
    double: [10.0, 4.0],
    lens: [510.0, 702.0, 13.0],
    tip: 812.0,
    root: 444.0,
    count: [-369.0, 112.0],
    mech: false,
};

/// How much of its power the big soft box below the cluster keeps: it lies in line with the brushed faces and
/// would light them from end to end.
const LOW_BOX: f32 = 0.35;
/// How much of their power the two thin strips opposite the key keep: their glints reach the ceiling all the
/// same, and at full power they light the shaded side of the lume as brightly as the key lights the other.
const STRIPS: f32 = 0.4;
/// The walls of soft boxes at the left and the right: their azimuths with the key at rest, and how much of the
/// library's light each gives. The right one is dimmer, so that a ridge has a light side and a dark one.
const WALLS: [([f32; 3], f32); 2] = [([130.0, 163.0, 196.0], 1.0), ([-50.0, -17.0, 16.0], 0.4)];

/// The film's light for a picture whose origin lies `origin` px from the anchor, its key at azimuth `key`:
/// the same lamps at the same places for every picture of both views. Two of the library's are changed for
/// what this dash is made of. A flat brushed face mirrors only what stands above it, so the sky is one box small
/// enough to end on the bridge and on each arm, where the library's two fill them evenly. And both flanks of a
/// hand or a baton look 30 degrees up to its side: between the library's four boxes they went black over the
/// whole lower half of the scale, so each side has a wall of three without a gap.
fn light(origin: [f32; 2], key: f32) -> Rig {
    let mut r = Rig::film(COCKPIT.anchor.envelope[2]).at(AIM[0] - origin[0], AIM[1] - origin[1], 0.0);
    let turn = key - r.lights.first().map_or(key, |l| l.az);
    r.lights
        .retain(|l| !["sky", "sky2", "cyc_e", "cyc_w"].contains(&l.name));
    for l in &mut r.lights {
        l.power *= match l.name {
            "cyc_s" => LOW_BOX,
            "rim" | "kick" => STRIPS,
            _ => 1.0,
        };
    }
    let boxed = |name, az, el, dist, size: [f32; 2], power| Light {
        size,
        ..Light::soft(name, az, el, dist, size[0], power)
    };
    r.lights
        .push(boxed("sky", SKY[0], SKY[1], 6400.0, [1700.0, 3000.0], 0.16));
    for (side, share) in WALLS {
        r.lights
            .extend(side.map(|az| boxed("wall", az, 32.0, 6970.0, [4120.0, 3400.0], 0.248 * share)));
    }
    for l in &mut r.lights {
        l.az += turn;
    }
    r.hdri_rot += turn;
    r
}

/// How solid a picture is at an anchor-relative point of a view.
type Cut = fn(&View, f32, f32) -> f32;

/// All of what was rendered.
fn whole(_: &View, _: f32, _: f32) -> f32 {
    1.0
}
/// Down to where the hood's dial is solid, and where it is gone.
const HOOD_FADE: [f32; 2] = [182.0, 220.0];
/// The dial ends under the rim of its case, which the dash draws over it as long as the housing shows. On
/// the hood it fades out under the last of its hardware: no edge and no box.
fn dial(v: &View, x: f32, y: f32) -> f32 {
    if v.mech {
        return shape::ease(scene::RIM - 1.8, scene::RIM - 0.8, case::field(v, x, y));
    }
    let t = ((y - HOOD_FADE[0]) / (HOOD_FADE[1] - HOOD_FADE[0])).clamp(0.0, 1.0);
    if t < 0.5 {
        1.0 - 0.9 * t
    } else {
        1.1 * (1.0 - t)
    }
}
/// How much of its light the hood's dial keeps: metal cannot dissolve, so it runs into shadow, and only the
/// black that is left fades out.
fn dusk(v: &View, _: f32, y: f32) -> f32 {
    if v.mech {
        1.0
    } else {
        1.0 - shape::ease(120.0, HOOD_FADE[0], y)
    }
}
/// The rim of the case alone: neither the dial in it nor the wheel, which runs on under its foot.
fn rim(v: &View, x: f32, y: f32) -> f32 {
    let d = case::field(v, x, y);
    shape::ease(-1.3, -0.6, d) * (1.0 - shape::ease(scene::RIM, scene::RIM + 1.0, d))
}
/// The wheel's ring lies in the plate's picture. Its own shows the teeth and the narrow band they
/// stand on, and fades into the ring under it.
fn teeth_only(v: &View, x: f32, y: f32) -> f32 {
    let root = mech::WHEEL[1];
    shape::ease(root - TOOTH_BAND, root - 3.0, x.hypot(y - v.piv))
}
/// How far under the teeth's roots their picture begins.
const TOOTH_BAND: f32 = 4.5;

/// One picture: what Blender renders, and how the dash gets it.
struct Picture {
    /// The runtime files are `<file>_k<i>.png`.
    file: String,
    /// What it shows, for the ledger.
    what: &'static str,
    /// The frame, and where its origin lies relative to the anchor.
    frame: Frame,
    origin: [f32; 2],
    /// The key light's azimuths.
    keys: &'static [f32],
    exposure: Exposure,
    cut: Cut,
    /// How much of its light it keeps where.
    light: Cut,
    /// A second picture cut out of the same render: its file, what it shows, and its cut.
    also: Option<(&'static str, &'static str, Cut)>,
    /// The shadows it throws while it moves.
    shadows: &'static [Shadow],
    /// The radius its teeth stand on and their pitch (degrees), for a wheel that can turn faster
    /// than the eye follows ([`blur_teeth`]).
    teeth: Option<[f32; 2]>,
    /// The lights to cut out of it, for a picture whose lamps burn; empty for a lit one.
    spills: Vec<Spill>,
    parts: Vec<Part>,
}

/// A shadow that a moving part throws: the end of its file's name, the radius over which it blurs, and
/// how many px wider than the part its picture is on each side, so that the blur runs out inside it.
type Shadow = (&'static str, f32, usize);

/// The hands' shadows, softer the higher the hand rides: the split hand is on top, and throws one
/// far off on the dial and another close by on the main hand.
const HAND_SHADOW: &[Shadow] = &[("shadow", 1.6, 0)];
const SPLIT_SHADOWS: &[Shadow] = &[("shadow", 2.3, 4), ("near", 0.9, 0)];
const ARM_SHADOW: &[Shadow] = &[("shadow", 1.3, 0)];
const BLADE_SHADOW: &[Shadow] = &[("shadow", 1.0, 0)];

/// The pictures of one view. Only the cockpit shows the movement, and with it the carbon of `map`.
fn pictures(v: &View, map: Option<&PlyMap>) -> Vec<Picture> {
    let pivot = [0.0, v.piv];
    let span = |r0: f32, r1: f32, half: f32| Frame::rect(-half, -r1, 2.0 * half, r1 - r0);
    let of = |piece: Piece, file: &str, what, frame, origin, keys: &'static [f32]| Picture {
        file: file.into(),
        what,
        frame,
        origin,
        keys,
        exposure: METAL,
        cut: whole,
        light: whole,
        also: None,
        shadows: &[],
        teeth: None,
        spills: Vec::new(),
        parts: piece.scene(v, map, origin),
    };
    let named = |file: &str| format!("{file}_{}", v.tag);
    let plate = if v.mech {
        Picture {
            cut: dial,
            also: Some(("case", "the machined rim of the dash's own case, for the wheel-delete cockpit", rim)),
            ..of(
                Piece::Plate,
                &named("plate"),
                "all that stands still in the cockpit: the turned black dial, the titanium rail, the satin black track with its oxblood sector, limiter stop, double baton, shift counter, and in the dial's opening the thin-ply carbon plate and the split-seconds wheel's steel ring",
                Frame::rect(-740.0, -256.0, 1480.0, 514.0),
                [0.0, 0.0],
                &STILL,
            )
        }
    } else {
        Picture {
            cut: dial,
            light: dusk,
            ..of(
                Piece::Plate,
                &named("plate"),
                "all that stands still on the hood: the turned black dial, the titanium rail, the satin black track with its oxblood sector, limiter stop, double baton, shift counter",
                Frame::rect(-720.0, -220.0, 1440.0, 440.0),
                [0.0, 0.0],
                &STILL,
            )
        }
    };
    let [b0, b1, bw] = v.baton;
    let hand = |half: f32| span(v.root - 4.0, v.tip + 6.0, half);
    let lens = if v.mech {
        Frame::rect(-182.0, -752.0, 364.0, 280.0)
    } else {
        Frame::rect(-176.0, -724.0, 352.0, 236.0)
    };
    let mut out = vec![
        plate,
        Picture {
            exposure: BATON,
            ..of(
                Piece::Baton,
                &named("baton"),
                "one applied rose-gold baton at 12 o'clock: a roof, two satin facets on one ridge, polished hips",
                span(b0 - 4.0, b1 + 4.0, 0.5 * bw + 4.0),
                pivot,
                &TURNING,
            )
        },
        Picture {
            exposure: GOLD,
            shadows: HAND_SHADOW,
            ..of(
                Piece::Hand,
                &named("hand"),
                "the main hand at 12 o'clock: a rose-gold lance, bevels polished, its slot filled with lume",
                hand(16.0),
                pivot,
                &TURNING,
            )
        },
        Picture {
            exposure: BLUE,
            shadows: SPLIT_SHADOWS,
            ..of(
                Piece::Split,
                &named("split"),
                "the split-seconds hand at 12 o'clock: blued steel, two facets",
                hand(6.0),
                pivot,
                &TURNING,
            )
        },
        Picture {
            exposure: FRAME,
            ..of(
                Piece::Setting,
                &named("setting"),
                "the titanium setting of the gear's sapphire, over the hands",
                lens,
                pivot,
                &STILL,
            )
        },
        Picture {
            exposure: GLASS,
            ..of(
                Piece::Crystal,
                &named("crystal"),
                "what the gear's sapphire reflects, on black (the dash adds it)",
                lens,
                pivot,
                &STILL,
            )
        },
    ];
    if v.mech {
        let anchor = [0.0, 0.0];
        let [cx, cy, _] = mech::COLUMN;
        let [fx, fy, _] = mech::FOOT;
        out.extend([
            Picture {
                cut: teeth_only,
                teeth: Some([mech::WHEEL[1] - TOOTH_BAND, mech::PITCH]),
                ..of(
                    Piece::Teeth,
                    "wheel_teeth",
                    "the split-seconds wheel's teeth, 180 of 2 degrees, and the narrow band they stand on",
                    Frame::rect(-262.0, -484.0, 524.0, 84.0),
                    pivot,
                    &STILL,
                )
            },
            of(
                Piece::Pins,
                "wheel_pins",
                "the two steel pins in polished sinks on the wheel's ring, one pair on the whole wheel",
                Frame::rect(-42.0, -460.0, 84.0, 34.0),
                pivot,
                &TURNING,
            ),
            Picture {
                shadows: ARM_SHADOW,
                ..of(
                    Piece::Arm(Side::Left),
                    "arm_l",
                    "the left clamp arm, closed, its beak at the column wheel",
                    Frame::rect(-292.0, 122.0, 176.0, 84.0),
                    anchor,
                    &STILL,
                )
            },
            Picture {
                shadows: ARM_SHADOW,
                ..of(
                    Piece::Arm(Side::Right),
                    "arm_r",
                    "the right clamp arm, closed, its tail under the bridge",
                    Frame::rect(116.0, 122.0, 216.0, 118.0),
                    anchor,
                    &STILL,
                )
            },
            Picture {
                shadows: BLADE_SHADOW,
                ..of(
                    Piece::Blade(Side::Left),
                    "blade_l",
                    "the left arm's blade spring and its screw",
                    Frame::rect(-12.0, -14.0, 92.0, 42.0),
                    [-fx, fy],
                    &STILL,
                )
            },
            Picture {
                shadows: BLADE_SHADOW,
                ..of(
                    Piece::Blade(Side::Right),
                    "blade_r",
                    "the right arm's blade spring and its screw",
                    Frame::rect(-80.0, -14.0, 92.0, 42.0),
                    [fx, fy],
                    &STILL,
                )
            },
            of(
                Piece::Column,
                "column_wheel",
                "the column wheel: 14 ratchet teeth, seven columns",
                Frame::square(0.0, 0.0, 76.0),
                [cx, cy],
                &TURNING,
            ),
            of(
                Piece::ColumnScrew,
                "column_screw",
                "the column wheel's blued screw, which stands still",
                Frame::square(0.0, 0.0, 28.0),
                [cx, cy],
                &STILL,
            ),
            of(
                Piece::Bridge,
                "bridge",
                "the bridge along the bottom, over the hands' roots, the ruby in its hump and four blued screws",
                Frame::rect(-396.0, 184.0, 792.0, 56.0),
                anchor,
                &STILL,
            ),
        ]);
    }
    out.extend(lamps(v, lens));
    out
}

impl Picture {
    /// The lit scene. Every picture stands in the same light, wherever its own origin is.
    fn scene(&mut self) -> Scene {
        let mut sc = Scene::new(
            &format!("rattrapante_v3_{}", self.file),
            self.frame.scaled(MASTER as f32),
        );
        sc.rig = light(self.origin, self.keys.first().copied().unwrap_or(STILL[0]));
        sc.rig.exposure = if self.spills.is_empty() {
            self.exposure.stops - self.exposure.room
        } else {
            STOPS
        };
        // Each flat face of what stands still shows its own piece of the room, as from the driver's seat.
        if self.keys == STILL.as_slice() {
            sc.eye = Some([AIM[0] - self.origin[0], AIM[1] - self.origin[1], EYE]);
        }
        sc.swing = self.keys.iter().skip(1).copied().collect();
        sc.samples = SAMPLES;
        sc.passes = Passes {
            swing: true,
            emission: !self.spills.is_empty(),
            ..Passes::BEAUTY
        };
        sc.parts = std::mem::take(&mut self.parts);
        sc
    }

    /// The runtime picture of one of its masters: at 1:1, its highlights rolled off, as solid as `cut`
    /// says, and dithered. Nothing lifts it.
    fn develop(&self, v: &View, master: &Img, cut: Cut, seed: u32) -> Img {
        let e = self.exposure;
        let mut im = if e.room > 0.0 {
            // Rolled off before its pixels are joined: one that mirrors a lamp would whiten the others.
            let mut lit = master.clone();
            for px in lit.data.chunks_exact_mut(4) {
                let [r, g, b] = e.of_master([px[0], px[1], px[2]]).map(img::srgb_encode);
                px[..3].copy_from_slice(&[r, g, b]);
            }
            img::box_down(&lit, MASTER)
        } else {
            let mut im = img::box_down(master, MASTER);
            img::cap_highlights(&mut im, e.knee, e.cap);
            im
        };
        hold_broad(&mut im, e.knee, e.broad);
        let w = im.w.max(1);
        for (n, px) in im.data.chunks_exact_mut(4).enumerate() {
            let x = self.frame.x + self.origin[0] + (n % w) as f32 + 0.5;
            let y = self.frame.y + self.origin[1] + (n / w) as f32 + 0.5;
            px[3] *= cut(v, x, y);
            let light = (self.light)(v, x, y);
            if light < 1.0 {
                for c in &mut px[..3] {
                    *c = img::srgb_encode(img::srgb_decode(*c) * light);
                }
            }
        }
        img::dither_8bit(&mut im, seed);
        im
    }
}

/// The light that one lamp throws on the metal round it, cut out of a picture whose lamps burn.
#[derive(Clone, Copy)]
struct Spill {
    /// The runtime file is `<file>_<view>.png`.
    file: &'static str,
    /// What it shows, for the ledger.
    what: &'static str,
    /// The colour channel its lamp burns in.
    channel: usize,
    /// Its frame, inside the picture's.
    frame: Frame,
    /// True where the lamp itself lies (pivot-relative px): the dash draws that.
    lamp: fn(&View, f32, f32) -> bool,
}

impl Spill {
    /// The light alone, 1 as bright as the lamp's own face: grey, black where the lamp lies, and
    /// as opaque as the metal it falls on. `fr` is the master's frame.
    fn develop(&self, v: &View, master: &Img, fr: &Frame) -> Img {
        let m = MASTER as f32;
        let px = |n: f32| (n * m).round() as usize;
        let (dc, dr) = (px(self.frame.x - fr.x), px(self.frame.y - fr.y));
        let lit = Img::from_fn(px(self.frame.w), px(self.frame.h), 4, |c, r| {
            let at = [self.frame.x + (c as f32 + 0.5) / m, self.frame.y + (r as f32 + 0.5) / m];
            let (mc, mr) = (c + dc, r + dr);
            if mc >= master.w || mr >= master.h {
                return [0.0; 4];
            }
            let level = if (self.lamp)(v, at[0], at[1]) {
                0.0
            } else {
                img::srgb_decode(master.get(mc, mr, self.channel)) / (LAMP * STOPS.exp2())
            };
            let e = img::srgb_encode(level.min(1.0));
            [e, e, e, master.get(mc, mr, 3)]
        });
        img::box_down(&lit, MASTER)
    }
}

/// The dial, the double baton and the main hand with their lamps burning and the studio dark.
/// `lens` is the frame of the sapphire's setting.
fn lamps(v: &View, lens: Frame) -> Vec<Picture> {
    let (rail, [b0, b1, _]) = (v.rail[0] + 4.0, v.baton);
    let edge = |a: f32| rail * a.to_radians().sin();
    let span = |x0: f32, x1: f32, r1: f32, r0: f32| Frame::rect(x0.floor(), -r1, (x1 - x0).ceil(), (r1 - r0).ceil());
    let near = b0 - 8.0;
    let on_track = |v: &View, x: f32, y: f32| {
        let r = x.hypot(y);
        r > v.track[0] + 0.5 && r < v.track[1] - 0.5
    };
    let dial = vec![
        Spill {
            file: "spill_shift",
            what: "the light the track throws on the rail, the fillet and the batons up to the shift point",
            channel: 0,
            frame: span(edge(parts::BUILD) - 34.0, 34.0, rail, near),
            lamp: on_track,
        },
        Spill {
            file: "spill_red",
            what: "the same from the red sector",
            channel: 1,
            frame: span(-34.0, edge(LIMIT) + 34.0, rail, near * LIMIT.to_radians().cos()),
            lamp: on_track,
        },
        Spill {
            file: "spill_lens",
            what: "the sapphire's bevel alight and what it throws on its setting",
            channel: 2,
            frame: lens,
            lamp: |_, _, _| false,
        },
    ];
    let picture = |file: &str, what, frame, spills, parts| Picture {
        file: format!("{file}_{}", v.tag),
        what,
        frame,
        origin: [0.0, v.piv],
        keys: &DARK,
        exposure: METAL,
        cut: whole,
        light: whole,
        also: None,
        shadows: &[],
        teeth: None,
        spills,
        parts,
    };
    let baton = Frame::rect(-20.0, -b1 - 18.0, 40.0, 40.0);
    let hand = Frame::rect(-16.0, -(v.tip + 6.0), 32.0, v.tip + 10.0 - v.root);
    let own = |file, what, frame| Spill {
        file,
        what,
        channel: 0,
        frame,
        lamp: |_, _, _| false,
    };
    vec![
        picture(
            "lamps",
            "the dial's lamps",
            Frame::rect(-260.0, -rail - 6.0, 690.0, rail + 6.0 + lens.y + lens.h),
            dial,
            scene::on_dial(v, parts::lit_dial(v)),
        ),
        picture(
            "inlay",
            "the inlay light",
            baton,
            vec![own(
                "spill_inlay",
                "the double baton's two blocks of lume alight, and their light on the gold and the track",
                baton,
            )],
            scene::on_dial(v, parts::lit_baton(v)),
        ),
        picture(
            "lume",
            "the hand's light",
            hand,
            vec![own(
                "spill_lume",
                "the main hand's lume alight, and its slot's edge",
                hand,
            )],
            parts::lit_hand(v),
        ),
    ]
}

/// What the track holds back of the light under it, as black over it: a lit lacquer is brightest
/// along its middle and falls off to its borders. Pivot-relative, from the build-up's start to the
/// limiter.
fn track_shade(v: &View) -> (Frame, Img) {
    let [ri, ro] = v.track;
    let (top, foot) = ((ro + 4.0).ceil(), (ri * (LIMIT + 4.0).to_radians().cos() - 6.0).floor());
    let fr = Frame::rect(-140.0, -top, 460.0, top - foot);
    let im = Img::from_fn(fr.w as usize * MASTER, fr.h as usize * MASTER, 4, |c, r| {
        let at = |n: usize| (n as f32 + 0.5) / MASTER as f32;
        let t = ((fr.x + at(c)).hypot(fr.y + at(r)) - ri) / (ro - ri);
        if !(-0.1..=1.1).contains(&t) {
            return [0.0; 4];
        }
        [0.0, 0.0, 0.0, 0.55 * (2.0 * t.clamp(0.0, 1.0) - 1.0).abs().powf(2.2)]
    });
    (fr, img::box_down(&im, MASTER))
}

/// `im` blurred by a Gaussian of `blur` px, its edge pixels held.
fn soften(im: &Img, blur: f32) -> Img {
    let reach = (3.0 * blur).ceil() as isize;
    let bell: Vec<(isize, f32)> = (-reach..=reach)
        .map(|k| (k, (-0.5 * (k as f32 / blur).powi(2)).exp()))
        .collect();
    let total: f32 = bell.iter().map(|b| b.1).sum();
    let pass = |src: &Img, step: [isize; 2]| {
        Img::from_fn(src.w, src.h, src.c, |x, y| {
            let mut out = [0.0; 4];
            for (c, o) in out.iter_mut().enumerate().take(src.c) {
                let at = |k: isize| src.get_clamp(x as isize + k * step[0], y as isize + k * step[1], c);
                *o = bell.iter().map(|&(k, w)| w * at(k)).sum::<f32>() / total;
            }
            out
        })
    };
    pass(&pass(im, [1, 0]), [0, 1])
}

/// The soft black silhouette of `im`, for the shadow it throws while it moves, `pad` px wider on each
/// side.
fn silhouette(im: &Img, blur: f32, pad: usize) -> Img {
    const DARK: f32 = 0.62;
    let alpha = Img::from_fn(im.w + 2 * pad, im.h, 1, |x, y| {
        let inside = (pad..im.w + pad).contains(&x);
        [if inside { im.get(x - pad, y, 3) } else { 0.0 }, 0.0, 0.0, 0.0]
    });
    let soft = soften(&alpha, blur);
    Img::from_fn(alpha.w, im.h, 4, |x, y| [0.0, 0.0, 0.0, DARK * soft.get(x, y, 0)])
}

/// A wheel's teeth as they look when they pass faster than the eye follows: in the ring outside
/// `root` px the light of one whole `pitch` (degrees) spread evenly, over black, as solid as the
/// teeth. `fr` is the frame of `im` round the wheel's centre.
fn blur_teeth(im: &Img, fr: &Frame, [root, pitch]: [f32; 2]) -> Img {
    const STEPS: usize = 16;
    let mut lit = im.clone();
    for px in lit.data.chunks_exact_mut(4) {
        let cover = px[3];
        px.iter_mut().take(3).for_each(|p| *p = img::srgb_decode(*p) * cover);
    }
    let turns: Vec<(f32, f32)> = (0..STEPS)
        .map(|k| (((k as f32 + 0.5) / STEPS as f32 - 0.5) * pitch).to_radians().sin_cos())
        .collect();
    Img::from_fn(im.w, im.h, 4, |c, r| {
        let [x, y] = [fr.x + c as f32 + 0.5, fr.y + r as f32 + 0.5];
        let ring = (x.hypot(y) - root).clamp(0.0, 1.0);
        let (mut light, mut cover) = ([0.0f32; 3], 0.0f32);
        if ring > 0.0 {
            for (s, k) in &turns {
                let at = [x * k - y * s - fr.x, x * s + y * k - fr.y];
                for (ch, sum) in light.iter_mut().enumerate() {
                    *sum += lit.sample(at[0], at[1], ch, false);
                }
                cover = cover.max(lit.sample(at[0], at[1], 3, false));
            }
        }
        if cover < 1.0 / 255.0 {
            return [0.0; 4];
        }
        let [r, g, b] = light.map(|sum| img::srgb_encode(sum / (STEPS as f32 * cover)));
        [r, g, b, cover * ring]
    })
}

/// Renders `pic`, writes its runtime files into the repo and adds their ledger rows.
fn keep(ctx: &Ctx, v: &View, mut pic: Picture, scratch: &std::path::Path, rows: &mut Vec<String>) -> Result<()> {
    let sc = pic.scene();
    println!(
        "  blender {} ({} parts, {} keys)",
        pic.file,
        sc.parts.len(),
        pic.keys.len()
    );
    let out = sc.render(&ctx.paths, &scratch.join(&pic.file))?;
    let fr = pic.frame;
    let mut row = |name: &str, im: &Img, how: &str, what: &str| -> Result<()> {
        let bytes = img::save_png(im, &ctx.abs(&format!("{DIR}/{name}")), false, true)?;
        rows.push(format!(
            "| `{name}` | colour, straight alpha | {}x{} | {} KB | {how} | MIT (asset-forge) | {what} |",
            im.w,
            im.h,
            bytes.div_ceil(1024)
        ));
        Ok(())
    };
    let master = |file: &str| {
        format!(
            "blender:hero (Cycles {SAMPLES} samples, seed 0, master `D:\\FH6\\dashes\\rattrapante_sector\\masters\\hero_{}\\{file}.png` at {MASTER}x",
            sc.name
        )
    };
    if !pic.spills.is_empty() {
        let path = out
            .emission
            .ok_or_else(|| tool_err("blender", format!("{}: no emission pass", pic.file)))?;
        let lit = img::load(&path)?;
        for (i, s) in pic.spills.iter().enumerate() {
            let mut im = s.develop(v, &lit, &fr);
            img::dither_8bit(&mut im, i as u32);
            let how = format!(
                "{}, channel {}, frame ({:.0}, {:.0}) {:.0}x{:.0} px; 1 is the lamp's own face, dithered)",
                master("emission"),
                s.channel,
                s.frame.x,
                s.frame.y,
                s.frame.w,
                s.frame.h
            );
            row(&format!("{}_{}.png", s.file, v.tag), &im, &how, s.what)?;
        }
        return Ok(());
    }
    for (i, (path, key)) in out.beauty.iter().zip(pic.keys).enumerate() {
        let lit = img::load(path)?;
        let im = pic.develop(v, &lit, pic.cut, i as u32);
        for (end, blur, pad) in pic.shadows.iter().filter(|_| i == 0) {
            let wider = if *pad > 0 {
                format!(", {pad} px wider on each side")
            } else {
                String::new()
            };
            row(
                &format!("{}_{end}.png", pic.file),
                &silhouette(&im, *blur, *pad),
                &format!("the alpha of `{}_k0.png`, blurred {blur} px{wider}", pic.file),
                "its shadow, thrown away from the light while it moves",
            )?;
        }
        if let Some(teeth) = pic.teeth {
            let mut ring = blur_teeth(&im, &fr, teeth);
            img::dither_8bit(&mut ring, i as u32);
            row(
                &format!("{}_blur_k{i}.png", pic.file),
                &ring,
                &format!(
                    "the teeth of `{}_k{i}.png` averaged over their pitch, {}°",
                    pic.file, teeth[1]
                ),
                "its teeth when they pass faster than the eye follows",
            )?;
        }
        let Exposure {
            stops, knee, cap, room, ..
        } = pic.exposure;
        let darker = if room > 0.0 {
            format!(" (its master {room} darker, so that no lamp clips)")
        } else {
            String::new()
        };
        let how = format!(
            "{}, frame ({:.0}, {:.0}) {:.0}x{:.0} px, `Rig::film`, key {key:.0}°, {stops:.1} stops{darker}; highlights rolled off from {knee} to under {cap}, dithered)",
            master(&format!("beauty_{i}")),
            fr.x,
            fr.y,
            fr.w,
            fr.h
        );
        row(&format!("{}_k{i}.png", pic.file), &im, &how, pic.what)?;
        if let Some((file, what, cut)) = pic.also {
            row(
                &format!("{file}_k{i}.png"),
                &pic.develop(v, &lit, cut, i as u32),
                &how,
                what,
            )?;
        }
    }
    Ok(())
}

/// Builds both views and writes the ledger.
pub fn build(ctx: &mut Ctx) -> Result<()> {
    let out_dir = ctx.abs(DIR);
    std::fs::create_dir_all(&out_dir).map_err(|e| io_err(&out_dir, e))?;
    let scratch = ctx.scratch("rattrapante_sector_v2")?;
    let mut rows = Vec::new();
    for v in [COCKPIT, HOOD] {
        let map = if v.mech {
            Some(ply::make(&ctx.paths, &v, &scratch.join("ply"))?)
        } else {
            None
        };
        for pic in pictures(&v, map.as_ref()) {
            keep(ctx, &v, pic, &scratch, &mut rows)?;
        }
        let (fr, im) = track_shade(&v);
        let name = format!("track_shade_{}.png", v.tag);
        let bytes = img::save_png(&im, &ctx.abs(&format!("{DIR}/{name}")), false, true)?;
        rows.push(format!(
            "| `{name}` | black, straight alpha | {}x{} | {} KB | computed, frame ({:.0}, {:.0}) {:.0}x{:.0} px | MIT (asset-forge) | what the track holds back of the light under it, towards its borders |",
            im.w,
            im.h,
            bytes.div_ceil(1024),
            fr.x,
            fr.y,
            fr.w,
            fr.h
        ));
    }
    let mut md = String::from(
        "# RattrapanteSector assets\n\nBuilt by `cargo run --release -p asset-forge -- --masters rattrapante_sector build --set rattrapante_sector` (recipe `tools/asset-forge/src/recipes/rattrapante_sector.rs`, plate v3 on board v4's geometry, in the light of TJX's film). The plates lie at 1:1 at (-740, -256) in the cockpit, 1480x514, and at (-720, -220) on the hood, 1440x440 (anchor-relative px; the hands' pivot is 640 px under the cockpit anchor and 644 under the hood's). Hand, split, baton, setting, crystal and wheel frames are relative to the pivot with 12 o'clock up, the column wheel's to its centre, the blade springs' to their screws, the others to the anchor. `_k0` to `_k2` are the key light at rest and at the ends of its swing; the five of a part that turns are 30 degrees apart. The cluster draws its vector hardware when the files are missing.\n\nThe thin-ply carbon of the cockpit's main plate is the dash's ComfyUI texture: SDXL over a computed ply layout, 4x upscaled (master `rattrapante_ply_cockpit` in `D:\\FH6\\dashes\\rattrapante_sector\\masters\\`); Blender lights it, so it ships inside the plate.\n\n| File | Kind | Size | Bytes | Generator (recipe + seed) | Licence | Used for |\n|---|---|---|---|---|---|---|\n",
    );
    for r in rows {
        let _ = writeln!(md, "{r}");
    }
    let ledger = ctx.abs(&format!("{DIR}/ASSETS.md"));
    img::write_file(&ledger, md.as_bytes())?;
    println!("  wrote {DIR}/ (plates, sprites, ASSETS.md)");
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::hero::part::{Seen, Shape};
    use std::path::Path;

    fn all(v: &View) -> Vec<Picture> {
        let map = PlyMap::at(v, Path::new("ply"), String::new());
        pictures(v, v.mech.then_some(&map))
    }

    /// The bounds of a part's drawn outline in its picture's px, if it is a mesh or an extrusion.
    fn bounds(p: &Part) -> Option<[f32; 4]> {
        let points: Vec<[f32; 2]> = match &p.shape {
            Shape::Mesh(m) => {
                let (s, c) = p.rot.to_radians().sin_cos();
                m.verts
                    .iter()
                    .map(|q| [q[0] * c - q[1] * s + p.at[0], q[0] * s + q[1] * c + p.at[1]])
                    .collect()
            }
            Shape::Extrude { outline, .. } => outline.points.clone(),
            _ => return None,
        };
        Some(points.iter().fold([f32::MAX, f32::MAX, f32::MIN, f32::MIN], |b, q| {
            [b[0].min(q[0]), b[1].min(q[1]), b[2].max(q[0]), b[3].max(q[1])]
        }))
    }

    #[test]
    fn every_mesh_is_sound() {
        for v in [COCKPIT, HOOD] {
            for pic in all(&v) {
                assert!(pic.parts.iter().any(|p| p.seen == Seen::Yes), "{}", pic.file);
                for p in &pic.parts {
                    if let Shape::Mesh(m) = &p.shape {
                        shape::tests::check(m);
                        let slots = m.mats.iter().copied().max().map_or(0, usize::from);
                        assert!(slots < p.mats.len(), "{} {}", pic.file, p.name);
                    }
                }
            }
        }
    }

    #[test]
    fn every_part_that_shows_lies_in_its_frame() {
        for v in [COCKPIT, HOOD] {
            // A picture of lamps is a cut-out of the dial: its parts run on past it.
            for pic in all(&v).into_iter().filter(|p| p.spills.is_empty()) {
                let f = pic.frame;
                for p in pic.parts.iter().filter(|p| p.seen == Seen::Yes) {
                    let Some([x0, y0, x1, y1]) = bounds(p) else { continue };
                    // The wheel and the hood's dial run out of the bottom of theirs; so do the hands.
                    assert!(x0 >= f.x && x1 <= f.x + f.w, "{} {} {x0} {x1}", pic.file, p.name);
                    assert!(y0 >= f.y && y0 < f.y + f.h, "{} {} {y0} {y1}", pic.file, p.name);
                }
            }
        }
    }

    #[test]
    fn a_picture_shows_its_own_part_and_no_shadow_of_one_that_moves() {
        const MOVES: [&str; 9] = [
            "hand",
            "split_hand",
            "baton",
            "wheel_pin",
            "sink",
            "pin_",
            "arm_",
            "blade_",
            "column_wheel",
        ];
        for v in [COCKPIT, HOOD] {
            for pic in all(&v).into_iter().filter(|p| p.spills.is_empty()) {
                for p in pic.parts.iter().filter(|p| p.seen == Seen::No) {
                    assert!(
                        !MOVES.iter().any(|m| p.name.starts_with(m)),
                        "{} holds {}",
                        pic.file,
                        p.name
                    );
                }
                // What stands round a part that turns looks the same from every side.
                if pic.keys == TURNING.as_slice() {
                    let round = pic.parts.iter().filter(|p| p.seen == Seen::No);
                    assert!(
                        round.clone().all(|p| p.name == "dial_ring" || p.name == "rail"),
                        "{}",
                        pic.file
                    );
                }
            }
        }
        let names = |file: &str, unseen: bool| -> Vec<String> {
            let pic = all(&COCKPIT)
                .into_iter()
                .find(|p| p.file == file)
                .expect("the picture is there");
            pic.parts
                .into_iter()
                .filter(|p| (p.seen == Seen::No) == unseen)
                .map(|p| p.name)
                .collect()
        };
        assert!(names("plate_cockpit", true).iter().any(|n| n == "lens_setting"));
        assert!(names("arm_r", true).iter().any(|n| n == "bridge"));
        assert!(names("bridge", false)
            .iter()
            .all(|n| ["bridge", "ruby", "chaton", "staff"].iter().any(|own| n.contains(own))));
    }

    #[test]
    fn nothing_unseen_lies_over_what_shows() {
        // The bridge covers them in the dash too, and all that lies lower than its back.
        const OVER: [&str; 4] = ["bridge", "ruby", "chaton", "staff"];
        const BACK: f32 = 222.0;
        let place = |p: &Part, q: &[f32; 3]| {
            let (s, c) = p.rot.to_radians().sin_cos();
            [q[0] * c - q[1] * s + p.at[0], q[0] * s + q[1] * c + p.at[1], q[2] + p.z]
        };
        // On a plate stands all that shades it.
        let of_one = |p: &Picture| p.spills.is_empty() && !p.file.starts_with("plate");
        for v in [COCKPIT, HOOD] {
            for pic in all(&v).into_iter().filter(of_one) {
                let f = pic.frame;
                let (w, h) = (f.w as usize, f.h as usize);
                // How high the unseen parts reach over each px of the picture.
                let mut over = vec![f32::MIN; w * h];
                let round = |p: &&Part| p.seen == Seen::No && !OVER.iter().any(|o| p.name.contains(o));
                for p in pic.parts.iter().filter(round) {
                    match &p.shape {
                        Shape::Mesh(m) => {
                            for face in &m.faces {
                                let empty = [f32::MAX, f32::MAX, f32::MIN, f32::MIN, f32::MIN];
                                let b = face.iter().fold(empty, |b, &i| {
                                    let [x, y, z] = place(p, &m.verts[i as usize]);
                                    [b[0].min(x), b[1].min(y), b[2].max(x), b[3].max(y), b[4].max(z)]
                                });
                                let px = |a: f32, b: f32, n: usize| {
                                    (a.max(0.0) as usize).min(n)..(b.max(0.0).ceil() as usize).min(n)
                                };
                                for y in px(b[1] - f.y, b[3] - f.y, h) {
                                    for x in px(b[0] - f.x, b[2] - f.x, w) {
                                        over[y * w + x] = over[y * w + x].max(b[4]);
                                    }
                                }
                            }
                        }
                        Shape::Lathe(profile) => {
                            for (n, top) in over.iter_mut().enumerate() {
                                let x = f.x + (n % w) as f32 + 0.5 - p.at[0];
                                let y = f.y + (n / w) as f32 + 0.5 - p.at[1];
                                let r = x.hypot(y);
                                for e in profile.points.windows(2) {
                                    let (a, b) = (&e[0], &e[1]);
                                    if r >= a.r.min(b.r) && r <= a.r.max(b.r) {
                                        *top = top.max(a.z.max(b.z) + p.z);
                                    }
                                }
                            }
                        }
                        Shape::Extrude { .. } => panic!("{} {}", pic.file, p.name),
                    }
                }
                let (mut all, mut hidden) = (0, 0);
                for p in pic.parts.iter().filter(|p| p.seen == Seen::Yes) {
                    let Shape::Mesh(m) = &p.shape else { continue };
                    for [x, y, z] in m.verts.iter().map(|q| place(p, q)) {
                        let (c, r) = ((x - f.x) as usize, (y - f.y) as usize);
                        if y + pic.origin[1] < BACK && x >= f.x && y >= f.y && c < w && r < h {
                            all += 1;
                            hidden += usize::from(over[r * w + c] > z + 0.5);
                        }
                    }
                }
                assert!(
                    hidden * 50 <= all,
                    "{}: {hidden} of {all} points lie under what is not seen",
                    pic.file
                );
            }
        }
    }

    #[test]
    fn the_rim_of_the_case_is_even_and_clear_of_the_rail() {
        let edge = parts::case::edge(&COCKPIT, 3200);
        // The size that the scrim's fit was worked out with.
        let b = edge.iter().fold([f32::MAX, f32::MAX, f32::MIN, f32::MIN], |b, q| {
            [b[0].min(q[0]), b[1].min(q[1]), b[2].max(q[0]), b[3].max(q[1])]
        });
        for (got, want) in b.into_iter().zip([-737.8, -253.0, 737.8, 255.0]) {
            assert!((got - want).abs() < 0.2, "{b:?}");
        }
        let gaps: Vec<f32> = (0..edge.len())
            .map(|i| {
                let (p, q) = (edge[i], edge[(i + 1) % edge.len()]);
                (q[0] - p[0]).hypot(q[1] - p[1])
            })
            .collect();
        let (least, most) = gaps.iter().fold((f32::MAX, 0.0_f32), |(a, b), &g| (a.min(g), b.max(g)));
        assert_eq!(edge.len(), 3200);
        assert!(least > 0.9 * most, "{least} to {most} px");
        // Whatever stands on the dial lies inside the rim, with air round it.
        let v = &COCKPIT;
        let mut fan = vec![parts::rail(v), parts::limiter_stop(v)];
        fan.extend(parts::track(v));
        for p in parts::set_down(fan, 0.0, [0.0, v.piv]) {
            let Shape::Mesh(m) = &p.shape else { continue };
            for q in &m.verts {
                let d = case::field(v, q[0] + p.at[0], q[1] + p.at[1]) - scene::RIM;
                assert!(d > 5.5, "{} stands {d} px inside", p.name);
            }
        }
    }

    #[test]
    fn the_dial_and_its_rim_meet_without_a_gap_and_the_hoods_fades_out() {
        let v = &COCKPIT;
        for i in 0..200 {
            // From the edge inwards, at 12 o'clock and at the foot.
            let d = 0.1 * i as f32;
            for y in [
                v.piv - v.rail[0] - case::AIR - case::CHAMFER + d,
                case::FLOOR + case::CHAMFER - d,
            ] {
                let (dial, rim) = (dial(v, 0.0, y), rim(v, 0.0, y));
                let cover = rim + dial * (1.0 - rim);
                assert!(cover > 0.99, "{d} px in: {cover}");
                assert!(d > scene::RIM - 2.0 || dial < 0.01, "{d} px in the dial shows");
                assert!(d < scene::RIM + 1.2 || rim < 0.01, "{d} px in the rim shows");
            }
        }
        // Its outermost px is whole, and nothing shows under its foot.
        let foot = |out: f32| rim(v, 0.0, case::FLOOR + case::CHAMFER + out);
        assert!(foot(0.5) > 0.99 && foot(1.5) < 0.01, "{} {}", foot(0.5), foot(1.5));
        // The hood's: as the dash's own black ground was, solid to 182 and gone at 220.
        let cover = |y: f32| dial(&HOOD, 0.0, y);
        assert_eq!((cover(-200.0), cover(182.0), cover(220.0)), (1.0, 1.0, 0.0));
        assert!((cover(201.0) - 0.55).abs() < 1e-3);
    }

    #[test]
    fn the_hands_pass_clear_of_all_they_pass_over() {
        // The lowest and the highest point of `parts` between two radii round the pivot.
        let reach = |parts: &[Part], [r0, r1]: [f32; 2]| {
            let mut ends = [f32::MAX, f32::MIN];
            for p in parts {
                let Shape::Mesh(m) = &p.shape else { continue };
                for q in &m.verts {
                    if (r0..r1).contains(&(q[0] + p.at[0]).hypot(q[1] + p.at[1])) {
                        ends = [ends[0].min(q[2] + p.z), ends[1].max(q[2] + p.z)];
                    }
                }
            }
            ends
        };
        for v in [COCKPIT, HOOD] {
            let own = |piece: Piece| parts::set_down(piece.own(&v, None), 0.0, [0.0, -v.piv]);
            let (main, split, setting) = (own(Piece::Hand), own(Piece::Split), own(Piece::Setting));
            let mut dial = parts::track(&v);
            dial.extend(own(Piece::Baton));
            for r in ((v.root + 8.0) as u32..v.tip as u32).step_by(8) {
                let band = [r as f32, r as f32 + 8.0];
                let ([_, under], [low, high]) = (reach(&dial, band), reach(&main, band));
                assert!(low > under.max(0.0) + 0.3, "{} at {r} px: {low} over {under}", v.tag);
                let [lowest, _] = reach(&split, band);
                assert!(lowest > high + 0.3, "{} at {r} px: {lowest} over {high}", v.tag);
            }
            let whole = [0.0, 2000.0];
            assert!(reach(&setting, whole)[1] > reach(&split, whole)[1] + 1.0, "{}", v.tag);
        }
    }

    #[test]
    fn each_view_has_its_pictures() {
        let names = |v: &View| all(v).into_iter().map(|p| (p.file, p.keys.len())).collect::<Vec<_>>();
        let dial = |tag: &str| {
            [
                ("plate", 3),
                ("baton", 5),
                ("hand", 5),
                ("split", 5),
                ("setting", 3),
                ("crystal", 3),
            ]
            .map(|(n, k)| (format!("{n}_{tag}"), k))
            .to_vec()
        };
        let lit = |tag: &str| ["lamps", "inlay", "lume"].map(|n| (format!("{n}_{tag}"), 1));
        let mut cockpit = dial("cockpit");
        for (n, k) in [
            ("wheel_teeth", 3),
            ("wheel_pins", 5),
            ("arm_l", 3),
            ("arm_r", 3),
            ("blade_l", 3),
            ("blade_r", 3),
            ("column_wheel", 5),
            ("column_screw", 3),
            ("bridge", 3),
        ] {
            cockpit.push((n.into(), k));
        }
        cockpit.extend(lit("cockpit"));
        let mut hood = dial("hood");
        hood.extend(lit("hood"));
        assert_eq!(names(&COCKPIT), cockpit);
        assert_eq!(names(&HOOD), hood);
        let cut = |v: &View| {
            all(v)
                .into_iter()
                .filter_map(|p| p.also.map(|a| a.0))
                .collect::<Vec<_>>()
        };
        assert_eq!((cut(&COCKPIT), cut(&HOOD)), (vec!["case"], vec![]));
    }

    #[test]
    fn blurred_teeth_are_one_even_ring() {
        let fr = Frame::square(0.0, 0.0, 128.0);
        let radius = |c: usize, r: usize| (fr.x + c as f32 + 0.5).hypot(fr.y + r as f32 + 0.5);
        // White teeth from 40 to 60 px, five degrees wide and five apart, their flanks soft over
        // a pixel as a render's are.
        let wheel = Img::from_fn(128, 128, 4, |c, r| {
            let turn = shape::angle(fr.x + c as f32 + 0.5, fr.y + r as f32 + 0.5);
            let from_tooth = ((turn + 5.0).rem_euclid(10.0) - 5.0).abs() - 2.5;
            let flank = (0.5 - from_tooth.to_radians() * radius(c, r)).clamp(0.0, 1.0);
            let on = (40.0..60.0).contains(&radius(c, r));
            [1.0, 1.0, 1.0, if on { flank } else { 0.0 }]
        });
        let ring = blur_teeth(&wheel, &fr, [44.0, 10.0]);
        for (c, r) in (0..128).flat_map(|r| (0..128).map(move |c| (c, r))) {
            let (d, light, cover) = (radius(c, r), img::srgb_decode(ring.get(c, r, 0)), ring.get(c, r, 3));
            if (46.0..58.0).contains(&d) {
                assert!(cover > 0.99 && (light - 0.5).abs() < 0.06, "{d}: {light} {cover}");
            } else if !(43.0..62.0).contains(&d) {
                assert_eq!(cover, 0.0, "{d}");
            }
        }
    }

    #[test]
    fn every_picture_stands_in_the_films_light() {
        let film = Rig::film(COCKPIT.anchor.envelope[2]);
        let own = light([0.0, 0.0], film.lights[0].az);
        for v in [COCKPIT, HOOD] {
            for mut pic in all(&v) {
                let (keys, origin, lit) = (pic.keys, pic.origin, pic.spills.is_empty());
                let stops = if lit {
                    pic.exposure.stops - pic.exposure.room
                } else {
                    STOPS
                };
                let sc = pic.scene();
                let rigs = sc.rigs();
                assert_eq!(rigs.len(), keys.len());
                for (r, key) in rigs.iter().zip(keys) {
                    // The key stands where the dash thinks, and every other lamp keeps its place round it.
                    assert!((r.lights[0].az - key).abs() < 1e-3);
                    assert_eq!(r.lights.len(), own.lights.len());
                    for (light, lamp) in r.lights.iter().zip(&own.lights) {
                        let round = (light.az - r.lights[0].az) - (lamp.az - own.lights[0].az);
                        assert!(round.abs() < 1e-3 && light.power == lamp.power, "{}", light.name);
                    }
                    let aim = [r.target[0] + origin[0], r.target[1] + origin[1]];
                    assert!((aim[0] - AIM[0]).abs() < 1e-3 && (aim[1] - AIM[1]).abs() < 1e-3);
                    assert_eq!(r.exposure, stops);
                }
                // The eye stands over the same point; over a part that turns it would turn with it.
                let eye = sc.eye.map(|[x, y, _]| [x + origin[0], y + origin[1]]);
                assert_eq!(eye.is_some(), lit && keys.len() == STILL.len(), "{}", pic.file);
                assert!(eye.is_none_or(|e| (e[0] - AIM[0]).abs() < 1e-3 && (e[1] - AIM[1]).abs() < 1e-3));
            }
        }
    }

    #[test]
    fn a_picture_is_never_brighter_than_its_render_and_keeps_its_hue_and_order() {
        let steps = 40;
        for mut pic in all(&COCKPIT).into_iter().filter(|p| p.spills.is_empty()) {
            pic.frame = Frame::rect(0.0, 0.0, steps as f32, 1.0);
            let level = |x: usize| x as f32 / (steps - 1) as f32;
            // Rose gold's share of red, green and blue, near enough; up to white in the picture.
            pic.exposure.tint = [1.0, 0.5, 0.25];
            let master = Img::from_fn(steps * MASTER, MASTER, 4, |x, _| {
                let as_rendered = level(x / MASTER) / pic.exposure.room.exp2();
                let [r, g, b] = [1.0, 0.5, 0.25].map(|k| img::srgb_encode(k * as_rendered));
                [r, g, b, 1.0]
            });
            let im = pic.develop(&COCKPIT, &master, whole, 1);
            let seen = |x: usize| {
                let [r, g, b] = [0, 1, 2].map(|c| img::srgb_decode(im.get(x, 0, c)));
                assert!(
                    (g - 0.5 * r).abs() < 6e-3 && (b - 0.25 * r).abs() < 6e-3,
                    "{}",
                    pic.file
                );
                0.2126 * r + 0.7152 * g + 0.0722 * b
            };
            for x in 1..steps {
                let was = level(x) * (0.2126 + 0.7152 * 0.5 + 0.0722 * 0.25);
                assert!(seen(x) < was + 4e-3 && seen(x) > seen(x - 1) - 4e-3, "{} {x}", pic.file);
                assert!(seen(x) < pic.exposure.cap + 4e-3, "{}", pic.file);
            }
        }
    }

    #[test]
    fn metal_that_mirrors_a_lamp_keeps_its_colour_and_no_still_part_is_broadly_bright() {
        // Facets that mirror a lamp 40 times as bright as the white of the picture, over half of a part.
        for (e, tint) in [
            (GOLD, metals::HAND_GOLD_EDGE),
            (BLUE, metals::BLUED),
            (BATON, metals::ROSE),
            (FRAME, [1.0; 3]),
        ] {
            let file = |lamp: f32| tint.map(|t| img::srgb_encode(t * lamp / e.room.exp2()));
            for lamp in [0.05, 0.6, 3.0, 12.0, 40.0] {
                let got = e.of_master(file(lamp));
                for c in 0..3 {
                    let hue = (got[c] / got[0]) / (tint[c] / tint[0]);
                    assert!((hue - 1.0).abs() < 0.02, "{tint:?} {lamp}: {got:?}");
                }
                let y = 0.2126 * got[0] + 0.7152 * got[1] + 0.0722 * got[2];
                assert!(y <= e.cap + 1e-4, "{tint:?} {lamp}: {y}");
            }
        }
        let mut im = Img::from_fn(20, 20, 4, |x, y| {
            let v = img::srgb_encode(if x < 10 { 0.03 } else { 0.10 + 0.012 * y as f32 });
            [v, v, v, 1.0]
        });
        let before = im.clone();
        hold_broad(&mut im, METAL.knee, METAL.broad);
        let lit = |im: &Img, x: usize, y: usize| img::srgb_decode(im.get(x, y, 0));
        let over = (0..400).filter(|n| lit(&im, n % 20, n / 20) > BROAD + 1e-4).count();
        assert!(over <= 20, "{over} px of 400 are over the house level");
        assert_eq!(im.get(3, 3, 0), before.get(3, 3, 0), "the dark side stays");
        assert!(
            (1..20).all(|y| lit(&im, 15, y) > lit(&im, 15, y - 1)),
            "it keeps its order"
        );
        let kept = im.clone();
        hold_broad(&mut im, METAL.knee, 0.30);
        assert_eq!(im.data, kept.data, "what is dark enough stays as it is");
    }

    #[test]
    fn each_bar_of_the_double_baton_is_gold_with_a_block_of_lume_at_its_outer_end() {
        for v in [COCKPIT, HOOD] {
            let ([b0, b1, _], [width, gap]) = (v.baton, v.double);
            let [mut gold, mut lume] = [0, 0];
            for p in parts::double_baton(&v) {
                let corners: Vec<[f32; 2]> = match &p.shape {
                    Shape::Mesh(m) => m.verts.iter().map(|q| [q[0], q[1]]).collect(),
                    Shape::Extrude { outline, .. } => outline.points.clone(),
                    _ => Vec::new(),
                };
                let ends = |i: usize| {
                    let all = corners.iter().map(|c| c[i]);
                    [all.clone().fold(f32::MAX, f32::min), all.fold(f32::MIN, f32::max)]
                };
                let ([x0, x1], [y0, y1]) = (ends(0), ends(1));
                assert!((x1 - x0 - width).abs() < 0.01 && x0.abs().min(x1.abs()) > 0.49 * gap);
                let border = b1 + 2.0 - parts::LUME_DEPTH;
                let [inner, outer] = if p.name.starts_with("inlay") {
                    lume += 1;
                    [border + parts::LUME_SEAM, b1 + 2.0]
                } else {
                    gold += 1;
                    [b0, border]
                };
                assert!((y1 + inner).abs() < 0.01 && (y0 + outer).abs() < 0.01, "{}", p.name);
            }
            assert_eq!([gold, lume], [2, 2]);
            // Its light, glow and all, is the one flash: under 42 px either way.
            let light = all(&v).into_iter().find(|p| p.file.starts_with("inlay"));
            let frame = light.expect("the inlay has its light").frame;
            assert!(frame.w <= 42.0 && frame.h <= 42.0);
        }
    }

    #[test]
    fn the_teeth_fade_into_the_ring_under_them() {
        let [rim, root, inner] = mech::WHEEL;
        let cover = |r: f32| teeth_only(&COCKPIT, 0.0, COCKPIT.piv - r);
        assert_eq!((cover(inner), cover(root - TOOTH_BAND)), (0.0, 0.0));
        assert_eq!((cover(root - 3.0), cover(rim)), (1.0, 1.0));
        // A picture is cut where its pixels lie, whatever its own origin is.
        let mut pic = all(&COCKPIT)
            .into_iter()
            .find(|p| p.file == "wheel_teeth")
            .expect("the teeth are there");
        pic.frame = Frame::rect(0.0, -rim, 1.0, rim - inner);
        let master = Img::from_fn(MASTER, (rim - inner) as usize * MASTER, 4, |_, _| [0.1, 0.1, 0.1, 1.0]);
        let im = pic.develop(&COCKPIT, &master, pic.cut, 0);
        assert_eq!((im.get(0, 4, 3), im.get(0, (rim - inner) as usize - 5, 3)), (1.0, 0.0));
    }

    #[test]
    fn the_wheel_has_its_teeth_and_no_gap_under_them() {
        let radii = |toothed: bool| {
            let p = parts::split_wheel(33.0, toothed);
            let Shape::Mesh(m) = p.shape else { return Vec::new() };
            m.verts
                .iter()
                .map(|q| [q[0].hypot(q[1]), shape::angle(q[0], q[1])])
                .collect::<Vec<_>>()
        };
        let [rim, root, inner] = mech::WHEEL;
        let ends = |q: &[[f32; 2]]| {
            q.iter()
                .fold([f32::MAX, f32::MIN], |b, p| [b[0].min(p[0]), b[1].max(p[0])])
        };
        let ([bare0, bare1], [cut0, cut1]) = (ends(&radii(false)), ends(&radii(true)));
        assert!(
            (bare0 - inner).abs() < 0.1 && (bare1 - root).abs() < 0.1,
            "{bare0} {bare1}"
        );
        assert!((cut0 - inner).abs() < 0.1 && (cut1 - rim).abs() < 0.3, "{cut0} {cut1}");
        // One tooth in every two degrees, and none longer than its pitch.
        assert!(rim - root <= mech::PITCH.to_radians() * root);
        for q in radii(true).iter().filter(|q| q[0] > rim - 1.0) {
            let off = (q[1] / mech::PITCH - (q[1] / mech::PITCH).round()).abs();
            assert!(off < 0.3, "a tooth's top at {}", q[1]);
        }
    }

    #[test]
    fn every_light_is_cut_out_of_its_picture_without_its_lamp() {
        for v in [COCKPIT, HOOD] {
            let mut files = Vec::new();
            for pic in all(&v) {
                let f = pic.frame;
                let master = Img::from_fn(
                    (f.w * MASTER as f32) as usize,
                    (f.h * MASTER as f32) as usize,
                    4,
                    |_, _| {
                        let e = img::srgb_encode(0.5 * LAMP * STOPS.exp2());
                        [e, e, e, 1.0]
                    },
                );
                for s in &pic.spills {
                    files.push(s.file);
                    let q = s.frame;
                    assert!(q.x >= f.x && q.x + q.w <= f.x + f.w, "{}", s.file);
                    assert!(q.y >= f.y && q.y + q.h <= f.y + f.h, "{}", s.file);
                    let im = s.develop(&v, &master, &f);
                    assert_eq!((im.w, im.h), (q.w as usize, q.h as usize), "{}", s.file);
                    let (mut lit, mut dark) = (0, 0);
                    for y in 0..im.h {
                        for x in 0..im.w {
                            let l = img::srgb_decode(im.get(x, y, 0));
                            let at = [q.x + x as f32 + 0.5, q.y + y as f32 + 0.5];
                            if (s.lamp)(&v, at[0], at[1]) {
                                dark += usize::from(l < 0.3);
                            } else {
                                lit += usize::from((l - 0.5).abs() < 0.3);
                            }
                        }
                    }
                    assert!(lit > 0, "{} is black", s.file);
                    assert_eq!(dark > 0, s.file == "spill_shift" || s.file == "spill_red", "{}", s.file);
                }
            }
            assert_eq!(
                files,
                ["spill_shift", "spill_red", "spill_lens", "spill_inlay", "spill_lume"]
            );
        }
    }

    #[test]
    fn a_silhouette_is_black_soft_and_no_darker_than_a_shadow() {
        let disc = Img::from_fn(40, 40, 4, |x, y| {
            let on = (x as f32 - 19.5).hypot(y as f32 - 19.5) < 10.0;
            [1.0, 1.0, 1.0, f32::from(u8::from(on))]
        });
        let s = silhouette(&disc, 1.8, 0);
        assert_eq!(s.get(19, 19, 0), 0.0);
        assert!((s.get(19, 19, 3) - 0.62).abs() < 1e-3);
        assert!(s.get(0, 0, 3) < 1e-3);
        let edge = s.get(29, 19, 3);
        assert!(edge > 0.1 && edge < 0.5, "{edge}");
        // A part as wide as its picture needs a wider one for its shadow to run out in.
        let bar = Img::from_fn(12, 30, 4, |_, _| [1.0; 4]);
        let wide = silhouette(&bar, 2.3, 4);
        assert_eq!((wide.w, wide.h), (20, 30));
        assert!(wide.get(0, 15, 3) < 0.05, "{}", wide.get(0, 15, 3));
        assert!((wide.get(10, 15, 3) - 0.62).abs() < 0.02);
    }
}
