//! AmgMbuxClassic's bespoke assets (`assets/clusters/amg_mbux_classic/`, ledger
//! `assets/clusters/amg_mbux_classic/ASSETS.md`): the physical hardware of the AMG MBUX "Classic"
//! twin-tube cluster as board v3.2 lays it out (`D:\FH6\dashes\amg_mbux_classic\boards\v3_2\`,
//! generator `gen_v3_2.mjs.txt`; `crates/fh6-clusters/src/clusters/amg_mbux_classic/README.md`),
//! rendered in Blender through the hero library and drawn by the cluster at full strength under
//! its live vectors. AMG MBUX house rules (`docs/DESIGN_BAR.md` section 2): no housing slab, every
//! part floats on OLED black as its own rendered object, red is the palette's default accent.
//!
//! What is rendered (every plate is hardware only):
//! - **Two glass-tube dial plates (`speedo_*`, `tach_*`):** the Classic style's tube seen from
//!   the driver's eye: a smooth dark navy dial face (a matte paint with almost no specular, graded
//!   from [`FACE_NAVY`] at the centre to [`FACE_NAVY_RIM`] at the rim, as the board's radial face
//!   gradient, so the rim lifts about twice over the centre) sunk into a bowl [`DISH`] px deep
//!   whose wall steepens towards the rim (`z = -DISH (1 - (r/R)^4)`, about 30 degrees at the rim)
//!   (the depth the reviewers asked for: "a rendered glass-tube dial plate", v1 item 1; "the
//!   dial-plate gap", v2 item 8); a satin spun-graphite inner bevel rising from the face to the
//!   tube; the tube's half-round satin-chrome lip (turned, concentric grain) and a bead-blasted
//!   black-chrome outer shoulder. The tube is R [`DIAL_R`] on the board's centres (1500, 1790)
//!   and (2340, 1790). The rev counter's face and tube are turned [`TACH_TURN`] degrees about
//!   their axis, so the two dials show different patches of the spun noise.
//! - **Side-arc tubes (`arc_tyre_*`, `arc_fuel_*`):** the round glass channels of the tyre
//!   temperature (left) and fuel (right) arcs, tinted the board's unlit track colour `#1B2230`
//!   under a satin coat, concentric with their gauge at R [`ARC_R`], with rounded tips. The empty
//!   channel reads at rest; the kit draws the live fill over it.
//! - **The centre page's glass edge (`page_*`):** the rounded glass frame of the centre page
//!   (x 1730..2110, y 1640..1900, corner R 20): a gloss black-glass chamfer each side of a
//!   bead-blasted black-anodised land, each face with its own crisp edge. Its inside stays OLED
//!   black for the live trail or menu.
//! - **The light-blade needle (`blade_*`):** a frosted white acrylic light guide (a matte
//!   diffuser, no clear coat, a low [`BLADE_RIDGE`] px ridge so both halves read evenly) from
//!   R [`BLADE_BASE`] to R [`BLADE_TIP`], pointing up from its pivot (no hub, as the real
//!   Classic), widest near its tip, rendered with the key every 45 degrees all the way round as
//!   PorscheAnalog's needles are. The cluster rotates it, tints it with the palette's primary
//!   and draws the hot core and the afterglow live; the blade itself has no emission.
//!
//! Nothing live is baked: no numerals, ticks, scale band, red shift-to-limit sector (it follows
//! the live `shift_rpm`), afterglow, glow, label or emitter. The plates have no emission pass and
//! no emissive, LED, lume, jewel or ink material, and no mirror finish (the tests check it). The
//! glass lens over each dial is the kit's `OpticalGlass`, drawn after the needle, so no crystal
//! is rendered here.
//!
//! Static cap: every plate is static print, so each runtime file is measured after it is
//! box-filtered (relative luminance over the pixels with alpha of a half or more) and the build
//! refuses to write one whose 95th percentile is over [`LIMIT_P95`] (0.20), as `bosch_ddu` does.
//! The plates are lit by a dimmed plate rig ([`studio`]) and carry no mirror material (every
//! metal at roughness 0.25 or more, every coat at 0.15 or more), so no glint of the key clips.
//! The blade is live and exempt; its p95 is still written into the ledger.
//!
//! No ComfyUI texture: plates v1 read PorscheAnalog's SDXL powder-coat grain into the face, and at
//! 1:1 it showed as a blotchy diagonal scratch pattern (an A11 procedural tell, orch-supercar
//! 2026-12-15) and its neutral specular turned the navy grey. The face is a smooth paint.
//! - **Plates and blade (Blender, Cycles, seed 0):** all plates are rendered in place, in the
//!   cockpit's local px, under one studio ([`studio`]: the hero rig sized to the cockpit envelope
//!   and aimed at its centre, its sky and world turned down and its power cut to
//!   [`PLATE_POWER`]), so the two dials are lit as one cluster: each catches the key from its own
//!   side, and its sprite drops into the cluster's `ImagePaint { rect }` at the frame's rect.
//!   Orthographic at [`MASTER_SCALE`] px per 4K px at the virtual light's rest azimuth and its two
//!   swing azimuths, then box-filtered to 1 px per 4K px. Cycles' seed is fixed at 0 and not
//!   animated (the shared prelude's `gpu_cycles`), so a render is reproducible from the recipe.
//!
//! `cargo run --release -p asset-forge -- --masters amg_mbux_classic build --set amg_mbux_classic`
//! (on the PC's card, holding the local lane through `gpu-lock`). The SDXL texture is cached by
//! its fingerprint and each Blender scene by its own, so a rebuild with nothing changed uses no
//! GPU. With `--masters` every Blender output goes to the dash's masters folder
//! (`D:\FH6\dashes\amg_mbux_classic\masters\` on the FH6 drive, the Google Drive folder when the
//! disk is absent), with a `*_preview.png` beside each for the tracker. The build also rewrites
//! the shared ledgers (`assets/ASSETS.md`, `assets/assets.json`, `assets/forge.lock.json` and
//! `assets/contact-sheet.html`): restore them or leave them uncommitted, because the coordinator
//! regenerates them on `main` (AGENTS.md rule 16), and commit only
//! `assets/clusters/amg_mbux_classic/`.
use crate::ctx::Ctx;
use crate::error::{io_err, tool_err, Result};
use crate::hero::frame::{self, Frame};
use crate::hero::geom::{self, Mesh, Outline, Profile, ProfilePoint};
use crate::hero::mat::{self, metal, Mat};
use crate::hero::part::Part;
use crate::hero::rig::{Rig, SWING};
use crate::hero::{Passes, Scene};
use crate::img::{self, Img};
use crate::recipes::porsche_analog::{
    file_name, key_azimuth, note_data_masters, MASTER_SCALE, SPRITE_SAMPLES, TUBE_SAMPLES,
};
use std::f32::consts::PI;
use std::fmt::Write as _;
use std::path::PathBuf;

/// Output folder (repo-relative).
const DIR: &str = "assets/clusters/amg_mbux_classic";
/// This dash's folder name in the masters store.
const MASTERS_SUB: &str = "amg_mbux_classic";

/// The cockpit anchor on the 4K screen and its envelope in local px (`frame::COCKPIT`): every
/// board coordinate below is a screen px minus the anchor.
const ANCHOR: [f32; 2] = frame::COCKPIT.screen;
const ENVELOPE: [f32; 4] = frame::COCKPIT.envelope;

/// The gauges' centres (board v3.2: `LC` (1500, 1790) and `RC` (2340, 1790)), in local px.
const SPEEDO_AT: [f32; 2] = [1500.0 - ANCHOR[0], 1790.0 - ANCHOR[1]];
const TACH_AT: [f32; 2] = [2340.0 - ANCHOR[0], 1790.0 - ANCHOR[1]];
/// The board's gauge radius `R`: the live scale (ticks out to R - 14, the band at R - 32, the
/// needle to R - 8) is drawn by the kit against it.
const DIAL_R: f32 = 200.0;

/// The dial face: its radius, how deep its bowl sinks at the centre (px below the rim), the
/// power of its profile (`z = -DISH (1 - (r/R)^DISH_POWER)`: flat in the middle, steepening
/// towards the rim, where the slope is `DISH_POWER * DISH / FACE_R`, about 30 degrees) and how
/// many rings the profile has.
const FACE_R: f32 = 192.0;
const DISH: f32 = 28.0;
const DISH_POWER: i32 = 4;
const DISH_RINGS: usize = 48;
/// The floor of the hero scene's height pass (`Scene::height_range` starts at -10 px).
const HEIGHT_FLOOR: f32 = -10.0;
/// The dial parts (face and tube) are lifted this far so the bowl's floor stays inside the height
/// pass's range. The view is orthographic and top-down, so the lift moves no pixel; the lights
/// are thousands of px away, so it changes no shading either.
const PLATE_Z: f32 = DISH - 8.0;
/// The tube (one lathe): the satin inner bevel rises from the face's edge to ([`BEVEL_OUT`],
/// [`BEVEL_H`]); the lip is a true half-round from [`LIP_IN`] to [`LIP_OUT`] whose crown is at
/// [`LIP_H`]; the bead-blasted black-chrome shoulder falls from its outer foot to [`TUBE_OUT`] at
/// [`TUBE_FOOT`]; the walls drop [`TUBE_DROP`] below the dial plane so no edge shows. (Board:
/// lip centred on R + 8 = 208.)
const BEVEL_OUT: f32 = 200.0;
const BEVEL_H: f32 = 6.0;
const LIP_IN: f32 = 203.0;
const LIP_OUT: f32 = 213.0;
const LIP_H: f32 = 12.0;
/// The lip's crown radius (a half-round across the lip's width) and its arc segments (even, so
/// the crown has a top point and no two neighbouring points share a height).
const LIP_CROWN_R: f32 = (LIP_OUT - LIP_IN) * 0.5;
const LIP_ARC_SEGS: usize = 12;
const TUBE_OUT: f32 = 215.0;
const TUBE_FOOT: f32 = 4.0;
const TUBE_DROP: f32 = 4.0;
/// The fillets of the tube's profile: the bevel's foot, the bevel's top and the shoulder's foot
/// (each well within half its shorter neighbouring segment, so none is clamped; the tests check
/// it).
const FILLETS: [f32; 3] = [0.8, 1.0, 2.0];
/// The rev counter's face and tube are turned this far (degrees) about their own axis: the
/// lathes are round, so only the spun noise moves, and the two dials do not show the same patch
/// of it side by side. Not a multiple of 90.
const TACH_TURN: f32 = 137.0;

