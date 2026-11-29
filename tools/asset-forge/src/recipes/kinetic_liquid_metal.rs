//! Kinetic Liquid Metal (`ClusterTheme::KineticLiquidMetal`) bespoke assets,
//! `asset-forge build --set kinetic_liquid_metal`.
//!
//! The cluster is a physical instrument: a machined titanium housing holding a sealed glass
//! mercury channel, a domed glass ampoule with a mercury pool, a capillary between them, a rail of
//! eleven dark-glass bead lamps and three small glass vials on the wings. All of it is modelled once
//! in Blender at the cluster's exact geometry (1 Blender unit = 100 local px, origin = the
//! instrument centre at local (0, −40)) and rendered top-down, orthographic, in three aligned
//! layers the cluster stacks with the live liquid in between:
//!
//! - **Blender, `housing.png`** (straight alpha, drawn first): the machined body. A domed boss
//!   with a turned trough for the channel, a cup for the ampoule with a black-chrome bezel, a
//!   pill rail with eleven sockets each holding a dark satin-glass bead, and a wing bar with three
//!   cradles; the wings fade towards black at their tips.
//!   Dark brushed titanium (anisotropic, its grain and roughness driven by the ComfyUI plate
//!   below) in a procedural photo studio, with a long key strip from the upper left (the cluster's
//!   resting virtual light) and a cool rim from the lower right.
//! - **Blender, `mercury.png`** (straight alpha): the channel full of mercury and a mercury lens
//!   filling the ampoule, in a dark studio (a soft grey zenith, a lit ring, a cool horizon line) that
//!   also reflects the housing. The cluster reveals the column along the arc up to the live rpm
//!   and the lens under the live pool surface.
//! - **Blender, `glass_body.png`** (straight alpha from brightness): every glass part, the world black to the camera
//!   and through the glass, so only the fresnel rims, both walls and the dome's crown sheen add
//!   light over the liquid.
//! - **ComfyUI, `housing_metal.png`:** a seamless macro plate of brushed dark titanium (SDXL base
//!   1.0 + 4x-UltraSharp, made seamless, luminance only). It is the housing's surface in the
//!   Blender render: its grain is what the brushed metal shows.
//! - **ComfyUI, `column_reflection.png`:** a seamless, monochrome macro plate of rippled liquid
//!   chrome reflecting a dark studio. The cluster maps it onto the pool's top surface and the vial liquids at
//!   full strength, scrolled by the slosh.
//!
//! All are optional at runtime: the cluster keeps its procedural liquid and glass when
//! `assets/clusters/kinetic_liquid_metal/` is missing.
use crate::comfy::{self, Comfy};
use crate::ctx::{Ctx, Format, Spec};
use crate::error::{tool_err, Result};
use crate::img::{self, Img};
use crate::ledger::fingerprint;
use crate::{blender, recipes};
use serde_json::{json, Map};
use std::time::Duration;

/// Where the cluster finds its assets (repo-relative).
const DIR: &str = "assets/clusters/kinetic_liquid_metal";
const CLUSTERS: &str = "KineticLiquidMetal";
/// sRGB level of the glass render taken back to black (the clear body between the rims).
const GLASS_BLACK_FLOOR: f32 = 0.035;

/// The whole instrument, three layers. Params: geometry (`channel_r`, `tube_r`, `wall`,
/// `start_deg`, `sweep_deg`, `ampoule_r`, `ampoule_depth`, `cap_from_deg`, `cap_to_deg`,
/// `cap_sag`, `cap_r`, `beads`, `bead_pitch`, `bead_y`, `bead_sag`, `bead_r`, `vials`), framing
/// (`full_w`, `full_h`, `core_w`, `core_h`, `core_cy`, `ppu`), light (`key`, `rim`, `studio`),
/// `brushed` (path of the ComfyUI plate), `samples`, `seed`.
pub const INSTRUMENT: &str = r#"
sc = reset()
dev = gpu_cycles(sc, samples=int(ARGS['samples']), denoise=True, bounces=24)
sc.cycles.transparent_max_bounces = 24
try:
    sc.cycles.seed = int(ARGS['seed'])
except Exception:
    pass
view(sc, 'AgX', exposure=float(ARGS.get('exposure', 0.0)))

def frame_ring(p, t, radius, ring):
    # A circle of `ring` points round the centre-line point p, perpendicular to the tangent t
    # (the path lies in a z = const plane, so the binormal is +z).
    n = Vector((-t.y, t.x, 0.0))
    b = Vector((0.0, 0.0, 1.0))
    return [p + radius * (math.cos(2.0 * math.pi * k / ring) * n + math.sin(2.0 * math.pi * k / ring) * b) for k in range(ring)]

