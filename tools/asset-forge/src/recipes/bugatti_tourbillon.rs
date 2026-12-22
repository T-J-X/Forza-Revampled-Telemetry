//! BugattiTourbillon's bespoke assets (`assets/clusters/bugatti_tourbillon/`, ledger
//! `assets/clusters/bugatti_tourbillon/ASSETS.md`), set `bugatti_tourbillon`, drawn from board v2.9
//! (the realism rework TJX asked for on 2026-12-16; `D:\FH6\dashes\bugatti_tourbillon\boards\v2.9\`)
//! over the layout of board v2.4 (`crates/fh6-clusters/src/clusters/bugatti_tourbillon/RESEARCH.md`
//! §11.y to §11.zzz).
//!
//! - **Movement plate (Blender, Cycles, the hero library):** the cockpit view's static hardware at
//!   1:1 over the whole envelope: the machined housing (one smooth union of the three dials, a
//!   polished anglage round its edge, bright brushed aluminium flats, as the real car's) with its
//!   four chamfered triangular openings; the stepped polished bezels of the three dials; the black
//!   speed ring, the brushed grey rev ring and the polished inner ring round the movement; the
//!   polished X bridge and its square hub plate with a turned centre; the fourth ruby at 9 o'clock
//!   in its setting, beside the logo zone (board v2.8, reference 04); the D-shaped window lens; the
//!   left dial's three plain black sub-dials sunk in polished bezels; the right dial's titanium X
//!   and the dark seats of its ruby bearings (the cluster draws the rubies). Rendered at the rest key and the two G-swing
//!   keys; the cluster blends them with lateral G.
//! - **Movement parts that turn (same light, pivot at the centre of a square frame):** the two long arms, each one
//!   plate with a rack at either end, which swing with the hands (Lead · Design, 2026-12-22); the wheels of the gear
//!   train, lit evenly all round; the hands' turned hub cap and the hands (rev, speed, the three sub-dial hands, power
//!   and torque). The cluster turns them at run time, so none of them is baked into the plate. The rev instrument is
//!   the real dial's red zone, which the kit draws (board v2.9: no shift rubies).
//! - **Covers:** the plate's metal over those parts ([`BRIDGES`]), rendered once more on its own, so the arms and the
//!   wheels turn between the plate and it.
//! - **Sub-dial faces:** black metal brushed in a sunray, as references 04, 07 and 11 show (Lead · Design, 2026-12-22;
//!   the frosted paint of 2026-12-16 was wrong). Blender draws the brushing, so the light's pair of rays turns with the
//!   key by itself.
//!
//! The plate's light balance (board v2.9, TJX 2026-12-16: the real car's bright aluminium wins
//! over the 0.20 static cap: "if you pause everything until this is finished ... then you will
//! render and do it"): the plate renders [`PLATE_STOPS`] down so the 16-bit master keeps the
//! mirror glints that Standard view would clip at 1.0; the brushed aluminium body is brought to
//! about 0.30 linear (Lead · Design, board v2.9 R0: the lit pixels' median at or under 0.30) and
//! rolls off under [`BODY_CAP`]'s cap, and only the brightest raw glints of the polished anglage,
//! the bridge bevels and the hub become streaks on a soft knee that tops out under 0.75 (fix 2:
//! "highlights through a knee to <= 0.75, never a flat fill") ([`balance_plate`]).
//!
//! Not here: the printed marks, numerals and the red sector (the kit draws them), the sapphire
//! crystal (the kit's `OpticalGlass`), the engraved TOURS MINUTE X1000 (the kit's
//! three-pass recess, board v2.5), the Côtes de Genève stripes and the housing's
//! true through-holes (library gaps, RESEARCH.md §11), and the hood view (no hood board yet).
//!
//! `cargo run --release -p asset-forge -- --masters bugatti_tourbillon build --set bugatti_tourbillon`
//! (local card, under the local GPU lock). The cluster draws its procedural hardware when the
//! files are missing.
use crate::ctx::Ctx;
use crate::error::{io_err, tool_err, Result};
use crate::hero::frame::{self, Frame};
use crate::hero::geom::{self, Mesh, Outline};
use crate::hero::mat::{self, metal, Mat};
use crate::hero::part::{Part, Shape};
use crate::hero::rig::{Light, Rig, SWING};
use crate::hero::texture::{self, Recipe};
use crate::hero::{Passes, Scene};
use crate::img;
use serde_json::Value;
use std::fmt::Write as _;
use std::path::Path;

/// Output folder (repo-relative).
const DIR: &str = "assets/clusters/bugatti_tourbillon";
/// Cycles samples.
const SAMPLES: u32 = 256;

/// The digital skin's housing stone (TJX, 2026-12-16: the digital "really needs to go through comfy
/// ui and blender").
const OBSIDIAN: Recipe = Recipe {
    name: "bugatti_tourbillon_obsidian",
    prompt: "macro photograph of a perfectly smooth polished slab of pure black obsidian glass, very \
             soft wide smoky charcoal grey flow bands like ink drifting in black water, clean, calm, \
             elegant, completely flat surface filling the whole frame, top-down, even soft diffuse \
             light, seamless tileable texture, physically based material scan",
    negative: "particles, specks, pebbles, stones, crystals, bubbles, stars, marble veins, white veins, \
               cracks, gold, brown, blue, carbon weave, fabric, dust, scratches, reflections, edges, \
               shards, rock pile, gauge, circle, text",
    seed: 25_097,
};
/// The ice inside the digital skin's light guides.
const GLACIER: Recipe = Recipe {
    name: "bugatti_tourbillon_glacier_ice",
    prompt: "extreme macro photograph of clear compressed glacier ice, dense fine trapped air bubbles \
             and hairline fractures suspended in pale blue ice, backlit evenly, flat surface filling \
             the whole frame, top-down, seamless tileable texture, physically based material scan",
    negative: "snow, water drops, ocean, sky, landscape, icicle, cube, large cracks, dark areas, dirt, \
               text, circle, gauge, vignette",
    seed: 25_083,
};
/// The brushing of the right dial's cross (the dash's bespoke ComfyUI picture, Lead · Design 2026-12-22). Photos 01
/// and 07 show its lines running from the hub outwards. The picture is straight; Blender bends it round the hub, with
/// its join at 12 o'clock, where only the thin rim crosses it.
const BRUSHING: Recipe = Recipe {
    name: "bugatti_tourbillon_brushing",
    prompt: "extreme macro photograph of hand-brushed titanium sheet, long straight parallel vertical brush lines \
             running from the top edge to the bottom edge, fine and coarse hairlines side by side, uneven spacing, \
             flat surface filling the whole frame, top-down, even soft diffuse light, monochrome grey, sharp focus, \
             physically based material scan",
    negative: "horizontal lines, crossing scratches, curved lines, circular brushing, swirl, dents, spots, rust, \
               holes, screws, highlight band, bright centre, reflection, gradient, plank, wood, fabric, folds",
    seed: 25_122,
};
/// The brushing with its light evened out, as Blender reads it, the window that evens it (px) and the spread that is
/// left (of the full range, one standard deviation).
const BRUSHING_FLAT: &str = "bugatti_tourbillon_brushing_flat.png";
/// See [`BRUSHING_FLAT`].
const BRUSHING_EVEN: (usize, f32) = (96, 0.2);
/// Where the dash's ComfyUI masters go, and where Blender reads them.
const DIGITAL_MASTERS: &str = r"D:\FH6\dashes\bugatti_tourbillon\masters\comfyui";
/// Light groups of the digital skin: ten rev segments, the frame line, four boost, two power and
/// two torque groups. Three render at once, as the red, green and blue of one pass.
const DIGITAL_GROUPS: usize = 19;
/// Size of the digital skin's tiles.
const TILE_SIZE: usize = 4096;
/// The speed hand's length as a share of the centre radius (board v2.8: reference 02 measured
/// with a protractor, the real tip reaches the speed scale).
const SPEED_HAND: f32 = 0.84;
/// The right dial's four wheels under its rubies (board v2.8): pitch radius and the ruby's.
const RIGHT_JEWEL_R: f32 = 0.04 * g::RT[2];
/// The plate renders this many stops down (Blender view exposure), so the 16-bit master keeps
/// the glints above 1.0 that Standard view would clip; [`balance_plate`] scales them back.
const PLATE_STOPS: f32 = -3.0;
/// Every master renders at this scale and is levelled before it is filtered down: levelled after, a
/// hot 1 px edge kept its stairs, because one bright sample won the whole pixel.
const MASTER_SCALE: f32 = 2.0;
/// A turning sprite is rendered at the first scale and kept at the second, so its edges stay crisp at any angle.
const SPRITE_SCALE: [f32; 2] = [4.0, 2.0];
/// The housing skin a study render asks for (`BUGATTI_SKIN`: black_titanium, rose_gold,
/// burnt_titanium, forged_carbon, white_ceramic or obsidian; TJX, 2026-12-16: "different metals / materials / colorways").
/// Unset for the shipped plate, which is the real car's aluminium.
fn skin() -> String {
    std::env::var("BUGATTI_SKIN").unwrap_or_default()
}
/// The forged carbon skin's flakes and fibre directions: the scrim's tile, which TJX liked.
const SKIN_CARBON: &str = r"D:\FH6\orchestrators\scrim\forged_carbon\forged_carbon_v3b_layout.png";
const SKIN_DIRECTION: &str = r"D:\FH6\orchestrators\scrim\forged_carbon\forged_carbon_v3b_direction.png";
const SKIN_CARBON_TILE: f32 = 900.0;
/// The plate's exposure before the highlight roll-off (linear scale, on the light as it would
/// be at 0 stops): the brushed aluminium body lands at about 0.30 (board v2.9 R0).
const PLATE_EXPOSURE: f32 = 0.38;
/// The photo's contrast: tones spread by this power round [`CONTRAST_MID`] (linear) before the roll-off. A light
/// set straight onto the casting gave the photo's middle greys with flatter shadows and rims (2026-12-22).
const CONTRAST: f32 = 1.3;
/// The tone the contrast leaves alone: the housing's median on reference 02.
const CONTRAST_MID: f32 = 0.24;
/// Raw linear luminance (at 0 stops) from which a mirror glint becomes a streak (fully at
/// [`STREAK_TO`]).
const STREAK_FROM: f32 = 1.6;
/// See [`STREAK_FROM`].
const STREAK_TO: f32 = 3.2;
/// The body's highlight roll-off (knee, cap), linear.
const BODY_CAP: (f32, f32) = (0.45, 0.7);
/// The streaks' soft knee (knee, ceiling, scale), linear: identity to the knee, then
/// `knee + (ceiling - knee) x / (x + scale)`, so a polished edge rises towards 0.75 without a
/// hard clip ("knee, not clamp", Lead · Design 2026-12-16; board v2.9 R0 fix 2).
const STREAK_KNEE: (f32, f32, f32) = (0.55, 0.75, 0.5);

/// The casting's border height over the dials' floor (px); its body and rims rise from there.
const HOUSING_Z: f32 = 20.0;

/// The board's layout in local 4K px round the cockpit anchor (1920, 1835), y down. Board v2.4
/// (the layout of v2.3) builds it from a 1000 px design width `W` with its top at 1539: the centre dial at
/// `(1920, 1539 + 0.22 W)`, radius `0.21 W`; the side dials `0.35 W` out and `0.14 W` lower.
mod g {
    /// Centre dial: centre and radius.
    pub const C: [f32; 3] = [0.0, -76.0, 210.0];
    /// Left dial (TYRE °C, BOOST, CARBURANT): centre and radius.
    pub const L: [f32; 3] = [-350.0, 64.0, 140.0];
    /// Right dial (power and torque): centre and radius.
    pub const RT: [f32; 3] = [350.0, 64.0, 135.0];
    /// The housing's left half outline, measured on reference 02 (board v2.9b) as offsets from the
    /// centre dial in photo px ([`REF`] scales them): the top, down the straight flank, round the
    /// pod on its own circle, then the underside, one arch from pod to pod. The right half mirrors it; the photo is
    /// taken from the left, so below the dials it is the mean of the photo's two halves.
    pub const HULL: [[f32; 2]; 41] = [
        [0.0, -225.0],
        [-52.0, -220.0],
        [-92.0, -208.0],
        [-132.0, -193.0],
        [-172.0, -173.0],
        [-212.0, -149.0],
        [-252.0, -124.0],
        [-292.0, -97.0],
        [-322.0, -78.0],
        [-352.0, -59.0],
        [-391.5, -31.0],
        [-415.5, -8.0],
        [-431.0, 8.0],
        [-445.0, 24.0],
        [-457.5, 40.0],
        [-467.0, 56.0],
        [-474.5, 72.0],
        [-480.5, 88.0],
        [-487.0, 115.0],
        [-487.6, 149.5],
        [-477.5, 191.6],
        [-455.5, 228.8],
        [-425.7, 256.6],
        [-391.8, 274.3],
        [-359.5, 282.0],
        [-328.9, 282.9],
        [-311.0, 281.3],
        [-293.1, 277.8],
        [-268.5, 271.2],
        [-244.0, 265.0],
        [-219.6, 260.4],
        [-200.1, 258.0],
        [-182.5, 255.4],
        [-166.0, 248.9],
        [-146.4, 238.2],
        [-122.0, 228.0],
        [-97.6, 219.7],
        [-73.2, 213.2],
        [-48.8, 209.4],
        [-24.4, 207.9],
        [0.0, 207.4],
    ];
    /// Photo px of reference 02 to local px (the centre dial's 205 px are 210 here).
    pub const REF: f32 = 1.0244;
    /// The left upper opening, traced on reference 02 (photo offsets; the left and the mirrored right one
    /// averaged): the edge where the casting starts to roll down. Under the arch it is the lip's own edge near
    /// the dial, where the arch's groove runs past it ([`LIP`]), and the groove's outer edge at the far end.
    pub const UPPER_OUT: [[f32; 2]; 19] = [
        [-222.5, -115.4],
        [-216.5, -114.2],
        [-209.0, -110.6],
        [-196.0, -101.8],
        [-198.0, -94.0],
        [-207.0, -75.0],
        [-215.0, -46.0],
        [-219.0, -19.0],
        [-220.0, -4.0],
        [-227.0, 3.0],
        [-236.0, 2.0],
        [-272.0, -14.0],
        [-310.0, -31.0],
        [-314.0, -41.0],
        [-310.0, -59.0],
        [-300.0, -70.0],
        [-284.0, -80.6],
        [-247.0, -101.2],
        [-233.0, -110.2],
    ];
    /// The lip under the arch, on the opening's upper side, from the dial out to the far corner: the arch's groove
    /// runs along it, 8 px inside the arch's bright rail (reference 02, both sides).
    pub const LIP: [[f32; 2]; 5] = [
        [-233.0, -110.6],
        [-265.8, -89.0],
        [-301.6, -62.8],
        [-311.0, -54.0],
        [-318.0, -44.0],
    ];
    /// The upper opening's hole, inside its milled pocket.
    pub const UPPER_IN: [[f32; 2]; 13] = [
        [-219.6, -111.4],
        [-212.0, -108.0],
        [-202.0, -100.0],
        [-212.0, -76.0],
        [-219.0, -50.0],
        [-223.0, -18.0],
        [-225.0, -11.0],
        [-235.0, -5.0],
        [-272.0, -24.0],
        [-301.0, -40.0],
        [-302.4, -47.0],
        [-299.1, -59.1],
        [-263.3, -85.3],
    ];
    /// The left lower opening's outer edge.
    pub const LOWER_OUT: [[f32; 2]; 13] = [
        [-158.0, 157.0],
        [-150.0, 160.0],
        [-124.0, 176.0],
        [-98.0, 195.0],
        [-95.0, 201.0],
        [-100.6, 206.6],
        [-132.9, 225.2],
        [-167.9, 241.2],
        [-177.5, 245.0],
        [-192.0, 239.0],
        [-196.0, 232.0],
        [-183.0, 195.0],
        [-171.0, 162.0],
    ];
    /// The lower opening's hole, an even way inside its edge at the corner beside the window.
    pub const LOWER_IN: [[f32; 2]; 11] = [
        [-160.0, 164.0],
        [-153.0, 167.0],
        [-144.0, 173.2],
        [-128.9, 183.3],
        [-104.0, 200.1],
        [-136.5, 219.4],
        [-173.0, 237.0],
        [-181.0, 234.5],
        [-184.0, 226.0],
        [-178.5, 200.0],
        [-166.5, 168.0],
    ];

    // The movement seen through the open ring and the cross, traced on reference 02 (photo offsets
    // from the centre dial) from its contours at 8x, 2026-12-22.
    /// The toothed rack at 11 o'clock and the arm that holds it to the cock.
    pub const RACK_11: [[f32; 2]; 28] = [
        [-17.0, -126.4],
        [-29.4, -126.6],
        [-40.4, -124.2],
        [-43.0, -125.0],
        [-45.9, -127.9],
        [-46.4, -135.0],
        [-47.8, -135.2],
        [-55.6, -131.8],
        [-57.9, -128.4],
        [-63.9, -123.5],
        [-64.1, -121.6],
        [-62.1, -119.2],
        [-58.2, -119.5],
        [-57.1, -117.4],
        [-60.6, -115.7],
        [-61.2, -114.1],
        [-60.4, -113.5],
        [-56.1, -114.1],
        [-55.4, -112.5],
        [-58.9, -110.2],
        [-59.4, -108.6],
        [-57.4, -108.1],
        [-54.2, -109.0],
        [-50.4, -109.4],
        [-51.5, -114.6],
        [-49.0, -118.4],
        [-36.6, -121.9],
        [-17.0, -122.6],
    ];
    /// The thin blade that leans on that arm.
    pub const BLADE_11: [[f32; 2]; 7] = [
        [-34.9, -139.7],
        [-33.5, -139.6],
        [-25.2, -127.6],
        [-21.4, -119.6],
        [-22.9, -118.8],
        [-26.4, -125.8],
        [-34.7, -137.4],
    ];
    /// The sliver of the frame beside the tab at 11 o'clock.
    pub const CLIP_11: [[f32; 2]; 6] = [
        [-68.5, -124.9],
        [-69.9, -124.9],
        [-78.9, -118.9],
        [-79.0, -117.6],
        [-76.4, -117.4],
        [-72.2, -120.0],
    ];
    /// The toothed rack at 2 o'clock with the spine that carries it.
    pub const RACK_2: [[f32; 2]; 34] = [
        [126.4, -62.9],
        [125.4, -62.9],
        [124.5, -61.8],
        [125.7, -58.2],
        [124.5, -56.9],
        [123.2, -57.4],
        [121.5, -60.1],
        [119.8, -60.1],
        [119.4, -58.6],
        [121.0, -55.6],
        [120.4, -54.1],
        [118.9, -54.2],
        [116.5, -57.1],
        [114.9, -56.9],
        [114.7, -55.2],
        [116.4, -52.7],
        [115.5, -51.0],
        [114.3, -51.0],
        [111.6, -53.9],
        [110.2, -53.4],
        [110.3, -51.5],
        [111.9, -49.8],
        [111.9, -48.4],
        [109.2, -46.6],
        [110.0, -43.9],
        [112.6, -44.2],
        [124.6, -53.0],
        [129.0, -53.4],
        [131.2, -47.9],
        [130.9, -44.0],
        [131.4, -40.0],
        [133.9, -39.2],
        [133.2, -46.2],
        [130.2, -55.5],
    ];
    /// The forked spoke that carries that rack.
    pub const LEVER_3B: [[f32; 2]; 15] = [
        [135.2, -34.0],
        [133.9, -31.9],
        [133.6, -28.5],
        [132.1, -26.8],
        [129.6, -25.4],
        [123.9, -14.0],
        [118.3, -6.5],
        [118.2, -2.2],
        [119.4, -2.2],
        [120.9, -3.5],
        [124.9, -8.9],
        [132.0, -21.6],
        [133.5, -22.8],
        [137.2, -23.4],
        [137.2, -33.4],
    ];
    /// The bar just past three.
    pub const BAR_3: [[f32; 2]; 7] = [
        [117.4, 8.3],
        [117.6, 11.0],
        [128.6, 13.0],
        [136.6, 15.1],
        [137.2, 12.5],
        [132.0, 10.9],
        [120.8, 8.5],
    ];
    /// The end of a spring behind the right ruby's bracket.
    pub const CLIP_R: [[f32; 2]; 7] = [
        [82.3, -18.4],
        [84.0, -18.5],
        [86.3, -16.0],
        [87.7, -13.1],
        [86.5, -12.5],
        [84.8, -14.8],
        [82.6, -16.4],
    ];
    /// A rack's teeth round its arm's pivot: the radius of their roots and tips (px), where the first one stands (degrees
    /// clockwise on screen from 3 o'clock), how far it is to the next (degrees), and how many.
    pub type Rack = ([f32; 2], f32, f32, usize);

