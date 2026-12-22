//! RattrapanteSector's bespoke assets (`assets/clusters/rattrapante_sector/`, ledger
//! `assets/clusters/rattrapante_sector/ASSETS.md`), set `rattrapante_sector`, plate v2: the
//! geometry of board v4 (2026-12-22; board, look tests and references in
//! `D:\FH6\dashes\rattrapante_sector\`), built as real watch hardware.
//!
//! The dash is a split-seconds chronograph sector: the hands turn round a pivot hidden 640 px
//! under the cockpit anchor (644 in the hood) over a ±55 degree fan; 12 o'clock is the live shift
//! point and +20 degrees the limiter.
//!
//! - **ComfyUI ([`ply`]):** thin-ply carbon, the dash's bespoke texture, of which the movement's
//!   main plate is milled. The chapter track stays a plain satin flange, so that nothing lies
//!   behind its print (Lead · Design, 2026-12-22; Richard Mille's RM 50-03 has it so).
//! - **Blender, one plate per view:** everything that stands still, over the envelope at 1:1: the
//!   stepped titanium rail, the chapter track with its oxblood sector, the limiter's steel stop, the
//!   shift counter and, in the cockpit, the main plate, the dark floor under the wheel and the
//!   split-seconds wheel's ring, which looks the same however far it has turned.
//! - **Blender, sprites, in the same studio:** what moves or lies over something that moves: the
//!   hands, one applied baton (the dash sets one per 1,000 rpm of the car's own scale), the double
//!   baton at 12 o'clock with a block of lume at the outer end of each bar, the gear lens's setting
//!   and what its sapphire reflects, and in the cockpit the wheel's teeth and pins, both clamp arms
//!   with their blade springs, the column wheel with its screw and the bridge. The gold markers have
//!   a studio of their own ([`MARKERS`]).
//!
//! A part that stands still is rendered for the key light at rest (−135 degrees) and at the ends
//! of the virtual light's swing (−160, −110). A part that turns is rendered for five keys 30
//! degrees apart in its own frame, and the dash cross-fades the two nearest to where the light is
//! for its present turn. Hand, baton, lens and wheel frames are relative to the pivot, the column
//! wheel's to its centre, the others to the anchor; `clusters/rattrapante_sector/geom.rs` holds
//! the same frames.
//!
//! The studio is a ring of strips about 31 degrees up ([`studio`]): machined chamfers and the facets
//! of the gold lean 28 to 30 degrees, so each one mirrors that ring. Three narrow strips stand on
//! the side that every baton and hand of the fan turns its bright facet to, with dark between them,
//! and those facets are bent along their length: each runs from bright to dark, as polished gold
//! does (reference 06). A small sheet overhead shows the flats' own grey, off to one side so that it
//! dies away across them, and a dim one lies on the lacquered track as a sheen. Masters render three
//! stops down in 16 bits and are graded on a shoulder ([`Grade`]).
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
mod shape;

use crate::ctx::Ctx;
use crate::error::{io_err, tool_err, Result};
use crate::hero::frame::{self, Frame};
use crate::hero::part::Part;
use crate::hero::rig::{Light, Rig};
use crate::hero::{Passes, Scene};
use crate::img::{self, Img};
use crate::prebuild::fx::noise3;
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