def sealed_tube(name, path, radius, ring=48, cap_steps=12):
    # A closed tube along `path` (list of Vector, z = 0) with hemispherical sealed ends.
    bm = bmesh.new()
    tan = []
    for i in range(len(path)):
        a = path[max(i - 1, 0)]
        b = path[min(i + 1, len(path) - 1)]
        tan.append((b - a).normalized())
    rings = []
    t0, p0 = tan[0], path[0]
    for k in range(cap_steps - 1, 0, -1):
        phi = 0.5 * math.pi * k / cap_steps
        rings.append(frame_ring(p0 - t0 * (radius * math.sin(phi)), t0, radius * math.cos(phi), ring))
    for p, t in zip(path, tan):
        rings.append(frame_ring(p, t, radius, ring))
    t1, p1 = tan[-1], path[-1]
    for k in range(1, cap_steps):
        phi = 0.5 * math.pi * k / cap_steps
        rings.append(frame_ring(p1 + t1 * (radius * math.sin(phi)), t1, radius * math.cos(phi), ring))
    vrings = [[bm.verts.new(v) for v in r] for r in rings]
    for r0, r1 in zip(vrings[:-1], vrings[1:]):
        for k in range(ring):
            bm.faces.new((r0[k], r0[(k + 1) % ring], r1[(k + 1) % ring], r1[k]))
    pole_a = bm.verts.new(p0 - t0 * radius)
    pole_b = bm.verts.new(p1 + t1 * radius)
    for k in range(ring):
        bm.faces.new((pole_a, vrings[0][(k + 1) % ring], vrings[0][k]))
        bm.faces.new((pole_b, vrings[-1][k], vrings[-1][(k + 1) % ring]))
    bmesh.ops.recalc_face_normals(bm, faces=bm.faces)
    for f in bm.faces:
        f.smooth = True
    return mesh_obj(name, bm)

def hollow(ob, wall):
    m = ob.modifiers.new('wall', 'SOLIDIFY')
    m.thickness = wall
    m.offset = -1.0
    m.use_even_offset = True
    m.use_quality_normals = True
    return ob

def screen_point(r, theta_deg):
    # Screen angle (clockwise from 3 o'clock, y down) to Blender (y up).
    a = math.radians(theta_deg)
    return Vector((r * math.cos(a), -r * math.sin(a), 0.0))

def local_pt(x, y):
    # Local px (y down, origin = the cluster anchor) to Blender units (origin = the instrument
    # centre at local (0, -40)).
    return Vector((x / 100.0, -(y + 40.0) / 100.0, 0.0))

def at_z(ob, z):
    ob.location.z = z
    return ob

def sphere(name, center, r, z):
    bpy.ops.mesh.primitive_uv_sphere_add(segments=64, ring_count=32, radius=r, location=(center.x, center.y, z))
    ob = bpy.context.active_object
    ob.name = name
    bpy.ops.object.shade_smooth()
    return ob

def slab(name, pts, top, thick, bevel, center=(0.0, 0.0), segs=16, profile=0.62):
    ob = plate_mesh(name, pts, thick, bevel, segs=segs, profile=profile)
    ob.location = (center[0], center[1], top - thick)
    return ob

def carve(ob, cutters):
    # Boolean-subtract every cutter, bake the result into the mesh and delete the cutters.
    coll = bpy.data.collections.new(ob.name + '_cut')
    sc.collection.children.link(coll)
    for c in cutters:
        for uc in list(c.users_collection):
            uc.objects.unlink(c)
        coll.objects.link(c)
    m = ob.modifiers.new('carve', 'BOOLEAN')
    m.operation = 'DIFFERENCE'
    m.operand_type = 'COLLECTION'
    m.collection = coll
    try:
        m.solver = 'EXACT'
    except Exception as e:
        log('solver', e)
    try:
        m.use_hole_tolerant = True
    except Exception:
        pass
    dg = bpy.context.evaluated_depsgraph_get()
    dg.update()
    me = bpy.data.meshes.new_from_object(ob.evaluated_get(dg))
    ob.modifiers.remove(m)
    ob.data = me
    for c in cutters:
        bpy.data.objects.remove(c, do_unlink=True)
    bpy.data.collections.remove(coll)
    log('carved', ob.name, len(me.polygons), 'faces')
    return ob

def vis(obs, render=True, camera=True, glossy=True, transmission=True, shadow=True):
    for ob in obs:
        ob.hide_render = not render
        ob.visible_camera = camera
        ob.visible_glossy = glossy
        ob.visible_transmission = transmission
        ob.visible_shadow = shadow

R = float(ARGS['channel_r'])
RT = float(ARGS['tube_r'])
WALL = float(ARGS['wall'])
RA = float(ARGS['ampoule_r'])
start, sweep = float(ARGS['start_deg']), float(ARGS['sweep_deg'])
BOSS_TOP = 0.30
TUBE_Z = 0.24
arc = [screen_point(R, start + sweep * i / 240) for i in range(241)]
ca = screen_point(R - RT + 0.06, float(ARGS['cap_from_deg']))
cb = screen_point(RA - 0.05, float(ARGS['cap_to_deg']))
mid = (ca + cb) * 0.5 + Vector((0.0, -float(ARGS['cap_sag']), 0.0))
cap_pts = [(1 - u) * (1 - u) * ca + 2 * (1 - u) * u * mid + u * u * cb for u in [i / 64.0 for i in range(65)]]

def bead_center(i):
    # The shift lamps sit in the boss on an arc outside the channel, symmetric about 12 o'clock.
    a = float(ARGS['bead_a0']) + float(ARGS['bead_step']) * i
    return screen_point(float(ARGS['bead_arc']), a)

