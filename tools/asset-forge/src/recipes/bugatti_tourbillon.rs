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
//! - **Sprites (same studio, square ortho frames, pivot at the centre):** the 30-tooth wheel of the
//!   gear train (a toothed rim, crossed spokes, the dark seat of its ruby) and the right dial's
//!   18-tooth wheel, both lit evenly all round, the hands' turned hub cap and the hands (rev,
//!   speed, the three sub-dial hands, power and torque). The cluster
//!   turns them at run time, so none of them is baked into the plate. The rev instrument is the
//!   real dial's red zone, which the kit draws (board v2.9: no shift rubies).
//!
//! - **Sub-dial frost (ComfyUI, SDXL + 4x-UltraSharp):** a seamless 4096 px macro of frosted
//!   black dial paint, made neutral (luminance only, evened over 16 texture px so no blotch
//!   survives) and laid as an even fine frost on the plain black faces of the left dial's three
//!   sub-dials: each face reads its own untiled window of the master ([`FROST_WINDOWS`], inside a
//!   quadrant, clear of the corners and the seam-repaint cross; Asset check, 2026-12-16) at
//!   [`FROST_SCALE`] master px per 4K px, so its grain is 1 to 2 px and no repeat shows.
//! - **The sub-dial faces are baked constant across the keys** (Lead · Design, stage 4,
//!   2026-12-15 and 2026-12-16: the faces' pattern read in one key and vanished in another;
//!   "bake ... so its pattern is constant across keys and only a gentle sheen moves"): the
//!   rest key's faces, with the frost, go into all three keys, and the swing keys add only a
//!   sheen across each face towards their light ([`bake_sub_faces`]).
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
use std::path::{Path, PathBuf};

/// Output folder (repo-relative).
const DIR: &str = "assets/clusters/bugatti_tourbillon";
/// Cycles samples.
const SAMPLES: u32 = 256;

