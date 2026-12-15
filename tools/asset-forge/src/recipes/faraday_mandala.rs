//! FaradayMandala's bespoke assets (`assets/clusters/faraday_mandala/`, ledger
//! `assets/clusters/faraday_mandala/ASSETS.md`): the dish's hardware, rendered in Blender through
//! the hero library and drawn by the cluster at full strength under everything live (the liquid
//! metal, the lit arc of the lamp band, the lit shift lamps).
//!
//! The liquid metal itself is not an asset: the kit draws it live as standing waves on a
//! conductor (`fh6_kit::OpticalGlass::metal`), lit by its ring light. What is rendered here is
//! the rig round it, as the Penpot board `07 · FaradayMandala` lays it out (local 4K px round the
//! cockpit anchor):
//!
//! - **The lip:** a turned chrome bezel from R 203 (the metal's edge) to R 216, its inner chamfer
//!   polished, its top spun, under a narrow overhead strip light so the spun top carries a streak
//!   across its grain and the chamfer a continuous catch line.
//! - **The lamp channel:** a spun gunmetal ring R 217..240 that holds the lamp band.
//! - **The lamp band's diffuser:** a frosted opal ring R 222..238 over the lamps: a rough, milky
//!   dielectric with subsurface depth under a satin coat. Unlit it reads as dark frosted glass;
//!   the cluster lights its rpm arc on top of it.
//! - **The shift lamps (board v14):** 11 smoked PMMA lenses (Ø27) on a crown arc over the dish
//!   (R 298, 11.2° apart), each in a black chrome collar, set in a brushed gunmetal track: unlit,
//!   near black under a clear coat that carries the key's catchlight. The cluster draws the lit
//!   ones on top.
//! - **The pods (board v14):** two brushed gunmetal pods fused to the dish by short necks, left
//!   and right, each holding a piano-black glass window in a polished gunmetal bezel; the cluster writes
//!   the rpm (left) and the speed (right) into the windows.
//!
//! **The diffuser's grain (ComfyUI, then Blender):** [`OPAL_ETCH`], an SDXL macro of acid-etched
//! glass taken straight from the SDXL base through the upscaler by `texture::make_patch` (no
//! seam repaint) and made neutral by `texture::neutral_file` (local spread), varies the opal's
//! roughness, colour and bump. The ring is mapped into one quadrant of the patch ([`OPAL_AT`],
//! [`OPAL_TILE`]), clear of its centre lines and edges, and never repeats. Until v15 it went
//! through `texture::make_texture`, whose seam pass left a cross and a tone step at the 4096
//! master's centre lines (closing panel v15, finding 7); the raw SDXL tile under it was clean.
//!
//! The diffuser was a ComfyUI frost (2026-11-29) until the direction-check panel (2026-12-01):
//! its tile showed a seam cross and fabric-like folds at 1:1, and SDXL is for organic surfaces
//! (the `comfyui-hero-textures` skill), not a uniform grain; the procedural opal that replaced
//! it gave way in turn to the ComfyUI etch above (v16). The frost's masters stay in the Drive
//! folder as the record.
//!
//! **Hardware (Blender, Cycles):** one plate at the three key azimuths of [`SWING`], ortho at
//! [`MASTER_SCALE`] px per 4K px, box-filtered to 1:1: `hardware_0.png` (−135°), `hardware_1.png`
//! (−160°), `hardware_2.png` (−110°), straight alpha, frame [`FRAME`].
//!
//! `cargo run --release -p asset-forge -- --masters faraday_mandala build --set faraday_mandala`
//! (hold the local GPU lock). The scene is cached by its fingerprint, so a rebuild with nothing
//! changed uses no GPU.
use crate::ctx::Ctx;
use crate::error::{io_err, tool_err, Result};
use crate::hero::frame::Frame;
use crate::hero::geom::{BezelSpec, Outline};
use crate::hero::mat::{self, metal, Mat};
use crate::hero::part::Part;
use crate::hero::rig::{Light, Rig, SWING};
use crate::hero::texture::{self, Recipe};
use crate::hero::{Passes, Scene};
use crate::img::{self, Img};
use crate::paths::Paths;
use std::fmt::Write as _;
use std::path::{Path, PathBuf};

/// Output folder (repo-relative).
const DIR: &str = "assets/clusters/faraday_mandala";
/// This dash's folder name inside the Drive masters folder.
const MASTERS_SUB: &str = "faraday_mandala";
/// The folder the hero renders land in inside the masters folder (`blender::run`).
const HARDWARE_MASTERS: &str = "hero_faraday_mandala_hardware";

/// Render scale (image px per 4K px); the runtime files are box-filtered to 1 px per 4K px.
const MASTER_SCALE: f32 = 2.0;
/// Cycles samples of the plate (the skill's figure for a 4K beauty).
const SAMPLES: u32 = 384;

/// The plate's frame (local 4K px round the cockpit anchor, y down): `x0, y0, x1, y1`, as
/// `hardware::FRAME` in `crates/fh6-clusters/src/clusters/faraday_mandala/hardware.rs`. It is the
/// cockpit envelope's height (the crown's top at y −316, the channel's bottom at y 240) and the
/// pods' reach (x ±624).
pub const FRAME: [f32; 4] = [-700.0, -320.0, 700.0, 240.0];

