//! GlyphDotMatrix's bespoke assets (`assets/clusters/glyph_dot_matrix/`, ledger
//! `assets/clusters/glyph_dot_matrix/ASSETS.md`): the rendered hardware the dash's procedural
//! light sits in (spec "Phase 6 assets", corrected 2026-12-08; RESEARCH §11.7). Every part is
//! rendered unlit: the dash draws the lit dots, dice and lenses on top with the kit, so a lit
//! segment is never baked into a texture.
//!
//! - **Ceramic and epoxy grain (ComfyUI, SDXL + 4x-UltraSharp):** macros of fired plum alumina
//!   ceramic and of matte moulded black epoxy, made seamless and high-passed. Build inputs only:
//!   Blender reads them as roughness and micro bump.
//! - **Filter sheet (ComfyUI, SDXL + 4x-UltraSharp):** a macro of a smoked polycarbonate
//!   contrast-filter sheet, made seamless, high-passed and mapped to a 94–100% modulation. The
//!   dash tiles it over the whole display window, so the filter reads as a real sheet.
//! - **HDSP package (Blender, Cycles):** the 4-character HDSP-2000-class speed package: a plum
//!   ceramic carrier, a dark cavity floor, 140 square dice on gold pads, gold bond wires, a
//!   driver die between the characters of each pair, and a glass lid over it all.
//! - **Gear module (Blender):** the single-character 5×7 epoxy module with 35 lens wells and
//!   flat grey diffused lenses (TA07/TA12 class), in a raised moulded bezel frame with a deep
//!   bevel (v2, board r7: the first build's housing read as a flat slab).
//! - **Bar strip (Blender):** the 64×3 rev bar in eight moulded modules, with its own brake row.
//!
//! Each part is rendered top-down and orthographic at 2 px per 4K px, once per key-light azimuth
//! (−160° and −110°, the same swing as the Retro family's other plates; the dash blends the two
//! with lateral G), with a transparent film. The geometry is the reviewed board, round 7
//! (2026-12-16, `D:\FH6\dashes\glyph_dot_matrix\boards\r7\`; r5 and r6 had a lamp strip, now
//! gone): if the build thread moves a part, it changes the numbers here and re-runs the set.
//!
//! `cargo run --release -p asset-forge -- --masters glyph_dot_matrix build --set glyph_dot_matrix`.
//! The SDXL renders are cached in the forge scratch by their fingerprints; the Blender renders are
//! re-run on every build. The files are written straight to the cluster's folder with its own
//! ledger, so the shared `assets/ASSETS.md` is not touched. A cockpit preview with every part at
//! its board position is written to the scratch folder (`preview_cockpit.png`) for review.
use crate::blender;
use crate::comfy::{self, Comfy};
use crate::ctx::Ctx;
use crate::error::{io_err, tool_err, Result};
use crate::img::{self, Img};
use crate::ledger::fingerprint;
use serde_json::{json, Map};
use std::fmt::Write as _;
use std::path::Path;
use std::time::Duration;

/// Output folder (repo-relative).
const DIR: &str = "assets/clusters/glyph_dot_matrix";
/// Render scale: image px per 4K local px.
const SCALE: f32 = 2.0;
/// Key-light azimuths (degrees, screen convention: clockwise from 3 o'clock, y down).
const LIGHTS: [(&str, f32); 2] = [("l160", -160.0), ("l110", -110.0)];
/// Margin round each part in the render (4K local px).
const MARGIN: f32 = 6.0;
/// Blender seed.
const BLENDER_SEED: u64 = 2101;
/// Cycles samples per render.
const SAMPLES: u32 = 128;

/// One rendered part: its Blender kind, its bounds and its top-left on the 4K cockpit board.
struct PartSpec {
    name: &'static str,
    /// Width and height (4K local px).
    size: (f32, f32),
    /// Top-left on the 3840x2160 board (round 7).
    at: (f32, f32),
    /// What the dash uses it for (the ledger's last column).
    use_: &'static str,
}

