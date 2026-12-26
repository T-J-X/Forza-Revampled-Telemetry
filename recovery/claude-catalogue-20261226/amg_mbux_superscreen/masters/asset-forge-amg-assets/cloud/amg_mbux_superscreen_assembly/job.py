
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
gpu_cycles(sc, samples=ARGS.get('samples', 128), denoise=True, bounces=8)
sc.render.film_transparent = True
view(sc, 'Standard')
S = float(ARGS['scale'])
X0, Y0, X1, Y1 = [float(v) for v in ARGS['rect']]
SEG = 384

def P(x, y, z=0.0):
    # screen px (y down) -> Blender (y up)
    return (x, -y, z)

def metal_rough(NT, base_rough, scale_px=40.0):
    # Brushed grain: the ComfyUI metal macro when given, else stretched noise.
    tc = node(NT, 'ShaderNodeTexCoord')
    mp = node(NT, 'ShaderNodeMapping')
    lk(NT, tc.outputs['Object'], mp.inputs['Vector'])
    if ARGS.get('metal'):
        t = 1.0 / float(ARGS.get('metal_tile', 512.0))
        mp.inputs['Scale'].default_value = (t, t, 1.0)
        tex = node(NT, 'ShaderNodeTexImage', interpolation='Cubic', extension='REPEAT')
        tex.image = bpy.data.images.load(ARGS['metal'], check_existing=True)
        tex.image.colorspace_settings.name = 'Non-Color'
        lk(NT, mp.outputs[0], tex.inputs['Vector'])
        src = tex.outputs['Color']
    else:
        mp.inputs['Scale'].default_value = (1.0 / scale_px, 1.0 / (scale_px * 0.04), 1.0)
        tex = node(NT, 'ShaderNodeTexNoise')
        tex.inputs['Scale'].default_value = 1.0
        tex.inputs['Detail'].default_value = 8.0
        lk(NT, mp.outputs[0], tex.inputs['Vector'])
        src = tex.outputs['Fac']
    mr = node(NT, 'ShaderNodeMapRange', clamp=True)
    mr.inputs['To Min'].default_value = base_rough * 0.7
    mr.inputs['To Max'].default_value = base_rough * 1.35
    lk(NT, src, mr.inputs['Value'])
    return mr.outputs['Result']

def metal_mat(name, base, rough, aniso=0.5):
    m, NT = new_mat(name)
    b = node(NT, 'ShaderNodeBsdfPrincipled')
    b.inputs['Base Color'].default_value = (base[0], base[1], base[2], 1.0)
    b.inputs['Metallic'].default_value = 1.0
    lk(NT, metal_rough(NT, rough), b.inputs['Roughness'])
    try:
        b.inputs['Anisotropic'].default_value = aniso
    except Exception:
        pass
    o = node(NT, 'ShaderNodeOutputMaterial')
    lk(NT, b.outputs[0], o.inputs['Surface'])
    return m


RINGS = ARGS['rings']          # [cx, cy, r] the ring ribs, far end .. crescents
HZ = float(ARGS['horizon'])
DEPTH = float(ARGS['depth'])

def screen_y_mask(NT, y_from, y_to, lo, hi):
    # a factor that runs lo -> hi as the screen y goes from y_from to y_to (Blender Y = -y)
    geo = node(NT, 'ShaderNodeNewGeometry')
    sp = node(NT, 'ShaderNodeSeparateXYZ')
    lk(NT, geo.outputs['Position'], sp.inputs[0])
    mr = node(NT, 'ShaderNodeMapRange', clamp=True)
    mr.inputs['From Min'].default_value = -y_from
    mr.inputs['From Max'].default_value = -y_to
    mr.inputs['To Min'].default_value = lo
    mr.inputs['To Max'].default_value = hi
    lk(NT, sp.outputs['Y'], mr.inputs['Value'])
    return mr.outputs['Result'], sp

def flat(name, pts, z, mat):
    bm = bmesh.new()
    vv = [bm.verts.new(P(x, y, z)) for x, y in pts]
    bm.faces.new(vv)
    bmesh.ops.recalc_face_normals(bm, faces=bm.faces)
    for f in bm.faces:
        if f.normal.z < 0:
            f.normal_flip()
    ob = mesh_obj(name, bm)
    ob.data.materials.append(mat)
    return ob

