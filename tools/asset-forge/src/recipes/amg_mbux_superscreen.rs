//! AMG MBUX Superscreen (`ClusterTheme::AmgMbuxSuperscreen`) bespoke assets,
//! `asset-forge build --set amg_mbux_superscreen`, written to `assets/clusters/amg_mbux_superscreen/`
//! with the cluster's own ledger (`ASSETS.md` there; the shared ledger is not touched).
//!
//! - **Blender, `hardware_l160.png` / `hardware_l110.png`:** the whole cockpit envelope as one
//!   physical object, modelled to the cluster's layout and rendered in Cycles: a black glass pane
//!   with a clear-coated bevelled edge and a ceramic frit band printed round it; under it a
//!   brushed aluminium trim strip holding a frosted acrylic light guide; on the glass a dark
//!   brushed-titanium performance-bar extrusion carrying 40 bevelled glass cells, 11 gloss-black
//!   diamond LED caps in gunmetal bezels, the gunmetal bezel of the gear lens and the rim of the
//!   trail window. Top-down and orthographic at 2 px per local px, downsampled 2:1, once per
//!   key-light azimuth; the cluster blends the two with lateral G and draws every live value on
//!   top.
//! - **Blender, `sheen.png`:** the pane's own reflection of one soft-edged studio softbox
//!   (roughness-blurred, fresnel-weighted), rendered alone over black. The cluster adds it clipped
//!   to the pane and slides it with lateral G.
//! - **ComfyUI, brushed aluminium (`brushed_alu.png`, build input):** a seamless SDXL macro of
//!   brushed aluminium, reduced to luminance and stretched; it drives the roughness and bump of
//!   the trim strip, the bezels and the bar extrusion inside the hardware render.
//! - **ComfyUI, ceramic frit (`frit.png`, build input):** a seamless SDXL macro of a printed frit
//!   dot pattern; thresholded to its brightest dots it drives the colour and roughness of the
//!   frit band inside the hardware render.
//! - **Blender, `gear_lens_l160.png` / `gear_lens_l110.png`:** the Ø260 gear lens as a real
//!   plano-convex sapphire lens, Cycles, top-down and orthographic over a matte black backing,
//!   once per key-light azimuth (−160° and −110°, the virtual light's ±25° swing). What the
//!   camera sees through the dome is black, so each render is the lens's own light only
//!   (softbox crescent, fresnel rim). The cluster adds it over the gear glyph and blends the two
//!   lights with lateral G, so the gear sits *under* real glass.
//! - **Blender, `ego_arrow.glb`:** the ego chevron of the trail map as a faceted, chamfered
//!   delta arrowhead (4.4 × 2.6 × 0.55 m, nose to glTF +Z, Y up, ground at 0), drawn by the kit's
//!   mesh pass in the map's orbit camera and tinted with the brand colour.
//! - **ComfyUI, `lightguide.png`:** a seamless macro of an edge-lit acrylic light guide's
//!   laser-etched extraction dots (SDXL base 1.0 + 4x-UltraSharp), reduced to luminance with the
//!   blacks crushed. The cluster runs it through the lit cells of the performance bar and the
//!   trim strip's light guide, so both read as Mercedes ambient light (extracted dot by dot).
use crate::blender;
use crate::comfy::{self, Comfy};
use crate::ctx::Ctx;
use crate::error::{io_err, tool_err, Result};
use crate::img::{self, Img};
use crate::ledger::fingerprint;
use serde_json::{json, Map};
use std::fmt::Write as _;
use std::time::Duration;

/// Output folder (repo-relative).
const DIR: &str = "assets/clusters/amg_mbux_superscreen";
/// Lens render scale: image px per 4K local px.
const LENS_SCALE: f32 = 2.0;
/// The lens diameter and the render margin (local px; must match `LENS_D` in the cluster).
const LENS_D: f32 = 260.0;
const LENS_MARGIN: f32 = 8.0;
/// Key-light azimuths (degrees, screen convention: clockwise from 3 o'clock, y down).
const LIGHTS: [(&str, f32); 2] = [("l160", -160.0), ("l110", -110.0)];
/// Blender seed.
const BLENDER_SEED: u64 = 9101;
/// sRGB level of the lens render taken back to black (the dome's faint world reflection).
const LENS_BLACK_FLOOR: f32 = 0.03;

/// The light-guide plate.
const GUIDE_PROMPT: &str = "seamless macro photograph of an edge-lit clear acrylic light guide panel, fine regular grid of laser-etched micro dots glowing white, light extraction dot pattern, tiny bright points with soft bloom, pure black background, crisp, ultra detailed";
const GUIDE_NEGATIVE: &str = "text, letters, numbers, watermark, logo, frame, border, vignette, people, face, car, user interface, lowres, blurry, jpeg artifacts, colour, rainbow, lens flare, large blobs";
const GUIDE_SEED: u64 = 9102;
/// Shipped plate size.
const GUIDE_SIZE: usize = 512;

/// The brushed aluminium (build input of the hardware render).
const BRUSHED_PROMPT: &str = "seamless macro photograph of brushed aluminium sheet, fine straight horizontal brushing lines, satin finish, dense parallel micro scratches, even flat lighting, neutral grey metal surface texture, ultra detailed";
const BRUSHED_NEGATIVE: &str = "text, letters, numbers, watermark, logo, frame, border, vignette, gradient, shadow, reflection of objects, scratches in circles, rust, dents, colour, lowres, blurry, jpeg artifacts";
const BRUSHED_SEED: u64 = 9103;
const BRUSHED_SIZE: usize = 1024;

/// The cockpit envelope (local px, anchor-relative, y down): x, y, w, h. Must match the
/// cluster's `COCKPIT` envelope.
const ENVELOPE: [f32; 4] = [-720.0, -320.0, 1440.0, 560.0];
/// Hardware render scale before the 2:1 downsample.
const HW_SCALE: f32 = 2.0;
/// The physical layout (local px), shared with the cluster's `Geom`: centre x, centre y, w, h,
/// corner radius.
const PANE: [f32; 5] = [0.0, -57.0, 1432.0, 522.0, 28.0];
/// Width of the ceramic frit band printed round the pane (local px).
const FRIT_W: f32 = 14.0;
/// The brushed aluminium trim strip under the pane and the acrylic light guide set in it.
const STRIP: [f32; 5] = [0.0, 224.0, 1400.0, 24.0, 6.0];
const GUIDE: [f32; 5] = [0.0, 224.0, 1280.0, 8.0, 4.0];
const BAR: [f32; 5] = [0.0, -233.0, 1152.0, 26.0, 9.0];
/// Bar cells: count, pitch, w, h, radius (centred on `BAR`).
const CELLS: (u32, f32, f32, f32, f32) = (40, 28.0, 24.0, 18.0, 4.0);
/// Diamonds: count, pitch, centre y, bezel half-diagonal, cap half-diagonal.
const DIAMONDS: (u32, f32, f32, f32, f32) = (11, 60.0, -278.0, 17.0, 14.0);
/// Lens: centre x, centre y, inner radius, bezel outer radius.
const LENS: [f32; 4] = [0.0, -64.0, 130.0, 136.0];
/// The trail window (rim outer rect; the black interior is 4 px inside).
const TRAIL: [f32; 5] = [0.0, 134.0, 688.0, 92.0, 12.0];
/// sRGB level of the hardware render taken back to black (the glass's faint world floor).
const HW_BLACK_FLOOR: f32 = 0.035;
/// The sheen emitters: angle (degrees) and per band (offset from the glass centre, width, strength).
const SHEEN_ANGLE: f32 = -8.0;
/// One soft softbox (offset x, width, strength, length, offset y from the pane centre; local px).
const SHEEN_BANDS: [[f32; 5]; 1] = [[-40.0, 640.0, 1.6, 150.0, -175.0]];

