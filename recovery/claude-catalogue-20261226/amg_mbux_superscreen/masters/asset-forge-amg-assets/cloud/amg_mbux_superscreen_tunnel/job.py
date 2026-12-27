
import bpy, bmesh, sys, json, math, os, random
from mathutils import Vector, Matrix, Euler

ARGS = json.load(open(sys.argv[sys.argv.index('--') + 1], encoding='utf-8'))
OUT = ARGS['out']
os.makedirs(OUT, exist_ok=True)
SEED = int(ARGS.get('seed', 0))
random.seed(SEED)

def log(*a):
    print('[forge]', *a, flush=True)

def reset():
    bpy.ops.wm.read_factory_settings(use_empty=True)
    sc = bpy.context.scene
    sc.frame_set(1)
    return sc

def gpu_cycles(sc, samples=64, denoise=True, bounces=12):
    sc.render.engine = 'CYCLES'
    prefs = bpy.context.preferences.addons['cycles'].preferences
    dev = 'CPU'
    for t in ('OPTIX', 'CUDA'):
        try:
            prefs.compute_device_type = t
            prefs.get_devices()
            ok = False
            for d in prefs.devices:
                d.use = (d.type == t)
                ok = ok or d.use
            if ok:
                dev = 'GPU'
                break
        except Exception as e:
            log('device', t, e)
    sc.cycles.device = dev
    sc.cycles.samples = samples
    sc.cycles.use_adaptive_sampling = False
    sc.cycles.seed = SEED
    sc.cycles.use_denoising = denoise
    if denoise:
        try:
            sc.cycles.denoiser = 'OPTIX' if dev == 'GPU' else 'OPENIMAGEDENOISE'
        except Exception:
            pass
    sc.cycles.max_bounces = bounces
    sc.cycles.transmission_bounces = bounces
    sc.cycles.glossy_bounces = min(bounces, 8)
    sc.cycles.caustics_reflective = True
    sc.cycles.caustics_refractive = True
    sc.render.film_transparent = True
    sc.render.filter_size = 1.2
    return dev

def resolution(sc, w, h):
    sc.render.resolution_x = int(w)
    sc.render.resolution_y = int(h)
    sc.render.resolution_percentage = 100

def view(sc, name='AgX', look=None, exposure=0.0):
    for n in (name, 'Standard'):
        try:
            sc.view_settings.view_transform = n
            break
        except Exception:
            pass
    try:
        sc.view_settings.look = look if look else 'None'
    except Exception:
        pass
    sc.view_settings.exposure = exposure
    sc.view_settings.gamma = 1.0

def link(ob):
    bpy.context.scene.collection.objects.link(ob)
    return ob

def ortho_cam(sc, width, center=(0.0, 0.0), z=20.0, clip_end=100.0):
    cd = bpy.data.cameras.new('cam')
    cd.type = 'ORTHO'
    cd.ortho_scale = width
    cd.sensor_fit = 'HORIZONTAL'
    cd.clip_start = 0.001
    cd.clip_end = clip_end
    cam = bpy.data.objects.new('cam', cd)
    cam.location = (center[0], center[1], z)
    cam.rotation_euler = (0.0, 0.0, 0.0)
    link(cam)
    sc.camera = cam
    return cam

def persp_cam(sc, loc, target, lens=50.0, clip_end=500.0):
    cd = bpy.data.cameras.new('cam')
    cd.lens = lens
    cd.sensor_fit = 'HORIZONTAL'
    cd.clip_start = 0.01
    cd.clip_end = clip_end
    cam = bpy.data.objects.new('cam', cd)
    cam.location = loc
    d = Vector(target) - Vector(loc)
    cam.rotation_euler = d.to_track_quat('-Z', 'Y').to_euler()
    link(cam)
    sc.camera = cam
    return cam