    /// One of the movement's two long arms: a single plate with a rack at either end, so its parts keep one line from
    /// window to window. Its outer rack meets the hands' arbor. Traced whole on the dismantled gauge (reference 03) and
    /// laid on reference 02 with every part seen there within 2 px; px from the hub.
    pub struct Arm {
        pub file: &'static str,
        /// What it turns about, beside the dial.
        pub pivot: [f32; 2],
        /// Its outline from the pivot along the upper spoke to the outer rack's first tooth.
        pub upper: &'static [[f32; 2]],
        pub outer: Rack,
        /// Its outline from that rack's last tooth back to the pivot.
        pub lower: &'static [[f32; 2]],
        /// The window between the two racks, up to the inner one's first tooth.
        pub belly: &'static [[f32; 2]],
        pub inner: Rack,
        /// Its other windows.
        pub open: [&'static [[f32; 2]]; 5],
        /// The part of a second, lower plate that shows through it and beside it.
        pub back: &'static [[f32; 2]],
        /// Bright steel, or the deeper steel of the left one.
        pub near: bool,
        /// How far its top leans, and which way (as in [`super::lever`]).
        pub lean: [f32; 2],
    }
    /// The side of the square frame an arm turns in (px).
    pub const ARM_SIDE: f32 = 296.0;
    /// The left one, at 0 km/h.
    pub const ARM_LEFT: Arm = Arm {
        file: "arm_left",
        pivot: [-160.0, -50.0],
        upper: &[
            [-147.1, -50.3],
            [-142.5, -47.1],
            [-137.5, -44.8],
            [-129.7, -41.6],
            [-122.0, -39.0],
            [-115.3, -38.0],
            [-106.7, -37.7],
            [-98.3, -38.0],
            [-92.0, -38.7],
            [-83.0, -39.9],
            [-78.0, -37.1],
            [-65.1, -31.0],
            [-57.0, -27.8],
            [-53.1, -26.9],
            [-42.9, -26.1],
            [-33.6, -27.0],
            [-28.2, -28.6],
        ],
        outer: ([138.9, 143.7], 10.35, 2.25, 26),
        lower: &[
            [-108.8, 85.2],
            [-117.1, 85.1],
            [-122.7, 79.4],
            [-128.5, 73.2],
            [-133.6, 68.7],
            [-139.8, 63.7],
            [-145.0, 59.6],
            [-150.2, 55.3],
            [-153.3, 52.6],
            [-153.7, 49.5],
            [-154.7, 43.5],
            [-155.7, 36.4],
            [-157.7, 29.4],
            [-160.2, 23.8],
            [-162.0, 21.1],
            [-160.2, 16.6],
            [-159.1, 10.7],
            [-157.5, 3.1],
            [-155.9, -4.3],
            [-156.1, -9.8],
            [-156.5, -17.1],
            [-156.7, -25.4],
            [-158.4, -35.7],
        ],
        belly: &[
            [-71.6, -16.3],
            [-65.4, -18.6],
            [-58.3, -19.5],
            [-51.0, -18.8],
            [-43.4, -16.4],
            [-38.6, -14.5],
            [-35.5, -11.2],
            [-33.9, -6.7],
            [-33.7, -2.8],
            [-37.0, 5.1],
            [-45.0, 20.4],
            [-54.9, 34.5],
            [-66.6, 47.2],
            [-79.7, 58.3],
            [-94.2, 67.7],
            [-100.6, 70.2],
            [-106.0, 71.2],
            [-113.2, 71.6],
            [-121.6, 70.0],
            [-129.0, 66.8],
            [-136.3, 61.0],
            [-142.4, 54.9],
            [-146.0, 51.6],
            [-147.3, 46.7],
            [-147.0, 42.5],
            [-145.3, 40.8],
            [-142.5, 40.4],
        ],
        inner: ([87.8, 92.6], 75.05, -3.75, 13),
        open: [
            &[
                [-142.7, -44.9],
                [-134.5, -42.4],
                [-128.1, -38.8],
                [-120.5, -34.9],
                [-113.3, -32.2],
                [-107.4, -31.3],
                [-98.7, -31.1],
                [-94.1, -30.0],
                [-90.0, -27.0],
                [-86.9, -22.8],
                [-85.3, -18.2],
                [-85.5, -14.0],
                [-87.1, -9.7],
                [-89.9, -5.8],
                [-94.6, 0.3],
                [-100.1, 7.1],
                [-107.8, 14.1],
                [-115.5, 19.5],
                [-124.3, 24.4],
                [-133.0, 27.3],
                [-138.5, 28.7],
                [-142.7, 28.7],
                [-146.7, 26.5],
                [-151.6, 22.5],
                [-153.8, 18.4],
                [-153.9, 12.8],
                [-151.9, 7.0],
                [-151.3, -2.5],
                [-152.3, -9.9],
                [-152.1, -17.3],
                [-152.6, -23.7],
                [-153.4, -30.2],
            ],
            &[
                [-94.8, -35.6],
                [-90.1, -36.3],
                [-82.9, -37.2],
                [-76.3, -33.7],
                [-66.0, -29.0],
                [-58.9, -26.2],
                [-55.5, -25.0],
                [-54.4, -23.1],
                [-54.4, -21.7],
                [-60.2, -21.6],
                [-66.4, -20.4],
                [-73.7, -19.1],
                [-82.4, -19.3],
                [-83.4, -21.4],
                [-85.6, -25.1],
                [-89.0, -28.9],
                [-92.6, -31.3],
                [-94.9, -32.6],
                [-95.3, -34.1],
            ],
            &[
                [-50.7, -24.3],
                [-42.3, -23.6],
                [-35.0, -24.0],
                [-31.4, -24.2],
                [-30.7, -21.3],
                [-30.9, -18.8],
                [-32.2, -17.6],
                [-32.4, -13.4],
                [-33.7, -12.0],
                [-35.4, -14.6],
                [-38.5, -16.7],
                [-43.7, -18.2],
                [-49.5, -20.5],
                [-50.9, -22.4],
            ],
            &[
                [-157.0, 14.7],
                [-155.5, 16.8],
                [-155.1, 19.9],
                [-153.3, 23.7],
                [-148.9, 26.6],
                [-145.0, 30.1],
                [-144.2, 31.3],
                [-146.5, 35.9],
                [-148.4, 41.7],
                [-148.5, 47.8],
                [-147.2, 52.7],
                [-147.4, 55.0],
                [-151.0, 52.2],
                [-151.4, 49.8],
                [-152.6, 43.7],
                [-153.6, 36.5],
                [-155.6, 29.5],
                [-157.6, 24.0],
                [-159.5, 20.7],
                [-158.8, 16.6],
            ],
            &[
                [-126.6, 70.9],
                [-119.7, 72.6],
                [-111.3, 73.5],
                [-108.8, 74.5],
                [-110.1, 78.5],
                [-110.3, 82.6],
                [-111.8, 84.3],
                [-115.9, 84.4],
                [-120.6, 80.0],
                [-125.4, 75.1],
                [-127.7, 72.4],
            ],
        ],
        back: &[],
        near: false,
        lean: [3.0, 90.0],
    };
    /// The right one: the left one mirrored, turned by 48 degrees and 8 degrees longer; as on reference 02, at 1600 rpm.
    pub const ARM_RIGHT: Arm = Arm {
        file: "arm_right",
        pivot: [155.0, -50.0],
        upper: &[
            [145.9, -60.4],
            [140.9, -62.0],
            [136.2, -64.5],
            [129.1, -68.8],
            [122.6, -73.2],
            [117.4, -77.6],
            [110.7, -83.0],
            [104.3, -88.3],
            [99.8, -92.8],
            [93.4, -99.9],
            [87.6, -102.2],
            [74.9, -109.2],
            [68.7, -112.5],
            [65.8, -114.4],
            [58.2, -121.5],
            [52.3, -129.2],
            [47.6, -139.0],
            [46.0, -145.5],
            [42.6, -145.0],
            [41.3, -140.2],
            [39.4, -138.3],
            [38.0, -136.4],
            [38.3, -134.9],
            [39.8, -133.5],
            [42.2, -131.7],
        ],
        outer: ([139.0, 144.5], 213.95, -2.25, 27),
        lower: &[
            [29.5, 13.5],
            [34.1, 13.3],
            [42.3, 11.3],
            [50.4, 11.2],
            [55.7, 12.1],
            [61.3, 13.5],
            [65.8, 14.3],
            [70.8, 15.0],
            [74.5, 15.5],
            [77.4, 13.8],
            [83.7, 11.0],
            [91.0, 7.3],
            [98.2, 4.4],
            [104.3, 2.5],
            [107.5, 2.0],
            [109.4, -2.7],
            [112.8, -7.8],
            [117.0, -14.4],
            [121.1, -21.0],
            [125.0, -24.7],
            [130.3, -29.6],
            [135.9, -35.1],
            [143.7, -40.9],
        ],
        belly: &[
            [71.5, -93.1],
            [69.1, -99.6],
            [65.3, -105.3],
            [59.4, -109.9],
            [51.9, -114.0],
            [47.2, -116.2],
            [42.7, -116.1],
            [38.3, -114.1],
            [35.1, -111.4],
            [31.2, -103.3],
            [25.2, -86.4],
            [21.5, -68.7],
            [20.1, -50.7],
            [22.2, -33.2],
            [29.5, -14.0],
            [33.9, -7.3],
            [37.9, -3.7],
            [42.6, -0.2],
            [48.8, 3.7],
            [54.8, 7.2],
            [61.4, 8.9],
            [67.7, 9.1],
            [76.6, 10.4],
            [80.4, 7.6],
            [82.2, 5.0],
            [84.1, 1.9],
            [85.4, -2.2],
            [84.8, -7.5],
            [83.5, -10.6],
            [81.6, -13.8],
            [80.0, -17.0],
            [77.4, -21.6],
            [75.0, -25.4],
        ],
        inner: ([83.8, 89.0], 165.10, 3.90, 11),
        open: [
            &[
                [139.6, -60.3],
                [132.7, -65.4],
                [126.4, -68.1],
                [118.9, -71.5],
                [112.2, -74.7],
                [107.1, -77.9],
                [100.2, -83.2],
                [95.9, -85.4],
                [90.9, -86.1],
                [85.9, -85.6],
                [82.0, -83.6],
                [79.5, -80.4],
                [77.8, -76.1],
                [77.2, -71.0],
                [76.2, -63.0],
                [75.1, -54.0],
                [75.4, -43.6],
                [76.8, -34.2],
                [79.6, -24.4],
                [83.5, -16.0],
                [85.8, -11.0],
                [88.5, -7.8],
                [92.9, -6.2],
                [99.2, -5.2],
                [103.7, -6.4],
                [107.8, -10.2],
                [110.6, -15.9],
                [116.8, -23.1],
                [122.6, -27.7],
                [127.5, -33.1],
                [132.1, -37.3],
                [136.9, -41.0],
            ],
            &[
                [100.1, -88.8],
                [96.7, -92.3],
                [91.5, -98.2],
                [84.3, -101.5],
                [74.4, -107.2],
                [69.2, -109.9],
                [66.4, -111.3],
                [64.7, -110.6],
                [63.9, -109.5],
                [67.7, -105.5],
                [70.6, -100.2],
                [74.4, -93.5],
                [80.5, -86.6],
                [82.5, -87.3],
                [86.4, -88.2],
                [91.2, -88.2],
                [95.6, -87.3],
                [98.3, -86.7],
                [99.5, -87.4],
            ],
            &[
                [62.6, -114.1],
                [56.1, -120.1],
                [51.4, -126.0],
                [49.0, -128.7],
                [46.6, -127.1],
                [45.0, -125.1],
                [45.0, -123.3],
                [42.2, -120.0],
                [42.1, -118.0],
                [45.0, -118.6],
                [48.7, -117.9],
                [53.4, -115.0],
                [59.4, -112.2],
                [61.6, -112.5],
            ],
            &[
                [108.6, -6.5],
                [106.0, -6.2],
                [103.6, -4.3],
                [99.5, -3.0],
                [94.2, -4.5],
                [89.8, -5.4],
                [88.6, -4.2],
                [88.2, -0.8],
                [87.0, 2.8],
                [85.0, 6.6],
                [85.6, 8.0],
                [89.4, 5.9],
                [96.5, 2.7],
                [102.3, 0.5],
                [106.1, -0.2],
                [108.4, -3.7],
            ],
            &[
                [51.0, 8.1],
                [45.8, 4.3],
                [40.2, 0.6],
                [37.8, 0.7],
                [35.5, 5.1],
                [32.2, 9.6],
                [31.5, 11.1],
                [34.0, 12.0],
                [40.6, 10.4],
                [47.3, 10.1],
                [50.5, 10.0],
            ],
        ],
        back: &[
            [42.5, -128.5],
            [46.0, -138.5],
            [47.5, -143.0],
            [50.4, -139.0],
            [53.2, -133.6],
            [51.0, -130.6],
            [50.6, -127.6],
            [53.2, -122.4],
            [58.2, -113.2],
            [50.0, -113.6],
            [41.5, -117.5],
        ],
        near: true,
        lean: [1.0, 225.0],
    };
    /// Sub-dial radius and centres (left dial).
    pub const SUB_R: f32 = 57.0;
    /// The left carrier's three raised plates, measured on reference 02 at 5x. Each lies between two sub-dials and the
    /// rim: how far out it runs from the pod's centre, how far it keeps from a sub-dial's, and the radii of its corners
    /// at the rim and between the sub-dials (px).
    pub const PLATE: [f32; 4] = [132.4, 60.2, 4.5, 7.5];
    /// The window in each plate, the same way.
    pub const WINDOW: [f32; 4] = [115.6, 68.0, 2.0, 5.7];
    /// The hole at the foot of a window's sloping walls.
    pub const WINDOW_FOOT: [f32; 4] = [107.0, 76.6, 3.0, 4.0];
    /// See [`SUB_R`].
    pub const SUBS: [[f32; 2]; 3] = [[-414.5, 30.2], [-289.6, 27.1], [-347.0, 135.7]];
    /// A wheel of the centre movement: its rim's inside, the teeth's roots and tips (px), and how many teeth.
    pub const WHEEL: [f32; 4] = [20.3, 23.4, 30.0, 30.0];
    /// The wheel on the hands' arbor. Its axis lies 1.35 px over the hub's middle on the photo (it is deeper), so
    /// both side wheels stand 57.25 px from it, and 30 teeth run into 32.
    pub const WHEEL_HUB: [f32; 4] = [19.0, 25.6, 32.0, 32.0];
    /// A wheel of the right dial (52 and 53 teeth by the fits on reference 11).
    pub const WHEEL_RIGHT: [f32; 4] = [19.6, 21.4, 24.7, 52.0];
    /// The centre rubies: how far out (share of R), where (degrees), and how wide each leg of its bracket leans.
    pub const RUBIES: [[f32; 3]; 4] = [
        [0.279, 0.0, 26.6],
        [0.343, 87.7, 45.5],
        [0.266, 180.0, 26.6],
        [0.339, 271.2, 45.5],
    ];
    /// The right dial's four rubies stand this far out (share of its radius).
    pub const RUBY_RIGHT: f32 = 0.30;
}

/// A point at `r` px and `deg` degrees clockwise from 12 o'clock round `(cx, cy)` (the board's `P`).
fn polar(cx: f32, cy: f32, r: f32, deg: f32) -> [f32; 2] {
    let a = deg.to_radians();
    [cx + r * a.sin(), cy - r * a.cos()]
}

/// `points` as an outline in the library's winding (positive area, as `Outline::rrect`).
fn outline(points: Vec<[f32; 2]>) -> Outline {
    let mut o = Outline { points };
    if o.area() < 0.0 {
        o.points.reverse();
    }
    o
}

/// A part traced on reference 02: photo offsets from the centre dial, in plate px.
fn traced(points: &[[f32; 2]]) -> Outline {
    outline(
        points
            .iter()
            .map(|p| [g::C[0] + p[0] * g::REF, g::C[1] + p[1] * g::REF])
            .collect(),
    )
}

/// One lever, rack or arm of the movement: the outline `body` less the windows `open`, its top edge rounded by `edge` px. The top falls by `lean[0]` degrees towards `lean[1]` (degrees clockwise on screen from 3 o'clock):
/// each part of the real movement stands a few degrees off its neighbour, which is why reference 02 shows one
/// bright and the next dark. The leans are solved from the photo's tones under [`CABIN`].
fn lever(body: &Outline, open: &[Outline], lean: [f32; 2], edge: f32) -> Mesh {
    let (mut lo, mut hi) = ([f32::MAX; 2], [f32::MIN; 2]);
    for p in &body.points {
        for i in 0..2 {
            lo[i] = lo[i].min(p[i]);
            hi[i] = hi[i].max(p[i]);
        }
    }
    let (sn, cs) = lean[1].to_radians().sin_cos();
    let along = |x: f32, y: f32| x * cs + y * sn;
    // The low end keeps its thickness: the part rises from there.
    let low = body.points.iter().map(|p| along(p[0], p[1])).fold(f32::MIN, f32::max);
    let slope = lean[0].to_radians().tan();
    cast(
        [lo[0] - 1.0, lo[1] - 1.0, hi[0] + 1.0, hi[1] + 1.0],
        0.3,
        0.0,
        |x, y| {
            open.iter()
                .fold(inner_distance(body, x, y), |d, o| d.min(-inner_distance(o, x, y)))
        },
        |x, y, d| 1.3 + slope * (low - along(x, y)).max(0.0) + round_over(d, edge),
        |_, _, d| u8::from(d < edge),
    )
}

/// The maker's monogram in the cross's left window, a mirrored E and a B on one stem: its drawing from reference 11,
/// its place and size from 02.
fn monogram() -> Mesh {
    const SIZE: f32 = 0.81;
    // How far a point lies inside the box from (x0, y0) to (x1, y1) with corners of radius `q`.
    let inside = |x: f32, y: f32, [x0, y0, x1, y1]: [f32; 4], q: f32| {
        let dx = (x - 0.5 * (x0 + x1)).abs() - 0.5 * (x1 - x0) + q;
        let dy = (y - 0.5 * (y0 + y1)).abs() - 0.5 * (y1 - y0) + q;
        q - dx.max(0.0).hypot(dy.max(0.0)) - dx.max(dy).min(0.0)
    };
    let solid = [
        // The B's two bowls, the stem, and the E's three arms with their serifs.
        ([-57.0, -11.4, -40.5, 0.6], 5.0),
        ([-57.0, -1.0, -40.3, 11.0], 5.0),
        ([-57.0, -11.4, -52.4, 11.0], 0.4),
        ([-70.0, -11.4, -54.0, -8.2], 0.4),
        ([-70.0, 7.6, -54.0, 11.0], 0.4),
        ([-64.0, -2.4, -54.0, 1.2], 0.4),
        ([-64.2, -4.5, -60.4, 3.2], 0.4),
        ([-70.0, -11.4, -67.3, -6.2], 0.4),
        ([-70.0, 5.6, -67.3, 11.0], 0.4),
    ];
    let open = [([-52.4, -8.2, -44.6, -2.4], 2.2), ([-52.4, 1.4, -44.2, 7.6], 2.2)];
    cast(
        [-66.0, -9.5, -39.5, 11.5],
        0.25,
        0.0,
        |x, y| {
            let (u, v) = ((x + 40.4) / SIZE - 40.5, (y - 0.85) / SIZE - 0.2);
            let body = solid.iter().map(|&(b, q)| inside(u, v, b, q)).fold(f32::MIN, f32::max);
            let gap = open.iter().map(|&(b, q)| inside(u, v, b, q)).fold(f32::MIN, f32::max);
            SIZE * body.min(-gap)
        },
        |_, _, d| 1.4 + round_over(d, 0.6),
        |_, _, _| 0,
    )
}

/// A smooth line through traced points (Catmull-Rom); where the trace turns by more than 36 degrees it keeps a corner.
fn flowing(points: &[[f32; 2]], closed: bool) -> Vec<[f32; 2]> {
    const STEPS: usize = 3;
    let n = points.len();
    let near = |i: usize, by: isize| {
        let (k, n) = (i as isize + by, n as isize);
        points[if closed { k.rem_euclid(n) } else { k.clamp(0, n - 1) } as usize]
    };
    let from_to = |a: [f32; 2], b: [f32; 2]| [b[0] - a[0], b[1] - a[1]];
    let corner = |i: usize| {
        let (a, b) = (from_to(near(i, -1), near(i, 0)), from_to(near(i, 0), near(i, 1)));
        let turn = (a[0] * b[1] - a[1] * b[0]).atan2(a[0] * b[0] + a[1] * b[1]);
        a == [0.0; 2] || b == [0.0; 2] || turn.abs() > 36.0_f32.to_radians()
    };
    let slope = |i: usize, side: [f32; 2]| {
        if corner(i) {
            side
        } else {
            from_to(near(i, -1), near(i, 1)).map(|v| 0.5 * v)
        }
    };
    let sides = if closed { n } else { n.saturating_sub(1) };
    let mut out = Vec::with_capacity(STEPS * sides + 1);
    for i in 0..sides {
        let (a, b) = (near(i, 0), near(i, 1));
        let side = from_to(a, b);
        let (u, v) = (slope(i, side), slope((i + 1) % n, side));
        for k in 0..STEPS {
            let t = k as f32 / STEPS as f32;
            let (t2, t3) = (t * t, t * t * t);
            out.push(core::array::from_fn(|c| {
                (2.0 * t3 - 3.0 * t2 + 1.0) * a[c]
                    + (t3 - 2.0 * t2 + t) * u[c]
                    + (3.0 * t2 - 2.0 * t3) * b[c]
                    + (t3 - t2) * v[c]
            }));
        }
    }
    if !closed {
        out.extend(points.last());
    }
    out
}

/// A long arm's parts in the plate's place: the plate itself, and what shows of the second one under it.
fn arm(a: &g::Arm) -> Vec<Part> {
    let on_plate = |points: Vec<[f32; 2]>| outline(points.iter().map(|p| [g::C[0] + p[0], g::C[1] + p[1]]).collect());
    let teeth = |([root, tip], first, pitch, n): g::Rack| {
        (0..n).flat_map(move |k| {
            TOOTH.map(|[along, up]| {
                let (s, c) = (first + (k as f32 + along) * pitch).to_radians().sin_cos();
                let r = root + (tip - root) * up;
                [a.pivot[0] + r * c, a.pivot[1] + r * s]
            })
        })
    };
    let mut body = flowing(a.upper, false);
    body.extend(teeth(a.outer));
    body.extend(flowing(a.lower, false));
    let mut belly = flowing(a.belly, false);
    belly.extend(teeth(a.inner));
    let mut open = vec![on_plate(belly)];
    open.extend(a.open.iter().map(|w| on_plate(flowing(w, true))));
    let steel = if a.near { m::rack_steel() } else { m::skeleton() };
    let edge = m::arm_edge(a.near);
    let mut parts = vec![Part::mesh(
        a.file,
        [0.0, 0.0],
        2.0,
        lever(&on_plate(body), &open, a.lean, ARM_EDGE),
        vec![steel.clone(), edge.clone(), m::wall()],
    )];
    if !a.back.is_empty() {
        parts.push(Part::mesh(
            &format!("{}_back", a.file),
            [0.0, 0.0],
            0.0,
            lever(&on_plate(a.back.to_vec()), &[], [0.0; 2], 0.6),
            vec![steel, edge, m::wall()],
        ));
    }
    parts
}

/// The casting's steel by place round the main dial (%, every 15 degrees clockwise from 12 o'clock): a row at each
/// distance from the dial's centre, from the lip outwards. On reference 02 the lip and the web beside it lie in shade at
/// the upper right and shine at the left; with an even metal they were lit alike all the way round.
const DIAL_SHARE: [[u8; 24]; 5] = [
    [
        99, 95, 40, 34, 24, 19, 28, 82, 98, 87, 67, 86, 98, 84, 77, 98, 100, 100, 100, 100, 100, 100, 97, 92,
    ],
    [
        95, 97, 57, 43, 30, 24, 42, 93, 100, 99, 91, 99, 97, 64, 39, 40, 54, 78, 98, 100, 98, 83, 98, 93,
    ],
    [
        100, 99, 87, 70, 57, 64, 79, 93, 100, 98, 74, 98, 100, 97, 56, 53, 96, 100, 100, 100, 99, 95, 96, 100,
    ],
    [
        98, 74, 95, 73, 78, 71, 71, 72, 92, 80, 73, 98, 100, 98, 79, 73, 98, 98, 74, 71, 83, 99, 100, 100,
    ],
    [
        100, 100, 100, 100, 100, 100, 100, 100, 100, 100, 100, 100, 100, 100, 100, 100, 100, 100, 100, 100, 100, 100,
        100, 100,
    ],
];
/// The first row's distance from the dial's centre, and the way to the next (px).
const DIAL_FROM: (f32, f32) = (212.0, 5.0);

/// The two turned rings' steel by place (%, every 3 degrees clockwise from 12 o'clock), solved from the light measured
/// on the plain rings with all three keys. So their light is reference 02's, but at most 0.09 linear under a figure,
/// about 0.20 where a hand passes, and 0.45 at the rev ring's foot, right of the lettering (142 to 160 degrees).
const REV_STEEL: [u8; 120] = [
    17, 17, 20, 35, 40, 39, 34, 20, 19, 19, 19, 19, 26, 28, 30, 30, 21, 22, 22, 23, 25, 54, 62, 63, 56, 29, 29, 29, 28,
    29, 49, 54, 53, 44, 29, 25, 25, 25, 27, 30, 32, 34, 38, 50, 59, 67, 77, 86, 97, 99, 100, 98, 94, 79, 53, 45, 45,
    44, 44, 44, 45, 45, 45, 46, 47, 49, 47, 34, 29, 30, 29, 29, 30, 31, 35, 40, 44, 49, 61, 73, 77, 67, 37, 36, 34, 33,
    33, 55, 56, 52, 44, 29, 28, 27, 23, 22, 21, 21, 20, 20, 19, 19, 18, 18, 19, 20, 21, 22, 22, 20, 20, 20, 20, 20, 37,
    42, 42, 36, 20, 17,
];
const POWER_STEEL: [u8; 120] = [
    93, 100, 96, 86, 79, 75, 73, 34, 35, 35, 33, 32, 68, 67, 67, 66, 66, 65, 63, 61, 60, 58, 57, 55, 46, 25, 18, 18,
    18, 25, 44, 50, 46, 37, 28, 22, 22, 22, 21, 21, 21, 21, 21, 23, 25, 28, 31, 36, 41, 43, 42, 42, 42, 42, 43, 45, 47,
    48, 50, 52, 54, 57, 61, 64, 66, 65, 62, 60, 57, 54, 51, 48, 47, 48, 50, 51, 53, 54, 55, 57, 59, 61, 63, 64, 63, 59,
    56, 53, 51, 50, 50, 51, 50, 46, 42, 37, 33, 30, 29, 29, 30, 31, 34, 37, 40, 41, 43, 46, 47, 37, 34, 38, 40, 43, 94,
    99, 95, 88, 86, 88,
];

/// The brushed disc's share of a small dial's radius; the marks start at 0.78.
const SUB_DISC: f32 = 0.765;

/// How wide a long arm's polished edge is (px).
const ARM_EDGE: f32 = 1.2;

/// A screwed tab at 12 o'clock: straight sides `w` px either way from `r0` out to `r1`, where each side (left, right)
/// flares into the tick ring with a fillet of `q` px, as the open ring's rounded corners show, or with none (0) ends
/// straight.
fn tab(cx: f32, cy: f32, w: f32, r0: f32, r1: f32, q: [f32; 2]) -> Outline {
    let side = |q: f32| {
        let mut side = vec![[w - 1.6, -r0], [w, -r0 - 1.6]];
        if q > 0.0 {
            for k in 0..=6 {
                let (s, c) = (k as f32 * std::f32::consts::FRAC_PI_2 / 6.0).sin_cos();
                side.push([w + q - q * c, -(r1 - q) - q * s]);
            }
        } else {
            side.push([w, -r1]);
        }
        side
    };
    let left = side(q[0]).into_iter().rev().map(|p| [-p[0], p[1]]);
    outline(
        side(q[1])
            .into_iter()
            .chain(left)
            .map(|p| [cx + p[0], cy + p[1]])
            .collect(),
    )
}

/// `o` rotated `deg` degrees clockwise on screen round `about`.
fn rotated(o: Outline, deg: f32, about: [f32; 2]) -> Outline {
    let (s, c) = deg.to_radians().sin_cos();
    let points = o
        .points
        .iter()
        .map(|p| {
            let (x, y) = (p[0] - about[0], p[1] - about[1]);
            [about[0] + x * c - y * s, about[1] + x * s + y * c]
        })
        .collect();
    outline(points)
}

/// A polygon with its corners rounded by about `r` px (a quadratic at each corner).
fn rounded(poly: &[[f32; 2]], r: f32) -> Outline {
    let n = poly.len();
    let mut pts = Vec::new();
    for i in 0..n {
        let (a, b, c) = (poly[(i + n - 1) % n], poly[i], poly[(i + 1) % n]);
        let toward = |q: [f32; 2]| {
            let (dx, dy) = (q[0] - b[0], q[1] - b[1]);
            let l = dx.hypot(dy).max(1e-3);
            let t = (r * 1.4).min(l * 0.45) / l;
            [b[0] + dx * t, b[1] + dy * t]
        };
        let (p, q) = (toward(a), toward(c));
        for k in 0..=8 {
            let t = k as f32 / 8.0;
            let u = 1.0 - t;
            pts.push([
                u * u * p[0] + 2.0 * u * t * b[0] + t * t * q[0],
                u * u * p[1] + 2.0 * u * t * b[1] + t * t * q[1],
            ]);
        }
    }
    outline(pts)
}

/// The housing's outline (reference 02): a Catmull-Rom curve through [`g::HULL`] and its mirror.
fn hull() -> Outline {
    let half: Vec<[f32; 2]> = g::HULL
        .iter()
        .map(|p| [g::C[0] + p[0] * g::REF, g::C[1] + p[1] * g::REF])
        .collect();
    let mut ring = half.clone();
    ring.extend(
        half[1..half.len() - 1]
            .iter()
            .rev()
            .map(|p| [2.0 * g::C[0] - p[0], p[1]]),
    );
    let n = ring.len();
    let mut pts = Vec::new();
    for i in 0..n {
        let (a, b, c, d) = (ring[(i + n - 1) % n], ring[i], ring[(i + 1) % n], ring[(i + 2) % n]);
        for k in 0..8 {
            let t = k as f32 / 8.0;
            let f = |q: usize| {
                0.5 * (2.0 * b[q]
                    + (c[q] - a[q]) * t
                    + (2.0 * a[q] - 5.0 * b[q] + 4.0 * c[q] - d[q]) * t * t
                    + (3.0 * b[q] - a[q] - 3.0 * c[q] + d[q]) * t * t * t)
            };
            pts.push([f(0), f(1)]);
        }
    }
    outline(pts)
}

/// The two traced edges of both pairs of openings: each pocket's outer edge, or its hole.
fn opening_edges(upper: &[[f32; 2]], lower: &[[f32; 2]]) -> Vec<Outline> {
    let mut v = Vec::new();
    for sx in [1.0_f32, -1.0] {
        for (edge, r) in [(upper, 9.0), (lower, 7.0)] {
            let at = |p: &[f32; 2]| [g::C[0] + sx * p[0] * g::REF, g::C[1] + p[1] * g::REF];
            v.push(rounded(&edge.iter().map(at).collect::<Vec<_>>(), r));
        }
    }
    v
}

/// The housing's four openings: the outer edge of each milled pocket.
fn openings() -> Vec<Outline> {
    opening_edges(&g::UPPER_OUT, &g::LOWER_OUT)
}

/// The holes inside the pockets of [`openings`].
fn opening_holes() -> Vec<Outline> {
    opening_edges(&g::UPPER_IN, &g::LOWER_IN)
}

/// Smooth minimum: a fillet of about `k` px where two borders meet.
fn smin(a: f32, b: f32, k: f32) -> f32 {
    let h = (0.5 + 0.5 * (b - a) / k).clamp(0.0, 1.0);
    b + (a - b) * h - k * h * (1.0 - h)
}

/// A smooth step from 0 (at `a`) to 1 (at `b`).
fn ease(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// Where two circles (centre and radius) cross, on the side that `toward` points to.
fn crossing(a: [f32; 3], b: [f32; 3], toward: [f32; 2]) -> [f32; 2] {
    let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
    let far = dx.hypot(dy).max(1e-3);
    let (ux, uy) = (dx / far, dy / far);
    let along = (far * far + a[2] * a[2] - b[2] * b[2]) / (2.0 * far);
    let off = (a[2] * a[2] - along * along).max(0.0).sqrt();
    let off = if toward[1] * ux > toward[0] * uy { off } else { -off };
    [a[0] + ux * along - uy * off, a[1] + uy * along + ux * off]
}

/// Points 1.2 px apart along a circle round `c`, from the direction of `from` to that of `to` the short way round.
fn arc(c: [f32; 2], r: f32, from: [f32; 2], to: [f32; 2]) -> Vec<[f32; 2]> {
    use core::f32::consts::{PI, TAU};
    let angle = |p: [f32; 2]| (p[1] - c[1]).atan2(p[0] - c[0]);
    let start = angle(from);
    let turn = (angle(to) - start + PI).rem_euclid(TAU) - PI;
    let n = ((turn.abs() * r / 1.2) as usize).max(2);
    (0..n)
        .map(|k| {
            let (s, q) = (start + turn * k as f32 / n as f32).sin_cos();
            [c[0] + r * q, c[1] + r * s]
        })
        .collect()
}

/// The three fields of the left carrier between two sub-dials and the rim, by one measure ([`g::PLATE`]): the top one,
/// the left one, the right one. Three arcs follow the rim and the two sub-dials, with a rounded corner between each.
fn carrier_fields([out, keep, end, tip]: [f32; 4]) -> [Outline; 3] {
    let o = [g::L[0], g::L[1]];
    let [left, right, foot] = g::SUBS;
    [[left, right], [foot, left], [right, foot]].map(|[a, b]| {
        let round = |c: [f32; 2], r: f32| [c[0], c[1], r];
        let to = |p: [f32; 2], q: [f32; 2]| [q[0] - p[0], q[1] - p[1]];
        let beyond = |p: [f32; 2]| [2.0 * p[0] - o[0], 2.0 * p[1] - o[1]];
        let rim = round(o, out - end);
        let (at_a, at_b) = (
            crossing(rim, round(a, keep + end), to(a, b)),
            crossing(rim, round(b, keep + end), to(b, a)),
        );
        let away = [a[0] + b[0] - 2.0 * o[0], a[1] + b[1] - 2.0 * o[1]];
        let corner = crossing(round(a, keep + tip), round(b, keep + tip), away);
        outline(
            [
                arc(o, out, at_a, at_b),
                arc(at_b, end, beyond(at_b), b),
                arc(b, keep, at_b, corner),
                arc(corner, tip, b, a),
                arc(a, keep, corner, at_a),
                arc(at_a, end, a, beyond(at_a)),
            ]
            .concat(),
        )
    })
}

/// How far a point lies inside the nearest of these outlines (px, negative outside; more than 9 px outside an
/// outline's box it is only the way to the box).
fn within(outlines: &[(Outline, [f32; 4])], x: f32, y: f32) -> f32 {
    outlines
        .iter()
        .map(|(o, [x0, y0, x1, y1])| {
            let off = (x0 - x).max(x - x1).max(y0 - y).max(y - y1);
            if off > 9.0 {
                -off
            } else {
                inner_distance(o, x, y)
            }
        })
        .fold(f32::MIN, f32::max)
}

/// The four rounded windows between the arms of an X (`[_, r, arm, hub]`: inside radius `r`, `arm` either side
/// of each arm's middle, outside the hub's disc), positive inside a window, centred on the origin.
fn x_windows(x: f32, y: f32, [_, r, arm, hub]: [f32; 4], fillet: f32) -> f32 {
    let bar = (x - y).abs().min((x + y).abs()) * core::f32::consts::FRAC_1_SQRT_2;
    let d = x.hypot(y);
    smin(smin(r - d, bar - arm, fillet), d - hub, fillet)
}

/// A pierced disc: radius `size[0]`, four rounded windows ([`x_windows`]), its edges rounded over `edge` px.
fn x_frame(size: [f32; 4], fillet: f32, h: f32, edge: f32) -> Mesh {
    let outer = size[0];
    cast(
        [-outer - 2.0, -outer - 2.0, outer + 2.0, outer + 2.0],
        1.0,
        0.0,
        |x, y| (outer - x.hypot(y)).min(-x_windows(x, y, size, fillet)),
        |_, _, d| h + round_over(d, edge),
        |_, _, d| u8::from(d < 1.6),
    )
}

/// A ring with a round top (a rolled bezel) from radius `a` to `b`, its crown `h` high.
fn tube_ring(a: f32, b: f32, h: f32) -> Mesh {
    cast(
        [-b - 2.0, -b - 2.0, b + 2.0, b + 2.0],
        1.0,
        0.0,
        |x, y| (b - x.hypot(y)).min(x.hypot(y) - a),
        |_, _, d| {
            let w = (b - a) * 0.5;
            h * (1.0 - (1.0 - (d / w).min(1.0)).powi(2)).max(0.0).sqrt()
        },
        |_, _, _| 0,
    )
}

/// Turns `m` by `deg` clockwise about the origin.
fn turned(mut m: Mesh, deg: f32) -> Mesh {
    let (sn, cs) = deg.to_radians().sin_cos();
    for v in &mut m.verts {
        *v = [v[0] * cs - v[1] * sn, v[0] * sn + v[1] * cs, v[2]];
    }
    m
}

/// The V bracket that carries a centre ruby (reference 02 at 9x): a round boss `at` px from the centre towards
/// `deg`, and two legs that run on from its flanks, `lean` degrees either way, under the rim. Its top falls by
/// `tip` degrees towards the hub, so that no bracket outshines the cross.
fn jewel_bracket(at: f32, deg: f32, lean: f32, tip: f32) -> Mesh {
    const BOSS: f32 = 12.4;
    const LEG: f32 = 4.1;
    let r = g::C[2];
    let (sn, cs) = lean.to_radians().sin_cos();
    let leg = |x: f32, y: f32| {
        let (along, off) = (x * sn - y * cs, x * cs + y * sn - (BOSS - LEG));
        LEG - along.min(0.0).hypot(off)
    };
    let m = cast(
        [-0.24 * r, -0.46 * r, 0.24 * r, -at + 0.08 * r],
        0.6,
        0.0,
        |x, y| {
            let (qx, qy) = (x, y + at);
            let legs = leg(qx, qy).max(leg(-qx, qy));
            let body = -smin(-legs, qx.hypot(qy) - BOSS, 4.0);
            body.min(0.445 * r - x.hypot(y))
        },
        |_, y, d| 2.5 + (BOSS - at - y) * tip.to_radians().tan() + round_over(d, 1.8),
        |_, _, d| u8::from(d < 0.9),
    );
    turned(m, deg)
}

/// The cock that carries one of the right dial's rubies (reference 02 at 10x): a ring round the stone and a stem
/// that widens into the cross's hub.
fn right_cock(at: f32, deg: f32, hub: f32) -> Mesh {
    let m = cast(
        [-12.0, -at - 11.0, 12.0, -hub + 5.0],
        0.5,
        0.0,
        |x, y| {
            let boss = 8.7 - x.hypot(y + at);
            let stem = (3.1 - x.abs()).min(y + at);
            let arm = -smin(-boss, -stem, 3.0);
            -smin(-arm, x.hypot(y) - hub + 1.0, 7.0)
        },
        |_, _, d| 2.0 + round_over(d, 1.4),
        |_, _, d| u8::from(d < 0.7),
    );
    turned(m, deg)
}

/// Signed distance from `(x, y)` to an outline: positive inside.
fn inner_distance(o: &Outline, x: f32, y: f32) -> f32 {
    let n = o.points.len();
    let (mut best, mut inside) = (f32::MAX, false);
    for i in 0..n {
        let (a, b) = (o.points[i], o.points[(i + 1) % n]);
        let (ex, ey) = (b[0] - a[0], b[1] - a[1]);
        let (wx, wy) = (x - a[0], y - a[1]);
        let t = ((wx * ex + wy * ey) / (ex * ex + ey * ey).max(1e-9)).clamp(0.0, 1.0);
        best = best.min((wx - ex * t).hypot(wy - ey * t));
        if (a[1] > y) != (b[1] > y) && x < ex * (y - a[1]) / (b[1] - a[1]) + a[0] {
            inside = !inside;
        }
    }
    if inside {
        best
    } else {
        -best
    }
}

/// The milled band between an opening's pocket and its hole, on a grid: how far across it a point lies, from the
/// pocket's edge (0) to the hole's (1), and how wide the band is there (px). The way across is the one heat takes
/// between the two, and both are measured along it in px: an edge milled at 30 degrees is 30 degrees steep in the
/// corners too, where the straight distance bent the slope and the polish showed dark spots.
struct Band {
    from: [f32; 2],
    step: f32,
    row: usize,
    heat: Vec<f32>,
    across: Vec<f32>,
    width: Vec<f32>,
}

impl Band {
    /// The grid reaches this far round the pocket (px): 7 steps more than the band's mesh, so the two line up.
    const PAD: f32 = 4.45;
    /// How far the width is evened out (px, one standard deviation).
    const EVEN: f32 = 1.2;

    fn new(pocket: &Outline, hole: &Outline) -> Self {
        // The unit tests never read this surface ([`cast`]).
        let step = if cfg!(test) { 1.4 } else { MILLED_STEP };
        let (x0, y0, x1, y1) = pocket.bounds();
        let from = [x0 - Self::PAD, y0 - Self::PAD];
        let count = |span: f32| ((span + 2.0 * Self::PAD) / step).ceil() as usize + 1;
        let (row, rows) = (count(x1 - x0), count(y1 - y0));
        let (mut heat, mut free) = (Vec::new(), Vec::new());
        // How far each point lies from the pocket's edge and from the hole's (px), straight at first.
        let (mut done, mut left) = (Vec::new(), Vec::new());
        for j in 0..rows {
            for i in 0..row {
                let (x, y) = (from[0] + i as f32 * step, from[1] + j as f32 * step);
                let (a, b) = (inner_distance(pocket, x, y), -inner_distance(hole, x, y));
                heat.push(a / (a + b).max(0.5));
                free.push(a > 0.0 && b > 0.0 && i > 0 && j > 0 && i + 1 < row && j + 1 < rows);
                done.push(a);
                left.push(b);
            }
        }
        // Inside the band each point settles at the mean of its four neighbours. The points beside it keep the
        // straight way across, so both edges stay on their outlines.
        for _ in 0..260 {
            for k in (0..heat.len()).filter(|&k| free[k]) {
                let mean = 0.25 * (heat[k - 1] + heat[k + 1] + heat[k - row] + heat[k + row]);
                heat[k] += 1.8 * (mean - heat[k]);
            }
        }
        // Then the way across is measured: each point lies one step further along it than the points behind it.
        let last = heat.len().saturating_sub(1);
        for sweep in 0..80 {
            for n in 0..=last {
                let k = if sweep % 2 == 0 { n } else { last - n };
                if !free.get(k).copied().unwrap_or(false) {
                    continue;
                }
                let (gx, gy) = (heat[k + 1] - heat[k - 1], heat[k + row] - heat[k - row]);
                let len = gx.hypot(gy).max(1e-9);
                let (gx, gy) = (gx / len, gy / len);
                let next = |px: &[f32], side: f32| {
                    let beside = if side * gx > 0.0 { px[k - 1] } else { px[k + 1] };
                    let above = if side * gy > 0.0 { px[k - row] } else { px[k + row] };
                    (step + gx.abs() * beside + gy.abs() * above) / (gx.abs() + gy.abs()).max(0.5)
                };
                (done[k], left[k]) = (next(&done, 1.0), next(&left, -1.0));
            }
        }
        let mut width: Vec<f32> = done.iter().zip(&left).map(|(a, b)| (a + b).max(0.5)).collect();
        let across = done.iter().zip(&width).map(|(a, w)| a / w).collect();
        let reach = (3.0 * Self::EVEN / step).ceil() as isize;
        let kernel: Vec<f32> = (-reach..=reach)
            .map(|d| (-0.5 * (d as f32 * step / Self::EVEN).powi(2)).exp())
            .collect();
        let total: f32 = kernel.iter().sum();
        for (next, len) in [(1, row), (row, rows)] {
            let old = width.clone();
            for (k, to) in width.iter_mut().enumerate() {
                let here = (k / next % len) as isize;
                let line = k as isize - here * next as isize;
                let sum: f32 = kernel
                    .iter()
                    .zip(here - reach..)
                    .map(|(share, at)| share * old[(line + at.clamp(0, len as isize - 1) * next as isize) as usize])
                    .sum();
                *to = sum / total;
            }
        }
        Self {
            from,
            step,
            row,
            heat,
            across,
            width,
        }
    }

    /// One of the grid's fields at a point.
    fn read(&self, field: &[f32], x: f32, y: f32) -> f32 {
        let place = |at: f32, from: f32, n: usize| {
            let at = ((at - from) / self.step).max(0.0);
            let cell = (at as usize).min(n.saturating_sub(2));
            (cell, (at - cell as f32).clamp(0.0, 1.0))
        };
        let (i, u) = place(x, self.from[0], self.row);
        let (j, v) = place(y, self.from[1], field.len() / self.row.max(1));
        let get = |i: usize, j: usize| field.get(j * self.row + i).copied().unwrap_or(0.0);
        (get(i, j) * (1.0 - u) + get(i + 1, j) * u) * (1.0 - v)
            + (get(i, j + 1) * (1.0 - u) + get(i + 1, j + 1) * u) * v
    }

    /// How far across the band a point lies (0 to 1), the band's width there (px), and the way into the opening.
    fn at(&self, x: f32, y: f32) -> (f32, f32, [f32; 2]) {
        let heat = |x: f32, y: f32| self.read(&self.heat, x, y);
        let into = [heat(x + 1.0, y) - heat(x - 1.0, y), heat(x, y + 1.0) - heat(x, y - 1.0)];
        let across = self.read(&self.across, x, y).clamp(0.0, 1.0);
        (across, self.read(&self.width, x, y), into)
    }
}

/// How high a rounded edge of radius `r` stands `d` px in from its border (0 at the border).
fn round_over(d: f32, r: f32) -> f32 {
    let u = (r - d).clamp(0.0, r);
    (r * r - u * u).max(0.0).sqrt()
}

/// A side pod's hole in the casting and the polished cone that falls from its rim to the dial.
struct Pod {
    at: [f32; 2],
    /// Radius of the hole (px).
    hole: f32,
    /// Width of the cone (px).
    cone: f32,
}

/// The two side pods (reference 02).
const PODS: [Pod; 2] = [
    Pod {
        at: [g::L[0], g::L[1]],
        hole: g::L[2] - 1.0,
        cone: 8.5,
    },
    Pod {
        at: [g::RT[0], g::RT[1]],
        hole: g::RT[2] + 4.5,
        cone: 10.0,
    },
];

/// Width of the even flank outside a pod's crest (px).
const FLANK: f32 = 9.5;

/// Where the dark groove runs behind the casting's outer rail (px in from the edge).
const GROOVE: f32 = 4.0;

/// Half the width of that groove where its share is `cut` (0 to 1), of the full one: it runs out to a point, so the
/// light line beside it is never broken by a change of tone.
fn groove_width(cut: f32) -> f32 {
    ease(0.12, 0.7, cut)
}

/// The least half width (px) at which a groove still has its dark metal, and over which it grows to its depth: the
/// casting's mesh has 0.5 px cells, and a finer groove broke into dots on it.
const GROOVE_LEAST: f32 = 0.38;

/// Width of the bright rail outside the groove (px), bevelled at [`CHAMFER`].
const RAIL: f32 = 2.6;

/// Px by which the traced outline ([`hull`]) is let out: the photo's edge runs that much outside it.
const LET_OUT: f32 = 1.0;

/// The gap between the main dial's radius and the casting's hole (px).
const DIAL_GAP: f32 = 0.8;

/// The arch's inner edge, px across from its bright line and the slope there in degrees (positive falls
/// towards the main dial), read off reference 02 on both sides: a slim raised rail whose flank mirrors the
/// sky on the left and on the right, a dark wall, and the lower web's fillet.
const ARCH: [(f32, f32); 11] = [
    (-5.5, 0.0),
    (-4.4, 3.0),
    (-3.2, 2.0),
    (-2.4, -20.0),
    (-1.0, -20.0),
    (0.8, -11.0),
    (1.9, 60.0),
    (3.9, 60.0),
    (4.6, 14.0),
    (6.5, 4.0),
    (8.5, 0.0),
];

/// How far out from the main dial the casting starts to roll down to it (px).
const ROLL_FROM: f32 = 12.0;

/// That roll: px from [`ROLL_FROM`] inwards, and the slope in degrees.
const ROLL: [(f32, f32); 5] = [(0.0, 0.0), (6.0, 2.0), (9.0, 4.0), (10.4, 14.0), (12.0, 40.0)];

/// The slope of the openings' polished chamfer (degrees): it mirrors the windscreen, 30° up.
const CHAMFER: f32 = 30.0;

/// The height lost up to `q` when the slope (degrees, positive falling) runs straight between `nodes`.
fn fall(q: f32, nodes: &[(f32, f32)]) -> f32 {
    let mut lost = 0.0;
    for pair in nodes.windows(2) {
        let [(from, a), (to, b)] = *pair else {
            continue;
        };
        let (a, b) = (a.to_radians().tan(), b.to_radians().tan());
        let d = (q - from).clamp(0.0, to - from);
        lost += a * d + 0.5 * (b - a) * d * d / (to - from);
    }
    lost
}

/// Where the dark groove inside the arch's rail lies, the foot of its wall and the lip of an opening beside it (px
/// across from the rail's bright line, as in [`ARCH`]).
const ARCH_GROOVE: f32 = 2.95;
/// See [`ARCH_GROOVE`].
const ARCH_FOOT: f32 = 3.9;
/// See [`ARCH_GROOVE`].
const LIP_AT: f32 = 4.2;

/// Px out from the main dial's axis over which the groove beside an upper opening passes from the arch to the
/// opening's own edge.
const LIP_RUN: [f32; 2] = [248.0, 286.0];

/// The arch's bright line: how far it stands off the main dial's centre (px) and how it leans (degrees).
const ARCH_LINE: [f32; 2] = [219.7, 28.9];

/// The arch over the main dial is a raised band; the casting steps down from it to the webs beside the dial.
struct ArchStep {
    /// How much of the step, and of the arch's bright rail, stands here (0 to 1).
    on: f32,
    /// How much of the groove inside the rail (0 to 1): beside an opening it runs on after the rail has gone.
    groove: f32,
    /// The way across: px from the rail's bright line, positive towards the dial.
    across: f32,
    /// How far the casting has come down here (px).
    drop: f32,
}

/// The arch's step at a point, traced on reference 02: its line runs straight over the main dial's shoulders, bends
/// into the dial's rim between 40 and 20 degrees from 12 o'clock, and follows the lip of an upper opening
/// (`lip`, [`lip_line`]) on its way out, where the rail fades and the groove stays.
fn arch_step(x: f32, y: f32, lip: &[[f32; 2]]) -> ArchStep {
    let (dx, dy) = ((x - g::C[0]).abs(), g::C[1] - y);
    let (s, k) = ARCH_LINE[1].to_radians().sin_cos();
    let rim = 214.4 - dx.hypot(dy);
    let line = ARCH_LINE[0] - dx * s - dy * k;
    let mut across = rim + (line - rim) * ease(20.0, 40.0, dx.atan2(dy).to_degrees());
    let on = ease(292.0, 236.0, dx) * (1.0 - ease(-170.0, -70.0, y));
    let mut groove = if on > 0.5 { 1.0 } else { 0.0 };
    // Beside an opening the lip takes the place of the web's fillet, and the groove is cut on its own.
    let (mut fillet, mut cut) = (1.0, 0.0);
    if dx > 200.0 {
        across += (LIP_AT + right_of(lip, g::C[0] - dx, y) - across) * ease(206.0, 222.0, dx);
        groove = ease(300.0, 272.0, dx) * (1.0 - ease(-125.0, -105.0, y));
        fillet = 1.0 - ease(222.0, 242.0, dx);
        if groove > 0.03 {
            let shape = ease(1.9 * groove, 0.85 * groove, (across - ARCH_GROOVE).abs());
            cut = 3.0 * ease(200.0, 215.0, dx) * ease(0.0, 0.3, groove) * shape;
        }
    }
    let wall = fall(across.min(ARCH_FOOT), &ARCH);
    let step = wall + fillet * (fall(across, &ARCH) - wall);
    ArchStep {
        on,
        groove,
        across,
        drop: on * step + (1.0 - on) * cut,
    }
}

/// The left upper opening's lip under the arch as a line from the arch outwards: the arch's own straight line,
/// [`LIP_AT`] px inside its rail, then [`g::LIP`].
fn lip_line() -> Vec<[f32; 2]> {
    let (s, k) = ARCH_LINE[1].to_radians().sin_cos();
    let mut p: Vec<[f32; 2]> = [150.0_f32, 185.0, 216.0]
        .iter()
        .map(|dx| [g::C[0] - dx, g::C[1] - (ARCH_LINE[0] - LIP_AT - dx * s) / k])
        .collect();
    p.extend(
        g::LIP
            .iter()
            .map(|q| [g::C[0] + q[0] * g::REF, g::C[1] + q[1] * g::REF]),
    );
    // A Catmull-Rom curve whose ends run straight on.
    let n = p.len();
    let end = |a: [f32; 2], b: [f32; 2]| [2.0 * a[0] - b[0], 2.0 * a[1] - b[1]];
    let at = |i: usize| match i {
        0 => end(p[0], p[1]),
        i if i > n => end(p[n - 1], p[n - 2]),
        i => p[i - 1],
    };
    let mut line = Vec::new();
    for i in 1..n {
        let (a, b, c, d) = (at(i - 1), at(i), at(i + 1), at(i + 2));
        for step in 0..8 {
            let t = step as f32 / 8.0;
            line.push(core::array::from_fn(|q| {
                0.5 * (2.0 * b[q]
                    + (c[q] - a[q]) * t
                    + (2.0 * a[q] - 5.0 * b[q] + 4.0 * c[q] - d[q]) * t * t
                    + (3.0 * b[q] - a[q] - 3.0 * c[q] + d[q]) * t * t * t)
            }));
        }
    }
    line.push(p[n - 1]);
    line
}

/// The distance from `(x, y)` to the open line `p` (px): positive on the side towards the dial, for a line that runs
/// outwards on the left.
fn right_of(p: &[[f32; 2]], x: f32, y: f32) -> f32 {
    let (mut best, mut side) = (f32::MAX, 1.0);
    for pair in p.windows(2) {
        let [a, b] = *pair else { continue };
        let (ex, ey) = (b[0] - a[0], b[1] - a[1]);
        let (wx, wy) = (x - a[0], y - a[1]);
        let t = ((wx * ex + wy * ey) / (ex * ex + ey * ey).max(1e-9)).clamp(0.0, 1.0);
        let d = (wx - ex * t).hypot(wy - ey * t);
        if d < best {
            best = d;
            side = if ex * wy - ey * wx > 0.0 { -1.0 } else { 1.0 };
        }
    }
    best * side
}

/// The nearer pod: the distance from its hole (px) and the width of its cone.
fn pod_at(x: f32, y: f32) -> (f32, f32) {
    PODS.iter()
        .map(|p| ((x - p.at[0]).hypot(y - p.at[1]) - p.hole, p.cone))
        .fold((f32::MAX, 0.0), |a, b| if b.0 < a.0 { b } else { a })
}

/// From 1 at `q` = 0 to 0 at 1 with one even slope between, eased at both ends, so a rim's flank
/// takes the light as one broad band.
fn even_ramp(q: f32) -> f32 {
    let (a, b) = (0.22_f32, 0.62_f32);
    let area = 0.5 * a + (b - a) + 0.5 * (1.0 - b);
    let q = q.clamp(0.0, 1.0);
    let s = if q < a {
        q * q / (2.0 * a)
    } else if q < b {
        q - 0.5 * a
    } else {
        area - (1.0 - q).powi(2) / (2.0 * (1.0 - b))
    };
    1.0 - s / area
}

/// The width of a pod's cone where the casting is `w` px wide.
fn cone_width(cone: f32, w: f32) -> f32 {
    smin(cone, 0.52 * w, 5.0)
}

/// A pod's rolled rim over the face (px), `p` px from its hole, where the casting is `w` px wide: a
/// polished cone rises from the dial to a rounded crest, then an even flank runs out into the face.
fn pod_rim(p: f32, cone: f32, w: f32) -> f32 {
    let cone = cone_width(cone, w).max(1e-3);
    // It narrows evenly where the casting does: at a hard limit its light was cut off.
    let fit = smin(w / 21.0, 1.0, 0.5);
    let crest = 4.5 * fit;
    let rise = if p < cone {
        crest - 11.0 * fit * (1.0 - p / cone).max(0.0).powf(1.12)
    } else {
        crest * even_ramp((p - cone) / (FLANK * fit).max(1e-3))
    };
    rise - 0.55 * fit * (1.0 - (p - cone).abs() / 1.6).max(0.0).powi(2)
}

/// The milled edge of an upper opening by the way its side faces (the direction into the opening, degrees down
/// from level towards the dial): how far across the band each of its three faces ends (0 at the outer edge, 1 at
/// the hole) and their slopes (degrees, positive falls into the opening). Reference 02 has, over the pod, a
/// bevel, a wall and a fine lip; at the far corner a broad bevel and a floor; under the arch a dark groove and
/// a broad lip; beside the dial a slim bevel and a ledge. The slopes mirror the same parts of the cabin.
const MILLED: [(f32, [(f32, f32); 3]); 4] = [
    (-64.0, [(0.50, 17.0), (0.82, 50.0), (1.0, -28.0)]),
    (0.0, [(0.50, 34.0), (0.75, 15.0), (1.0, 15.0)]),
    (61.0, [(0.46, 27.0), (0.74, -18.0), (1.0, -11.0)]),
    (192.0, [(0.45, 17.0), (0.62, 55.0), (1.0, -2.0)]),
];

/// [`MILLED`] between its sides, for a border that faces `deg`.
fn milled_faces(deg: f32) -> [(f32, f32); 3] {
    let n = MILLED.len();
    let deg = (deg - MILLED[0].0).rem_euclid(360.0) + MILLED[0].0;
    let k = MILLED.iter().rposition(|side| side.0 <= deg).unwrap_or(0);
    let (a, b) = (MILLED[k], MILLED[(k + 1) % n]);
    let to = if k + 1 == n { b.0 + 360.0 } else { b.0 };
    let u = ((deg - a.0) / (to - a.0).max(1e-3)).clamp(0.0, 1.0);
    core::array::from_fn(|i| {
        (
            a.1[i].0 + (b.1[i].0 - a.1[i].0) * u,
            a.1[i].1 + (b.1[i].1 - a.1[i].1) * u,
        )
    })
}

/// An upper opening's milled edge under the face (px), `t` of the way across a band `w` px wide whose border
/// faces `deg` ([`MILLED`]), and the hole's own rounded edge. Under the arch the first face is the groove beside the
/// lip: near the dial the arch brings that groove itself ([`arch_step`]), so there the edge is the lip alone, and
/// `far` (0 to 1) says how much of the groove is the edge's own.
fn milled_edge(t: f32, w: f32, deg: f32, far: f32) -> f32 {
    const E: f32 = 0.05;
    let [(mut t0, a), (mut t1, b), (_, c)] = milled_faces(deg);
    let (arch, [(groove, _), (line, _), _]) = MILLED[2];
    let off = (deg - MILLED[0].0).rem_euclid(360.0) + MILLED[0].0 - arch;
    let to_next = if off < 0.0 {
        arch - MILLED[1].0
    } else {
        MILLED[3].0 - arch
    };
    let lip = (1.0 - off.abs() / to_next).max(0.0) * (1.0 - far);
    t0 -= lip * groove;
    t1 -= lip * (line - 0.5);
    let nodes = [
        (0.0, a),
        (((t0 - E) * w).max(1e-3), a),
        ((t0 + E) * w, b),
        ((t1 - E) * w, b),
        ((t1 + E) * w, c),
        (w, c),
    ];
    -fall(t * w, &nodes) - 3.0 * ease(0.955, 1.0, t)
}

/// The step of the openings' milled edges (px): at the housing's own step they came out beaded.
const MILLED_STEP: f32 = 0.35;

/// The slope of the polished chamfer round a lower opening (degrees): it mirrors the lamps low in the cabin, so one
/// side is bright and the next dark.
const LOWER_SLOPE: f32 = 32.0;

/// How wide that chamfer counts at most in an opening's tip beside the main dial (px), and where this starts and is
/// full (px out from the dial's axis). The band is twice as wide in the tip: at the full slope the hole's short edge
/// there climbed so fast along itself that it shone as a speck.
const TIP_WIDTH: f32 = 8.5;
/// See [`TIP_WIDTH`].
const TIP_RUN: [f32; 2] = [150.0, 120.0];

/// The edge of a lower opening under the face, at the share `t` of its width `w` (px) from its border and `out` px
/// from the main dial's axis: one polished chamfer down to the hole (reference 02 at 9x).
fn chamfered_edge(t: f32, w: f32, out: f32) -> f32 {
    let tip = ease(TIP_RUN[0], TIP_RUN[1], out);
    let wide = w + (smin(w, TIP_WIDTH, 3.0) - w) * tip;
    -t * wide * LOWER_SLOPE.to_radians().tan()
}

/// The left carrier (px): the radius of a sub-dial's hole in it, the black seam round each raised plate, how high a
/// plate's face stands and how far its edges are rounded, and how far a window's walls fall to its foot.
const CARRIER_HOLE: f32 = 57.3;
/// See [`CARRIER_HOLE`].
const PLATE_SEAM: f32 = 1.2;
/// See [`CARRIER_HOLE`].
const PLATE_TOP: f32 = 14.2;
/// See [`CARRIER_HOLE`].
const PLATE_ROUND: f32 = 1.2;
/// See [`CARRIER_HOLE`].
const WINDOW_FALL: f32 = 7.0;

/// A ring whose top leans: by `deg` above 0 it is a dish (the outer edge stands higher), below 0 a
/// cone. Turned metal then shines on its own side of the dial, as on reference 02.
fn leaning(mut p: Part, deg: f32) -> Part {
    if let Shape::Lathe(profile) = &mut p.shape {
        let (r0, r1, _, _) = profile.extents();
        let (mid, k) = (0.5 * (r0 + r1), deg.to_radians().tan());
        for q in profile.points.iter_mut().filter(|q| q.z > 0.0) {
            q.z += (q.r - mid) * k;
        }
    }
    p
}

/// A sculpted metal body: the area where `field` (px to the nearest border, positive inside) is
/// positive, its top at `height(x, y, d)`, its borders walled down to `floor`. `slot` picks the
/// material. Cells on the border are clipped to it, so outlines and openings are smooth and the
/// openings are real holes.
fn cast(
    bounds: [f32; 4],
    step: f32,
    floor: f32,
    field: impl Fn(f32, f32) -> f32,
    height: impl Fn(f32, f32, f32) -> f32,
    slot: impl Fn(f32, f32, f32) -> u8,
) -> Mesh {
    use std::collections::HashMap;
    let [x0, y0, x1, y1] = bounds;
    // The unit tests read names and outlines, never this surface: a coarse grid spares them ten minutes.
    let step = if cfg!(test) { 4.0 * step } else { step };
    let (nx, ny) = (((x1 - x0) / step).ceil() as usize, ((y1 - y0) / step).ceil() as usize);
    let at = |i: usize, j: usize| [x0 + i as f32 * step, y0 + j as f32 * step];
    let mut d = Vec::with_capacity((nx + 1) * (ny + 1));
    for j in 0..=ny {
        for i in 0..=nx {
            let [x, y] = at(i, j);
            d.push(field(x, y));
        }
    }
    let id = |i: usize, j: usize| j * (nx + 1) + i;
    let (mut verts, mut faces, mut mats) = (Vec::new(), Vec::new(), Vec::new());
    // A vertex is a grid corner (a, a) or a border crossing on the grid edge (a, b), a < b.
    let mut index: HashMap<(usize, usize), u32> = HashMap::new();
    // A wall has its own top vertices, so smooth shading never smears the border.
    let mut walls: HashMap<u32, [u32; 2]> = HashMap::new();
    for j in 0..ny {
        for i in 0..nx {
            let c = [(i, j), (i + 1, j), (i + 1, j + 1), (i, j + 1)];
            if c.iter().all(|&(a, b)| d[id(a, b)] <= 0.0) {
                continue;
            }
            let mut poly: Vec<(u32, bool)> = Vec::new();
            for k in 0..4 {
                let (p, q) = (c[k], c[(k + 1) % 4]);
                let (ip, iq) = (id(p.0, p.1), id(q.0, q.1));
                let (dp, dq) = (d[ip], d[iq]);
                let (pp, pq) = (at(p.0, p.1), at(q.0, q.1));
                if dp > 0.0 {
                    let v = *index.entry((ip, ip)).or_insert_with(|| {
                        verts.push([pp[0], pp[1], height(pp[0], pp[1], dp)]);
                        (verts.len() - 1) as u32
                    });
                    poly.push((v, false));
                }
                if (dp > 0.0) != (dq > 0.0) {
                    let t = (dp / (dp - dq)).clamp(0.0, 1.0);
                    let x = pp[0] + (pq[0] - pp[0]) * t;
                    let y = pp[1] + (pq[1] - pp[1]) * t;
                    let v = *index.entry((ip.min(iq), ip.max(iq))).or_insert_with(|| {
                        verts.push([x, y, height(x, y, 0.0)]);
                        (verts.len() - 1) as u32
                    });
                    poly.push((v, true));
                }
            }
            if poly.len() < 3 {
                continue;
            }
            let [mx, my] = [x0 + (i as f32 + 0.5) * step, y0 + (j as f32 + 0.5) * step];
            let m = slot(mx, my, field(mx, my).max(0.0));
            for k in 0..poly.len() {
                let (a, b) = (poly[k], poly[(k + 1) % poly.len()]);
                if a.1 && b.1 {
                    let mut down = |v: u32| {
                        *walls.entry(v).or_insert_with(|| {
                            let [x, y, z] = verts[v as usize];
                            verts.push([x, y, z]);
                            verts.push([x, y, floor]);
                            [(verts.len() - 2) as u32, (verts.len() - 1) as u32]
                        })
                    };
                    let ([ta, wa], [tb, wb]) = (down(a.0), down(b.0));
                    faces.push(vec![ta, tb, wb, wa]);
                    mats.push(2);
                }
            }
            // Blender's y points up, so the order turns round.
            faces.push(poly.iter().rev().map(|v| v.0).collect());
            mats.push(m);
        }
    }
    Mesh {
        verts,
        faces,
        mats,
        smooth: true,
    }
}

/// The frame round the window (px out from its edge, reference 02): a rounded lip, a black groove, and a second,
/// softer ring that ends beside the lower tabs.
const WINDOW_LIP: [f32; 2] = [0.6, 8.0];
/// See [`WINDOW_LIP`].
const WINDOW_RING: [f32; 2] = [10.2, 15.0];
/// The lip across its width: px out from its inner edge, and the slope there in degrees (positive falls outwards).
/// Its long inner flank mirrors the lamps, its outer flank the dark.
const LIP_SHAPE: [(f32, f32); 6] = [
    (0.0, -60.0),
    (0.7, -28.0),
    (3.4, -28.0),
    (4.4, 0.0),
    (5.6, 30.0),
    (7.4, 62.0),
];
/// The same for the softer ring.
const RING_SHAPE: [(f32, f32); 5] = [(0.0, -50.0), (0.8, -14.0), (2.8, -10.0), (3.6, 0.0), (4.8, 14.0)];

/// The screws in the left carrier's plates (photo px of reference 02 from the pod's centre).
const LEFT_SCREWS: [[f32; 2]; 6] = [
    [-66.0, -102.0],
    [56.0, -104.0],
    [-122.0, 4.0],
    [120.0, -2.0],
    [-56.0, 106.0],
    [64.0, 102.0],
];

/// The box round the window and its frame: x from, y from, x to, y to.
fn window_bounds() -> [f32; 4] {
    let [cx, cy, r] = g::C;
    [
        cx - 0.58 * r - 17.0,
        cy + 0.4 * r,
        cx + 0.58 * r + 17.0,
        cy + 0.86 * r + 17.0,
    ]
}

/// Where the window's flat top lies (share of the main dial's radius below its centre).
const WINDOW_TOP: f32 = 0.52;

/// The window's sides and bottom (px to its edge, positive inside; reference 02): sides in line with the lower tabs,
/// a bottom arc concentric with the dial, and rounded corners. They run on under the tabs.
fn window_sides(x: f32, y: f32) -> f32 {
    let [cx, cy, r] = g::C;
    let (x, y) = ((x - cx).abs(), y - cy);
    let (from, to) = ([0.434 * r, WINDOW_TOP * r], [0.56 * r, 0.67 * r]);
    let (ex, ey) = (to[0] - from[0], to[1] - from[1]);
    let side = ((y - from[1]) * ex - (x - from[0]) * ey) / ex.hypot(ey);
    smin(0.86 * r - x.hypot(y), side, 9.0)
}

/// The window: [`window_sides`] under a flat top that the rev ring overlaps.
fn window_field(x: f32, y: f32) -> f32 {
    smin(window_sides(x, y), y - g::C[1] - WINDOW_TOP * g::C[2], 6.0)
}

/// The tabs over the rev ring: half their width and where they end (shares of the main dial's radius).
const TAB_HALF: f32 = 0.0445;
/// See [`TAB_HALF`].
const TAB_END: f32 = 0.7125;

/// A point beside the nearer lower tab: px out along it from the main dial's centre, and px across from its middle
/// towards the window.
fn beside_tab(x: f32, y: f32) -> [f32; 2] {
    use core::f32::consts::FRAC_1_SQRT_2;
    let (x, y) = ((x - g::C[0]).abs(), y - g::C[1]);
    [(y + x) * FRAC_1_SQRT_2, (y - x) * FRAC_1_SQRT_2]
}

/// The black joint between a lower tab and the steel plate over the window (px to its edge, positive inside): from
/// the rev ring down to the end of the tab (reference 02).
fn tab_joint(x: f32, y: f32) -> f32 {
    let ([along, across], half) = (beside_tab(x, y), TAB_HALF * g::C[2]);
    (across - half + 1.0)
        .min(half + 1.3 - across)
        .min(along - 0.55 * g::C[2])
        .min(TAB_END * g::C[2] - along)
}

/// How far past the frame's upper end a point lies (px): the frame starts under the ends of the lower tabs.
fn frame_end(x: f32, y: f32) -> f32 {
    let below = y - g::C[1] - WINDOW_TOP * g::C[2] - 12.0;
    (beside_tab(x, y)[0] - TAB_END * g::C[2] + 1.0).max(below)
}

/// One tooth of a watch wheel, as the car's (reference 11 at 3x): a filleted root, straight flanks and a round tip,
/// in fractions of the pitch angle and of the tooth's height.
const TOOTH: [[f32; 2]; 12] = [
    [-0.50, 0.0],
    [-0.34, 0.0],
    [-0.27, 0.10],
    [-0.23, 0.50],
    [-0.18, 0.80],
    [-0.10, 0.95],
    [0.0, 1.0],
    [0.10, 0.95],
    [0.18, 0.80],
    [0.23, 0.50],
    [0.27, 0.10],
    [0.34, 0.0],
];

/// The outline of `teeth` teeth ([`TOOTH`]) from the root `r_root` up to `r_tip`, a tooth straight up.
fn toothed(r_root: f32, r_tip: f32, teeth: usize) -> Vec<[f32; 2]> {
    let pitch = 360.0 / teeth as f32;
    (0..teeth)
        .flat_map(|i| {
            TOOTH.map(|[along, up]| polar(0.0, 0.0, r_root + (r_tip - r_root) * up, (i as f32 + along) * pitch))
        })
        .collect()
}

/// The plate's materials.
mod m {
    use super::{mat, metal, Mat};

    /// The housing's flats: bright brushed aluminium, milled from billet as the real car's
    /// (board v2.9, reference 02; TJX 2026-12-16 lifted the 0.20 cap for this dash).
    pub fn housing() -> Mat {
        // A fine satin, not a linear brush: the real casting reflects soft light with no streaks. No
        // bead bump either: under a narrow light it read as cast grit.
        let satin = |color: [f32; 3], rough: f32| mat::polished(color).rough(rough);
        match super::skin().as_str() {
            "black_titanium" => satin([0.085, 0.086, 0.096], 0.36),
            "rose_gold" => satin([0.80, 0.45, 0.33], 0.30),
            // Pearl under a polished glaze: half metallic, so its curves keep their shading.
            "white_ceramic" => satin([0.95, 0.94, 0.91], 0.40)
                .set("metallic", 0.55)
                .set("coat", 1.0)
                .set("coat_rough", 0.05),
            "obsidian" => mat::forged(
                &format!(r"{}\{}.png", super::DIGITAL_MASTERS, super::OBSIDIAN.name),
                700.0,
            )
            .set("coat", 1.0)
            .set("coat_rough", 0.03)
            .set("dark", 0.002)
            .set("light", 0.022)
            .set("sparkle", 0.4),
            "burnt_titanium" => satin([0.52, 0.36, 0.21], 0.30),
            "forged_carbon" => mat::forged(super::SKIN_CARBON, super::SKIN_CARBON_TILE)
                .set("coat", 1.0)
                .set("coat_rough", 0.10)
                .set("dark", 0.0025)
                .set("light", 0.26)
                .set("direction", super::SKIN_DIRECTION)
                .set("aniso", 0.55),
            // Blasted and lightly polished, as the real casting: a fine grain under a soft sheen.
            _ => mat::machined_alu()
                .color([0.86, 0.875, 0.90])
                .rough(0.25)
                .set("grain", 0.5),
        }
        .named("housing_satin")
    }
    /// A movement metal in the skin's own colour: `steel` for the real car, else the skin's metal at
    /// the same brightness, so every contrast measured on the steel holds.
    fn tone(steel: [f32; 3]) -> [f32; 3] {
        let hue = match super::skin().as_str() {
            "white_ceramic" => [1.62, 1.00, 0.40],
            "rose_gold" => [1.38, 0.90, 0.72],
            "burnt_titanium" => [1.16, 0.98, 0.78],
            "black_titanium" => [0.66, 0.67, 0.71],
            "forged_carbon" => [0.80, 0.80, 0.82],
            _ => [1.0; 3],
        };
        // Over the cap, all three channels come down together: capping red alone turned gold green.
        let full = [0, 1, 2].map(|i| steel[i] * hue[i]);
        let over = full.iter().fold(0.97_f32, |m, v| m.max(*v)) / 0.97;
        full.map(|v| v / over)
    }
    /// The three bezels: the housing's metal, except on the forged carbon skin, whose flakes are
    /// noise on so thin a ring, so it takes a dark satin metal.
    pub fn bezel() -> Mat {
        if super::skin() == "forged_carbon" {
            return mat::machined_alu()
                .color([0.13, 0.13, 0.14])
                .rough(0.32)
                .named("bezel_satin");
        }
        // Heated titanium: straw and bronze on the arms, blue on the rings.
        if super::skin() == "burnt_titanium" {
            return mat::machined_alu()
                .color([0.17, 0.20, 0.40])
                .rough(0.28)
                .named("bezel_satin");
        }
        if super::skin() == "white_ceramic" {
            return mat::machined_alu()
                .color([0.93, 0.66, 0.30])
                .rough(0.28)
                .named("bezel_satin");
        }
        housing()
    }
    /// The polished anglage round the housing, the openings and every bezel's edge.
    pub fn anglage() -> Mat {
        let edge = match super::skin().as_str() {
            "black_titanium" => [0.24, 0.24, 0.265],
            "rose_gold" => [0.96, 0.60, 0.45],
            "white_ceramic" => [0.98, 0.72, 0.36],
            "obsidian" => [0.12, 0.12, 0.135],
            "burnt_titanium" => [0.30, 0.36, 0.72],
            "forged_carbon" => [0.40, 0.40, 0.42],
            _ => metal::ALUMINIUM,
        };
        mat::polished(edge).rough(0.20).named("anglage_polished")
    }
    /// The openings' milled edges: the same metal, polished softer. At 0.20 a corner mirrored the gaps between the
    /// lamps as dark spots.
    pub fn opening_edge() -> Mat {
        anglage().rough(0.28).named("opening_edge")
    }
    /// The casting's metal, darker by place round the main dial ([`super::DIAL_SHARE`]).
    pub fn beside_dial(metal: Mat) -> Mat {
        let name = format!("{}_dial", metal.name());
        let (from, step) = super::DIAL_FROM;
        let share: Vec<Vec<f32>> = super::DIAL_SHARE
            .iter()
            .map(|row| row.iter().map(|&s| f32::from(s) / 100.0).collect())
            .collect();
        let to = from + step * (share.len() - 1) as f32;
        metal
            .set("polar", share)
            .set("polar_at", vec![super::g::C[0], super::g::C[1], from, to])
            .named(&name)
    }
    /// The cone inside a pod's rim: the bezel's metal polished, so it mirrors the dark cabin.
    pub fn cone() -> Mat {
        match super::skin().as_str() {
            "" | "aluminium" => mat::polished([0.36, 0.367, 0.38]).rough(0.30).named("cone_polished"),
            _ => bezel(),
        }
    }
    /// The walls of the left plates' windows: smooth and dark, without a grain (reference 07).
    pub fn window_wall() -> Mat {
        mat::polished(tone([0.085, 0.088, 0.096]))
            .rough(0.42)
            .named("window_wall")
    }
    /// A bezel's walls.
    pub fn wall() -> Mat {
        mat::matte([0.012, 0.012, 0.014]).named("wall")
    }
    /// The X arms' and hub plate's broad faces: grained steel at 0.10 to 0.12 on the plate, so the
    /// white hands stand off them by 4.5:1 (Lead · Design, 2026-12-16 13:40).
    pub fn bridge_steel() -> Mat {
        mat::sunray(tone([0.295, 0.299, 0.31]))
            .set("aniso", 0.6)
            .rough(0.32)
            .set("grain", 8.0)
            .set("across", true)
            .named("bridge_steel")
    }
    /// The rev ring: turned steel whose light follows reference 02 wherever the figures allow it. The real ring's
    /// sweep hides its "5"; here the steel's share changes by place ([`super::REV_STEEL`]).
    pub fn rev_ring() -> Mat {
        by_place([0.933, 0.950, 0.992], &super::REV_STEEL).named("rev_ring")
    }
    /// The power dial's inner ring, the same way ([`super::POWER_STEEL`]).
    pub fn power_ring() -> Mat {
        by_place([0.588, 0.599, 0.625], &super::POWER_STEEL).named("power_ring")
    }
    /// Turned steel at its brightest, and its share of that every 3 degrees clockwise from 12 o'clock (%).
    fn by_place(steel: [f32; 3], share: &[u8; 120]) -> Mat {
        let fan: Vec<f32> = share.iter().map(|&s| f32::from(s) / 100.0).collect();
        mat::spun(tone(steel)).rough(0.34).set("across", true).set("fan", fan)
    }
    /// The fine bright line round the main dial: the rev ring's steel, a shade darker.
    pub fn dial_lip() -> Mat {
        mat::spun(tone([0.35, 0.356, 0.37]))
            .rough(0.2)
            .set("across", true)
            .named("dial_lip")
    }
    /// The rounded lip of the window's frame.
    pub fn window_lip() -> Mat {
        lip().named("window_lip")
    }
    /// The softer ring round it: the number ring's own metal, bared.
    pub fn window_ring() -> Mat {
        mat::polished(tone([0.26, 0.265, 0.28]))
            .rough(0.38)
            .named("window_ring")
    }
    /// The plain polished-satin lips round the side dials.
    pub fn lip() -> Mat {
        mat::polished(tone([0.60, 0.61, 0.63])).rough(0.26).named("lip_satin")
    }
    /// The inner bezel, which carries the light line of the revs: a darker polish, so that the lit part parts from
    /// the rest at 2.5:1 with the line at 0.50 linear.
    pub fn rev_bezel() -> Mat {
        mat::polished(tone([0.44, 0.447, 0.462])).rough(0.26).named("rev_bezel")
    }
    /// The steel plate over the window.
    pub fn panel() -> Mat {
        mat::polished(tone([0.30, 0.305, 0.32]))
            .rough(0.34)
            .named("panel_steel")
    }
    /// The number rings: satin black lacquer.
    pub fn number_ring() -> Mat {
        // Two skins give the dials a deep lacquer in their stones' colour, as dark as the black one.
        let lacquer = match super::skin().as_str() {
            "rose_gold" => [0.040, 0.075, 0.190],
            "burnt_titanium" => [0.105, 0.060, 0.150],
            _ => [0.122, 0.124, 0.133],
        };
        mat::spun(lacquer).rough(0.42).set("across", true).named("number_ring")
    }
    /// The grey tick ring, the 12 o'clock cock and the window's surround.
    pub fn tick_ring() -> Mat {
        mat::spun(tone([0.35, 0.36, 0.385]))
            .rough(0.36)
            .set("across", true)
            .named("tick_ring")
    }
    /// The screwed tabs that carry the rings.
    pub fn tab_steel() -> Mat {
        mat::polished(tone([0.36, 0.366, 0.378])).rough(0.30).named("tab_steel")
    }
    /// The tab at `deg` (clockwise from 12): reference 02 shows the upper right one catching the light on
    /// both dials, and the lower pair a little brighter than the upper left.
    pub fn tab_at(deg: f32) -> Mat {
        let (k, name) = match deg as i32 {
            45 => (0.455, "tab_bright"),
            135 | 225 => (0.5, "tab_mid"),
            _ => return tab_steel(),
        };
        mat::polished(tone([k, k * 1.017, k * 1.05])).rough(0.30).named(name)
    }
    /// The same for the right dial, which gets less of the light: all but the upper left one are lighter.
    pub fn right_tab_at(deg: f32) -> Mat {
        if deg as i32 == 315 {
            return tab_steel();
        }
        mat::polished(tone([0.90, 0.912, 0.935])).rough(0.30).named("right_tab")
    }
    /// The left pod's carrier: matt blasted steel, no turning marks (reference 02).
    pub fn carrier() -> Mat {
        mat::machined_alu()
            .color(tone([0.42, 0.428, 0.445]))
            .rough(0.42)
            .set("grain", 1.0)
            .named("left_carrier")
    }
    /// The floor of the engraved letters: the same metal, oxidised dark.
    pub fn engraved() -> Mat {
        mat::matte([0.010, 0.010, 0.012]).set("spec", 0.2).named("engraved")
    }
    /// The hands' white inlay.
    pub fn lacquer() -> Mat {
        mat::enamel([0.80, 0.84, 0.90]).named("hand_lacquer")
    }
    /// The centre hands' stems and counterweights: bright satin steel, so a hand runs unbroken to
    /// the hub (blind read of 2026-12-16: dark stems made the white batons look detached).
    pub fn hand_steel() -> Mat {
        mat::machined_alu()
            .color(tone([0.88, 0.90, 0.94]))
            .rough(0.34)
            .named("hand_steel")
    }
    /// The steel deep in the open gap: the left arm, the monogram and the pin.
    pub fn skeleton() -> Mat {
        mat::polished(tone([0.46, 0.468, 0.49])).rough(0.32).named("skeleton")
    }
    /// A long arm's polished edge, on the bright one or on the deeper one.
    pub fn arm_edge(near: bool) -> Mat {
        let k = if near { 0.68 } else { 0.62 };
        mat::polished(tone([k, k * 1.017, k * 1.055]))
            .rough(0.20)
            .named(if near { "arm_edge" } else { "arm_edge_deep" })
    }
    /// The left dial's small faces: black metal brushed in a sunray, so the key light draws one soft pair of rays on
    /// each (references 04, 07 and 11; Lead · Design, 2026-12-22: the body at 0.05 or under).
    pub fn sub_face() -> Mat {
        mat::sunray([0.186, 0.189, 0.204])
            .rough(0.34)
            .set("aniso", 0.8)
            .set("grain", 5.0)
            .set("across", true)
            .named("sub_face")
    }
    /// The turned black ring round each of them, which carries the marks.
    /// Its foot catches the light behind the name (references 02, 04 and 07).
    pub fn sub_ring() -> Mat {
        let fan: Vec<f32> = (0..120)
            .map(|k| {
                let off = (3.0 * k as f32 - 180.0).abs();
                let t = ((80.0 - off) / 60.0).clamp(0.0, 1.0);
                0.28 + 0.72 * t * t * (3.0 - 2.0 * t)
            })
            .collect();
        mat::spun([0.300, 0.307, 0.335])
            .rough(0.40)
            .set("across", true)
            .set("fan", fan)
            .named("sub_ring")
    }
    /// The fine edge of the disc.
    pub fn sub_edge() -> Mat {
        mat::polished([0.16, 0.163, 0.174]).rough(0.30).named("sub_edge")
    }
    /// The racks and levers that face the driver: bright satin steel, as the cock beside them.
    pub fn rack_steel() -> Mat {
        mat::polished(tone([0.54, 0.549, 0.569]))
            .rough(0.27)
            .named("rack_steel")
    }
    /// The movement's floor, far down and nearly black.
    pub fn floor() -> Mat {
        mat::emissive([0.0, 0.0, 0.0], 0.0).named("movement_floor")
    }
    /// The brackets and cocks over the wheels: on the car they have 0.7 to 0.95 of the cross's tone.
    pub fn bracket_steel() -> Mat {
        mat::polished(tone([0.19, 0.194, 0.202]))
            .rough(0.30)
            .named("bracket_steel")
    }
    /// The rolled edges round the openings of the two crosses and of the brackets: the metal of the face beside
    /// them, satin. Reference 02 shows no bright line on any of them.
    pub fn rolled(name: &str, steel: [f32; 3]) -> Mat {
        mat::polished(tone(steel)).rough(0.40).named(name)
    }
    /// The hub's turned collar: cool steel, as the cross under it.
    pub fn hub_turned() -> Mat {
        mat::polished(tone([0.54, 0.555, 0.59])).rough(0.30).named("hub_turned")
    }
    /// Dark brushed titanium (board v2.9a: #5A6067 to #1E2124 across the arm, so the power and
    /// torque hands never merge with it; reference 02 shows a dark X on the right dial). A soft light runs over it
    /// there: brighter at the hub and along the rim, darkest halfway out the arms, and a little brighter low on the
    /// right than high on the left.
    pub fn titanium() -> Mat {
        // Its share every 6 px out from the hub, and by the way round.
        let out = [
            0.98, 0.98, 0.98, 0.965, 0.90, 0.82, 0.73, 0.71, 0.72, 0.777, 0.938, 1.0, 1.0_f32,
        ];
        let turn = |k: i32| 0.92 + 0.08 * (k as f32 * 15.0 - 150.0).to_radians().cos();
        let share = out.map(|s| (0..24).map(|k| s * turn(k)).collect::<Vec<f32>>());
        mat::machined_alu()
            .color(tone([0.352, 0.518, 0.595]))
            .rough(0.36)
            .set("polar", share.to_vec())
            .set("polar_at", vec![0.0, 0.0, 0.0, 72.0])
            .set("rays", format!(r"{}\{}", super::DIGITAL_MASTERS, super::BRUSHING_FLAT))
            // The radius (px) the picture is laid out to, how much of its height that takes, and how strong it is: at
            // 1:1 its lines stand 10 to 15 % lighter and darker than the metal between them, as fine as the px allow.
            .set("rays_at", vec![64.0, 0.32, 1.25])
            .named("titanium_blue")
    }

    /// The digital skin's dark machined hardware: channel walls, hubs and compressor vanes.
    pub fn gunmetal() -> Mat {
        mat::machined_alu()
            .color([0.20, 0.205, 0.22])
            .rough(0.30)
            .named("gunmetal")
    }
    /// A light guide of the digital skin: clear ice-white acrylic, lit in `pass` in the colour
    /// channel that carries its group, dark otherwise.
    pub fn guide(group: usize, pass: Option<usize>) -> Mat {
        let mut c = [0.0_f32; 3];
        match pass {
            Some(p) if group / 3 == p => {
                c[group % 3] = 1.0;
                mat::led_cap(c, 0.9).named(&format!("guide_lit_{}", group % 3))
            }
            _ => mat::led_cap([0.30, 0.33, 0.36], 0.0).rough(0.12).named("guide"),
        }
    }
    /// The digital skin's screens: black glass.
    pub fn screen() -> Mat {
        mat::piano_black()
            .set("coat", 0.0)
            .set("spec", 0.12)
            .rough(0.14)
            .named("screen_glass")
    }

    /// Recess black.
    pub fn recess() -> Mat {
        // Shading-free black: a glossy coat mirrors the studio softbox and reads mid-grey.
        mat::emissive([0.0, 0.0, 0.0], 0.0).named("recess_black")
    }
    /// The gear train's steel (circular graining).
    pub fn train() -> Mat {
        mat::spun(tone([0.45, 0.465, 0.495])).rough(0.27).named("train_steel")
    }
    /// The polished bevel round its teeth and spokes.
    pub fn train_edge() -> Mat {
        mat::polished(tone([0.62, 0.64, 0.68])).rough(0.20).named("train_edge")
    }
}

/// The dark seat of a bearing ruby of radius `r` at `at`, standing on `z`. The cluster draws the
/// ruby itself (board v2.9c: the rubies are its shift lights), so nothing red is baked.
fn bearing(sc: &mut Scene, name: &str, at: [f32; 2], z: f32, r: f32) {
    sc.add(Part::dome(
        &format!("{name}_seat"),
        at,
        z - 0.2,
        r,
        0.3,
        0.1,
        [m::recess(), m::recess()],
    ));
}

/// A flush pin head of radius `r` in a dark ring groove, level with the surface at `z`
/// (reference 02 shows no slots).
fn screw(sc: &mut Scene, name: &str, at: [f32; 2], z: f32, r: f32, deg: f32) {
    sc.add(Part::ring(
        &format!("{name}_well"),
        at,
        z - 0.4,
        r,
        r * 1.28,
        0.55,
        m::recess(),
    ));
    sc.add(Part::dome(
        name,
        at,
        z - 0.2,
        r,
        0.8,
        0.5,
        [m::tab_steel(), m::tab_steel()],
    ));
    // The real screws' star recess (reference 09).
    let star = (0..24)
        .map(|k| {
            let a = k as f32 * core::f32::consts::TAU / 24.0;
            let q = r * (0.40 + 0.14 * (6.0 * a).cos());
            [at[0] + q * a.sin(), at[1] - q * a.cos()]
        })
        .collect();
    sc.add(Part::extrude(
        &format!("{name}_star"),
        rotated(outline(star), deg, at),
        z + 0.6,
        0.7,
        0.0,
        m::recess(),
    ));
}

/// A ring of soft lamps over the plate: their elevation (degrees), their size (spans of the plate) and the
/// brightness of each, evenly round the screen clockwise from 12 o'clock (1: a flat mirror shows plain white).
type LampRing<'a> = (f32, f32, &'a [f32]);

/// The cabin's light on reference 02, fitted on 2026-12-22: each lamp was rendered alone over the casting
/// (`BUGATTI_SKIN=lamps`), and this is the smooth sky whose housing comes nearest to the photo's.
const CABIN: [LampRing<'static>; 7] = [
    (90.0, 0.46, &[0.03]),
    (78.0, 0.48, &[5.05, 0.34, 1.32, 0.05, 0.00, 2.26]),
    (
        66.0,
        0.47,
        &[2.37, 0.00, 0.00, 0.85, 0.00, 1.41, 1.38, 0.00, 1.53, 0.13, 0.59, 0.00],
    ),
    (
        54.0,
        0.51,
        &[
            1.52, 1.63, 0.00, 0.00, 0.25, 0.00, 0.00, 0.45, 0.00, 0.00, 0.06, 0.51, 0.00, 0.00, 2.17, 0.00,
        ],
    ),
    (
        42.0,
        0.65,
        &[
            0.58, 4.55, 2.14, 1.78, 2.67, 0.82, 0.52, 0.08, 0.30, 0.13, 1.33, 0.37, 0.38, 0.09, 0.35, 1.77,
        ],
    ),
    (
        30.0,
        0.76,
        &[
            0.00, 0.00, 0.00, 1.71, 2.59, 4.26, 0.16, 0.00, 0.00, 1.52, 0.00, 0.00, 0.00, 0.00, 0.00, 0.26,
        ],
    ),
    (
        15.0,
        1.14,
        &[1.02, 1.97, 2.81, 1.87, 0.46, 2.73, 0.00, 0.00, 0.00, 0.00, 0.00, 0.00],
    ),
];

/// The studio surround under [`CABIN`]'s lamps, from the same fit.
const CABIN_SKY: f32 = 0.000;

/// How far the lamps hang from the plate's middle, spans of the plate.
const LAMP_DIST: f32 = 2.2;

/// Screen azimuth of 12 o'clock (degrees, clockwise from 3 o'clock).
const NOON: f32 = -90.0;

/// The middle of the plate's frame, local px down from the dash's own centre.
const PLATE_MID: f32 = -40.0;

/// How far the driver's eye is from the plate, px.
const EYE: f32 = 1300.0;

/// Where the light study and the trials go. No asset is touched by either.
const LOOK_DIR: &str = r"D:\FH6\dashes\bugatti_tourbillon\renders\look";

/// One lamp over a plate `span` px wide.
fn lamp(span: f32, az: f32, el: f32, size: f32, bright: f32) -> Light {
    // A lamp's brightness is its power over pi times its area; the library's power is per 10 distances squared.
    let power = bright * core::f32::consts::PI * size * size / (10.0 * LAMP_DIST * LAMP_DIST);
    Light::soft("cabin", az, el, span * LAMP_DIST, span * size, power)
}

/// The azimuth of lamp `k` of a ring of `n`.
fn lamp_az(k: usize, n: usize) -> f32 {
    NOON + 360.0 * k as f32 / n.max(1) as f32
}

/// The rings' lamps and the surround over a plate `span` px wide.
fn cabin_rig(span: f32, rings: &[LampRing<'_>], sky: f32) -> Rig {
    let ring = |&(el, size, lamps): &LampRing<'_>| {
        let n = lamps.len();
        lamps
            .iter()
            .enumerate()
            .filter(|(_, bright)| **bright > 0.0)
            .map(|(k, bright)| lamp(span, lamp_az(k, n), el, size, *bright))
            .collect::<Vec<_>>()
    };
    Rig {
        lights: rings.iter().flat_map(ring).collect(),
        hdri: sky,
        hdri_rot: SWING[0],
        target: [0.0, PLATE_MID, 0.0],
        exposure: PLATE_STOPS,
        env: None,
    }
}

/// How far the light has turned in each key of `sc`, degrees: none at rest, then each swing key.
fn turns(sc: &Scene) -> Vec<f32> {
    let rest = sc.rig.lights.first().map_or(NOON, |l| l.az);
    core::iter::once(0.0)
        .chain(sc.swing.iter().map(|az| az - rest))
        .collect()
}

/// The housing with its four milled openings, lit by the plate's rig; the dials go in it.
fn housing_scene(name: &str) -> Scene {
    let fr = Frame::envelope(&frame::COCKPIT);
    let mut sc = Scene::new(name, fr);
    sc.samples = SAMPLES;
    sc.rig = cabin_rig(fr.w.max(fr.h), &CABIN, CABIN_SKY);
    let rest = sc.rig.lights.first().map_or(NOON, |l| l.az);
    sc.swing = vec![rest - 25.0, rest + 25.0];
    // The driver sits [`EYE`] px back, so a flat face mirrors a different piece of the cabin at each place, as
    // in the photo. A parallel camera alone shows it as one flat grey.
    sc.eye = Some([0.0, PLATE_MID, EYE]);
    sc.passes = Passes {
        beauty: true,
        swing: true,
        data: false,
        ao: false,
        rmh: false,
        emission: false,
    };
    // Board v2.9d: one sculpted casting traced on reference 02. A raised lip rolls round each pod and
    // falls to the dial as a polished cone, a dark groove parts the outer rail from the face, and the
    // four openings are real holes with milled edges. The dials sit below it.
    let shell = hull();
    let holes = openings();
    let voids = opening_holes();
    let lip = lip_line();
    let edge = |x: f32, y: f32| inner_distance(&shell, x, y) + LET_OUT;
    let main = |x: f32, y: f32| (x - g::C[0]).hypot(y - g::C[1]) - g::C[2] - DIAL_GAP;
    let outside = |o: &[Outline], x: f32, y: f32| o.iter().map(|h| -inner_distance(h, x, y)).fold(f32::MAX, f32::min);
    // How far the groove behind the rail is cut: it dies out before the pods, the main dial and the
    // top of the arch. The underside has none: there the car's face runs straight into its polished edge.
    let clear = |x: f32, y: f32, p: f32, c: f32| {
        let arch = if y < -150.0 {
            ease(118.0, 138.0, x.abs())
        } else {
            ease(60.0, 0.0, y)
        };
        ease(10.0, 70.0, p) * ease(2.0, 9.0, c) * arch
    };
    let body = |x: f32, y: f32| {
        let (p, cone) = pod_at(x, y);
        let (e, c, p) = (edge(x, y).max(0.0), main(x, y).max(0.0), p.max(0.0));
        // The outer edge is one polished bevel, which carries the bright line round the casting; behind it
        // the groove, then the face's own soft shoulder.
        let bevel = (RAIL - e).max(0.0) * CHAMFER.to_radians().tan() + 0.6 * (1.0 - e / 0.8).max(0.0).powi(2);
        let cut = clear(x, y, p, c);
        let half = groove_width(cut);
        let deep = ease(0.7 * GROOVE_LEAST, 1.6 * GROOVE_LEAST, half);
        let groove = 5.0 * deep * ease(1.9 * half.max(0.2), 0.85 * half.max(0.2), (e - GROOVE).abs());
        let shoulder = if e > GROOVE {
            0.6 * cut * (1.0 - (e - 5.2).max(0.0) / 2.4).max(0.0).powi(2)
        } else {
            0.0
        };
        let drop = arch_step(x, y, &lip).drop + fall(ROLL_FROM - c, &ROLL);
        // Where a skin sets the rims in their own metal, a fine joint parts the two.
        let joint = if two_metals() {
            1.3 * ease(1.1, 0.0, rim_edge(c, p - cone).abs())
        } else {
            0.0
        };
        HOUSING_Z + 7.0 + pod_rim(p, cone, p + e) - bevel - groove - shoulder - drop - joint
    };
    let (bx0, by0, bx1, by1) = shell.bounds();
    let housing = cast(
        [bx0 - 3.0, by0 - 3.0, bx1 + 3.0, by1 + 3.0],
        0.5,
        -10.0,
        |x, y| {
            edge(x, y)
                .min(main(x, y))
                .min(pod_at(x, y).0)
                .min(outside(&holes, x, y))
        },
        |x, y, _| body(x, y),
        |x, y, _| {
            let (p, cone) = pod_at(x, y);
            let (e, c, p) = (edge(x, y).max(0.0), main(x, y).max(0.0), p.max(0.0));
            if two_metals() && rim_edge(c, p - cone) < 0.0 {
                3
            } else if p < cone_width(cone, p + e) - 1.0 {
                4
            } else if groove_width(clear(x, y, p, c)) > GROOVE_LEAST.max((e - GROOVE).abs() / 0.93) {
                2
            } else {
                // The bright rail narrows as it fades, and the groove inside it as it ends.
                let a = arch_step(x, y, &lip);
                let rail = ease(0.0, 0.5, a.on);
                if a.groove > 0.8 * GROOVE_LEAST && (a.across - ARCH_GROOVE).abs() < 1.25 * a.groove {
                    2
                } else if rail > 0.5 * GROOVE_LEAST && (a.across + 0.55).abs() < 2.05 * rail {
                    1
                } else {
                    0
                }
            }
        },
    );
    sc.add(Part::mesh(
        "housing",
        [0.0, 0.0],
        0.0,
        housing,
        vec![
            m::beside_dial(m::housing()),
            m::beside_dial(m::anglage()),
            m::wall(),
            m::bezel(),
            m::cone(),
        ],
    ));
    // Each opening's edge is milled ([`milled_edge`]). The band is uneven, about 10 px on the outer
    // side and 4 to 5 px beside the dial, so the profile runs on the share of the way from the outer
    // edge (0) to the hole (1). It is a mesh of its own on a finer grid: at the housing's step these
    // edges came out beaded.
    for (k, (pocket, hole)) in holes.iter().zip(&voids).enumerate() {
        let band = Band::new(pocket, hole);
        let (x0, y0, x1, y1) = pocket.bounds();
        // The lower pair is cut another way than the upper: one wide polished chamfer. The car has a steel pin in one
        // of their corners and a small block in the other; at this size both read as errors, so the openings are
        // simply black (Lead · Design, 2026-12-22).
        let lower = k % 2 == 1;
        let sx = if k < 2 { 1.0 } else { -1.0 };
        let milled = cast(
            [x0 - 2.0, y0 - 2.0, x1 + 2.0, y1 + 2.0],
            MILLED_STEP,
            -10.0,
            // Half a pixel under the housing, so no gap can open between the two.
            |x, y| (inner_distance(pocket, x, y) + 0.5).min(-inner_distance(hole, x, y)),
            |x, y, _| {
                let (t, w, [gx, gy]) = band.at(x, y);
                let under = if lower {
                    chamfered_edge(t, w, (x - g::C[0]).abs())
                } else {
                    let far = ease(LIP_RUN[0], LIP_RUN[1], (x - g::C[0]).abs());
                    milled_edge(t, w, gy.atan2(sx * gx).to_degrees(), far)
                };
                body(x, y) - 0.02 + under
            },
            |_, _, _| 0,
        );
        sc.add(Part::mesh(
            &format!("opening_{k}"),
            [0.0, 0.0],
            0.0,
            milled,
            vec![m::opening_edge(), m::wall(), m::wall()],
        ));
    }
    sc
}

/// Lettering as a mask over one pod, so it is cut into the metal or raised from it in the model, not
/// printed on top (TJX, 2026-12-16: "embossed or woven ... or imprinted instead of ... white text").
struct Lettering {
    mask: Option<img::Img>,
    centre: [f32; 2],
    radius: f32,
}

impl Lettering {
    /// Mask pixels per local px.
    const K: f32 = 8.0;

