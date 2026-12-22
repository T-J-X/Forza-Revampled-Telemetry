//! RattrapanteSector's bespoke assets (`assets/clusters/rattrapante_sector/`, ledger
//! `assets/clusters/rattrapante_sector/ASSETS.md`), set `rattrapante_sector`, plate v2: the
//! geometry of board v3 (R0 PASS, Lead · Design 2026-12-16; board, look tests and references in
//! `D:\FH6\dashes\rattrapante_sector\`), built as real watch hardware.
//!
//! The dash is a split-seconds chronograph sector: the hands turn round a pivot hidden 640 px
//! under the cockpit anchor (644 in the hood) over a ±55 degree fan; 12 o'clock is the live shift
//! point and +20 degrees the limiter.
//!
//! - **ComfyUI ([`ply`]):** thin-ply carbon, the dash's bespoke texture: the movement's main plate
//!   and the chapter track are milled from it, the sector up to the limiter from red-dyed plies.
//! - **Blender, one plate per view:** everything that stands still, over the envelope at 1:1: the
//!   stepped titanium rail, the chapter track, the rose-gold double baton at 12 o'clock with two
//!   black channels for its inlay light, the limiter's steel stop and, in the cockpit, the pearled
//!   floor and the main plate, with the shadows that the parts above throw on them.
//! - **Blender, sprites, in the same studio:** what moves or lies over something that moves: the
//!   hands, one applied baton (the dash sets one per 1,000 rpm of the car's own scale), the gear
//!   lens's setting and what its sapphire reflects, and in the cockpit the chronograph wheel, the
//!   split-seconds wheel, both clamp levers, the column wheel with its screw and the bridge.
//!
//! A part that stands still is rendered for the key light at rest (−135 degrees) and at the ends
//! of the virtual light's swing (−160, −110). A part that turns is rendered for five keys 30
//! degrees apart in its own frame, and the dash cross-fades the two nearest to where the light is
//! for its present turn. Hand, baton, lens and wheel frames are relative to the pivot, the column
//! wheel's to its centre, the others to the anchor; `clusters/rattrapante_sector/geom.rs` holds
//! the same frames.
//!
//! The studio is a ring of five strips 32 degrees up: machined chamfers lean 29 degrees, so each
//! one mirrors a strip and draws as a thin bright edge, while the flats see only a dim sheet and
//! stay dark. Masters render three stops down in 16 bits and are graded on a shoulder ([`Grade`]).
//!
//! The lights are the dash's own draws, but what they do to the hardware is rendered: the track,
//! the inlay, the lume and the sapphire's bevel burn as lamps in a dark studio, and the light they
//! throw on the metal round them ships as grey pictures ([`Spill`]) that the dash tints.
//!
//! Not here: the printed railway, the rpm ticks and numerals (scaled to the car), every light
//! (build-up, shift, limiter, coach band, inlay), the gear, the speed and the shot group: all are the
//! dash's own draws. A part that moves brings the soft picture of its shadow, which the dash throws.
//!
//! `cargo run --release -p asset-forge -- --masters rattrapante_sector build --set rattrapante_sector`
//! (local card, under the local GPU lock). The cluster draws its vector hardware when the files
//! are missing.
mod metals;
mod parts;
mod ply;
mod shape;

use crate::ctx::Ctx;
use crate::error::{io_err, tool_err, Result};
use crate::hero::frame::{self, Frame};
use crate::hero::part::Part;
use crate::hero::rig::{Light, Rig};
use crate::hero::{Passes, Scene};
use crate::img::{self, Img};
use parts::{mech, Side, LIMIT};
use ply::PlyMap;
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
/// The studio's exposure, in stops: real metal colours, so that only what mirrors a lamp is bright.
const STOPS: f32 = -3.0;
/// What a polished edge shows of a lamp is up to three times as bright as white at [`STOPS`], and
/// rose gold that clips turns yellow. So the masters of bright metal are exposed this many stops
/// lower, and their [`Grade`] makes up for it.
const HEADROOM: f32 = 2.0;
/// How strong a lamp burns: just under white in a master.
const LAMP: f32 = 7.0;

/// One view's geometry, in 4K px (board v3 `VIEWS`).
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
    baton: [790.0, 822.0, 14.0],
    double: [9.0, 7.0],
    lens: [500.0, 740.0, 13.0],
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
    baton: [762.0, 792.0, 12.0],
    double: [8.0, 6.0],
    lens: [516.0, 712.0, 13.0],
    tip: 812.0,
    root: 444.0,
    count: [-385.0, 112.0],
    mech: false,
};