/// The ceramic frit plate (build input of the hardware render).
const FRIT_PROMPT: &str = "seamless macro photograph of a black ceramic frit dot pattern printed on automotive glass, regular halftone grid of small matte dots, flat even lighting, grey dots on black, crisp, ultra detailed";
const FRIT_NEGATIVE: &str = "text, letters, numbers, watermark, logo, frame, border, vignette, gradient, shadow, reflections, colour, lowres, blurry, jpeg artifacts, large circles";
const FRIT_SEED: u64 = 9104;
const FRIT_SIZE: usize = 512;

/// The hardware: the envelope's physical parts, rendered per key light. Params: `extent`,
/// `scale`, `trim`, `glass`, `bar`, `cells`, `diamonds`, `lens`, `trail`, `brushed` (texture
/// path), `lights`, `samples`, `key`, `rim`, `world`, `key_el`.
pub const HARDWARE: &str = r#"
sc = reset()
gpu_cycles(sc, samples=int(ARGS.get('samples', 128)), denoise=True, bounces=10)
sc.render.film_transparent = True
view(sc, 'AgX')
P = 0.01
S = float(ARGS['scale'])
BR = ARGS.get('brushed', '')

def X(v):
    return v * P

def Y(v):
    return -v * P

def rr(cx, cy, w, h, r, segs=16):
    return [(X(cx) + x, Y(cy) + y) for (x, y) in outline('rrect', w * P, h * P, r * P, segs=segs)]

def setin(b, names, value):
    for nm in names:
        if nm in b.inputs:
            b.inputs[nm].default_value = value
            return

def principled(name, base, metal=0.0, rough=0.5, ior=1.5, trans=0.0, coat=0.0, spec=None):
    m, nt = new_mat(name)
    b = node(nt, 'ShaderNodeBsdfPrincipled')
    b.inputs['Base Color'].default_value = (base[0], base[1], base[2], 1.0)
    b.inputs['Metallic'].default_value = metal
    b.inputs['Roughness'].default_value = rough
    b.inputs['IOR'].default_value = ior
    setin(b, ('Transmission Weight', 'Transmission'), trans)
    if coat > 0.0:
        setin(b, ('Coat Weight', 'Clearcoat'), coat)
        setin(b, ('Coat Roughness', 'Clearcoat Roughness'), 0.02)
    if spec is not None:
        setin(b, ('Specular IOR Level', 'Specular'), spec)
    o = node(nt, 'ShaderNodeOutputMaterial')
    lk(nt, b.outputs[0], o.inputs['Surface'])
    return m, nt, b

def brushed(name, base, r0, r1, tile_px, bump):
    m, nt, b = principled(name, base, metal=1.0, rough=r0)
    tc = node(nt, 'ShaderNodeTexCoord')
    mp = node(nt, 'ShaderNodeMapping')
    t = tile_px * P
    mp.inputs['Scale'].default_value = (1.0 / t, 1.0 / t, 1.0)
    lk(nt, tc.outputs['Object'], mp.inputs['Vector'])
    if BR and os.path.isfile(BR):
        tx = node(nt, 'ShaderNodeTexImage')
        tx.image = bpy.data.images.load(BR, check_existing=True)
        tx.image.colorspace_settings.name = 'Non-Color'
        tx.extension = 'REPEAT'
        tx.interpolation = 'Cubic'
        lk(nt, mp.outputs[0], tx.inputs['Vector'])
        fac = tx.outputs['Color']
    else:
        log('brushed texture missing, noise fallback')
        mp.inputs['Scale'].default_value = (0.2 / t, 20.0 / t, 1.0)
        nz = node(nt, 'ShaderNodeTexNoise')
        nz.inputs['Scale'].default_value = 4.0
        nz.inputs['Detail'].default_value = 10.0
        lk(nt, mp.outputs[0], nz.inputs['Vector'])
        fac = nz.outputs['Fac']
    mr = node(nt, 'ShaderNodeMapRange')
    mr.inputs['To Min'].default_value = r0
    mr.inputs['To Max'].default_value = r1
    lk(nt, fac, mr.inputs['Value'])
    lk(nt, mr.outputs['Result'], b.inputs['Roughness'])
    bp = node(nt, 'ShaderNodeBump')
    bp.inputs['Strength'].default_value = bump
    bp.inputs['Distance'].default_value = 0.003
    lk(nt, fac, bp.inputs['Height'])
    lk(nt, bp.outputs['Normal'], b.inputs['Normal'])
    return m

def plate(name, pts, thick, bev, z, mat, segs=8):
    ob = plate_mesh(name, pts, thick, bev, segs=segs)
    ob.location.z = z
    ob.data.materials.append(mat)
    return ob

def diamond(cx, cy, r):
    return [(X(cx), Y(cy) - r * P), (X(cx) + r * P, Y(cy)), (X(cx), Y(cy) + r * P), (X(cx) - r * P, Y(cy))]

def ring(name, cx, cy, ro, ri, thick, bev, z, mat, n=256):
    bm = bmesh.new()
    c = Vector((X(cx), Y(cy)))
    def circ(r, h):
        return [bm.verts.new((c.x + r * math.cos(2 * math.pi * i / n), c.y + r * math.sin(2 * math.pi * i / n), h)) for i in range(n)]
    ob0, ot = circ(ro, 0.0), circ(ro, thick)
    ib, it = circ(ri, 0.0), circ(ri, thick)
    for i in range(n):
        j = (i + 1) % n
        bm.faces.new((ot[i], ot[j], it[j], it[i]))
        bm.faces.new((ob0[i], ob0[j], ot[j], ot[i]))
        bm.faces.new((it[i], it[j], ib[j], ib[i]))
        bm.faces.new((ib[i], ib[j], ob0[j], ob0[i]))
    bmesh.ops.recalc_face_normals(bm, faces=bm.faces)
    def rad(v):
        return (v.co.xy - c).length
    top = [e for e in bm.edges if all(abs(v.co.z - thick) < 1e-6 for v in e.verts) and abs(rad(e.verts[0]) - rad(e.verts[1])) < 1e-6]
    bmesh.ops.bevel(bm, geom=top, offset=bev, offset_type='OFFSET', segments=6, profile=0.5, affect='EDGES', clamp_overlap=True)
    ob = mesh_obj(name, bm)
    for f in ob.data.polygons:
        f.use_smooth = True
    ob.location.z = z
    ob.data.materials.append(mat)
    return ob