# ---- Housing: the instrument body only (detached layout: tubes, vial and readouts stand free) ----
boss = slab('boss', outline('ellipse', 2.0 * (R + RT + 0.32), 2.0 * (R + RT + 0.32), segs=128), BOSS_TOP, 0.8, 0.07)

def core_cutters():
    # The channel trough, the ampoule cup and the capillary groove.
    trough = at_z(sealed_tube('trough_cut', arc, RT + 0.035, ring=32, cap_steps=10), TUBE_Z)
    bpy.ops.mesh.primitive_cylinder_add(vertices=256, radius=RA + 0.06, depth=1.0, location=(0.0, 0.0, 0.52))
    cup = bpy.context.active_object
    cap_cut = at_z(sealed_tube('cap_cut', cap_pts, float(ARGS['cap_r']) + 0.025, ring=16, cap_steps=6), BOSS_TOP)
    return [trough, cup, cap_cut]

sockets = [sphere('socket_%d' % i, bead_center(i), float(ARGS['bead_r']) + 0.015, BOSS_TOP + 0.02) for i in range(int(ARGS['beads']))]
carve(boss, core_cutters() + sockets)

bpy.ops.mesh.primitive_torus_add(major_radius=RA + 0.075, minor_radius=0.045, major_segments=384, minor_segments=24, location=(0.0, 0.0, BOSS_TOP))
bezel = bpy.context.active_object
bezel.name = 'bezel'
bpy.ops.object.shade_smooth()

beads = [sphere('bead_%d' % i, bead_center(i), float(ARGS['bead_r']), BOSS_TOP - 0.03) for i in range(int(ARGS['beads']))]
# A small black card high over each bead, seen only by glossy rays: it hides the overhead sky
# in the lens, so an off bead is a dark sphere with the key's top-left catchlight instead of
# a stud with a centred dot.
blinds = []
for i in range(int(ARGS['beads'])):
    c = bead_center(i)
    bpy.ops.mesh.primitive_circle_add(vertices=48, radius=float(ARGS.get('blind_r', 0.12)), fill_type='NGON', location=(c.x, c.y, BOSS_TOP + float(ARGS.get('blind_h', 0.45))))
    bl = bpy.context.active_object
    bl.name = 'blind_%d' % i
    blinds.append(bl)

# The free-standing glass pieces (THR, BRK test tubes and the G vial) and their machined
# titanium caps: a cap over each sealed end, bevelled so its rim catches the key.
vial_paths = []
for (x0, y0, x1, y1) in ARGS['vials']:
    a, b = local_pt(x0, y0), local_pt(x1, y1)
    vial_paths.append([a + (b - a) * (i / 48.0) for i in range(49)])

def machined_cap(name, end, d, radius, depth):
    bpy.ops.mesh.primitive_cylinder_add(vertices=96, radius=radius, depth=depth, location=(end.x, end.y, 0.12))
    ob = bpy.context.active_object
    ob.name = name
    ob.rotation_euler = Vector((0.0, 0.0, 1.0)).rotation_difference(d).to_euler()
    bv = ob.modifiers.new('chamfer', 'BEVEL')
    bv.width = 0.022
    bv.segments = 4
    bv.limit_method = 'ANGLE'
    bpy.ops.object.shade_smooth()
    return ob

caps = []
for i, p in enumerate(vial_paths):
    d = (p[-1] - p[0]).normalized()
    big = i < 2
    # Tubes: a cap on top and a heavier foot at the bottom; the vial: a cap at each end.
    caps.append(machined_cap('cap_a_%d' % i, p[0] - d * 0.07, d, 0.18 if big else 0.17, 0.24 if big else 0.2))
    caps.append(machined_cap('cap_b_%d' % i, p[-1] + d * 0.08, d, 0.2 if big else 0.17, 0.27 if big else 0.2))
def titanium(path):
    m, nt = new_mat('brushed_titanium')
    out = node(nt, 'ShaderNodeOutputMaterial')
    b = node(nt, 'ShaderNodeBsdfPrincipled')
    b.inputs['Metallic'].default_value = 1.0
    try:
        b.inputs['Anisotropic'].default_value = float(ARGS.get('aniso', 0.55))
    except Exception as e:
        log('anisotropic', e)
    lo, hi = float(ARGS.get('base_lo', 0.05)), float(ARGS.get('base_hi', 0.17))
    if path and os.path.isfile(path):
        tc = node(nt, 'ShaderNodeTexCoord')
        mp = node(nt, 'ShaderNodeMapping')
        s = float(ARGS.get('grain_scale', 0.42))
        mp.inputs['Scale'].default_value = (s, s, s)
        lk(nt, tc.outputs['Object'], mp.inputs['Vector'])
        im = node(nt, 'ShaderNodeTexImage')
        im.image = bpy.data.images.load(path, check_existing=True)
        im.image.colorspace_settings.name = 'Non-Color'
        im.extension = 'REPEAT'
        lk(nt, mp.outputs[0], im.inputs['Vector'])
        base = node(nt, 'ShaderNodeMapRange', clamp=True)
        lk(nt, im.outputs['Color'], base.inputs['Value'])
        base.inputs['To Min'].default_value = lo
        base.inputs['To Max'].default_value = hi
        lk(nt, base.outputs['Result'], b.inputs['Base Color'])
        rough = node(nt, 'ShaderNodeMapRange', clamp=True)
        lk(nt, im.outputs['Color'], rough.inputs['Value'])
        rough.inputs['To Min'].default_value = float(ARGS.get('rough_hi', 0.40))
        rough.inputs['To Max'].default_value = float(ARGS.get('rough_lo', 0.22))
        lk(nt, rough.outputs['Result'], b.inputs['Roughness'])
        log('brushed plate', path)
    else:
        g = 0.5 * (lo + hi)
        b.inputs['Base Color'].default_value = (g, g, g, 1.0)
        b.inputs['Roughness'].default_value = 0.3
        log('brushed plate missing, plain titanium')
    lk(nt, b.outputs[0], out.inputs['Surface'])
    return m