const PARTS: [PartSpec; 3] = [
    PartSpec {
        name: "hdsp_package",
        size: (376.0, 160.0),
        at: (2036.0, 1700.0),
        use_: "the speed package under the procedural lit dice (4 characters, 5×7 dice on a 14 px pitch)",
    },
    PartSpec {
        name: "gear_module",
        size: (216.0, 288.0),
        at: (1812.0, 1600.0),
        use_: "the gear's 5×7 epoxy module under the procedural lit lenses (30 px pitch, 24 px lenses)",
    },
    PartSpec {
        name: "bar_strip",
        size: (1180.0, 94.0),
        at: (1330.0, 1922.0),
        use_: "the 64×3 rev bar's eight modules and the brake row under the procedural lit lenses (18 px pitch, 14 px lenses)",
    },
];

/// The ceramic grain: a material only, never an object (SDXL draws whatever the prompt names).
const CERAMIC_PROMPT: &str = "extreme macro photograph of matte fired alumina ceramic surface, fine sintered powdery grain, tiny pores, flat even lighting, monochrome grey, seamless surface texture, ultra detailed";
const EPOXY_PROMPT: &str = "extreme macro photograph of matte black moulded epoxy plastic surface, fine spark eroded mould texture, uniform micro stipple, flat even lighting, monochrome grey, seamless surface texture, ultra detailed";
const FILTER_PROMPT: &str = "macro photograph of fine matte dark smoked polycarbonate filter sheet, subtle frosted micro grain, faint flow lines, flat top-down view, even diffuse light, monochrome grey, seamless tileable texture, ultra detailed";
const GRAIN_NEGATIVE: &str = "text, letters, numbers, digits, dots, grid, LED, pixels, watermark, logo, frame, border, vignette, gradient, shadow, scratches, objects, people, lowres, blurry, jpeg artifacts, color";
const CERAMIC_SEED: u64 = 2102;
const EPOXY_SEED: u64 = 2103;
const FILTER_SEED: u64 = 2104;
/// Grain texture size (a build input).
const GRAIN_SIZE: usize = 1024;
/// Shipped filter sheet size (tiled at about 96 local px in the dash).
const FILTER_SIZE: usize = 1024;
/// Display-level range of the filter modulation (darkest grain .. brightest).
const FILTER_RANGE: (f32, f32) = (0.94, 1.0);

/// The four parts. Params: `kind` (one of the part names), `w`, `h` (bounds, 4K local px),
/// `margin`, `scale`, `samples`, `prefix`, `lights` (list of `[name, azimuth_deg]`), `ceramic`,
/// `epoxy` (paths of the ComfyUI grains, or empty for procedural noise). One Blender unit is one
/// 4K px; the part's centre is the origin, y up.
pub const PART: &str = r#"
sc = reset()
gpu_cycles(sc, samples=ARGS.get('samples', 128), denoise=True, bounces=8)
sc.render.film_transparent = True
view(sc, 'Standard')
KIND = ARGS['kind']
W, H = float(ARGS['w']), float(ARGS['h'])
MARGIN, S = float(ARGS['margin']), float(ARGS['scale'])

def P(x, y):
    # Board coordinates (top-left origin, y down) -> Blender (centre origin, y up).
    return (x - W * 0.5, -(y - H * 0.5))

def grain_tex(NT, key, scale):
    tc = node(NT, 'ShaderNodeTexCoord')
    mp = node(NT, 'ShaderNodeMapping')
    mp.inputs['Scale'].default_value = (scale, scale, scale)
    lk(NT, tc.outputs['Object'], mp.inputs['Vector'])
    if ARGS.get(key):
        tex = node(NT, 'ShaderNodeTexImage')
        tex.image = bpy.data.images.load(ARGS[key], check_existing=True)
        tex.image.colorspace_settings.name = 'Non-Color'
        tex.extension = 'REPEAT'
        lk(NT, mp.outputs[0], tex.inputs['Vector'])
        return tex.outputs['Color']
    nz = node(NT, 'ShaderNodeTexNoise')
    nz.inputs['Scale'].default_value = 40.0
    nz.inputs['Detail'].default_value = 10.0
    lk(NT, mp.outputs[0], nz.inputs['Vector'])
    return nz.outputs['Fac']