/// The metal's radius, where the lip begins, and the lip's width.
pub const METAL_R: f32 = 203.0;
const LIP_W: f32 = 13.0;
/// The lamp channel's inner and outer radius and height above the dial plane.
const CHANNEL: (f32, f32, f32) = (217.0, 240.0, 2.0);
/// The diffuser's inner and outer radius (the lit band) and height.
pub const BAND: (f32, f32) = (222.0, 238.0);
const BAND_H: f32 = 3.2;
/// The shift lamps: count, the crown's radius, the angle between lamps (degrees), and the cap's
/// radius, height and collar.
pub const LAMPS: usize = 11;
pub const CROWN_R: f32 = 298.0;
pub const LAMP_STEP_DEG: f32 = 11.2;
pub const LAMP_R: f32 = 13.5;
/// v18: 2.4 (from 4.5), a flat smoked lens like a production shift light, not a ball: at 4.5 the
/// dome caught the studio as a broad rim and read as a ball bearing (v17g panel, D4 and T3).
/// v18b: 3.2, enough curvature at the edge for the key to lay a thin rim catchlight (Tools · Asset
/// check, v18 Check 2: the 2.4 lens lost v17's rim and read as a grey disc).
/// v19 plate: 1.2, a flat smoked face (re-panel on f58ac408, G14: the 3.2 dome read as a ball
/// bearing): the polished collar round it carries the rim catch, the face stays near black.
const LAMP_H: f32 = 1.2;
const LAMP_COLLAR: f32 = 1.6;
/// The lip's chamfer: polished chrome just rough enough that the overhead strip spreads into a
/// soft catch line under the clip point instead of a 1.0 hairline (closing panel v15, finding 47).
const LIP_CHAMFER_ROUGH: f32 = 0.08;
/// The runtime plates' highlight roll-off: knee and cap (linear luminance), as Lead · Design's
/// static-highlight rule gives them (2026-12-15).
const HIGHLIGHT_CAP: (f32, f32) = (0.2, 0.34);
/// The crown's track under the lamps: width and thickness. It is spun, concentric with the dish
/// like the lip and the channel, not brushed in straight lines across an arc (closing panel v15,
/// finding 11).
const CROWN_W: f32 = 36.0;
const CROWN_T: f32 = 2.0;
/// The pods (mirrored left and right): centre |x|, width, height, corner radius; thickness. Their
/// outer edge stops at x ±624, 70 px inside the v14 pods, clear of the car's centre screen (closing
/// panels v14f and v15).
pub const POD: [f32; 4] = [465.0, 318.0, 150.0, 64.0];
const POD_T: f32 = 2.4;
/// The smoked windows in the pods: centre |x|, width, height, corner radius.
pub const WINDOW: [f32; 4] = [465.0, 296.0, 98.0, 36.0];
/// The bezel round each window, as a margin round it, and its roughness: polished gunmetal, soft
/// enough that the overhead strip spreads along it instead of clipping to a white catch line
/// (closing panel v14f); chrome at that roughness stood as an even 0.30 ring in every state, over
/// the static cap (v15).
const BEZEL_MARGIN: f32 = 5.0;
const BEZEL_ROUGH: f32 = 0.2;
/// The lenses' face: history of its clear coat. Its roughness was soft enough that the long overhead strip spreads into a soft
/// glint on the dome; a mirror coat drew it as a thin bar, and the unlit lens read as a slotted
/// screw head (closing review v14e, cold reviewer); at 0.16 it still drew a streak, so the coat
/// spreads it into a dome glint (closing panel v14f, E1). v18: 0.12 on the flatter lens, so the
/// key lies on it as one small sharp glint and the body stays near black, where 0.35 spread the
/// studio over the whole dome (#333333, v17g panel T3).
/// v18b: 0.25, so the lip strip and its mirror merge into one soft highlight instead of crossing
/// as an X on every lens (Tools · Asset check, v18 Check 2).
/// v19 plate: 0.4 on the flat face, so no light lies on it as a point or a bar (G14).
/// v19b plate: no clear coat at all ([`smoked_lens`]): at 0.4 the coat spread the studio over the
/// face to 0.86 of the crown's tone, so the lenses read as pads (Tools · Asset check, v19 Check 4).
/// The rim catch is the bezel's chamfer ([`LENS_BEZEL`]).
///
/// The smoked face's own specular level (Specular IOR Level; 0.5 is plain PMMA): half, so the
/// face stays darker than the spun crown round it.
const LENS_SPEC: f32 = 0.25;
/// Each lens's black chrome bezel: width and inner chamfer (px). The face shrinks by the width, so
/// the lamp keeps its radius [`LAMP_R`]; the 45° chamfer is wide enough (1 px at 4K, 2 master px)
/// to lay one thin rim catch on the side facing the key, which moves with it (Check 4).
const LENS_BEZEL: (f32, f32) = (2.4, 1.0);
/// The windows' cover glass: piano black under a near-mirror coat, so the overhead strip lies on
/// it as one soft reflection band and the window reads as glass (v16d panel: at 0.45 the window
/// was an even grey that the cluster had to paint black).
/// v19 plate: 0.05, so the strip lies on the glass as one narrow band and the rest of the window
/// mirrors the black studio (re-panel on f58ac408, G15: at 0.12 the strip spread over the whole
/// window, #404040, which the cluster painted black).
const WINDOW_ROUGH: f32 = 0.05;
/// v19 plate: the cover glass is anti-reflection coated, as a production display's is: Blender's
/// specular level 0.06 (F0 about 0.5%, an eighth of bare glass) and no clear coat, so the strips
/// lie on it as a soft sheen and do not wash the digits (v20a render: bare piano black mirrored
/// the strip near white across the MPH unit).
const WINDOW_SPEC: f32 = 0.06;
/// The necks joining the pods to the dish: centre |x|, width, height, corner radius.
pub const NECK: [f32; 4] = [275.0, 100.0, 90.0, 8.0];
/// The necks' brushed finish: a lower roughness and a full grain, so the grain reads as streaks
/// that turn with the light, not an even grey (closing panel v14f, M1 and M3).
const NECK_ROUGH: f32 = 0.2;
/// The necks' and the pods' thickness and edge bevel (px): a chamfer wide enough to carry a catch
/// line on the key side and to step down into a contact shadow at the channel and the pod (v16d
/// panel: 1.5 px with a 0.6 px bevel read as knife edges).
const NECK_T: f32 = 2.2;
const NECK_BEVEL: f32 = 1.4;
const POD_BEVEL: f32 = 1.6;
/// The joint where each neck meets the channel's outer wall: a dark gap this wide (px), so the
/// neck reads as a part seated against the dish, not a bar painted under it (closing panel v14f).
const NECK_JOINT_W: f32 = 3.0;
/// Segments of the joint's arcs: it follows the channel's curved wall across the neck's height
/// (re-panel on f58ac408, G18: the straight joint left a wedge of up to 5 px against the wall).
const JOINT_SEGS: usize = 16;
/// The joint's near-black, matte.
const JOINT: [f32; 3] = [0.006, 0.006, 0.007];

/// The ComfyUI macro of the diffuser's grain. The prompt names only the finish; the negative keeps
/// out the large swirls and folds of the retired frost of 2026-11-29 (seed 73211).
const OPAL_ETCH: Recipe = Recipe {
    name: "faraday_mandala_opal_patch",
    prompt: "macro photograph of sandblasted etched opal glass, milky translucent glass with a visible \
             granular frosting of fine and medium pits and soft speckle, a flat glass surface \
             filling the whole frame, top-down, even soft diffuse light, seamless tileable texture, \
             physically based material scan, neutral white grey",
    negative: "folds, waves, swirls, ripples, wrinkles, cloth, fabric, silk, veins, marble, clouds, \
               smoke, scratches, cracks, bubbles, edges, corners, reflections, specular highlights, \
               colour tint, dust, fingerprints, leather pores, metal, wood, stone, gradient, grid, \
               cross-hatch, hatching, lines, stripes, tiles, mesh, weave, repeating pattern",
    seed: 73_527,
};
/// Size of the macro (master and the one Blender reads).
const TEXTURE_SIZE: usize = 4096;
/// One standard deviation of the neutral macro round its mid-grey mean (sRGB-encoded units).
/// v19 plate: 0.05 (from 0.08): the grainier v19 macro needs less lift, so its grain is the
/// source's, not amplified noise (re-panel on f58ac408, G17).
const TEXTURE_SPREAD: f32 = 0.05;
/// The window (radius, texture px) over which the macro's mean and spread are evened out: about
/// the diffuser's width at the mapping below, so nothing coarser than the ring reaches it.
const TEXTURE_WINDOW: usize = 40;
/// Version of the normalisation; it is part of the neutral file's name.
const TEXTURE_NORMALISE: &[u8] = b"faraday_mandala neutral opal etch v3 (patch, local spread)";
/// One texture tile in local px, and where the dish's centre sits in it (u = v): the ring
/// (R ≤ [`BAND`].1) stays inside one quadrant, clear of the patch's centre lines (8%) and of
/// its edges (4%), so it neither repeats nor meets an upscaler edge.
/// v19 plate: 2400 (from 1600), so a pit spans about 2 local px and the frosting reads as grain at
/// 1:1, not grit (G17).
const OPAL_TILE: f32 = 2400.0;
const OPAL_AT: f32 = 0.25;
/// What one deviation of the neutral macro does to the diffuser: roughness, colour (relative)
/// and the bump's strength and distance (local px).
/// v19 plate: 0.12 and 0.35 (from 0.25 and 1.0): at 1.0 the colour swung by its whole value per
/// deviation and the etch read as coarse grit (G17).
const OPAL_ROUGH_SD: f32 = 0.12;
const OPAL_COLOR_SD: f32 = 0.35;
const OPAL_BUMP: (f32, f32) = (1.0, 0.8);