/// The ComfyUI sub-dial frost. The prompt names only the surface (a prompt that names a dial
/// makes SDXL draw whole gauges into the grain).
const SUB_GRAIN: Recipe = Recipe {
    name: "bugatti_tourbillon_sub_grain",
    prompt: "extreme macro photograph of frosted black anodised metal, fine uniform sandblasted \
             matte grain with tiny soft sparkle flecks, a completely flat surface filling the \
             whole frame, top-down, even soft diffuse light, seamless tileable texture, \
             physically based material scan",
    negative: "dial, gauge, instrument, clock, watch, speedometer, circle, ring, numerals, numbers, \
               letters, ticks, needle, chrome, metal rim, bezel, scratches, dust, fingerprints, \
               fabric, leather pores, carbon weave, glossy reflections, stripes, brushed lines",
    seed: 25_025,
};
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
/// Where the digital skin's ComfyUI masters go, and where Blender reads the stone.
const DIGITAL_MASTERS: &str = r"D:\FH6\dashes\bugatti_tourbillon\masters\comfyui";
/// Light groups of the digital skin: ten rev segments, the frame line, four boost, two power and
/// two torque groups. Three render at once, as the red, green and blue of one pass.
const DIGITAL_GROUPS: usize = 19;
/// Size of the sub-dial frost master.
const GRAIN_SIZE: usize = 4096;
/// One standard deviation of the neutral grain round its mid-grey mean (sRGB-encoded units).
const GRAIN_SPREAD: f32 = 0.08;
/// The window (texture px) over which the grain's mean and spread are evened out: 16 texture px
/// are 2 px at [`FROST_SCALE`], so no blotch of the SDXL macro survives (Asset check,
/// 2026-12-16: "no blotches over about 3 px").
const GRAIN_WINDOW: usize = 16;
/// Version of the grain normalisation, part of the neutral grain's file name.
const GRAIN_NORMALISE: &[u8] = b"bugatti_tourbillon neutral sub grain v2";
/// Master px per 4K px of the frost: a face (112 px) reads 896 master px.
const FROST_SCALE: f32 = 8.0;
/// The mean linear luminance of each sub-dial face (Asset check, 2026-12-16: "keep the mean at
/// about 0.03"): the three faces are the same dial on the real car, so each is brought to this
/// mean from the rest key, whatever the light did to it (the lower face rendered at 0.017).
const FACE_MEAN: f32 = 0.03;
/// The most the bake lifts a face towards [`FACE_MEAN`] (the plain faces render darker than the
/// old guilloché, about 0.006 at the rest key before the bake).
const FACE_GAIN_MAX: f32 = 4.0;
/// The speed hand's length as a share of the centre radius (board v2.8: reference 02 measured
/// with a protractor, the real tip reaches the speed scale).
const SPEED_HAND: f32 = 0.84;
/// The right dial's four wheels under its rubies (board v2.8): pitch radius and the ruby's.
const RIGHT_WHEEL_R: f32 = 0.125 * g::RT[2];
const RIGHT_JEWEL_R: f32 = 0.04 * g::RT[2];
/// Each master px of the frost is held within this many standard deviations of the neutral
/// mean before the 8:1 average.
const FROST_CLAMP: f32 = 2.0;
/// Where each sub-dial's window is centred in the master (fractions of its size): the middles of
/// three quadrants, so every window stays clear of the corners (SDXL's grid objects) and of the
/// seam-repaint cross at the half, and no two faces share a pixel.
const FROST_WINDOWS: [[f32; 2]; 3] = [[0.25, 0.25], [0.75, 0.25], [0.25, 0.75]];
/// The frost's swing in luminance per standard deviation of the neutral grain.
const FROST: f32 = 0.08;
/// The sheen a swing key adds across a sub-dial face (luminance swing at the rim, per unit of
/// the key's move).
const SHEEN: f32 = 0.18;
/// The baked face's radius (local px): inside the sub-dial ring's inner edge.
const FACE_R: f32 = g::SUB_R - 1.0;
/// The plate renders this many stops down (Blender view exposure), so the 16-bit master keeps
/// the glints above 1.0 that Standard view would clip; [`balance_plate`] scales them back.
const PLATE_STOPS: f32 = -3.0;
/// Every master renders at this scale and is levelled before it is filtered down: levelled after, a
/// hot 1 px edge kept its stairs, because one bright sample won the whole pixel.
const MASTER_SCALE: f32 = 2.0;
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
    /// pod, then the concave underside. The right half mirrors it.
    pub const HULL: [[f32; 2]; 35] = [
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
        [-490.0, 145.0],
        [-482.0, 185.0],
        [-464.0, 225.0],
        [-434.0, 260.0],
        [-393.0, 281.0],
        [-341.0, 288.0],
        [-293.0, 282.0],
        [-250.0, 270.0],
        [-215.0, 264.0],
        [-190.0, 261.0],
        [-169.0, 256.0],
        [-140.0, 243.0],
        [-115.0, 232.0],
        [-82.0, 222.0],
        [-49.0, 214.0],
        [0.0, 209.0],
    ];
    /// Photo px of reference 02 to local px (the centre dial's 205 px are 210 here).
    pub const REF: f32 = 1.0244;
    /// The left upper opening, traced at 5x on reference 02 (photo offsets; the left and the
    /// mirrored right one averaged): the edge where the casting starts to roll down.
    pub const UPPER_OUT: [[f32; 2]; 16] = [
        [-220.0, -117.0],
        [-209.0, -114.0],
        [-196.0, -105.0],
        [-198.0, -96.0],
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
        [-262.0, -95.0],
    ];
    /// The upper opening's hole, inside its milled pocket.
    pub const UPPER_IN: [[f32; 2]; 13] = [
        [-220.0, -110.0],
        [-212.0, -108.0],
        [-202.0, -100.0],
        [-212.0, -76.0],
        [-219.0, -50.0],
        [-223.0, -18.0],
        [-225.0, -11.0],
        [-235.0, -5.0],
        [-272.0, -24.0],
        [-301.0, -40.0],
        [-302.0, -47.0],
        [-298.0, -57.0],
        [-262.0, -83.0],
    ];
    /// The left lower opening's outer edge.
    pub const LOWER_OUT: [[f32; 2]; 13] = [
        [-158.0, 157.0],
        [-150.0, 160.0],
        [-124.0, 176.0],
        [-98.0, 195.0],
        [-95.0, 201.0],
        [-100.0, 208.0],
        [-132.0, 227.0],
        [-167.0, 243.0],
        [-177.0, 247.0],
        [-192.0, 239.0],
        [-196.0, 232.0],
        [-183.0, 195.0],
        [-171.0, 162.0],
    ];
    /// The lower opening's hole, retraced on both sides at 7x (2026-12-22): it runs out to the pin in
    /// the window-side corner.
    pub const LOWER_IN: [[f32; 2]; 13] = [
        [-160.0, 164.0],
        [-153.0, 167.0],
        [-144.0, 174.5],
        [-119.0, 194.0],
        [-104.5, 196.0],
        [-101.5, 200.0],
        [-104.5, 205.0],
        [-127.0, 214.5],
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
    /// The toothed rack at 1 o'clock.
    pub const RACK_1: [[f32; 2]; 27] = [
        [42.0, -137.3],
        [45.2, -135.5],
        [46.1, -132.4],
        [48.8, -128.2],
        [50.9, -121.8],
        [50.8, -120.1],
        [52.1, -116.4],
        [54.6, -112.0],
        [52.8, -109.9],
        [44.1, -111.9],
        [33.6, -115.6],
        [34.9, -118.2],
        [31.6, -121.1],
        [31.4, -122.8],
        [33.2, -123.2],
        [35.8, -121.6],
        [37.5, -122.5],
        [37.2, -124.0],
        [34.2, -126.4],
        [34.1, -127.8],
        [36.1, -128.2],
        [38.8, -126.4],
        [40.3, -127.2],
        [40.2, -128.7],
        [37.2, -131.2],
        [37.1, -132.3],
        [40.0, -137.1],
    ];
    /// The long lever that leaves it for the tab.
    pub const LEVER_1: [[f32; 2]; 12] = [
        [46.6, -135.2],
        [50.9, -133.8],
        [50.9, -127.4],
        [62.4, -113.8],
        [69.4, -108.4],
        [82.5, -101.8],
        [81.2, -100.2],
        [78.4, -101.0],
        [64.4, -108.2],
        [60.8, -111.6],
        [50.6, -122.2],
        [47.0, -128.0],
    ];
    /// The short lever under it.
    pub const FORK_1: [[f32; 2]; 12] = [
        [52.1, -113.0],
        [54.9, -112.0],
        [58.2, -109.1],
        [59.9, -109.0],
        [61.0, -110.4],
        [63.6, -108.6],
        [63.2, -106.0],
        [67.5, -101.8],
        [67.9, -100.4],
        [67.1, -100.0],
        [59.6, -104.5],
        [52.6, -109.7],
    ];
    /// The broad lever past the tab at 2 o'clock.
    pub const LEVER_2: [[f32; 2]; 7] = [
        [97.0, -81.5],
        [101.5, -86.0],
        [112.6, -76.2],
        [122.0, -70.2],
        [124.8, -65.4],
        [122.5, -65.0],
        [110.6, -71.2],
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
    /// The curved lever at half past two.
    pub const LEVER_3: [[f32; 2]; 9] = [
        [137.0, -37.4],
        [133.2, -37.1],
        [129.0, -34.9],
        [118.8, -27.1],
        [115.6, -23.9],
        [116.2, -19.0],
        [118.6, -19.8],
        [125.4, -27.1],
        [137.0, -34.8],
    ];
    /// The forked lever under it.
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
    /// The bar just past nine.
    pub const BAR_9: [[f32; 2]; 8] = [
        [-136.5, -44.0],
        [-130.6, -42.2],
        [-118.4, -37.3],
        [-112.4, -36.4],
        [-113.0, -33.2],
        [-120.0, -36.0],
        [-131.6, -40.4],
        [-136.6, -41.2],
    ];
    /// The two crossing levers in the cross's left window.
    pub const LEVER_L: [[f32; 2]; 23] = [
        [-79.5, -38.2],
        [-71.5, -33.1],
        [-61.4, -29.0],
        [-51.6, -26.4],
        [-42.6, -25.6],
        [-38.5, -23.5],
        [-48.9, -23.9],
        [-49.8, -22.8],
        [-49.4, -21.0],
        [-37.5, -16.5],
        [-29.0, -9.6],
        [-31.8, -9.3],
        [-36.8, -13.7],
        [-46.4, -17.8],
        [-56.9, -19.2],
        [-67.0, -18.2],
        [-66.4, -20.6],
        [-53.4, -21.2],
        [-52.2, -23.5],
        [-54.6, -25.6],
        [-61.6, -27.2],
        [-71.2, -31.2],
        [-79.5, -36.0],
    ];
    /// The toothed rack in the cross's right window.
    pub const RACK_R: [[f32; 2]; 21] = [
        [73.6, -44.4],
        [69.8, -42.0],
        [69.0, -40.2],
        [66.4, -39.8],
        [65.0, -38.8],
        [65.1, -37.2],
        [69.4, -37.1],
        [70.4, -35.9],
        [69.7, -34.8],
        [66.6, -33.6],
        [66.0, -32.0],
        [67.2, -31.1],
        [70.2, -31.8],
        [71.6, -30.8],
        [71.1, -29.5],
        [67.9, -28.0],
        [67.3, -26.5],
        [68.0, -25.8],
        [70.2, -26.0],
        [75.4, -28.6],
        [75.9, -32.4],
    ];
    /// The forked lever in the cross's right window.
    pub const LEVER_R: [[f32; 2]; 21] = [
        [24.0, -11.5],
        [28.4, -14.2],
        [29.5, -14.0],
        [31.6, -7.6],
        [37.6, -3.0],
        [42.2, 1.8],
        [51.9, 6.9],
        [63.8, 9.8],
        [68.5, 13.2],
        [67.6, 15.0],
        [52.1, 13.1],
        [31.2, 13.6],
        [27.0, 10.0],
        [31.4, 11.8],
        [35.1, 11.2],
        [48.2, 10.7],
        [49.4, 9.0],
        [41.2, 3.8],
        [36.4, -0.2],
        [30.6, -3.6],
        [24.5, -7.0],
    ];
    /// Sub-dial radius and centres (left dial).
    pub const SUB_R: f32 = 57.0;
    /// See [`SUB_R`].
    pub const SUBS: [[f32; 2]; 3] = [[-414.5, 30.2], [-289.6, 27.1], [-347.0, 135.7]];
    /// Gear-train wheel radius (reference 02: 0.124 R) and teeth; its centres sit at 0.283, 0.337 and 0.263 R, 0°, 90° and 180°.
    pub const WHEEL: [f32; 2] = [26.0, 30.0];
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

/// A slim rack whose back runs `from` to `to` (photo offsets), its `teeth` pointing down.
fn straight_rack(from: [f32; 2], to: [f32; 2], teeth: usize) -> Vec<[f32; 2]> {
    let (dx, dy) = (to[0] - from[0], to[1] - from[1]);
    let l = dx.hypot(dy).max(1.0);
    let (u, n) = ([dx / l, dy / l], [-dy / l, dx / l]);
    let at = |s: f32, d: f32| [from[0] + u[0] * s + n[0] * d, from[1] + u[1] * s + n[1] * d];
    let pitch = l / teeth as f32;
    let mut pts = vec![at(0.0, 0.0), at(l, 0.0)];
    for k in (0..teeth).rev() {
        let s = pitch * k as f32;
        pts.extend([
            at(s + pitch * 0.92, 2.6),
            at(s + pitch * 0.74, 6.4),
            at(s + pitch * 0.40, 6.4),
            at(s + pitch * 0.22, 2.6),
        ]);
    }
    pts
}

/// A screwed tab at 12 o'clock: straight sides `w` px either way from `r0` out to `r1`, where it
/// flares into the tick ring with fillets of `q` px, as the open ring's rounded corners show.
fn tab(cx: f32, cy: f32, w: f32, r0: f32, r1: f32, q: f32) -> Outline {
    let mut right = vec![[w - 1.6, -r0], [w, -r0 - 1.6]];
    for k in 0..=6 {
        let (s, c) = (k as f32 * std::f32::consts::FRAC_PI_2 / 6.0).sin_cos();
        right.push([w + q - q * c, -(r1 - q) - q * s]);
    }
    let left: Vec<[f32; 2]> = right.iter().rev().map(|p| [-p[0], p[1]]).collect();
    outline(right.into_iter().chain(left).map(|p| [cx + p[0], cy + p[1]]).collect())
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

/// The left carrier's curved openings as one distance (positive inside): between the pod's outer
/// band and the three sub-dials (reference 02).
fn carrier_window(x: f32, y: f32) -> f32 {
    let [lx, ly, lr] = g::L;
    let rr = (x - lx).hypot(y - ly);
    let subs = g::SUBS
        .iter()
        .map(|q| (x - q[0]).hypot(y - q[1]) - g::SUB_R - 10.0)
        .fold(f32::MAX, f32::min);
    smin(smin(0.80 * lr - rr, subs, 4.0), rr - 0.36 * lr, 3.0)
}

/// The left carrier's raised plates as one distance (positive inside; reference 02 at 7x): out to
/// 0.93 of the pod, and up to 4 px from each sub-dial, with rounded ends.
fn carrier_plate(x: f32, y: f32) -> f32 {
    let [lx, ly, lr] = g::L;
    let subs = g::SUBS
        .iter()
        .map(|q| (x - q[0]).hypot(y - q[1]) - g::SUB_R - 4.0)
        .fold(f32::MAX, f32::min);
    smin(0.93 * lr - (x - lx).hypot(y - ly), subs, 6.0)
}

/// The four rounded windows between the arms of an X of half-width `arm` inside radius `r`
/// (positive inside a window), centred on the origin.
fn x_windows(x: f32, y: f32, r: f32, arm: f32, fillet: f32) -> f32 {
    let bar = (x - y).abs().min((x + y).abs()) * core::f32::consts::FRAC_1_SQRT_2;
    smin(r - x.hypot(y), bar - arm, fillet)
}

/// A pierced disc: radius `outer`, four rounded windows to `r`, its edges rounded over `edge` px.
fn x_frame(outer: f32, r: f32, arm: f32, fillet: f32, h: f32, edge: f32) -> Mesh {
    cast(
        [-outer - 2.0, -outer - 2.0, outer + 2.0, outer + 2.0],
        1.0,
        0.0,
        |x, y| (outer - x.hypot(y)).min(-x_windows(x, y, r, arm, fillet)),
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

/// The V bracket that carries a ruby over its wheel (reference 02): two legs from the rim to a
/// boss at `at` from the centre, pointing to `deg`.
fn jewel_bracket(at: f32, deg: f32) -> Mesh {
    let r = g::C[2];
    let leg = |x: f32, y: f32, sx: f32| {
        let (ax, ay, bx, by) = (sx * 0.17 * r, -0.445 * r, sx * 0.035 * r, -at);
        let (ex, ey) = (bx - ax, by - ay);
        let t = (((x - ax) * ex + (y - ay) * ey) / (ex * ex + ey * ey)).clamp(0.0, 1.0);
        0.030 * r - (x - ax - ex * t).hypot(y - ay - ey * t)
    };
    let mut m = cast(
        [-0.24 * r, -0.49 * r, 0.24 * r, -at + 0.1 * r],
        0.8,
        0.0,
        |x, y| {
            let legs = -smin(-leg(x, y, 1.0), -leg(x, y, -1.0), 3.0);
            let body = -smin(-legs, x.hypot(y + at) - 0.070 * r, 4.0);
            body.min(0.45 * r - x.hypot(y))
        },
        |_, _, d| 2.5 + round_over(d, 2.2),
        |_, _, d| u8::from(d < 1.0),
    );
    let (sn, cs) = deg.to_radians().sin_cos();
    for v in &mut m.verts {
        *v = [v[0] * cs - v[1] * sn, v[0] * sn + v[1] * cs, v[2]];
    }
    m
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

/// Width of the bright rail outside the groove (px), bevelled at [`CHAMFER`].
const RAIL: f32 = 2.6;

/// Px by which the traced outline ([`hull`]) is let out: the photo's edge runs that much outside it.
const LET_OUT: f32 = 1.0;

/// The gap between the main dial's radius and the casting's hole (px).
const DIAL_GAP: f32 = 0.8;

/// The arch's inner edge, px across from its bright line and the slope there in degrees (positive falls
/// towards the main dial): a soft dip, a polished bevel, a short dark wall and the lower web's fillet.
const ARCH: [(f32, f32); 11] = [
    (-5.0, 0.0),
    (-3.6, 5.0),
    (-2.4, 6.0),
    (-1.2, 14.0),
    (0.8, 17.0),
    (1.3, 60.0),
    (2.9, 60.0),
    (3.4, 0.0),
    (3.6, -12.0),
    (5.0, -6.0),
    (8.0, 0.0),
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

/// The arch over the main dial is a raised band; the casting steps down from it to the webs beside the
/// dial. How much of the step stands at a point (0 to 1), and the way across it: px from its bright line,
/// positive towards the dial. Traced on reference 02: the line runs straight over the openings and bends
/// into the dial's rim between 40 and 20 degrees from 12 o'clock.
fn arch_step(x: f32, y: f32) -> (f32, f32) {
    let (dx, dy) = ((x - g::C[0]).abs(), g::C[1] - y);
    let (s, k) = 28.9_f32.to_radians().sin_cos();
    let rim = 214.4 - dx.hypot(dy);
    let line = 219.7 - dx * s - dy * k;
    let on = ease(-10.0, 4.0, 222.0 - dx) * (1.0 - ease(-170.0, -70.0, y));
    (on, rim + (line - rim) * ease(20.0, 40.0, dx.atan2(dy).to_degrees()))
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
    cone.min(0.52 * w)
}

/// A pod's rolled rim over the face (px), `p` px from its hole, where the casting is `w` px wide: a
/// polished cone rises from the dial to a rounded crest, then an even flank runs out into the face.
fn pod_rim(p: f32, cone: f32, w: f32) -> f32 {
    let cone = cone_width(cone, w).max(1e-3);
    let fit = (w / 21.0).min(1.0);
    let crest = 4.5 * fit;
    let rise = if p < cone {
        crest - 11.0 * fit * (1.0 - p / cone).max(0.0).powf(1.12)
    } else {
        crest * even_ramp((p - cone) / (FLANK * fit).max(1e-3))
    };
    rise - 0.55 * fit * (1.0 - (p - cone).abs() / 1.6).max(0.0).powi(2)
}

/// An opening's milled edge under the face (px), `t` of the way across a band `w` px wide: a
/// polished chamfer, a dark step, a rounded inner land that catches the light, and the hole.
fn milled_edge(t: f32, w: f32) -> f32 {
    let chamfer = 0.42 * w * CHAMFER.to_radians().tan() * (t / 0.42).clamp(0.0, 1.0).powf(1.15);
    let land = 1.7 * (1.0 - ((t - 0.77) / 0.22).powi(2)).max(0.0).sqrt();
    land - chamfer - 5.0 * ease(0.42, 0.55, t) - 3.0 * ease(0.955, 1.0, t)
}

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

/// The steel bead round the window (px wide, reference 02).
const WINDOW_BEAD: f32 = 4.8;

/// The screws in the left carrier's plates (photo px of reference 02 from the pod's centre).
const LEFT_SCREWS: [[f32; 2]; 6] = [
    [-66.0, -102.0],
    [56.0, -104.0],
    [-122.0, 4.0],
    [120.0, -2.0],
    [-56.0, 106.0],
    [64.0, 102.0],
];

/// The box round the window: x from, y from, x to, y to.
fn window_bounds() -> (f32, f32, f32, f32) {
    let [cx, cy, r] = g::C;
    (cx - 0.58 * r, cy + 0.52 * r, cx + 0.58 * r, cy + 0.86 * r)
}

/// The window (px to its edge, positive inside; reference 02): a flat top that the rev ring overlaps,
/// sides in line with the lower tabs, a bottom arc concentric with the dial, and rounded corners.
fn window_field(x: f32, y: f32) -> f32 {
    let [cx, cy, r] = g::C;
    let (x, y) = ((x - cx).abs(), y - cy);
    let (from, to) = ([0.434 * r, 0.52 * r], [0.56 * r, 0.67 * r]);
    let (ex, ey) = (to[0] - from[0], to[1] - from[1]);
    let side = ((y - from[1]) * ex - (x - from[0]) * ey) / ex.hypot(ey);
    smin(smin(0.86 * r - x.hypot(y), side, 9.0), y - from[1], 3.0)
}

/// A toothed rim (a watch wheel's teeth on an annulus from `r_in` to the root `r_root`, teeth up to
/// `r_tip`), `thick` px tall, centred on the origin. Slot 0.
fn toothed_rim(r_in: f32, r_root: f32, r_tip: f32, teeth: usize, thick: f32) -> Mesh {
    let h = 360.0 / teeth as f32;
    // Per tooth: root, root, flank, tip, tip, flank (fractions of the pitch angle and radius).
    let prof: [(f32, f32); 6] = [
        (-0.5, 0.0),
        (-0.32, 0.0),
        (-0.2, 0.75),
        (-0.1, 1.0),
        (0.1, 1.0),
        (0.2, 0.75),
    ];
    let mut outer = Vec::new();
    for i in 0..teeth {
        for &(fa, fr) in &prof {
            let a = (i as f32 + fa) * h;
            outer.push(polar(0.0, 0.0, r_root + (r_tip - r_root) * fr, a));
        }
        outer.push(polar(0.0, 0.0, r_root, (i as f32 + 0.32) * h));
    }
    let n = outer.len();
    let inner: Vec<[f32; 2]> = (0..n)
        .map(|k| {
            let p = outer[k];
            let a = p[0].atan2(-p[1]).to_degrees();
            polar(0.0, 0.0, r_in, a)
        })
        .collect();
    // Vertices: outer top, inner top, outer bottom, inner bottom.
    let mut verts = Vec::with_capacity(4 * n);
    for (ring, z) in [(&outer, thick), (&inner, thick), (&outer, 0.0), (&inner, 0.0)] {
        verts.extend(ring.iter().map(|p| [p[0], p[1], z]));
    }
    let (ot, it, ob, ib) = (0, n as u32, 2 * n as u32, 3 * n as u32);
    let mut faces = Vec::with_capacity(4 * n);
    for k in 0..n as u32 {
        let k1 = (k + 1) % n as u32;
        faces.push(vec![ot + k, ot + k1, it + k1, it + k]);
        faces.push(vec![ob + k, ib + k, ib + k1, ob + k1]);
        faces.push(vec![ob + k, ob + k1, ot + k1, ot + k]);
        faces.push(vec![ib + k, it + k, it + k1, ib + k1]);
    }
    let mats = vec![0u8; faces.len()];
    Mesh {
        verts,
        faces,
        mats,
        smooth: false,
    }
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
    /// The cone inside a pod's rim: the bezel's metal polished, so it mirrors the dark cabin.
    pub fn cone() -> Mat {
        match super::skin().as_str() {
            "" | "aluminium" => mat::polished([0.36, 0.367, 0.38]).rough(0.30).named("cone_polished"),
            _ => bezel(),
        }
    }
    /// The inner bevels of the housing's and the carrier's openings: the same metal, machined and
    /// in shade.
    pub fn bevel() -> Mat {
        let shade = if super::skin() == "white_ceramic" {
            [0.62, 0.43, 0.19]
        } else {
            [0.16, 0.165, 0.18]
        };
        mat::brushed(shade).rough(0.34).named("bevel_steel")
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
            .rough(0.35)
            .set("grain", 0.8)
            .set("across", true)
            .named("bridge_steel")
    }
    /// The bright rev ring and the fine lips: turned steel (reference 02), whose
    /// grooves throw one bright sweep towards the light and one away from it.
    pub fn rev_ring() -> Mat {
        mat::spun(tone([0.216, 0.22, 0.23]))
            .rough(0.2)
            .set("across", true)
            .named("rev_ring")
    }
    /// The power dial's inner ring: the same turned steel, softer, so its sweep never drowns the "8".
    pub fn power_ring() -> Mat {
        mat::spun(tone([0.31, 0.316, 0.33]))
            .rough(0.34)
            .set("across", true)
            .named("power_ring")
    }
    /// The fine bright line round the main dial: the rev ring's steel, a shade darker.
    pub fn dial_lip() -> Mat {
        mat::spun(tone([0.35, 0.356, 0.37]))
            .rough(0.2)
            .set("across", true)
            .named("dial_lip")
    }
    /// The plain polished-satin lips: round the cross and the bead round the window.
    pub fn lip() -> Mat {
        mat::polished(tone([0.60, 0.61, 0.63])).rough(0.26).named("lip_satin")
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
            _ => [0.135, 0.137, 0.147],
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
    /// The skeleton deep in the open gap, in two depths: the farther a wheel lies, the less light
    /// reaches it, so the layers part (blind read of 2026-12-16: the movement read flat and busy).
    pub fn skeleton(deep: bool) -> Mat {
        if deep {
            mat::polished(tone([0.22, 0.225, 0.24]))
                .rough(0.36)
                .named("skeleton_deep")
        } else {
            mat::polished(tone([0.46, 0.468, 0.49])).rough(0.32).named("skeleton")
        }
    }
    /// The racks and levers that face the driver: bright satin steel, as the cock beside them.
    pub fn rack_steel() -> Mat {
        mat::polished(tone([0.46, 0.468, 0.485]))
            .rough(0.27)
            .named("rack_steel")
    }
    /// The movement's floor, far down and nearly black.
    pub fn floor() -> Mat {
        mat::emissive([0.0, 0.0, 0.0], 0.0).named("movement_floor")
    }
    /// The hub's polished turned centre (reference 04).
    pub fn hub_turned() -> Mat {
        mat::spun(tone(metal::STEEL))
            .rough(0.2)
            .set("across", true)
            .named("hub_turned")
    }
    /// Dark brushed titanium (board v2.9a: #5A6067 to #1E2124 across the arm, so the power and
    /// torque hands never merge with it; reference 02 shows a dark X on the right dial).
    pub fn titanium() -> Mat {
        mat::machined_alu()
            .color(tone([0.17, 0.20, 0.225]))
            .rough(0.36)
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
        mat::spun(tone([0.30, 0.312, 0.335])).rough(0.27).named("train_steel")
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
    // Reference 02: the casting runs on under the main dial as one slim strip ([`STRIP`] px), so
    // its edge is the traced hull filleted with a circle just outside the dial.
    let edge = |x: f32, y: f32| {
        let band = g::C[2] + 2.0 + STRIP - (x - g::C[0]).hypot(y - g::C[1]);
        -smin(-inner_distance(&shell, x, y) - LET_OUT, -band, 10.0)
    };
    let main = |x: f32, y: f32| (x - g::C[0]).hypot(y - g::C[1]) - g::C[2] - DIAL_GAP;
    let outside = |o: &[Outline], x: f32, y: f32| o.iter().map(|h| -inner_distance(h, x, y)).fold(f32::MAX, f32::min);
    // How far the groove behind the rail is cut: it dies out before the pods, the main dial and the
    // top of the arch.
    let clear = |x: f32, y: f32, p: f32, c: f32| {
        let arch = if y < -150.0 { ease(118.0, 138.0, x.abs()) } else { 1.0 };
        ease(10.0, 70.0, p) * ease(2.0, 9.0, c) * arch
    };
    let body = |x: f32, y: f32| {
        let (p, cone) = pod_at(x, y);
        let (e, c, p) = (edge(x, y).max(0.0), main(x, y).max(0.0), p.max(0.0));
        // The outer edge is one polished bevel, which carries the bright line round the casting; behind it
        // the groove, then the face's own soft shoulder.
        let bevel = (RAIL - e).max(0.0) * CHAMFER.to_radians().tan() + 0.6 * (1.0 - e / 0.8).max(0.0).powi(2);
        let cut = clear(x, y, p, c);
        let groove = 5.0 * cut * ease(1.9, 0.85, (e - GROOVE).abs());
        let shoulder = if e > GROOVE {
            0.6 * cut * (1.0 - (e - 5.2).max(0.0) / 2.4).max(0.0).powi(2)
        } else {
            0.0
        };
        let (on, q) = arch_step(x, y);
        let drop = on * fall(q, &ARCH) + fall(ROLL_FROM - c, &ROLL);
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
        [
            bx0 - 3.0,
            by0 - 3.0,
            bx1 + 3.0,
            by1.max(g::C[1] + g::C[2] + STRIP + 2.0) + 3.0,
        ],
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
            } else if (e - GROOVE).abs() < 0.93 && clear(x, y, p, c) > 0.6 {
                2
            } else {
                match arch_step(x, y) {
                    (on, q) if on > 0.5 && (-1.7..1.0).contains(&q) => 1,
                    (on, q) if on > 0.5 && (1.35..2.95).contains(&q) => 2,
                    _ => 0,
                }
            }
        },
    );
    sc.add(Part::mesh(
        "housing",
        [0.0, 0.0],
        0.0,
        housing,
        vec![m::housing(), m::anglage(), m::wall(), m::bezel(), m::cone()],
    ));
    // Each opening's edge is milled ([`milled_edge`]). The band is uneven, about 10 px on the outer
    // side and 4 to 5 px beside the dial, so the profile runs on the share of the way from the outer
    // edge (0) to the hole (1). It is a mesh of its own on a finer grid: at the housing's step these
    // edges came out beaded.
    for (k, (pocket, hole)) in holes.iter().zip(&voids).enumerate() {
        // The share of the way across the band, and the band's width.
        let across = |x: f32, y: f32| {
            let into = inner_distance(pocket, x, y).max(0.0);
            let w = (into - inner_distance(hole, x, y).min(0.0)).max(1e-3);
            (into / w, w)
        };
        let (x0, y0, x1, y1) = pocket.bounds();
        let milled = cast(
            [x0 - 2.0, y0 - 2.0, x1 + 2.0, y1 + 2.0],
            0.35,
            -10.0,
            // Half a pixel under the housing, so no gap can open between the two.
            |x, y| (inner_distance(pocket, x, y) + 0.5).min(-inner_distance(hole, x, y)),
            |x, y, _| {
                let (t, w) = across(x, y);
                body(x, y) - 0.02 + milled_edge(t, w)
            },
            |x, y, _| if (0.43..0.555).contains(&across(x, y).0) { 2 } else { 1 },
        );
        sc.add(Part::mesh(
            &format!("opening_{k}"),
            [0.0, 0.0],
            0.0,
            milled,
            vec![m::bezel(), m::anglage(), m::wall(), m::bevel()],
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
        for (text, deg, size, up) in [
            // Reference 02: the number is 8 px tall and stands mid-plate. The two words keep 9 px
            // so that they read.
            ("1/250", 0.0_f32, 11.0, true),
            ("CRAFTED", 236.0, 12.5, false),
            ("BY TJX", 124.0, 12.5, false),
        ] {
            let r = if up { 117.2 } else { 126.0 };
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
    // the levers that move them. The near ones are bright machined steel, the far ones lie deeper.
    let near: [(&str, &[[f32; 2]], f32); 11] = [
        ("rack_11", &g::RACK_11, 2.6),
        ("rack_1", &g::RACK_1, 2.6),
        ("lever_1", &g::LEVER_1, 3.4),
        ("fork_1", &g::FORK_1, 2.2),
        ("lever_2", &g::LEVER_2, 2.6),
        ("rack_2", &g::RACK_2, 2.2),
        ("lever_3", &g::LEVER_3, 2.8),
        ("lever_3b", &g::LEVER_3B, 2.2),
        ("bar_3", &g::BAR_3, 2.2),
        ("rack_r", &g::RACK_R, 2.2),
        ("blade_11", &g::BLADE_11, 5.4),
    ];
    for (name, points, z) in near {
        sc.add(Part::extrude(name, traced(points), z, 2.4, 1.1, m::rack_steel()));
    }
    let far: [(&str, &[[f32; 2]]); 4] = [
        ("clip_11", &g::CLIP_11),
        ("bar_9", &g::BAR_9),
        ("lever_l", &g::LEVER_L),
        ("lever_r", &g::LEVER_R),
    ];
    for (name, points) in far {
        sc.add(Part::extrude(name, traced(points), 1.0, 2.0, 0.9, m::skeleton(false)));
    }
    // Two racks low on the left, almost in the dark.
    for (name, from, to, teeth) in [
        ("rack_8", [-137.0_f32, 28.0_f32], [-116.5_f32, 21.6_f32], 5),
        ("rack_7", [-112.0, 71.0], [-91.0, 77.5], 4),
    ] {
        sc.add(Part::extrude(
            name,
            traced(&straight_rack(from, to, teeth)),
            1.0,
            2.0,
            0.4,
            m::skeleton(true),
        ));
    }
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
        x_frame(0.468 * r, 0.428 * r, 0.054 * r, 9.0, 3.0, 2.4),
        vec![m::bridge_steel(), m::anglage(), m::wall()],
    ));
    for a in [45.0_f32, 135.0, 225.0, 315.0] {
        // A screwed tab lies over the rev ring, from the rim's bezel out to the tick ring.
        let tab = tab(cx, cy, r * 0.0585, r * 0.4875, r * 0.7125, 6.0);
        sc.add(Part::extrude(
            &format!("x_tab_{a:.0}"),
            rotated(tab, a, [cx, cy]),
            16.0,
            5.0,
            1.4,
            m::tab_steel(),
        ));
        // The fold where the tab steps up onto the rev ring.
        sc.add(Part::extrude(
            &format!("x_tab_fold_{a:.0}"),
            rotated(
                Outline::rrect(cx, cy - r * 0.578, r * 0.117 - 3.0, 1.0, 0.0, 1),
                a,
                [cx, cy],
            ),
            20.9,
            0.2,
            0.0,
            m::bevel(),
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
        tube_ring(r * 0.428, r * 0.470, 8.0),
        vec![m::lip()],
    ));
    sc.add(Part::extrude(
        "hub_plate",
        Outline::rrect(cx, cy, 32.0, 32.0, 15.0, 8),
        10.0,
        4.0,
        1.0,
        m::bridge_steel(),
    ));
    sc.add(Part::dome(
        "hub",
        [cx, cy],
        14.0,
        15.0,
        2.5,
        1.0,
        [m::hub_turned(), m::anglage()],
    ));
    // The window stands under the rev ring, whose lower edge overlaps its flat top. Reference 02: a
    // steel plate fills the space between the ring, the lower tabs and the window, and a half-round
    // steel bead follows the window's sides, its rounded corners and its bottom.
    let sector: Vec<[f32; 2]> = (0..=24)
        .map(|k| polar(cx, cy, r * 0.76, 137.0 + 86.0 * k as f32 / 24.0))
        .chain((0..=24).map(|k| polar(cx, cy, r * 0.55, 223.0 - 86.0 * k as f32 / 24.0)))
        .collect();
    sc.add(Part::extrude(
        "window_plate",
        outline(sector),
        5.0,
        5.0,
        0.0,
        m::panel(),
    ));
    let (wx0, wy0, wx1, wy1) = window_bounds();
    let bounds = [wx0 - 7.0, wy0 - 1.0, wx1 + 7.0, wy1 + 7.0];
    sc.add(Part::mesh(
        "window",
        [0.0, 0.0],
        0.0,
        cast(bounds, 0.6, 5.0, window_field, |_, _, _| 15.6, |_, _, _| 0),
        vec![m::recess()],
    ));
    sc.add(Part::mesh(
        "window_bead",
        [0.0, 0.0],
        0.0,
        cast(
            bounds,
            0.4,
            5.0,
            |x, y| (WINDOW_BEAD * 0.5 - (window_field(x, y) + 0.8 + WINDOW_BEAD * 0.5).abs()).min(y - wy0 - 3.0),
            |_, _, d| {
                12.0 + 4.4
                    * (1.0 - (1.0 - (d / (WINDOW_BEAD * 0.5)).min(1.0)).powi(2))
                        .max(0.0)
                        .sqrt()
            },
            |_, _, _| 0,
        ),
        vec![m::lip()],
    ));

    // Left pod: a screwed grey carrier with three curved openings, the sub-dials sunk in it.
    let [lx, ly, lr] = g::L;
    sc.add(Part::face("left_floor", [lx, ly], 0.0, lr, m::floor()));
    let maker = Lettering::maker();
    let carrier = cast(
        [lx - lr, ly - lr, lx + lr, ly + lr],
        0.4,
        0.0,
        |x, y| {
            let subs = g::SUBS
                .iter()
                .map(|q| (x - q[0]).hypot(y - q[1]) - g::SUB_R - 1.5)
                .fold(f32::MAX, f32::min);
            (lr - 1.5 - (x - lx).hypot(y - ly))
                .min(subs)
                .min(6.0 - carrier_window(x, y))
        },
        |x, y, d| {
            let w = carrier_window(x, y);
            // Three raised plates, each round its window from one sub-dial to the next, with the
            // screws and the engraving on them; a fine groove outlines each.
            let q = carrier_plate(x, y);
            let pad = 3.0 * ease(0.0, 1.8, q) - 1.6 * (1.0 - ((q + 0.8) / 1.4).abs()).max(0.0);
            9.0 + round_over(d, 2.5) + pad - 9.0 * ease(0.0, 6.0, w) - 2.4 * maker.cover(x, y)
        },
        |x, y, d| {
            if carrier_window(x, y) > 0.8 {
                3
            } else if maker.cover(x, y) > 0.55 {
                4
            } else {
                u8::from(d < 1.2)
            }
        },
    );
    sc.add(Part::mesh(
        "left_carrier",
        [0.0, 0.0],
        0.0,
        carrier,
        vec![m::carrier(), m::anglage(), m::wall(), m::bevel(), m::engraved()],
    ));
    // The thin polished ring between the carrier and the rim's cone.
    ring(&mut sc, "left_lip", [lx, ly], 10.0, lr - 4.6, lr - 1.8, 7.4, m::lip());
    for (i, q) in LEFT_SCREWS.iter().enumerate() {
        let at = [lx + q[0] * g::REF, ly + q[1] * g::REF];
        screw(
            &mut sc,
            &format!("left_screw{i}"),
            at,
            14.4,
            4.6,
            35.0 + 50.0 * i as f32,
        );
    }
    for (i, q) in g::SUBS.iter().enumerate() {
        sc.add(Part::face(
            &format!("sub{i}_face"),
            *q,
            4.0,
            g::SUB_R,
            // Plain frosted black paint (a dielectric, no spun grain), as the real faces.
            mat::matte([0.03, 0.031, 0.035]).rough(0.6).named("sub_face"),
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
            11.0,
            rr * 0.48,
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
        x_frame(0.49 * rr, 0.43 * rr, 0.075 * rr, 7.0, 4.0, 2.0),
        vec![m::titanium(), m::anglage(), m::wall()],
    ));
    sc.add(Part::mesh(
        "right_bezel",
        [rx, ry],
        13.0,
        tube_ring(rr * 0.452, rr * 0.492, 5.0),
        vec![m::rev_ring()],
    ));
    for a in [45.0_f32, 135.0, 225.0, 315.0] {
        let tab = Outline::rrect(rx, ry - rr * 0.67, rr * 0.13, rr * 0.26, 2.0, 3);
        sc.add(Part::extrude(
            &format!("right_tab_{a:.0}"),
            rotated(tab, a, [rx, ry]),
            12.0,
            5.0,
            1.0,
            m::tab_steel(),
        ));
        screw(
            &mut sc,
            &format!("right_screw_{a:.0}"),
            polar(rx, ry, rr * 0.72, a),
            17.0,
            3.8,
            a,
        );
    }
    for (i, a) in [0.0_f32, 90.0, 180.0, 270.0].iter().enumerate() {
        bearing(
            &mut sc,
            &format!("right_jewel{i}"),
            polar(rx, ry, rr * 0.28, *a),
            5.0,
            RIGHT_JEWEL_R,
        );
    }
    sc.add(Part::dome(
        "right_hub",
        [rx, ry],
        10.0,
        9.0,
        2.5,
        1.0,
        [mat::polished(metal::STEEL).named("hub_cap"), m::anglage()],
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

/// A hand: a faceted blade from `-tail` to `len` px, `w` px wide, with an optional coloured tip
/// from `tip_from` px (slot 0 facets, 1 lume, 2 underside).
fn hand(name: &str, len: f32, tail: f32, w: f32, body: Mat, tip: Option<(f32, Mat)>, lume: bool) -> Vec<Part> {
    let ridge = (w * 0.3).max(0.8);
    let lume_w = if lume { w * 0.5 } else { 0.0 };
    let mut v = vec![Part::mesh(
        name,
        [0.0, 0.0],
        2.0,
        geom::blade(-tail, len, w * 0.5, 0.18, ridge, lume_w),
        vec![
            body.clone(),
            mat::lume([0.95, 0.90, 0.78], 0.0).named("lume"),
            m::wall(),
        ],
    )];
    if let Some((from, tip_mat)) = tip {
        v.push(Part::mesh(
            &format!("{name}_tip"),
            [0.0, 0.0],
            2.0 + ridge * 0.6,
            geom::blade(from, len - 1.0, w * 0.36, 0.1, ridge * 0.5, 0.0),
            vec![tip_mat, mat::lume([0.95, 0.90, 0.78], 0.0).named("lume"), m::wall()],
        ));
    }
    v.push(Part::dome(
        &format!("{name}_cap"),
        [0.0, 0.0],
        2.0 + ridge,
        (w * 0.9).max(3.0),
        1.5,
        0.6,
        [m::anglage(), m::anglage()],
    ));
    v
}

/// A centre hand as the real ones (reference 09): a thin steel frame with a white inlay, an arrow
/// counterweight and a turned cap. `span` is the hand's tip and the start of its blade, `white` the
/// start of the inlay (the rev hand is open steel up to it), `w` the blade's width, `hub` the half
/// width of its stem, `bar` a steel cross bar over the inlay (0 for none).
fn baton_hand(name: &str, span: [f32; 2], white: f32, tail: f32, w: f32, hub: f32, bar: f32) -> Vec<Part> {
    let [len, from] = span;
    let blade = |h: f32, a: f32, tip: f32| {
        outline(vec![
            [-h, -a],
            [-h * 0.86, -tip + w],
            [0.0, -tip],
            [h * 0.86, -tip + w],
            [h, -a],
        ])
    };
    let stem = outline(vec![
        [-hub, 0.0],
        [-hub * 0.88, -from - 4.0],
        [hub * 0.88, -from - 4.0],
        [hub, 0.0],
    ]);
    let (shaft, head) = (hub * 0.76, hub * 1.76);
    let arrow = outline(vec![
        [-shaft, 0.0],
        [shaft, 0.0],
        [shaft, tail - 12.0],
        [head, tail - 12.0],
        [0.0, tail],
        [-head, tail - 12.0],
        [-shaft, tail - 12.0],
    ]);
    let h = w * 0.5;
    let mut v = vec![
        Part::extrude(&format!("{name}_arrow"), arrow, 2.0, 2.4, 1.0, m::hand_steel()),
        Part::extrude(&format!("{name}_stem"), stem, 2.0, 2.4, 1.4, m::hand_steel()),
        Part::extrude(name, blade(h, from, len), 2.4, 3.4, 1.0, m::hand_steel()),
        Part::extrude(
            &format!("{name}_inlay"),
            blade(h - 1.3, white, len - 2.4),
            5.6,
            1.2,
            0.5,
            m::lacquer(),
        ),
        Part::dome(
            &format!("{name}_cap"),
            [0.0, 0.0],
            4.0,
            9.0,
            1.5,
            0.6,
            [m::hub_turned(), m::anglage()],
        ),
    ];
    if white - from > 10.0 {
        let window = Outline::rrect(0.0, -(from + white) * 0.5, w - 5.0, white - from - 6.0, 1.0, 2);
        v.push(Part::extrude(
            &format!("{name}_window"),
            window,
            5.75,
            0.2,
            0.0,
            m::recess(),
        ));
    }
    if bar > 0.0 {
        let cross = Outline::rrect(0.0, -bar, w - 1.0, 2.2, 0.4, 2);
        v.push(Part::extrude(
            &format!("{name}_bar"),
            cross,
            6.6,
            0.5,
            0.2,
            m::hand_steel(),
        ));
    }
    v
}

/// The sprites the cluster turns at run time.
fn sprites() -> Vec<Sprite> {
    let [r, teeth] = g::WHEEL;
    let mut wheel = vec![Part::mesh(
        "wheel_rim",
        [0.0, 0.0],
        0.0,
        toothed_rim(r - 4.5, r - 1.5, r + 2.5, teeth as usize, 2.0),
        vec![m::train()],
    )];
    for a in [45.0_f32, 135.0] {
        wheel.push(Part::extrude(
            &format!("wheel_spoke_{a:.0}"),
            rotated(Outline::rrect(0.0, 0.0, 2.6, 2.0 * (r - 4.0), 1.0, 2), a, [0.0, 0.0]),
            0.2,
            1.6,
            0.4,
            m::train(),
        ));
    }
    let mut wsc = Scene::new("tmp", Frame::square(0.0, 0.0, 8.0));
    bearing(&mut wsc, "wheel_jewel", [0.0, 0.0], 1.8, 0.028 * g::C[2]);
    wheel.extend(wsc.parts);
    // The right dial's wheel: 18 teeth, two spokes, the dark seat of its ruby on top
    // (the sprite covers the baked jewel exactly, so the wheel turns under a still stone).
    let mut right_wheel = vec![Part::mesh(
        "right_wheel_rim",
        [0.0, 0.0],
        0.0,
        toothed_rim(RIGHT_WHEEL_R - 3.0, RIGHT_WHEEL_R - 1.2, RIGHT_WHEEL_R + 1.8, 18, 1.6),
        vec![m::train()],
    )];
    for a in [45.0_f32, 135.0] {
        right_wheel.push(Part::extrude(
            &format!("right_wheel_spoke_{a:.0}"),
            rotated(
                Outline::rrect(0.0, 0.0, 2.0, 2.0 * (RIGHT_WHEEL_R - 2.5), 0.8, 2),
                a,
                [0.0, 0.0],
            ),
            0.2,
            1.2,
            0.3,
            m::train(),
        ));
    }
    let mut rsc = Scene::new("tmp", Frame::square(0.0, 0.0, 8.0));
    bearing(&mut rsc, "right_wheel_jewel", [0.0, 0.0], 1.6, RIGHT_JEWEL_R);
    right_wheel.extend(rsc.parts);
    let cr = g::C[2];
    let sub = g::SUB_R;
    let rr = g::RT[2];
    // The real hands are white batons (RESEARCH.md §11.2 item 2): white lacquer over the blade, as
    // PorscheAnalog's hands, so the body stays white in every light key (polished steel mirrored the
    // dark studio in the swing keys and left only the lume lit).
    let lacquer = m::lacquer;
    // Reference 02: each wheel turns behind a V bracket with its ruby, so the brackets are a still
    // sprite the cluster draws over the wheels (12, 3, 6 and 9 o'clock).
    let mut brackets = Vec::new();
    for (k, (at, deg)) in [(0.282_f32, 0.0_f32), (0.335, 85.0), (0.267, 180.0), (0.342, 275.0)]
        .iter()
        .enumerate()
    {
        brackets.push(Part::mesh(
            &format!("bracket{k}"),
            [0.0, 0.0],
            6.0,
            jewel_bracket(at * cr, *deg),
            vec![m::tab_steel(), m::anglage(), m::wall()],
        ));
        let mut bsc = Scene::new("tmp", Frame::square(0.0, 0.0, 8.0));
        bearing(
            &mut bsc,
            &format!("bracket{k}_jewel"),
            polar(0.0, 0.0, at * cr, *deg),
            10.4,
            0.036 * cr,
        );
        brackets.extend(bsc.parts);
    }
    vec![
        Sprite {
            file: "brackets",
            size: 2.0 * (0.45 * cr + 4.0),
            what: "the four V brackets over the turning wheels (reference 02; still; the kit draws their rubies)",
            parts: brackets,
        },
        // Board v2.9: no shift rubies (the real dial's red zone is the rev instrument; the kit
        // draws it), so no chaton sprites.
        Sprite {
            file: "wheel24",
            size: 2.0 * (r + 6.0),
            what: "the gear train's 30-tooth wheel, lit evenly all round so no highlight turns with it: toothed rim, crossed spokes, the dark seat of its ruby",
            parts: wheel,
        },
        Sprite {
            file: "wheel18",
            size: 2.0 * (RIGHT_WHEEL_R + 6.0),
            what: "the right dial's 18-tooth wheel, lit evenly all round, one under each of its four rubies, with the ruby's dark seat",
            parts: right_wheel,
        },
        Sprite {
            file: "hub_cap",
            size: 30.0,
            what: "the hands' turned hub collar with its bored pin (reference 02)",
            // Reference 02: a turned collar with a bright chamfer, bored, with its pin in the bore.
            parts: vec![
                Part::dome("hub_collar", [0.0, 0.0], 0.0, 11.5, 3.0, 2.2, [m::hub_turned(), m::anglage()]),
                Part::dome("hub_bore", [0.0, 0.0], 3.0, 5.0, 0.2, 0.1, [m::recess(), m::recess()]),
                Part::dome("hub_pin", [0.0, 0.0], 3.1, 3.4, 1.2, 0.7, [m::hub_turned(), m::anglage()]),
            ],
        },
        Sprite {
            file: "hand_rpm",
            size: 2.0 * (0.60 * cr + 6.0),
            what: "the rev hand (0.575 R, open steel with a white tip, reference 09)",
            parts: baton_hand("hand_rpm", [0.575 * cr, 0.12 * cr], 0.34 * cr, 0.23 * cr, 12.0, 5.0, 0.0),
        },
        Sprite {
            file: "hand_speed",
            size: 2.0 * (SPEED_HAND * cr + 6.0),
            what: "the speed hand (0.84 R, to the speed scale as the real car's; white inlay in a steel frame)",
            parts: baton_hand("hand_speed", [SPEED_HAND * cr, 0.17 * cr], 0.18 * cr, 0.15 * cr, 9.0, 3.4, 0.56 * cr),
        },
        Sprite {
            file: "hand_sub",
            size: 2.0 * (0.8 * sub + 6.0),
            what: "a sub-dial hand (0.8 of the sub-dial radius, white lacquer with a lume tip)",
            parts: hand(
                "hand_sub",
                0.8 * sub,
                0.12 * sub,
                3.5,
                lacquer(),
                Some((0.5 * sub, mat::lume([0.95, 0.90, 0.78], 0.0).named("lume"))),
                false,
            ),
        },
        Sprite {
            file: "hand_power",
            size: 2.0 * (0.92 * rr + 6.0),
            what: "the power hand (0.92 of the right dial's radius, white inlay in a steel frame)",
            parts: baton_hand("hand_power", [0.92 * rr, 0.20 * rr], 0.21 * rr, 0.20 * rr, 7.6, 3.2, 0.0),
        },
        Sprite {
            file: "hand_torque",
            size: 2.0 * (0.50 * rr + 6.0),
            what: "the torque hand (0.50 of the right dial's radius, white inlay in a steel frame)",
            parts: baton_hand("hand_torque", [0.56 * rr, 0.16 * rr], 0.34 * rr, 0.18 * rr, 7.6, 3.2, 0.0),
        },
    ]
}

/// A sprite's keys, its highlights levelled.
fn sprite_keys(out: &crate::hero::Rendered, file: &str) -> Result<Vec<img::Img>> {
    let mut ims = Vec::with_capacity(out.beauty.len());
    for path in &out.beauty {
        let mut im = img::load(path)?.to_channels(4);
        // The plate has its own path (`keep_plate`).
        // Asset check 2026-12-16 (Check 4 nit): 2 to 23 % of the movement sprites' pixels clipped
        // at 255. Their steel now rolls off on a soft knee under white, so a polished flank keeps
        // its gradient when the kit lifts the train to board v2.9's bright steel.
        if matches!(file, "brackets" | "wheel24" | "wheel18" | "hub_cap") {
            img::cap_highlights(&mut im, 0.55, 0.75);
        }
        ims.push(img::box_down(&im, MASTER_SCALE as usize));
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
    save_keys(ctx, sc, &ims, file, what, rows)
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

/// The plate's keys: each balanced ([`balance_plate`]), then the sub-dial faces baked from the
/// rest key with the frost ([`bake_sub_faces`]).
fn keep_plate(
    ctx: &Ctx,
    sc: &Scene,
    out: &crate::hero::Rendered,
    frost: &Path,
    what: &str,
    rows: &mut Vec<String>,
) -> Result<()> {
    let mut ims = Vec::with_capacity(out.beauty.len());
    for path in &out.beauty {
        let mut im = img::load(path)?.to_channels(4);
        balance_plate(&mut im);
        ims.push(img::box_down(&im, MASTER_SCALE as usize));
    }
    let frost = img::load(frost)?;
    if let Some(rest) = ims.first().cloned() {
        for (im, moved) in ims.iter_mut().zip(turns(sc)) {
            bake_sub_faces(im, &rest, &frost, moved, SWING[0] + moved)?;
        }
    }
    save_keys(ctx, sc, &ims, "plate_cockpit", what, rows)
}

/// Writes the keys `ims` of `file` and their ledger rows.
fn save_keys(ctx: &Ctx, sc: &Scene, ims: &[img::Img], file: &str, what: &str, rows: &mut Vec<String>) -> Result<()> {
    let keys: Vec<f32> = turns(sc).iter().map(|moved| SWING[0] + moved).collect();
    for (i, im) in ims.iter().enumerate() {
        let name = format!("{file}_k{i}.png");
        let rel = format!("{DIR}/{name}");
        let bytes = img::save_png(im, &ctx.abs(&rel), false, true)?;
        rows.push(format!(
            "| `{name}` | colour, straight alpha | {}x{} | {} KB | blender:hero (Cycles {SAMPLES} samples, seed 0, master `D:\\FH6\\dashes\\bugatti_tourbillon\\masters\\hero_{}\\beauty_{i}.png` at {MASTER_SCALE}x, parallel camera) {what}; key azimuth {:.0}° | MIT (asset-forge) | {what} |",
            im.w,
            im.h,
            bytes / 1024,
            sc.name,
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

/// Bakes the left dial's three sub-dial faces of `im` from the rest key `rest`, so their finish
/// and frost are the same in every key: inside [`FACE_R`] (a 1 px feathered edge) each pixel is
/// the rest key's brought to [`FACE_MEAN`], times the frost (the face's own window of the neutral grain `frost`,
/// [`FROST_WINDOWS`] at [`FROST_SCALE`], [`FROST`] per standard deviation), times a sheen of [`SHEEN`] across the face towards
/// the key at screen azimuth `az` that has moved `moved` degrees from the rest key (none at
/// rest). The result rolls off under [`BODY_CAP`]: a face is static.
fn bake_sub_faces(im: &mut img::Img, rest: &img::Img, frost: &img::Img, moved: f32, az: f32) -> Result<()> {
    if im.c < 3 || rest.w != im.w || rest.h != im.h || frost.w == 0 || frost.h == 0 {
        return Err(crate::error::ForgeError::Check {
            asset: "bugatti_tourbillon plate_cockpit".into(),
            message: format!(
                "sub-dial bake: key {}x{}x{}, rest key {}x{}, frost {}x{}",
                im.w, im.h, im.c, rest.w, rest.h, frost.w, frost.h
            ),
        });
    }
    let [ex, ey, _, _] = frame::COCKPIT.envelope;
    let (a0, a1) = ((az - moved).to_radians(), az.to_radians());
    let dir = [a1.cos() - a0.cos(), a1.sin() - a0.sin()];
    let roll = |y: f32| {
        let (knee, cap) = BODY_CAP;
        if y <= knee {
            y
        } else {
            let span = cap - knee;
            knee + span * (1.0 - (-(y - knee) / span).exp())
        }
    };
    // One 4K px of frost: the mean of its FROST_SCALE x FROST_SCALE master px, each first held
    // within FROST_CLAMP standard deviations of the neutral mean, so a pale blob of the SDXL macro
    // that survived the evening cannot make a fleck (Asset check, 2026-12-16), and the 8:1 step
    // does not alias.
    let n = FROST_SCALE as usize;
    let (lo, hi) = (0.5 - FROST_CLAMP * GRAIN_SPREAD, 0.5 + FROST_CLAMP * GRAIN_SPREAD);
    let grain = |win: [f32; 2], dx: f32, dy: f32| {
        let u = win[0] * frost.w as f32 + (dx - 0.5) * FROST_SCALE;
        let v = win[1] * frost.h as f32 + (dy - 0.5) * FROST_SCALE;
        let (x0, y0) = (u.max(0.0) as usize, v.max(0.0) as usize);
        let mut sum = 0.0;
        for y in y0..y0 + n {
            for x in x0..x0 + n {
                sum += frost.get(x.min(frost.w - 1), y.min(frost.h - 1), 0).clamp(lo, hi);
            }
        }
        sum / (n * n) as f32
    };
    for (s, win) in g::SUBS.iter().zip(FROST_WINDOWS) {
        let (cx, cy) = (s[0] - ex, s[1] - ey);
        let x0 = (cx - FACE_R - 1.0).floor().max(0.0) as usize;
        let y0 = (cy - FACE_R - 1.0).floor().max(0.0) as usize;
        let x1 = ((cx + FACE_R + 1.0).ceil() as usize).min(im.w);
        let y1 = ((cy + FACE_R + 1.0).ceil() as usize).min(im.h);
        // The face's mean in the rest key, inside the feather, and the gain to FACE_MEAN.
        let (mut sum, mut count) = (0.0f32, 0u32);
        for py in y0..y1 {
            for px in x0..x1 {
                let (dx, dy) = (px as f32 + 0.5 - cx, py as f32 + 0.5 - cy);
                if dx * dx + dy * dy <= (FACE_R - 1.0) * (FACE_R - 1.0) {
                    let lin = [0, 1, 2].map(|ch| img::srgb_decode(rest.get(px, py, ch)));
                    sum += 0.2126 * lin[0] + 0.7152 * lin[1] + 0.0722 * lin[2];
                    count += 1;
                }
            }
        }
        let mean = if count > 0 { sum / count as f32 } else { 0.0 };
        let gain = if mean > 1e-5 {
            (FACE_MEAN / mean).clamp(0.5, FACE_GAIN_MAX)
        } else {
            1.0
        };
        for py in y0..y1 {
            for px in x0..x1 {
                let (dx, dy) = (px as f32 + 0.5 - cx, py as f32 + 0.5 - cy);
                let cover = (FACE_R - (dx * dx + dy * dy).sqrt() + 0.5).clamp(0.0, 1.0);
                if cover <= 0.0 {
                    continue;
                }
                let lin = [0, 1, 2].map(|ch| img::srgb_decode(rest.get(px, py, ch)));
                let y = 0.2126 * lin[0] + 0.7152 * lin[1] + 0.0722 * lin[2];
                let f = (1.0 + FROST * (grain(win, dx, dy) - 0.5) / GRAIN_SPREAD).clamp(0.3, 1.7);
                let sheen = 1.0 + SHEEN * (dx * dir[0] + dy * dir[1]) / FACE_R;
                let want = y * gain * f * sheen.max(0.0);
                let k = if y > 0.0 { roll(want) / y } else { 0.0 };
                for (ch, l) in lin.iter().enumerate() {
                    let old = img::srgb_decode(im.get(px, py, ch));
                    im.set(px, py, ch, img::srgb_encode(old + (l * k - old) * cover));
                }
            }
        }
    }
    Ok(())
}

/// A neutral copy of the SDXL grain in `dir` ([`img::neutral_luma`]): luminance only, its mean
/// at mid grey and one standard deviation at [`GRAIN_SPREAD`], so the frost only modulates the
/// faces and never sets how bright the faces are. Named by a fingerprint of the
/// source and of these settings, so the plate re-renders when either changes.
fn neutral_grain(src: &Path, dir: &Path) -> Result<PathBuf> {
    let bytes = std::fs::read(src).map_err(|e| io_err(src, e))?;
    let fp = crate::ledger::fingerprint(&[
        &bytes,
        GRAIN_NORMALISE,
        &GRAIN_SPREAD.to_le_bytes(),
        &GRAIN_WINDOW.to_le_bytes(),
    ]);
    let out = dir.join(format!("bugatti_tourbillon_sub_grain_neutral_{}.png", &fp[..12]));
    if out.is_file() {
        return Ok(out);
    }
    let flat = img::neutral_luma(&img::load(src)?, GRAIN_WINDOW, GRAIN_SPREAD);
    img::save_png(&flat, &out, false, true)?;
    Ok(out)
}

/// Which layer of the exploded view a plate part belongs to, from the back (0) to the housing (4).
fn layer_of(name: &str) -> usize {
    let is = |list: &[&str]| list.iter().any(|p| name.starts_with(p));
    if is(&["housing", "opening"]) {
        4
    } else if name == "window" || is(&["movement_floor", "left_floor", "right_floor"]) {
        0
    } else if is(&["rack_", "lever_", "fork_", "bar_", "blade_", "clip_"]) {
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
/// by material name), `scale`, `samples`, `swing`.
fn build_trial(ctx: &Ctx, scratch: &Path) -> Result<()> {
    let dir = Path::new(LOOK_DIR);
    let ask = dir.join("trial.json");
    let text = std::fs::read_to_string(&ask).map_err(|e| io_err(&ask, e))?;
    let ask: Value = serde_json::from_str(&text).map_err(|e| tool_err("trial.json", e.to_string()))?;
    let num = |v: &Value, or: f32| v.as_f64().map_or(or, |x| x as f32);
    let scale = num(&ask["scale"], 1.0).clamp(1.0, 4.0).round();
    let mut sc = plate_scene();
    sc.name = "bugatti_trial".into();
    sc.frame = Frame::envelope(&frame::COCKPIT).scaled(scale);
    sc.samples = num(&ask["samples"], 96.0).clamp(16.0, 1024.0) as u32;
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
    if let Some(sets) = ask["mats"].as_object() {
        for mat in sc.parts.iter_mut().flat_map(|p| &mut p.mats) {
            if let Some(set) = sets.get(mat.name()).and_then(Value::as_object) {
                mat.v.extend(set.iter().map(|(k, v)| (k.clone(), v.clone())));
            }
        }
    }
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
    let plate = plate_scene();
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
        let made = texture::make_texture(&ctx.paths, recipe, GRAIN_SIZE, &scratch.join("textures"))?;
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
    }
}

/// A sprite's scene: a square frame with the pivot at its centre.
fn sprite_scene(sp: &Sprite) -> Scene {
    let mut sc = Scene::new(
        &format!("bugatti_{}", sp.file),
        Frame::square(0.0, 0.0, sp.size).scaled(MASTER_SCALE),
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
    sc
}

/// Builds the sub-dial frost (ComfyUI), the movement plate and the sprites (Blender), and writes
/// the ledger.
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
    if skin == "trial" {
        return build_trial(ctx, &scratch);
    }
    if !skin.is_empty() {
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
    // 1. ComfyUI: the sub-dial frost, made neutral so it only modulates the faces.
    println!("  comfyui sub-dial frost ({GRAIN_SIZE} px, seed {})", SUB_GRAIN.seed);
    let sdxl = texture::make_texture(&ctx.paths, &SUB_GRAIN, GRAIN_SIZE, &scratch.join("textures"))?;
    let grain = neutral_grain(&sdxl, &scratch.join("textures"))?;
    rows.push(format!(
        "| (no runtime file: baked into the plate's sub-dial faces) | seamless sub-dial frost | {s}x{s} | master | comfyui:bugatti_tourbillon::SUB_GRAIN (SDXL base 1.0 + refiner when installed, 1024², half-offset seam repaint, 4x-UltraSharp) seed={seed}, made neutral over {GRAIN_WINDOW} px (`{neutral}`) | CreativeML Open RAIL++-M output (SDXL); MIT (asset-forge) | an even fine frost on the plain black faces of the left dial's three sub-dials (each its own untiled window, centred at {FROST_WINDOWS:?} of the master, {FROST_SCALE} master px per 4K px, {FROST} per standard deviation), the same in every key. Master `D:\\FH6\\dashes\\bugatti_tourbillon\\masters\\comfyui\\{name}.png` |",
        s = GRAIN_SIZE,
        seed = SUB_GRAIN.seed,
        neutral = grain.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default(),
        name = SUB_GRAIN.name,
    ));
    // 2. Blender: the plate and the sprites.
    let plate = plate_scene();
    println!("  blender movement plate (cockpit, {} parts)", plate.parts.len());
    let out = plate.render(&ctx.paths, &scratch.join("plate_cockpit"))?;
    keep_plate(
        ctx,
        &plate,
        &out,
        &grain,
        "the cockpit movement plate (board v2.9): bright brushed aluminium housing with polished anglage and four chamfered openings, three stepped bezels, a black speed ring, a brushed grey rev ring, a polished inner ring and a polished X bridge over the skeleton's black, a square hub plate with a turned centre, dark ruby seats, the D-shaped window lens, plain black sub-dials in polished bezels with a ComfyUI frost, baked constant across keys; bright satin body with soft-kneed polish streaks",
        &mut rows,
    )?;
    for sp in sprites() {
        let sc = sprite_scene(&sp);
        println!("  blender sprite {}", sp.file);
        let out = sc.render(&ctx.paths, &scratch.join(sp.file))?;
        keep(ctx, &sc, &out, sp.file, sp.what, &mut rows)?;
    }
    let mut md = String::from(
        "# BugattiTourbillon assets\n\nBuilt by `cargo run --release -p asset-forge -- --masters bugatti_tourbillon build --set bugatti_tourbillon` (recipe `tools/asset-forge/src/recipes/bugatti_tourbillon.rs`, from board v2.4). The plate covers the cockpit envelope at 1:1 (1440x560 from (-720, -320), local 4K px); each sprite is a square frame with the pivot at its centre. `_k0` is the rest key, `_k1` and `_k2` the G-swing keys. The cluster draws its procedural hardware when the files are missing.\n\n| File | Kind | Size | Bytes | Generator (recipe + seed) | Licence | Used for |\n|---|---|---|---|---|---|---|\n",
    );
    for r in rows {
        let _ = writeln!(md, "{r}");
    }
    let ledger = ctx.abs(&format!("{DIR}/ASSETS.md"));
    img::write_file(&ledger, md.as_bytes())?;
    println!("  wrote {DIR}/ (plate, sprites, ASSETS.md)");
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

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
        for q in LEFT_SCREWS {
            let at = carrier_plate(lx + q[0] * g::REF, ly + q[1] * g::REF);
            assert!(at > 3.0, "{q:?} stands {at} px from its plate's edge");
        }
        // The number's band, 8 px tall round 121 px up, clear of the window and the plate's edge.
        for up in [117.0, 125.0] {
            assert!(carrier_plate(lx, ly - up) > 2.0 && carrier_window(lx, ly - up) < -2.0);
        }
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
    fn the_sub_faces_are_the_rest_keys_in_every_key() {
        let [_, _, ew, eh] = frame::COCKPIT.envelope;
        let (w, h) = (ew as usize, eh as usize);
        let flat = |v: f32| img::Img {
            w,
            h,
            c: 4,
            data: [v, v, v, 1.0].repeat(w * h),
        };
        let mut rest = flat(0.2);
        let mut swing = flat(0.6);
        let frost = img::Img {
            w: 4,
            h: 4,
            c: 4,
            data: [0.5, 0.5, 0.5, 1.0].repeat(16),
        };
        let [ex, ey, _, _] = frame::COCKPIT.envelope;
        // The lower face rendered darker in the rest key: every face still ends at FACE_MEAN.
        let low = g::SUBS[2];
        let (lx, ly) = ((low[0] - ex) as usize, (low[1] - ey) as usize);
        let r = g::SUB_R as usize;
        for y in ly - r..ly + r {
            for x in lx - r..lx + r {
                for ch in 0..3 {
                    rest.set(x, y, ch, 0.15);
                }
            }
        }
        bake_sub_faces(&mut swing, &rest, &frost, 0.0, -135.0).expect("same sizes");
        let s = g::SUBS[0];
        let (cx, cy) = ((s[0] - ex) as usize, (s[1] - ey) as usize);
        // The face's centre is the rest key's at FACE_MEAN; outside the face (on its outer side,
        // away from the neighbouring sub-dial) the swing key is untouched.
        assert!((img::srgb_decode(swing.get(cx, cy, 0)) - FACE_MEAN).abs() < 1e-4);
        assert!((img::srgb_decode(swing.get(lx, ly, 0)) - FACE_MEAN).abs() < 1e-4);
        assert!((swing.get(cx - g::SUB_R as usize - 3, cy, 0) - 0.6).abs() < 1e-6);
        // A swing key adds a sheen: one side of the face brighter than the other.
        let mut moved = flat(0.6);
        bake_sub_faces(&mut moved, &rest, &frost, 25.0, -110.0).expect("same sizes");
        let r = (FACE_R * 0.8) as usize;
        assert!((moved.get(cx + r, cy, 0) - moved.get(cx - r, cy, 0)).abs() > 1e-3);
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
                "brackets",
                "hand_power",
                "hand_rpm",
                "hand_speed",
                "hand_sub",
                "hand_torque",
                "hub_cap",
                "wheel18",
                "wheel24"
            ]
        );
        assert!(sp.iter().all(|s| !s.parts.is_empty() && s.size > 20.0));
        let rim = toothed_rim(15.0, 18.0, 22.0, 24, 2.0);
        assert_eq!(rim.verts.len(), 4 * 24 * 7);
        assert_eq!(rim.faces.len(), 4 * 24 * 7);
    }
}