def mesh_obj(name, bm):
    me = bpy.data.meshes.new(name)
    bm.to_mesh(me)
    bm.free()
    ob = bpy.data.objects.new(name, me)
    link(ob)
    return ob

def new_mat(name):
    m = bpy.data.materials.new(name)
    try:
        m.use_nodes = True
    except Exception:
        pass
    nt = m.node_tree
    nt.nodes.clear()
    return m, nt

def node(nt, kind, **kw):
    n = nt.nodes.new(kind)
    for k, v in kw.items():
        setattr(n, k, v)
    return n

def lk(nt, a, b):
    nt.links.new(a, b)

def math_node(nt, op, a=None, b=None, va=0.0, vb=0.0):
    n = node(nt, 'ShaderNodeMath', operation=op)
    if a is not None:
        lk(nt, a, n.inputs[0])
    else:
        n.inputs[0].default_value = va
    if b is not None:
        lk(nt, b, n.inputs[1])
    else:
        n.inputs[1].default_value = vb
    return n.outputs[0]

def emission_out(nt, color_socket, strength=1.0):
    em = node(nt, 'ShaderNodeEmission')
    em.inputs['Strength'].default_value = strength
    lk(nt, color_socket, em.inputs['Color'])
    out = node(nt, 'ShaderNodeOutputMaterial')
    lk(nt, em.outputs[0], out.inputs['Surface'])
    return em

def data_material(hmin=0.0, hmax=1.0):
    # Emission = (Nx*0.5+0.5, Ny*0.5+0.5, (z-hmin)/(hmax-hmin)); top-down ortho => world N = tangent N.
    m, nt = new_mat('forge_data')
    geo = node(nt, 'ShaderNodeNewGeometry')
    sn = node(nt, 'ShaderNodeSeparateXYZ')
    lk(nt, geo.outputs['Normal'], sn.inputs[0])
    sp = node(nt, 'ShaderNodeSeparateXYZ')
    lk(nt, geo.outputs['Position'], sp.inputs[0])
    nx = math_node(nt, 'MULTIPLY_ADD', sn.outputs['X'])
    nx.node.inputs[1].default_value = 0.5
    nx.node.inputs[2].default_value = 0.5
    ny = math_node(nt, 'MULTIPLY_ADD', sn.outputs['Y'])
    ny.node.inputs[1].default_value = 0.5
    ny.node.inputs[2].default_value = 0.5
    hz = node(nt, 'ShaderNodeMapRange', clamp=True)
    lk(nt, sp.outputs['Z'], hz.inputs['Value'])
    hz.inputs['From Min'].default_value = hmin
    hz.inputs['From Max'].default_value = hmax
    c = node(nt, 'ShaderNodeCombineXYZ')
    lk(nt, nx, c.inputs[0])
    lk(nt, ny, c.inputs[1])
    lk(nt, hz.outputs['Result'], c.inputs[2])
    emission_out(nt, c.outputs[0])
    return m

def ao_material(distance=0.2, samples=16):
    m, nt = new_mat('forge_ao')
    ao = node(nt, 'ShaderNodeAmbientOcclusion', samples=samples, only_local=False)
    ao.inputs['Distance'].default_value = distance
    ao.inputs['Color'].default_value = (1, 1, 1, 1)
    emission_out(nt, ao.outputs['Color'])
    return m

def render_data(sc, path, mat, samples=16):
    # Exact data pass: no denoise, no view transform (EXR is scene-linear).
    gpu_cycles(sc, samples=samples, denoise=False, bounces=4)
    sc.render.filter_size = 1.0
    vl = sc.view_layers[0]
    vl.material_override = mat
    save(sc, path, exr=True)
    vl.material_override = None

def save(sc, path, exr=False, depth='16', mode='RGBA'):
    s = sc.render.image_settings
    if exr:
        s.file_format = 'OPEN_EXR'
        s.color_depth = '32'
        try:
            s.exr_codec = 'ZIP'
        except Exception:
            pass
    else:
        s.file_format = 'PNG'
        s.color_depth = depth
        s.compression = 15
    s.color_mode = mode
    sc.render.filepath = path
    bpy.ops.render.render(write_still=True)
    log('wrote', path)