/// bpy added to the hero script before it builds the scene: the textured opal, which the hero
/// cookbook has no builder for. It uses the hero script's helpers (`principled`, `coords`, `M`,
/// `vec3`, `node`, `lk`, `noise`, `bump`, `setin`, `log`) and registers in `BUILDERS`.
pub const BPY_MATERIALS: &str = r#"
def mat_fm_opal_frost(d):
    # Etched opal: a rough, milky dielectric with subsurface depth under a satin coat. The neutral
    # ComfyUI macro (mean 0.5, one deviation = 'spread') varies the roughness and the colour and
    # gives the body and the coat a faint bump, mapped flat in object space (local px): one tile
    # per 'tile_px', the part's origin at ('at', 'at') of the tile.
    m, nt, bs = principled(d['name'])
    x, y, z, r, th = coords(nt)
    c = d.get('color', (0.016, 0.0155, 0.015))
    rough = float(d.get('rough', 0.62))
    setin(bs, 'Metallic', 0.0)
    tex = d.get('texture')
    if tex and os.path.isfile(tex):
        im = node(nt, 'ShaderNodeTexImage', interpolation='Cubic', extension='REPEAT')
        im.image = bpy.data.images.load(tex, check_existing=True)
        im.image.colorspace_settings.name = 'Non-Color'
        tile = float(d.get('tile_px', 1600.0))
        at = float(d.get('at', 0.25))
        u = M(nt, 'ADD', M(nt, 'DIVIDE', x, tile), at)
        v = M(nt, 'ADD', M(nt, 'DIVIDE', y, tile), at)
        lk(nt, vec3(nt, u, v, 0.0), im.inputs['Vector'])
        bw = node(nt, 'ShaderNodeRGBToBW')
        lk(nt, im.outputs['Color'], bw.inputs[0])
        h = bw.outputs[0]
        zs = M(nt, 'DIVIDE', M(nt, 'SUBTRACT', h, 0.5), max(float(d.get('spread', 0.08)), 1e-3))
    else:
        log('fm_opal_frost: texture missing, procedural grain instead', tex)
        h = noise(nt, vec3(nt, x, y, z), 1.0 / 0.8, 6.0)
        zs = M(nt, 'MULTIPLY', M(nt, 'SUBTRACT', h, 0.5), 6.0)
    k = M(nt, 'MAXIMUM', M(nt, 'MULTIPLY_ADD', zs, float(d.get('color_sd', 0.12)), 1.0), 0.0)
    lk(nt, vec3(nt, M(nt, 'MULTIPLY', k, float(c[0])), M(nt, 'MULTIPLY', k, float(c[1])), M(nt, 'MULTIPLY', k, float(c[2]))), bs.inputs['Base Color'])
    rr = M(nt, 'MULTIPLY_ADD', zs, float(d.get('rough_sd', 0.06)), rough)
    lk(nt, M(nt, 'MINIMUM', M(nt, 'MAXIMUM', rr, 0.05), 1.0), bs.inputs['Roughness'])
    b = bump(nt, bs, h, float(d.get('bump', 0.15)), float(d.get('bump_px', 0.35)))
    setin(bs, 'Subsurface Weight', float(d.get('sss', 0.4)))
    setin(bs, 'Subsurface Radius', (0.02, 0.02, 0.02))
    setin(bs, 'Coat Weight', float(d.get('coat', 0.3)))
    setin(bs, 'Coat Roughness', float(d.get('coat_rough', 0.28)))
    try:
        lk(nt, b.outputs['Normal'], bs.inputs['Coat Normal'])
    except Exception as e:
        log('coat normal', e)
    return m

BUILDERS['fm_opal_frost'] = mat_fm_opal_frost

# The crown's spun grain turns round the dish's centre (the part's own (0, 0)), not round its arc's
# vertex centroid, where `build_extrude` puts the origin (closing panel v15, finding 11).
from mathutils import Matrix as _FmMatrix
_fm_build_extrude = build_extrude
def build_extrude(p):
    ob = _fm_build_extrude(p)
    if p['name'] == 'crown':
        off = (ob.location.x, ob.location.y, 0.0)
        ob.data.transform(_FmMatrix.Translation(off))
        ob.location.x -= off[0]
        ob.location.y -= off[1]
    return ob
"#;

/// Where [`BPY_MATERIALS`] goes in the hero script: just before it builds the materials.
const HERO_ANCHOR: &str = "sc = reset()\nfor d in P['materials']:";

/// Linear colours: the diffuser's milky opal (dark, so the static ring stays far below the
/// static cap) and the smoked lenses (near black, as the board's unlit #16181C).
/// v18: lighter (from 0.026) with more subsurface, so the diffuser reads as milky glass at full
/// frame (v17g panel, D6 and T-L27); the cluster's channel smoke keeps the band's head over it.
/// v19 plate: milky in the plate, not in code (re-panel on f58ac408, G13 and G33: the v18 opal
/// measured #414141 with no chroma once the cluster's smoke and painted milk were on it). A
/// lighter, cool white body with deep subsurface and a glossy coat, so the ring reads as milk
/// glass with a sheen along its crown; the cluster smokes it less and paints no milk.
const OPAL: [f32; 3] = [0.055, 0.060, 0.072];
const OPAL_SSS: f32 = 0.9;
const OPAL_COAT: (f32, f32) = (0.6, 0.18);
const SMOKED: [f32; 3] = [0.008, 0.008, 0.009];
const _: () = assert!(0.2126 * SMOKED[0] + 0.7152 * SMOKED[1] + 0.0722 * SMOKED[2] < 0.01);
/// The rig's power over the plate: the static hardware stays dark under the live light.
const PLATE_LIGHT: f32 = 0.35;
/// The overhead strip the lip mirrors: elevation (degrees), length and width as shares of the
/// frame's span, and power before [`PLATE_LIGHT`].
/// v18: power 0.022 (from 0.03): the lip's upper-left catch line stood at p95 0.238 in every state,
/// over the static cap (v17g panel, D1 and S7).
/// v19 plate: 0.016, since the catch line still measured p95 0.248 over 1175 px in the cluster's
/// static check (re-panel on f58ac408, G1). The windows keep their own strips at 0.017, under the cap with both swing bands on a window.
const LIP_STRIP: (f32, f32, f32, f32) = (84.0, 1.2, 0.02, 0.016);
const WINDOW_STRIP_POWER: f32 = 0.017;