ti = titanium(ARGS.get('brushed', ''))
for ob in [boss] + caps:
    ob.data.materials.clear()
    ob.data.materials.append(ti)
# Black chrome: a bright arc where the key catches it, dim elsewhere (never a uniform white ring).
bezel.data.materials.append(metal_material('bezel_black_chrome', (0.16, 0.165, 0.17), 0.07))
blind_m = metal_material('blind', (0.0, 0.0, 0.0), 1.0, metallic=0.0)
for bl in blinds:
    bl.data.materials.append(blind_m)
    bl.visible_camera = False
    bl.visible_diffuse = False
    bl.visible_transmission = False
    bl.visible_shadow = False
mercury = metal_material('mercury', (0.83, 0.84, 0.87), 0.03)
# Off beads are dark satin lenses (near-black glass under a soft coat): a soft key sheen on
# black, never a chrome stud with a hard ring and a centred dot.
bead_black, bnt = new_mat('bead_black')
bout = node(bnt, 'ShaderNodeOutputMaterial')
bb = node(bnt, 'ShaderNodeBsdfPrincipled')
bb.inputs['Base Color'].default_value = (0.006, 0.006, 0.007, 1.0)
bb.inputs['Roughness'].default_value = float(ARGS.get('bead_rough', 0.32))
for name, value in (('Coat Weight', 0.5), ('Coat Roughness', 0.22)):
    try:
        bb.inputs[name].default_value = value
    except Exception as e:
        log('coat input', name, e)
lk(bnt, bb.outputs[0], bout.inputs['Surface'])
for ob in beads:
    ob.data.materials.append(bead_black)

# ---- Glass -----------------------------------------------------------------------------------
glass = at_z(hollow(sealed_tube('channel', arc, RT), WALL), TUBE_Z)
bpy.ops.mesh.primitive_uv_sphere_add(segments=192, ring_count=96, radius=RA)
amp = bpy.context.active_object
amp.name = 'ampoule'
amp.scale = (1.0, 1.0, float(ARGS['ampoule_depth']))
bpy.ops.object.transform_apply(scale=True)
bpy.ops.object.shade_smooth()
hollow(amp, WALL * 0.85)
at_z(amp, 0.02)
capillary = at_z(hollow(sealed_tube('capillary', cap_pts, float(ARGS['cap_r']), ring=24, cap_steps=6), WALL * 0.5), BOSS_TOP)
vials = [at_z(hollow(sealed_tube('vial_%d' % i, p, 0.14, ring=32, cap_steps=10), 0.022), 0.12) for i, p in enumerate(vial_paths)]
gm, gnt = new_mat('borosilicate')
gout = node(gnt, 'ShaderNodeOutputMaterial')
gb = node(gnt, 'ShaderNodeBsdfPrincipled')
gb.inputs['Base Color'].default_value = (0.95, 0.975, 1.0, 1.0)
gb.inputs['Roughness'].default_value = 0.012
gb.inputs['IOR'].default_value = 1.47
for name in ('Transmission Weight', 'Transmission'):
    try:
        gb.inputs[name].default_value = 1.0
        break
    except Exception as e:
        log('transmission input', name, e)
lk(gnt, gb.outputs[0], gout.inputs['Surface'])
glass_parts = [glass, amp, capillary] + vials
for ob in glass_parts:
    ob.data.materials.append(gm)

# ---- Mercury column ----------------------------------------------------------------------------
column = at_z(sealed_tube('column', arc, RT - WALL - 0.006, ring=48, cap_steps=12), TUBE_Z)
column.data.materials.append(mercury)
# The pool: a mercury lens filling the ampoule cup under the dome; the cluster reveals its lower
# segment under the live surface.
bpy.ops.mesh.primitive_uv_sphere_add(segments=192, ring_count=96, radius=RA - WALL - 0.012)
pool = bpy.context.active_object
pool.name = 'pool'
pool.scale = (1.0, 1.0, float(ARGS.get('pool_depth', 0.42)))
bpy.ops.object.transform_apply(scale=True)
bpy.ops.object.shade_smooth()
at_z(pool, 0.02)
pool.data.materials.append(mercury)
liquid = [column, pool]