def grained(name, base, rough, key, metallic=0.0, bump=0.06, scale=0.03):
    m, NT = new_mat(name)
    b = node(NT, 'ShaderNodeBsdfPrincipled')
    b.inputs['Base Color'].default_value = base + (1.0,)
    b.inputs['Metallic'].default_value = metallic
    fac = grain_tex(NT, key, scale)
    mr = node(NT, 'ShaderNodeMapRange')
    mr.inputs['To Min'].default_value = rough[0]
    mr.inputs['To Max'].default_value = rough[1]
    lk(NT, fac, mr.inputs['Value'])
    lk(NT, mr.outputs['Result'], b.inputs['Roughness'])
    bp = node(NT, 'ShaderNodeBump')
    bp.inputs['Strength'].default_value = bump
    bp.inputs['Distance'].default_value = 0.05
    lk(NT, fac, bp.inputs['Height'])
    lk(NT, bp.outputs['Normal'], b.inputs['Normal'])
    out = node(NT, 'ShaderNodeOutputMaterial')
    lk(NT, b.outputs[0], out.inputs['Surface'])
    return m

def plain(name, base, rough, metallic=0.0, coat=0.0):
    m, NT = new_mat(name)
    b = node(NT, 'ShaderNodeBsdfPrincipled')
    b.inputs['Base Color'].default_value = base + (1.0,)
    b.inputs['Metallic'].default_value = metallic
    b.inputs['Roughness'].default_value = rough
    if coat > 0.0:
        try:
            b.inputs['Coat Weight'].default_value = coat
            b.inputs['Coat Roughness'].default_value = 0.08
        except Exception:
            pass
    out = node(NT, 'ShaderNodeOutputMaterial')
    lk(NT, b.outputs[0], out.inputs['Surface'])
    return m

def glass(name, tint, rough):
    m, NT = new_mat(name)
    b = node(NT, 'ShaderNodeBsdfPrincipled')
    b.inputs['Base Color'].default_value = tint + (1.0,)
    b.inputs['Roughness'].default_value = rough
    b.inputs['IOR'].default_value = 1.5
    try:
        b.inputs['Transmission Weight'].default_value = 1.0
    except Exception:
        b.inputs['Transmission'].default_value = 1.0
    out = node(NT, 'ShaderNodeOutputMaterial')
    lk(NT, b.outputs[0], out.inputs['Surface'])
    return m

def slab(name, x, y, w, h, r, z0, thick, bevel, mat):
    # A rounded slab whose top-left on the board is (x, y), from z0 up by thick.
    ob = plate_mesh(name, outline('rrect', w, h, r, segs=12), thick, bevel, segs=4)
    cx, cy = P(x + w * 0.5, y + h * 0.5)
    ob.location = (cx, cy, z0)
    ob.data.materials.append(mat)
    return ob

def disc(name, cx, cy, d, z0, thick, bevel, mat):
    ob = plate_mesh(name, outline('ellipse', d, d, segs=16), thick, bevel, segs=4, profile=0.7)
    bx, by = P(cx, cy)
    ob.location = (bx, by, z0)
    ob.data.materials.append(mat)
    return ob