/// A low, broad softbox across the grain of the spun parts (closing panel, 2026-12-08: the spun
/// channel and lip top read as one even grey): azimuth from the key, elevation (degrees), size
/// as a share of the span, power before [`PLATE_LIGHT`]; and a faint studio HDRI back.
/// v17: smaller and stronger, so the spun grain shows one bright cross-grain streak (v16d panel, M3).
const GRAIN_SOFT: (f32, f32, f32, f32) = (70.0, 22.0, 0.25, 1.2);
const PLATE_HDRI: f32 = 0.03;
/// v19 plate: the hero rig's overhead sky moved off the camera's mirror direction: elevation
/// (degrees) and size (share of the span). At 76° and 1.6 spans every flat gloss face (the windows'
/// cover glass, the lenses' faces) mirrored it as an even grey, the #404040 windows and grey lens
/// discs the cluster had to paint black (re-panel on f58ac408, G14 and G15). At 56° and 0.8 spans
/// it reaches no closer than about 23° to the mirror direction: the glass mirrors black and only
/// the rough metals take it.
const PLATE_SKY: (f32, f32) = (56.0, 0.8);
/// The brightness limit the build checks the runtime files against: the 95th percentile of
/// relative luminance over the covered pixels (static parts stay under the 20% burn-in cap).
const LIMIT_P95: f32 = 0.2;

/// Builds the hardware plate, writes the runtime files, the dash's ledger and the previews.
pub fn build(ctx: &mut Ctx) -> Result<()> {
    let out_dir = ctx.abs(DIR);
    std::fs::create_dir_all(&out_dir).map_err(|e| io_err(&out_dir, e))?;
    let scratch = ctx.scratch("faraday_mandala")?;
    let mut rows: Vec<String> = Vec::new();
    let mut masters: Vec<(PathBuf, String)> = Vec::new();

    // 1. ComfyUI: the diffuser's grain, made neutral so its brightness comes from the material.
    let tex_dir = scratch.join("textures");
    let sdxl = texture::make_patch(&ctx.paths, &OPAL_ETCH, TEXTURE_SIZE, &tex_dir)?;
    let neutral = texture::neutral_file(&sdxl, &tex_dir, TEXTURE_NORMALISE, TEXTURE_SPREAD, TEXTURE_WINDOW)?;
    let mut comfy = vec![
        (
            sdxl.clone(),
            "opal etch macro (ComfyUI, 4096 px patch, no seam repaint)".to_string(),
        ),
        (
            neutral.clone(),
            "opal etch macro made neutral (luminance only, mid-grey mean, local spread): the file Blender reads"
                .to_string(),
        ),
    ];
    if let Some(m) = &ctx.paths.masters {
        let dest = m.join("comfyui");
        std::fs::create_dir_all(&dest).map_err(|e| io_err(&dest, e))?;
        for (path, _) in &comfy {
            let to = dest.join(file_name(path));
            std::fs::copy(path, &to).map_err(|e| io_err(&to, e))?;
        }
    }
    rows.push(format!(
        "| (no runtime file: rendered into the diffuser) | etched-glass grain (a patch, not tiled) | {s}x{s} | master | comfyui:faraday_mandala::OPAL_ETCH (SDXL base 1.0 + refiner 1.0 (both installed on the PC, so both ran), 1024², dpmpp_2m karras, straight through 4x-UltraSharp, no seam repaint) seed={seed} prompt=\"{prompt}\", then neutral (luminance, mean 0.5, deviation {TEXTURE_SPREAD} over a {TEXTURE_WINDOW} px window) | CreativeML Open RAIL++-M output (SDXL); 4x-UltraSharp upscaler (CC BY-NC-SA 4.0, non-commercial; kept by TJX 2026-12-09, not for resale); MIT (asset-forge) | the opal diffuser's roughness, colour and bump (one tile per {OPAL_TILE} local px, the dish at {OPAL_AT} of the tile, so the ring stays in one quadrant, clear of the patch's centre lines and edges). Master `comfyui/{file}` |",
        s = TEXTURE_SIZE,
        seed = OPAL_ETCH.seed,
        prompt = squash(OPAL_ETCH.prompt),
        file = file_name(&neutral),
    ));
    masters.append(&mut comfy);

    // 2. Blender: the hardware at the three key azimuths.
    let scene = hardware_scene(&neutral);
    let beauty = render(&scene, &ctx.paths, &scratch.join("hardware"))?;
    if beauty.len() != SWING.len() {
        return Err(tool_err(
            "faraday_mandala",
            format!("{} hardware renders, expected {}", beauty.len(), SWING.len()),
        ));
    }
    let (w, h) = scene.frame.resolution();
    let k = MASTER_SCALE.round().max(1.0) as u32;
    for (i, master) in beauty.iter().enumerate() {
        let name = format!("hardware_{i}.png");
        let mut small = img::box_down(&img::load(master)?, k as usize);
        // Static plate: baked highlights roll off under 0.35 (Lead · Design's static-highlight
        // rule, 2026-12-15; Tools · Asset check v19 Check 4: max 1.0 with 426-655 px over 0.35).
        img::cap_highlights(&mut small, HIGHLIGHT_CAP.0, HIGHLIGHT_CAP.1);
        let p95 = brightness_p95(&small);
        if p95 > LIMIT_P95 {
            return Err(tool_err(
                "faraday_mandala",
                format!("{name}: luminance p95 {p95:.3} over the static limit {LIMIT_P95}; lower PLATE_LIGHT"),
            ));
        }
        let bytes = img::save_png(&small, &out_dir.join(&name), false, true)?;
        let az = key_azimuth(&scene, i);
        rows.push(format!(
            "| `{name}` | the dish hardware: chrome lip R {METAL_R}..{lip}, spun gunmetal lamp channel, frosted opal diffuser R {b0}..{b1}, 11 unlit smoked PMMA lenses in chamfered black chrome bezels on a spun gunmetal crown (R {CROWN_R}), two brushed gunmetal pods with anti-reflection black glass windows in polished gunmetal bezels, joined by brushed necks with dark joints; key at {az}° (sRGB, straight alpha) | {rw}x{rh} | {kb} KB | blender:hero (faraday_mandala::hardware_scene, Cycles {SAMPLES} samples, ortho at {MASTER_SCALE} px per 4K px over x {fx0}..{fx1}, y {fy0}..{fy1}, box-filtered to 1:1 by `img::box_down`, highlights soft-capped under 0.35 by `img::cap_highlights`; hero rig with its sky moved off the mirror direction, its studio HDRI at {PLATE_HDRI}, an overhead lip strip, two fixed window strips and a low grain softbox, at {PLATE_LIGHT} power) seed=0; luminance p95 {p95:.3} | MIT (asset-forge) | drawn at full strength under the live metal, the lit band, the lit lamps and the readouts; the cluster shows the azimuth nearest the virtual light. Master `{HARDWARE_MASTERS}/{master}` (16-bit) |",
            lip = METAL_R + LIP_W,
            b0 = BAND.0,
            b1 = BAND.1,
            rw = w / k,
            rh = h / k,
            kb = bytes / 1024,
            fx0 = FRAME[0],
            fx1 = FRAME[2],
            fy0 = FRAME[1],
            fy1 = FRAME[3],
            master = file_name(master),
        ));
        masters.push((master.clone(), format!("hardware, key {az}°")));
    }

    // 3. Previews beside the masters, and the ledger.
    let previews = write_previews(ctx.paths.masters.as_deref(), &masters, &scratch.join("previews"))?;
    let mut md = format!(
        "# FaradayMandala assets\n\nWritten by `tools/asset-forge/src/recipes/faraday_mandala.rs` (`asset-forge build --set faraday_mandala`); do not edit by hand. The 4K masters of these files are on the FH6 drive in `D:\\FH6\\dashes\\{MASTERS_SUB}\\masters\\{HARDWARE_MASTERS}\\` (the `--masters` folder of the build); a Drive copy under `FH6 WheelDash v2 - 4K Masters/{MASTERS_SUB}/` older than these files is superseded. The retired ComfyUI frost of 2026-11-29 (`comfyui/faraday_mandala_opal_frost.png` and its neutral copy, SDXL seed 73211) stays there as the record; it failed its 1:1 check (a seam cross and fabric-like folds). Its successor, the etched grain `OPAL_ETCH`, is an untiled patch (since v16: the seam pass of v15 left a cross and a tone step, closing panel v15 finding 7), mapped into one quadrant and made neutral over a local window, so no fold or step reaches the ring. The pre-built kit (studio environment, mercury and chrome matcaps, Fresnel tables) is in `prebuild/`, with its own manifest.\n\n| File | What | Size | Bytes | Recipe and seed | Licence | Use and master |\n|---|---|---|---|---|---|---|\n",
    );
    for r in &rows {
        let _ = writeln!(md, "{r}");
    }
    let ledger = out_dir.join("ASSETS.md");
    std::fs::write(&ledger, md).map_err(|e| io_err(&ledger, e))?;
    println!("  faraday_mandala: {} rows, {previews} previews", rows.len());
    Ok(())
}