# ---- Studio --------------------------------------------------------------------------------------
# The procedural photo studio (zenith strips, horizon band, strip boxes, black floor) for every
# glossy ray, plus a long key strip from the upper left (the cluster's resting light) and a cool
# rim strip from the lower right. The studio's own area lights are switched off.
studio(sc, strength=float(ARGS.get('studio', 0.6)), key=0.0, zenith=True)
studio_w = sc.world

def dark_world(strength, zenith_level):
    # A dark studio for the mirror parts: a black zenith (a chrome tube seen from straight on
    # reflects it down its middle), a lit ring at 27-60° elevation, brightest towards the upper
    # left (the key), and a thin cool horizon line brightest towards the lower right (the rim).
    # The tube's two bright lines and dark core are what read as liquid metal.
    w = bpy.data.worlds.new('kl_dark')
    try:
        w.use_nodes = True
    except Exception:
        pass
    nt = w.node_tree
    nt.nodes.clear()
    out = node(nt, 'ShaderNodeOutputWorld')
    bg = node(nt, 'ShaderNodeBackground')
    tc = node(nt, 'ShaderNodeTexCoord')
    sp = node(nt, 'ShaderNodeSeparateXYZ')
    lk(nt, tc.outputs['Generated'], sp.inputs[0])
    def band(sock, a, b, c, d):
        n = node(nt, 'ShaderNodeMapRange', interpolation_type='SMOOTHSTEP', clamp=True)
        lk(nt, sock, n.inputs['Value'])
        n.inputs['From Min'].default_value = a
        n.inputs['From Max'].default_value = b
        m = node(nt, 'ShaderNodeMapRange', interpolation_type='SMOOTHSTEP', clamp=True)
        lk(nt, sock, m.inputs['Value'])
        m.inputs['From Min'].default_value = c
        m.inputs['From Max'].default_value = d
        return math_node(nt, 'SUBTRACT', n.outputs['Result'], m.outputs['Result'])
    def toward(dx, dy, floor):
        d = math_node(nt, 'ADD', math_node(nt, 'MULTIPLY', sp.outputs['X'], vb=dx), math_node(nt, 'MULTIPLY', sp.outputs['Y'], vb=dy))
        d = math_node(nt, 'MAXIMUM', d, vb=0.0)
        return math_node(nt, 'ADD', math_node(nt, 'MULTIPLY', d, vb=1.0 - floor), None, vb=floor)
    ring = math_node(nt, 'MULTIPLY', band(sp.outputs['Z'], 0.45, 0.56, 0.82, 0.9), toward(-0.707, 0.707, 0.22))
    horizon = math_node(nt, 'MULTIPLY', band(sp.outputs['Z'], -0.02, 0.03, 0.07, 0.13), toward(0.707, -0.707, 0.3))
    L = math_node(nt, 'ADD', math_node(nt, 'MULTIPLY', ring, vb=3.0), math_node(nt, 'MULTIPLY', horizon, vb=1.4))
    # A soft grey zenith: the middle of a tube or the pool reflects it, so the metal reads as a
    # filled bright body, not an outline.
    zenith = band(sp.outputs['Z'], 0.84, 0.95, 2.0, 3.0)
    L = math_node(nt, 'ADD', L, math_node(nt, 'MULTIPLY', zenith, vb=zenith_level))
    L = math_node(nt, 'ADD', L, None, vb=0.003)
    lk(nt, math_node(nt, 'MULTIPLY', L, vb=strength), bg.inputs['Strength'])
    bg.inputs['Color'].default_value = (0.92, 0.96, 1.0, 1.0)
    lk(nt, bg.outputs[0], out.inputs['Surface'])
    try:
        w.cycles_visibility.camera = False
    except Exception:
        pass
    return w

mirror_w = dark_world(float(ARGS.get('mirror_world', 1.0)), float(ARGS.get('zenith', 0.55)))
# The pool sees a near-black zenith: a mirror pool is dark reflections, a bright meniscus and
# one hard highlight, never a grey disc.
pool_w = dark_world(float(ARGS.get('mirror_world', 1.0)), float(ARGS.get('pool_zenith', 0.04)))
area_light('kl_key', (-6.5, 5.5, 4.2), (0.0, 0.0, 0.0), 12.0, float(ARGS['key']), size_y=0.7)
area_light('kl_rim', (6.5, -4.8, 1.8), (0.0, 0.0, 0.0), 10.0, float(ARGS['rim']), color=(0.62, 0.86, 1.0), size_y=0.35)
log('device', dev)

ppu = float(ARGS['ppu'])
cam_full = ortho_cam(sc, float(ARGS['full_w']), center=(0.0, float(ARGS.get('full_cy', 0.0))), z=10.0, clip_end=40.0)
cam_core = ortho_cam(sc, float(ARGS['core_w']), center=(0.0, float(ARGS['core_cy'])), z=10.0, clip_end=40.0)
housing_parts = [boss, bezel] + beads + caps

# Layer 1: the housing (glass and column out of the render: no glass shadows, no doubled light).
vis(housing_parts)
vis(glass_parts, render=False)
vis(liquid, render=False)
sc.render.film_transparent = True
sc.camera = cam_full
resolution(sc, int(float(ARGS['full_w']) * ppu), int(float(ARGS['full_h']) * ppu))
save(sc, os.path.join(OUT, 'housing.png'), depth='16', mode='RGBA')