def drill(target, holes, depth):
    # Cuts round wells (cx, cy, d) into target, from its top down by depth, in one boolean.
    bpy.context.view_layer.update()
    bm = bmesh.new()
    top = target.location.z + target.dimensions.z
    for (cx, cy, d) in holes:
        bx, by = P(cx, cy)
        res = bmesh.ops.create_cone(bm, cap_ends=True, cap_tris=False, segments=48,
                                    radius1=d * 0.5, radius2=d * 0.5, depth=depth + 2.0)
        bmesh.ops.translate(bm, vec=(bx, by, top - depth * 0.5 + 1.0), verts=res['verts'])
    cutter = mesh_obj(target.name + '_cutter', bm)
    mod = target.modifiers.new('wells', 'BOOLEAN')
    mod.operation = 'DIFFERENCE'
    mod.solver = 'EXACT'
    mod.object = cutter
    # Bake the boolean without an operator (no UI context in a background run).
    dg = bpy.context.evaluated_depsgraph_get()
    me = bpy.data.meshes.new_from_object(target.evaluated_get(dg))
    target.modifiers.clear()
    target.data = me
    bpy.data.objects.remove(cutter, do_unlink=True)

def wires(name, spans, z0, lift, radius, mat):
    # Gold bond wires: each span (x0, y0, x1, y1) is an arch from z0 rising by lift.
    cd = bpy.data.curves.new(name, 'CURVE')
    cd.dimensions = '3D'
    cd.bevel_depth = radius
    cd.bevel_resolution = 3
    for (x0, y0, x1, y1) in spans:
        sp = cd.splines.new('POLY')
        n = 10
        sp.points.add(n - 1)
        for i in range(n):
            t = i / (n - 1)
            bx, by = P(x0 + (x1 - x0) * t, y0 + (y1 - y0) * t)
            sp.points[i].co = (bx, by, z0 + lift * 4.0 * t * (1.0 - t), 1.0)
    ob = bpy.data.objects.new(name, cd)
    link(ob)
    cd.materials.append(mat)
    return ob

EPOXY = grained('epoxy', (0.018, 0.018, 0.020), (0.55, 0.78), 'epoxy', bump=0.08)
WELL = plain('well', (0.006, 0.006, 0.007), 0.7)
LENS = plain('lens_diffused', (0.028, 0.028, 0.030), 0.5, coat=0.6)
CERAMIC = grained('ceramic', (0.050, 0.030, 0.055), (0.42, 0.62), 'ceramic', bump=0.05)
FLOOR = grained('cavity', (0.014, 0.011, 0.018), (0.55, 0.75), 'ceramic', bump=0.03, scale=0.05)
GOLD = plain('gold', (0.42, 0.30, 0.14), 0.42, metallic=1.0)
DPAD = plain('die_pad', (0.12, 0.09, 0.045), 0.55, metallic=1.0)
DIE = plain('led_die', (0.016, 0.014, 0.010), 0.3)
SILICON = plain('silicon', (0.045, 0.050, 0.058), 0.18, metallic=0.35)
LID = glass('lid', (0.90, 0.90, 0.92), 0.015)