/// The screen angle (degrees, clockwise from 3 o'clock, y down) of shift lamp `i` (0 = leftmost)
/// on the crown: lamp 5 straight up.
#[must_use]
pub fn lamp_angle(i: usize) -> f32 {
    let half = (LAMPS as f32 - 1.0) * 0.5;
    -90.0 + (i as f32 - half) * LAMP_STEP_DEG
}

/// The centre of shift lamp `i` (0 = leftmost), local 4K px.
#[must_use]
pub fn lamp_centre(i: usize) -> [f32; 2] {
    let (s, c) = lamp_angle(i).to_radians().sin_cos();
    [CROWN_R * c, CROWN_R * s]
}

/// The crown's track: an annular sector round the dish from the first lamp to the last, with
/// round ends centred on them.
fn crown_outline() -> Outline {
    const ARC: usize = 64;
    const CAP: usize = 12;
    let (a0, a1) = (lamp_angle(0).to_radians(), lamp_angle(LAMPS - 1).to_radians());
    let half = CROWN_W * 0.5;
    let at = |r: f32, a: f32| [r * a.cos(), r * a.sin()];
    let cap = |a: f32, from: f32| -> Vec<[f32; 2]> {
        let c = at(CROWN_R, a);
        (1..CAP)
            .map(|i| {
                let t = from + std::f32::consts::PI * i as f32 / CAP as f32;
                [c[0] + half * t.cos(), c[1] + half * t.sin()]
            })
            .collect()
    };
    let mut points: Vec<[f32; 2]> = (0..=ARC)
        .map(|i| at(CROWN_R + half, a0 + (a1 - a0) * i as f32 / ARC as f32))
        .collect();
    points.extend(cap(a1, a1));
    points.extend((0..=ARC).map(|i| at(CROWN_R - half, a1 + (a0 - a1) * i as f32 / ARC as f32)));
    points.extend(cap(a0, a0 + std::f32::consts::PI));
    Outline { points }
}

/// The joint between a neck and the channel's outer wall, on side `sx`: an annular sector from the
/// wall (R [`CHANNEL`].1) out by [`NECK_JOINT_W`], across the neck's height, so it follows the
/// curved wall with no wedge.
fn joint_outline(sx: f32) -> Outline {
    let (r0, r1) = (CHANNEL.1, CHANNEL.1 + NECK_JOINT_W);
    // Each arc spans the neck's height at its own radius, so the joint ends flush with the neck.
    let half = |r: f32| (NECK[2] * 0.5 / r).asin();
    let base = if sx < 0.0 { std::f32::consts::PI } else { 0.0 };
    let at = |r: f32, a: f32| [r * a.cos(), r * a.sin()];
    let arc = |r: f32, from: f32, to: f32| -> Vec<[f32; 2]> {
        (0..=JOINT_SEGS)
            .map(|i| at(r, base + from + (to - from) * i as f32 / JOINT_SEGS as f32))
            .collect()
    };
    let mut points = arc(r1, -half(r1), half(r1));
    points.extend(arc(r0, half(r0), -half(r0)));
    Outline { points }
}

/// The diffuser: a rough, milky dielectric with subsurface depth under a satin coat (etched
/// opal glass, opaque enough that the plate keeps full coverage), its grain from the neutral
/// ComfyUI macro `texture` ([`BPY_MATERIALS`]).
fn opal(texture: &Path) -> Mat {
    Mat::new("fm_opal_frost", "fm_opal")
        .color(OPAL)
        .rough(0.62)
        .set("sss", OPAL_SSS)
        .set("coat", OPAL_COAT.0)
        .set("coat_rough", OPAL_COAT.1)
        .set("texture", texture.to_string_lossy().to_string())
        .set("tile_px", OPAL_TILE)
        .set("at", OPAL_AT)
        .set("spread", TEXTURE_SPREAD)
        .set("rough_sd", OPAL_ROUGH_SD)
        .set("color_sd", OPAL_COLOR_SD)
        .set("bump", OPAL_BUMP.0)
        .set("bump_px", OPAL_BUMP.1)
}