FR = ARGS.get('frit', '')

def frit_mat():
    # Ceramic frit printed on the glass: the SDXL dot plate drives a dark grey matte print over
    # the glossy black glass, so the border reads as a printed halftone band.
    m, nt, b = principled('frit', (0.0, 0.0, 0.0), rough=0.1, spec=0.3)
    tc = node(nt, 'ShaderNodeTexCoord')
    mp = node(nt, 'ShaderNodeMapping')
    t = 44.0 * P
    mp.inputs['Scale'].default_value = (1.0 / t, 1.0 / t, 1.0)
    lk(nt, tc.outputs['Object'], mp.inputs['Vector'])
    if FR and os.path.isfile(FR):
        tx = node(nt, 'ShaderNodeTexImage')
        tx.image = bpy.data.images.load(FR, check_existing=True)
        tx.image.colorspace_settings.name = 'Non-Color'
        tx.extension = 'REPEAT'
        lk(nt, mp.outputs[0], tx.inputs['Vector'])
        fac = tx.outputs['Color']
    else:
        log('frit texture missing, voronoi fallback')
        vo = node(nt, 'ShaderNodeTexVoronoi')
        vo.inputs['Scale'].default_value = 40.0
        lk(nt, mp.outputs[0], vo.inputs['Vector'])
        fac = vo.outputs['Distance']
    col = node(nt, 'ShaderNodeMapRange')
    col.inputs['From Min'].default_value = 0.62
    col.inputs['From Max'].default_value = 0.85
    col.inputs['To Min'].default_value = 0.0
    col.inputs['To Max'].default_value = float(ARGS.get('frit_level', 0.1))
    lk(nt, fac, col.inputs['Value'])
    lk(nt, col.outputs['Result'], b.inputs['Base Color'])
    ro = node(nt, 'ShaderNodeMapRange')
    ro.inputs['From Min'].default_value = 0.62
    ro.inputs['From Max'].default_value = 0.85
    ro.inputs['To Min'].default_value = 0.08
    ro.inputs['To Max'].default_value = 0.75
    lk(nt, fac, ro.inputs['Value'])
    lk(nt, ro.outputs['Result'], b.inputs['Roughness'])
    return m

def band(name, outer, inner, z, mat):
    # A flat ring between two outlines with the same vertex count.
    bm = bmesh.new()
    vo = [bm.verts.new((x, y, z)) for (x, y) in outer]
    vi = [bm.verts.new((x, y, z)) for (x, y) in inner]
    n = min(len(vo), len(vi))
    for i in range(n):
        j = (i + 1) % n
        bm.faces.new((vo[i], vo[j], vi[j], vi[i]))
    bm.normal_update()
    for f in bm.faces:
        if f.normal.z < 0:
            f.normal_flip()
    ob = mesh_obj(name, bm)
    ob.data.materials.append(mat)
    return ob

alu = brushed('alu', (0.32, 0.325, 0.34), 0.18, 0.38, 240.0, 0.35)
gun = brushed('gunmetal', (0.2, 0.205, 0.215), 0.24, 0.42, 200.0, 0.3)
ti = brushed('titanium', (0.025, 0.026, 0.03), 0.35, 0.6, 180.0, 0.25)
black_glass, _, _ = principled('black_glass', (0.002, 0.002, 0.003), rough=0.05, ior=1.52, coat=1.0)
# The glass's flat face is a near-zero-specular black (the sheen render carries its reflection,
# so the sheet stays OLED black); its bevelled edge is clear-coated glass that catches the light.
glass_face, _, _ = principled('glass_face', (0.0, 0.0, 0.0), rough=0.35, ior=1.52, spec=0.02)
smoke, _, _ = principled('smoke', (0.004, 0.004, 0.005), rough=0.08, ior=1.52, spec=0.1)
clear, _, _ = principled('clear', (0.012, 0.013, 0.016), rough=0.45, ior=1.5, spec=0.04)
acrylic, _, _ = principled('acrylic', (0.012, 0.013, 0.015), rough=0.35, ior=1.49, spec=0.2)
matte, _, _ = principled('matte', (0.0, 0.0, 0.0), rough=1.0, spec=0.0)
frit = frit_mat()

PN, FW, ST, GD, B = ARGS['pane'], float(ARGS['frit_w']), ARGS['strip'], ARGS['guide'], ARGS['bar']
TH = 0.06
gl = plate('glass', rr(*PN, segs=24), TH, 0.016, 0.0, glass_face, segs=8)
gl.data.materials.append(black_glass)
for poly in gl.data.polygons:
    poly.material_index = 1 if poly.use_smooth else 0
band('frit', rr(*PN, segs=24), rr(PN[0], PN[1], PN[2] - 2.0 * FW, PN[3] - 2.0 * FW, PN[4] - FW, segs=24), TH + 0.0005, frit)
plate('trim_strip', rr(*ST, segs=12), TH, 0.022, 0.0, alu, segs=8)
plate('light_guide', rr(*GD, segs=8), 0.004, 0.0015, TH, acrylic, segs=2)
Z0 = TH
plate('bar', rr(*B, segs=10), 0.045, 0.014, Z0, ti, segs=8)
n, pitch, cw, ch, cr = ARGS['cells']
for i in range(int(n)):
    cx = B[0] - pitch * (n - 1) * 0.5 + pitch * i
    plate('cell%02d' % i, rr(cx, B[1], cw, ch, cr, segs=6), 0.022, 0.008, Z0 + 0.045, clear, segs=4)
dn, dp, dy, dbez, dcap = ARGS['diamonds']
for i in range(int(dn)):
    cx = -dp * (dn - 1) * 0.5 + dp * i
    plate('bezel%02d' % i, diamond(cx, dy, dbez), 0.02, 0.007, Z0, gun, segs=4)
    plate('well%02d' % i, diamond(cx, dy, dcap + 0.5), 0.002, 0.0, Z0 + 0.02, matte, segs=1)
    plate('cap%02d' % i, diamond(cx, dy, dcap), 0.035, 0.014, Z0 + 0.022, smoke, segs=6)
lx, ly, lri, lro = ARGS['lens']
ring('lens_bezel', lx, ly, lro * P, lri * P, 0.07, 0.022, Z0, gun)
plate('lens_well', [(X(lx) + x, Y(ly) + y) for (x, y) in outline('ellipse', 2.0 * lri * P, 2.0 * lri * P, segs=64)], 0.002, 0.0, Z0, matte, segs=1)
TR = ARGS['trail']
plate('trail_rim', rr(*TR, segs=12), 0.01, 0.005, Z0, ti, segs=4)
plate('trail_well', rr(TR[0], TR[1], TR[2] - 8.0, TR[3] - 8.0, max(TR[4] - 4.0, 1.0), segs=12), 0.012, 0.0, Z0, matte, segs=1)