if KIND == 'hdsp_package':
    # HDSP-2000-class: ceramic carrier, cavity floor, gold pads, dice, wires, drivers, glass lid.
    p, die, cw, dg, pg = 14.0, 11.5, 70.0, 22.0, 24.0
    X = [14.0, 14.0 + cw + dg, 14.0 + 2 * cw + dg + pg, 14.0 + 3 * cw + 2 * dg + pg]
    top = 38.0
    slab('carrier', 0.0, 0.0, W, H, 6.0, 0.0, 6.0, 1.2, CERAMIC)
    slab('cavity', 5.0, 5.0, W - 10.0, H - 10.0, 4.0, 6.0, 0.4, 0.0, FLOOR)
    # The ceramic wall round the cavity that carries the lid.
    for (wx, wy, ww, wh) in ((0.0, 0.0, W, 5.0), (0.0, H - 5.0, W, 5.0), (0.0, 0.0, 5.0, H), (W - 5.0, 0.0, 5.0, H)):
        slab('wall_%d_%d' % (wx, wy), wx, wy, ww, wh, 1.0, 6.0, 8.0, 0.6, CERAMIC)
    spans = []
    for i in range(4):
        for c in range(5):
            px = X[i] + c * p + p * 0.5
            slab('pad_t%d_%d' % (i, c), px - 3.0, 14.0, 6.0, 9.0, 0.6, 6.4, 0.25, 0.0, GOLD)
            slab('pad_b%d_%d' % (i, c), px - 3.0, H - 23.0, 6.0, 9.0, 0.6, 6.4, 0.25, 0.0, GOLD)
            spans.append((px, 20.0, px + 2.0, top - 4.0))
            spans.append((px, H - 17.0, px + 2.0, top + 6 * p + 4.0))
        for r in range(7):
            for c in range(5):
                dx, dy = X[i] + c * p + p * 0.5, top + r * p
                slab('dpad%d_%d_%d' % (i, r, c), dx - die * 0.5 - 1.0, dy - die * 0.5 - 1.0, die + 2.0, die + 2.0, 0.8, 6.4, 0.25, 0.0, DPAD)
                slab('die%d_%d_%d' % (i, r, c), dx - die * 0.5, dy - die * 0.5, die, die, 0.6, 6.65, 1.0, 0.25, DIE)
    for dx in (X[0] + cw + 1.0, X[2] + cw + 1.0):
        slab('driver_%d' % int(dx), dx, top - 2.0, 20.0, 7 * p, 1.0, 6.4, 1.2, 0.3, SILICON)
        for k in range(7):
            spans.append((dx, top + 4.0 + k * p, dx - 6.0, top + 8.0 + k * p))
            spans.append((dx + 20.0, top + 4.0 + k * p, dx + 26.0, top + 8.0 + k * p))
    wires('bond_wires', spans, 6.7, 4.0, 0.45, GOLD)
    slab('lid', 5.0, 5.0, W - 10.0, H - 10.0, 4.0, 14.0, 1.6, 0.6, LID)
elif KIND == 'gear_module':
    # v2: a deeper outer bevel, and a raised moulded bezel frame round the lens face (8 px wide,
    # 5 px proud of it), so the module reads as a moulded part, not a flat slab.
    body = slab('body', 0.0, 0.0, W, H, 6.0, 0.0, 10.0, 3.2, EPOXY)
    face = slab('face', 8.0, 8.0, W - 16.0, H - 16.0, 3.0, 10.0, 1.0, 0.4, EPOXY)
    for (fx, fy, fw, fh) in ((0.0, 0.0, W, 8.0), (0.0, H - 8.0, W, 8.0), (0.0, 0.0, 8.0, H), (W - 8.0, 0.0, 8.0, H)):
        slab('frame_%d_%d' % (fx, fy), fx, fy, fw, fh, 2.0, 10.0, 5.0, 1.6, EPOXY)
    holes = [(48.0 + c * 30.0, 54.0 + r * 30.0, 27.0) for r in range(7) for c in range(5)]
    drill(face, holes, 3.0)
    drill(body, holes, 3.0)
    for (cx, cy, _) in holes:
        disc('well_%d_%d' % (cx, cy), cx, cy, 27.0, 7.0, 0.2, 0.0, WELL)
        disc('lens_%d_%d' % (cx, cy), cx, cy, 24.0, 7.2, 1.6, 0.9, LENS)
elif KIND == 'bar_strip':
    holes = []
    for m in range(8):
        x0 = 7.0 + m * 144.0
        if m == 0:
            x0 = 0.0
        x1 = 7.0 + (m + 1) * 144.0 - 1.0 if m < 7 else W
        mod = slab('module_%d' % m, x0, 0.0, x1 - x0, 70.0, 3.0, 0.0, 7.0, 1.0, EPOXY)
        mh = []
        for k in range(64):
            cx = 16.0 + 18.0 * k
            if x0 <= cx < x1:
                mh += [(cx, y, 16.0) for y in (20.0, 38.0, 56.0)]
        drill(mod, mh, 2.5)
        holes += mh
    brake = slab('brake_rail', 0.0, 72.0, W, 22.0, 3.0, 0.0, 7.0, 1.0, EPOXY)
    bh = [(16.0 + 18.0 * k, 83.0, 16.0) for k in range(64)]
    drill(brake, bh, 2.5)
    holes += bh
    for (cx, cy, _) in holes:
        disc('well_%d_%d' % (cx, cy), cx, cy, 16.0, 4.5, 0.2, 0.0, WELL)
        disc('lens_%d_%d' % (cx, cy), cx, cy, 14.0, 4.7, 1.2, 0.7, LENS)