/// Empty margin round every plate's hardware (px), for the soft edge and the fillets.
const MARGIN: f32 = 8.0;
/// The dial plates' sprite side (px): the tube plus a margin each side.
const DIAL_SPRITE: f32 = 2.0 * (TUBE_OUT + MARGIN);

/// The side arcs (board: `side()`): radius R + 34 from the gauge centre, stroke 10, so a tube of
/// radius 5; their spans in the board's degrees (0 at 12 o'clock, clockwise): tyre temperature
/// on the left gauge, fuel on the right.
const ARC_R: f32 = DIAL_R + 34.0;
const ARC_TUBE_R: f32 = 5.0;
const ARC_TYRE: [f32; 2] = [-165.0, -100.0];
const ARC_FUEL: [f32; 2] = [100.0, 165.0];
/// Path step along an arc (degrees), the tube's cross-section segments, and how long its rounded
/// tips are (px).
const ARC_STEP_DEG: f32 = 0.5;
const ARC_SECTION: usize = 12;
const ARC_TAPER: f32 = 6.0;
/// The board's unlit track colour `#1B2230` in linear light: the side channels' tint.
const TRACK: [f32; 3] = [0.011, 0.016, 0.030];

/// The centre page (board: `page()`, x 1730..2110, y 1640..1900, corner R 20) in local px
/// `(x, y, w, h)`, and its glass edge: the edge's width and height, the width of its flat land,
/// and the segments per corner.
const PAGE: [f32; 4] = [1730.0 - ANCHOR[0], 1640.0 - ANCHOR[1], 380.0, 260.0];
const PAGE_R: f32 = 20.0;
const PAGE_EDGE_W: f32 = 6.0;
const PAGE_EDGE_H: f32 = 3.0;
const PAGE_LAND: f32 = 2.4;
const PAGE_SEGS: usize = 8;

/// The light blade (board: the needle from R 78 to R - 8): base and tip from the pivot, half
/// width at its widest, where that is (share of the way to the tip) and the ridge's height. The
/// ridge is low (each half tilts about 4.5 degrees), so both halves of the frosted guide catch
/// the key alike and the kit's live core reads down its middle.
const BLADE_BASE: f32 = 78.0;
const BLADE_TIP: f32 = DIAL_R - 8.0;
const BLADE_HALF_W: f32 = 4.5;
const BLADE_WIDEST: f32 = 0.86;
const BLADE_RIDGE: f32 = 0.35;
/// The blade's sprite frame round the pivot `(x, y, w, h)`: x -8..8, y -198..-70.
const BLADE_FRAME: [f32; 4] = [-8.0, -(BLADE_TIP + 6.0), 16.0, BLADE_TIP + 6.0 - BLADE_BASE + 8.0];
/// The blade is rendered with the key every 45 degrees from the rest azimuth (-135), as
/// PorscheAnalog's needles: it turns under the light.
const BLADE_SWING: [f32; 7] = [-90.0, -45.0, 0.0, 45.0, 90.0, 135.0, 180.0];
/// The blade job's stem (the one live part: exempt from the static cap).
const BLADE: &str = "blade";
/// The blade's exposure (stops) under the full hero rig. Plates v2 rendered it at 0 and every
/// covered pixel clipped to white, so the frosting and the ridge were lost.
const BLADE_EXPOSURE: f32 = -2.0;
/// The most of the blade that may clip to white.
const BLADE_CLIP_MAX: f32 = 0.10;
/// The static plates' highlight roll-off (linear luminance): glints above the knee roll off
/// towards the cap and never reach it (`img::cap_highlights`; Lead · Design's static-highlight
/// rule, peak under 0.35).
const HIGHLIGHT_KNEE: f32 = 0.2;
const HIGHLIGHT_CAP: f32 = 0.34;
/// Seed of the ±0.5 LSB dither every runtime file gets before its 8-bit quantise.
const DITHER_SEED: u32 = 0x00A3_C1A5;
/// No static runtime pixel may reach this linear luminance (Tools · Asset check A10).
const STATIC_PEAK_MAX: f32 = 0.35;

/// The dial paint's albedo (linear) at the centre and at the rim [`FACE_R`], eased by
/// (r / R)^[`FACE_GRADE_POW`]. The board's face over black is about sRGB (5, 7, 14) at the centre
/// and (8, 14, 26) to (10, 16, 29) at the rim. Fitted to plates v2's first render (out = k
/// albedo + floor per channel: k 0.45 / 0.36 / 0.41, floor about 0.001 linear), so the centre
/// lands near (5, 7, 14) and the ring r 156..186 near (9, 15, 27): a lift of about 2.1x.
const FACE_NAVY: [f32; 3] = [0.0018, 0.0020, 0.0082];
const FACE_NAVY_RIM: [f32; 3] = [0.0055, 0.0119, 0.0281];
const FACE_GRADE_POW: f32 = 2.0;
/// The paint's specular level (Principled's 0.5 is F0 0.04): near 0, so the studio's neutral
/// reflection does not wash the navy grey as plates v1's did.
const FACE_SPEC: f32 = 0.02;

/// The studio: the hero rig sized to the cockpit envelope and aimed at its centre.
const STUDIO_SPAN: f32 = ENVELOPE[2];
const STUDIO_AT: [f32; 2] = [ENVELOPE[0] + ENVELOPE[2] * 0.5, ENVELOPE[1] + ENVELOPE[3] * 0.5];
/// The plate rig (as `mclaren_slim_display::plate_rig`): the hero rig with its overhead skies at
/// [`SKY_SHARE`] and its world at [`HDRI_SHARE`], every light then at [`PLATE_POWER`]. The key
/// comes out at 1.6 x 0.3 = 0.48, against 0.72 at PorscheAnalog's cabin power, at which a
/// mirror chamfer still clipped to white.
const PLATE_POWER: f32 = 0.3;
const SKY_SHARE: f32 = 0.35;
const HDRI_SHARE: f32 = 0.5;

/// The static cap: the build refuses to write a plate whose relative luminance (95th percentile
/// over the pixels with alpha of a half or more) is above this.
const LIMIT_P95: f32 = 0.2;
/// Where the face's centre-to-rim lift is read on a dial plate (px from the gauge centre): the
/// centre disc, and the ring inside the tube where the bowl steepens. The board's face gradient
/// is about twice as bright at the rim as at the centre (sRGB); the build reports the ratio and
/// warns below [`FACE_RATIO_MIN`].
const FACE_CENTRE_R: f32 = 64.0;
const FACE_RIM: [f32; 2] = [FACE_R - 36.0, FACE_R - 6.0];
const FACE_RATIO_MIN: f32 = 1.8;

// The tube's radii run outwards, the blade ends on the face, the side arcs clear the dial plates'
// sprites, and the gauges clear the centre page (checked when the crate compiles).
const _: () = {
    assert!(FACE_R < BEVEL_OUT && BEVEL_OUT < LIP_IN && LIP_IN < LIP_OUT && LIP_OUT < TUBE_OUT);
    assert!(LIP_H > BEVEL_H && BEVEL_H > TUBE_FOOT && TUBE_FOOT > 0.0);
    // The half-round's feet sit above the bevel's top and the shoulder's foot.
    assert!(LIP_H - LIP_CROWN_R > BEVEL_H && LIP_H - LIP_CROWN_R > TUBE_FOOT);
    assert!(LIP_ARC_SEGS.is_multiple_of(2) && LIP_ARC_SEGS >= 8);
    // The bowl's floor stays inside the height pass's range once the dial is lifted.
    assert!(DISH > 0.0 && PLATE_Z - DISH > HEIGHT_FLOOR);
    assert!(DISH_POWER >= 2 && DISH_RINGS >= 24);
    assert!(BLADE_BASE > 0.0 && BLADE_TIP > BLADE_BASE && BLADE_TIP <= FACE_R);
    // The face holds the live scale (ticks out to R - 14, the needle to R - 8), and the lip is
    // centred within 1 px of the board's lip (R + 8).
    assert!(FACE_R >= DIAL_R - 8.0);
    assert!((LIP_IN + LIP_OUT) * 0.5 - (DIAL_R + 8.0) <= 1.0 && (DIAL_R + 8.0) - (LIP_IN + LIP_OUT) * 0.5 <= 1.0);
    assert!(DIAL_SPRITE * 0.5 < ARC_R - ARC_TUBE_R);
    assert!(SPEEDO_AT[0] + TUBE_OUT < PAGE[0]);
    assert!(TACH_AT[0] - TUBE_OUT > PAGE[0] + PAGE[2]);
    assert!(PAGE_LAND < PAGE_EDGE_W);
    assert!(FACE_CENTRE_R < FACE_RIM[0] && FACE_RIM[0] < FACE_RIM[1] && FACE_RIM[1] < FACE_R);
};

/// One Blender job: the file stem, the scene, what it is, and how the cluster uses it.
struct Job {
    stem: &'static str,
    scene: Scene,
    what: String,
    used: &'static str,
}

/// How the cluster draws a plate.
const PLATE_USE: &str = "drawn at full strength under the live vectors at its frame's rect; the cluster cross-fades the azimuths with the virtual light";
/// How the cluster draws the side channels.
const ARC_USE: &str = "drawn at full strength under the live fill at its frame's rect (the unlit track, so the empty part of the arc reads at rest); the cluster cross-fades the azimuths with the virtual light";
/// How the cluster draws the blade.
const BLADE_USE: &str = "rotated to the needle's angle about the gauge centre and tinted with the palette's primary; the cluster picks the render that matches the angle and draws the hot core and the afterglow live";