# Layer 2: the full mercury column, reflecting the housing it sits in.
vis(housing_parts, camera=False, transmission=False)
vis([column])
vis([pool], render=False)
sc.world = mirror_w
sc.camera = cam_core
resolution(sc, int(float(ARGS['core_w']) * ppu), int(float(ARGS['core_h']) * ppu))
save(sc, os.path.join(OUT, 'mercury.png'), depth='16', mode='RGBA')

# Layer 2b: the pool lens alone, in the dark mirror world.
vis([column], render=False)
vis([pool])
sc.world = pool_w
save(sc, os.path.join(OUT, 'pool.png'), depth='16', mode='RGBA')

# Layer 3: the glass alone, the world black to the camera and through the glass so only the
# reflections and the fresnel rims add light.
vis(liquid, render=False)
vis(glass_parts)
sc.world = mirror_w
wn = sc.world.node_tree
wo = [n for n in wn.nodes if n.bl_idname == 'ShaderNodeOutputWorld'][0]
src = wo.inputs['Surface'].links[0].from_socket
black = node(wn, 'ShaderNodeBackground')
black.inputs['Color'].default_value = (0.0, 0.0, 0.0, 1.0)
lp = node(wn, 'ShaderNodeLightPath')
mix = node(wn, 'ShaderNodeMixShader')
lk(wn, math_node(wn, 'MAXIMUM', lp.outputs['Is Camera Ray'], lp.outputs['Is Transmission Ray']), mix.inputs[0])
lk(wn, src, mix.inputs[1])
lk(wn, black.outputs[0], mix.inputs[2])
lk(wn, mix.outputs[0], wo.inputs['Surface'])
sc.render.film_transparent = False
sc.camera = cam_full
resolution(sc, int(float(ARGS['full_w']) * ppu), int(float(ARGS['full_h']) * ppu))
save(sc, os.path.join(OUT, 'glass_body.png'), depth='16', mode='RGB')
done()
"#;

/// A ComfyUI plate: prompt, seed, the black floor crushed after generation and what it is for.
struct Plate {
    id: &'static str,
    file: &'static str,
    prompt: &'static str,
    negative: &'static str,
    seed: u64,
    floor: f32,
    note: &'static str,
}

const PLATE_SIZE: usize = 1024;
const PLATE_NEGATIVE: &str = "text, letters, watermark, logo, signature, frame, border, vignette, people, face, car, user interface, lowres, blurry, jpeg artifacts, colour, oversaturated, grey haze, fog, flat grey, bubbles, droplets";

/// The housing's surface: brushed dark titanium.
const HOUSING_METAL: Plate = Plate {
    id: "housing_metal",
    file: "housing_metal.png",
    prompt: "seamless texture, macro photograph of brushed titanium metal plate, fine straight parallel brushing lines running horizontally, subtle anisotropic sheen, faint machining marks, dark graphite grey metal, even studio lighting, crisp, high detail, monochrome",
    negative: "text, letters, watermark, logo, signature, frame, border, vignette, people, face, car, user interface, lowres, blurry, jpeg artifacts, colour, oversaturated, scratches, rust, stains, rivets, screws, holes, diagonal lines, curved lines",
    seed: 2711,
    floor: 0.0,
    note: "the housing's surface in the Blender render (base colour 0.05..0.17 and roughness 0.40..0.22 follow its luminance)",
};

/// The pool's and vials' mirror surface: rippled liquid chrome.
const COLUMN_REFLECTION: Plate = Plate {
    id: "column_reflection",
    file: "column_reflection.png",
    prompt: "seamless texture, macro photograph of rippled liquid mercury surface, polished liquid chrome reflecting a dark photo studio, thin bright curved softbox reflection lines bending over gentle ripples, deep pure black background, high contrast, monochrome, crisp, high detail",
    negative: PLATE_NEGATIVE,
    seed: 2707,
    floor: 0.05,
    note: "mapped at full strength onto the pool surface and the vial liquids, scrolled by the slosh (tinted at runtime)",
};

/// Builds every asset of the set (the housing plate first: the instrument render reads it).
pub fn build(ctx: &mut Ctx) -> Result<()> {
    comfy_plate(ctx, &HOUSING_METAL)?;
    instrument(ctx)?;
    comfy_plate(ctx, &COLUMN_REFLECTION)
}