# The ring ribs: thin satin-graphite tori, the far ones deeper; nearly clear above the horizon so
# the sky shows through (the cluster lights them as the rev counter and fades them the same way).
n = len(RINGS)
for k, (cx, cy, r) in enumerate(RINGS):
    u = (k + 1) / n
    z = -DEPTH * (1.0 - u)
    w = 1.3 + 2.2 * u
    bpy.ops.mesh.primitive_torus_add(major_radius=r, minor_radius=w * 0.5, major_segments=SEG, minor_segments=12, location=P(cx, cy, z + w * 0.3))
    tor = bpy.context.active_object
    tor.scale = (1.0, 1.0, 0.6)
    bpy.ops.object.shade_smooth()
    g = 0.12 - 0.04 * u
    m, NT = new_mat('ring%d' % k)
    b = node(NT, 'ShaderNodeBsdfPrincipled')
    b.inputs['Base Color'].default_value = (g, g * 1.02, g * 1.08, 1.0)
    b.inputs['Metallic'].default_value = 1.0
    lk(NT, metal_rough(NT, 0.65), b.inputs['Roughness'])
    clear, _ = screen_y_mask(NT, HZ - 90.0, HZ - 2.0, 0.95, 0.0)
    tr = node(NT, 'ShaderNodeBsdfTransparent')
    mx = node(NT, 'ShaderNodeMixShader')
    lk(NT, clear, mx.inputs['Fac']); lk(NT, b.outputs[0], mx.inputs[1]); lk(NT, tr.outputs[0], mx.inputs[2])
    o = node(NT, 'ShaderNodeOutputMaterial'); lk(NT, mx.outputs[0], o.inputs['Surface'])
    tor.data.materials.append(m)

# The road: a dark wedge lit from the horizon and bright edge lines that fade towards the viewer
# (the cluster draws the scrolling lane dashes and the horizon line, which leans with lateral G).
ft, fth, fb, fbh = [float(v) for v in ARGS['floor']]
m, NT = new_mat('road')
rl, _ = screen_y_mask(NT, ft, fb, 0.0, 1.0)
rr = node(NT, 'ShaderNodeValToRGB')
fe = rr.color_ramp.elements
fe[0].position = 0.0; fe[0].color = (0.075, 0.085, 0.105, 1.0)
fe[1].position = 1.0; fe[1].color = (0.0004, 0.0004, 0.0005, 1.0)
e = fe.new(0.28); e.color = (0.010, 0.011, 0.014, 1.0)
lk(NT, rl, rr.inputs['Fac'])
alb = ARGS.get('asphalt_albedo', '')
if alb and os.path.exists(alb):
    # Asphalt (the prebuild kit's seamless wet asphalt): its albedo modulates the horizon's light,
    # and its normal and roughness catch the key light, so the road reads as a surface.
    tc = node(NT, 'ShaderNodeTexCoord')
    mp = node(NT, 'ShaderNodeMapping')
    mp.inputs['Scale'].default_value = (1.0 / 180.0, 1.0 / 180.0, 1.0)
    lk(NT, tc.outputs['Object'], mp.inputs['Vector'])
    def asphalt_tex(path, colour):
        t = node(NT, 'ShaderNodeTexImage')
        t.image = bpy.data.images.load(path)
        if not colour:
            t.image.colorspace_settings.name = 'Non-Color'
        lk(NT, mp.outputs[0], t.inputs['Vector'])
        return t
    ta = asphalt_tex(alb, True)
    mul = node(NT, 'ShaderNodeMix', data_type='RGBA', blend_type='MULTIPLY')
    mul.inputs[0].default_value = 0.85
    lk(NT, rr.outputs['Color'], mul.inputs[6])
    lk(NT, ta.outputs['Color'], mul.inputs[7])
    rb = node(NT, 'ShaderNodeBsdfPrincipled')
    rb.inputs['Base Color'].default_value = (0.02, 0.02, 0.022, 1.0)
    rb.inputs['Roughness'].default_value = 0.55
    lk(NT, mul.outputs[2], rb.inputs['Emission Color'])
    rb.inputs['Emission Strength'].default_value = float(ARGS.get('asphalt_gain', 3.0))
    rough = ARGS.get('asphalt_rough', '')
    if rough and os.path.exists(rough):
        lk(NT, asphalt_tex(rough, False).outputs['Color'], rb.inputs['Roughness'])
    nrm = ARGS.get('asphalt_normal', '')
    if nrm and os.path.exists(nrm):
        nm = node(NT, 'ShaderNodeNormalMap')
        nm.inputs['Strength'].default_value = 0.6
        lk(NT, asphalt_tex(nrm, False).outputs['Color'], nm.inputs['Color'])
        lk(NT, nm.outputs[0], rb.inputs['Normal'])
    ro = node(NT, 'ShaderNodeOutputMaterial')
    lk(NT, rb.outputs[0], ro.inputs['Surface'])