else:
    raise SystemExit('unknown kind ' + KIND)

# The gear module takes a brighter world (v2), so its bevel and frame read without zooming.
studio_world(sc, strength=(0.9 if KIND == 'gear_module' else 0.35), rotation=0.0, visible=False)
span_x = W + 2.0 * MARGIN
span_y = H + 2.0 * MARGIN
resolution(sc, round(span_x * S), round(span_y * S))
ortho_cam(sc, span_x, z=80.0, clip_end=200.0)
key = None
for (name, az) in ARGS['lights']:
    if key is not None:
        bpy.data.objects.remove(key, do_unlink=True)
    # Screen azimuth (y down) -> Blender (y up); the light sits 30 deg above the plane at a
    # distance that scales with the part, with the energy scaled to keep the irradiance equal.
    a = math.radians(az)
    dx, dy2 = math.cos(a), -math.sin(a)
    dist = max(span_x, span_y, 400.0)
    loc = (dx * dist * math.cos(math.radians(30.0)), dy2 * dist * math.cos(math.radians(30.0)), dist * math.sin(math.radians(30.0)))
    key = area_light('key', loc, (0.0, 0.0, 0.0), dist * 0.35, 1.1e7 * (dist / 1424.0) ** 2)
    save(sc, os.path.join(OUT, '%s_%s.png' % (ARGS['prefix'], name)), depth='8', mode='RGBA')
done()
"#;

/// Runs the SDXL plate workflow for `prompt`, cached in `scratch` under `name` by its
/// fingerprint (workflow, prompts and seed), and returns the raw image.
fn sdxl_cached(ctx: &Ctx, scratch: &Path, name: &str, prompt: &str, negative: &str, seed: u64) -> Result<Img> {
    let wf_path = ctx.paths.forge_dir().join("workflows").join("sdxl_plate.json");
    let workflow = String::from_utf8_lossy(&crate::ctx::read(&wf_path)?).to_string();
    let gen_fp = fingerprint(&[
        workflow.as_bytes(),
        prompt.as_bytes(),
        negative.as_bytes(),
        &seed.to_le_bytes(),
    ]);
    let raw_path = scratch.join(format!("{name}_raw.png"));
    let raw_fp_path = raw_path.with_extension("fp");
    let cached = raw_path.exists()
        && std::fs::read_to_string(&raw_fp_path)
            .map(|s| s == gen_fp)
            .unwrap_or(false);
    if !cached {
        println!("  comfyui {name} (SDXL)");
        let c = Comfy::connect(&ctx.paths)?;
        let mut params = Map::new();
        params.insert("prompt".into(), json!(prompt));
        params.insert("negative".into(), json!(negative));
        params.insert("seed".into(), json!(seed));
        params.insert("steps".into(), json!(32));
        params.insert("cfg".into(), json!(6.5));
        params.insert("width".into(), json!(1024));
        params.insert("height".into(), json!(1024));
        params.insert("prefix".into(), json!(format!("fh6_glyph_dot_matrix_{name}")));
        let wf = comfy::patch(&workflow, &params)?;
        let images = c.run(&wf, Duration::from_secs(900))?;
        let bytes = images.first().ok_or_else(|| tool_err("comfyui", "no image"))?;
        img::write_file(&raw_path, bytes)?;
        img::write_file(&raw_fp_path, gen_fp.as_bytes())?;
    }
    Ok(img::load(&raw_path)?.to_channels(3))
}