studio_world(sc, strength=float(ARGS.get('world', 0.08)), visible=False)
ex = ARGS['extent']
cx, cy = X(ex[0] + ex[2] * 0.5), Y(ex[1] + ex[3] * 0.5)
resolution(sc, round(ex[2] * S), round(ex[3] * S))
ortho_cam(sc, ex[2] * P, center=(cx, cy), z=40.0, clip_end=100.0)
key = None
rim = None
top = None
for (name, az) in ARGS['lights']:
    for o in (key, rim, top):
        if o is not None:
            bpy.data.objects.remove(o, do_unlink=True)
    # Screen azimuth (y down) -> Blender (y up). A long softbox above the plane on the light side,
    # a cool, low strip opposite it, and a wide overhead softbox leaning to the key side that the
    # flat metal faces reflect (the brushed grain shows in its highlight).
    a = math.radians(az)
    dx, dy2 = math.cos(a), -math.sin(a)
    sy = Y(ST[1])
    top = area_light('top', (cx + dx * 2.0, sy - 0.6, 6.0), (cx, sy, 0.0), 24.0, float(ARGS.get('top', 1200.0)), size_y=1.2)
    d = 22.0
    el = math.radians(float(ARGS.get('key_el', 32.0)))
    key = area_light('key', (cx + dx * d * math.cos(el), cy + dy2 * d * math.cos(el), d * math.sin(el)), (cx, cy, 0.0), 14.0, float(ARGS.get('key', 16000.0)), size_y=1.6)
    el2 = math.radians(12.0)
    rim = area_light('rim', (cx - dx * d * math.cos(el2), cy - dy2 * d * math.cos(el2), d * math.sin(el2)), (cx, cy, 0.0), 10.0, float(ARGS.get('rim', 5000.0)), color=(0.62, 0.84, 1.0), size_y=0.8)
    save(sc, os.path.join(OUT, 'hardware_%s.png' % name), depth='16', mode='RGBA')
done()
"#;

/// The sheen: the glass slab alone reflecting a diagonal softbox and a thin strip held above
/// it (invisible to the camera). Params: `glass`, `samples`, `angle`, `bands` (list of
/// `[offset_px, width_px, strength]`), `height`, `rough`.
pub const SHEEN: &str = r#"
sc = reset()
gpu_cycles(sc, samples=int(ARGS.get('samples', 128)), denoise=True, bounces=4)
sc.render.film_transparent = True
view(sc, 'Standard')
P = 0.01
GL = ARGS['glass']
pts = [(GL[0] * P + x, -GL[1] * P + y) for (x, y) in outline('rrect', GL[2] * P, GL[3] * P, GL[4] * P, segs=24)]
g = plate_mesh('glass', pts, 0.05, 0.014, segs=8)
m, nt = new_mat('black_glass')
b = node(nt, 'ShaderNodeBsdfPrincipled')
b.inputs['Base Color'].default_value = (0.0, 0.0, 0.0, 1.0)
b.inputs['Roughness'].default_value = float(ARGS.get('rough', 0.07))
b.inputs['IOR'].default_value = 1.52
for nm in ('Coat Weight', 'Clearcoat'):
    if nm in b.inputs:
        b.inputs[nm].default_value = 1.0
        break
o = node(nt, 'ShaderNodeOutputMaterial')
lk(nt, b.outputs[0], o.inputs['Surface'])
g.data.materials.append(m)
cx, cy = GL[0] * P, -GL[1] * P
ang = math.radians(float(ARGS['angle']))
h = float(ARGS.get('height', 5.0))
for (k, (off, wid, strength, length, yoff)) in enumerate(ARGS['bands']):
    bpy.ops.mesh.primitive_plane_add(size=1.0, location=(cx + off * P, cy - yoff * P, h))
    e = bpy.context.active_object
    e.scale = (wid * P, length * P, 1.0)
    e.rotation_euler = (0.0, 0.0, ang)
    try:
        e.visible_camera = False
        e.visible_shadow = False
    except Exception as ex:
        log('visibility', ex)
    em, ent = new_mat('band%d' % k)
    rgb = node(ent, 'ShaderNodeRGB')
    rgb.outputs[0].default_value = (1.0, 1.0, 1.0, 1.0)
    emn = emission_out(ent, rgb.outputs[0], strength=float(strength))
    # A soft-edged softbox: emission falls off smoothly from the centre to the plane's edge.
    tc = node(ent, 'ShaderNodeTexCoord')
    mp = node(ent, 'ShaderNodeMapping')
    mp.inputs['Location'].default_value = (-1.0, -1.0, 0.0)
    mp.inputs['Scale'].default_value = (2.0, 2.0, 0.0)
    lk(ent, tc.outputs['Generated'], mp.inputs['Vector'])
    ln = node(ent, 'ShaderNodeVectorMath', operation='LENGTH')
    lk(ent, mp.outputs[0], ln.inputs[0])
    fo = node(ent, 'ShaderNodeMapRange', interpolation_type='SMOOTHSTEP')
    fo.inputs['From Min'].default_value = 0.0
    fo.inputs['From Max'].default_value = 1.0
    fo.inputs['To Min'].default_value = float(strength)
    fo.inputs['To Max'].default_value = 0.0
    lk(ent, ln.outputs['Value'], fo.inputs['Value'])
    lk(ent, fo.outputs['Result'], emn.inputs['Strength'])
    e.data.materials.append(em)
studio_world(sc, strength=0.0, visible=False)
resolution(sc, round(GL[2]), round(GL[3]))
ortho_cam(sc, GL[2] * P, center=(cx, cy), z=40.0, clip_end=100.0)
save(sc, os.path.join(OUT, 'sheen.png'), depth='16', mode='RGBA')
done()
"#;

/// The lens: a plano-convex dome over a black backing, rendered per key light. Params: `d`
/// (diameter, units of 100 local px), `sag`, `edge`, `margin`, `scale`, `lights`, `samples`.
pub const GEAR_LENS: &str = r#"
sc = reset()
gpu_cycles(sc, samples=int(ARGS.get('samples', 256)), denoise=True, bounces=16)
try:
    sc.cycles.transmission_bounces = 16
    sc.cycles.caustics_refractive = True
    sc.cycles.caustics_reflective = True
except Exception as e:
    log('caustics', e)
view(sc, 'AgX')
D, SAG, EDGE = float(ARGS['d']), float(ARGS['sag']), float(ARGS['edge'])
R = D * 0.5
RC = (R * R + SAG * SAG) / (2.0 * SAG)
RINGS, SEGS = 64, 192

# The dome: rings from the apex out to the rim, z on the sphere of radius RC, then a short
# ground cylindrical edge and a flat back face.
bm = bmesh.new()
apex = bm.verts.new((0.0, 0.0, EDGE + SAG))
rings = []
for k in range(1, RINGS + 1):
    rho = R * k / RINGS
    z = EDGE + math.sqrt(max(RC * RC - rho * rho, 0.0)) - (RC - SAG)
    rings.append([bm.verts.new((rho * math.cos(2 * math.pi * i / SEGS), rho * math.sin(2 * math.pi * i / SEGS), z)) for i in range(SEGS)])