def studio_world(sc, strength=1.0, hdri='studio.exr', rotation=0.0, visible=False):
    w = bpy.data.worlds.new('forge_world')
    sc.world = w
    try:
        w.use_nodes = True
    except Exception:
        pass
    nt = w.node_tree
    nt.nodes.clear()
    out = node(nt, 'ShaderNodeOutputWorld')
    bg = node(nt, 'ShaderNodeBackground')
    bg.inputs['Strength'].default_value = strength
    lk(nt, bg.outputs[0], out.inputs['Surface'])
    folder = bpy.utils.system_resource('DATAFILES', path='studiolights/world')
    path = os.path.join(folder, hdri) if folder else ''
    if path and os.path.isfile(path):
        env = node(nt, 'ShaderNodeTexEnvironment')
        env.image = bpy.data.images.load(path, check_existing=True)
        tc = node(nt, 'ShaderNodeTexCoord')
        mp = node(nt, 'ShaderNodeMapping')
        mp.inputs['Rotation'].default_value = (0.0, 0.0, rotation)
        lk(nt, tc.outputs['Generated'], mp.inputs['Vector'])
        lk(nt, mp.outputs[0], env.inputs['Vector'])
        lk(nt, env.outputs['Color'], bg.inputs['Color'])
        log('hdri', path)
    else:
        bg.inputs['Color'].default_value = (0.05, 0.05, 0.06, 1.0)
        log('hdri missing, flat world')
    try:
        w.cycles_visibility.camera = visible
    except Exception:
        pass
    return w

def area_light(name, loc, target, size, energy, color=(1.0, 1.0, 1.0), size_y=None):
    ld = bpy.data.lights.new(name, 'AREA')
    ld.energy = energy
    ld.color = color
    ld.shape = 'RECTANGLE'
    ld.size = size
    ld.size_y = size_y if size_y else size
    ob = bpy.data.objects.new(name, ld)
    ob.location = loc
    ob.rotation_euler = (Vector(target) - Vector(loc)).to_track_quat('-Z', 'Y').to_euler()
    link(ob)
    return ob

def outline(kind, w, h, r=0.0, n=5.0, segs=96):
    # Closed CCW outline of a rounded rect, pill, superellipse squircle or ellipse, centred at 0.
    pts = []
    if kind == 'pill':
        kind = 'rrect'
        r = min(w, h) * 0.5
    if kind == 'rrect':
        r = min(r, w * 0.5, h * 0.5)
        cx, cy = w * 0.5 - r, h * 0.5 - r
        for (sx, sy, a0) in ((1, 1, 0.0), (-1, 1, 90.0), (-1, -1, 180.0), (1, -1, 270.0)):
            for i in range(segs + 1):
                a = math.radians(a0 + 90.0 * i / segs)
                pts.append((sx * cx + r * math.cos(a), sy * cy + r * math.sin(a)))
    elif kind == 'squircle':
        m = segs * 4
        for i in range(m):
            t = 2.0 * math.pi * i / m
            c, s = math.cos(t), math.sin(t)
            x = math.copysign(abs(c) ** (2.0 / n), c) * w * 0.5
            y = math.copysign(abs(s) ** (2.0 / n), s) * h * 0.5
            pts.append((x, y))
    else:
        m = segs * 4
        for i in range(m):
            t = 2.0 * math.pi * i / m
            pts.append((math.cos(t) * w * 0.5, math.sin(t) * h * 0.5))
    clean = []
    for p in pts:
        if not clean or (abs(p[0] - clean[-1][0]) + abs(p[1] - clean[-1][1])) > 1e-7:
            clean.append(p)
    if len(clean) > 2 and abs(clean[0][0] - clean[-1][0]) + abs(clean[0][1] - clean[-1][1]) < 1e-7:
        clean.pop()
    return clean