else:
    emission_out(NT, rr.outputs['Color'], strength=1.0)
flat('road', [(-fth, ft), (fth, ft), (fbh, fb), (-fbh, fb)], 3.0, m)

def strip(name, a, b, width, z, mat):
    ax, ay = a; bx, by = b
    nx, ny = -(by - ay), (bx - ax)
    l = math.hypot(nx, ny); nx, ny = nx / l * width * 0.5, ny / l * width * 0.5
    return flat(name, [(ax + nx, ay + ny), (bx + nx, by + ny), (bx - nx, by - ny), (ax - nx, ay - ny)], z, mat)

def fading(name, top, bottom, y0, y1):
    mm, MNT = new_mat(name)
    f, _ = screen_y_mask(MNT, y0, y1, top, bottom)
    c = node(MNT, 'ShaderNodeRGB'); c.outputs[0].default_value = (0.80, 0.84, 0.90, 1.0)
    sc_ = node(MNT, 'ShaderNodeVectorMath', operation='SCALE'); lk(MNT, c.outputs[0], sc_.inputs[0]); lk(MNT, f, sc_.inputs['Scale'])
    emission_out(MNT, sc_.outputs[0], strength=1.0)
    return mm

edge_m = fading('edge', 1.0, 0.12, ft, fb)
strip('edge_l', (-fth, ft), (-fbh, fb), 2.2, 3.4, edge_m)
strip('edge_r', (fth, ft), (fbh, fb), 2.2, 3.4, edge_m)