/// A lamp of a studio: name, azimuth from the key, elevation, distance, size (the last two in
/// spans), power and colour.
type Lamp = (&'static str, f32, f32, f32, [f32; 2], f32, [f32; 3]);

/// The dash's studio. A hand at `a` degrees turns its left facet to `a` - 45 from the key and its
/// right one to `a` + 135. So the fan's bright facets look at 260 to 335 degrees, where three narrow
/// strips stand (`ring3` to `ring5`), and the others at 80 to 155, where one long weak one does
/// (`ring1`). `ring2` lights the edges that look away from the key. `ring_key` and `ring0` light the
/// top of the rail and draw the fan of light on the turned wheel. The `sheet` is the flats' light,
/// the `sheen` the track's.
const STUDIO: &[Lamp] = &[
    ("key", 0.0, 38.0, 2.2, [0.35, 0.35], 0.80, [1.0, 0.97, 0.92]),
    ("ring_key", 5.0, 32.0, 1.7, [1.0, 0.42], 0.75, [1.0, 0.98, 0.94]),
    ("ring0", 45.0, 32.0, 1.7, [0.8, 0.16], 0.11, [1.0, 0.98, 0.95]),
    ("ring1", 118.0, 31.0, 1.7, [1.7, 0.14], 0.09, [0.92, 0.96, 1.0]),
    ("ring2", 212.0, 25.0, 1.7, [1.5, 0.20], 0.15, [0.95, 0.975, 1.0]),
    ("ring3", 263.0, 30.5, 1.7, [0.417, 0.28], 0.17, [1.0, 0.985, 0.96]),
    ("ring4", 304.0, 30.5, 1.7, [0.478, 0.28], 0.19, [1.0, 0.985, 0.96]),
    ("ring5", 334.0, 30.5, 1.7, [0.297, 0.28], 0.08, [1.0, 0.985, 0.96]),
    ("sheet", 347.005, 73.813, 1.3537, [0.35, 0.30], 0.32, [1.0, 0.99, 0.97]),
    ("sheen", 265.236, 75.319, 1.3439, [0.16, 0.16], 0.04, [0.94, 0.97, 1.0]),
];

/// The studio of small polished faces that lie flat: the blued screws. The camera looks straight down,
/// so a flat face mirrors only what stands straight over it, and [`STUDIO`]'s `sheet` stands over the
/// left half alone. Here one soft roof lies over all of them, as over the movement on reference 03, and
/// a closed ring draws each chamfer as one unbroken line, brightest towards the key.
const ROOFED: &[Lamp] = &[
    ("key", 0.0, 38.0, 2.2, [0.35, 0.35], 0.40, [1.0, 0.97, 0.92]),
    ("roof", 0.0, 89.0, 1.5, [1.5, 1.3], 0.54, [1.0, 0.99, 0.97]),
    ("ring0", 0.0, 32.0, 1.7, [1.42, 0.42], 0.36, [1.0, 0.985, 0.96]),
    ("ring1", 45.0, 32.0, 1.7, [1.42, 0.42], 0.32, [1.0, 0.985, 0.96]),
    ("ring2", 90.0, 32.0, 1.7, [1.42, 0.42], 0.24, [1.0, 0.985, 0.96]),
    ("ring3", 135.0, 32.0, 1.7, [1.42, 0.42], 0.17, [0.95, 0.975, 1.0]),
    ("ring4", 180.0, 32.0, 1.7, [1.42, 0.42], 0.14, [0.95, 0.975, 1.0]),
    ("ring5", 225.0, 32.0, 1.7, [1.42, 0.42], 0.17, [0.95, 0.975, 1.0]),
    ("ring6", 270.0, 32.0, 1.7, [1.42, 0.42], 0.24, [1.0, 0.985, 0.96]),
    ("ring7", 315.0, 32.0, 1.7, [1.42, 0.42], 0.32, [1.0, 0.985, 0.96]),
];

/// The studio of the two pins in the wheel's ring: the same roof, for their tops, and strips on the
/// key's side only. The half of each wall that faces them is as light as the metal round it; the other
/// half lies in the dark (reference 03).
const SINKS: &[Lamp] = &[
    ("key", 0.0, 38.0, 2.2, [0.35, 0.35], 0.40, [1.0, 0.97, 0.92]),
    ("roof", 0.0, 89.0, 1.5, [1.5, 1.3], 0.54, [1.0, 0.99, 0.97]),
    ("lit0", 0.0, 30.0, 1.7, [1.42, 0.42], 0.170, [1.0, 0.985, 0.96]),
    ("lit1", 45.0, 30.0, 1.7, [1.42, 0.42], 0.165, [1.0, 0.985, 0.96]),
    ("lit2", 315.0, 30.0, 1.7, [1.42, 0.42], 0.165, [1.0, 0.985, 0.96]),
    ("lit3", 90.0, 30.0, 1.7, [1.42, 0.42], 0.080, [1.0, 0.985, 0.96]),
    ("lit4", 270.0, 30.0, 1.7, [1.42, 0.42], 0.080, [1.0, 0.985, 0.96]),
];

/// The column wheel's studio: [`STUDIO`] with the roof in place of its two small sheets, so that the
/// seven tops are alike (reference 14).
const COLUMNS: &[Lamp] = &[
    ("key", 0.0, 38.0, 2.2, [0.35, 0.35], 0.80, [1.0, 0.97, 0.92]),
    ("roof", 0.0, 89.0, 1.5, [1.5, 1.3], 0.54, [1.0, 0.99, 0.97]),
    ("ring_key", 5.0, 32.0, 1.7, [1.0, 0.42], 0.75, [1.0, 0.98, 0.94]),
    ("ring0", 45.0, 32.0, 1.7, [0.8, 0.16], 0.11, [1.0, 0.98, 0.95]),
    ("ring1", 118.0, 31.0, 1.7, [1.7, 0.14], 0.09, [0.92, 0.96, 1.0]),
    ("ring2", 212.0, 25.0, 1.7, [1.5, 0.20], 0.15, [0.95, 0.975, 1.0]),
    ("ring3", 263.0, 30.5, 1.7, [0.417, 0.28], 0.17, [1.0, 0.985, 0.96]),
    ("ring4", 304.0, 30.5, 1.7, [0.478, 0.28], 0.19, [1.0, 0.985, 0.96]),
    ("ring5", 334.0, 30.5, 1.7, [0.297, 0.28], 0.08, [1.0, 0.985, 0.96]),
];

/// The gold markers' studio, with the same key: on the real dial (reference 06) one long side of a
/// baton is bright, the other a seventh as bright, and the small facet at its inner end the brightest.
/// From -55 to +20 degrees, and with the key swung by 25, a baton's left facet looks at 235 to 360
/// degrees from the key (the unbroken `ring_lit`), its right one at 55 to 180 (`ring_dark`) and its
/// end at 150 to 270, lower down (`ring_end`).
const MARKERS: &[Lamp] = &[
    ("key", 0.0, 38.0, 2.2, [0.35, 0.35], 0.80, [1.0, 0.97, 0.92]),
    ("ring_lit0", 250.0, 33.0, 1.7, [1.24, 0.34], 0.10, [1.0, 0.985, 0.96]),
    ("ring_lit1", 290.0, 33.0, 1.7, [1.24, 0.34], 0.17, [1.0, 0.985, 0.96]),
    ("ring_lit2", 330.0, 33.0, 1.7, [1.24, 0.34], 0.22, [1.0, 0.985, 0.96]),
    ("ring_lit3", 8.0, 33.0, 1.7, [1.0, 0.34], 0.14, [1.0, 0.98, 0.94]),
    ("ring_end0", 168.0, 10.0, 1.7, [1.5, 0.20], 0.36, [1.0, 0.985, 0.96]),
    ("ring_end1", 215.0, 10.0, 1.7, [1.5, 0.20], 0.36, [1.0, 0.985, 0.96]),
    ("ring_end2", 262.0, 10.0, 1.7, [1.5, 0.20], 0.36, [1.0, 0.985, 0.96]),
    ("ring_dark", 112.0, 33.0, 1.7, [2.0, 0.30], 0.02, [0.95, 0.975, 1.0]),
];

/// The studio of the case's edge. Its chamfer mirrors what stands 32 degrees up all the way round, so
/// a soft ring stands there, brighter on the key's side, with one short strip over the key: the edge is
/// a steady 0.10, and at most 0.35 only on the arc that faces the light (Lead · Design's ruling G29).
const CASE: &[Lamp] = &[
    ("ring0", 0.0, 32.0, 1.7, [1.42, 0.42], 0.55, [1.0, 0.985, 0.96]),
    ("ring_key", 5.0, 32.0, 1.7, [0.40, 0.30], 0.30, [1.0, 0.98, 0.94]),
    ("ring1", 45.0, 32.0, 1.7, [1.42, 0.42], 0.52, [1.0, 0.985, 0.96]),
    ("ring2", 90.0, 32.0, 1.7, [1.42, 0.42], 0.50, [1.0, 0.985, 0.96]),
    ("ring3", 135.0, 32.0, 1.7, [1.42, 0.42], 0.42, [0.95, 0.975, 1.0]),
    ("ring4", 180.0, 32.0, 1.7, [1.42, 0.42], 0.38, [0.95, 0.975, 1.0]),
    ("ring5", 225.0, 32.0, 1.7, [1.42, 0.42], 0.42, [0.95, 0.975, 1.0]),
    ("ring6", 270.0, 32.0, 1.7, [1.42, 0.42], 0.50, [1.0, 0.985, 0.96]),
    ("ring7", 315.0, 32.0, 1.7, [1.42, 0.42], 0.52, [1.0, 0.985, 0.96]),
];

/// The studio of `lamps`, `span` px wide, its key at azimuth `key`, aimed at `aim`.
fn studio(lamps: &[Lamp], span: f32, key: f32, aim: [f32; 2]) -> Rig {
    let lights = lamps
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
        env: None,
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
/// and what each colour channel and the coverage are multiplied by at an anchor-relative point.
#[derive(Clone, Copy)]
struct Grade {
    /// The exposure of its master, in stops.
    stops: f32,
    /// How bright the picture is, over the studio at [`STOPS`].
    gain: f32,
    shoulder: Shoulder,
    /// How far its colour goes towards [`WARM`], for each 1.0 of luminance ([`ROSE_PALE`]).
    pale: f32,
    tint: fn(&View, f32, f32) -> [f32; 4],
    /// The most green and blue the metal may show at an anchor-relative point, as shares of its red
    /// ([`uncast`]). Blender's room picture has a blue-green window low on one side; what it adds is
    /// taken out.
    cast: fn(&View, f32, f32) -> Option<[f32; 2]>,
}

/// Hardware that stands still, on Lead · Design's terms for a part that copies a photo of the real
/// thing (2026-12-22): its base at most 0.30, its highlights at most 0.75. The dash's face light
/// dims it from there.
const HARDWARE: Grade = Grade {
    stops: STOPS - HEADROOM,
    gain: 2.2,
    shoulder: Shoulder::Glints {
        knee: 0.20,
        even: 0.62,
        spot: 0.75,
    },
    pale: 0.0,
    tint: |_, _, _| [1.0; 4],
    cast: |_, _, _| None,
};
/// The column wheel turns under a light that stands still, so one of its keys sees its faces look
/// straight into the studio's strips. There too they stay under 0.30, and only its edges go on.
const COLUMN: Grade = Grade {
    gain: 1.94,
    shoulder: Shoulder::Glints {
        knee: 0.20,
        even: 0.42,
        spot: 0.75,
    },
    ..HARDWARE
};
/// The pins' faces are polished flat and look straight into the roof light, whatever the key does. In
/// reference 03 a pin is 1.0 to 1.3 times as bright as the wheel round it; so are these.
const PINS: Grade = Grade { gain: 0.97, ..HARDWARE };
/// Rose gold pales as it brightens: on the real markers (reference 06) its green is 0.45 of its red in
/// the dark facets and 0.61 in the lit ones, its blue 0.22 and 0.36.
const ROSE_PALE: f32 = 0.87;
/// What it pales towards: a warm white of luminance 1.
const WARM: [f32; 3] = [1.076, 1.004, 0.734];
/// The batons' rose gold, over [`HARDWARE`]'s exposure: on the real dial (reference 06) the gold
/// stands out of the metal round it.
const GOLD: f32 = 1.7;
/// The setting of the gear's sapphire copies no photo, so it keeps the caps of an invented part: 0.20
/// over an even face, 0.35 at the brightest spot. Darker than the metal round it, it leaves the gear in
/// front.
const SETTING: Grade = Grade {
    gain: 1.2,
    shoulder: Shoulder::Glints {
        knee: 0.10,
        even: 0.20,
        spot: 0.34,
    },
    ..HARDWARE
};
/// The case's edge, as an invented part: a steady 0.10 round its studio's soft ring, and what faces the
/// key stands out of it, to about 0.23.
const CASING: Grade = Grade {
    gain: 0.29,
    shoulder: Shoulder::Even { knee: 0.10, cap: 0.34 },
    tint: rim_only,
    ..HARDWARE
};
/// The hands: they turn every frame, and they are what is read.
const HANDS: Grade = Grade {
    gain: 3.4,
    shoulder: Shoulder::Even { knee: 0.50, cap: 0.95 },
    ..HARDWARE
};
/// What the sapphire reflects lies over the gear, so it stays faint.
const GLASS: Grade = Grade {
    stops: STOPS,
    gain: 1.4,
    shoulder: Shoulder::Even { knee: 0.03, cap: 0.07 },
    ..HARDWARE
};

/// The luminance of a linear pixel.
fn luma(px: &[f32]) -> f32 {
    0.2126 * px[0] + 0.7152 * px[1] + 0.0722 * px[2]
}

/// The rail: titanium under white light is never cooler than grey.
fn on_rail(v: &View, x: f32, y: f32) -> Option<[f32; 2]> {
    (x.hypot(y - v.piv) > v.track[1] + 1.0).then_some([1.0; 2])
}

/// The double baton: its gold, not its lume.
fn on_gold(v: &View, x: f32, y: f32) -> Option<[f32; 2]> {
    let lume = v.baton[1] + 2.0 - parts::LUME_DEPTH + parts::LUME_SEAM;
    (x.hypot(y - v.piv) < lume).then_some(metals::ROSE_SHARE)
}

/// Green and blue at most `most` of red, the luminance kept.
fn uncast(px: &mut [f32], most: [f32; 2]) {
    let bright = luma(px);
    px[1] = px[1].min(most[0] * px[0]);
    px[2] = px[2].min(most[1] * px[0]);
    let left = luma(px);
    if left > 0.0 {
        for p in px.iter_mut().take(3) {
            *p *= bright / left;
        }
    }
}

/// The plate's tint: where the setting of the gear's sapphire lies under its own picture, as dark as
/// that one, so no bright edge looks out from under it.
fn dial(v: &View, x: f32, y: f32) -> [f32; 4] {
    let band = 0.5 * parts::SETTING_WIDTH + 0.5;
    let under = v.mech && parts::lens_field(v)(x, y - v.piv).abs() < band;
    let k = if under { SETTING.gain / HARDWARE.gain } else { 1.0 };
    [k, k, k, 1.0]
}

/// The bridge runs on under the envelope's edge: its light dies away before it, so no line ends
/// there.
fn run_out(_: &View, _: f32, y: f32) -> [f32; 4] {
    let k = 1.0 - shape::ease(226.0, 240.0, y);
    [k, k, k, 1.0]
}

/// The wheel's ring lies in the plate's picture. Its own shows the teeth and the narrow band they
/// stand on, and fades into the ring under it.
fn teeth_only(v: &View, x: f32, y: f32) -> [f32; 4] {
    let root = mech::WHEEL[1];
    [
        1.0,
        1.0,
        1.0,
        shape::ease(root - TOOTH_BAND, root - 3.0, x.hypot(y - v.piv)),
    ]
}
/// The case's glass is the dash's own black: the light on it dies away inside its chamfer.
fn rim_only(v: &View, x: f32, y: f32) -> [f32; 4] {
    let k = 1.0 - shape::ease(parts::case::CHAMFER + 0.5, 13.0, parts::case::field(v, x, y));
    [k, k, k, 1.0]
}
/// How far under the teeth's roots their picture begins.
const TOOTH_BAND: f32 = 4.5;

impl Grade {
    /// The runtime picture of `master`, whose pixels lie at `at(column, row)` (anchor-relative px).
    fn develop(&self, v: &View, master: &Img, at: impl Fn(usize, usize) -> [f32; 2]) -> Img {
        let mut im = master.to_channels(4);
        let gain = self.gain * (STOPS - self.stops).exp2();
        for (n, px) in im.data.chunks_exact_mut(4).enumerate() {
            let [x, y] = at(n % master.w, n / master.w);
            let tint = (self.tint)(v, x, y);
            for (p, t) in px.iter_mut().zip(tint).take(3) {
                *p = img::srgb_decode(*p) * gain * t;
            }
            px[3] *= tint[3];
        }
        self.shoulder.roll_off(&mut im);
        for (n, px) in im.data.chunks_exact_mut(4).enumerate() {
            let [x, y] = at(n % master.w, n / master.w);
            if let Some(most) = (self.cast)(v, x, y) {
                uncast(px, most);
            }
            let luma = luma(px);
            let pale = (self.pale * (luma - 0.02)).clamp(0.0, 0.6);
            for (p, warm) in px.iter_mut().zip(WARM) {
                *p = img::srgb_encode(*p + pale * (luma * warm - *p));
            }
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
    /// The studio it is lit in, and the key light's azimuths.
    lamps: &'static [Lamp],
    keys: &'static [f32],
    grade: Grade,
    /// The shadows it throws while it moves.
    shadows: &'static [Shadow],
    /// Its parts that are rendered apart, in a studio of their own, and laid over it.
    insets: Vec<Picture>,
    /// The centre and radius of a turned floor in it (frame px), whose grooves are finer than a px
    /// ([`turned_floor`]).
    turned: Option<[f32; 3]>,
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

/// The pictures of one view. Only the cockpit shows the movement, and with it the carbon of `map`.
fn pictures(v: &View, map: Option<&PlyMap>) -> Vec<Picture> {
    let pivot = [0.0, v.piv];
    let span = |r0: f32, r1: f32, half: f32| Frame::rect(-half, -r1, 2.0 * half, r1 - r0);
    let mut out = vec![plate(v, map)];
    let mut own = |file: &str, what, frame, keys, grade, shadows: &'static [Shadow], parts| {
        out.push(Picture {
            file: format!("{file}_{}", v.tag),
            what,
            frame,
            origin: pivot,
            lamps: STUDIO,
            keys,
            grade,
            shadows,
            insets: Vec::new(),
            turned: None,
            teeth: None,
            spills: Vec::new(),
            parts,
        });
    };
    let [b0, b1, bw] = v.baton;
    let gold = Grade {
        gain: GOLD * HARDWARE.gain,
        pale: ROSE_PALE,
        cast: |_, _, _| Some(metals::ROSE_SHARE),
        ..HARDWARE
    };
    own(
        "baton",
        "one applied rose-gold baton at 12 o'clock: a roof, two satin facets on one ridge, polished hips",
        span(b0 - 4.0, b1 + 4.0, 0.5 * bw + 4.0),
        &TURNING,
        gold,
        &[],
        vec![parts::baton(v)],
    );
    own(
        "double",
        "the double baton at 12 o'clock, each bar with a block of lume at its outer end, unlit",
        span(b0 - 4.0, b1 + 6.0, (v.double[0] + 0.5 * v.double[1] + 4.0).ceil()),
        &STILL,
        Grade { cast: on_gold, ..gold },
        &[],
        parts::double_baton(v),
    );
    let hand = |half: f32| span(v.root - 4.0, v.tip + 6.0, half);
    own(
        "hand",
        "the main hand at 12 o'clock: a rose-gold lance, bevels polished, its slot filled with lume",
        hand(16.0),
        &TURNING,
        Grade {
            pale: ROSE_PALE,
            ..HANDS
        },
        HAND_SHADOW,
        parts::main_hand(v),
    );
    own(
        "split",
        "the split-seconds hand at 12 o'clock: blued steel, two facets",
        hand(6.0),
        &TURNING,
        HANDS,
        SPLIT_SHADOWS,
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
        SETTING,
        &[],
        vec![parts::lens_setting(v)],
    );
    own(
        "crystal",
        "what the gear's sapphire reflects, on black (the dash adds it)",
        lens,
        &STILL,
        GLASS,
        &[],
        vec![parts::crystal(v)],
    );
    for p in &mut out {
        if p.file.starts_with("baton_") || p.file.starts_with("double_") {
            p.lamps = MARKERS;
        }
    }
    if v.mech {
        out.extend(movement(v));
    }
    out.extend(lamps(v, lens));
    out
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
        lamps: STUDIO,
        keys: &DARK,
        // The lamps are the only light, and [`LAMP`] is set for this exposure.
        grade: Grade {
            stops: STOPS,
            ..HARDWARE
        },
        shadows: &[],
        insets: Vec::new(),
        turned: None,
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
            parts::lit_dial(v),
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

/// The plate of a view: what stands still, and black under every moving part.
fn plate(v: &View, map: Option<&PlyMap>) -> Picture {
    let pivot = [0.0, v.piv];
    let mut fan = vec![parts::rail(v)];
    fan.extend(parts::track(v));
    fan.push(parts::limiter_stop(v));
    let mut all = parts::set_down(fan, 0.0, pivot);
    all.push(parts::counter(v));
    if let Some(map) = map {
        all.extend(parts::main_plate(map));
        // The ring, and parts with a picture of their own that lies over these pixels: here for
        // their shadows.
        let round = vec![parts::split_wheel(40.0, false), parts::lens_setting(v)];
        all.extend(parts::set_down(round, 0.0, pivot));
        all.push(parts::column_caster());
        all.extend(parts::bridge());
    }
    Picture {
        file: format!("plate_{}", v.tag),
        what: if v.mech {
            "all that stands still in the cockpit: titanium rail, satin black track with its oxblood sector, limiter stop, shift counter, thin-ply carbon main plate, the split-seconds wheel's steel ring"
        } else {
            "all that stands still on the hood: titanium rail, satin black track with its oxblood sector, limiter stop, shift counter"
        },
        frame: Frame::envelope(v.anchor),
        origin: [0.0, 0.0],
        lamps: STUDIO,
        keys: &STILL,
        grade: Grade {
            tint: dial,
            cast: on_rail,
            ..HARDWARE
        },
        shadows: &[],
        insets: Vec::new(),
        turned: Some([v.count[0], v.count[1], parts::COUNTER_FLOOR]),
        teeth: None,
        spills: Vec::new(),
        parts: all,
    }
}

/// The cockpit's movement.
fn movement(v: &View) -> Vec<Picture> {
    const ARM_SHADOW: &[Shadow] = &[("shadow", 1.3, 0)];
    const BLADE_SHADOW: &[Shadow] = &[("shadow", 1.0, 0)];
    let (pivot, anchor) = ([0.0, v.piv], [0.0, 0.0]);
    let [cx, cy, _] = mech::COLUMN;
    let [fx, fy, _] = mech::FOOT;
    let of = |file: &str, what, frame, origin, keys, parts| Picture {
        file: file.into(),
        what,
        frame,
        origin,
        lamps: STUDIO,
        keys,
        grade: HARDWARE,
        shadows: &[],
        insets: Vec::new(),
        turned: None,
        teeth: None,
        spills: Vec::new(),
        parts,
    };
    // The blued screws of a part, rendered apart and laid over the ones in its picture.
    let screws = |of: &str, frame, origin, grade: Grade, parts: Vec<Part>| {
        vec![Picture {
            file: format!("{of}_screws"),
            what: "its blued screws under a soft roof",
            frame,
            origin,
            lamps: ROOFED,
            keys: &STILL,
            grade,
            shadows: &[],
            insets: Vec::new(),
            turned: None,
            teeth: None,
            spills: Vec::new(),
            parts: parts.into_iter().filter(|p| p.name.contains("_screw")).collect(),
        }]
    };
    let mut teeth = of(
        "wheel_teeth",
        "the split-seconds wheel's teeth, 180 of 2 degrees, and the narrow band they stand on",
        Frame::rect(-262.0, -484.0, 524.0, 84.0),
        pivot,
        &STILL,
        vec![parts::split_wheel(33.0, true)],
    );
    teeth.grade.tint = teeth_only;
    teeth.teeth = Some([mech::WHEEL[1] - TOOTH_BAND, mech::PITCH]);
    let mut bridge = of(
        "bridge",
        "the bridge along the bottom, over the hands' roots, the ruby in its hump and four blued screws",
        Frame::rect(-396.0, 184.0, 792.0, 56.0),
        anchor,
        &STILL,
        parts::bridge(),
    );
    bridge.grade.tint = run_out;
    bridge.insets = screws("bridge", bridge.frame, anchor, bridge.grade, parts::bridge());
    let mut arms = vec![
        of(
            "arm_l",
            "the left clamp arm, closed, its beak at the column wheel",
            Frame::rect(-292.0, 122.0, 176.0, 84.0),
            anchor,
            &STILL,
            parts::arm(Side::Left),
        ),
        of(
            "arm_r",
            "the right clamp arm, closed, its tail under the bridge",
            Frame::rect(116.0, 122.0, 216.0, 118.0),
            anchor,
            &STILL,
            parts::arm(Side::Right),
        ),
    ];
    for (p, (side, [x, y])) in arms
        .iter_mut()
        .zip([Side::Left, Side::Right].into_iter().zip(mech::ARMS))
    {
        p.shadows = ARM_SHADOW;
        p.insets = screws(&p.file, Frame::square(x, y, 28.0), anchor, p.grade, parts::arm(side));
    }
    let mut blades = vec![
        of(
            "blade_l",
            "the left arm's blade spring and its screw",
            Frame::rect(-12.0, -14.0, 92.0, 42.0),
            [-fx, fy],
            &STILL,
            parts::blade(Side::Left),
        ),
        of(
            "blade_r",
            "the right arm's blade spring and its screw",
            Frame::rect(-80.0, -14.0, 92.0, 42.0),
            [fx, fy],
            &STILL,
            parts::blade(Side::Right),
        ),
    ];
    for (p, side) in blades.iter_mut().zip([Side::Left, Side::Right]) {
        p.shadows = BLADE_SHADOW;
        p.insets = screws(
            &p.file,
            Frame::square(0.0, 0.0, 16.0),
            p.origin,
            p.grade,
            parts::blade(side),
        );
    }
    let mut case = of(
        "case",
        "the chamfer of the dash's own case, for the wheel-delete cockpit, and the first px of its black glass",
        Frame::rect(-740.0, -256.0, 1480.0, 514.0),
        anchor,
        &STILL,
        vec![parts::case_rim(v)],
    );
    case.lamps = CASE;
    case.grade = CASING;
    let mut pins = of(
        "wheel_pins",
        "the two steel pins in polished sinks on the wheel's ring, one pair on the whole wheel",
        Frame::rect(-42.0, -460.0, 84.0, 34.0),
        pivot,
        &TURNING,
        parts::wheel_pins(),
    );
    pins.lamps = SINKS;
    pins.grade = PINS;
    let mut out = vec![teeth, pins];
    let mut column = of(
        "column_wheel",
        "the column wheel: 14 ratchet teeth, seven columns",
        Frame::square(0.0, 0.0, 76.0),
        [cx, cy],
        &TURNING,
        parts::column_wheel(),
    );
    column.grade = COLUMN;
    column.lamps = COLUMNS;
    let mut screw = of(
        "column_screw",
        "the column wheel's blued screw, which stands still",
        Frame::square(0.0, 0.0, 28.0),
        [cx, cy],
        &STILL,
        parts::column_screw(),
    );
    screw.lamps = ROOFED;
    out.extend(arms);
    out.extend(blades);
    out.extend([column, screw, bridge, case]);
    out
}

impl Picture {
    /// The lit scene. Every picture stands in the same studio, wherever its own origin is.
    fn scene(&mut self, v: &View) -> Scene {
        let frame = self.frame.scaled(MASTER as f32);
        let mut sc = Scene::new(&format!("rattrapante_v2_{}", self.file), frame);
        let aim = [-self.origin[0], -40.0 - self.origin[1]];
        sc.rig = studio(self.lamps, v.anchor.envelope[2], self.keys[0], aim);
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

/// The turned floor of radius `r` px round (`cx`, `cy`) (px of `im`, a master) as it looks at the
/// dash's size: on a real sub-dial (reference 06) the grooves are finer than a px and run together into
/// one smooth fan of light, where the library's stand apart like a record's. Averaged along the radius
/// over [`GROOVES`], in light, with a trace of them left. What the eye still sees of a turned face at
/// that size is short fine lines along the turn, each a little lighter or darker than the next: without
/// them it is an even tone, like card.
fn turned_floor(im: &Img, [cx, cy, r]: [f32; 3]) -> Img {
    /// The width of the average (px of the dash), and how much of the single groove stays.
    const GROOVES: f32 = 5.0;
    const TRACE: f32 = 0.07;
    /// The fine lines: how many begin round the floor, how wide each is (px of the dash), and how far
    /// from the fan's light they go.
    const LINES: i32 = 48;
    const LINE: f32 = 1.0;
    const GRAIN: f32 = 0.22;
    const SEED: u32 = 29;
    let step = 0.5 * MASTER as f32;
    let sigma = GROOVES * MASTER as f32;
    let reach = (2.5 * sigma / step).ceil() as i32;
    let bell: Vec<(f32, f32)> = (-reach..=reach)
        .map(|k| k as f32 * step)
        .map(|d| (d, (-0.5 * (d / sigma).powi(2)).exp()))
        .collect();
    let mut light = im.clone();
    for px in light.data.chunks_exact_mut(4) {
        px.iter_mut().take(3).for_each(|p| *p = img::srgb_decode(*p));
    }
    Img::from_fn(im.w, im.h, im.c, |c, row| {
        let own = [0, 1, 2, 3].map(|ch| im.get(c, row, ch));
        let (x, y) = (c as f32 + 0.5 - cx, row as f32 + 0.5 - cy);
        let at = x.hypot(y);
        if at >= r {
            return own;
        }
        // Along the radius, through the centre and out of the other side, folded back at the floor's border.
        let (ux, uy) = if at > 1e-3 { (x / at, y / at) } else { (1.0, 0.0) };
        let (mut sum, mut total) = ([0.0f32; 3], 0.0f32);
        for (d, w) in &bell {
            let border = r - 1.0;
            let q = if at + d > border { 2.0 * border - at - d } else { at + d };
            let p = [cx + ux * q, cy + uy * q];
            for (ch, s) in sum.iter_mut().enumerate() {
                *s += w * light.sample(p[0], p[1], ch, false);
            }
            total += w;
        }
        let round = (0.5 + y.atan2(x) / std::f32::consts::TAU) * LINES as f32;
        let line = 1.0 + GRAIN * noise3(round, at / (LINE * MASTER as f32), 0.5, [LINES, 4096, 1], SEED);
        let [red, green, blue] = [0, 1, 2].map(|ch| {
            let mean = sum[ch] / total;
            img::srgb_encode(line * (mean + TRACE * (light.get(c, row, ch) - mean)))
        });
        [red, green, blue, own[3]]
    })
}

/// Lays `top` over `im` with its corner at (`x`, `y`) px, in light. Both hold straight alpha.
fn lay(im: &mut Img, top: &Img, [x, y]: [usize; 2]) {
    for (c, r) in (0..top.h).flat_map(|r| (0..top.w).map(move |c| (c, r))) {
        let (i, j) = (c + x, r + y);
        let a = top.get(c, r, 3);
        if a <= 0.0 || i >= im.w || j >= im.h {
            continue;
        }
        let under = im.get(i, j, 3) * (1.0 - a);
        let cover = a + under;
        for ch in 0..3 {
            let sum = img::srgb_decode(top.get(c, r, ch)) * a + img::srgb_decode(im.get(i, j, ch)) * under;
            im.set(i, j, ch, img::srgb_encode(sum / cover));
        }
        im.set(i, j, 3, cover);
    }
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

impl Picture {
    /// The runtime picture of one of its masters.
    fn develop(&self, v: &View, master: &Img) -> Img {
        let floor = self.turned.map(|[x, y, r]| {
            let m = MASTER as f32;
            turned_floor(master, [(x - self.frame.x) * m, (y - self.frame.y) * m, r * m])
        });
        self.grade.develop(v, floor.as_ref().unwrap_or(master), |c, r| {
            let px = |n: usize| (n as f32 + 0.5) / MASTER as f32;
            [
                self.frame.x + px(c) + self.origin[0],
                self.frame.y + px(r) + self.origin[1],
            ]
        })
    }
}

/// What was rendered apart from a picture and lies over it: a picture for each key, and its corner in
/// it (px).
type Laid = (Vec<Img>, [usize; 2]);

/// Renders and develops the insets of `pic`.
fn insets(ctx: &Ctx, v: &View, pic: &mut Picture, scratch: &std::path::Path) -> Result<Vec<Laid>> {
    let mut out = Vec::new();
    for mut inset in std::mem::take(&mut pic.insets) {
        let sc = inset.scene(v);
        println!(
            "  blender {} ({} parts, laid over {})",
            inset.file,
            sc.parts.len(),
            pic.file
        );
        let render = sc.render(&ctx.paths, &scratch.join(&inset.file))?;
        let keys: Result<Vec<Img>> = render
            .beauty
            .iter()
            .map(|path| Ok(inset.develop(v, &img::load(path)?)))
            .collect();
        let corner = [inset.frame.x - pic.frame.x, inset.frame.y - pic.frame.y];
        out.push((keys?, corner.map(|d| d.round().max(0.0) as usize)));
    }
    Ok(out)
}

/// Renders `pic`, writes its runtime files into the repo and adds their ledger rows.
fn keep(ctx: &Ctx, v: &View, mut pic: Picture, scratch: &std::path::Path, rows: &mut Vec<String>) -> Result<()> {
    let over = insets(ctx, v, &mut pic, scratch)?;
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
        let mut im = pic.develop(v, &master);
        for (keys, corner) in &over {
            if let Some(top) = keys.get(i) {
                lay(&mut im, top, *corner);
            }
        }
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
            dither(&mut ring, i as u32);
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
        dither(&mut im, i as u32);
        let also = match (over.is_empty(), pic.turned) {
            (false, _) => format!(
                "; over it its screws, rendered apart under a soft roof (master `hero_{}_screws`)",
                sc.name
            ),
            (true, Some(_)) => {
                "; the shift counter's floor averaged along its radius, as grooves finer than a px are".to_owned()
            }
            (true, None) => String::new(),
        };
        let how = format!(
            "blender:hero (Cycles {SAMPLES} samples, seed 0, master `D:\\FH6\\dashes\\rattrapante_sector\\masters\\hero_{}\\beauty_{i}.png` at {MASTER}x, frame ({:.0}, {:.0}) {:.0}x{:.0} px, key {key:.0}°; exposure x{}, {}, dithered{also})",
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
        "# RattrapanteSector assets\n\nBuilt by `cargo run --release -p asset-forge -- --masters rattrapante_sector build --set rattrapante_sector` (recipe `tools/asset-forge/src/recipes/rattrapante_sector.rs`, plate v2 on board v4's geometry). Each plate covers its view's envelope at 1:1 (cockpit 1440x560 from (-720, -320), hood 1760x400 from (-880, -220), anchor-relative px; the hands' pivot is 640 px under the cockpit anchor and 644 under the hood's). Hand, split, baton, setting, crystal and wheel frames are relative to the pivot with 12 o'clock up, the column wheel's to its centre, the blade springs' to their screws, the others to the anchor. `_k0` to `_k2` are the key light at rest and at the ends of its swing; the five of a part that turns are 30 degrees apart. The cluster draws its vector hardware when the files are missing.\n\nThe thin-ply carbon of the cockpit's main plate is the dash's ComfyUI texture: SDXL over a computed ply layout, 4x upscaled (master `rattrapante_ply_cockpit` in `D:\\FH6\\dashes\\rattrapante_sector\\masters\\`); Blender lights it, so it ships inside the plate.\n\n| File | Kind | Size | Bytes | Generator (recipe + seed) | Licence | Used for |\n|---|---|---|---|---|---|---|\n",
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
        let map = PlyMap::at(v, Path::new("ply"), String::new());
        pictures(v, v.mech.then_some(&map))
    }

    /// The pictures of a view, and what is rendered apart and laid over them.
    fn with_insets(v: &View) -> Vec<Picture> {
        let mut out = all(v);
        let insets: Vec<Picture> = out.iter_mut().flat_map(|p| std::mem::take(&mut p.insets)).collect();
        out.extend(insets);
        out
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
            for pic in with_insets(&v) {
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
            for pic in with_insets(&v).into_iter().filter(|p| p.spills.is_empty()) {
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
    fn the_case_is_one_even_chamfer_clear_of_the_dial() {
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
        // Whatever stands on the dial lies inside the black, with air round it.
        let v = &COCKPIT;
        let mut dial = vec![parts::rail(v), parts::limiter_stop(v)];
        dial.extend(parts::track(v));
        for p in parts::set_down(dial, 0.0, [0.0, v.piv]) {
            let Shape::Mesh(m) = &p.shape else { continue };
            for q in &m.verts {
                let d = parts::case::field(v, q[0] + p.at[0], q[1] + p.at[1]) - parts::case::CHAMFER;
                assert!(d > 11.5, "{} stands {d} px inside", p.name);
            }
        }
        // Each facet of the chamfer looks up and outwards, by the same lean.
        let rim = parts::case_rim(v);
        let Shape::Mesh(m) = &rim.shape else {
            panic!("the case is a mesh")
        };
        let want = parts::case::SLOPE.atan().cos();
        for (f, _) in m.faces.iter().zip(&m.mats).filter(|(_, &s)| s == 1) {
            let [a, b, c] = [f[0], f[1], f[2]].map(|i| m.verts[i as usize]);
            let (u, w) = ([0, 1, 2].map(|k| b[k] - a[k]), [0, 1, 2].map(|k| c[k] - b[k]));
            let n = [
                u[1] * w[2] - u[2] * w[1],
                u[2] * w[0] - u[0] * w[2],
                u[0] * w[1] - u[1] * w[0],
            ];
            // Local y runs down, so a face that looks up has its normal turned.
            let up = n[2].abs() / n.iter().map(|k| k * k).sum::<f32>().sqrt();
            assert!((up - want).abs() < 0.02, "a facet leans by {}", up.acos().to_degrees());
        }
    }

    #[test]
    fn a_marker_mirrors_a_bright_strip_left_and_at_its_end_and_a_dark_one_right() {
        // Whether a facet that looks `d` degrees from the key sees one of the strips `name`.
        let sees = |name: &str, d: f32| {
            MARKERS.iter().filter(|l| l.0.starts_with(name)).any(|l| {
                let off = (d - l.1 + 180.0).rem_euclid(360.0) - 180.0;
                off.abs() <= (0.5 * l.4[0] / l.3).atan().to_degrees() + 1.0
            })
        };
        for key in TURNING {
            let [left, right, end] = [180.0_f32, 0.0, 90.0].map(|n| (n - key).rem_euclid(360.0));
            assert!(sees("ring_lit", left) && sees("ring_end", end), "key {key}");
            assert!(!sees("ring_lit", right), "key {key}");
        }
        // A face that leans by t mirrors what stands 90 - 2t over the horizon.
        let mirrored = |lean: f32| 90.0 - 2.0 * lean;
        let height = |name: &str| MARKERS.iter().find(|l| l.0 == name).expect("the strip is there").2;
        assert!((height("ring_lit1") - mirrored(0.54_f32.atan().to_degrees())).abs() < 1.0);
        assert!((height("ring_end1") - mirrored(parts::BATON_END[1])).abs() < 1.0);
    }

    #[test]
    fn each_view_has_its_pictures() {
        let names = |v: &View| all(v).into_iter().map(|p| (p.file, p.keys.len())).collect::<Vec<_>>();
        let dial = |tag: &str| {
            [
                ("plate", 3),
                ("baton", 5),
                ("double", 3),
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
            ("case", 3),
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
            for mut pic in with_insets(&v) {
                let (keys, lamps, origin) = (pic.keys, pic.lamps, pic.origin);
                let sc = pic.scene(&v);
                let rigs = sc.rigs();
                assert_eq!(rigs.len(), keys.len());
                for (r, key) in rigs.iter().zip(keys) {
                    // The first lamp stands at the key: `Scene::rigs` turns the studio by it.
                    assert!((r.lights[0].az - key).abs() < 1e-3);
                    // Every lamp keeps its place round the key.
                    assert_eq!(r.lights.len(), lamps.len());
                    for (light, lamp) in r.lights.iter().zip(lamps) {
                        assert!((light.az - key - lamp.1).abs() < 1e-3, "{}", light.name);
                    }
                    assert!((r.target[0] + origin[0]).abs() < 1e-3);
                    assert!((r.target[1] + origin[1] + 40.0).abs() < 1e-3);
                }
            }
        }
    }

    /// Rose gold's share of red, green and blue, near enough, and steel's.
    const ORANGE: [f32; 3] = [1.0, 0.5, 0.25];
    const GREY: [f32; 3] = [1.0; 3];

    /// A picture of one `hue`, as bright as `level` says, developed by `grade`; its luminance at a
    /// pixel, once its hue has been checked.
    fn developed(
        hue: [f32; 3],
        grade: Grade,
        w: usize,
        h: usize,
        level: impl Fn(usize, usize) -> f32,
    ) -> impl Fn(usize, usize) -> f32 {
        let master = Img::from_fn(w, h, 4, |x, y| {
            let [r, g, b] = hue.map(|k| img::srgb_encode(k * level(x, y)));
            [r, g, b, 1.0]
        });
        let im = grade.develop(&COCKPIT, &master, |_, _| [0.0, 0.0]);
        assert_eq!((im.w, im.h), (w / MASTER, h / MASTER));
        move |x, y| {
            let [r, g, b] = [0, 1, 2].map(|c| img::srgb_decode(im.get(x, y, c)));
            assert!((g - hue[1] * r).abs() < 2e-3 && (b - hue[2] * r).abs() < 2e-3);
            0.2126 * r + 0.7152 * g + 0.0722 * b
        }
    }

    #[test]
    fn a_grade_keeps_hue_and_order_and_stays_under_its_cap() {
        let live = developed(ORANGE, HANDS, 8, 2, |x, _| x as f32 / 7.0);
        let still = developed(ORANGE, HARDWARE, 80, 40, |x, _| x as f32 / 79.0);
        for x in 1..4 {
            assert!(live(x, 0) > live(x - 1, 0) && live(x, 0) < 0.60);
        }
        for x in 1..40 {
            assert!(
                still(x, 10) > still(x - 1, 10) && still(x, 10) < 0.62,
                "{}",
                still(x, 10)
            );
        }
    }

    #[test]
    fn the_gold_takes_no_colour_from_the_room_and_the_lume_keeps_its_own() {
        // Whatever cool thing a bar mirrors (a lume block that stood over its end, the blue-green window)
        // reads as olive without this.
        let grade = Grade {
            stops: STOPS,
            gain: 1.0,
            shoulder: Shoulder::Even { knee: 1.0, cap: 2.0 },
            cast: on_gold,
            ..HARDWARE
        };
        for v in [COCKPIT, HOOD] {
            let olive = [0.10, 0.09, 0.05];
            let seen = |r: f32| {
                let master = Img::from_fn(2, 2, 4, |_, _| {
                    let [r, g, b] = olive.map(img::srgb_encode);
                    [r, g, b, 1.0]
                });
                let im = grade.develop(&v, &master, |_, _| [5.0, v.piv - r]);
                [0, 1, 2].map(|c| img::srgb_decode(im.get(0, 0, c)))
            };
            let gold = seen(v.baton[0] + 4.0);
            assert!((gold[1] - metals::ROSE_SHARE[0] * gold[0]).abs() < 2e-3, "{gold:?}");
            assert!((gold[2] - metals::ROSE_SHARE[1] * gold[0]).abs() < 2e-3, "{gold:?}");
            assert!((luma(&gold) - luma(&olive)).abs() < 2e-3, "{gold:?}");
            for (is, was) in seen(v.baton[1]).iter().zip(olive) {
                assert!((is - was).abs() < 2e-3, "lume: {is} for {was}");
            }
        }
    }

    #[test]
    fn the_rail_takes_no_colour_from_the_room() {
        let grade = Grade {
            stops: STOPS,
            gain: 1.0,
            shoulder: Shoulder::Even { knee: 1.0, cap: 2.0 },
            cast: on_rail,
            ..HARDWARE
        };
        // A pixel `r` px from the pivot that mirrors a blue-green window, and a warm one.
        let seen = |r: f32, light: [f32; 3]| {
            let master = Img::from_fn(2, 2, 4, |_, _| {
                let [r, g, b] = light.map(img::srgb_encode);
                [r, g, b, 1.0]
            });
            let im = grade.develop(&COCKPIT, &master, |_, _| [0.0, COCKPIT.piv - r]);
            [0, 1, 2].map(|c| img::srgb_decode(im.get(0, 0, c)))
        };
        let (cool, warm) = ([0.10, 0.15, 0.14], [0.20, 0.19, 0.18]);
        let rail = seen(COCKPIT.rail[0] - 2.0, cool);
        assert!(rail[1] <= rail[0] + 1e-3 && rail[2] <= rail[0] + 1e-3, "{rail:?}");
        assert!((luma(&rail) - luma(&cool)).abs() < 2e-3, "{rail:?}");
        for (r, light) in [(COCKPIT.rail[0] - 2.0, warm), (COCKPIT.track[0], cool)] {
            for (is, was) in seen(r, light).iter().zip(light) {
                assert!((is - was).abs() < 2e-3, "{r}: {is} for {was}");
            }
        }
    }

    #[test]
    fn rose_gold_pales_as_it_brightens_as_on_the_photo() {
        let grade = Grade {
            stops: STOPS,
            gain: 1.0,
            shoulder: Shoulder::Even { knee: 1.0, cap: 2.0 },
            pale: ROSE_PALE,
            ..HARDWARE
        };
        // The colour the studio gives it (0.52 and 0.27 of its red), at the brightness `level`.
        let seen = |level: f32| {
            let red = level / (0.2126 + 0.7152 * 0.52 + 0.0722 * 0.27);
            let master = Img::from_fn(2, 2, 4, |_, _| {
                let [r, g, b] = [1.0, 0.52, 0.27].map(|k| img::srgb_encode(k * red));
                [r, g, b, 1.0]
            });
            let im = grade.develop(&COCKPIT, &master, |_, _| [0.0, 0.0]);
            let [r, g, b] = [0, 1, 2].map(|c| img::srgb_decode(im.get(0, 0, c)));
            assert!((0.2126 * r + 0.7152 * g + 0.0722 * b - level).abs() < 2e-3, "{level}");
            [g / r, b / r]
        };
        let ([dark, _], [lit, blue]) = (seen(0.03), seen(0.37));
        assert!((dark - 0.52).abs() < 0.01, "{dark}");
        assert!((lit - 0.61).abs() < 0.01 && (blue - 0.36).abs() < 0.01, "{lit} {blue}");
    }

    #[test]
    fn only_a_small_hot_spot_outshines_an_even_highlight() {
        // On steel: a strong colour meets the guard that keeps its red from clipping first.
        let even = developed(GREY, HARDWARE, 80, 80, |_, _| 1.0);
        assert!(even(20, 20) < 0.62, "{}", even(20, 20));
        let spot = developed(GREY, HARDWARE, 80, 80, |x, y| {
            let near = (x as f32 - 39.5).hypot(y as f32 - 39.5) < 2.5;
            if near {
                1.0
            } else {
                0.2
            }
        });
        assert!(spot(20, 20) > 1.05 * even(20, 20), "{}", spot(20, 20));
        assert!(spot(20, 20) < 0.75 && spot(5, 5) < 0.62);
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
        let cover = |r: f32| teeth_only(&COCKPIT, 0.0, COCKPIT.piv - r)[3];
        assert_eq!((cover(inner), cover(root - TOOTH_BAND)), (0.0, 0.0));
        assert_eq!((cover(root - 3.0), cover(rim)), (1.0, 1.0));
        let white = Img::from_fn(2, 2, 4, |_, _| [0.1, 0.1, 0.1, 1.0]);
        let grade = Grade {
            tint: teeth_only,
            ..HARDWARE
        };
        let at = |r: f32| grade.develop(&COCKPIT, &white, |_, _| [0.0, COCKPIT.piv - r]);
        let (tooth, ring) = (at(root), at(inner + 5.0));
        assert_eq!((tooth.get(0, 0, 3), ring.get(0, 0, 3)), (1.0, 0.0));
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
    fn the_blued_screws_of_a_part_are_laid_over_it_under_the_soft_roof() {
        let mut found = Vec::new();
        for pic in all(&COCKPIT) {
            for inset in &pic.insets {
                let (f, g) = (&pic.frame, &inset.frame);
                assert!(g.x >= f.x && g.x + g.w <= f.x + f.w, "{}", inset.file);
                assert!(g.y >= f.y && g.y + g.h <= f.y + f.h, "{}", inset.file);
                assert!(
                    (g.x - f.x).fract() == 0.0 && (g.y - f.y).fract() == 0.0,
                    "{}",
                    inset.file
                );
                assert_eq!((inset.keys, inset.origin), (pic.keys, pic.origin));
                // Every one of its screws, whole: a well, a head and a slot.
                let screws = pic.parts.iter().filter(|p| p.name.contains("_screw")).count();
                assert_eq!(inset.parts.len(), screws, "{}", inset.file);
                assert_eq!(screws % 3, 0, "{}", inset.file);
                found.push((inset.file.clone(), screws / 3));
            }
        }
        let want = [
            ("arm_l", 1),
            ("arm_r", 1),
            ("blade_l", 1),
            ("blade_r", 1),
            ("bridge", 7),
        ];
        assert_eq!(found, want.map(|(n, k)| (format!("{n}_screws"), k)));
        // The roof stands straight over the parts and reaches past the outermost of them.
        for lamps in [ROOFED, SINKS, COLUMNS] {
            let roof = lamps.iter().find(|l| l.0 == "roof").expect("it has a roof");
            assert!(roof.2 > 85.0 && roof.4[0].min(roof.4[1]) * COCKPIT.anchor.envelope[2] > 2.0 * mech::BRIDGE[2]);
        }
    }

    #[test]
    fn an_inset_covers_what_lies_under_it_and_nothing_beside_it() {
        let grey = |v: f32, a: f32| Img::from_fn(8, 8, 4, |_, _| [v, v, v, a]);
        let mut im = grey(0.2, 1.0);
        let top = Img::from_fn(4, 4, 4, |x, _| [0.6, 0.6, 0.6, if x == 0 { 0.5 } else { 1.0 }]);
        lay(&mut im, &top, [2, 3]);
        assert_eq!((im.get(1, 3, 0), im.get(3, 2, 0), im.get(3, 7, 0)), (0.2, 0.2, 0.2));
        assert!((im.get(4, 4, 0) - 0.6).abs() < 1e-3);
        // A soft border mixes in light, not in code values.
        let half = img::srgb_encode(0.5 * (img::srgb_decode(0.6) + img::srgb_decode(0.2)));
        assert!((im.get(2, 4, 0) - half).abs() < 1e-3);
        // Beside the part it lies on, it keeps its own colour and its own cover.
        let mut bare = grey(0.0, 0.0);
        lay(&mut bare, &top, [2, 3]);
        assert!((bare.get(2, 4, 0) - 0.6).abs() < 1e-3 && (bare.get(2, 4, 3) - 0.5).abs() < 1e-3);
        // What would run over the border is left out.
        lay(&mut bare, &top, [6, 6]);
    }

    #[test]
    fn a_turned_floor_keeps_its_fan_of_light_and_loses_its_single_rings() {
        const R: f32 = 80.0;
        let c = [100.0, 100.0];
        let polar = |x: usize, y: usize| {
            let (dx, dy) = (x as f32 + 0.5 - c[0], y as f32 + 0.5 - c[1]);
            (dx.hypot(dy), dy.atan2(dx))
        };
        // A fan that is four times as bright one way as across it, cut by grooves 7 px wide.
        let fan = |turn: f32| 0.05 + 0.15 * turn.cos().powi(2);
        let master = Img::from_fn(200, 200, 4, |x, y| {
            let (r, turn) = polar(x, y);
            let groove = 1.0 + 0.4 * (r * std::f32::consts::TAU / 7.0).sin();
            let l = if r < R { fan(turn) * groove } else { 0.5 };
            let e = img::srgb_encode(l);
            [e, e, e, 1.0]
        });
        let im = turned_floor(&master, [c[0], c[1], R]);
        let mut rings = vec![(0.0f32, 0u32); R as usize];
        for (x, y) in (0..200).flat_map(|y| (0..200).map(move |x| (x, y))) {
            let (r, turn) = polar(x, y);
            let l = img::srgb_decode(im.get(x, y, 0));
            if r > R + 1.0 {
                assert_eq!(im.get(x, y, 0), master.get(x, y, 0));
            } else if (25.0..R - 2.0).contains(&r) {
                let off = l / fan(turn) - 1.0;
                assert!(off.abs() < 0.2, "{r} px out, {turn}: {off}");
                let ring = &mut rings[r as usize];
                *ring = (ring.0 + off, ring.1 + 1);
            }
        }
        // All the way round, no groove is left lighter or darker than its neighbours.
        for (r, (sum, n)) in rings.iter().enumerate().filter(|(_, ring)| ring.1 > 60) {
            let ring = sum / *n as f32;
            assert!(ring.abs() < 0.05, "the ring {r} px out: {ring}");
        }
    }

    #[test]
    fn a_turned_floor_is_never_one_even_tone() {
        let even = Img::from_fn(200, 200, 4, |_, _| {
            let e = img::srgb_encode(0.15);
            [e, e, e, 1.0]
        });
        let im = img::box_down(&turned_floor(&even, [100.0, 100.0, 90.0]), MASTER);
        let (mut card, mut all) = (0, 0);
        for (x, y) in (0..100).flat_map(|y| (0..100).map(move |x| (x, y))) {
            if (x as f32 - 49.5).hypot(y as f32 - 49.5) > 40.0 {
                continue;
            }
            let near = (0..25).map(|k| img::srgb_decode(im.get(x + k % 5 - 2, y + k / 5 - 2, 0)));
            let (lo, hi) = near.fold((f32::INFINITY, 0.0f32), |(lo, hi), l| (lo.min(l), hi.max(l)));
            all += 1;
            card += usize::from(hi - lo <= 0.08 * lo);
        }
        assert!(card * 20 < all, "{card} of {all} px stand in an even tone");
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