/// Builds the plates and the blade, measures every runtime file against
/// the static cap, writes the runtime files, the cluster's ledger and the previews.
pub fn build(ctx: &mut Ctx) -> Result<()> {
    let out_dir = ctx.abs(DIR);
    std::fs::create_dir_all(&out_dir).map_err(|e| io_err(&out_dir, e))?;
    let scratch = ctx.scratch("amg_mbux_classic")?;
    let mut rows: Vec<String> = Vec::new();
    let mut masters: Vec<(PathBuf, String)> = Vec::new();

    // Blender: the plates (three key azimuths each) and the blade (eight).
    for job in jobs() {
        let scene = &job.scene;
        let out = scene.render(&ctx.paths, &scratch.join(job.stem))?;
        let (w, h) = scene.frame.resolution();
        let k = MASTER_SCALE.round().max(1.0) as u32;
        let live = job.stem == BLADE;
        let dial = matches!(job.stem, "speedo" | "tach");
        for (i, beauty) in out.beauty.iter().enumerate() {
            let name = format!("{}_{i}.png", job.stem);
            // Box-filtered to 1:1 (colour averaged in linear light weighted by coverage, as
            // `porsche_analog::runtime_png`) and measured before it is written: a static plate
            // over the cap never reaches the files git keeps.
            let mut small = img::box_down(&img::load(beauty)?, k as usize);
            if !live {
                // The chrome lips' baked glints roll off under the static-highlight cap (Tools ·
                // Asset check, plates v2 A10): the two-step lip keeps its form, never its clip.
                img::cap_highlights(&mut small, HIGHLIGHT_KNEE, HIGHLIGHT_CAP);
            }
            let p95 = luminance_p95(&small);
            if !live && p95 > LIMIT_P95 {
                return Err(tool_err(
                    "amg_mbux_classic",
                    format!(
                        "{name}: brighter than the static cap (luminance p95 {p95:.3} > {LIMIT_P95}); lower PLATE_POWER or roughen the part that glints"
                    ),
                ));
            }
            if live {
                // The blade is tinted and given its hot core live, so it must keep its frosting
                // and ridge: a sprite clipped to flat white carries no shading.
                let clipped = clipped_share(&small);
                if clipped > BLADE_CLIP_MAX {
                    return Err(tool_err(
                        "amg_mbux_classic",
                        format!(
                            "{name}: {:.0} % of the blade is clipped white (at most {:.0} %); lower BLADE_EXPOSURE",
                            clipped * 100.0,
                            BLADE_CLIP_MAX * 100.0
                        ),
                    ));
                }
            }
            let face = if dial {
                let ratio = face_ratio(&small);
                if ratio < FACE_RATIO_MIN {
                    println!(
                        "  note: {name}: the face's rim lifts only {ratio:.2}x over its centre (sRGB; the board's gradient is about 2x)"
                    );
                }
                format!(
                    "; face rim/centre {ratio:.2}x (sRGB, r < {FACE_CENTRE_R} against r {} to {})",
                    FACE_RIM[0], FACE_RIM[1]
                )
            } else {
                String::new()
            };
            // Last before the 8-bit quantise: the navy faces' smooth grade would otherwise store
            // as one-level contour rings (Tools · Asset check, plates v2 A11).
            img::dither_8bit(&mut small, DITHER_SEED + i as u32);
            let peak = luminance_peak(&small);
            if !live && peak >= STATIC_PEAK_MAX {
                return Err(tool_err(
                    "amg_mbux_classic",
                    format!("{name}: a baked highlight peaks at {peak:.3} (static peak under {STATIC_PEAK_MAX})"),
                ));
            }
            let bytes = img::save_png(&small, &out_dir.join(&name), false, true)?;
            rows.push(format!(
                "| `{name}` | {what}; key at {az}° (sRGB, straight alpha) | {rw}x{rh} | {kb} KB | blender:hero (amg_mbux_classic::{stem}, Cycles {samples} samples, ortho at {MASTER_SCALE} px per 4K px, box-filtered to 1:1; {rig}) seed=0 (Cycles seed fixed, not animated); luminance p95 {p95:.3}{cap}{face} | MIT (asset-forge) | {used}. Master `{stem}/{master}` |",
                what = job.what,
                az = key_azimuth(scene, i),
                rw = w / k,
                rh = h / k,
                kb = bytes / 1024,
                stem = job.stem,
                samples = scene.samples,
                rig = if live {
                    "hero rig on the sprite, full power".to_string()
                } else {
                    format!("one plate rig for every plate: hero rig over the cockpit envelope, sky at {SKY_SHARE}, world at {HDRI_SHARE}, power {PLATE_POWER}")
                },
                cap = if live {
                    " (live part, not capped)".to_string()
                } else {
                    format!(" (cap {LIMIT_P95}); peak {peak:.3} (highlights rolled off from {HIGHLIGHT_KNEE} towards {HIGHLIGHT_CAP}, static peak under {STATIC_PEAK_MAX})")
                },
                used = job.used,
                master = file_name(beauty),
            ));
            masters.push((beauty.clone(), format!("{}, key {}°", job.stem, key_azimuth(scene, i))));
        }
        note_data_masters(job.stem, &out, &mut masters);
    }

    // Previews beside the masters (the masters themselves are copied by `--masters`).
    let previews = crate::lane::write_previews(&masters, &scratch.join("previews"), MASTERS_SUB)?;

    // The cluster's own ledger.
    let mut md = String::from(
        "# AmgMbuxClassic assets\n\nBuilt by `cargo run --release -p asset-forge -- --masters amg_mbux_classic build --set amg_mbux_classic` (recipe `tools/asset-forge/src/recipes/amg_mbux_classic.rs`, hero library `tools/asset-forge/src/hero/`), from board v3.3 (`D:\\FH6\\dashes\\amg_mbux_classic\\boards\\v3_3\\`). Every file is hardware only: the numerals, ticks, scale band, red shift-to-limit sector, needle angle, the needle's hot core, afterglow and every readout are the cluster's live vectors. Every static plate was measured after box-filtering and is under the static cap (relative luminance p95 0.20 or less over the pixels with alpha of a half or more); the build refuses to write one over it. Every static plate's baked highlights roll off under 0.35 linear luminance (`img::cap_highlights`), and every file is dithered by up to half an 8-bit step before it is quantised (`img::dither_8bit`), so the navy faces store without contour rings. Cycles renders with its seed fixed at 0. The cluster draws a procedural fallback for every file that is missing.\n\n## Runtime files (in git)\n\n| File | Kind | Size | Bytes | Generator (recipe + seed) | Licence | Used for |\n|---|---|---|---|---|---|---|\n",
    );
    for r in &rows {
        let _ = writeln!(md, "{r}");
    }
    md.push_str("\n## 4K masters (`D:\\FH6\\dashes\\amg_mbux_classic\\masters\\` on the FH6 drive, else Google Drive `FH6 WheelDash v2 - 4K Masters/amg_mbux_classic/`)\n\nCopied by `--masters amg_mbux_classic`: the Blender outputs into one sub-folder per job (`hero_amg_mbux_classic_<stem>`), and a `*_preview.png` beside each for the tracker.\n\n| Master | What it is |\n|---|---|\n");
    for (path, what) in &masters {
        let _ = writeln!(md, "| `{}` | {what} |", file_name(path));
    }
    let _ = writeln!(md, "\n{previews} preview(s) written.");
    img::write_file(&ctx.abs(&format!("{DIR}/ASSETS.md")), md.as_bytes())?;
    println!("  wrote {DIR}/ ({} runtime files + ASSETS.md)", rows.len());
    Ok(())
}

/// The relative luminance (linear) of pixel `(x, y)` of a straight-alpha sRGB image.
fn luminance(im: &Img, x: usize, y: usize) -> f32 {
    let ch = |c: usize| img::srgb_decode(im.get(x, y, c.min(im.c.saturating_sub(1))));
    0.2126 * ch(0) + 0.7152 * ch(1) + 0.0722 * ch(2)
}

/// The highest relative luminance of any pixel with some alpha (or of any pixel, with none).
fn luminance_peak(im: &Img) -> f32 {
    let mut peak = 0.0_f32;
    for y in 0..im.h {
        for x in 0..im.w {
            if im.c <= 3 || im.get(x, y, 3) > 0.0 {
                peak = peak.max(luminance(im, x, y));
            }
        }
    }
    peak
}

/// The share of the covered pixels whose brightest channel is clipped (sRGB 0.98 or more).
fn clipped_share(im: &Img) -> f32 {
    let (mut n, mut hot) = (0_usize, 0_usize);
    for y in 0..im.h {
        for x in 0..im.w {
            if !covered(im, x, y) {
                continue;
            }
            n += 1;
            let top = (0..im.c.min(3)).map(|c| im.get(x, y, c)).fold(0.0_f32, f32::max);
            if top >= 0.98 {
                hot += 1;
            }
        }
    }
    if n == 0 {
        0.0
    } else {
        hot as f32 / n as f32
    }
}

/// Whether pixel `(x, y)` counts (alpha of a half or more, or no alpha channel).
fn covered(im: &Img, x: usize, y: usize) -> bool {
    im.c <= 3 || im.get(x, y, 3) >= 0.5
}

/// The 95th percentile of the relative luminance over the covered pixels of a runtime file.
fn luminance_p95(im: &Img) -> f32 {
    let mut all = Vec::with_capacity(im.w * im.h);
    for y in 0..im.h {
        for x in 0..im.w {
            if covered(im, x, y) {
                all.push(luminance(im, x, y));
            }
        }
    }
    percentile(&mut all, 0.95)
}

/// The `q` quantile of `v` (0 when empty).
fn percentile(v: &mut [f32], q: f32) -> f32 {
    if v.is_empty() {
        return 0.0;
    }
    v.sort_by(f32::total_cmp);
    let i = ((v.len() - 1) as f32 * q.clamp(0.0, 1.0)).round() as usize;
    v[i.min(v.len() - 1)]
}