/// The pods' windows: black glass with an anti-reflection coat and no clear coat ([`WINDOW_ROUGH`],
/// [`WINDOW_SPEC`]), as a production cluster's cover glass is: the strips lie on it as one soft
/// band, faint enough that the digits the cluster draws over it stay clear (v19 plate; the v14
/// etched anti-glare coat and the v16 near-mirror coat this replaces are in the constants' notes).
fn window_glass() -> Mat {
    mat::piano_black()
        .rough(WINDOW_ROUGH)
        .set("coat", 0.0)
        .set("spec", WINDOW_SPEC)
        .named("fm_window")
}

/// The unlit lens: near-black smoked PMMA with no clear coat (v19b); its bezel's chamfer carries
/// the key's catchlight.
/// It is an opaque coated dielectric, not the cookbook's `mat::led_cap`: that one is a clear,
/// emissive PMMA cap for a lit jewel, and here the lens is always unlit (the cluster draws the lit
/// lamp on top), so only its smoked body and its coat's catchlight matter.
fn smoked_lens() -> Mat {
    Mat::new("dielectric", "fm_lamp_lens")
        .color(SMOKED)
        .rough(0.3)
        .set("spec", LENS_SPEC)
}

/// The lens's bezel: a black chrome ring round the face with a polished inner chamfer.
fn lens_bezel() -> BezelSpec {
    let (w, ch) = LENS_BEZEL;
    BezelSpec {
        r_in: LAMP_R - w,
        r_out: LAMP_R,
        height: LAMP_COLLAR,
        drop: 0.6,
        chamfer_in: ch,
        chamfer_out: 0.4,
        fillet: 0.3,
        step: 0.0,
    }
}

/// The hardware scene over [`FRAME`].
fn hardware_scene(texture: &Path) -> Scene {
    let [x0, y0, x1, y1] = FRAME;
    let mut s = Scene::new(
        "faraday_mandala_hardware",
        Frame::rect(x0, y0, x1 - x0, y1 - y0).scaled(MASTER_SCALE),
    );
    s.rig = plate_rig();
    s.samples = SAMPLES;
    s.passes = Passes {
        beauty: true,
        swing: true,
        data: false,
        ao: false,
        rmh: false,
        emission: false,
    };
    s.add(Part::bezel(
        "lip",
        [0.0, 0.0],
        0.0,
        BezelSpec::ring(METAL_R, LIP_W),
        [
            mat::polished(metal::CHROME)
                .rough(LIP_CHAMFER_ROUGH)
                .named("fm_lip_chamfer"),
            mat::spun(metal::CHROME).named("fm_lip_top"),
            mat::brushed(metal::GUNMETAL).named("fm_lip_wall"),
            mat::polished(metal::CHROME).named("fm_lip_outer"),
        ],
    ));
    s.add(Part::ring(
        "channel",
        [0.0, 0.0],
        0.0,
        CHANNEL.0,
        CHANNEL.1,
        CHANNEL.2,
        mat::spun(metal::GUNMETAL).named("fm_channel"),
    ));
    s.add(Part::ring(
        "diffuser",
        [0.0, 0.0],
        CHANNEL.2,
        BAND.0,
        BAND.1,
        BAND_H,
        opal(texture),
    ));
    for (side, sx) in [("l", -1.0_f32), ("r", 1.0)] {
        let gunmetal = || mat::brushed(metal::GUNMETAL);
        s.add(Part::extrude(
            &format!("neck_{side}"),
            Outline::rrect(sx * NECK[0], 0.0, NECK[1], NECK[2], NECK[3], 6),
            0.0,
            NECK_T,
            NECK_BEVEL,
            gunmetal().rough(NECK_ROUGH).set("grain", 1.0).named("fm_neck"),
        ));
        s.add(Part::extrude(
            &format!("neck_joint_{side}"),
            joint_outline(sx),
            NECK_T,
            0.2,
            0.0,
            mat::matte(JOINT).named("fm_neck_joint"),
        ));
        s.add(Part::extrude(
            &format!("pod_{side}"),
            Outline::rrect(sx * POD[0], 0.0, POD[1], POD[2], POD[3], 10),
            0.0,
            POD_T,
            POD_BEVEL,
            gunmetal().rough(NECK_ROUGH).set("grain", 1.0).named("fm_pod"),
        ));
        s.add(Part::extrude(
            &format!("bezel_{side}"),
            Outline::rrect(
                sx * WINDOW[0],
                0.0,
                WINDOW[1] + 2.0 * BEZEL_MARGIN,
                WINDOW[2] + 2.0 * BEZEL_MARGIN,
                WINDOW[3] + BEZEL_MARGIN,
                10,
            ),
            POD_T,
            1.0,
            0.6,
            mat::polished(metal::GUNMETAL)
                .rough(BEZEL_ROUGH)
                .named("fm_window_bezel"),
        ));
        s.add(Part::extrude(
            &format!("window_{side}"),
            Outline::rrect(sx * WINDOW[0], 0.0, WINDOW[1], WINDOW[2], WINDOW[3], 10),
            POD_T + 0.2,
            1.0,
            0.3,
            window_glass(),
        ));
    }
    s.add(Part::extrude(
        "crown",
        crown_outline(),
        0.0,
        CROWN_T,
        0.8,
        mat::spun(metal::GUNMETAL).named("fm_crown"),
    ));
    for i in 0..LAMPS {
        s.add(Part::dome(
            &format!("lamp_{i:02}"),
            lamp_centre(i),
            CROWN_T,
            LAMP_R - LENS_BEZEL.0,
            LAMP_H,
            LAMP_COLLAR,
            [
                smoked_lens(),
                mat::polished(metal::BLACK_CHROME).named("fm_lamp_collar"),
            ],
        ));
        s.add(Part::bezel(
            &format!("lamp_bezel_{i:02}"),
            lamp_centre(i),
            CROWN_T,
            lens_bezel(),
            [
                mat::polished(metal::BLACK_CHROME)
                    .rough(LIP_CHAMFER_ROUGH)
                    .named("fm_lamp_chamfer"),
                mat::spun(metal::BLACK_CHROME).named("fm_lamp_bezel_top"),
                mat::polished(metal::BLACK_CHROME).named("fm_lamp_bezel_wall"),
                mat::polished(metal::BLACK_CHROME).named("fm_lamp_bezel_outer"),
            ],
        ));
    }
    s
}