# The side scales: dark plum-charcoal bands with a polished rim on the outer edge and a dim line
# on the inner edge, mirrored.
bcx, bcy, bri, bro, b0, b1 = [float(v) for v in ARGS['band']]
band_m, BNT = new_mat('band')
bb = node(BNT, 'ShaderNodeBsdfPrincipled')
bb.inputs['Base Color'].default_value = (0.0055, 0.005, 0.0075, 1.0)
bb.inputs['Roughness'].default_value = 0.6
bb.inputs['Coat Weight'].default_value = 0.0
bb.inputs['Specular IOR Level'].default_value = 0.12
bb.inputs['Coat Roughness'].default_value = 0.12
bgeo = node(BNT, 'ShaderNodeNewGeometry'); bsp = node(BNT, 'ShaderNodeSeparateXYZ'); lk(BNT, bgeo.outputs['Position'], bsp.inputs[0])
bdx = node(BNT, 'ShaderNodeMath', operation='SUBTRACT'); lk(BNT, bsp.outputs['X'], bdx.inputs[0]); bdx.inputs[1].default_value = bcx
bdy = node(BNT, 'ShaderNodeMath', operation='ADD'); lk(BNT, bsp.outputs['Y'], bdy.inputs[0]); bdy.inputs[1].default_value = bcy
bcv = node(BNT, 'ShaderNodeCombineXYZ'); lk(BNT, bdx.outputs[0], bcv.inputs[0]); lk(BNT, bdy.outputs[0], bcv.inputs[1])
bln = node(BNT, 'ShaderNodeVectorMath', operation='LENGTH'); lk(BNT, bcv.outputs[0], bln.inputs[0])
bmr = node(BNT, 'ShaderNodeMapRange', clamp=True)
bmr.inputs['From Min'].default_value = bri; bmr.inputs['From Max'].default_value = bro
bmr.inputs['To Min'].default_value = 0.0; bmr.inputs['To Max'].default_value = 0.010
lk(BNT, bln.outputs['Value'], bmr.inputs['Value'])
lk(BNT, bmr.outputs['Result'], bb.inputs['Emission Strength'])
bb.inputs['Emission Color'].default_value = (0.75, 0.70, 0.95, 1.0)
bo = node(BNT, 'ShaderNodeOutputMaterial'); lk(BNT, bb.outputs[0], bo.inputs['Surface'])
rim_m = metal_mat('rim', (0.90, 0.92, 0.95), 0.08, 0.0)
lip_m = metal_mat('lip', (0.22, 0.23, 0.26), 0.25, 0.0)
NA = 160
for side in ((-1.0, 1.0) if ARGS.get('bands', True) else ()):
    bm = bmesh.new()
    top, bot = [], []
    for i in range(NA + 1):
        t = i / NA
        a = math.radians(b0 + (b1 - b0) * t)
        taper = 0.72 + 0.28 * math.sin(math.pi * t) ** 0.5
        x, y = math.cos(a), math.sin(a)
        if side > 0:
            x = -x
        ro = bro
        ri = bro - (bro - bri) * taper
        top.append((bcx + x * ro, bcy + y * ro))
        bot.append((bcx + x * ri, bcy + y * ri))
    vt = [bm.verts.new(P(x, y, 4.0)) for x, y in top]
    vb = [bm.verts.new(P(x, y, 4.0)) for x, y in bot]
    for i in range(NA):
        bm.faces.new((vt[i], vt[i + 1], vb[i + 1], vb[i]))
    bmesh.ops.recalc_face_normals(bm, faces=bm.faces)
    for f in bm.faces:
        if f.normal.z < 0:
            f.normal_flip()
    ext = bmesh.ops.extrude_face_region(bm, geom=list(bm.faces))
    moved = [e for e in ext['geom'] if isinstance(e, bmesh.types.BMVert)]
    bmesh.ops.translate(bm, verts=moved, vec=(0.0, 0.0, -6.0))
    bmesh.ops.recalc_face_normals(bm, faces=bm.faces)
    ob = mesh_obj('band', bm)
    bev = ob.modifiers.new('bev', 'BEVEL')
    bev.width = 2.0
    bev.segments = 4
    for p in ob.data.polygons:
        p.use_smooth = True
    ob.data.materials.append(band_m)
    for nm, pts_, depth_, mat_ in (('rim', top, 1.5, rim_m), ('lip', bot, 0.7, lip_m)):
        curve = bpy.data.curves.new(nm, 'CURVE')
        curve.dimensions = '3D'
        curve.bevel_depth = depth_
        curve.bevel_resolution = 6
        spl = curve.splines.new('POLY')
        spl.points.add(NA)
        for i, (x, y) in enumerate(pts_):
            spl.points[i].co = (x, -y, 4.4, 1.0)
        rob = bpy.data.objects.new(nm, curve)
        bpy.context.collection.objects.link(rob)
        rob.data.materials.append(mat_)

studio_world(sc, strength=float(ARGS.get('world', 0.35)), rotation=0.4, visible=False)
span_x, span_y = X1 - X0, Y1 - Y0
resolution(sc, round(span_x * S), round(span_y * S))
ortho_cam(sc, span_x, center=((X0 + X1) * 0.5, -(Y0 + Y1) * 0.5), z=200.0, clip_end=2000.0)
key = None
for i, az in enumerate(ARGS['lights']):
    if key is not None:
        bpy.data.objects.remove(key, do_unlink=True)
    a = math.radians(az)
    dist = 1200.0
    el = math.radians(float(ARGS.get('elevation', 38.0)))
    loc = (math.cos(a) * dist * math.cos(el), -math.sin(a) * dist * math.cos(el), dist * math.sin(el))
    key = area_light('key', loc, (0.0, -36.0, 0.0), 420.0, float(ARGS.get('energy', 4.0e7)))
    save(sc, os.path.join(OUT, '%s_%d.png' % (ARGS['prefix'], i)), depth='16', mode='RGBA')
done()