/// A dial plate's face lift: the mean luminance of the ring [`FACE_RIM`] over that of the disc
/// [`FACE_CENTRE_R`] round the sprite's centre (the gauge centre), each sRGB-encoded (0 when
/// either is empty or the centre is black).
fn face_ratio(im: &Img) -> f32 {
    let (cx, cy) = (im.w as f32 * 0.5, im.h as f32 * 0.5);
    let (mut centre, mut nc, mut rim, mut nr) = (0.0_f32, 0_usize, 0.0_f32, 0_usize);
    for y in 0..im.h {
        for x in 0..im.w {
            if !covered(im, x, y) {
                continue;
            }
            let r = (x as f32 + 0.5 - cx).hypot(y as f32 + 0.5 - cy);
            if r < FACE_CENTRE_R {
                centre += luminance(im, x, y);
                nc += 1;
            } else if (FACE_RIM[0]..FACE_RIM[1]).contains(&r) {
                rim += luminance(im, x, y);
                nr += 1;
            }
        }
    }
    if nc == 0 || nr == 0 {
        return 0.0;
    }
    let c = img::srgb_encode(centre / nc as f32);
    let e = img::srgb_encode(rim / nr as f32);
    if c <= 1e-6 {
        0.0
    } else {
        e / c
    }
}

/// Every Blender job, in build order.
fn jobs() -> Vec<Job> {
    let dial = |at: [f32; 2], gauge: &str, turn: f32| {
        format!(
            "{gauge} glass-tube dial plate: smooth navy dial face graded to its rim in a bowl {DISH} px deep steepening to R {FACE_R} (r^{DISH_POWER} profile), satin spun-graphite inner bevel to R {BEVEL_OUT}, half-round satin-chrome lip R {LIP_IN} to {LIP_OUT} with a bead-blasted black-chrome shoulder to R {TUBE_OUT}, turned {turn}°; {DIAL_SPRITE} px square centred on local ({x}, {y})",
            x = at[0],
            y = at[1],
        )
    };
    let arc = |side: &str, board: [f32; 2], s: &Scene| {
        let f = s.frame;
        format!(
            "{side} side-arc tube: round glass channel in the board's unlit track colour under a satin coat, R {ARC_R} (width {w}) from {a}° to {b}° (board degrees, 0 at 12 o'clock) with rounded tips; frame x {x0}..{x1}, y {y0}..{y1}",
            w = 2.0 * ARC_TUBE_R,
            a = board[0],
            b = board[1],
            x0 = f.x,
            x1 = f.x + f.w,
            y0 = f.y,
            y1 = f.y + f.h,
        )
    };
    let tyre = arc_scene("arc_tyre", SPEEDO_AT, ARC_TYRE);
    let fuel = arc_scene("arc_fuel", TACH_AT, ARC_FUEL);
    let page = page_scene();
    let pf = page.frame;
    vec![
        Job {
            stem: "speedo",
            scene: dial_scene("speedo", SPEEDO_AT, 0.0),
            what: dial(SPEEDO_AT, "speedometer", 0.0),
            used: PLATE_USE,
        },
        Job {
            stem: "tach",
            scene: dial_scene("tach", TACH_AT, TACH_TURN),
            what: dial(TACH_AT, "rev counter", TACH_TURN),
            used: PLATE_USE,
        },
        Job {
            stem: "arc_tyre",
            what: arc("tyre temperature (left)", ARC_TYRE, &tyre),
            scene: tyre,
            used: ARC_USE,
        },
        Job {
            stem: "arc_fuel",
            what: arc("fuel (right)", ARC_FUEL, &fuel),
            scene: fuel,
            used: ARC_USE,
        },
        Job {
            stem: "page",
            what: format!(
                "centre page glass edge: rounded frame (corner R {PAGE_R}) round local x {x0}..{x1}, y {y0}..{y1}, gloss black-glass chamfers each side of a bead-blasted black-anodised land, each face with a crisp edge, {PAGE_EDGE_W} px wide; frame x {fx0}..{fx1}, y {fy0}..{fy1}",
                x0 = PAGE[0],
                x1 = PAGE[0] + PAGE[2],
                y0 = PAGE[1],
                y1 = PAGE[1] + PAGE[3],
                fx0 = pf.x,
                fx1 = pf.x + pf.w,
                fy0 = pf.y,
                fy1 = pf.y + pf.h,
            ),
            scene: page,
            used: PLATE_USE,
        },
        Job {
            stem: BLADE,
            scene: blade_scene(),
            what: format!(
                "light-blade needle: frosted white acrylic light guide (matte diffuser, no clear coat, {BLADE_RIDGE} px ridge) from R {BLADE_BASE} to R {BLADE_TIP}, {w} px wide, pointing up from the pivot, no emission; frame x -8..8, y {y0}..{y1} round the pivot",
                w = 2.0 * BLADE_HALF_W,
                y0 = BLADE_FRAME[1],
                y1 = BLADE_FRAME[1] + BLADE_FRAME[3],
            ),
            used: BLADE_USE,
        },
    ]
}

/// The one plate rig every plate is lit by: the hero rig over the cockpit envelope, aimed at its
/// centre, with its skies at [`SKY_SHARE`] and its world at [`HDRI_SHARE`], at [`PLATE_POWER`]
/// (as `mclaren_slim_display::plate_rig`): the static plates stay under the cap.
fn studio() -> Rig {
    let mut r = Rig::hero(STUDIO_SPAN, SWING[0]).at(STUDIO_AT[0], STUDIO_AT[1], 0.0);
    for l in &mut r.lights {
        if l.name.starts_with("sky") {
            l.power *= SKY_SHARE;
        }
    }
    r.hdri *= HDRI_SHARE;
    r.power(PLATE_POWER)
}

/// An empty plate scene over `frame` (local px), under the studio, with its swing and data passes.
fn plate_scene(stem: &str, frame: Frame) -> Scene {
    let mut s = Scene::new(&format!("amg_mbux_classic_{stem}"), frame.scaled(MASTER_SCALE));
    s.rig = studio();
    s.samples = TUBE_SAMPLES;
    s.passes = Passes {
        beauty: true,
        swing: true,
        data: true,
        ao: true,
        rmh: false,
        emission: false,
    };
    s
}

/// The navy dial paint: smooth, matte, almost no specular, graded radially about the gauge
/// centre (the part's origin) from [`FACE_NAVY`] to [`FACE_NAVY_RIM`] at [`FACE_R`].
fn face_mat() -> Mat {
    mat::matte(FACE_NAVY)
        .named("amc_face")
        .rough(0.7)
        .set("spec", FACE_SPEC)
        .set("rim_color", serde_json::json!(FACE_NAVY_RIM))
        .set("grade_r", FACE_R)
        .set("grade_pow", FACE_GRADE_POW)
}

/// The tube's materials by slot: the satin inner bevel, the satin-chrome lip (turned, concentric
/// grain), the walls, the bead-blasted black-chrome outer shoulder. None is a mirror.
fn tube_mats() -> Vec<Mat> {
    vec![
        mat::spun([0.16, 0.165, 0.18]).rough(0.34).named("amc_bevel_satin"),
        mat::spun(metal::CHROME).rough(0.3).named("amc_lip_satin_chrome"),
        mat::matte([0.008, 0.008, 0.009]).named("amc_wall"),
        Mat::new("metal", "amc_lip_outer")
            .color(metal::BLACK_CHROME)
            .rough(0.32)
            .set("finish", "bead")
            .set("grain", 1.0),
    ]
}

/// A dished dial face of radius `r`, `depth` px deep at the centre, `rings` rings, its profile
/// `z = -depth (1 - (r'/r)^DISH_POWER)`: flat in the middle and steepening towards the rim. The
/// face rises to the dial plane at its rim, then turns down so its edge hides under the tube's
/// wall.
fn dish_face(r: f32, depth: f32, rings: usize) -> Profile {
    let mut p = Profile::new();
    let n = rings.max(2);
    for k in 0..=n {
        let rr = r * k as f32 / n as f32;
        p.points.push(ProfilePoint {
            r: rr,
            z: -depth * (1.0 - (rr / r).powi(DISH_POWER)),
            mat: 0,
            sharp: false,
        });
    }
    p.points.push(ProfilePoint {
        r,
        z: -2.0,
        mat: 0,
        sharp: true,
    });
    p
}

/// The tube's profile corners before filleting, and the fillet radius of each (0 for none):
/// walked as [`Profile`] wants (inner wall up, over the crown, outer wall down). The lip is a
/// true half-round sampled in [`LIP_ARC_SEGS`] segments, so no flat is left on its crown.
fn tube_corners() -> (Vec<ProfilePoint>, Vec<f32>) {
    let [f_foot, f_bevel, f_shoulder] = FILLETS;
    let pt = |r: f32, z: f32, mat: u8, sharp: bool| ProfilePoint { r, z, mat, sharp };
    let mut pts = vec![
        pt(FACE_R, -TUBE_DROP, 2, true),
        pt(FACE_R, 0.0, 0, false),
        pt(BEVEL_OUT, BEVEL_H, 1, false),
    ];
    let mut radii = vec![0.0, f_foot, f_bevel];
    let (cr, cz) = ((LIP_IN + LIP_OUT) * 0.5, LIP_H - LIP_CROWN_R);
    for k in 0..=LIP_ARC_SEGS {
        let a = PI * (1.0 - k as f32 / LIP_ARC_SEGS as f32);
        // The last point of the half-round starts the shoulder's band.
        let slot = if k == LIP_ARC_SEGS { 3 } else { 1 };
        pts.push(pt(cr + LIP_CROWN_R * a.cos(), cz + LIP_CROWN_R * a.sin(), slot, false));
        radii.push(0.0);
    }
    pts.push(pt(TUBE_OUT, TUBE_FOOT, 2, false));
    radii.push(f_shoulder);
    pts.push(pt(TUBE_OUT, -TUBE_DROP, 2, true));
    radii.push(0.0);
    (pts, radii)
}