/// The hero rig aimed at the frame's centre, with its studio HDRI turned down to
/// [`PLATE_HDRI`], a narrow overhead strip for the lip and a low softbox across the spun grain,
/// at [`PLATE_LIGHT`]. The key leads, so the swing passes turn every light.
fn plate_rig() -> Rig {
    let span = (FRAME[2] - FRAME[0]).max(FRAME[3] - FRAME[1]);
    let centre = [(FRAME[0] + FRAME[2]) * 0.5, (FRAME[1] + FRAME[3]) * 0.5];
    let mut rig = Rig::hero(span, SWING[0]).at(centre[0], centre[1], 0.0);
    rig.hdri = PLATE_HDRI;
    for l in rig.lights.iter_mut().filter(|l| l.name == "sky") {
        l.el = PLATE_SKY.0;
        l.size = [span * PLATE_SKY.1; 2];
    }
    let (g_az, g_el, g_size, g_power) = GRAIN_SOFT;
    rig.lights.push(Light::soft(
        "grain_soft",
        SWING[0] + g_az,
        g_el,
        span * 2.0,
        span * g_size,
        g_power,
    ));
    let (el, len, wid, power) = LIP_STRIP;
    rig.lights.push(Light::strip(
        "lip_strip",
        SWING[0] + 10.0,
        el,
        span * 2.0,
        span * len,
        span * wid,
        power,
    ));
    // The windows' own strips, one over each window: the left one where the lip strip rests and
    // its mirror image across the vertical axis (180° − its azimuth) for the right (v17g panel,
    // T1: the right window was an even #282829). v19 plate: fixed, so the swing passes keep the
    // glass sweep on both windows (re-panel on f58ac408, G16: a swing plate's window was flat,
    // spread 0.002, once the strip had turned away from it).
    for (name, az) in [
        ("window_strip_l", SWING[0] + 10.0),
        ("window_strip", 180.0 - (SWING[0] + 10.0)),
    ] {
        rig.lights
            .push(Light::strip(name, az, el, span * 2.0, span * len, span * wid, WINDOW_STRIP_POWER).fixed());
    }
    rig.power(PLATE_LIGHT)
}

/// Renders the scene's beauty passes into `out` with the hero script, as `Scene::render` does
/// (cached by the fingerprint of the script and the parameters, retried once), but without the
/// data passes this plate does not use, and with a cached render copied to the masters folder
/// too under `--masters` (`Scene::render` copies only a fresh one, by `blender::run`). Returns
/// the beauty files, rest key first.
fn render(scene: &Scene, paths: &Paths, out: &Path) -> Result<Vec<PathBuf>> {
    std::fs::create_dir_all(out).map_err(|e| io_err(out, e))?;
    let script = script()?;
    let source = script.as_str();
    let params = scene.to_json(out);
    let text = serde_json::to_string(&params).map_err(|e| tool_err("faraday_mandala", e.to_string()))?;
    let fp = crate::ledger::fingerprint(&[source.as_bytes(), crate::recipes::PRELUDE.as_bytes(), text.as_bytes()]);
    let fp_path = out.join(".fp");
    let n = if scene.passes.swing { 1 + scene.swing.len() } else { 1 };
    let beauty: Vec<PathBuf> = (0..n).map(|i| out.join(format!("beauty_{i}.png"))).collect();
    let fresh = std::fs::read_to_string(&fp_path).is_ok_and(|s| s.trim() == fp) && beauty.iter().all(|p| p.is_file());
    let name = format!("hero_{}", scene.name);
    if fresh {
        println!("  {name}: cached");
        if let Some(m) = &paths.masters {
            let copied = crate::lane::sink_dir(m, &name, out)?;
            println!("  masters: {copied} file(s) from {name} copied to {}", m.display());
        }
    } else {
        println!("  blender {name}");
        if let Err(first) = crate::blender::run(paths, &name, source, &params) {
            eprintln!("  {name}: retrying once after: {first}");
            std::thread::sleep(std::time::Duration::from_secs(20));
            crate::blender::run(paths, &name, source, &params)?;
        }
        std::fs::write(&fp_path, &fp).map_err(|e| io_err(&fp_path, e))?;
    }
    Ok(beauty)
}

/// The hero script with [`BPY_MATERIALS`] added before it builds the scene.
fn script() -> Result<String> {
    let hero = crate::hero::bpy::HERO;
    if hero.matches(HERO_ANCHOR).count() != 1 {
        return Err(tool_err(
            "faraday_mandala",
            "the hero bpy changed: the point where the recipe adds its materials is gone",
        ));
    }
    Ok(hero.replacen(HERO_ANCHOR, &format!("{BPY_MATERIALS}\n{HERO_ANCHOR}"), 1))
}