def plate_mesh(name, pts, thick, bevel, segs=32, profile=0.5):
    # A slab from the outline with its top edge bevelled: flat top, smooth rounded rim.
    bm = bmesh.new()
    verts = [bm.verts.new((x, y, 0.0)) for (x, y) in pts]
    face = bm.faces.new(verts)
    bm.normal_update()
    if face.normal.z < 0:
        face.normal_flip()
    res = bmesh.ops.extrude_face_region(bm, geom=[face])
    top_verts = [g for g in res['geom'] if isinstance(g, bmesh.types.BMVert)]
    bmesh.ops.translate(bm, vec=(0.0, 0.0, thick), verts=top_verts)
    tops = [g for g in res['geom'] if isinstance(g, bmesh.types.BMFace)]
    bmesh.ops.delete(bm, geom=[face], context='FACES_ONLY')
    if bevel > 0:
        edges = list(tops[0].edges)
        bmesh.ops.bevel(bm, geom=edges, offset=bevel, offset_type='OFFSET', segments=segs,
                        profile=profile, affect='EDGES', clamp_overlap=True)
    bm.normal_update()
    big = max(bm.faces, key=lambda f: f.calc_area())
    for f in bm.faces:
        f.smooth = f is not big
    return mesh_obj(name, bm)

def done():
    print('FORGE-OK', flush=True)


sc = reset()
gpu_cycles(sc, samples=ARGS.get('samples', 160), denoise=True, bounces=6)
sc.render.film_transparent = True
view(sc, 'Standard')
S = float(ARGS['scale'])
X0, Y0, X1, Y1 = [float(v) for v in ARGS['rect']]
RINGS = ARGS['rings']
SEG = 256

def ring_pts(cx, cy, r, z):
    return [(cx + r * math.cos(2.0 * math.pi * i / SEG), -(cy + r * math.sin(2.0 * math.pi * i / SEG)), z) for i in range(SEG)]

# The wall: one loft from each ring to the next (screen y down -> Blender y up).
bm = bmesh.new()
loops = [[bm.verts.new(p) for p in ring_pts(*rg)] for rg in RINGS]
for a, b in zip(loops[:-1], loops[1:]):
    for k in range(SEG):
        bm.faces.new((a[k], a[(k + 1) % SEG], b[(k + 1) % SEG], b[k]))
bmesh.ops.recalc_face_normals(bm, faces=bm.faces)
for f in bm.faces:
    if f.normal.z < -1e-4:
        f.normal_flip()
wall = mesh_obj('wall', bm)
for p in wall.data.polygons:
    p.use_smooth = True

def dots_tex(NT):
    tc = node(NT, 'ShaderNodeTexCoord')
    mp = node(NT, 'ShaderNodeMapping')
    t = 1.0 / float(ARGS['dot_tile'])
    mp.inputs['Scale'].default_value = (t, t, 1.0)
    lk(NT, tc.outputs['Object'], mp.inputs['Vector'])
    tex = node(NT, 'ShaderNodeTexImage', interpolation='Cubic', extension='REPEAT')
    tex.image = bpy.data.images.load(ARGS['dots'], check_existing=True)
    tex.image.colorspace_settings.name = 'Non-Color'
    lk(NT, mp.outputs[0], tex.inputs['Vector'])
    return tex