for i in range(SEGS):
    j = (i + 1) % SEGS
    bm.faces.new((apex, rings[0][i], rings[0][j]))
for k in range(RINGS - 1):
    a, b = rings[k], rings[k + 1]
    for i in range(SEGS):
        j = (i + 1) % SEGS
        bm.faces.new((a[i], b[i], b[j], a[j]))
base = [bm.verts.new((R * math.cos(2 * math.pi * i / SEGS), R * math.sin(2 * math.pi * i / SEGS), 0.0)) for i in range(SEGS)]
top = rings[-1]
for i in range(SEGS):
    j = (i + 1) % SEGS
    bm.faces.new((top[i], base[i], base[j], top[j]))
bm.faces.new(list(reversed(base)))
bmesh.ops.recalc_face_normals(bm, faces=bm.faces)
lens = mesh_obj('lens', bm)
for f in lens.data.polygons:
    f.use_smooth = True

m, nt = new_mat('sapphire')
bsdf = node(nt, 'ShaderNodeBsdfPrincipled')
# Front-surface optics only: a polished sapphire dome over black shows one clean reflection per
# light (no internal bounces ringing the rim).
bsdf.inputs['Base Color'].default_value = (0.0, 0.0, 0.0, 1.0)
bsdf.inputs['Roughness'].default_value = float(ARGS.get('rough', 0.035))
bsdf.inputs['IOR'].default_value = 1.77
out = node(nt, 'ShaderNodeOutputMaterial')
lk(nt, bsdf.outputs[0], out.inputs['Surface'])
lens.data.materials.append(m)

# The matte black backing the lens sits on (what the dome refracts is black).
bpy.ops.mesh.primitive_circle_add(vertices=192, radius=R * 1.001, fill_type='NGON', location=(0.0, 0.0, -0.002))
back = bpy.context.active_object
bm2, nt2 = new_mat('backing')
bb = node(nt2, 'ShaderNodeBsdfPrincipled')
bb.inputs['Base Color'].default_value = (0.0, 0.0, 0.0, 1.0)
bb.inputs['Roughness'].default_value = 1.0
for name in ('Specular IOR Level', 'Specular'):
    try:
        bb.inputs[name].default_value = 0.0
        break
    except Exception:
        pass
bo = node(nt2, 'ShaderNodeOutputMaterial')
lk(nt2, bb.outputs[0], bo.inputs['Surface'])
back.data.materials.append(bm2)

studio_world(sc, strength=float(ARGS.get('world', 0.12)), visible=False)
span = D + 2.0 * float(ARGS['margin'])
S = float(ARGS['scale'])
resolution(sc, round(span * S * 100.0), round(span * S * 100.0))
ortho_cam(sc, span, z=20.0, clip_end=60.0)
def soft_emitter(name, loc, w, h, strength, color):
    # A soft-edged softbox (smoothstep radial falloff) facing the lens, invisible to the camera.
    bpy.ops.mesh.primitive_plane_add(size=1.0, location=loc)
    e = bpy.context.active_object
    e.name = name
    e.scale = (w, h, 1.0)
    e.rotation_euler = (Vector((0.0, 0.0, 0.0)) - Vector(loc)).to_track_quat('Z', 'Y').to_euler()
    try:
        e.visible_camera = False
        e.visible_shadow = False
    except Exception as ex:
        log('visibility', ex)
    em_m, ent = new_mat(name)
    rgb = node(ent, 'ShaderNodeRGB')
    rgb.outputs[0].default_value = (color[0], color[1], color[2], 1.0)
    em = emission_out(ent, rgb.outputs[0], strength=strength)
    tc = node(ent, 'ShaderNodeTexCoord')
    mp = node(ent, 'ShaderNodeMapping')
    mp.inputs['Location'].default_value = (-1.0, -1.0, 0.0)
    mp.inputs['Scale'].default_value = (2.0, 2.0, 0.0)
    lk(ent, tc.outputs['Generated'], mp.inputs['Vector'])
    ln = node(ent, 'ShaderNodeVectorMath', operation='LENGTH')
    lk(ent, mp.outputs[0], ln.inputs[0])
    fo = node(ent, 'ShaderNodeMapRange', interpolation_type='SMOOTHSTEP')
    fo.inputs['To Min'].default_value = strength
    fo.inputs['To Max'].default_value = 0.0
    lk(ent, ln.outputs['Value'], fo.inputs['Value'])
    lk(ent, fo.outputs['Result'], em.inputs['Strength'])
    e.data.materials.append(em_m)
    return e

key = None
rim = None
for (name, az) in ARGS['lights']:
    for o in (key, rim):
        if o is not None:
            bpy.data.objects.remove(o, do_unlink=True)
    # Screen azimuth (y down) -> Blender (y up). The key softbox sits high on the light side, so
    # its reflection lands at about half the radius and crosses the glyph; a cool, low rim kick
    # opposite it lights the fresnel edge.
    a = math.radians(az)
    dx, dy = math.cos(a), -math.sin(a)
    dist = 9.0
    el = math.radians(float(ARGS.get('key_el', 55.0)))
    key = soft_emitter('key', (dx * dist * math.cos(el), dy * dist * math.cos(el), dist * math.sin(el)), 4.0, 2.2, float(ARGS.get('key', 8.0)), (1.0, 1.0, 1.0))
    el2 = math.radians(15.0)
    rim = soft_emitter('rim', (-dx * dist * math.cos(el2), -dy * dist * math.cos(el2), dist * math.sin(el2)), 4.0, 1.2, float(ARGS.get('rim', 3.0)), (0.62, 0.84, 1.0))
    save(sc, os.path.join(OUT, 'gear_lens_%s.png' % name), depth='16', mode='RGBA')
done()
"#;

/// The ego arrow: a faceted, chamfered delta arrowhead exported as binary glTF in the kit's
/// convention (Y up, nose to +Z, centred, ground at 0). Params: `length`, `width`, `height`.
pub const EGO_ARROW: &str = r#"
sc = reset()
L, W, H = float(ARGS['length']), float(ARGS['width']), float(ARGS['height'])
EDGE = H * 0.22
# Build frame: +X forward, +Y left, +Z up. Outline: nose, left wing tip, rear notch, right wing tip.
nose, wl, notch, wr = (L * 0.5, 0.0), (-L * 0.5, W * 0.5), (-L * 0.22, 0.0), (-L * 0.5, -W * 0.5)
ring = [nose, wl, notch, wr]
bm = bmesh.new()
top = [bm.verts.new((x, y, EDGE)) for (x, y) in ring]
bot = [bm.verts.new((x, y, 0.0)) for (x, y) in ring]
ridge_f = bm.verts.new((L * 0.16, 0.0, H))
ridge_r = bm.verts.new((-L * 0.26, 0.0, H * 0.78))
N, WL, K, WR = top
for tri in ((N, WL, ridge_f), (WL, ridge_r, ridge_f), (WL, K, ridge_r), (K, WR, ridge_r), (WR, ridge_f, ridge_r), (WR, N, ridge_f)):
    bm.faces.new(tri)