/// A prompt on one line, for the ledger.
fn squash(s: &str) -> String {
    s.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// The key azimuth (degrees) of beauty pass `i` of `scene`.
fn key_azimuth(scene: &Scene, i: usize) -> f32 {
    if i == 0 {
        SWING[0]
    } else {
        scene.swing.get(i - 1).copied().unwrap_or(SWING[0])
    }
}

/// The 95th percentile of relative luminance (linear) over the pixels of `im` whose alpha is at
/// least one half (0 when there are none).
fn brightness_p95(im: &Img) -> f32 {
    let mut all: Vec<f32> = Vec::new();
    for y in 0..im.h {
        for x in 0..im.w {
            if im.c > 3 && im.get(x, y, 3) < 0.5 {
                continue;
            }
            let ch = |c: usize| img::srgb_decode(im.get(x, y, c.min(im.c - 1)));
            all.push(0.2126 * ch(0) + 0.7152 * ch(1) + 0.0722 * ch(2));
        }
    }
    if all.is_empty() {
        return 0.0;
    }
    all.sort_by(f32::total_cmp);
    let i = ((all.len() - 1) as f32 * 0.95).round() as usize;
    all[i.min(all.len() - 1)]
}

/// Writes a `<job>_<stem>_preview.png` (at most 1024 px wide, flattened on black) for every
/// master into `dir`, and into the masters folder (`--masters`, else this dash's Drive folder
/// when it is mounted). Returns how many were written.
fn write_previews(masters: Option<&Path>, list: &[(PathBuf, String)], dir: &Path) -> Result<usize> {
    std::fs::create_dir_all(dir).map_err(|e| io_err(dir, e))?;
    let drive = masters
        .map(Path::to_path_buf)
        .or_else(|| crate::lane::masters_dir(MASTERS_SUB).ok());
    let mut n = 0;
    for (path, _) in list {
        let Ok(src) = img::load(path) else {
            continue;
        };
        let scale = (1024.0 / src.w.max(1) as f32).min(1.0);
        let (w, h) = (
            ((src.w as f32 * scale).round() as usize).max(1),
            ((src.h as f32 * scale).round() as usize).max(1),
        );
        let small = src.resize(w, h, false);
        let flat = Img::from_fn(w, h, 3, |x, y| {
            let a = if small.c > 3 { small.get(x, y, 3) } else { 1.0 };
            let ch = |c: usize| small.get(x, y, c.min(small.c - 1)) * a;
            [ch(0), ch(1), ch(2), 1.0]
        });
        let stem = path
            .file_stem()
            .map_or_else(|| "master".into(), |s| s.to_string_lossy().to_string());
        let job = path
            .parent()
            .and_then(Path::file_name)
            .map_or_else(String::new, |s| format!("{}_", s.to_string_lossy()));
        let name = format!("{job}{stem}_preview.png");
        img::save_png(&flat, &dir.join(&name), false, true)?;
        if let Some(d) = &drive {
            if let Err(e) = std::fs::copy(dir.join(&name), d.join(&name)) {
                eprintln!("  preview {name} not copied to Drive: {e}");
            }
        }
        n += 1;
    }
    Ok(n)
}

/// A path's file name.
fn file_name(p: &Path) -> String {
    p.file_name()
        .map_or_else(String::new, |s| s.to_string_lossy().to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The cockpit envelope, local px: x −720..720, y −320..240.
    const ENVELOPE: [f32; 4] = [-720.0, -320.0, 720.0, 240.0];

    #[test]
    fn every_part_sits_inside_the_frame_and_the_frame_inside_the_cockpit_envelope() {
        let [x0, y0, x1, y1] = FRAME;
        assert!(x0 >= ENVELOPE[0] && y0 >= ENVELOPE[1] && x1 <= ENVELOPE[2] && y1 <= ENVELOPE[3]);
        for i in 0..LAMPS {
            let [cx, cy] = lamp_centre(i);
            // The collar is a cylinder at the cap's radius, so the cap's radius is the reach.
            assert!(cx - LAMP_R > x0 && cx + LAMP_R < x1, "lamp {i} x {cx}");
            assert!(cy - LAMP_R >= y0 && cy + LAMP_R < y1, "lamp {i} y {cy}");
        }
        for [px, py] in crown_outline().points {
            assert!(px > x0 && px < x1 && py >= y0 && py < y1, "crown point {px},{py}");
        }
        assert!(
            POD[0] + POD[1] * 0.5 < x1 && POD[2] * 0.5 < y1,
            "the pods fit the frame"
        );
        let r = CHANNEL.1;
        assert!(-r >= y0 && r <= y1 && -r > x0 && r < x1, "the channel fits the frame");
        let (pw, ph) = (POD[0] + POD[1] * 0.5, POD[2] * 0.5);
        assert!(-pw > x0 && pw < x1 && -ph > y0 && ph < y1, "the pods fit the frame");
    }

    #[test]
    fn the_rings_nest_and_the_crown_matches_the_board() {
        assert!(METAL_R + LIP_W < CHANNEL.0);
        assert!(CHANNEL.0 < BAND.0 && BAND.1 < CHANNEL.1);
        // Board v14: the crown arc R 298, lamp 1 at −146° (4K 1673, 1668), lamp 6 straight up.
        let [x, y] = lamp_centre(0);
        assert!(
            (x + 1920.0 - 1672.95).abs() < 0.1 && (y + 1835.0 - 1668.4).abs() < 0.1,
            "{x},{y}"
        );
        let [x, y] = lamp_centre(5);
        assert!(x.abs() < 1e-3 && (y + CROWN_R).abs() < 1e-3);
        // The scale numerals (R 264, cap 20) stay inside the crown track.
        const { assert!(264.0 + 10.0 < CROWN_R - CROWN_W * 0.5) };
        // The windows sit inside the pods with the bezel round them.
        const { assert!(WINDOW[1] + 2.0 * BEZEL_MARGIN < POD[1] && WINDOW[2] + 2.0 * BEZEL_MARGIN < POD[2]) };
        // The necks reach from the channel into the pods.
        const { assert!(NECK[0] - NECK[1] * 0.5 < CHANNEL.1 && NECK[0] + NECK[1] * 0.5 > POD[0] - POD[1] * 0.5) };
    }

    #[test]
    fn the_scene_renders_the_swing_with_smoked_lenses_pods_and_the_grain_light() {
        let s = hardware_scene(Path::new("grain.png"));
        assert_eq!(s.rigs().len(), SWING.len());
        assert_eq!(s.parts.len(), 3 + 10 + 1 + 2 * LAMPS);
        let text = s.to_json(Path::new("out")).to_string();
        assert!(text.contains("fm_lamp_lens") && text.contains("fm_opal") && text.contains("fm_window"));
        assert!(!text.contains("leather"), "the diffuser is no longer leather");
        assert!(text.contains("lip_strip") && text.contains("grain_soft"));
        // Both windows keep their own strip in every swing pass (G16).
        for name in ["window_strip_l", "window_strip"] {
            let az: Vec<f32> = s
                .rigs()
                .iter()
                .filter_map(|r| r.lights.iter().find(|l| l.name == name).map(|l| l.az))
                .collect();
            assert_eq!(az.len(), SWING.len(), "{name}");
            assert!(az.iter().all(|&a| (a - az[0]).abs() < 1e-4), "{name} turned: {az:?}");
        }
        // Every lens sits in its bezel inside the lamp's radius, with a chamfer of at least 1 px
        // (v19 Check 4), and the runtime plates roll their highlights off under 0.35.
        let b = lens_bezel();
        assert!((b.r_out - LAMP_R).abs() < 1e-6 && b.r_in > LAMP_R * 0.75);
        assert!(b.chamfer_in >= 1.0 && b.chamfer_in <= (b.r_out - b.r_in) * 0.45 + 1e-6);
        assert!(text.contains("fm_lamp_chamfer"));
        assert!(HIGHLIGHT_CAP.0 < HIGHLIGHT_CAP.1 && HIGHLIGHT_CAP.1 < 0.35);
        // The neck joints follow the channel's wall: every point between R 240 and 243.
        for sx in [-1.0_f32, 1.0] {
            for [x, y] in joint_outline(sx).points {
                let r = x.hypot(y);
                assert!(r > CHANNEL.1 - 1e-3 && r < CHANNEL.1 + NECK_JOINT_W + 1e-3, "r {r}");
                assert!(x * sx > 0.0 && y.abs() <= NECK[2] * 0.5 + 1e-3);
            }
        }
        assert!(
            text.contains("fm_opal_frost") && text.contains("grain.png"),
            "the opal takes the ComfyUI grain"
        );
    }

    #[test]
    fn the_opal_grain_comes_from_comfyui_clear_of_the_seam_cross() {
        // The ring's reach in the patch stays inside one quadrant: clear of the band round
        // the centre lines (8% of the tile) and of the edge blend (4%).
        let reach = BAND.1 / OPAL_TILE;
        assert!(OPAL_AT - reach > 0.04 && OPAL_AT + reach < 0.5 - 0.08, "reach {reach}");
        // The material builder is added once, before the hero script builds the materials.
        let s = script().unwrap_or_default();
        assert_eq!(s.matches("BUILDERS['fm_opal_frost']").count(), 1);
        // The crown's origin moves to the dish's centre once, before the parts are built.
        assert_eq!(s.matches("_fm_build_extrude = build_extrude").count(), 1);
        assert!(s.find("_fm_build_extrude = build_extrude") < s.find(HERO_ANCHOR));
        assert!(s.find("def mat_fm_opal_frost") < s.find(HERO_ANCHOR));
        // The prompt names the finish, and the negative keeps out the old frost's folds.
        let p = OPAL_ETCH.prompt.to_ascii_lowercase();
        assert!(p.contains("etched") && p.contains("seamless") && !p.contains("fold"));
        assert!(OPAL_ETCH.negative.contains("folds") && OPAL_ETCH.negative.contains("swirls"));
        assert!(texture::COOKBOOK.iter().all(|r| r.seed != OPAL_ETCH.seed) && OPAL_ETCH.seed != 73_211);
    }
}