/// The tube's lathe profile. Slots as [`tube_mats`].
fn tube_profile() -> Profile {
    let (pts, radii) = tube_corners();
    let mut p = Profile::new();
    p.points = geom::fillet(&pts, &radii, 6);
    p
}

/// A glass-tube dial plate centred on `at`, lifted [`PLATE_Z`], turned `turn` degrees about its
/// axis: the dished face and the tube.
fn dial_scene(stem: &str, at: [f32; 2], turn: f32) -> Scene {
    let mut s = plate_scene(stem, Frame::square(at[0], at[1], DIAL_SPRITE));
    s.add(
        Part::lathe(
            &format!("{stem}_face"),
            at,
            PLATE_Z,
            dish_face(FACE_R, DISH, DISH_RINGS),
            vec![face_mat()],
        )
        .rotated(turn),
    );
    s.add(Part::lathe(&format!("{stem}_tube"), at, PLATE_Z, tube_profile(), tube_mats()).rotated(turn));
    s
}

/// Board degrees (0 at 12 o'clock, clockwise) to the hero library's (0 at 3 o'clock, clockwise).
fn screen_deg(board: f32) -> f32 {
    board - 90.0
}

/// The side arc's centre line round `c` over `board` (board degrees), clockwise on screen.
fn arc_path(c: [f32; 2], board: [f32; 2]) -> Vec<[f32; 2]> {
    let (a0, a1) = (screen_deg(board[0]), screen_deg(board[1]));
    let n = ((a1 - a0).abs() / ARC_STEP_DEG).round().max(2.0) as usize;
    (0..=n)
        .map(|i| {
            let a = (a0 + (a1 - a0) * i as f32 / n as f32).to_radians();
            [c[0] + ARC_R * a.cos(), c[1] + ARC_R * a.sin()]
        })
        .collect()
}

/// One cross-section point of a swept part: offset (px, outwards), height (px), the material slot
/// of the band from this point to the next, and whether the edge at this point stays hard.
type SectionPoint = (f32, f32, u8, bool);

/// A round tube's cross-section of radius `r` in `n` segments, from its inner foot over the crown
/// to its outer foot; the closing band along the floor is slot 0. Both feet are hard edges, so the
/// crown's smooth normals never blend with the floor's.
fn round_section(r: f32, n: usize) -> Vec<SectionPoint> {
    let n = n.max(2);
    (0..=n)
        .map(|k| {
            let t = PI * k as f32 / n as f32;
            (-r * t.cos(), r * t.sin(), if k == n { 0 } else { 1 }, k == 0 || k == n)
        })
        .collect()
}

/// The centre page's path (its rounded rectangle, clockwise on screen).
fn page_path() -> Vec<[f32; 2]> {
    let o = Outline::rrect(
        PAGE[0] + PAGE[2] * 0.5,
        PAGE[1] + PAGE[3] * 0.5,
        PAGE[2],
        PAGE[3],
        PAGE_R,
        PAGE_SEGS,
    );
    let mut pts = o.points.clone();
    if o.area() < 0.0 {
        pts.reverse();
    }
    pts
}

/// The page edge's cross-section: inner chamfer (slot 1, glass), flat land (slot 2), outer
/// chamfer (slot 1); the floor is slot 0. Every corner is a hard edge.
fn page_section() -> Vec<SectionPoint> {
    let (hw, hl) = (PAGE_EDGE_W * 0.5, PAGE_LAND * 0.5);
    vec![
        (-hw, 0.0, 1, true),
        (-hl, PAGE_EDGE_H, 2, true),
        (hl, PAGE_EDGE_H, 1, true),
        (hw, 0.0, 0, true),
    ]
}

/// The slot of the zero-width seam bands that split a hard edge.
const SEAM_SLOT: u8 = 0;

/// Sweeps a closed cross-section along `path` (clockwise on screen, so the offset runs
/// outwards); the band from each section point to the next takes that point's slot. At a hard
/// point the section gets two vertex columns at the same place, one ending the incoming band and
/// one starting the outgoing band, joined by a zero-width seam band, so the smooth shading runs
/// only along the path and never across a hard edge, while the solid stays closed. A `closed`
/// path makes a ring; an open one gets end caps (slot 0) and, over `taper` px at each end, a
/// section shrinking to a rounded tip. The result is a closed solid whose faces point outwards in
/// Blender's y-up, in absolute local px.
fn sweep(path: &[[f32; 2]], closed: bool, section: &[SectionPoint], taper: f32) -> Mesh {
    let n = path.len();
    let mut mesh = Mesh {
        smooth: true,
        ..Mesh::default()
    };
    if n < 2 || section.len() < 3 {
        return mesh;
    }
    // The vertex columns: a hard point gives two, the first one's band being the seam.
    let mut cols: Vec<(f32, f32, u8)> = Vec::with_capacity(section.len() * 2);
    for &(d, z, slot, hard) in section {
        if hard {
            cols.push((d, z, SEAM_SLOT));
        }
        cols.push((d, z, slot));
    }
    let m = cols.len();
    let unit = |v: [f32; 2]| {
        let l = v[0].hypot(v[1]).max(1e-6);
        [v[0] / l, v[1] / l]
    };
    // Distance along the path, for the tapered tips of an open path.
    let mut along = vec![0.0_f32; n];
    for i in 1..n {
        along[i] = along[i - 1] + (path[i][0] - path[i - 1][0]).hypot(path[i][1] - path[i - 1][1]);
    }
    let total = along[n - 1];
    for i in 0..n {
        let prev = if i > 0 {
            path[i - 1]
        } else if closed {
            path[n - 1]
        } else {
            path[i]
        };
        let next = if i + 1 < n {
            path[i + 1]
        } else if closed {
            path[0]
        } else {
            path[i]
        };
        let (a, b) = (
            unit([path[i][0] - prev[0], path[i][1] - prev[1]]),
            unit([next[0] - path[i][0], next[1] - path[i][1]]),
        );
        let t = unit([a[0] + b[0], a[1] + b[1]]);
        // Clockwise on screen (y down), the outward normal is (t.y, -t.x).
        let nrm = [t[1], -t[0]];
        let k = if closed || taper <= 0.0 {
            1.0
        } else {
            let u = (along[i].min(total - along[i]) / taper).clamp(0.0, 1.0);
            (1.0 - (1.0 - u).powi(2)).sqrt().max(0.15)
        };
        for &(d, z, _) in &cols {
            mesh.verts
                .push([path[i][0] + nrm[0] * d * k, path[i][1] + nrm[1] * d * k, z * k]);
        }
    }
    let v = |i: usize, j: usize| (i * m + j) as u32;
    let segs = if closed { n } else { n - 1 };
    for i in 0..segs {
        let i1 = (i + 1) % n;
        for (j, &(_, _, slot)) in cols.iter().enumerate() {
            let j1 = (j + 1) % m;
            mesh.faces.push(vec![v(i, j), v(i1, j), v(i1, j1), v(i, j1)]);
            mesh.mats.push(slot);
        }
    }
    if !closed {
        mesh.faces.push((0..m).map(|j| v(0, j)).collect());
        mesh.mats.push(0);
        mesh.faces.push((0..m).rev().map(|j| v(n - 1, j)).collect());
        mesh.mats.push(0);
    }
    if signed_volume(&mesh) < 0.0 {
        for f in &mut mesh.faces {
            f.reverse();
        }
    }
    mesh
}

/// The signed volume of a mesh in Blender's y-up (positive when its faces point outwards).
fn signed_volume(m: &Mesh) -> f32 {
    let p = |i: u32| {
        let q = m.verts.get(i as usize).copied().unwrap_or([0.0; 3]);
        [q[0], -q[1], q[2]]
    };
    let mut vol = 0.0;
    for f in &m.faces {
        for k in 1..f.len().saturating_sub(1) {
            let (a, b, c) = (p(f[0]), p(f[k]), p(f[k + 1]));
            let cross = [
                b[1] * c[2] - b[2] * c[1],
                b[2] * c[0] - b[0] * c[2],
                b[0] * c[1] - b[1] * c[0],
            ];
            vol += (a[0] * cross[0] + a[1] * cross[1] + a[2] * cross[2]) / 6.0;
        }
    }
    vol
}

/// A frame round a mesh's footprint plus [`MARGIN`], on whole px, with an even width and height.
fn frame_round(m: &Mesh) -> Frame {
    let (mut x0, mut y0, mut x1, mut y1) = (f32::MAX, f32::MAX, f32::MIN, f32::MIN);
    for v in &m.verts {
        x0 = x0.min(v[0]);
        y0 = y0.min(v[1]);
        x1 = x1.max(v[0]);
        y1 = y1.max(v[1]);
    }
    let (x, y) = ((x0 - MARGIN).floor(), (y0 - MARGIN).floor());
    let even = |s: f32| if s % 2.0 == 0.0 { s } else { s + 1.0 };
    let (w, h) = (even((x1 + MARGIN).ceil() - x), even((y1 + MARGIN).ceil() - y));
    Frame::rect(x, y, w, h)
}

/// The side channels' glass: the board's unlit track colour under a satin coat (not a mirror).
/// Plates v1's coat at 0.2 glinted at the fuel arc's top end (p95 0.238 over the 0.20 cap), so
/// the coat is rougher.
fn track_glass() -> Mat {
    Mat::new("dielectric", "amc_track_glass")
        .color(TRACK)
        .rough(0.4)
        .set("coat", 1.0)
        .set("coat_rough", TRACK_COAT_ROUGH)
}

/// The side channels' coat roughness.
const TRACK_COAT_ROUGH: f32 = 0.35;

/// The page edge's chamfers: black glass under a gloss coat that is not a mirror.
fn page_glass() -> Mat {
    Mat::new("dielectric", "amc_page_glass")
        .color([0.004, 0.004, 0.005])
        .rough(0.3)
        .set("coat", 1.0)
        .set("coat_rough", 0.18)
}