    /// Rasterises `body` (SVG, its origin the pod's centre, local px) for the pod `pod`.
    fn new(pod: [f32; 3], body: &str) -> Self {
        let fonts = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/fonts");
        let [x, y, radius] = pod;
        let size = 2.0 * radius;
        let doc = format!(
            r##"<svg xmlns="http://www.w3.org/2000/svg" xmlns:xlink="http://www.w3.org/1999/xlink" width="{size}" height="{size}" viewBox="{o} {o} {size} {size}"><g fill="#fff" stroke="none" font-family="Barlow Semi Condensed" font-weight="600" text-anchor="middle">{body}</g></svg>"##,
            o = -radius,
        );
        let px = (size * Self::K) as u32;
        let mask = crate::svg::parse(doc.as_bytes(), &crate::svg::options(&[&fonts]), "lettering")
            .and_then(|tree| crate::svg::render_into(&tree, px, px, Self::K, "lettering"))
            .map_err(|e| eprintln!("  lettering not drawn: {e}"))
            .ok();
        Self {
            mask,
            centre: [x, y],
            radius,
        }
    }

    /// The left plate's engraving: the series number, and the maker's line split round the foot of
    /// the dial as a watch splits SWISS MADE.
    fn maker() -> Self {
        let mut body = String::new();
        for (text, deg, size, r, up) in [
            // Reference 02: the number is 8 px tall, and all three stand midway between a plate's window and its
            // outer edge. The two words keep 9 px so that they read.
            ("1/250", 0.0_f32, 11.0, 124.0, true),
            ("CRAFTED", 236.0, 12.5, 124.0, false),
            ("BY TJX", 120.0, 12.5, 124.0, false),
        ] {
            let r = r + 0.36 * size * if up { -1.0 } else { 1.0 };
            let (from, to, sweep) = if up {
                (deg - 60.0, deg + 60.0, 1)
            } else {
                (deg + 60.0, deg - 60.0, 0)
            };
            let at = |a: f32| (r * a.to_radians().sin(), -r * a.to_radians().cos());
            let ((x0, y0), (x1, y1)) = (at(from), at(to));
            let _ = write!(
                body,
                r##"<path id="a{deg}" d="M{x0} {y0}A{r} {r} 0 0 {sweep} {x1} {y1}" fill="none"/><text font-size="{size}" letter-spacing="2.2"><textPath xlink:href="#a{deg}" startOffset="50%">{text}</textPath></text>"##,
            );
        }
        Self::new(g::L, &body)
    }