for i in range(4):
    j = (i + 1) % 4
    bm.faces.new((top[i], bot[i], bot[j], top[j]))
bm.faces.new(list(reversed(bot)))
bmesh.ops.recalc_face_normals(bm, faces=bm.faces)
# A small chamfer on every edge, so the matcap catches a line of light along each crease.
bmesh.ops.bevel(bm, geom=list(bm.edges), offset=float(ARGS.get('chamfer', 0.05)), offset_type='OFFSET', segments=2, profile=0.5, affect='EDGES', clamp_overlap=True)
bmesh.ops.triangulate(bm, faces=bm.faces)
bmesh.ops.recalc_face_normals(bm, faces=bm.faces)
ob = mesh_obj('ego_arrow', bm)
for f in ob.data.polygons:
    f.use_smooth = False
m, nt = new_mat('ego')
b = node(nt, 'ShaderNodeBsdfPrincipled')
b.inputs['Base Color'].default_value = (0.8, 0.8, 0.8, 1.0)
o = node(nt, 'ShaderNodeOutputMaterial')
lk(nt, b.outputs[0], o.inputs['Surface'])
ob.data.materials.append(m)
bpy.ops.object.select_all(action='DESELECT')
ob.select_set(True)
bpy.context.view_layer.objects.active = ob
# Nose to glTF +Z: build frame +X forward -> Blender -Y (export_yup maps -Y to +Z).
ob.rotation_euler = (0.0, 0.0, math.radians(-90.0))
bpy.ops.object.transform_apply(location=False, rotation=True, scale=True)
me = ob.data
me.calc_loop_triangles()
tris = len(me.loop_triangles)
glb = os.path.join(OUT, 'ego_arrow.glb')
bpy.ops.export_scene.gltf(filepath=glb, export_format='GLB', use_selection=True, export_apply=True,
                          export_yup=True, export_normals=True, export_texcoords=False, export_materials='NONE',
                          export_animations=False, export_skins=False, export_morph=False)
dims = [round(v, 3) for v in ob.dimensions]
with open(os.path.join(OUT, 'ego_arrow.json'), 'w', encoding='utf-8') as fh:
    json.dump({'tris': tris, 'dims': dims}, fh)
log('ego_arrow tris', tris, 'dims', dims)
done()
"#;