/// The matte floor under every swept part (hidden under its crown).
fn floor_mat() -> Mat {
    mat::matte([0.006, 0.006, 0.007]).named("amc_floor")
}

/// A side-arc tube round the gauge centre `c` over `board` (board degrees).
fn arc_scene(stem: &str, c: [f32; 2], board: [f32; 2]) -> Scene {
    let mesh = sweep(
        &arc_path(c, board),
        false,
        &round_section(ARC_TUBE_R, ARC_SECTION),
        ARC_TAPER,
    );
    let mut s = plate_scene(stem, frame_round(&mesh));
    s.add(Part::mesh(
        &format!("{stem}_tube"),
        [0.0, 0.0],
        0.0,
        mesh,
        vec![floor_mat(), track_glass()],
    ));
    s
}

/// The centre page's glass edge.
fn page_scene() -> Scene {
    let mesh = sweep(&page_path(), true, &page_section(), 0.0);
    let mut s = plate_scene("page", frame_round(&mesh));
    let land = mat::anodised([0.012, 0.013, 0.016]).named("amc_page_land");
    s.add(Part::mesh(
        "page_edge",
        [0.0, 0.0],
        0.0,
        mesh,
        vec![floor_mat(), page_glass(), land],
    ));
    s
}

/// The light blade: frosted white acrylic (a matte diffuser with no clear coat; the cluster
/// tints it), a dark underside.
fn blade_mats() -> Vec<Mat> {
    let guide = Mat::new("dielectric", "amc_light_guide")
        .color([0.82, 0.82, 0.80])
        .rough(0.45)
        .set("sss", 0.2);
    vec![
        guide.clone(),
        guide,
        mat::matte([0.02, 0.02, 0.02]).named("amc_blade_under"),
    ]
}