# Wall: glossy black-red dielectric plus the halftone glowing at mid depth.
zmin = min(rg[3] for rg in RINGS)
m, NT = new_mat('wall')
bsdf = node(NT, 'ShaderNodeBsdfPrincipled')
bsdf.inputs['Base Color'].default_value = (0.012, 0.0, 0.001, 1.0)
bsdf.inputs['Roughness'].default_value = 0.16
bsdf.inputs['Coat Weight'].default_value = 0.6
bsdf.inputs['Coat Roughness'].default_value = 0.04
tex = dots_tex(NT)
geo = node(NT, 'ShaderNodeNewGeometry')
sp = node(NT, 'ShaderNodeSeparateXYZ')
lk(NT, geo.outputs['Position'], sp.inputs[0])
depth = node(NT, 'ShaderNodeMapRange', clamp=True)
depth.inputs['From Min'].default_value = 0.0
depth.inputs['From Max'].default_value = zmin
lk(NT, sp.outputs['Z'], depth.inputs['Value'])
ramp = node(NT, 'ShaderNodeValToRGB')
el = ramp.color_ramp.elements
el[0].position = 0.0
el[0].color = (0.05, 0.05, 0.05, 1.0)
el[1].position = 1.0
el[1].color = (0.12, 0.12, 0.12, 1.0)
mid = el.new(0.42)
mid.color = (0.55, 0.55, 0.55, 1.0)
lk(NT, depth.outputs['Result'], ramp.inputs['Fac'])
mul = node(NT, 'ShaderNodeMath', operation='MULTIPLY')
lk(NT, tex.outputs['Color'], mul.inputs[0])
lk(NT, ramp.outputs['Color'], mul.inputs[1])
lk(NT, mul.outputs[0], bsdf.inputs['Emission Strength'])
bsdf.inputs['Emission Color'].default_value = (1.0, 1.0, 1.0, 1.0)
out = node(NT, 'ShaderNodeOutputMaterial')
lk(NT, bsdf.outputs[0], out.inputs['Surface'])
wall.data.materials.append(m)

# Ring lines: thin emissive tori, dimmer with depth.
n = len(RINGS)
for i, (cx, cy, r, z) in enumerate(RINGS):
    if i == 0 or i == n - 1:
        continue
    bpy.ops.mesh.primitive_torus_add(major_radius=r, minor_radius=1.6, major_segments=256, minor_segments=12, location=(cx, -cy, z + 0.4))
    tor = bpy.context.active_object
    lm, LNT = new_mat('line%d' % i)
    emission_out(LNT, node(LNT, 'ShaderNodeRGB').outputs[0], strength=6.0 * (1.0 - 0.6 * i / n))
    LNT.nodes['RGB'].outputs[0].default_value = (1.0, 1.0, 1.0, 1.0)
    tor.data.materials.append(lm)