/// Builds the SDXL plates, the hardware and sheen renders, the lens renders and the ego arrow,
/// and writes the cluster's ledger.
pub fn build(ctx: &mut Ctx) -> Result<()> {
    let out_dir = ctx.abs(DIR);
    std::fs::create_dir_all(&out_dir).map_err(|e| io_err(&out_dir, e))?;
    let scratch = ctx.scratch("amg_mbux_superscreen")?;
    let mut rows = Vec::new();

    // ComfyUI first (sequential SDXL jobs), then free its VRAM for Cycles.
    let wf_path = ctx.paths.forge_dir().join("workflows").join("sdxl_plate.json");
    let workflow = String::from_utf8_lossy(&crate::ctx::read(&wf_path)?).to_string();
    let mut comfy: Option<Comfy> = None;
    let guide_raw = sdxl_cached(
        ctx,
        &mut comfy,
        &workflow,
        &scratch,
        "lightguide",
        GUIDE_PROMPT,
        GUIDE_NEGATIVE,
        GUIDE_SEED,
    )?;
    let brushed_raw = sdxl_cached(
        ctx,
        &mut comfy,
        &workflow,
        &scratch,
        "brushed",
        BRUSHED_PROMPT,
        BRUSHED_NEGATIVE,
        BRUSHED_SEED,
    )?;
    let frit_raw = sdxl_cached(
        ctx,
        &mut comfy,
        &workflow,
        &scratch,
        "frit",
        FRIT_PROMPT,
        FRIT_NEGATIVE,
        FRIT_SEED,
    )?;
    if comfy.is_some() {
        let agent = crate::net::agent();
        let url = format!("{}/free", ctx.paths.comfy_url.trim_end_matches('/'));
        // Best effort: ComfyUI answers with an empty body, which post_json reports as an error.
        let _ = crate::net::post_json(&agent, &url, &json!({ "unload_models": true, "free_memory": true }));
        std::thread::sleep(Duration::from_secs(3));
    }

    let plate = guide_plate(&img::load(&guide_raw)?.to_channels(3));
    let bytes = img::save_png(&plate, &ctx.abs(&format!("{DIR}/lightguide.png")), false, true)?;
    rows.push(format!(
        "| `lightguide.png` | luminance, tileable, additive | {s}x{s} | {} KB | comfyui:workflows/sdxl_plate.json (SDXL base 1.0 + 4x-UltraSharp, dpmpp_2m karras 32 steps cfg 6.5) seed={GUIDE_SEED} prompt=\"{GUIDE_PROMPT}\" → luminance, blacks below 6% crushed, seamless, {s} px, tile seam score {:.2} | CreativeML Open RAIL++-M output (SDXL); MIT (asset-forge) | the light extracted through every lit glass cell of the performance bar (tinted by the palette) |",
        bytes / 1024,
        img::tile_seam_score(&plate),
        s = GUIDE_SIZE
    ));
    let brushed = tile_plate(&img::load(&brushed_raw)?.to_channels(3), BRUSHED_SIZE);
    let brushed_path = scratch.join("brushed_alu.png");
    img::save_png(&brushed, &brushed_path, true, false)?;
    let bytes = img::save_png(&brushed, &ctx.abs(&format!("{DIR}/brushed_alu.png")), false, false)?;
    rows.push(format!(
        "| `brushed_alu.png` | luminance, tileable (build input, not loaded at runtime) | {s}x{s} | {} KB | comfyui:workflows/sdxl_plate.json (SDXL base 1.0 + 4x-UltraSharp, dpmpp_2m karras 32 steps cfg 6.5) seed={BRUSHED_SEED} prompt=\"{BRUSHED_PROMPT}\" → luminance, seamless, stretched to 0..1, {s} px, tile seam score {:.2} | CreativeML Open RAIL++-M output (SDXL); MIT (asset-forge) | roughness and bump of the brushed aluminium trim, lens bezel and titanium bar extrusion inside `hardware_*.png` |",
        bytes / 1024,
        img::tile_seam_score(&brushed),
        s = BRUSHED_SIZE
    ));
    let frit = tile_plate(&img::load(&frit_raw)?.to_channels(3), FRIT_SIZE);
    let frit_path = scratch.join("frit.png");
    img::save_png(&frit, &frit_path, true, false)?;
    let bytes = img::save_png(&frit, &ctx.abs(&format!("{DIR}/frit.png")), false, false)?;
    rows.push(format!(
        "| `frit.png` | luminance, tileable (build input, not loaded at runtime) | {s}x{s} | {} KB | comfyui:workflows/sdxl_plate.json (SDXL base 1.0 + 4x-UltraSharp, dpmpp_2m karras 32 steps cfg 6.5) seed={FRIT_SEED} prompt=\"{FRIT_PROMPT}\" → luminance, seamless, stretched to 0..1, {s} px, tile seam score {:.2} | CreativeML Open RAIL++-M output (SDXL); MIT (asset-forge) | the ceramic frit band printed round the pane inside `hardware_*.png` (dot colour and roughness, thresholded to its brightest dots, tiled at 44 px) |",
        bytes / 1024,
        img::tile_seam_score(&frit),
        s = FRIT_SIZE
    ));

    // Blender: the hardware, once per key light.
    let params = json!({
        "out": scratch.to_string_lossy(),
        "seed": BLENDER_SEED,
        "extent": ENVELOPE, "scale": HW_SCALE,
        "pane": PANE, "frit_w": FRIT_W, "strip": STRIP, "guide": GUIDE, "bar": BAR,
        "cells": [CELLS.0, CELLS.1, CELLS.2, CELLS.3, CELLS.4],
        "diamonds": [DIAMONDS.0, DIAMONDS.1, DIAMONDS.2, DIAMONDS.3, DIAMONDS.4],
        "lens": LENS, "trail": TRAIL,
        "brushed": brushed_path.to_string_lossy(), "frit": frit_path.to_string_lossy(), "frit_level": 0.006,
        "samples": 160, "key": 16000.0, "rim": 5000.0, "world": 0.12, "key_el": 32.0, "top": 250.0,
        "lights": LIGHTS.iter().map(|(n, a)| json!([n, a])).collect::<Vec<_>>(),
    });
    println!("  blender hardware");
    blender::run(&ctx.paths, "amg_mbux_hardware", HARDWARE, &params)?;
    for (name, az) in LIGHTS {
        let file = format!("hardware_{name}.png");
        let raw = img::load(&scratch.join(&file))?.to_channels(4);
        let hw = hardware_plate(&raw);
        let bytes = img::save_png(&hw, &ctx.abs(&format!("{DIR}/{file}")), false, true)?;
        rows.push(format!(
            "| `{file}` | colour, straight alpha | {}x{} | {} KB | blender:amg_mbux_superscreen::HARDWARE the cockpit envelope modelled to the layout: a black glass pane (clear-coated 1.6 px bevel) with a 14 px ceramic frit band printed round it (`frit.png`), a brushed aluminium trim strip under it holding a frosted acrylic light guide, a dark brushed titanium bar extrusion with 40 glass cells, 11 gloss-black diamond caps in gunmetal bezels, a gunmetal lens bezel (Ø272/Ø260, 2.2 px bevels), a dark titanium trail-window rim; brushed metals driven by `brushed_alu.png`; key softbox at {az}° 32° up (16 kW), cool rim strip opposite 12° up (5 kW), a 0.25 kW strip light over the trim strip; orthographic top-down, Cycles 160 spp + denoise, AgX, rendered at {HW_SCALE} px per local px and box-downsampled 2:1; glass black floor below {HW_BLACK_FLOOR} crushed; seed {BLENDER_SEED} | MIT (asset-forge) | the whole physical cluster under the live data; blended with the other light by lateral G |",
            hw.w,
            hw.h,
            bytes / 1024
        ));
    }

    // Blender: the sheen.
    let params = json!({
        "out": scratch.to_string_lossy(),
        "seed": BLENDER_SEED,
        "glass": PANE, "samples": 128, "angle": SHEEN_ANGLE, "height": 4.0, "rough": 0.3,
        "bands": SHEEN_BANDS.iter().map(|b| json!(b)).collect::<Vec<_>>(),
    });
    println!("  blender sheen");
    blender::run(&ctx.paths, "amg_mbux_sheen", SHEEN, &params)?;
    let raw = img::load(&scratch.join("sheen.png"))?.to_channels(4);
    let sheen = lens_light(&raw);
    let bytes = img::save_png(&sheen, &ctx.abs(&format!("{DIR}/sheen.png")), false, true)?;
    rows.push(format!(
        "| `sheen.png` | additive light, opaque black | {}x{} | {} KB | blender:amg_mbux_superscreen::SHEEN the glass pane (coat 1.0, roughness 0.3) alone, reflecting one soft-edged softbox (smoothstep radial falloff) 4 units above its upper half at {SHEEN_ANGLE}° (offset px, width px, strength: {SHEEN_BANDS:?}), invisible to the camera; Cycles 128 spp + denoise, Standard view; post: premultiplied, crushed below {LENS_BLACK_FLOOR}; seed {BLENDER_SEED} | MIT (asset-forge) | the reflection band, added clipped to the glass and slid with lateral G |",
        sheen.w,
        sheen.h,
        bytes / 1024
    ));

    // Blender: the gear lens, once per key light.
    let params = json!({
        "out": scratch.to_string_lossy(),
        "seed": BLENDER_SEED,
        "d": LENS_D / 100.0, "sag": 0.42, "edge": 0.06,
        "margin": LENS_MARGIN / 100.0, "scale": LENS_SCALE,
        "samples": 1024, "key": 8.0, "rim": 7.0, "key_el": 63.0, "rough": 0.035, "world": 0.0,
        "lights": LIGHTS.iter().map(|(n, a)| json!([n, a])).collect::<Vec<_>>(),
    });
    println!("  blender gear_lens");
    blender::run(&ctx.paths, "amg_mbux_gear_lens", GEAR_LENS, &params)?;
    for (name, az) in LIGHTS {
        let file = format!("gear_lens_{name}.png");
        let raw = img::load(&scratch.join(&file))?.to_channels(4);
        let lens = lens_light(&raw);
        let bytes = img::save_png(&lens, &ctx.abs(&format!("{DIR}/{file}")), false, true)?;
        rows.push(format!(
            "| `{file}` | additive light, opaque black | {}x{} | {} KB | blender:amg_mbux_superscreen::GEAR_LENS polished sapphire dome (IOR 1.77, roughness 0.035, front-surface reflection only) Ø{LENS_D} px, sagitta 42 px, 6 px edge, over a matte black backing; a soft-edged softbox emitter (4 × 2.2, smoothstep falloff, strength 8) at {az}° 63° up and a cool rim kick (4 × 1.2, strength 7) opposite 15° up, both invisible to the camera; orthographic top-down, Cycles 1024 spp + denoise, AgX, scale {LENS_SCALE} px per local px; post: alpha premultiplied, blacks below {LENS_BLACK_FLOOR} crushed; seed {BLENDER_SEED} | MIT (asset-forge) | added over the gear glyph (the lens's own light: one softbox highlight crossing the glyph and a rim kick); blended with the other light by lateral G |",
            lens.w,
            lens.h,
            bytes / 1024
        ));
    }

    // Blender: the ego arrow (glTF).
    let params = json!({
        "out": scratch.to_string_lossy(),
        "seed": BLENDER_SEED,
        "length": 4.4, "width": 2.6, "height": 0.55, "chamfer": 0.05,
    });
    println!("  blender ego_arrow");
    blender::run(&ctx.paths, "amg_mbux_ego_arrow", EGO_ARROW, &params)?;
    let glb = std::fs::read(scratch.join("ego_arrow.glb")).map_err(|e| io_err(&scratch, e))?;
    let meta =
        String::from_utf8_lossy(&std::fs::read(scratch.join("ego_arrow.json")).map_err(|e| io_err(&scratch, e))?)
            .to_string();
    let bytes = img::write_file(&ctx.abs(&format!("{DIR}/ego_arrow.glb")), &glb)?;
    rows.push(format!(
        "| `ego_arrow.glb` | glTF 2.0 binary mesh | {} | {} KB | blender:amg_mbux_superscreen::EGO_ARROW faceted delta arrowhead 4.4 × 2.6 × 0.55 m (ridge 0.55 m, edge 22%), 0.05 m two-segment chamfer on every edge, flat shaded, Y up, nose +Z, ground 0; seed {BLENDER_SEED} | MIT (asset-forge) | the ego chevron of the trail map (kit mesh pass, matcap, brand-tinted); fallback `MeshData::car_proxy` |",
        meta.trim(),
        (bytes / 1024).max(1)
    ));

    let mut md = String::from(
        "# AmgMbuxSuperscreen assets\n\nBuilt by `cargo run --release -p asset-forge -- build --set amg_mbux_superscreen` (recipe `tools/asset-forge/src/recipes/amg_mbux_superscreen.rs`). The SDXL plates are cached in the forge scratch by fingerprint; the Blender renders re-run on every build. Every asset is optional at runtime: without them the cluster draws procedural rims, a procedural lens, the kit's `car_proxy` mesh and a plain bar fill.\n\n| File | Kind | Size | Bytes | Generator (recipe + seed) | Licence | Used for |\n|---|---|---|---|---|---|---|\n",
    );
    for r in rows {
        let _ = writeln!(md, "{r}");
    }
    img::write_file(&ctx.abs(&format!("{DIR}/ASSETS.md")), md.as_bytes())?;
    println!("  wrote {DIR}/ (10 files + ASSETS.md)");
    Ok(())
}