/// The instrument render parameters (geometry matches the cluster's `Geom`).
fn instrument_params() -> serde_json::Value {
    // Two objects merged: one json! literal this size exceeds the macro recursion limit.
    let mut geometry = json!({
        "channel_r": 2.14, "tube_r": 0.22, "wall": 0.035,
        "start_deg": 150.0, "sweep_deg": 240.0,
        "ampoule_r": 1.40, "ampoule_depth": 0.5,
        "cap_from_deg": 22.8, "cap_to_deg": 40.0, "cap_sag": 0.12, "cap_r": 0.045,
        "beads": 11, "bead_arc": 2.54, "bead_a0": 245.0, "bead_step": 5.0, "bead_r": 0.08,
        "blind_r": 0.12, "blind_h": 0.45,
        "vials": [[-470.0, -60.0, -470.0, 150.0], [-400.0, -60.0, -400.0, 150.0], [350.0, 150.0, 530.0, 150.0]],
    });
    let render = json!({
        "full_w": 14.4, "full_h": 6.0, "full_cy": 0.0,
        "core_w": 5.2, "core_h": 4.2, "core_cy": 0.5, "ppu": 200.0,
        "key": 1400.0, "rim": 420.0, "studio": 0.32, "mirror_world": 1.0, "aniso": 0.55,
        "base_lo": 0.01, "base_hi": 0.075, "zenith": 0.55, "pool_zenith": 0.04,
        "rough_hi": 0.42, "rough_lo": 0.2, "grain_scale": 0.42,
        "samples": 160, "seed": 2701, "exposure": 0.0,
    });
    if let (Some(g), Some(r)) = (geometry.as_object_mut(), render.as_object()) {
        g.extend(r.clone());
    }
    geometry
}

/// Loads a straight-alpha layer and records it in the ledger.
fn straight_layer(ctx: &mut Ctx, out: &std::path::Path, file: &str, generator: String, qa: &str) -> Result<()> {
    let layer = img::load(&out.join(file))?.to_channels(4);
    let stem = file.trim_end_matches(".png");
    ctx.image(
        &format!("kinetic_liquid_metal/{stem}"),
        &format!("{DIR}/{file}"),
        &layer,
        Format::Png8,
        Spec::new("kinetic_liquid_metal", "color", generator, CLUSTERS)
            .alpha("straight")
            .qa(qa),
    )
}

fn instrument(ctx: &mut Ctx) -> Result<()> {
    let params = instrument_params();
    let body = format!("{}\n{}", recipes::fluid::FLUID_HELPERS, INSTRUMENT);
    let brushed = ctx.paths.root.join(DIR).join(HOUSING_METAL.file);
    let brushed_bytes = crate::ctx::read(&brushed)?;
    let fp = fingerprint(&[
        recipes::PRELUDE.as_bytes(),
        body.as_bytes(),
        params.to_string().as_bytes(),
        &brushed_bytes,
        b"post-v4-detached",
    ]);
    ctx.job("kinetic_liquid_metal/instrument", &fp, |ctx| {
        let out = ctx.scratch("klm_instrument")?;
        let mut p = params.clone();
        p["out"] = json!(out.to_string_lossy());
        p["brushed"] = json!(brushed.to_string_lossy());
        blender::run(&ctx.paths, "klm_instrument", &body, &p)?;
        let geometry = "1 u = 100 local px, origin = the instrument centre (local (0, -40)); 240° channel R 2.14 u, tube r 0.22, wall 0.035; ampoule R 1.40 squashed 0.5; capillary 22.8° → 40°; 11 dark-glass beads r 0.08 set into the boss at r 2.54 from 245° to 295°; free-standing THR / BRK test tubes at x -470 / -400 (y -60..150) and the G vial (x 350..530, y 150), each sealed end in a machined titanium cap";
        let light = "procedural zenith studio 0.32, key strip upper left 1400 W, cool rim strip lower right 420 W; orthographic top-down, Cycles 160 spp + denoise, AgX";

        straight_layer(
            ctx,
            &out,
            "housing.png",
            format!("blender:kinetic_liquid_metal::INSTRUMENT layer 1 (machined boss R 2.68 u with a turned channel trough, ampoule cup, capillary groove and 11 bead sockets, black-chrome cup bezel, dark satin-glass beads under glossy-only blinds, bevelled titanium caps on the free-standing tubes and vial; anisotropic brushed titanium, base 0.01..0.075 and roughness 0.42..0.2 from housing_metal.png; {light}; {geometry}) seed=2701"),
            "2880x1200 = 1440 x 600 local px at 2 px per local px, centred on local (0, -40); drawn 1:1 under everything",
        )?;
        straight_layer(
            ctx,
            &out,
            "mercury.png",
            format!("blender:kinetic_liquid_metal::INSTRUMENT layer 2 (the channel full of mercury, r 0.179 u; metallic, roughness 0.03, in a dark studio with a soft grey zenith 0.55, a lit ring brightest to the upper left and a cool horizon line; it also reflects the housing; {light}) seed=2701"),
            "1040x840 = 520 x 420 local px at 2 px per local px, centred on local (0, -90); revealed along the arc up to the live rpm",
        )?;
        straight_layer(
            ctx,
            &out,
            "pool.png",
            format!("blender:kinetic_liquid_metal::INSTRUMENT layer 2b (a mercury lens filling the ampoule cup, R 1.353 squashed 0.42, in the dark mirror world with a near-black zenith 0.04: dark reflections, a bright rim, the key's hard highlight; {light}) seed=2701"),
            "same framing as mercury.png; revealed under the live pool surface",
        )?;

        let mut glass = img::load(&out.join("glass_body.png"))?.to_channels(3);
        // The clear body between the rims is black on OLED: only rims, walls and sheen add light.
        img::crush_blacks(&mut glass, GLASS_BLACK_FLOOR);
        // Light on black as straight alpha (alpha = the brightest channel, colour divided by it), so
        // the overlay composites it as light over the liquid without writing coverage where the
        // glass is clear (an opaque additive layer would show as a black box over the game).
        let glass = Img::from_fn(glass.w, glass.h, 4, |x, y| {
            let (r, g, b) = (glass.get(x, y, 0), glass.get(x, y, 1), glass.get(x, y, 2));
            let a = r.max(g).max(b);
            if a <= 1e-4 {
                [0.0, 0.0, 0.0, 0.0]
            } else {
                [r / a, g / a, b / a, a]
            }
        });
        ctx.image(
            "kinetic_liquid_metal/glass_body",
            &format!("{DIR}/glass_body.png"),
            &glass,
            Format::Png8,
            Spec::new(
                "kinetic_liquid_metal",
                "color",
                format!("blender:kinetic_liquid_metal::INSTRUMENT layer 3 (hollow borosilicate channel, ampoule, capillary and three free-standing vials, IOR 1.47 roughness 0.012; world black to camera and transmission; {light}) seed=2701"),
                CLUSTERS,
            )
            .alpha("straight")
            .qa("same framing as housing.png; body floor 0.035 crushed to #000, then alpha = the brightest channel (light on black as straight alpha), so only rims, walls and sheen add light over the liquid"),
        )
    })
}