    /// The power dial's raised figures: 99 to infinity.
    fn motto() -> Self {
        let r = 0.868 * g::RT[2];
        let mut body = String::new();
        let mut put = |deg: f32, what: &str| {
            let (x, y) = (r * deg.to_radians().sin(), -r * deg.to_radians().cos());
            let _ = write!(
                body,
                r#"<g transform="translate({x} {y}) rotate({})">{what}</g>"#,
                deg - 180.0
            );
        };
        put(191.8, r#"<text y="6" font-size="17">9</text>"#);
        put(187.0, r#"<text y="6" font-size="17">9</text>"#);
        put(181.2, r#"<rect x="-3.4" y="-1.1" width="6.8" height="2.2"/>"#);
        let loops: Vec<String> = (0..=96)
            .map(|k| {
                let (s, c) = (k as f32 / 96.0 * core::f32::consts::TAU).sin_cos();
                let q = 1.0 + s * s;
                format!("{:.3},{:.3}", 9.6 * c / q, 12.4 * s * c / q)
            })
            .collect();
        put(
            172.2,
            &format!(
                r##"<polyline points="{}" fill="none" stroke="#fff" stroke-width="2.4" stroke-linejoin="round"/>"##,
                loops.join(" ")
            ),
        );
        Self::new(g::RT, &body)
    }

    /// How much of the point `(x, y)` the letters cover (0 to 1), softened over half a px.
    fn cover(&self, x: f32, y: f32) -> f32 {
        let Some(im) = &self.mask else { return 0.0 };
        let tap = |x: f32, y: f32| {
            let (u, v) = (
                (x - self.centre[0] + self.radius) * Self::K,
                (y - self.centre[1] + self.radius) * Self::K,
            );
            if u < 0.0 || v < 0.0 || u as usize >= im.w || v as usize >= im.h {
                return 0.0;
            }
            im.get(u as usize, v as usize, im.c - 1)
        };
        let mut sum = 0.0;
        for dx in [-0.375, -0.125, 0.125, 0.375] {
            for dy in [-0.375, -0.125, 0.125, 0.375] {
                sum += tap(x + dx, y + dy);
            }
        }
        sum / 16.0
    }
}

/// A band of an annulus round `at` from angle `a0` to `a1` (degrees clockwise from 12 o'clock), its
/// outer side swept on by `lean` degrees.
fn band(at: [f32; 2], radii: [f32; 2], a0: f32, a1: f32, lean: f32) -> Outline {
    let n = (((a1 - a0).abs() / 1.5).ceil() as usize).max(3);
    let p = |r: f32, a: f32| {
        let (s, c) = a.to_radians().sin_cos();
        [at[0] + r * s, at[1] - r * c]
    };
    let [inner, outer] = radii;
    let mut v: Vec<[f32; 2]> = (0..=n)
        .map(|k| p(inner, a0 + (a1 - a0) * k as f32 / n as f32))
        .collect();
    v.extend((1..4).map(|k| {
        let u = k as f32 / 4.0;
        p(inner + (outer - inner) * u, a1 + lean * u)
    }));
    v.extend(
        (0..=n)
            .rev()
            .map(|k| p(outer, a0 + (a1 - a0) * k as f32 / n as f32 + lean)),
    );
    v.extend((1..4).rev().map(|k| {
        let u = k as f32 / 4.0;
        p(inner + (outer - inner) * u, a0 + lean * u)
    }));
    outline(v)
}

/// The digital skin: black glass screens in the obsidian housing, every lit element a real light
/// guide sunk in a machined channel. `pass` lights one triple of the [`DIGITAL_GROUPS`], so the
/// light on the stone, the walls and the glass is Blender's; `None` is the dash under the studio.
fn digital_scene(pass: Option<usize>) -> Scene {
    let mut sc = housing_scene("bugatti_digital");
    let ring = |sc: &mut Scene, name: &str, at: [f32; 2], z: f32, a: f32, b: f32, h: f32, mat: Mat| {
        sc.add(Part::ring(name, at, z, a, b, h, mat));
    };
    // The light line: one unbroken guide round the housing's edge and one round each opening.
    let (shell, holes) = (hull(), openings());
    let line = |x: f32, y: f32| {
        let band = g::C[2] + 2.0 + STRIP - (x - g::C[0]).hypot(y - g::C[1]);
        let edge = -smin(-inner_distance(&shell, x, y), -band, 10.0);
        let dial = [g::C, g::L, g::RT]
            .iter()
            .map(|c| (x - c[0]).hypot(y - c[1]) - c[2] - 2.0)
            .fold(f32::MAX, f32::min);
        let hole = holes.iter().map(|h| -inner_distance(h, x, y)).fold(f32::MAX, f32::min);
        (1.05 - (edge - 4.0).abs())
            .max(1.05 - (hole - 4.0).abs())
            .min(dial - 1.5)
    };
    let (x0, y0, x1, y1) = shell.bounds();
    let strip = cast(
        [x0, y0, x1, y1.max(g::C[1] + g::C[2] + STRIP + 4.0)],
        0.5,
        38.0,
        line,
        |x, y, _| 39.5 + 0.8 * ease(0.0, 1.0, line(x, y)),
        |_, _, _| 0,
    );
    sc.add(Part::mesh(
        "light_line",
        [0.0, 0.0],
        0.0,
        strip,
        vec![m::guide(10, pass)],
    ));
    for (name, c) in [("main", g::C), ("left", g::L), ("right", g::RT)] {
        sc.add(Part::face(
            &format!("{name}_floor"),
            [c[0], c[1]],
            0.0,
            c[2],
            m::floor(),
        ));
    }
    // Main dial: the rev guide in ten segments with a steel pin at every thousand, on a chapter ring.
    let at = [g::C[0], g::C[1]];
    ring(&mut sc, "chapter", at, 3.0, 186.0, 206.0, 9.0, m::gunmetal());
    ring(&mut sc, "rev_inner", at, 3.0, 163.0, 168.0, 9.0, m::gunmetal());
    sc.add(Part::dome(
        "rev_screen",
        at,
        3.0,
        162.0,
        5.0,
        2.0,
        [m::screen(), m::anglage()],
    ));
    for k in 0..=50 {
        let a = -131.0 + 5.24 * k as f32;
        let major = k % 5 == 0;
        let (half, w) = if major { (6.0, 2.2) } else { (3.0, 1.1) };
        let bar = Outline::rrect(at[0], at[1] - 196.0, w, 2.0 * half, 0.4, 2);
        sc.add(Part::extrude(
            &format!("tick_{k}"),
            rotated(bar, a, at),
            11.8,
            0.7,
            0.2,
            m::lacquer(),
        ));
        if major {
            let pin = Outline::rrect(at[0], at[1] - 177.0, 1.6, 17.0, 0.4, 2);
            sc.add(Part::extrude(
                &format!("pin_{k}"),
                rotated(pin, a, at),
                3.0,
                8.5,
                0.4,
                m::hand_steel(),
            ));
        }
    }
    for k in 0..10 {
        let a = -131.0 + 26.2 * k as f32;
        let seg = band(at, [171.0, 182.0], a + 0.65, a + 25.55, 0.0);
        sc.add(Part::extrude(
            &format!("rev_{k}"),
            seg,
            3.0,
            6.0,
            2.0,
            m::guide(k, pass),
        ));
    }
    // Boost: a compressor wheel, twenty lit blades between machined vanes, 0.1 bar each.
    let at = [g::L[0], g::L[1]];
    ring(&mut sc, "boost_shroud", at, 2.0, 125.0, 133.0, 11.0, m::gunmetal());
    ring(&mut sc, "boost_hub", at, 2.0, 88.0, 94.0, 10.0, m::gunmetal());
    sc.add(Part::dome(
        "boost_screen",
        at,
        3.0,
        87.0,
        4.0,
        1.5,
        [m::screen(), m::anglage()],
    ));
    for k in 0..=20 {
        let a = -140.46 + 13.5 * k as f32;
        let vane = band(at, [93.0, 126.0], a - 1.0, a + 1.0, 13.8);
        sc.add(Part::extrude(&format!("vane_{k}"), vane, 1.0, 10.0, 1.2, m::gunmetal()));
        if k < 20 {
            let blade = band(at, [96.0, 123.0], a + 3.2, a + 10.3, 11.3);
            sc.add(Part::extrude(
                &format!("blade_{k}"),
                blade,
                1.0,
                5.5,
                2.0,
                m::guide(11 + k / 5, pass),
            ));
        }
    }
    // Power (one solid guide) and torque (28 steps) climb either side and meet at the top.
    let at = [g::RT[0], g::RT[1]];
    ring(&mut sc, "power_outer", at, 2.0, 119.0, 129.0, 10.0, m::gunmetal());
    ring(&mut sc, "power_inner", at, 2.0, 99.0, 105.0, 9.0, m::gunmetal());
    sc.add(Part::dome(
        "power_screen",
        at,
        3.0,
        98.0,
        4.0,
        1.5,
        [m::screen(), m::anglage()],
    ));
    for k in 0..2 {
        let a = -135.0 + 65.5 * k as f32;
        let seg = band(at, [107.5, 116.5], a, a + 65.5, 0.0);
        sc.add(Part::extrude(
            &format!("power_{k}"),
            seg,
            2.0,
            5.5,
            1.6,
            m::guide(15 + k, pass),
        ));
    }
    let cell = 131.0 / 28.0;
    for k in 0..28 {
        let a = 135.0 - cell * (k as f32 + 1.0);
        let seg = band(at, [107.5, 116.5], a + 0.6, a + cell - 0.6, 0.0);
        sc.add(Part::extrude(
            &format!("torque_{k}"),
            seg,
            2.0,
            5.5,
            1.2,
            m::guide(17 + k / 14, pass),
        ));
    }
    let pin = Outline::rrect(at[0], at[1] - 112.0, 4.0, 14.0, 0.8, 3);
    sc.add(Part::extrude("power_pin", pin, 2.0, 8.5, 0.6, m::hand_steel()));
    sc.passes.swing = pass.is_none();
    sc.passes.emission = pass.is_some();
    sc
}

/// The metal under the main dial, between its recess and the housing's lower edge (px, reference 02).
const STRIP: f32 = 8.0;

/// Whether the skin sets the rims round the dials in a metal of their own.
fn two_metals() -> bool {
    matches!(skin().as_str(), "white_ceramic" | "forged_carbon" | "burnt_titanium")
}

/// How far a point lies outside the rims (negative inside): `STRIP` px round the main dial, the
/// flank round a pod. `c` is its distance from the dial's recess, `p` from the pod's crest.
fn rim_edge(c: f32, p: f32) -> f32 {
    (c - STRIP).min(p - FLANK)
}

/// The cockpit movement plate.
fn plate_scene() -> Scene {
    let mut sc = housing_scene("bugatti_plate_cockpit");
    sc.frame = sc.frame.scaled(MASTER_SCALE);
    // Centre dial, back to front (radii measured on reference 02): the black movement floor, the
    // sunk black number ring, the grey tick ring, the skeleton in the open gap, the X and the hub,
    // the raised bright rev ring with its polished inner bezel, the screwed tabs, the window.
    let [cx, cy, r] = g::C;
    let ring = |sc: &mut Scene, name: &str, at: [f32; 2], z: f32, a: f32, b: f32, h: f32, mat: Mat| {
        sc.add(Part::ring(name, at, z, a, b, h, mat));
    };
    sc.add(Part::face("movement_floor", [cx, cy], 0.0, r, m::floor()));
    sc.add(leaning(
        Part::ring("speed_ring", [cx, cy], 8.0, r * 0.77, r * 0.968, 5.0, m::number_ring()),
        5.0,
    ));
    sc.add(leaning(
        Part::ring("tick_ring", [cx, cy], 6.0, r * 0.705, r * 0.77, 4.0, m::tick_ring()),
        9.0,
    ));
    ring(
        &mut sc,
        "speed_groove",
        [cx, cy],
        10.6,
        r * 0.945,
        r * 0.952,
        4.6,
        m::tick_ring(),
    );
    ring(
        &mut sc,
        "speed_lip",
        [cx, cy],
        9.8,
        r * 0.962,
        r * 0.972,
        5.6,
        m::dial_lip(),
    );
    // The dial's black rim fills the space up to the casting, all but a hairline on each side.
    ring(
        &mut sc,
        "speed_rim",
        [cx, cy],
        6.0,
        r * 0.983,
        r * 1.001,
        7.0,
        m::number_ring(),
    );
    ring(
        &mut sc,
        "tick_lip",
        [cx, cy],
        6.0,
        r * 0.699,
        r * 0.708,
        5.2,
        m::anglage(),
    );
    // The open gap and the cross's windows (reference 02): black, crossed by toothed racks and by
    // the levers that move them.
    // The two long arms among them swing with the hands, so they are sprites ([`arm`]). What stands still: the sector
    // that turns about the top jewel, the blade and the clip beside it, the short arm at the lower right, and a spring.
    for (name, points, z, lean) in [
        ("rack_11", &g::RACK_11[..], 2.6, [3.5, 90.0]),
        ("blade_11", &g::BLADE_11[..], 5.4, [0.0; 2]),
        ("clip_11", &g::CLIP_11[..], 1.0, [0.0; 2]),
        ("rack_2", &g::RACK_2[..], 2.2, [3.5, 210.0]),
        ("lever_3b", &g::LEVER_3B[..], 2.2, [6.0, 210.0]),
        ("bar_3", &g::BAR_3[..], 2.2, [7.0, 240.0]),
        ("clip_r", &g::CLIP_R[..], 2.2, [4.0, 240.0]),
    ] {
        let mesh = lever(&traced(points), &[], lean, 1.1);
        sc.add(Part::mesh(name, [0.0, 0.0], z, mesh, vec![m::rack_steel(); 3]));
    }
    sc.add(Part::mesh(
        "slide_l",
        [cx, cy],
        1.0,
        monogram(),
        vec![m::skeleton(), m::skeleton(), m::wall()],
    ));
    // The bored pin low in the cross's right window.
    sc.add(Part::ring(
        "pin_r",
        [cx + 72.1, cy + 26.4],
        1.0,
        2.6,
        5.4,
        2.0,
        m::skeleton(),
    ));
    // The top jewel's cock, traced at 16x on reference 02 (px from the jewel): clipped shoulders and
    // feet that run out into the rev ring.
    let cock = outline(
        [
            [-8.3_f32, -11.5],
            [9.0, -11.5],
            [11.6, -8.0],
            [13.8, -2.6],
            [13.9, 3.2],
            [15.0, 5.6],
            [17.9, 7.7],
            [28.8, 12.8],
            [28.8, 16.0],
            [-22.0, 16.0],
            [-21.0, 11.8],
            [-16.9, 10.2],
            [-15.4, 7.7],
            [-15.8, -2.0],
            [-13.4, -6.1],
        ]
        .iter()
        .map(|q| [cx + q[0], cy - r * 0.644 + q[1]])
        .collect(),
    );
    sc.add(Part::extrude("jewel12_cock", cock, 3.0, 4.0, 1.4, m::tab_steel()));
    bearing(&mut sc, "jewel12", [cx, cy - r * 0.644], 7.2, 0.030 * r);
    // The X and its rim are one milled piece with rounded windows (reference 02).
    sc.add(Part::mesh(
        "x_frame",
        [cx, cy],
        8.0,
        x_frame([0.468 * r, 0.431 * r, 0.052 * r, 0.109 * r], 8.0, 3.0, 2.4),
        vec![
            m::bridge_steel(),
            m::rolled("bridge_edge", [0.189, 0.191, 0.198]),
            m::wall(),
        ],
    ));
    for (k, ([at, deg, lean], tip)) in g::RUBIES.into_iter().zip([0.0, 3.0, 2.0, 3.0]).enumerate() {
        sc.add(Part::mesh(
            &format!("bracket_{k}"),
            [cx, cy],
            5.0,
            jewel_bracket(at * r, deg, lean, tip),
            vec![
                m::bracket_steel(),
                m::rolled("bracket_edge", [0.19, 0.194, 0.202]),
                m::wall(),
            ],
        ));
        bearing(
            &mut sc,
            &format!("bracket_{k}"),
            polar(cx, cy, at * r, deg),
            9.4,
            0.040 * r,
        );
    }
    for a in [45.0_f32, 135.0, 225.0, 315.0] {
        // A screwed tab lies over the rev ring, from the rim's bezel out to the tick ring.
        // The lower two end straight on the window's side.
        let flare = match a as i32 {
            135 => [6.0, 0.0],
            225 => [0.0, 6.0],
            _ => [6.0, 6.0],
        };
        let tab = tab(cx, cy, r * TAB_HALF, r * 0.489, r * TAB_END, flare);
        sc.add(Part::extrude(
            &format!("x_tab_{a:.0}"),
            rotated(tab, a, [cx, cy]),
            16.0,
            5.0,
            1.4,
            m::tab_at(a),
        ));
        screw(
            &mut sc,
            &format!("x_screw_{a:.0}"),
            polar(cx, cy, r * 0.645, a),
            21.0,
            4.6,
            a,
        );
    }
    ring(
        &mut sc,
        "rev_ring",
        [cx, cy],
        12.0,
        r * 0.455,
        r * 0.575,
        6.0,
        m::rev_ring(),
    );
    sc.add(Part::mesh(
        "inner_bezel",
        [cx, cy],
        14.0,
        tube_ring(r * 0.4525, r * 0.488, 6.0),
        vec![m::rev_bezel()],
    ));
    sc.add(Part::dome(
        "hub",
        [cx, cy],
        14.0,
        12.0,
        2.5,
        1.0,
        [m::hub_turned(), m::hub_turned()],
    ));
    // The window stands under the rev ring, whose lower edge overlaps its flat top. Reference 02: a
    // steel plate fills the space between the ring, the lower tabs and the window, and a half-round
    // steel bead follows the window's sides, its rounded corners and its bottom.
    let sector: Vec<[f32; 2]> = (0..=24)
        .map(|k| polar(cx, cy, r * 0.76, 137.0 + 86.0 * k as f32 / 24.0))
        .chain((0..=24).map(|k| polar(cx, cy, r * 0.55, 223.0 - 86.0 * k as f32 / 24.0)))
        .collect();
    // It stands just over the tick ring's lip, which came through it as a bright speck at each upper corner.
    sc.add(Part::extrude(
        "window_plate",
        outline(sector),
        5.0,
        6.6,
        0.0,
        m::panel(),
    ));
    let bounds = window_bounds();
    // Black, with the groove between the lip and the softer ring, and the joints beside the tabs.
    let black = |x: f32, y: f32| {
        let out = -window_sides(x, y);
        let groove = (WINDOW_RING[0] - out).min(out + 0.5).min(frame_end(x, y));
        window_field(x, y).max(groove).max(tab_joint(x, y))
    };
    sc.add(Part::mesh(
        "window",
        [0.0, 0.0],
        0.0,
        cast(bounds, 0.5, 5.0, black, |_, _, _| 14.0, |_, _, _| 0),
        vec![m::recess(), m::recess(), m::recess()],
    ));
    for (name, [from, to], base, shape, mat) in [
        ("window_lip", WINDOW_LIP, 12.6, &LIP_SHAPE[..], m::window_lip()),
        ("window_ring", WINDOW_RING, 13.6, &RING_SHAPE[..], m::window_ring()),
    ] {
        let soft = name == "window_ring";
        let area = |x: f32, y: f32| {
            let out = -window_sides(x, y);
            // The softer ring runs out to a point at both ends.
            let thin = if soft {
                let off = (x - cx).abs().atan2(y - cy).to_degrees();
                0.5 * (to - from) * ease(38.0, 43.0, off)
            } else {
                0.0
            };
            (out - from).min(to - out).min(frame_end(x, y)) - thin
        };
        let part = cast(
            bounds,
            0.3,
            5.0,
            area,
            |x, y, _| base - fall(-window_sides(x, y) - from, shape),
            |_, _, _| 0,
        );
        sc.add(Part::mesh(name, [0.0, 0.0], 0.0, part, vec![mat, m::wall(), m::wall()]));
    }

    // Left pod (references 02 and 07): a grey carrier with the sub-dials sunk in it, and on it three raised plates, each
    // held by two screws, with a thin black seam all round and a window whose smooth dark walls fall to a black foot.
    let [lx, ly, lr] = g::L;
    sc.add(Part::face("left_floor", [lx, ly], 0.0, lr, m::floor()));
    let maker = Lettering::maker();
    let plates = carrier_fields(g::PLATE).map(|o| {
        let (x0, y0, x1, y1) = o.bounds();
        (o, [x0, y0, x1, y1])
    });
    let carrier = cast(
        [lx - lr, ly - lr, lx + lr, ly + lr],
        0.4,
        0.0,
        |x, y| {
            let subs = g::SUBS
                .iter()
                .map(|q| (x - q[0]).hypot(y - q[1]) - CARRIER_HOLE)
                .fold(f32::MAX, f32::min);
            (lr - 1.5 - (x - lx).hypot(y - ly))
                .min(subs)
                .min(-PLATE_SEAM - within(&plates, x, y))
        },
        |_, _, d| 9.0 + round_over(d, 2.0),
        |_, _, _| 0,
    );
    sc.add(Part::mesh(
        "left_carrier",
        [0.0, 0.0],
        0.0,
        carrier,
        vec![m::carrier(), m::carrier(), m::wall()],
    ));
    let (windows, feet) = (carrier_fields(g::WINDOW), carrier_fields(g::WINDOW_FOOT));
    for (k, (((plate, [x0, y0, x1, y1]), window), foot)) in plates.iter().zip(&windows).zip(&feet).enumerate() {
        let raised = cast(
            [x0 - 1.0, y0 - 1.0, x1 + 1.0, y1 + 1.0],
            0.3,
            4.0,
            |x, y| inner_distance(plate, x, y).min(-inner_distance(window, x, y)),
            |x, y, d| PLATE_TOP - PLATE_ROUND + round_over(d, PLATE_ROUND) - 2.4 * maker.cover(x, y),
            |x, y, _| u8::from(maker.cover(x, y) > 0.55),
        );
        sc.add(Part::mesh(
            &format!("left_plate_{k}"),
            [0.0, 0.0],
            0.0,
            raised,
            vec![m::carrier(), m::engraved(), m::wall()],
        ));
        let (x0, y0, x1, y1) = window.bounds();
        let walls = cast(
            [x0 - 2.0, y0 - 2.0, x1 + 2.0, y1 + 2.0],
            0.3,
            0.0,
            // Half a pixel under the plate, so no gap can open between the two.
            |x, y| (inner_distance(window, x, y) + 0.5).min(-inner_distance(foot, x, y)),
            |x, y, _| {
                let into = inner_distance(window, x, y).max(0.0);
                let left = (-inner_distance(foot, x, y)).max(0.0);
                PLATE_TOP - PLATE_ROUND - 0.2 - WINDOW_FALL * into / (into + left).max(1e-3)
            },
            |_, _, _| 0,
        );
        sc.add(Part::mesh(
            &format!("left_window_{k}"),
            [0.0, 0.0],
            0.0,
            walls,
            vec![m::window_wall(), m::wall(), m::wall()],
        ));
    }
    // The thin polished ring between the carrier and the rim's cone.
    ring(&mut sc, "left_lip", [lx, ly], 10.0, lr - 4.6, lr - 1.8, 7.4, m::lip());
    for (i, q) in LEFT_SCREWS.iter().enumerate() {
        let at = [lx + q[0] * g::REF, ly + q[1] * g::REF];
        screw(
            &mut sc,
            &format!("left_screw{i}"),
            at,
            PLATE_TOP - 0.1,
            4.6,
            35.0 + 50.0 * i as f32,
        );
    }
    // The seventh stands on the carrier itself, in the middle of the three sub-dials.
    screw(&mut sc, "left_screw6", [lx + 1.0, ly + 1.0], 10.9, 4.6, 20.0);
    for (i, q) in g::SUBS.iter().enumerate() {
        // A turned ring for the marks and, a step higher, the brushed disc for the figures (references 07 and 11).
        sc.add(leaning(
            Part::ring(
                &format!("sub{i}_ring"),
                *q,
                2.0,
                SUB_DISC * g::SUB_R - 1.0,
                g::SUB_R,
                2.0,
                m::sub_ring(),
            ),
            6.0,
        ));
        let disc = SUB_DISC * g::SUB_R;
        sc.add(Part::face(&format!("sub{i}_face"), *q, 4.6, disc - 0.5, m::sub_face()));
        sc.add(Part::ring(
            &format!("sub{i}_edge"),
            *q,
            2.0,
            disc - 0.7,
            disc,
            2.7,
            m::sub_edge(),
        ));
        sc.add(Part::dome(
            &format!("sub{i}_pin"),
            *q,
            4.5,
            4.5,
            1.6,
            0.8,
            [m::anglage(), m::anglage()],
        ));
    }

    // Right pod: the black number ring, the open gap with tabs, the bright inner ring, the dark X.
    let [rx, ry, rr] = g::RT;
    sc.add(Part::face("right_floor", [rx, ry], 0.0, rr, m::floor()));
    sc.add(leaning(
        Part::ring(
            "right_numbers",
            [rx, ry],
            8.0,
            rr * 0.78,
            rr * 0.997,
            5.0,
            m::number_ring(),
        ),
        7.2,
    ));
    // The motto stands proud of the lacquer in polished metal.
    let motto = Lettering::motto();
    let raised = cast(
        [rx - 40.0, ry + 0.74 * rr, rx + 40.0, ry + rr],
        0.2,
        12.0,
        |x, y| 1.4 * (motto.cover(x, y) - 0.45),
        |x, y, _| 13.2 + 1.7 * ease(0.40, 0.95, motto.cover(x, y)),
        |_, _, _| 0,
    );
    sc.add(Part::mesh(
        "right_letters",
        [0.0, 0.0],
        0.0,
        raised,
        vec![m::hand_steel()],
    ));
    ring(&mut sc, "right_lip", [rx, ry], 8.0, rr + 0.2, rr + 3.4, 8.6, m::lip());
    ring(
        &mut sc,
        "right_inner_lip",
        [rx, ry],
        8.0,
        rr * 0.774,
        rr * 0.787,
        5.6,
        m::anglage(),
    );
    sc.add(leaning(
        Part::ring(
            "right_ring",
            [rx, ry],
            10.5,
            rr * 0.516,
            rr * 0.665,
            5.0,
            m::power_ring(),
        ),
        -11.0,
    ));
    sc.add(Part::mesh(
        "right_x_frame",
        [rx, ry],
        7.0,
        x_frame([0.489 * rr, 0.448 * rr, 0.068 * rr, 0.168 * rr], 8.0, 4.0, 2.0),
        vec![m::titanium(), m::rolled("titanium_edge", [0.34, 0.40, 0.45]), m::wall()],
    ));
    for (k, deg) in [0.0_f32, 90.0, 180.0, 270.0].into_iter().enumerate() {
        sc.add(Part::mesh(
            &format!("right_cock_{k}"),
            [rx, ry],
            5.0,
            right_cock(g::RUBY_RIGHT * rr, deg, 0.168 * rr),
            vec![
                m::bracket_steel(),
                m::rolled("bracket_edge", [0.19, 0.194, 0.202]),
                m::wall(),
            ],
        ));
        let at = polar(rx, ry, g::RUBY_RIGHT * rr, deg);
        bearing(&mut sc, &format!("right_cock_{k}"), at, 8.8, RIGHT_JEWEL_R);
    }
    // A black groove runs round the cross's rim, and a thin polished ring outside it (references 01 and 07).
    ring(
        &mut sc,
        "right_cross_lip",
        [rx, ry],
        8.0,
        rr * 0.498,
        rr * 0.515,
        7.6,
        m::lip(),
    );
    for a in [45.0_f32, 135.0, 225.0, 315.0] {
        let tab = Outline::rrect(rx, ry - rr * 0.654, rr * 0.136, rr * 0.284, 2.0, 3);
        sc.add(Part::extrude(
            &format!("right_tab_{a:.0}"),
            rotated(tab, a, [rx, ry]),
            12.0,
            5.0,
            1.0,
            m::right_tab_at(a),
        ));
        screw(
            &mut sc,
            &format!("right_screw_{a:.0}"),
            polar(rx, ry, rr * 0.733, a),
            17.0,
            3.8,
            a,
        );
    }
    sc.add(Part::dome(
        "right_hub",
        [rx, ry],
        10.0,
        9.0,
        2.5,
        1.0,
        [m::hub_turned(), m::hub_turned()],
    ));
    sc
}

/// One sprite: a square ortho frame of `size` px round the pivot at the origin.
struct Sprite {
    file: &'static str,
    size: f32,
    what: &'static str,
    parts: Vec<Part>,
}

/// One hand of a dial, px from its hub (reference 02 at 8x, its edges from the maker's drawing, 11).
struct Baton {
    /// Its tip, and the end of its tail (a tail no longer than the hub stays plain under it).
    span: [f32; 2],
    /// Where its white begins; the stem before it is bare steel.
    white: f32,
    /// The slot cut right through it, from and to: the lower hand of a dial is an open frame up to its white tip,
    /// and the upper one is open where it crosses the ring, so the figure under it shows.
    slot: Option<[f32; 2]>,
    /// Its width.
    w: f32,
}

/// The steel beside a hand's white, and beside its slot (shares of its width).
const HAND_RAIL: [f32; 2] = [0.135, 0.18];
/// The hub's collar (px): what it covers of a hand is never seen.
const COLLAR: f32 = 13.8;

/// The hand `b` as one cut piece, pointing up: slot 0 its steel, slot 1 its white inlay, slot 2 its walls.
fn baton_hand(name: &str, b: &Baton) -> Vec<Part> {
    let [tip, tail] = b.span;
    let h = 0.5 * b.w;
    let point = 0.52 * b.w;
    let mut half = vec![
        [0.0, -tip],
        [h, point - tip],
        [h, -b.white - 1.0],
        [h - 1.0, 2.0 - b.white],
    ];
    if tail > COLLAR {
        // A plain neck and a short head with small barbs.
        half.extend([[h - 1.0, tail - 9.0], [h + 0.8, tail - 9.0], [0.0, tail]]);
    } else {
        half.extend([[h - 1.0, tail], [0.0, tail]]);
    }
    let left = half.iter().rev().filter(|p| p[0] > 0.0).map(|p| [-p[0], p[1]]);
    let shape = outline(half.iter().copied().chain(left).collect());
    // How far inside the slot a point lies, its corners rounded.
    let slot = |x: f32, y: f32| {
        b.slot.map_or(f32::MIN, |[from, to]| {
            let along = 0.5 * (to - from) - (y + 0.5 * (from + to)).abs();
            smin(h - HAND_RAIL[1] * b.w - x.abs(), along, 1.2)
        })
    };
    let inlay = |x: f32, y: f32| {
        let open = b.slot.map_or(
            f32::MAX,
            |[_, to]| if b.white < to { -slot(x, y) - 0.8 } else { -y - to - 0.8 },
        );
        (inner_distance(&shape, x, y) - HAND_RAIL[0] * b.w)
            .min(open)
            .min(-y - b.white)
    };
    let mesh = cast(
        [-h - 2.0, -tip - 1.0, h + 2.0, tail + 1.0],
        0.3,
        2.0,
        |x, y| inner_distance(&shape, x, y).min(-slot(x, y)),
        |x, y, d| 4.2 + round_over(d, 1.3) + 0.4 * ease(0.0, 0.4, inlay(x, y)),
        |x, y, _| u8::from(inlay(x, y) > 0.0),
    );
    vec![Part::mesh(
        name,
        [0.0, 0.0],
        0.0,
        mesh,
        vec![m::hand_steel(), m::lacquer(), m::wall()],
    )]
}

/// How far a wheel's edges are broken (px).
const WHEEL_EDGE: f32 = 0.7;

/// A wheel of the train as one cut piece (references 02 and 11): long teeth on a slim rim, four spokes `spoke` px
/// wide that run into it with a fillet, its edges broken by a polished bevel. Its ruby stands in the cock over it.
fn wheel(name: &str, [inside, root, tip, teeth]: [f32; 4], spoke: f32) -> Vec<Part> {
    let cut = Outline {
        points: toothed(root, tip, teeth as usize),
    };
    let spokes = [35.0_f32, 125.0].map(|a| a.to_radians().sin_cos());
    let half = tip + 1.0;
    let mesh = cast(
        [-half, -half, half, half],
        0.25,
        0.0,
        |x, y| {
            let bars = spokes.map(|(s, c)| 0.5 * spoke - (x * c + y * s).abs());
            let open = -smin(inside - x.hypot(y), -bars[0].max(bars[1]), 1.6);
            inner_distance(&cut, x, y).min(open)
        },
        |_, _, d| 1.6 + round_over(d, WHEEL_EDGE),
        |_, _, d| u8::from(d < WHEEL_EDGE),
    );
    vec![Part::mesh(
        name,
        [0.0, 0.0],
        0.0,
        mesh,
        vec![m::train(), m::train_edge(), m::wall()],
    )]
}

/// The sprites the cluster turns at run time.
fn sprites() -> Vec<Sprite> {
    // The five hands. `side` is the square frame each one turns in.
    let r = g::C[2];
    let hand = |file: &'static str, what: &'static str, b: Baton| Sprite {
        file,
        size: 2.0 * (b.span[0].max(b.span[1]) + 6.0).ceil(),
        what,
        parts: baton_hand(file, &b),
    };
    vec![
        Sprite {
            file: "wheel_centre",
            size: 64.0,
            what: "the centre movement's 30-tooth wheel, one under the ruby at 12 and one at 6 o'clock, lit evenly all round so no highlight turns with it",
            parts: wheel("wheel", g::WHEEL, 3.0),
        },
        Sprite {
            file: "wheel_hub",
            size: 72.0,
            what: "the wheel on the hands' arbor, in mesh with the two above, seen at the inner ends of the cross's windows",
            parts: wheel("hub_wheel", g::WHEEL_HUB, 3.0),
        },
        Sprite {
            file: "wheel_right",
            size: 54.0,
            what: "the right dial's 52-tooth wheel, lit evenly all round, one under each of its four rubies",
            parts: wheel("right_wheel", g::WHEEL_RIGHT, 2.8),
        },
        Sprite {
            file: "hub_cap",
            size: 34.0,
            what: "the turned collar over the hands of every dial, with its bored pin (reference 02)",
            parts: vec![Part::lathe("hub_collar", [0.0, 0.0], 0.0, hub_profile(), vec![m::hub_turned()])],
        },
        hand(
            "hand_rpm",
            "the rev hand: an open steel frame, a white tip and a short tail",
            Baton { span: [0.575 * r, 0.178 * r], white: 0.39 * r, slot: Some([0.143 * r, 0.39 * r]), w: 11.0 },
        ),
        hand(
            "hand_speed",
            "the speed hand: a white inlay in a steel frame, cut open where it crosses the rev ring",
            Baton { span: [SPEED_HAND * r, 9.0], white: 0.148 * r, slot: Some([0.495 * r, 0.58 * r]), w: 11.2 },
        ),
        hand(
            "hand_sub",
            "a small dial's hand: a white inlay in a steel frame",
            Baton { span: [0.75 * g::SUB_R, 6.0], white: 12.5, slot: None, w: 5.6 },
        ),
        hand(
            "hand_power",
            "the power hand: a white inlay in a steel frame, cut open where it crosses the torque ring",
            Baton {
                span: [0.92 * g::RT[2], 9.0],
                white: 0.148 * g::RT[2],
                slot: Some([0.504 * g::RT[2], 0.57 * g::RT[2]]),
                w: 9.2,
            },
        ),
        hand(
            "hand_torque",
            "the torque hand: an open steel frame, a white tip and a short tail",
            Baton {
                span: [0.62 * g::RT[2], 0.273 * g::RT[2]],
                white: 0.41 * g::RT[2],
                slot: Some([0.148 * g::RT[2], 0.41 * g::RT[2]]),
                w: 10.2,
            },
        ),
    ]
}

/// The collar over the hands (reference 02 at 14x): a flat pin in a shallow bore whose 31° wall takes the light on the
/// side away from it, a flat land, and a shoulder that rolls from 8° to 32° down to the hands, so that its
/// crescent runs from the top, by the land, to the right, by the rim, as on the photo.
fn hub_profile() -> geom::Profile {
    geom::Profile::new()
        .sharp(0.0, 2.0, 0)
        .round(2.6, 2.0, 0, 0.2)
        .round(3.0, 2.0, 0, 0.1)
        .round(5.6, 3.6, 0, 0.4)
        .round(8.8, 3.6, 0, 0.9)
        .round(10.4, 3.36, 0, 0.8)
        .round(11.9, 2.86, 0, 0.8)
        .round(13.0, 2.28, 0, 0.6)
        .round(13.8, 1.78, 0, 0.3)
        .sharp(13.8, -6.0, 0)
        .build()
}

/// A sprite's keys, its highlights levelled.
fn sprite_keys(out: &crate::hero::Rendered, file: &str) -> Result<Vec<img::Img>> {
    let down = (SPRITE_SCALE[0] / SPRITE_SCALE[1]) as usize;
    if file == "hub_cap" {
        return balanced_keys(out, down);
    }
    let mut ims = Vec::with_capacity(out.beauty.len());
    for path in &out.beauty {
        let mut im = img::load(path)?.to_channels(4);
        // The plate has its own path (`keep_plate`).
        // Asset check 2026-12-16 (Check 4 nit): 2 to 23 % of the movement sprites' pixels clipped
        // at 255. Their steel now rolls off on a soft knee under white, so a polished flank keeps
        // its gradient when the kit lifts the train to board v2.9's bright steel.
        if file.starts_with("wheel") {
            img::cap_highlights(&mut im, 0.55, 0.75);
        }
        ims.push(img::box_down(&im, down));
    }
    if file.starts_with("hand_") {
        level_hand(&mut ims);
    }
    Ok(ims)
}

/// Copies the rest key and the swing keys of `out` into the repo as `<file>_k<i>.png`, with a
/// ledger row each.
fn keep(
    ctx: &Ctx,
    sc: &Scene,
    out: &crate::hero::Rendered,
    file: &str,
    what: &str,
    rows: &mut Vec<String>,
) -> Result<()> {
    let ims = sprite_keys(out, file)?;
    save_keys(ctx, sc, &ims, file, what, rows)?;
    let (true, Some(rest)) = (file.starts_with("wheel"), ims.first()) else {
        return Ok(());
    };
    let (name, im) = (format!("{file}_spun.png"), spun(rest));
    let bytes = img::save_png(&im, &ctx.abs(&format!("{DIR}/{name}")), false, true)?;
    rows.push(format!(
        "| `{name}` | colour, straight alpha | {}x{} | {} KB | asset-forge: the mean of `{file}_k0.png` over a full turn | MIT (asset-forge) | the same wheel when its teeth move too fast to be seen one by one |",
        im.w,
        im.h,
        bytes / 1024,
    ));
    Ok(())
}

/// What the eye sees of a wheel that spins too fast to follow: at every radius the mean of its colour and cover
/// over a full turn.
fn spun(im: &img::Img) -> img::Img {
    const STEPS: usize = 4;
    let mut out = im.clone();
    if im.c < 4 {
        return out;
    }
    let mid = [0.5 * (im.w as f32 - 1.0), 0.5 * (im.h as f32 - 1.0)];
    let ring = |k: usize| (((k % im.w) as f32 - mid[0]).hypot((k / im.w) as f32 - mid[1]) * STEPS as f32) as usize;
    // Per ring: the premultiplied light, the cover and the count.
    let mut sums = vec![[0.0_f32; 5]; (im.w + im.h) * STEPS];
    for (k, px) in im.data.chunks_exact(im.c).enumerate() {
        let sum = &mut sums[ring(k)];
        for i in 0..3 {
            sum[i] += img::srgb_decode(px[i]) * px[3];
        }
        sum[3] += px[3];
        sum[4] += 1.0;
    }
    let c = im.c;
    for (k, px) in out.data.chunks_exact_mut(c).enumerate() {
        // Three rings together, so a ring of few pixels does not speckle.
        let at = ring(k);
        let near = sums[at.saturating_sub(STEPS / 2)..=at + STEPS / 2]
            .iter()
            .fold([0.0_f32; 5], |mut a, s| {
                a.iter_mut().zip(s).for_each(|(a, s)| *a += s);
                a
            });
        for i in 0..3 {
            px[i] = img::srgb_encode(near[i] / near[3].max(1e-6));
        }
        px[3] = near[3] / near[4].max(1.0);
    }
    out
}

/// The white of a lacquered hand, linear: 4.5:1 and more on the X's arms, and its bevels still show
/// (at 0 stops the lacquer clipped to flat white, 57 to 84 % of the pixels on 2026-12-16).
const HAND_WHITE: f32 = 0.74;

/// Levels a hand's keys, rendered [`PLATE_STOPS`] down: the rest key's lacquer (the 75th percentile
/// of its solid pixels) lands at [`HAND_WHITE`], every key takes the same scale, and the brightest
/// facets roll off softly.
fn level_hand(ims: &mut [img::Img]) {
    let Some(rest) = ims.first().filter(|im| im.c >= 4) else {
        return;
    };
    let mut lum: Vec<f32> = rest
        .data
        .chunks_exact(rest.c)
        .filter(|px| px[3] > 0.9)
        .map(|px| {
            0.2126 * img::srgb_decode(px[0]) + 0.7152 * img::srgb_decode(px[1]) + 0.0722 * img::srgb_decode(px[2])
        })
        .collect();
    if lum.is_empty() {
        return;
    }
    lum.sort_by(f32::total_cmp);
    let k = HAND_WHITE / lum[lum.len() * 3 / 4].max(1e-3);
    for im in ims {
        let c = im.c;
        for px in im.data.chunks_exact_mut(c) {
            for v in px.iter_mut().take(3) {
                // Facets over 1 saturate here, then the roll-off below takes them to 0.8.
                *v = img::srgb_encode(img::srgb_decode(*v) * k);
            }
        }
        img::cap_highlights(im, 0.66, 0.85);
    }
}

/// The keys of `out`, balanced as the plate ([`balance_plate`]) and boxed `down` to 1.
fn balanced_keys(out: &crate::hero::Rendered, down: usize) -> Result<Vec<img::Img>> {
    out.beauty
        .iter()
        .map(|path| {
            let mut im = img::load(path)?.to_channels(4);
            balance_plate(&mut im);
            Ok(img::box_down(&im, down))
        })
        .collect()
}

/// Writes the keys `ims` of `file` and their ledger rows.
fn save_keys(ctx: &Ctx, sc: &Scene, ims: &[img::Img], file: &str, what: &str, rows: &mut Vec<String>) -> Result<()> {
    let keys: Vec<f32> = turns(sc).iter().map(|moved| SWING[0] + moved).collect();
    for (i, im) in ims.iter().enumerate() {
        let name = format!("{file}_k{i}.png");
        let rel = format!("{DIR}/{name}");
        let bytes = img::save_png(im, &ctx.abs(&rel), false, true)?;
        rows.push(format!(
            "| `{name}` | colour, straight alpha | {}x{} | {} KB | blender:hero (Cycles {SAMPLES} samples, seed 0, master `D:\\FH6\\dashes\\bugatti_tourbillon\\masters\\hero_{}\\beauty_{i}.png` at {}x, parallel camera) {what}; key azimuth {:.0}° | MIT (asset-forge) | {what} |",
            im.w,
            im.h,
            bytes / 1024,
            sc.name,
            sc.frame.scale,
            keys.get(i).copied().unwrap_or(0.0),
        ));
    }
    Ok(())
}

/// The plate's light balance (straight alpha, sRGB-encoded, rendered [`PLATE_STOPS`] down):
/// back to the light at 0 stops, exposure [`PLATE_EXPOSURE`], the photo's [`CONTRAST`], then every pixel rolls off
/// under [`BODY_CAP`], except the brightest raw glints (from [`STREAK_FROM`], fully at
/// [`STREAK_TO`]), which take the soft [`STREAK_KNEE`] instead. The hue is kept (the linear RGB
/// is scaled); alpha is untouched.
fn balance_plate(im: &mut img::Img) {
    let c = im.c;
    if c < 3 {
        return;
    }
    let roll = |y: f32, (knee, cap): (f32, f32)| {
        if y <= knee {
            y
        } else {
            let span = cap - knee;
            knee + span * (1.0 - (-(y - knee) / span).exp())
        }
    };
    let (knee, ceil, scale) = STREAK_KNEE;
    let streak = |z: f32| {
        if z <= knee {
            z
        } else {
            let x = z - knee;
            knee + (ceil - knee) * x / (x + scale)
        }
    };
    let stops = 2f32.powf(-PLATE_STOPS);
    for px in im.data.chunks_exact_mut(c) {
        let lin = [
            img::srgb_decode(px[0]),
            img::srgb_decode(px[1]),
            img::srgb_decode(px[2]),
        ];
        let y_m = 0.2126 * lin[0] + 0.7152 * lin[1] + 0.0722 * lin[2];
        if y_m <= 0.0 {
            continue;
        }
        let y = y_m * stops;
        let z = CONTRAST_MID * (y * PLATE_EXPOSURE / CONTRAST_MID).powf(CONTRAST);
        let s = ((y - STREAK_FROM) / (STREAK_TO - STREAK_FROM)).clamp(0.0, 1.0);
        let s = s * s * (3.0 - 2.0 * s);
        let base = roll(z, BODY_CAP);
        let out = base + (streak(z) - base) * s;
        let k = out / y_m;
        for (v, l) in px.iter_mut().zip(lin) {
            *v = img::srgb_encode(l * k);
        }
    }
}

/// Which layer of the exploded view a plate part belongs to, from the back (0) to the housing (4).
fn layer_of(name: &str) -> usize {
    let is = |list: &[&str]| list.iter().any(|p| name.starts_with(p));
    if is(&["housing", "opening"]) {
        4
    } else if name == "window" || is(&["movement_floor", "left_floor", "right_floor"]) {
        0
    } else if is(&["arm_", "rack_", "lever_", "bar_", "blade_", "clip_", "slide_", "pin_"]) {
        1
    } else if is(&[
        "speed_",
        "tick_",
        "window_",
        "left_",
        "sub",
        "right_numbers",
        "right_lip",
        "right_letters",
    ]) {
        2
    } else {
        3
    }
}

/// The light study behind [`CABIN`]: the plate at 1x under each of its lamps alone, all as bright as white, and
/// under the surround alone, to [`LOOK_DIR`]. A ring is one scene whose single lamp takes every place in turn.
fn build_lamps(ctx: &Ctx, scratch: &Path) -> Result<()> {
    let dir = Path::new(LOOK_DIR).join("lamps");
    std::fs::create_dir_all(&dir).map_err(|e| io_err(&dir, e))?;
    let mut plate = plate_scene();
    plate.frame = Frame::envelope(&frame::COCKPIT);
    plate.samples = 64;
    let span = plate.frame.w.max(plate.frame.h);
    let studies = CABIN
        .iter()
        .map(|&(el, size, lamps)| (el, vec![lamp(span, NOON, el, size, 1.0)], lamps.len()))
        .chain(core::iter::once((0.0, Vec::new(), 1)));
    for (el, lights, n) in studies {
        let mut sc = plate.clone();
        sc.name = format!("bugatti_lamps_{el:.0}");
        sc.rig.hdri = if lights.is_empty() { 1.0 } else { 0.0 };
        sc.rig.lights = lights;
        sc.swing = (1..n).map(|k| lamp_az(k, n)).collect();
        sc.passes.swing = n > 1;
        println!("  blender light study, elevation {el:.0}, {n} lamps");
        let out = sc.render(&ctx.paths, &scratch.join(&sc.name))?;
        for (k, path) in out.beauty.iter().enumerate() {
            let to = dir.join(format!("el{el:.0}_{k}.png"));
            std::fs::copy(path, &to).map_err(|e| io_err(&to, e))?;
        }
    }
    Ok(())
}

/// A trial: the plate with the light, the metals and the size that `trial.json` in [`LOOK_DIR`] asks for, so a
/// look is judged before it goes into this file. Keys: `lamps` (rows as in [`CABIN`]), `sky`, `mats` (parameters
/// by material name), `scale`, `samples`, `swing`, `sprites` (the files of [`sprites`], [`BRIDGES`] and [`ARMS`] to
/// draw), and `plate` (false for no plate).
fn build_trial(ctx: &Ctx, scratch: &Path) -> Result<()> {
    let dir = Path::new(LOOK_DIR);
    let ask = dir.join("trial.json");
    let text = std::fs::read_to_string(&ask).map_err(|e| io_err(&ask, e))?;
    let ask: Value = serde_json::from_str(&text).map_err(|e| tool_err("trial.json", e.to_string()))?;
    let named = |file: &str| ask["sprites"].as_array().is_some_and(|l| l.iter().any(|v| v == file));
    for sp in sprites().iter().filter(|sp| named(sp.file)) {
        println!("  blender trial sprite {}", sp.file);
        let out = sprite_scene(sp).render(&ctx.paths, &scratch.join(format!("trial_{}", sp.file)))?;
        for (i, im) in sprite_keys(&out, sp.file)?.iter().enumerate() {
            img::save_png(im, &dir.join(format!("trial_{}_k{i}.png", sp.file)), false, true)?;
        }
    }
    let num = |v: &Value, or: f32| v.as_f64().map_or(or, |x| x as f32);
    let samples = num(&ask["samples"], 96.0).clamp(16.0, 1024.0) as u32;
    let set_mats = |sc: &mut Scene| {
        let Some(sets) = ask["mats"].as_object() else {
            return;
        };
        for mat in sc.parts.iter_mut().flat_map(|p| &mut p.mats) {
            if let Some(set) = sets.get(mat.name()).and_then(Value::as_object) {
                mat.v.extend(set.iter().map(|(k, v)| (k.clone(), v.clone())));
            }
        }
    };
    for (file, _, down, mut sc) in moving_scenes(&plate_scene())
        .into_iter()
        .filter(|(file, ..)| named(file))
    {
        println!("  blender trial {file}");
        sc.name = format!("bugatti_trial_{file}");
        sc.samples = samples;
        sc.passes.swing = ask["swing"].as_bool().unwrap_or(false);
        set_mats(&mut sc);
        let out = sc.render(&ctx.paths, &scratch.join(&sc.name))?;
        for (i, im) in balanced_keys(&out, down)?.iter().enumerate() {
            img::save_png(im, &dir.join(format!("trial_{file}_k{i}.png")), false, true)?;
        }
    }
    if ask["plate"].as_bool() == Some(false) {
        return Ok(());
    }
    let scale = num(&ask["scale"], 1.0).clamp(1.0, 4.0).round();
    let mut sc = plate_scene();
    sc.name = "bugatti_trial".into();
    sc.frame = Frame::envelope(&frame::COCKPIT).scaled(scale);
    sc.samples = samples;
    sc.passes.swing = ask["swing"].as_bool().unwrap_or(false);
    if let Some(rows) = ask["lamps"].as_array() {
        let rings: Vec<(f32, f32, Vec<f32>)> = rows
            .iter()
            .map(|r| {
                let lamps = r[2].as_array().map(|l| l.iter().map(|v| num(v, 0.0)).collect());
                (num(&r[0], 90.0), num(&r[1], 0.5), lamps.unwrap_or_default())
            })
            .collect();
        let rings: Vec<LampRing<'_>> = rings.iter().map(|(el, size, l)| (*el, *size, l.as_slice())).collect();
        sc.rig = cabin_rig(1440.0, &rings, num(&ask["sky"], 0.0));
    }
    set_mats(&mut sc);
    println!("  blender trial plate at {scale}x");
    let out = sc.render(&ctx.paths, &scratch.join("trial"))?;
    for (i, path) in out.beauty.iter().enumerate() {
        let mut im = img::load(path)?.to_channels(4);
        balance_plate(&mut im);
        let im = if scale > 1.0 {
            img::box_down(&im, scale as usize)
        } else {
            im
        };
        img::save_png(&im, &dir.join(format!("trial_k{i}.png")), false, true)?;
    }
    Ok(())
}

/// The exploded view's layers (TJX, 2026-12-16): the plate's parts in five groups, each rendered alone
/// from the same tilted lens, so a graphic can lift them apart. To the FH6 drive; no asset is touched.
fn build_exploded(ctx: &Ctx, scratch: &Path) -> Result<()> {
    let dir = Path::new(r"D:\FH6\dashes\bugatti_tourbillon\skins\exploded");
    std::fs::create_dir_all(dir).map_err(|e| io_err(dir, e))?;
    let mut plate = plate_scene();
    plate.parts.extend(ARMS.iter().flat_map(arm));
    for layer in 0..5 {
        let mut sc = plate.clone();
        sc.name = format!("bugatti_exploded_{layer}");
        sc.frame = Frame::rect(-760.0, -360.0, 1520.0, 640.0)
            .scaled(2.0)
            .persp(150.0, 52.0);
        sc.parts.retain(|p| layer_of(&p.name) == layer);
        if layer == 0 {
            // The floor is pure black in the dash; here it shows as the plate it is.
            for p in &mut sc.parts {
                if p.name.ends_with("floor") {
                    p.mats = vec![m::gunmetal()];
                }
            }
        }
        sc.passes.swing = false;
        let names: Vec<&str> = sc.parts.iter().map(|p| p.name.as_str()).collect();
        println!("  blender exploded layer {layer}: {}", names.join(" "));
        let out = sc.render(&ctx.paths, &scratch.join(&sc.name))?;
        for path in &out.beauty {
            let mut im = img::load(path)?.to_channels(4);
            balance_plate(&mut im);
            img::save_png(&im, &dir.join(format!("layer_{layer}.png")), false, true)?;
        }
    }
    Ok(())
}

/// The digital study: two ComfyUI textures, the dash under the studio and one pass per three light
/// groups, to the dash's folder on the FH6 drive; no asset is touched.
fn build_digital(ctx: &Ctx, scratch: &Path) -> Result<()> {
    let masters = Path::new(DIGITAL_MASTERS);
    std::fs::create_dir_all(masters).map_err(|e| io_err(masters, e))?;
    let dir = Path::new(r"D:\FH6\dashes\bugatti_tourbillon\skins\obsidian");
    std::fs::create_dir_all(dir).map_err(|e| io_err(dir, e))?;
    for recipe in [&OBSIDIAN, &GLACIER] {
        println!("  comfyui {} (seed {})", recipe.name, recipe.seed);
        let made = texture::make_texture(&ctx.paths, recipe, TILE_SIZE, &scratch.join("textures"))?;
        let to = masters.join(format!("{}.png", recipe.name));
        std::fs::copy(&made, &to).map_err(|e| io_err(&to, e))?;
    }
    println!("  blender digital dash");
    let out = digital_scene(None).render(&ctx.paths, &scratch.join("digital"))?;
    for (i, path) in out.beauty.iter().enumerate() {
        let mut im = img::load(path)?.to_channels(4);
        balance_plate(&mut im);
        img::save_png(&im, &dir.join(format!("plate_cockpit_k{i}.png")), false, true)?;
    }
    for pass in 0..DIGITAL_GROUPS.div_ceil(3) {
        println!("  blender digital light pass {pass}");
        let out = digital_scene(Some(pass)).render(&ctx.paths, &scratch.join(format!("digital_light_{pass}")))?;
        if let Some(path) = &out.emission {
            let to = dir.join(format!("light_{pass}.png"));
            std::fs::copy(path, &to).map_err(|e| io_err(&to, e))?;
        }
    }
    Ok(())
}

/// Twelve equal soft lights all round, 50 degrees up, and a dim sky: a part lit from no side, so the
/// cluster turns a wheel's teeth without turning its highlight (PaganiHorologerie's `ring_rig`).
fn ring_rig(span: f32) -> Rig {
    const NAMES: [&str; 12] = [
        "ring00", "ring01", "ring02", "ring03", "ring04", "ring05", "ring06", "ring07", "ring08", "ring09", "ring10",
        "ring11",
    ];
    let s = span.max(100.0);
    Rig {
        lights: NAMES
            .iter()
            .enumerate()
            .map(|(k, &n)| Light::soft(n, 30.0 * k as f32, 50.0, s * 2.2, s * 0.5, 0.22))
            .collect(),
        hdri: 0.08,
        hdri_rot: 0.0,
        target: [0.0, 0.0, 0.0],
        exposure: 0.0,
        env: None,
    }
}

/// The two long arms ([`g::Arm`]).
const ARMS: [g::Arm; 2] = [g::ARM_LEFT, g::ARM_RIGHT];

/// The metal that lies over the arms and the turning wheels, once more on its own: the file, the dial's centre, half the side
/// (px) and the plate's parts it holds.
type Bridge = (&'static str, [f32; 2], f32, &'static [&'static str]);
const BRIDGES: [Bridge; 2] = [
    (
        "bridge",
        [g::C[0], g::C[1]],
        150.0,
        &[
            "x_",
            "bracket_",
            "inner_bezel",
            "hub",
            "rev_ring",
            "jewel12",
            "rack_",
            "blade_",
            "clip_",
            "lever_",
            "bar_",
            "slide_",
            "pin_",
            "window",
        ],
    ),
    (
        "bridge_right",
        [g::RT[0], g::RT[1]],
        70.0,
        &["right_x_frame", "right_cock_", "right_cross_lip", "right_hub"],
    ),
];

/// A bridge's scene: the plate's own parts, light, eye and scale in a smaller frame, so it lies on the plate
/// without a seam and the wheels turn between the two.
fn bridge_scene(plate: &Scene, (file, [x, y], half, parts): Bridge) -> Scene {
    let mut sc = plate.clone();
    sc.name = format!("bugatti_{file}");
    sc.frame = Frame::rect(x - half, y - half, 2.0 * half, 2.0 * half).scaled(MASTER_SCALE);
    sc.parts.retain(|p| parts.iter().any(|q| p.name.starts_with(q)));
    sc
}

/// A long arm's scene: the plate's light and eye on the arm alone, its pivot in the middle of the frame.
fn arm_scene(plate: &Scene, a: &g::Arm) -> Scene {
    let mut sc = plate.clone();
    sc.name = format!("bugatti_{}", a.file);
    let [x, y] = [g::C[0] + a.pivot[0], g::C[1] + a.pivot[1]];
    sc.frame = Frame::square(x, y, g::ARM_SIDE).scaled(SPRITE_SCALE[0]);
    sc.parts = arm(a);
    sc
}

/// The movement's scenes in the plate's own light: the covers, then the arms. Each: its file, what it is for the
/// ledger, how far its render is boxed down, and the scene.
fn moving_scenes(plate: &Scene) -> Vec<(&'static str, &'static str, usize, Scene)> {
    let covers = BRIDGES.iter().map(|&bridge| {
        let what = "the plate's metal over the moving arms and wheels, so they turn between the two";
        (bridge.0, what, MASTER_SCALE as usize, bridge_scene(plate, bridge))
    });
    let arms = ARMS.iter().map(|a| {
        let what = "a long arm of the centre movement, one plate with a rack at either end, which swings with its hand";
        let down = (SPRITE_SCALE[0] / SPRITE_SCALE[1]) as usize;
        (a.file, what, down, arm_scene(plate, a))
    });
    covers.chain(arms).collect()
}

/// A sprite's scene: a square frame with the pivot at its centre.
fn sprite_scene(sp: &Sprite) -> Scene {
    let mut sc = Scene::new(
        &format!("bugatti_{}", sp.file),
        Frame::square(0.0, 0.0, sp.size).scaled(SPRITE_SCALE[0]),
    );
    sc.samples = SAMPLES;
    sc.passes = Passes {
        beauty: true,
        swing: true,
        data: false,
        ao: false,
        rmh: false,
        emission: false,
    };
    for p in &sp.parts {
        sc.add(p.clone());
    }
    if sp.file.starts_with("hand_") {
        sc.rig.exposure = PLATE_STOPS;
    }
    if sp.file.starts_with("wheel") {
        sc.rig = ring_rig(sp.size);
        sc.swing = vec![-25.0, 25.0];
    }
    if sp.file == "hub_cap" {
        // It never turns, so it keeps the plate's light.
        sc.rig = cabin_rig(1440.0, &CABIN, CABIN_SKY);
        sc.swing = [-25.0, 25.0]
            .map(|swing| sc.rig.lights.first().map_or(NOON, |l| l.az) + swing)
            .to_vec();
    }
    sc
}

/// Makes [`BRUSHING`] (ComfyUI, once), files it with its 1024 px base, and evens out its light for Blender.
fn make_brushing(ctx: &Ctx, scratch: &Path) -> Result<()> {
    let masters = Path::new(DIGITAL_MASTERS);
    std::fs::create_dir_all(masters).map_err(|e| io_err(masters, e))?;
    println!("  comfyui {} (seed {})", BRUSHING.name, BRUSHING.seed);
    let made = texture::make_patch(&ctx.paths, &BRUSHING, TILE_SIZE, &scratch.join("textures"))?;
    let base = made.with_file_name(format!("{}_base.png", BRUSHING.name));
    for (from, to) in [
        (&made, format!("{}.png", BRUSHING.name)),
        (&base, format!("{}_base_1024.png", BRUSHING.name)),
    ] {
        let to = masters.join(to);
        std::fs::copy(from, &to).map_err(|e| io_err(&to, e))?;
    }
    let (window, spread) = BRUSHING_EVEN;
    let flat = img::neutral_luma(&img::load(&made)?, window, spread);
    img::save_png(&flat, &masters.join(BRUSHING_FLAT), false, true)?;
    Ok(())
}

/// Builds the movement plate, its moving parts and the sprites (Blender), and writes the ledger.
pub fn build(ctx: &mut Ctx) -> Result<()> {
    let out_dir = ctx.abs(DIR);
    std::fs::create_dir_all(&out_dir).map_err(|e| io_err(&out_dir, e))?;
    let scratch = ctx.scratch("bugatti_tourbillon")?;
    let skin = skin();
    if skin == "obsidian" {
        return build_digital(ctx, &scratch);
    }
    if skin == "exploded" {
        return build_exploded(ctx, &scratch);
    }
    if skin == "lamps" {
        return build_lamps(ctx, &scratch);
    }
    make_brushing(ctx, &scratch)?;
    if skin == "brushing" {
        return Ok(());
    }
    if skin == "trial" {
        return build_trial(ctx, &scratch);
    }
    if !skin.is_empty() && skin != "plates" {
        // A study: only the plate, to the dash's folder on the FH6 drive; no asset is touched.
        let plate = plate_scene();
        println!("  blender movement plate, skin {skin}");
        let out = plate.render(&ctx.paths, &scratch.join(format!("skin_{skin}")))?;
        let dir = Path::new(r"D:\FH6\dashes\bugatti_tourbillon\skins").join(&skin);
        std::fs::create_dir_all(&dir).map_err(|e| io_err(&dir, e))?;
        for (i, path) in out.beauty.iter().enumerate() {
            let mut im = img::load(path)?.to_channels(4);
            balance_plate(&mut im);
            let im = img::box_down(&im, MASTER_SCALE as usize);
            img::save_png(&im, &dir.join(format!("plate_cockpit_k{i}.png")), false, true)?;
        }
        for sp in sprites() {
            println!("  blender sprite {}, skin {skin}", sp.file);
            let out = sprite_scene(&sp).render(&ctx.paths, &scratch.join(format!("{}_{skin}", sp.file)))?;
            for (i, im) in sprite_keys(&out, sp.file)?.iter().enumerate() {
                img::save_png(im, &dir.join(format!("{}_k{i}.png", sp.file)), false, true)?;
            }
        }
        return Ok(());
    }
    let mut rows = Vec::new();
    let plate = plate_scene();
    println!("  blender movement plate (cockpit, {} parts)", plate.parts.len());
    let out = plate.render(&ctx.paths, &scratch.join("plate_cockpit"))?;
    save_keys(
        ctx,
        &plate,
        &balanced_keys(&out, MASTER_SCALE as usize)?,
        "plate_cockpit",
        "the cockpit movement plate (board v2.9d), traced on reference 02: a satin aluminium casting with four milled openings over the movement; a black speed ring; a turned grey rev ring under four screwed tabs; the brushed cross and the brackets of its rubies in a polished bezel; the D-shaped window; the right dial's blue-grey cross; and three black sunray faces in polished bezels",
        &mut rows,
    )?;
    let moving = moving_scenes(&plate).into_iter();
    for (file, what, down, sc) in moving.filter(|(file, ..)| skin.is_empty() || file.starts_with("bridge")) {
        println!("  blender {file} ({} parts)", sc.parts.len());
        let out = sc.render(&ctx.paths, &scratch.join(file))?;
        save_keys(ctx, &sc, &balanced_keys(&out, down)?, file, what, &mut rows)?;
    }
    if skin == "plates" {
        // The plate and the metal over its moving parts alone, after a change that no sprite shows.
        let old = std::fs::read_to_string(ctx.abs(&format!("{DIR}/ASSETS.md"))).unwrap_or_default();
        rows.extend(rows_left_alone(&old, &rows));
        return write_ledger(ctx, &rows);
    }
    for sp in sprites() {
        let sc = sprite_scene(&sp);
        println!("  blender sprite {}", sp.file);
        let out = sc.render(&ctx.paths, &scratch.join(sp.file))?;
        keep(ctx, &sc, &out, sp.file, sp.what, &mut rows)?;
    }
    write_ledger(ctx, &rows)
}

/// The rows of the list `old` whose files are in none of `rows`: what a run of some parts leaves as it was.
fn rows_left_alone(old: &str, rows: &[String]) -> Vec<String> {
    let file = |row: &str| row.split('|').nth(1).map(|cell| cell.trim().to_owned());
    old.lines()
        .filter(|line| line.starts_with("| `") && rows.iter().all(|r| file(r) != file(line)))
        .map(str::to_owned)
        .collect()
}

/// Writes the dash's asset list: the ComfyUI picture in the plate, then the runtime files (`rows`).
fn write_ledger(ctx: &Ctx, rows: &[String]) -> Result<()> {
    let mut md = String::from(
        "# BugattiTourbillon assets\n\nBuilt by `cargo run --release -p asset-forge -- --masters bugatti_tourbillon build --set bugatti_tourbillon` (recipe `tools/asset-forge/src/recipes/bugatti_tourbillon.rs`, board v2.9d). The plate covers the cockpit envelope at 1:1 (1440x560 from (-720, -320), local 4K px); each sprite is a square frame with the pivot at its centre. `_k0` is the rest key, `_k1` and `_k2` the G-swing keys. The cluster draws its procedural hardware when the files are missing.\n\n| File | Kind | Size | Bytes | Generator (recipe + seed) | Licence | Used for |\n|---|---|---|---|---|---|---|\n",
    );
    let _ = writeln!(
        md,
        "| (no runtime file: rendered into `plate_cockpit_*.png`) | brushed metal, one straight sheet | {TILE_SIZE}x{TILE_SIZE} | master | comfyui:bugatti_tourbillon::BRUSHING (SDXL base 1.0, 1024 px, 4x-UltraSharp, no seam repaint) seed={} prompt=\"{}\", master `{DIGITAL_MASTERS}\\{}.png` with its 1024 px base `{}_base_1024.png` | CreativeML Open RAIL++-M output (SDXL); MIT (asset-forge) | the brushing of the right dial's cross, bent round its hub in Blender |",
        BRUSHING.seed, BRUSHING.prompt, BRUSHING.name, BRUSHING.name,
    );
    for r in rows {
        let _ = writeln!(md, "{r}");
    }
    let ledger = ctx.abs(&format!("{DIR}/ASSETS.md"));
    img::write_file(&ledger, md.as_bytes())?;
    println!("  wrote {DIR}/ASSETS.md ({} files)", rows.len());
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_run_of_the_plates_keeps_the_other_rows() {
        let old = "# T\n\n| File | Kind |\n|---|---|\n| (no runtime file) | x |\n| `plate_k0.png` | old |\n| `hub_k0.png` | kept |\n";
        let new = vec!["| `plate_k0.png` | new |".to_owned()];
        assert_eq!(rows_left_alone(old, &new), ["| `hub_k0.png` | kept |"]);
        assert!(rows_left_alone("", &new).is_empty());
    }

    fn inside(o: &Outline, p: [f32; 2]) -> bool {
        let mut c = false;
        let n = o.points.len();
        for i in 0..n {
            let (a, b) = (o.points[i], o.points[(i + n - 1) % n]);
            if (a[1] > p[1]) != (b[1] > p[1]) && p[0] < (b[0] - a[0]) * (p[1] - a[1]) / (b[1] - a[1]) + a[0] {
                c = !c;
            }
        }
        c
    }

    #[test]
    fn the_openings_sit_inside_the_housing_and_it_inside_the_envelope() {
        let h = hull();
        for o in openings() {
            for p in &o.points {
                assert!(inside(&h, *p), "{p:?} outside the housing");
                // Board v2.9b: no opening runs into a dial (v2.9a's lower pair did).
                for c in [g::C, g::L, g::RT] {
                    let gap = (p[0] - c[0]).hypot(p[1] - c[1]) - c[2];
                    assert!(gap > 4.0, "{p:?} is {gap} px from a dial");
                }
            }
        }
        let (x0, y0, x1, y1) = h.bounds();
        let [ex, ey, ew, eh] = frame::COCKPIT.envelope;
        assert!(
            x0 > ex && y0 > ey && x1 < ex + ew && y1 < ey + eh,
            "{x0} {y0} {x1} {y1}"
        );
    }

    #[test]
    fn the_left_plates_carry_their_screws_and_the_engraving() {
        let [lx, ly, _] = g::L;
        let (plates, windows) = (carrier_fields(g::PLATE), carrier_fields(g::WINDOW));
        let metal = |x: f32, y: f32| {
            let at = |o: &[Outline]| o.iter().map(|o| inner_distance(o, x, y)).fold(f32::MIN, f32::max);
            at(&plates).min(-at(&windows))
        };
        for q in LEFT_SCREWS {
            let at = metal(lx + q[0] * g::REF, ly + q[1] * g::REF);
            assert!(at > 6.0, "{q:?} stands {at} px from its plate's edge");
        }
        // The number's band, 8 px tall round 124 px up, clear of the window and the plate's edge.
        for up in [120.0, 128.0] {
            assert!(metal(lx, ly - up) > 2.0);
        }
        // Each window keeps its metal all round, and its foot lies inside it.
        for ((plate, window), foot) in plates.iter().zip(&windows).zip(carrier_fields(g::WINDOW_FOOT)) {
            assert!(window.points.iter().all(|p| inner_distance(plate, p[0], p[1]) > 6.0));
            assert!(foot.points.iter().all(|p| inner_distance(window, p[0], p[1]) > 5.0));
        }
        // The plates are three pieces: none reaches the middle, where the seventh screw stands.
        assert!(metal(lx + 1.0, ly + 1.0) < -9.0);
    }

    #[test]
    fn outlines_wind_like_the_library() {
        assert!(hull().area() > 0.0);
        assert!(openings().iter().all(|o| o.area() > 0.0));
        // Every hole sits inside its own pocket, with a band of metal all the way round.
        for (pocket, hole) in openings().iter().zip(opening_holes()) {
            for p in &hole.points {
                let band = inner_distance(pocket, p[0], p[1]);
                assert!(band > 2.5, "{p:?}: a band of {band} px");
            }
        }
        // The window: open in the middle, its bottom at 0.86 R, its corners rounded.
        let [cx, cy, rr] = g::C;
        assert!(window_field(cx, cy + 0.7 * rr) > 20.0);
        assert!(window_field(cx, cy + 0.86 * rr).abs() < 0.1);
        assert!(window_field(cx + 0.56 * rr, cy + 0.65 * rr) < 0.0);
        assert!(Outline::rrect(0.0, 0.0, 10.0, 10.0, 2.0, 4).area() > 0.0);
    }

    #[test]
    fn the_long_arms_reach_their_wheels() {
        for a in ARMS {
            // Its rack passes the arbor beside the hub and under the wheels, where the pinion it meets lies hidden.
            let far = a.pivot[0].hypot(a.pivot[1]);
            let gap = far - 0.5 * (a.outer.0[0] + a.outer.0[1]);
            assert!(
                (19.0..g::WHEEL_HUB[2]).contains(&gap),
                "{}: {gap} px off the arbor",
                a.file
            );
            // The rack that meets it has teeth there over the whole swing of its hand.
            let at = (-a.pivot[1]).atan2(-a.pivot[0]).to_degrees().rem_euclid(360.0);
            let (first, last) = (a.outer.1, a.outer.1 + a.outer.2 * (a.outer.3 - 1) as f32);
            assert!(
                first.min(last) < at && at < first.max(last),
                "{}: {at} in {first} to {last}",
                a.file
            );
            let half = 0.5 * g::ARM_SIDE;
            for p in a.upper.iter().chain(a.lower) {
                assert!(
                    (p[0] - a.pivot[0]).hypot(p[1] - a.pivot[1]) < half,
                    "{}: {p:?} leaves its frame",
                    a.file
                );
            }
        }
    }

    #[test]
    fn each_ring_is_dark_under_its_figures_and_brightest_where_none_stands() {
        let at = |steel: &[u8; 120], deg: i32| steel[(deg.rem_euclid(360) / 3) as usize];
        for k in 1..10 {
            assert!(at(&REV_STEEL, 27 * k - 135) <= 40, "under the {k}");
        }
        let foot = REV_STEEL.iter().position(|&s| s == 100).map(|i| 3 * i);
        assert!(foot.is_some_and(|deg| (142..=160).contains(&deg)), "{foot:?}");
        // The lamps leave the power ring's left dark already, so its 0, 2 and 10 need no darker steel.
        for k in 2..5 {
            assert!(at(&POWER_STEEL, 54 * k - 135) <= 40, "under the {}", 2 * k);
        }
    }

    #[test]
    fn a_flowing_line_keeps_its_points_and_its_corners() {
        let square = [[0.0, 0.0], [9.0, 0.0], [9.0, 9.0], [0.0, 9.0]];
        let line = flowing(&square, true);
        assert_eq!(line.len(), 12);
        assert!(line
            .iter()
            .all(|p| (0.0..=9.0).contains(&p[0]) && (0.0..=9.0).contains(&p[1])));
        let open = flowing(&[[0.0, 0.0], [10.0, 1.0], [20.0, 0.0]], false);
        assert_eq!((open.len(), open[3], open[6]), (7, [10.0, 1.0], [20.0, 0.0]));
    }

    #[test]
    fn the_balance_gives_bright_satin_and_polish_without_a_clip() {
        let px = |y_m: f32| {
            let v = img::srgb_encode(y_m);
            let mut im = img::Img {
                w: 1,
                h: 1,
                c: 4,
                data: vec![v, v, v, 1.0],
            };
            balance_plate(&mut im);
            img::srgb_decode(im.get(0, 0, 0))
        };
        // The body: the photo's middle grey stays, a brighter satin gains by the contrast, a highlight keeps
        // under the cap.
        let stops = 2f32.powf(PLATE_STOPS);
        let mid = px(CONTRAST_MID / PLATE_EXPOSURE * stops);
        assert!((mid - CONTRAST_MID).abs() < 0.005, "{mid}");
        assert!((px(0.8 * stops) - 0.326).abs() < 0.01, "{}", px(0.8 * stops));
        assert!(px(1.3 * stops) < 0.7);
        // Streaks: rising but soft, never over 0.75 (board v2.9 R0 fix 2), a mid streak under the tips.
        let (a, b, c) = (px(3.0 * stops), px(6.0 * stops), px(1.0));
        assert!(a < b && b < c && c < 0.75, "{a} {b} {c}");
        assert!(a > 0.6);
    }

    #[test]
    fn the_lettering_is_drawn() {
        // Ink area in square px: every word drawn, none clipped or missing its font.
        for (letters, pod, least) in [(Lettering::maker(), g::L, 250.0), (Lettering::motto(), g::RT, 90.0)] {
            let [x, y, r] = pod;
            let n = (2.0 * r) as i32;
            let ink: f32 = (0..n * n)
                .map(|i| letters.cover(x - r + (i % n) as f32, y - r + (i / n) as f32))
                .sum();
            assert!(ink > least, "{ink}");
        }
    }

    #[test]
    fn the_scene_and_sprites_are_complete() {
        let sc = plate_scene();
        assert!(sc.parts.len() > 40, "{}", sc.parts.len());
        let sp = sprites();
        // Exactly the sprites the dash loads (`art.rs`), in any order.
        let mut files: Vec<&str> = sp.iter().map(|s| s.file).collect();
        files.sort_unstable();
        assert_eq!(
            files,
            [
                "hand_power",
                "hand_rpm",
                "hand_speed",
                "hand_sub",
                "hand_torque",
                "hub_cap",
                "wheel_centre",
                "wheel_hub",
                "wheel_right"
            ]
        );
        assert!(sp.iter().all(|s| !s.parts.is_empty() && s.size > 20.0));
        // Each cover holds its cross and its four rubies' carriers with their seats, and none of the floors under the wheels.
        for (bridge, carrier) in BRIDGES.into_iter().zip(["bracket_", "right_cock_"]) {
            let names: Vec<String> = bridge_scene(&sc, bridge).parts.iter().map(|p| p.name.clone()).collect();
            assert_eq!(names.iter().filter(|n| n.starts_with(carrier)).count(), 8, "{names:?}");
            assert!(names.iter().any(|n| n.ends_with("x_frame")) && !names.iter().any(|n| n.ends_with("floor")));
        }
        // Nothing that swings is baked into the plate.
        assert!(!sc.parts.iter().any(|p| p.name.starts_with("arm_")));
    }
}