/// One SDXL plate through `sdxl_plate.json`, cached in the scratch by its fingerprint. Returns
/// the raw PNG's path.
#[allow(clippy::too_many_arguments)]
fn sdxl_cached(
    ctx: &Ctx,
    comfy: &mut Option<Comfy>,
    workflow: &str,
    scratch: &std::path::Path,
    stem: &str,
    prompt: &str,
    negative: &str,
    seed: u64,
) -> Result<std::path::PathBuf> {
    let fp = fingerprint(&[
        workflow.as_bytes(),
        prompt.as_bytes(),
        negative.as_bytes(),
        &seed.to_le_bytes(),
    ]);
    let raw_path = scratch.join(format!("{stem}_raw.png"));
    let fp_path = raw_path.with_extension("fp");
    let cached = raw_path.exists() && std::fs::read_to_string(&fp_path).map(|s| s == fp).unwrap_or(false);
    if cached {
        return Ok(raw_path);
    }
    println!("  comfyui {stem} (SDXL)");
    if comfy.is_none() {
        *comfy = Some(Comfy::connect(&ctx.paths)?);
    }
    let c = comfy.as_ref().ok_or_else(|| tool_err("comfyui", "not connected"))?;
    let mut params = Map::new();
    params.insert("prompt".into(), json!(prompt));
    params.insert("negative".into(), json!(negative));
    params.insert("seed".into(), json!(seed));
    params.insert("steps".into(), json!(32));
    params.insert("cfg".into(), json!(6.5));
    params.insert("width".into(), json!(1024));
    params.insert("height".into(), json!(1024));
    params.insert("prefix".into(), json!(format!("fh6_amg_mbux_{stem}")));
    let wf = comfy::patch(workflow, &params)?;
    let images = c.run(&wf, Duration::from_secs(900))?;
    let bytes = images.first().ok_or_else(|| tool_err("comfyui", "no image"))?;
    img::write_file(&raw_path, bytes)?;
    img::write_file(&fp_path, fp.as_bytes())?;
    Ok(raw_path)
}

/// The hardware render: premultiplied, box-downsampled 2:1, un-premultiplied; the glass's faint
/// world floor taken to true black.
fn hardware_plate(raw: &Img) -> Img {
    let pre = Img::from_fn(raw.w, raw.h, 4, |x, y| {
        let a = raw.get(x, y, 3);
        [raw.get(x, y, 0) * a, raw.get(x, y, 1) * a, raw.get(x, y, 2) * a, a]
    });
    let half = pre.half();
    Img::from_fn(half.w, half.h, 4, |x, y| {
        let a = half.get(x, y, 3);
        if a <= 1e-4 {
            return [0.0; 4];
        }
        let un = |c: usize| (((half.get(x, y, c) / a) - HW_BLACK_FLOOR) / (1.0 - HW_BLACK_FLOOR)).clamp(0.0, 1.0);
        [un(0), un(1), un(2), a]
    })
}

/// A material modulation from an SDXL macro: luma, seamless, stretched to 0..1, resized to `size`.
fn tile_plate(raw: &Img, size: usize) -> Img {
    let grey = Img::from_fn(raw.w, raw.h, 1, |x, y| {
        [
            img::luma(raw.get(x, y, 0), raw.get(x, y, 1), raw.get(x, y, 2)),
            0.0,
            0.0,
            0.0,
        ]
    });
    let tile = img::make_seamless(&grey, 0.2).resize(size, size, true);
    let (mut lo, mut hi) = (f32::MAX, f32::MIN);
    for y in 0..tile.h {
        for x in 0..tile.w {
            let v = tile.get(x, y, 0);
            lo = lo.min(v);
            hi = hi.max(v);
        }
    }
    let span = (hi - lo).max(1e-3);
    Img::from_fn(size, size, 3, |x, y| {
        let v = (tile.get(x, y, 0) - lo) / span;
        [v, v, v, 0.0]
    })
}

/// The lens's own light over black: RGB premultiplied by the render's coverage, the dome's faint
/// world floor crushed to black, opaque (the cluster adds it).
fn lens_light(raw: &Img) -> Img {
    let mut rgb = Img::from_fn(raw.w, raw.h, 3, |x, y| {
        let a = raw.get(x, y, 3);
        [raw.get(x, y, 0) * a, raw.get(x, y, 1) * a, raw.get(x, y, 2) * a, 0.0]
    });
    img::crush_blacks(&mut rgb, LENS_BLACK_FLOOR);
    rgb
}

/// The light-guide modulation from the SDXL macro: luma, blacks crushed, seamless, resized.
fn guide_plate(raw: &Img) -> Img {
    let grey = Img::from_fn(raw.w, raw.h, 1, |x, y| {
        [
            img::luma(raw.get(x, y, 0), raw.get(x, y, 1), raw.get(x, y, 2)),
            0.0,
            0.0,
            0.0,
        ]
    });
    let mut tile = img::make_seamless(&grey, 0.2);
    img::crush_blacks(&mut tile, 0.06);
    let small = tile.resize(GUIDE_SIZE, GUIDE_SIZE, true);
    Img::from_fn(GUIDE_SIZE, GUIDE_SIZE, 3, |x, y| {
        let v = small.get(x, y, 0);
        [v, v, v, 0.0]
    })
}