# The halftone inside each crescent: an annular sector fading inwards from the crescent's inner
# edge, at the front (z 0.5).
ccx, ccy, cr, cw, half = [float(v) for v in ARGS['crescent']]
r_out, r_in = cr - cw - 2.0, cr - cw - 52.0
hm, HNT = new_mat('halftone')
htex = dots_tex(HNT)
hgeo = node(HNT, 'ShaderNodeNewGeometry')
hsp = node(HNT, 'ShaderNodeSeparateXYZ')
lk(HNT, hgeo.outputs['Position'], hsp.inputs[0])
dx = node(HNT, 'ShaderNodeMath', operation='SUBTRACT')
lk(HNT, hsp.outputs['X'], dx.inputs[0])
dx.inputs[1].default_value = ccx
dy = node(HNT, 'ShaderNodeMath', operation='ADD')
lk(HNT, hsp.outputs['Y'], dy.inputs[0])
dy.inputs[1].default_value = ccy
cxyz = node(HNT, 'ShaderNodeCombineXYZ')
lk(HNT, dx.outputs[0], cxyz.inputs[0])
lk(HNT, dy.outputs[0], cxyz.inputs[1])
vlen = node(HNT, 'ShaderNodeVectorMath', operation='LENGTH')
lk(HNT, cxyz.outputs[0], vlen.inputs[0])
fall = node(HNT, 'ShaderNodeMapRange', clamp=True)
fall.inputs['From Min'].default_value = r_in
fall.inputs['From Max'].default_value = r_out
fall.inputs['To Min'].default_value = 0.0
fall.inputs['To Max'].default_value = 0.8
lk(HNT, vlen.outputs['Value'], fall.inputs['Value'])
hmul = node(HNT, 'ShaderNodeMath', operation='MULTIPLY')
lk(HNT, htex.outputs['Color'], hmul.inputs[0])
lk(HNT, fall.outputs['Result'], hmul.inputs[1])
emission_out(HNT, htex.outputs['Color'], strength=1.0)
em = [nd for nd in HNT.nodes if nd.bl_idname == 'ShaderNodeEmission'][0]
lk(HNT, hmul.outputs[0], em.inputs['Strength'])
for side in (-1.0, 1.0):
    bm = bmesh.new()
    NA = 96
    inner, outer = [], []
    for i in range(NA + 1):
        # Fill t from the bottom tip to the top tip; the sector narrows with the crescent's taper.
        t = i / NA
        a = math.radians(180.0 - half + 2.0 * half * t)
        taper = max(math.sin(math.pi * t), 0.0) ** 0.7
        ro = cr - cw * taper - 2.0
        ri = ro - 50.0 * taper - 0.5
        x, y = math.cos(a), math.sin(a)
        if side > 0:
            x = -x
        outer.append(bm.verts.new((ccx + x * ro, -(ccy + y * ro), 0.5)))
        inner.append(bm.verts.new((ccx + x * ri, -(ccy + y * ri), 0.5)))
    for i in range(NA):
        bm.faces.new((outer[i], outer[i + 1], inner[i + 1], inner[i]))
    bmesh.ops.recalc_face_normals(bm, faces=bm.faces)
    for f in bm.faces:
        if f.normal.z < -1e-4:
            f.normal_flip()
    sector = mesh_obj('sector', bm)
    sector.data.materials.append(hm)

# The inner red arcs: on the real display a short, brighter arc of the third ring stands at 9 and
# 3 o'clock round the disc, echoing the crescents.
icx, icy, ir, iz = RINGS[3]
am, ANT = new_mat('inner_arc')
emission_out(ANT, node(ANT, 'ShaderNodeRGB').outputs[0], strength=4.0)
ANT.nodes['RGB'].outputs[0].default_value = (1.0, 1.0, 1.0, 1.0)
for side in (-1.0, 1.0):
    bm = bmesh.new()
    NA = 64
    inner, outer = [], []
    for i in range(NA + 1):
        t = i / NA
        a = math.radians(180.0 - 38.0 + 76.0 * t)
        wdt = 7.0 * max(math.sin(math.pi * t), 0.0) ** 0.7 + 0.5
        x, y = math.cos(a), math.sin(a)
        if side > 0:
            x = -x
        outer.append(bm.verts.new((icx + x * (ir + 1.0), -(icy + y * (ir + 1.0)), iz + 0.6)))
        inner.append(bm.verts.new((icx + x * (ir - wdt), -(icy + y * (ir - wdt)), iz + 0.6)))
    for i in range(NA):
        bm.faces.new((outer[i], outer[i + 1], inner[i + 1], inner[i]))
    bmesh.ops.recalc_face_normals(bm, faces=bm.faces)
    for f in bm.faces:
        if f.normal.z < -1e-4:
            f.normal_flip()
    arc = mesh_obj('inner_arc', bm)
    arc.data.materials.append(am)

w = bpy.data.worlds.new('black')
sc.world = w
w.use_nodes = True
w.node_tree.nodes['Background'].inputs['Strength'].default_value = 0.0
span_x, span_y = X1 - X0, Y1 - Y0
resolution(sc, round(span_x * S), round(span_y * S))
ortho_cam(sc, span_x, center=((X0 + X1) * 0.5, -(Y0 + Y1) * 0.5), z=60.0, clip_end=800.0)
save(sc, os.path.join(OUT, ARGS['file']), depth='16', mode='RGBA')
done()