fn comfy_plate(ctx: &mut Ctx, plate: &Plate) -> Result<()> {
    let wf_path = ctx.paths.forge_dir().join("workflows").join("sdxl_plate.json");
    let workflow = String::from_utf8_lossy(&crate::ctx::read(&wf_path)?).to_string();
    let gen_fp = fingerprint(&[
        workflow.as_bytes(),
        plate.prompt.as_bytes(),
        plate.negative.as_bytes(),
        &plate.seed.to_le_bytes(),
    ]);
    let fp = fingerprint(&[
        gen_fp.as_bytes(),
        &PLATE_SIZE.to_le_bytes(),
        &plate.floor.to_le_bytes(),
        b"plate-post-v1",
    ]);
    let id = format!("kinetic_liquid_metal/{}", plate.id);
    ctx.job(&id, &fp, |ctx| {
        let raw_path = ctx.scratch("comfy")?.join(format!("klm_{}.png", plate.id));
        let raw_fp_path = raw_path.with_extension("fp");
        let cached = raw_path.exists()
            && std::fs::read_to_string(&raw_fp_path)
                .map(|s| s == gen_fp)
                .unwrap_or(false);
        if !cached {
            let c = Comfy::connect(&ctx.paths)?;
            let mut params = Map::new();
            params.insert("prompt".into(), json!(plate.prompt));
            params.insert("negative".into(), json!(plate.negative));
            params.insert("seed".into(), json!(plate.seed));
            params.insert("steps".into(), json!(32));
            params.insert("cfg".into(), json!(6.5));
            params.insert("width".into(), json!(1024));
            params.insert("height".into(), json!(1024));
            params.insert("prefix".into(), json!(format!("fh6_klm_{}", plate.id)));
            let wf = comfy::patch(&workflow, &params)?;
            let images = c.run(&wf, Duration::from_secs(900))?;
            let bytes = images.first().ok_or_else(|| tool_err("comfyui", "no image"))?;
            img::write_file(&raw_path, bytes)?;
            img::write_file(&raw_fp_path, gen_fp.as_bytes())?;
        }
        let mut master = img::load(&raw_path)?.to_channels(3);
        if plate.floor > 0.0 {
            img::crush_blacks(&mut master, plate.floor);
        }
        let seamless = img::make_seamless(&master, 0.2);
        let small = if seamless.w != PLATE_SIZE {
            seamless.resize(PLATE_SIZE, PLATE_SIZE, true)
        } else {
            seamless
        };
        // Luminance only.
        let out = Img::from_fn(small.w, small.h, 3, |x, y| {
            let l = img::luma(small.get(x, y, 0), small.get(x, y, 1), small.get(x, y, 2));
            [l, l, l, 1.0]
        });
        let floor = if plate.floor > 0.0 {
            format!("blacks below {:.0}% crushed to #000; ", plate.floor * 100.0)
        } else {
            String::new()
        };
        let qa = format!(
            "SDXL 1024² → 4x-UltraSharp 4096² → {PLATE_SIZE} px; {floor}seamless, tile seam score {:.2}; luminance only; {}",
            img::tile_seam_score(&out),
            plate.note
        );
        ctx.image(
            &id,
            &format!("{DIR}/{}", plate.file),
            &out,
            Format::Png8,
            Spec::new(
                "kinetic_liquid_metal",
                "color",
                format!(
                    "comfyui:workflows/sdxl_plate.json (SDXL base 1.0 + 4x-UltraSharp, dpmpp_2m karras 32 steps cfg 6.5) seed={} prompt=\"{}\"",
                    plate.seed, plate.prompt
                ),
                CLUSTERS,
            )
            .alpha("additive")
            .tile()
            .licence("CreativeML Open RAIL++-M output (SDXL); MIT (asset-forge)")
            .qa(qa),
        )
    })
}