/// Builds the ComfyUI textures first, then the Blender parts that use the grains, the review
/// preview, and the cluster's ledger.
pub fn build(ctx: &mut Ctx) -> Result<()> {
    let out_dir = ctx.abs(DIR);
    std::fs::create_dir_all(&out_dir).map_err(|e| io_err(&out_dir, e))?;
    let scratch = ctx.scratch("glyph_dot_matrix")?;
    let mut rows = Vec::new();

    // ComfyUI: the filter sheet (shipped) and the two grains (Blender inputs).
    let raw = sdxl_cached(ctx, &scratch, "filter", FILTER_PROMPT, GRAIN_NEGATIVE, FILTER_SEED)?;
    let sheet = modulation(&raw, FILTER_SIZE, FILTER_RANGE);
    let rel = format!("{DIR}/filter_sheet.png");
    let bytes = img::save_png(&sheet, &ctx.abs(&rel), false, true)?;
    rows.push(format!(
        "| `filter_sheet.png` | grey modulation, tileable | {s}x{s} | {} KB | comfyui:workflows/sdxl_plate.json (SDXL base 1.0 + 4x-UltraSharp, dpmpp_2m karras 32 steps cfg 6.5) seed={FILTER_SEED} prompt=\"{FILTER_PROMPT}\" → grey, seamless, high-pass, {}–{} display level, tile seam score {:.2} | CreativeML Open RAIL++-M output (SDXL); MIT (asset-forge) | the smoked contrast filter over the whole display window |",
        bytes / 1024,
        FILTER_RANGE.0,
        FILTER_RANGE.1,
        img::tile_seam_score(&sheet),
        s = FILTER_SIZE
    ));
    let mut grain_notes = Vec::new();
    let mut grain_paths = Vec::new();
    for (name, prompt, seed) in [
        ("ceramic", CERAMIC_PROMPT, CERAMIC_SEED),
        ("epoxy", EPOXY_PROMPT, EPOXY_SEED),
    ] {
        let raw = sdxl_cached(ctx, &scratch, name, prompt, GRAIN_NEGATIVE, seed)?;
        let grain = modulation(&raw, GRAIN_SIZE, (0.0, 1.0));
        let path = scratch.join(format!("{name}_grain.png"));
        img::save_png(&grain, &path, false, true)?;
        grain_notes.push(format!(
            "{name} grain comfyui:workflows/sdxl_plate.json seed={seed} → grey, seamless, high-pass, tile seam score {:.2}",
            img::tile_seam_score(&grain)
        ));
        grain_paths.push(path);
    }
    let grain_note = grain_notes.join("; ");

    // Blender: each part per light; the preview gets the first light's render of each.
    let mut preview = Img::new(3840, 2160, 4);
    for part in &PARTS {
        let (w, h) = part.size;
        let out = scratch.join(part.name);
        let params = json!({
            "out": out.to_string_lossy(),
            "seed": BLENDER_SEED,
            "kind": part.name,
            "w": w, "h": h,
            "margin": MARGIN, "scale": SCALE,
            "samples": SAMPLES,
            "prefix": part.name,
            "ceramic": grain_paths[0].to_string_lossy(),
            "epoxy": grain_paths[1].to_string_lossy(),
            "lights": LIGHTS.iter().map(|(n, a)| json!([n, a])).collect::<Vec<_>>(),
        });
        println!("  blender {}", part.name);
        blender::run(&ctx.paths, &format!("glyph_dot_matrix_{}", part.name), PART, &params)?;
        for (i, (light, az)) in LIGHTS.iter().enumerate() {
            let file = format!("{}_{light}.png", part.name);
            let im = img::load(&out.join(&file))?.to_channels(4);
            let rel = format!("{DIR}/{file}");
            let bytes = img::save_png(&im, &ctx.abs(&rel), false, true)?;
            rows.push(format!(
                "| `{file}` | colour, straight alpha, unlit | {iw}x{ih} | {kb} KB | blender:glyph_dot_matrix::PART kind={kind} size={w}x{h} margin={MARGIN} light={az}° scale={SCALE} samples={SAMPLES} seed={BLENDER_SEED}; {grain_note} | MIT (asset-forge); grains CreativeML Open RAIL++-M output (SDXL) | {use_}; blended with the other light by lateral G |",
                iw = im.w,
                ih = im.h,
                kb = bytes / 1024,
                kind = part.name,
                use_ = part.use_,
            ));
            if i == 0 {
                over(
                    &mut preview,
                    &img::box_down(&im, SCALE as usize),
                    part.at.0 - MARGIN,
                    part.at.1 - MARGIN,
                );
            }
        }
    }
    let preview_path = scratch.join("preview_cockpit.png");
    img::save_png(&preview.to_channels(3), &preview_path, false, true)?;
    println!("  preview {}", preview_path.display());

    // The cluster's own ledger.
    let mut md = String::from(
        "# GlyphDotMatrix assets\n\nBuilt by `cargo run --release -p asset-forge -- --masters glyph_dot_matrix build --set glyph_dot_matrix` (recipe `tools/asset-forge/src/recipes/glyph_dot_matrix.rs`). Every hardware part is unlit: the dash draws the lit dots, dice and lenses with the kit. The dash draws a procedural fallback for each when the file is missing.\n\n| File | Kind | Size | Bytes | Generator (recipe + seed) | Licence | Used for |\n|---|---|---|---|---|---|---|\n",
    );
    let count = rows.len();
    for r in rows {
        let _ = writeln!(md, "{r}");
    }
    let ledger = ctx.abs(&format!("{DIR}/ASSETS.md"));
    img::write_file(&ledger, md.as_bytes())?;
    println!("  wrote {DIR}/ ({count} files + ASSETS.md)");
    Ok(())
}