/// The light-blade needle sprite, pointing up from its pivot, under the full hero rig.
fn blade_scene() -> Scene {
    let [x, y, w, h] = BLADE_FRAME;
    let mut s = Scene::new("amg_mbux_classic_blade", Frame::rect(x, y, w, h).scaled(MASTER_SCALE));
    s.samples = SPRITE_SAMPLES;
    s.swing = BLADE_SWING.to_vec();
    s.rig.exposure = BLADE_EXPOSURE;
    s.passes = Passes {
        beauty: true,
        swing: true,
        data: true,
        ao: false,
        rmh: false,
        emission: false,
    };
    let blade = geom::blade(BLADE_BASE, BLADE_TIP, BLADE_HALF_W, BLADE_WIDEST, BLADE_RIDGE, 0.0);
    s.add(Part::mesh(BLADE, [0.0, 0.0], 0.0, blade, blade_mats()));
    s
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::hero::part::Shape;
    use std::collections::{HashMap, HashSet};

    /// The least roughness of any static-plate surface (a metal's or a coat's below this is a
    /// mirror that clips a glint of the key), and the least of a static metal.
    const MIN_ROUGH: f32 = 0.15;
    const MIN_METAL_ROUGH: f32 = 0.25;

    fn all() -> Vec<Job> {
        jobs()
    }

    fn mesh_of(p: &Part) -> &Mesh {
        let Shape::Mesh(m) = &p.shape else {
            panic!("{} is a mesh, not {:?}", p.name, p.shape);
        };
        m
    }

    /// Every edge is shared by exactly two faces running opposite ways (a closed solid).
    fn closed(m: &Mesh) -> bool {
        let mut edges: HashMap<(u32, u32), u32> = HashMap::new();
        for f in &m.faces {
            for k in 0..f.len() {
                *edges.entry((f[k], f[(k + 1) % f.len()])).or_default() += 1;
            }
        }
        edges
            .iter()
            .all(|(&(a, b), &n)| n == 1 && edges.get(&(b, a)) == Some(&1))
    }

    /// A face's normal in Blender's y-up (Newell's method, not normalised: its length is twice
    /// the face's area).
    fn newell(m: &Mesh, f: &[u32]) -> [f32; 3] {
        let mut n = [0.0_f32; 3];
        for k in 0..f.len() {
            let (a, b) = (m.verts[f[k] as usize], m.verts[f[(k + 1) % f.len()] as usize]);
            let (a, b) = ([a[0], -a[1], a[2]], [b[0], -b[1], b[2]]);
            n[0] += (a[1] - b[1]) * (a[2] + b[2]);
            n[1] += (a[2] - b[2]) * (a[0] + b[0]);
            n[2] += (a[0] - b[0]) * (a[1] + b[1]);
        }
        n
    }

    /// The z of a face's normal in Blender's y-up.
    fn normal_z(m: &Mesh, f: &[u32]) -> f32 {
        newell(m, f)[2]
    }

    /// The angle (degrees) between two vectors.
    fn angle_deg(a: [f32; 3], b: [f32; 3]) -> f32 {
        let dot = a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
        let la = (a[0] * a[0] + a[1] * a[1] + a[2] * a[2]).sqrt();
        let lb = (b[0] * b[0] + b[1] * b[1] + b[2] * b[2]).sqrt();
        (dot / (la * lb)).clamp(-1.0, 1.0).acos().to_degrees()
    }

    #[test]
    fn the_part_list_is_the_boards_hardware() {
        let jobs = all();
        let stems: Vec<&str> = jobs.iter().map(|j| j.stem).collect();
        assert_eq!(stems, ["speedo", "tach", "arc_tyre", "arc_fuel", "page", "blade"]);
        let names = |stem: &str| -> Vec<String> {
            jobs.iter()
                .find(|j| j.stem == stem)
                .map(|j| j.scene.parts.iter().map(|p| p.name.clone()).collect())
                .unwrap_or_default()
        };
        assert_eq!(names("speedo"), ["speedo_face", "speedo_tube"]);
        assert_eq!(names("tach"), ["tach_face", "tach_tube"]);
        assert_eq!(names("arc_tyre"), ["arc_tyre_tube"]);
        assert_eq!(names("arc_fuel"), ["arc_fuel_tube"]);
        assert_eq!(names("page"), ["page_edge"]);
        assert_eq!(names("blade"), ["blade"]);
        // Each scene's name is unique (its scratch folder and Drive sub-folder).
        let mut scene_names: Vec<&str> = jobs.iter().map(|j| j.scene.name.as_str()).collect();
        scene_names.sort_unstable();
        scene_names.dedup();
        assert_eq!(scene_names.len(), jobs.len());
        // The face is the smooth graded paint and reads no texture; the tube has its four slots.
        let speedo = &jobs[0].scene;
        assert_eq!(speedo.parts[1].mats.len(), 4);
        assert!(speedo
            .materials()
            .iter()
            .any(|m| m.name() == "amc_face" && m.v.get("texture").is_none() && m.v.get("rim_color").is_some()));
    }

    #[test]
    fn the_sprites_are_whole_even_pixels_inside_the_cockpit_envelope() {
        let [ex, ey, ew, eh] = ENVELOPE;
        for j in all() {
            let f = j.scene.frame;
            let (w, h) = f.resolution();
            assert_eq!((w % 2, h % 2), (0, 0), "{}: {w}x{h}", j.stem);
            assert!((f.scale - MASTER_SCALE).abs() < 1e-6);
            assert!(f.w.fract() == 0.0 && f.h.fract() == 0.0 && f.x.fract() == 0.0 && f.y.fract() == 0.0);
            // At 1:1 the runtime file is half the master.
            let k = MASTER_SCALE as u32;
            assert_eq!((w / k, h / k), (f.w as u32, f.h as u32), "{}", j.stem);
            if j.stem != BLADE {
                assert!(
                    f.x >= ex && f.y >= ey && f.x + f.w <= ex + ew && f.y + f.h <= ey + eh,
                    "{} frame {:?} leaves the envelope",
                    j.stem,
                    (f.x, f.y, f.w, f.h)
                );
            }
        }
        // The dial plates are 446 px squares; the blade 16 x 128 round its pivot.
        assert!((DIAL_SPRITE - 446.0).abs() < 1e-6);
        assert_eq!(BLADE_FRAME, [-8.0, -198.0, 16.0, 128.0]);
    }

    #[test]
    fn the_gauges_sit_where_the_board_draws_them() {
        assert_eq!(SPEEDO_AT, [-420.0, -45.0]);
        assert_eq!(TACH_AT, [420.0, -45.0]);
        assert_eq!(PAGE, [-190.0, -195.0, 380.0, 260.0]);
        for j in all().iter().filter(|j| j.stem == "speedo" || j.stem == "tach") {
            let at = if j.stem == "speedo" { SPEEDO_AT } else { TACH_AT };
            assert_eq!(j.scene.frame.centre(), at);
            assert!(j.scene.parts.iter().all(|p| p.at == at));
            // Lifted so the bowl's floor is inside the height pass.
            assert!(j.scene.parts.iter().all(|p| (p.z - PLATE_Z).abs() < 1e-6));
            assert!(j.scene.height_range()[0] <= PLATE_Z - DISH);
            let Shape::Lathe(tube) = &j.scene.parts[1].shape else {
                panic!("the tube is a lathe");
            };
            let (r0, r1, z0, z1) = tube.extents();
            assert!((r0 - FACE_R).abs() < 1e-3 && (r1 - TUBE_OUT).abs() < 1e-3);
            assert!((z0 + TUBE_DROP).abs() < 1e-3 && z1 <= LIP_H + 1e-3 && z1 > LIP_H - 0.5);
            let Shape::Lathe(face) = &j.scene.parts[0].shape else {
                panic!("the face is a lathe");
            };
            let (_, fr, fz0, fz1) = face.extents();
            assert!((fr - FACE_R).abs() < 1e-3 && (fz0 + DISH).abs() < 1e-3 && fz1.abs() < 1e-3);
            // The bowl deepens towards the centre (depth), monotonically, and steepens towards
            // the rim: its last ring's slope is at least 25 degrees.
            let top: Vec<&ProfilePoint> = face.points.iter().take(DISH_RINGS + 1).collect();
            assert!(top.windows(2).all(|w| w[1].z >= w[0].z));
            let slopes: Vec<f32> = top
                .windows(2)
                .map(|w| ((w[1].z - w[0].z) / (w[1].r - w[0].r)).atan().to_degrees())
                .collect();
            assert!(slopes.windows(2).all(|w| w[1] >= w[0] - 1e-4));
            assert!(slopes.last().copied().unwrap_or(0.0) >= 25.0, "rim slope {slopes:?}");
        }
        // The side arcs: R + 34, width 10, on the board's spans, round their own gauge.
        for (stem, c, board) in [("arc_tyre", SPEEDO_AT, ARC_TYRE), ("arc_fuel", TACH_AT, ARC_FUEL)] {
            let path = arc_path(c, board);
            for q in &path {
                assert!(((q[0] - c[0]).hypot(q[1] - c[1]) - 234.0).abs() < 1e-2, "{stem}");
            }
            let first = path[0];
            let last = path[path.len() - 1];
            // Board degrees: x = sin, y = -cos.
            let b0 = board[0].to_radians();
            let b1 = board[1].to_radians();
            assert!((first[0] - (c[0] + 234.0 * b0.sin())).abs() < 1e-2);
            assert!((first[1] - (c[1] - 234.0 * b0.cos())).abs() < 1e-2);
            assert!((last[0] - (c[0] + 234.0 * b1.sin())).abs() < 1e-2);
            assert!((last[1] - (c[1] - 234.0 * b1.cos())).abs() < 1e-2);
            // The tyre arc is left of its gauge, the fuel arc right, both below the centre line.
            let left = stem == "arc_tyre";
            assert!(path.iter().all(|q| (q[0] < c[0]) == left && q[1] > c[1]));
        }
        let tyre = arc_scene("arc_tyre", SPEEDO_AT, ARC_TYRE);
        let m = mesh_of(&tyre.parts[0]);
        for v in &m.verts {
            let r = (v[0] - SPEEDO_AT[0]).hypot(v[1] - SPEEDO_AT[1]);
            assert!((ARC_R - ARC_TUBE_R - 1e-2..=ARC_R + ARC_TUBE_R + 1e-2).contains(&r));
            assert!(v[2] >= -1e-4 && v[2] <= ARC_TUBE_R + 1e-4);
        }
    }

    #[test]
    fn the_two_dials_show_different_patches_of_grain() {
        let jobs = all();
        let speedo = &jobs[0].scene;
        let tach = &jobs[1].scene;
        for (s, t) in speedo.parts.iter().zip(&tach.parts) {
            assert!((s.rot - t.rot).abs() > 1.0, "{} and {} share a turn", s.name, t.name);
            // Not a quarter turn either, which would line the grain's tiles up again.
            let d = (t.rot - s.rot).rem_euclid(90.0);
            assert!(d > 5.0 && d < 85.0, "turn {d}");
        }
        // The face and tube of one dial turn together.
        assert!((tach.parts[0].rot - tach.parts[1].rot).abs() < 1e-6);
    }

    #[test]
    fn the_lip_is_a_true_half_round_with_no_flat_on_its_crown() {
        let p = tube_profile();
        let lip: Vec<&ProfilePoint> = p
            .points
            .iter()
            .filter(|q| q.r >= LIP_IN - 1e-3 && q.r <= LIP_OUT + 1e-3)
            .collect();
        assert!(lip.len() > LIP_ARC_SEGS, "{} points on the lip", lip.len());
        for w in lip.windows(2) {
            assert!(
                (w[1].z - w[0].z).abs() > 1e-3,
                "a flat on the crown at r {}..{}, z {}",
                w[0].r,
                w[1].r,
                w[0].z
            );
        }
        // Every crown point is on the half-round, which peaks at the lip's height.
        let (cr, cz) = ((LIP_IN + LIP_OUT) * 0.5, LIP_H - LIP_CROWN_R);
        for q in &lip {
            assert!(((q.r - cr).hypot(q.z - cz) - LIP_CROWN_R).abs() < 1e-3);
            assert!(!q.sharp);
        }
        let top = lip.iter().map(|q| q.z).fold(f32::MIN, f32::max);
        assert!((top - LIP_H).abs() < 1e-3);
    }

    #[test]
    fn no_fillet_of_the_tube_is_clamped() {
        let (pts, radii) = tube_corners();
        assert_eq!(pts.len(), radii.len());
        let mut filleted = 0;
        for i in 1..pts.len() - 1 {
            let rad = radii[i];
            if rad <= 0.0 {
                continue;
            }
            filleted += 1;
            let (a, b, c) = (pts[i - 1], pts[i], pts[i + 1]);
            let (la, lc) = ((a.r - b.r).hypot(a.z - b.z), (c.r - b.r).hypot(c.z - b.z));
            let (ux, uz, vx, vz) = ((a.r - b.r) / la, (a.z - b.z) / la, (c.r - b.r) / lc, (c.z - b.z) / lc);
            let theta = (ux * vx + uz * vz).clamp(-1.0, 1.0).acos();
            let tangent = rad / (theta * 0.5).tan();
            assert!(
                tangent < 0.5 * la.min(lc),
                "fillet {i} ({rad} px) clamped: tangent {tangent} against {}",
                0.5 * la.min(lc)
            );
        }
        assert_eq!(filleted, FILLETS.len());
    }

    #[test]
    fn the_face_is_a_smooth_navy_graded_to_its_rim_and_stays_dim() {
        let f = face_mat();
        let get = |k: &str| f.v.get(k).and_then(serde_json::Value::as_f64);
        assert_eq!(f.v.get("kind").and_then(|k| k.as_str()), Some("dielectric"));
        // Smooth: no texture, no bump, no sheen; a specular low enough not to grey the navy.
        for k in ["texture", "grain", "tint", "sheen"] {
            assert!(f.v.get(k).is_none(), "the face has no {k}");
        }
        assert!(get("spec").unwrap_or(0.5) <= 0.05);
        assert_eq!(get("grade_r"), Some(f64::from(FACE_R)));
        let rim: Vec<f64> =
            f.v.get("rim_color")
                .and_then(|t| t.as_array())
                .map(|a| a.iter().filter_map(serde_json::Value::as_f64).collect())
                .unwrap_or_default();
        assert_eq!(rim.len(), 3);
        let lum = |c: [f64; 3]| 0.2126 * c[0] + 0.7152 * c[1] + 0.0722 * c[2];
        let centre = FACE_NAVY.map(f64::from);
        let edge = [rim[0], rim[1], rim[2]];
        // Navy at both ends (blue over green over red), dark (the static cap holds with room),
        // and the rim's paint well over the centre's once encoded (the render's ring-over-centre
        // lift, the board's about 2x, is measured by the build against FACE_RATIO_MIN).
        for c in [centre, edge] {
            assert!(c[2] > c[1] && c[1] > c[0], "{c:?}");
            assert!(lum(c) < 0.03, "face albedo luminance {}", lum(c));
        }
        let enc = |y: f64| f64::from(img::srgb_encode(y as f32));
        let lift = enc(lum(edge)) / enc(lum(centre));
        assert!((2.0..=5.0).contains(&lift), "paint lift {lift}");
        // Every plate is lit by the plate rig; the blade under the full rig.
        for j in all() {
            if j.stem == BLADE {
                let mut want = Rig::hero(BLADE_FRAME[3], SWING[0]).at(0.0, -134.0, 0.0);
                want.exposure = BLADE_EXPOSURE;
                assert_eq!(j.scene.rig, want);
            } else {
                assert_eq!(j.scene.rig, studio(), "{}", j.stem);
            }
        }
    }

    #[test]
    fn no_static_plate_material_is_a_mirror() {
        for j in all().iter().filter(|j| j.stem != BLADE) {
            for m in j.scene.materials() {
                let get = |k: &str| m.v.get(k).and_then(serde_json::Value::as_f64);
                let kind = m.v.get("kind").and_then(|k| k.as_str()).unwrap_or("");
                let rough = get("rough").unwrap_or(0.0);
                assert!(rough >= f64::from(MIN_ROUGH), "{}: {} rough {rough}", j.stem, m.name());
                if kind == "metal" {
                    assert!(
                        rough >= f64::from(MIN_METAL_ROUGH),
                        "{}: {} is a mirror metal (rough {rough})",
                        j.stem,
                        m.name()
                    );
                    assert_ne!(m.v.get("finish").and_then(|k| k.as_str()), Some("polished"));
                }
                if get("coat").unwrap_or(0.0) > 0.0 {
                    // A coat without its roughness gets Blender's mirror default.
                    let coat_rough = get("coat_rough").unwrap_or(0.0);
                    assert!(
                        coat_rough >= f64::from(MIN_ROUGH),
                        "{}: {} has a mirror coat ({coat_rough})",
                        j.stem,
                        m.name()
                    );
                }
                assert!(!matches!(kind, "glass" | "jewel"), "{}: {}", j.stem, m.name());
            }
        }
    }

    #[test]
    fn the_side_channels_wear_the_boards_track_colour() {
        let tyre = arc_scene("arc_tyre", SPEEDO_AT, ARC_TYRE);
        let glass = &tyre.parts[0].mats[1];
        assert_eq!(glass.name(), "amc_track_glass");
        assert_eq!(glass.v.get("color"), Some(&serde_json::json!(TRACK)));
        // #1B2230 in linear light, within a rounding step.
        for (c, s) in TRACK.iter().zip([0x1B, 0x22, 0x30]) {
            assert!((c - img::srgb_decode(s as f32 / 255.0)).abs() < 2e-3, "{c} for {s:#x}");
        }
    }

    #[test]
    fn no_part_bakes_a_live_readout_or_glow() {
        for j in all() {
            let s = &j.scene;
            assert!(!s.passes.emission && !s.passes.rmh, "{}", j.stem);
            for p in &s.parts {
                for word in [
                    "numeral", "digit", "tick", "sector", "red", "limit", "label", "scale", "glow", "after",
                ] {
                    assert!(!p.name.contains(word), "{} looks like a live readout", p.name);
                }
            }
            for m in s.materials() {
                let kind = m.v.get("kind").and_then(|k| k.as_str()).unwrap_or("");
                assert!(
                    !matches!(kind, "emission" | "led" | "lume" | "jewel"),
                    "{}: {kind} emits light",
                    m.name()
                );
                assert_ne!(m.name(), "ink", "no printed graphics");
                let glow =
                    m.v.get("emit_strength")
                        .and_then(serde_json::Value::as_f64)
                        .unwrap_or(0.0);
                assert!(glow <= 0.0, "{} glows", m.name());
                // No red baked into any colour: the red sector and the accent are live.
                for key in ["color", "tint", "emit"] {
                    if let Some(c) = m.v.get(key).and_then(|c| c.as_array()) {
                        let c: Vec<f64> = c.iter().filter_map(serde_json::Value::as_f64).collect();
                        if c.len() == 3 {
                            assert!(
                                c[0] <= c[1].max(c[2]) * 1.25 + 0.005,
                                "{} {key} is red: {c:?}",
                                m.name()
                            );
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn the_swept_parts_are_closed_solids_facing_out() {
        let tyre = arc_scene("arc_tyre", SPEEDO_AT, ARC_TYRE);
        let fuel = arc_scene("arc_fuel", TACH_AT, ARC_FUEL);
        let page = page_scene();
        for s in [&tyre, &fuel, &page] {
            let m = mesh_of(&s.parts[0]);
            assert!(m.smooth && !m.faces.is_empty());
            assert_eq!(m.faces.len(), m.mats.len());
            assert!(closed(m), "{} is not closed", s.name);
            assert!(signed_volume(m) > 0.0, "{} faces inwards", s.name);
            // The library flips slot 1's downward faces (needle lume); none of ours points down.
            for (f, &k) in m.faces.iter().zip(&m.mats) {
                if k == 1 {
                    assert!(normal_z(m, f) >= -1e-3, "{}: a slot-1 face points down", s.name);
                }
            }
            // Every vertex is inside the frame.
            let f = s.frame;
            for v in &m.verts {
                assert!(v[0] > f.x && v[0] < f.x + f.w && v[1] > f.y && v[1] < f.y + f.h);
            }
        }
        // The page path runs clockwise on screen and its edge straddles the board's rectangle.
        let pts = page_path();
        assert!(Outline { points: pts.clone() }.area() > 0.0);
        let m = mesh_of(&page.parts[0]);
        let (mut x0, mut x1) = (f32::MAX, f32::MIN);
        for v in &m.verts {
            x0 = x0.min(v[0]);
            x1 = x1.max(v[0]);
        }
        assert!((x0 - (PAGE[0] - PAGE_EDGE_W * 0.5)).abs() < 0.05);
        assert!((x1 - (PAGE[0] + PAGE[2] + PAGE_EDGE_W * 0.5)).abs() < 0.05);
    }

    #[test]
    fn the_swept_parts_keep_their_hard_edges() {
        let tyre = arc_scene("arc_tyre", SPEEDO_AT, ARC_TYRE);
        let page = page_scene();
        for s in [&tyre, &page] {
            let m = mesh_of(&s.parts[0]);
            let mut floor: HashSet<u32> = HashSet::new();
            let mut crown: HashSet<u32> = HashSet::new();
            // Which slot each vertex's real (not zero-width, not end cap) band faces belong to.
            let mut slots: HashMap<u32, HashSet<u8>> = HashMap::new();
            let mut seams = 0;
            for (f, &k) in m.faces.iter().zip(&m.mats) {
                let n = newell(m, f);
                let area = (n[0] * n[0] + n[1] * n[1] + n[2] * n[2]).sqrt();
                if area < 1e-6 {
                    seams += 1;
                    continue;
                }
                if f.len() != 4 {
                    continue;
                }
                if k == 0 && n[2] < 0.0 {
                    floor.extend(f.iter().copied());
                } else if k != 0 {
                    crown.extend(f.iter().copied());
                }
                for &v in f {
                    slots.entry(v).or_default().insert(k);
                }
            }
            assert!(seams > 0, "{}: no hard edge split", s.name);
            assert!(!floor.is_empty() && !crown.is_empty());
            assert!(
                floor.is_disjoint(&crown),
                "{}: a floor face and a crown face share a vertex, so their normals blend",
                s.name
            );
            // No vertex is shared by bands of two slots (the page's chamfers and land, the arc's
            // crown and floor): each keeps its own normals.
            assert!(
                slots.values().all(|k| k.len() == 1),
                "{}: a vertex is shared across a hard edge",
                s.name
            );
        }
        // The page's four corners are all hard; the arc's two feet are.
        assert!(page_section().iter().all(|p| p.3));
        let rs = round_section(ARC_TUBE_R, ARC_SECTION);
        let hard: Vec<usize> = rs.iter().enumerate().filter(|(_, p)| p.3).map(|(i, _)| i).collect();
        assert_eq!(hard, [0, ARC_SECTION]);
    }

    #[test]
    fn the_studio_lights_every_plate_as_one_cluster_dimmed_and_swings() {
        let r = studio();
        assert_eq!(r.target, [0.0, -40.0, 0.0]);
        assert!((r.lights[0].az - SWING[0]).abs() < 1e-4);
        // The key at 1.6 x the plate power; the skies and the world turned down further.
        let hero = Rig::hero(STUDIO_SPAN, SWING[0]);
        for (l, h) in r.lights.iter().zip(&hero.lights) {
            let share = if l.name.starts_with("sky") { SKY_SHARE } else { 1.0 };
            assert!((l.power - h.power * share * PLATE_POWER).abs() < 1e-5, "{}", l.name);
        }
        assert!((r.lights[0].power - 1.6 * PLATE_POWER).abs() < 1e-4);
        assert!(
            r.lights[0].power < 0.72,
            "the key is dimmer than PorscheAnalog's cabin rig"
        );
        assert!((r.hdri - hero.hdri * HDRI_SHARE * PLATE_POWER).abs() < 1e-6);
        for j in all() {
            let n = j.scene.rigs().len();
            if j.stem == BLADE {
                // Rest plus every 45 degrees round.
                assert_eq!(n, 8);
                assert_eq!(key_azimuth(&j.scene, 7), 180.0);
            } else {
                assert_eq!(n, 3, "{}", j.stem);
                assert_eq!(key_azimuth(&j.scene, 1), SWING[1]);
                assert_eq!(key_azimuth(&j.scene, 2), SWING[2]);
                // Every swing keeps the dimmed powers.
                for rig in j.scene.rigs() {
                    assert!((rig.lights[0].power - 1.6 * PLATE_POWER).abs() < 1e-4);
                }
            }
        }
    }

    #[test]
    fn the_brightness_gate_measures_the_covered_pixels() {
        // Left half transparent white (ignored), right half opaque: a 1 in 20 run of white over
        // mid grey (sRGB 0.5, about 0.214 linear).
        let im = Img::from_fn(40, 20, 4, |x, y| {
            if x < 20 {
                [1.0, 1.0, 1.0, 0.0]
            } else if y == 0 {
                [1.0, 1.0, 1.0, 1.0]
            } else {
                [0.5, 0.5, 0.5, 1.0]
            }
        });
        let p = luminance_p95(&im);
        assert!((p - img::srgb_decode(0.5)).abs() < 1e-3, "p95 {p}");
        // The 5 % of white glints do not move the 95th percentile; a plate whose bulk is mid
        // grey is already over the cap.
        assert!(p > LIMIT_P95);
        let mut v = [3.0, 1.0, 2.0];
        assert_eq!(percentile(&mut v, 0.5), 2.0);
        assert_eq!(percentile(&mut [], 0.95), 0.0);
        // The face ratio: a rim at twice the centre's sRGB level reads 2.
        let n = DIAL_SPRITE as usize;
        let face = Img::from_fn(n, n, 4, |x, y| {
            let r = (x as f32 + 0.5 - n as f32 * 0.5).hypot(y as f32 + 0.5 - n as f32 * 0.5);
            let v = if r < FACE_CENTRE_R { 0.04 } else { 0.08 };
            [v, v, v, 1.0]
        });
        assert!((face_ratio(&face) - 2.0).abs() < 1e-3, "{}", face_ratio(&face));
    }

    #[test]
    fn the_blade_is_a_frosted_light_guide_from_the_hub_ring_to_the_rim() {
        let s = blade_scene();
        let m = mesh_of(&s.parts[0]);
        let (mut y0, mut y1, mut w) = (f32::MAX, f32::MIN, 0.0_f32);
        for v in &m.verts {
            y0 = y0.min(v[1]);
            y1 = y1.max(v[1]);
            w = w.max(v[0].abs());
        }
        // Up the screen from R 78 to R 192, 9 px wide, inside its frame.
        assert!((y0 + BLADE_TIP).abs() < 1e-3 && (y1 + BLADE_BASE).abs() < 1e-3);
        assert!((w - BLADE_HALF_W).abs() < 1e-3);
        let [x, y, fw, fh] = BLADE_FRAME;
        assert!(x < -w && x + fw > w && y < y0 && y + fh > y1);
        // A white frosted diffuser (the cluster tints it), not a gloss-coated needle nor an
        // emitter.
        let guide = &s.parts[0].mats[0];
        assert_eq!(guide.name(), "amc_light_guide");
        assert!(guide.v.get("emit_strength").is_none());
        assert!(guide.v.get("coat").and_then(serde_json::Value::as_f64).unwrap_or(0.0) <= 0.0);
        assert!(guide.v.get("rough").and_then(serde_json::Value::as_f64).unwrap_or(0.0) >= 0.4);
        // Both halves of the top read alike: each left facet's normal is within 10 degrees of
        // its mirror on the right (`geom::blade`'s faces: tip, middle and base pairs).
        for (l, r) in [(0, 1), (2, 3), (4, 5)] {
            let a = angle_deg(newell(m, &m.faces[l]), newell(m, &m.faces[r]));
            assert!(a <= 10.0, "facets {l} and {r} are {a} degrees apart");
        }
    }
}