/// The dash's studio, `span` px wide, its key at azimuth `key`, aimed at `aim`.
fn studio(span: f32, key: f32, aim: [f32; 2]) -> Rig {
    // Name, azimuth from the key, elevation, distance, size (the last two in spans), power and
    // colour. The ring first (its gaps lie where no baton of the fan mirrors two of them), then a
    // dim sheet and a dimmer fill overhead for the flats. `ring5` fills the gap at the top of the
    // rail, dimly.
    type Lamp = (&'static str, f32, f32, f32, [f32; 2], f32, [f32; 3]);
    const LAMPS: [Lamp; 9] = [
        ("key", 0.0, 38.0, 2.2, [0.35, 0.35], 0.8, [1.0, 0.97, 0.92]),
        ("ring0", 5.0, 32.0, 1.7, [1.2, 0.30], 0.55, [1.0, 0.98, 0.94]),
        ("ring1", 78.0, 32.0, 1.7, [1.0, 0.20], 0.22, [1.0, 0.97, 0.92]),
        ("ring2", 150.0, 31.0, 1.7, [0.9, 0.14], 0.13, [0.88, 0.94, 1.0]),
        ("ring3", 215.0, 31.0, 1.7, [0.9, 0.14], 0.17, [0.84, 0.92, 1.0]),
        ("ring4", 293.0, 32.0, 1.7, [1.5, 0.18], 0.27, [0.94, 0.97, 1.0]),
        ("ring5", 45.0, 32.0, 1.7, [0.9, 0.20], 0.10, [1.0, 0.98, 0.95]),
        ("sheet", 8.13, 68.96, 1.393, [0.9, 0.7], 0.12, [1.0, 0.99, 0.97]),
        ("fill", 206.57, 78.10, 1.533, [0.7, 0.3], 0.02, [1.0, 0.97, 0.93]),
    ];
    let lights = LAMPS
        .iter()
        .map(|&(name, az, el, dist, size, power, color)| Light {
            name,
            az: key + az,
            el,
            dist: dist * span,
            size: size.map(|s| s * span),
            power,
            color,
            strip: name.starts_with("ring"),
        })
        .collect();
    Rig {
        lights,
        hdri: 0.05,
        hdri_rot: key,
        target: [aim[0], aim[1], 0.0],
        exposure: STOPS,
    }
}

/// How highlights roll off, in linear luminance.
#[derive(Clone, Copy)]
enum Shoulder {
    /// From `knee` to under `cap` in their brightest channel, whatever lies round them: rose gold
    /// stays rose gold where its luminance alone would clip the red and turn it yellow.
    Even { knee: f32, cap: f32 },
    /// From `knee`, by how far they outshine the lit metal round them: a broad band or an even edge
    /// stays under `even`, and only a small hot spot on it goes on towards `spot`.
    Glints { knee: f32, even: f32, spot: f32 },
}

impl Shoulder {
    /// Rolls off the highlights of `im`, which holds linear light. A colour keeps its hue.
    fn roll_off(self, im: &mut Img) {
        // From `knee` to under `cap` in the brightest channel.
        let bend = |px: &mut [f32], knee: f32, cap: f32| {
            let top = px[0].max(px[1]).max(px[2]);
            if top > knee {
                let bent = knee + (cap - knee) * (1.0 - (-(top - knee) / (cap - knee)).exp());
                px.iter_mut().take(3).for_each(|p| *p *= bent / top);
            }
        };
        let luma = |px: &[f32]| 0.2126 * px[0] + 0.7152 * px[1] + 0.0722 * px[2];
        match self {
            Shoulder::Even { knee, cap } => {
                im.data.chunks_exact_mut(4).for_each(|px| bend(px, knee, cap));
            }
            Shoulder::Glints { knee, even, spot } => {
                let small = 1.0 / (spot - knee);
                let broad = 1.0 / (even - knee) - small;
                // The light over the knee, and that light weighted by itself: blurred, one over the
                // other is how bright the lit metal nearby is.
                let lit = Img::from_fn(im.w, im.h, 2, |x, y| {
                    let px = [0, 1, 2, 3].map(|c| im.get(x, y, c));
                    let over = (luma(&px) - knee).max(0.0) * px[3];
                    [over, over * (luma(&px) - knee), 0.0, 0.0]
                });
                let near = soften(&lit, 4.0 * MASTER as f32);
                for (px, near) in im.data.chunks_exact_mut(4).zip(near.data.chunks_exact(2)) {
                    let over = luma(px) - knee;
                    if over > 0.0 {
                        let mean = if near[0] > 1e-9 { near[1] / near[0] } else { over };
                        let bent = knee + over / (1.0 + small * over + broad * mean);
                        px.iter_mut().take(3).for_each(|p| *p *= bent / (knee + over));
                    }
                    // No channel clips, so gold stays gold.
                    bend(px, 0.75, 1.0);
                }
            }
        }
    }

    /// What it does, for the ledger.
    fn describe(self) -> String {
        match self {
            Shoulder::Even { knee, cap } => format!("highlights rolled off from {knee} to under {cap}"),
            Shoulder::Glints { knee, even, spot } => {
                format!("highlights rolled off from {knee}: even ones under {even}, hot spots under {spot}")
            }
        }
    }
}

/// How a master becomes its runtime picture: exposure, the shoulder its highlights roll off on,
/// and what happens to its colour at an anchor-relative point.
#[derive(Clone, Copy)]
struct Grade {
    /// The exposure of its master, in stops.
    stops: f32,
    /// How bright the picture is, over the studio at [`STOPS`].
    gain: f32,
    shoulder: Shoulder,
    tint: fn(&View, f32, f32) -> [f32; 3],
}

/// Hardware that stands still, on Lead · Design's terms for a part that copies a photo of the real
/// thing (2026-12-22): its base at most 0.30, its highlights at most 0.75. The dash's face light
/// dims it from there.
const HARDWARE: Grade = Grade {
    stops: STOPS - HEADROOM,
    gain: 2.2,
    shoulder: Shoulder::Glints {
        knee: 0.20,
        even: 0.42,
        spot: 0.75,
    },
    tint: |_, _, _| [1.0; 3],
};
/// The batons' rose gold, over [`HARDWARE`]'s exposure: on the real dial (reference 06) the gold
/// stands out of the metal round it.
const GOLD: f32 = 1.8;
/// The hands: they turn every frame, and they are what is read.
const HANDS: Grade = Grade {
    gain: 3.0,
    shoulder: Shoulder::Even { knee: 0.45, cap: 0.95 },
    ..HARDWARE
};
/// The split-seconds hand's blued steel is too dark to clip.
const BLUED: Grade = Grade { stops: STOPS, ..HANDS };
/// What the sapphire reflects lies over the gear, so it stays faint.
const GLASS: Grade = Grade {
    stops: STOPS,
    gain: 1.0,
    shoulder: Shoulder::Even { knee: 0.02, cap: 0.05 },
    ..HARDWARE
};

/// The sector from the shift point to the limiter: a material holds no colour for its plies, so
/// the dye goes on here, up to the stop that lies across the sector's end.
fn dye(v: &View, x: f32, y: f32) -> [f32; 3] {
    const RED: [f32; 3] = [0.62, 0.035, 0.030];
    let y = y - v.piv;
    let (r, a) = (x.hypot(y), shape::angle(x, y));
    let end = LIMIT - (2.3 / r).to_degrees();
    if r > v.track[0] && r < v.track[1] && a > 0.05 && a < end {
        RED
    } else {
        [1.0; 3]
    }
}

/// The plate's colour: the red sector's dye, and the double baton as bright as the single ones.
fn dial(v: &View, x: f32, y: f32) -> [f32; 3] {
    let up = v.piv - y;
    let half = v.double[0] + 0.5 * v.double[1] + 1.0;
    if x.abs() < half && up > v.baton[0] - 1.0 && up < v.track[0] - 2.6 {
        [GOLD; 3]
    } else {
        dye(v, x, y)
    }
}

/// The bridge runs on under the envelope's edge: its light dies away before it, so no line ends
/// there.
fn run_out(_: &View, _: f32, y: f32) -> [f32; 3] {
    [1.0 - shape::ease(226.0, 240.0, y); 3]
}

impl Grade {
    /// The runtime picture of `master`, whose pixels lie at `at(column, row)` (anchor-relative px).
    fn develop(&self, v: &View, master: &Img, at: impl Fn(usize, usize) -> [f32; 2]) -> Img {
        let mut im = master.to_channels(4);
        let gain = self.gain * (STOPS - self.stops).exp2();
        for (n, px) in im.data.chunks_exact_mut(4).enumerate() {
            let [x, y] = at(n % master.w, n / master.w);
            for (p, t) in px.iter_mut().zip((self.tint)(v, x, y)) {
                *p = img::srgb_decode(*p) * gain * t;
            }
        }
        self.shoulder.roll_off(&mut im);
        for px in im.data.chunks_exact_mut(4) {
            px.iter_mut().take(3).for_each(|p| *p = img::srgb_encode(*p));
        }
        img::box_down(&im, MASTER)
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
    grade: Grade,
    /// The radius over which its shadow blurs, for a part whose shadow moves with it.
    shadow: Option<f32>,
    /// The radius its teeth stand on and their pitch (degrees), for a wheel that can turn faster
    /// than the eye follows ([`blur_teeth`]).
    teeth: Option<[f32; 2]>,
    /// The lights to cut out of it, for a picture whose lamps burn; empty for a lit one.
    spills: Vec<Spill>,
    parts: Vec<Part>,
}

/// The pictures of one view.
fn pictures(v: &View, map: &PlyMap) -> Vec<Picture> {
    let pivot = [0.0, v.piv];
    let span = |r0: f32, r1: f32, half: f32| Frame::rect(-half, -r1, 2.0 * half, r1 - r0);
    let mut out = vec![plate(v, map)];
    let mut own = |file: &str, what, frame, keys, grade, shadow, parts| {
        out.push(Picture {
            file: format!("{file}_{}", v.tag),
            what,
            frame,
            origin: pivot,
            keys,
            grade,
            shadow,
            teeth: None,
            spills: Vec::new(),
            parts,
        });
    };
    let [b0, b1, bw] = v.baton;
    own(
        "baton",
        "one applied rose-gold baton at 12 o'clock: a satin flat between polished bevels",
        span(b0 - 4.0, b1 + 4.0, 0.5 * bw + 4.0),
        &TURNING,
        Grade {
            gain: GOLD * HARDWARE.gain,
            ..HARDWARE
        },
        None,
        vec![parts::baton(v)],
    );
    let hand = |half: f32| span(v.root - 4.0, v.tip + 6.0, half);
    own(
        "hand",
        "the main hand at 12 o'clock: a rose-gold lance, bevels polished, its slot filled with lume",
        hand(16.0),
        &TURNING,
        HANDS,
        Some(1.7),
        parts::main_hand(v),
    );
    own(
        "split",
        "the split-seconds hand at 12 o'clock: blued steel, two facets",
        hand(6.0),
        &TURNING,
        BLUED,
        Some(1.2),
        vec![parts::split_hand(v)],
    );
    let lens = if v.mech {
        Frame::rect(-182.0, -752.0, 364.0, 280.0)
    } else {
        Frame::rect(-176.0, -724.0, 352.0, 236.0)
    };
    own(
        "setting",
        "the polished titanium setting of the gear's sapphire, over the hands",
        lens,
        &STILL,
        HARDWARE,
        None,
        vec![parts::lens_setting(v)],
    );
    own(
        "crystal",
        "what the gear's sapphire reflects, on black (the dash adds it)",
        lens,
        &STILL,
        GLASS,
        None,
        vec![parts::crystal(v)],
    );
    if v.mech {
        out.extend(movement(v));
    }
    out.extend(lamps(v, map, lens));
    out
}

/// The dial, the double baton and the main hand with their lamps burning and the studio dark.
/// `lens` is the frame of the sapphire's setting.
fn lamps(v: &View, map: &PlyMap, lens: Frame) -> Vec<Picture> {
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
        // The lamps are the only light, and [`LAMP`] is set for this exposure.
        grade: Grade {
            stops: STOPS,
            ..HARDWARE
        },
        shadow: None,
        teeth: None,
        spills,
        parts,
    };
    let baton = Frame::rect(-18.0, -b1 - 8.0, 36.0, b1 - b0 + 12.0);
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
            parts::lit_dial(v, map),
        ),
        picture(
            "inlay",
            "the inlay light",
            baton,
            vec![own(
                "spill_inlay",
                "the light in the double baton's channels and on their walls",
                baton,
            )],
            parts::lit_baton(v),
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

/// What the track holds back of the light under it, as black over it: its borders, and the darker
/// of its plies. Pivot-relative, from the build-up's start to the limiter.
fn track_shade(v: &View, map: &PlyMap) -> Result<(Frame, Img)> {
    let ply = img::load(&map.colour)?;
    let [ri, ro] = v.track;
    let (top, foot) = ((ro + 4.0).ceil(), (ri * (LIMIT + 4.0).to_radians().cos() - 6.0).floor());
    let fr = Frame::rect(-140.0, -top, 460.0, top - foot);
    let k = ply.w as f32 / map.tile;
    let at = |x: f32, y: f32| {
        let q = |p: f32, corner: f32, n: usize| (((p - corner) * k) as usize).min(n - 1);
        ply.get(q(x, map.corner[0], ply.w), q(y + v.piv, map.corner[1], ply.h), 0)
    };
    let (w, h) = (fr.w as usize, fr.h as usize);
    let px = |n: usize| n as f32 + 0.5;
    let band: Vec<f32> = (0..w * h)
        .map(|n| [fr.x + px(n % w), fr.y + px(n / w)])
        .filter(|[x, y]| (ri..ro).contains(&x.hypot(*y)))
        .map(|[x, y]| at(x, y))
        .collect();
    let mean = (band.iter().sum::<f32>() / band.len().max(1) as f32).max(1e-3);
    let im = Img::from_fn(w * MASTER, h * MASTER, 4, |c, r| {
        let [x, y] = [fr.x + px(c) / MASTER as f32, fr.y + px(r) / MASTER as f32];
        let t = (x.hypot(y) - ri) / (ro - ri);
        if !(-0.1..=1.1).contains(&t) {
            return [0.0; 4];
        }
        let border = 1.0 - 0.55 * (2.0 * t.clamp(0.0, 1.0) - 1.0).abs().powf(2.2);
        let ply = (0.90 + 0.20 * (at(x, y) - mean) / mean).clamp(0.66, 1.06);
        [0.0, 0.0, 0.0, 1.0 - (border * ply).min(1.0)]
    });
    Ok((fr, img::box_down(&im, MASTER)))
}

/// The plate of a view: what stands still, and black under every moving part.
fn plate(v: &View, map: &PlyMap) -> Picture {
    let pivot = [0.0, v.piv];
    let mut fan = vec![parts::rail(v)];
    fan.extend(parts::track(v, map));
    fan.extend(parts::double_baton(v));
    fan.push(parts::limiter_stop(v));
    let mut all = parts::set_down(fan, 0.0, pivot);
    all.push(parts::counter(v));
    if v.mech {
        all.extend(parts::main_plate(map));
        // Parts with a picture of their own that lies over these pixels: here for their shadows.
        all.extend(parts::set_down(vec![parts::lens_setting(v)], 0.0, pivot));
        all.extend(
            parts::set_down(parts::chrono_wheel(40.0), 0.0, pivot)
                .into_iter()
                .take(1),
        );
        all.push(parts::column_caster());
        all.extend(parts::bridge());
    }
    Picture {
        file: format!("plate_{}", v.tag),
        what: if v.mech {
            "all that stands still in the cockpit: titanium rail, thin-ply carbon track with its red sector, rose-gold double baton, limiter stop, shift counter, pearled floor, thin-ply carbon main plate"
        } else {
            "all that stands still on the hood: titanium rail, thin-ply carbon track with its red sector, rose-gold double baton, limiter stop, shift counter"
        },
        frame: Frame::envelope(v.anchor),
        origin: [0.0, 0.0],
        keys: &STILL,
        grade: Grade { tint: dial, ..HARDWARE },
        shadow: None,
        teeth: None,
        spills: Vec::new(),
        parts: all,
    }
}

/// The cockpit's movement.
fn movement(v: &View) -> Vec<Picture> {
    let pivot = [0.0, v.piv];
    let [cx, cy, _] = mech::COLUMN;
    let of = |file: &str, what, frame, origin, keys, shadow, parts| Picture {
        file: file.into(),
        what,
        frame,
        origin,
        keys,
        grade: HARDWARE,
        shadow,
        teeth: None,
        spills: Vec::new(),
        parts,
    };
    let mut bridge = of(
        "bridge",
        "the bridge along the bottom, over the hands' roots, with four blued screws",
        Frame::rect(-396.0, 208.0, 792.0, 32.0),
        [0.0, 0.0],
        &STILL,
        None,
        parts::bridge(),
    );
    bridge.grade.tint = run_out;
    let mut chrono = of(
        "wheel_chrono",
        "the gilt chronograph wheel's rim (one tooth is 1.2 degrees)",
        Frame::rect(-176.0, -446.0, 352.0, 58.0),
        pivot,
        &STILL,
        None,
        // It ends under the bridge.
        parts::chrono_wheel(22.8),
    );
    chrono.teeth = Some([mech::GILT[1], mech::PITCH[1]]);
    let mut split = of(
        "wheel_split",
        "the split-seconds wheel: rubies in rose-gold chatons and screws on its spokes (the picture repeats every 45 degrees)",
        Frame::rect(-388.0, -486.0, 776.0, 248.0),
        pivot,
        &TURNING,
        Some(1.8),
        parts::split_wheel(53.0),
    );
    split.teeth = Some([mech::LAND[1], mech::PITCH[0]]);
    vec![
        chrono,
        split,
        of(
            "lever_l",
            "the left clamp lever, closed, its beak at the column wheel",
            Frame::rect(-292.0, 126.0, 168.0, 80.0),
            [0.0, 0.0],
            &STILL,
            Some(1.2),
            parts::lever(Side::Left),
        ),
        of(
            "lever_r",
            "the right clamp lever, closed",
            Frame::rect(124.0, 124.0, 208.0, 104.0),
            [0.0, 0.0],
            &STILL,
            Some(1.2),
            parts::lever(Side::Right),
        ),
        of(
            "column_wheel",
            "the column wheel: 14 ratchet teeth, seven columns",
            Frame::square(0.0, 0.0, 76.0),
            [cx, cy],
            &TURNING,
            None,
            parts::column_wheel(),
        ),
        of(
            "column_screw",
            "the column wheel's blued screw, which stands still",
            Frame::square(0.0, 0.0, 28.0),
            [cx, cy],
            &STILL,
            None,
            parts::column_screw(),
        ),
        bridge,
    ]
}

impl Picture {
    /// The lit scene. Every picture stands in the same studio, wherever its own origin is.
    fn scene(&mut self, v: &View) -> Scene {
        let frame = self.frame.scaled(MASTER as f32);
        let mut sc = Scene::new(&format!("rattrapante_v2_{}", self.file), frame);
        let aim = [-self.origin[0], -40.0 - self.origin[1]];
        sc.rig = studio(v.anchor.envelope[2], self.keys[0], aim);
        sc.rig.exposure = self.grade.stops;
        sc.swing = self.keys[1..].to_vec();
        sc.samples = SAMPLES;
        sc.passes = Passes {
            swing: true,
            emission: !self.spills.is_empty(),
            ..Passes::BEAUTY
        };
        sc.parts = std::mem::take(&mut self.parts);
        sc
    }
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

/// The soft black silhouette of `im`, for the shadow it throws while it moves.
fn silhouette(im: &Img, blur: f32) -> Img {
    const DARK: f32 = 0.62;
    let alpha = Img::from_fn(im.w, im.h, 1, |x, y| [im.get(x, y, 3), 0.0, 0.0, 0.0]);
    let soft = soften(&alpha, blur);
    Img::from_fn(im.w, im.h, 4, |x, y| [0.0, 0.0, 0.0, DARK * soft.get(x, y, 0)])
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

/// Adds a ±0.5 LSB triangular dither to the colour channels (encoded, 0..1) before the 8-bit
/// quantise, so a soft roll-off does not band. Deterministic per pixel and `seed`.
fn dither(im: &mut Img, seed: u32) {
    let c = im.c;
    for (n, px) in im.data.chunks_exact_mut(c).enumerate() {
        for (ch, v) in px.iter_mut().take(3).enumerate() {
            let h = |k: u32| {
                let mut x =
                    (n as u32).wrapping_mul(0x9E37_79B9) ^ seed.wrapping_mul(0x85EB_CA6B) ^ k.wrapping_mul(0xC2B2_AE35);
                x ^= x >> 16;
                x = x.wrapping_mul(0x7FEB_352D);
                x ^= x >> 15;
                x = x.wrapping_mul(0x846C_A68B);
                x ^= x >> 16;
                x as f32 / u32::MAX as f32
            };
            let t = h(2 * ch as u32) + h(2 * ch as u32 + 1) - 1.0;
            *v = (*v + t * 0.5 / 255.0).clamp(0.0, 1.0);
        }
    }
}

/// Renders `pic`, writes its runtime files into the repo and adds their ledger rows.
fn keep(ctx: &Ctx, v: &View, mut pic: Picture, scratch: &std::path::Path, rows: &mut Vec<String>) -> Result<()> {
    let sc = pic.scene(v);
    println!(
        "  blender {} ({} parts, {} keys)",
        pic.file,
        sc.parts.len(),
        pic.keys.len()
    );
    let out = sc.render(&ctx.paths, &scratch.join(&pic.file))?;
    let (fr, g) = (pic.frame, pic.grade);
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
    if !pic.spills.is_empty() {
        let path = out
            .emission
            .ok_or_else(|| tool_err("blender", format!("{}: no emission pass", pic.file)))?;
        let master = img::load(&path)?;
        for (i, s) in pic.spills.iter().enumerate() {
            let mut im = s.develop(v, &master, &fr);
            dither(&mut im, i as u32);
            let how = format!(
                "blender:hero (Cycles {SAMPLES} samples, seed 0, master `D:\\FH6\\dashes\\rattrapante_sector\\masters\\hero_{}\\emission.png` at {MASTER}x, channel {}, frame ({:.0}, {:.0}) {:.0}x{:.0} px; 1 is the lamp's own face, dithered)",
                sc.name, s.channel, s.frame.x, s.frame.y, s.frame.w, s.frame.h
            );
            row(&format!("{}_{}.png", s.file, v.tag), &im, &how, s.what)?;
        }
        return Ok(());
    }
    for (i, (path, key)) in out.beauty.iter().zip(pic.keys).enumerate() {
        let master = img::load(path)?;
        let mut im = g.develop(v, &master, |c, r| {
            let px = |n: usize| (n as f32 + 0.5) / MASTER as f32;
            [fr.x + px(c) + pic.origin[0], fr.y + px(r) + pic.origin[1]]
        });
        if let (0, Some(blur)) = (i, pic.shadow) {
            row(
                &format!("{}_shadow.png", pic.file),
                &silhouette(&im, blur),
                &format!("the alpha of `{}_k0.png`, blurred {blur} px", pic.file),
                "its shadow, thrown away from the light while it moves",
            )?;
        }
        if let Some(teeth) = pic.teeth {
            let mut ring = blur_teeth(&im, &fr, teeth);
            dither(&mut ring, i as u32);
            row(
                &format!("{}_teeth_k{i}.png", pic.file),
                &ring,
                &format!(
                    "the teeth of `{}_k{i}.png` averaged over their pitch, {}°",
                    pic.file, teeth[1]
                ),
                "its teeth when they pass faster than the eye follows",
            )?;
        }
        dither(&mut im, i as u32);
        let how = format!(
            "blender:hero (Cycles {SAMPLES} samples, seed 0, master `D:\\FH6\\dashes\\rattrapante_sector\\masters\\hero_{}\\beauty_{i}.png` at {MASTER}x, frame ({:.0}, {:.0}) {:.0}x{:.0} px, key {key:.0}°; exposure x{}, {}, dithered)",
            sc.name, fr.x, fr.y, fr.w, fr.h, g.gain, g.shoulder.describe()
        );
        row(&format!("{}_k{i}.png", pic.file), &im, &how, pic.what)?;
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
        let map = ply::make(&ctx.paths, &v, &scratch.join("ply"))?;
        for pic in pictures(&v, &map) {
            keep(ctx, &v, pic, &scratch, &mut rows)?;
        }
        let (fr, im) = track_shade(&v, &map)?;
        let name = format!("track_shade_{}.png", v.tag);
        let bytes = img::save_png(&im, &ctx.abs(&format!("{DIR}/{name}")), false, true)?;
        rows.push(format!(
            "| `{name}` | black, straight alpha | {}x{} | {} KB | computed from the ply map, frame ({:.0}, {:.0}) {:.0}x{:.0} px | MIT (asset-forge) | what the track holds back of the light under it: its borders and its darker plies |",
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
        "# RattrapanteSector assets\n\nBuilt by `cargo run --release -p asset-forge -- --masters rattrapante_sector build --set rattrapante_sector` (recipe `tools/asset-forge/src/recipes/rattrapante_sector.rs`, plate v2 on board v3's geometry). Each plate covers its view's envelope at 1:1 (cockpit 1440x560 from (-720, -320), hood 1760x400 from (-880, -220), anchor-relative px; the hands' pivot is 640 px under the cockpit anchor and 644 under the hood's). Hand, split, baton, setting, crystal and wheel frames are relative to the pivot with 12 o'clock up, the column wheel's to its centre, the others to the anchor. `_k0` to `_k2` are the key light at rest and at the ends of its swing; the five of a part that turns are 30 degrees apart. The cluster draws its vector hardware when the files are missing.\n\nThe thin-ply carbon of the plates is the dash's ComfyUI texture: SDXL over a computed ply layout, 4x upscaled (masters `rattrapante_ply_cockpit` and `rattrapante_ply_hood` in `D:\\FH6\\dashes\\rattrapante_sector\\masters\\`); Blender lights it, so it ships inside the plates.\n\n| File | Kind | Size | Bytes | Generator (recipe + seed) | Licence | Used for |\n|---|---|---|---|---|---|---|\n",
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
    use crate::hero::part::Shape;
    use std::path::Path;

    fn all(v: &View) -> Vec<Picture> {
        pictures(v, &PlyMap::at(v, Path::new("ply"), String::new()))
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
                assert!(!pic.parts.is_empty(), "{}", pic.file);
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
    fn every_part_lies_in_its_frame() {
        for v in [COCKPIT, HOOD] {
            // A picture of lamps is a cut-out of the dial: its parts run on past it.
            for pic in all(&v).into_iter().filter(|p| p.spills.is_empty()) {
                let f = pic.frame;
                for p in &pic.parts {
                    let Some([x0, y0, x1, y1]) = bounds(p) else { continue };
                    // Wheels run out of the bottom of theirs, under the bridge; so do the hands.
                    assert!(x0 >= f.x && x1 <= f.x + f.w, "{} {} {x0} {x1}", pic.file, p.name);
                    assert!(y0 >= f.y && y0 < f.y + f.h, "{} {} {y0} {y1}", pic.file, p.name);
                }
            }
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
            ("wheel_chrono", 3),
            ("wheel_split", 5),
            ("lever_l", 3),
            ("lever_r", 3),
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
    fn the_studio_turns_with_the_key_and_aims_at_one_point() {
        for v in [COCKPIT, HOOD] {
            for mut pic in all(&v) {
                let keys = pic.keys;
                let origin = pic.origin;
                let sc = pic.scene(&v);
                let rigs = sc.rigs();
                assert_eq!(rigs.len(), keys.len());
                for (r, key) in rigs.iter().zip(keys) {
                    assert!((r.lights[0].az - key).abs() < 1e-3);
                    // The sheet and the ring keep their places round the key.
                    assert!((r.lights[2].az - key - 78.0).abs() < 1e-3);
                    assert!((r.target[0] + origin[0]).abs() < 1e-3);
                    assert!((r.target[1] + origin[1] + 40.0).abs() < 1e-3);
                }
            }
        }
    }

    /// A picture of one warm hue, as bright as `level` says, developed by `grade`; its luminance at
    /// a pixel, once its hue has been checked.
    fn developed(
        grade: Grade,
        w: usize,
        h: usize,
        level: impl Fn(usize, usize) -> f32,
    ) -> impl Fn(usize, usize) -> f32 {
        let master = Img::from_fn(w, h, 4, |x, y| {
            let [r, g, b] = [1.0, 0.5, 0.25].map(|k| img::srgb_encode(k * level(x, y)));
            [r, g, b, 1.0]
        });
        let im = grade.develop(&COCKPIT, &master, |_, _| [0.0, 0.0]);
        assert_eq!((im.w, im.h), (w / MASTER, h / MASTER));
        move |x, y| {
            let [r, g, b] = [0, 1, 2].map(|c| img::srgb_decode(im.get(x, y, c)));
            assert!((g - 0.5 * r).abs() < 2e-3 && (b - 0.25 * r).abs() < 2e-3);
            0.2126 * r + 0.7152 * g + 0.0722 * b
        }
    }

    #[test]
    fn a_grade_keeps_hue_and_order_and_stays_under_its_cap() {
        let live = developed(HANDS, 8, 2, |x, _| x as f32 / 7.0);
        let still = developed(HARDWARE, 80, 40, |x, _| x as f32 / 79.0);
        for x in 1..4 {
            assert!(live(x, 0) > live(x - 1, 0) && live(x, 0) < 0.60);
        }
        for x in 1..40 {
            assert!(
                still(x, 10) > still(x - 1, 10) && still(x, 10) < 0.42,
                "{}",
                still(x, 10)
            );
        }
    }

    #[test]
    fn only_a_small_hot_spot_outshines_an_even_highlight() {
        let even = developed(HARDWARE, 80, 80, |_, _| 1.0);
        assert!(even(20, 20) < 0.42, "{}", even(20, 20));
        let spot = developed(HARDWARE, 80, 80, |x, y| {
            let near = (x as f32 - 39.5).hypot(y as f32 - 39.5) < 2.5;
            if near {
                1.0
            } else {
                0.2
            }
        });
        assert!(spot(20, 20) > 1.15 * even(20, 20), "{}", spot(20, 20));
        assert!(spot(20, 20) < 0.75 && spot(5, 5) < 0.42);
    }

    #[test]
    fn every_baton_has_a_long_bevel_that_mirrors_a_strip() {
        // A bevel at slope 0.55 mirrors the ring; its azimuth there is that of its own normal.
        for key in STILL {
            for tenth in -550..=0 {
                let turn = tenth as f32 / 10.0;
                let lit = [turn, turn + 180.0].into_iter().any(|az| {
                    studio(1.0, key, [0.0, 0.0]).lights.iter().filter(|l| l.strip).any(|l| {
                        let reach = (0.5 * l.size[0] / l.dist).atan().to_degrees();
                        ((az - l.az + 540.0).rem_euclid(360.0) - 180.0).abs() <= reach + 3.0
                    })
                });
                assert!(
                    lit || (key == -110.0 && turn < -47.0),
                    "a baton at {turn} under {key} is dark"
                );
            }
        }
    }

    #[test]
    fn the_double_baton_is_as_bright_as_the_single_ones() {
        for v in [COCKPIT, HOOD] {
            let at = |x: f32, r: f32| dial(&v, x, v.piv - r)[0];
            let mid = 0.5 * (v.baton[0] + v.baton[1]);
            assert_eq!(at(0.5 * (v.double[0] + v.double[1]), mid), GOLD);
            assert_eq!(at(0.0, v.track[0] + 2.0), 1.0);
            assert_eq!(at(20.0, mid), 1.0);
        }
    }

    #[test]
    fn only_the_red_sector_is_dyed() {
        for v in [COCKPIT, HOOD] {
            let mid = 0.5 * (v.track[0] + v.track[1]);
            let at = |r: f32, a: f32| {
                let [x, y] = shape::polar(r, a);
                dye(&v, x, y + v.piv)
            };
            assert!(at(mid, 10.0)[1] < 0.1);
            for plain in [at(mid, -1.0), at(mid, LIMIT), at(mid, 30.0), at(v.track[1] + 4.0, 10.0)] {
                assert_eq!(plain, [1.0; 3]);
            }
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
        let s = silhouette(&disc, 1.8);
        assert_eq!(s.get(19, 19, 0), 0.0);
        assert!((s.get(19, 19, 3) - 0.62).abs() < 1e-3);
        assert!(s.get(0, 0, 3) < 1e-3);
        let edge = s.get(29, 19, 3);
        assert!(edge > 0.1 && edge < 0.5, "{edge}");
    }
}