/// Draws `src` (straight alpha, encoded values) over `dst` with its top-left at (x, y), rounded
/// to whole pixels; pixels outside `dst` are skipped.
fn over(dst: &mut Img, src: &Img, x: f32, y: f32) {
    let (x0, y0) = (x.round() as isize, y.round() as isize);
    for sy in 0..src.h {
        for sx in 0..src.w {
            let (dx, dy) = (x0 + sx as isize, y0 + sy as isize);
            if dx < 0 || dy < 0 || dx as usize >= dst.w || dy as usize >= dst.h {
                continue;
            }
            let (dx, dy) = (dx as usize, dy as usize);
            let a = src.get(sx, sy, 3);
            for ch in 0..3 {
                let v = dst.get(dx, dy, ch) * (1.0 - a) + src.get(sx, sy, ch) * a;
                dst.set(dx, dy, ch, v);
            }
            let da = dst.get(dx, dy, 3);
            dst.set(dx, dy, 3, da + a * (1.0 - da));
        }
    }
}

/// A grey modulation from an SDXL macro: luma, seamless, high-passed (the 1/32-scale blur
/// removes lighting gradients), then the 2nd..98th percentile mapped to `range`.
fn modulation(raw: &Img, n: usize, range: (f32, f32)) -> Img {
    let small = raw.resize(n, n, false);
    let grey = Img::from_fn(n, n, 1, |x, y| {
        let v = img::luma(small.get(x, y, 0), small.get(x, y, 1), small.get(x, y, 2));
        [v, 0.0, 0.0, 0.0]
    });
    let tile = img::make_seamless(&grey, 0.2);
    let low = tile.resize(n / 32, n / 32, true).resize(n, n, true);
    let mut hp: Vec<f32> = (0..n * n).map(|i| tile.data[i] - low.data[i]).collect();
    let mut sorted = hp.clone();
    sorted.sort_by(f32::total_cmp);
    let lo = sorted[(sorted.len() as f32 * 0.02) as usize];
    let hi = sorted[(sorted.len() as f32 * 0.98) as usize];
    let span = (hi - lo).max(1e-4);
    for v in &mut hp {
        let k = ((*v - lo) / span).clamp(0.0, 1.0);
        *v = range.0 + (range.1 - range.0) * k;
    }
    Img::from_fn(n, n, 3, |x, y| {
        let v = hp[y * n + x];
        [v, v, v, 0.0]
    })
}
