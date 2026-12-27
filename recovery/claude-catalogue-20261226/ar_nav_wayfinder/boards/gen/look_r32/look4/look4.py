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

P = ARGS
W, H = float(P['w']), float(P['h'])
F, VP, Y0 = float(P['f']), float(P['vp']), float(P['y0'])
EYE = float(P.get('eye', 1.1))
SC = float(P.get('scale', 2.0))
SAMPLES = int(P.get('samples', 96))
X0 = float(P['x0'])            # inner foot of the kerbs, m from the road's middle
ZN, ZF = float(P['zn']), float(P['zf'])   # near and far end of the kerbs, m
ONLY = set(P.get('only', []))
KK = float(P.get('kerb_k', 1.0))          # scale of the kerb's section

def M(nt, op, a, b=None, c=None, clamp=False):
    n = node(nt, 'ShaderNodeMath', operation=op)
    n.use_clamp = clamp
    for i, v in enumerate((a, b, c)):
        if v is None:
            continue
        if isinstance(v, (int, float)):
            n.inputs[i].default_value = float(v)
        else:
            lk(nt, v, n.inputs[i])
    return n.outputs[0]

def vec3(nt, a, b, c):
    n = node(nt, 'ShaderNodeCombineXYZ')
    for i, v in enumerate((a, b, c)):
        if isinstance(v, (int, float)):
            n.inputs[i].default_value = float(v)
        else:
            lk(nt, v, n.inputs[i])
    return n.outputs[0]

def pos(nt):
    g = node(nt, 'ShaderNodeNewGeometry')
    s = node(nt, 'ShaderNodeSeparateXYZ')
    lk(nt, g.outputs['Position'], s.inputs[0])
    return s.outputs['X'], s.outputs['Y'], s.outputs['Z']

def noise(nt, vec, scale=1.0, detail=3.0, rough=0.5):
    n = node(nt, 'ShaderNodeTexNoise')
    n.inputs['Scale'].default_value = scale
    n.inputs['Detail'].default_value = detail
    n.inputs['Roughness'].default_value = rough
    lk(nt, vec, n.inputs['Vector'])
    return n.outputs[0]

def ramp(nt, v, a, b, lo=0.0, hi=1.0, smooth=True):
    n = node(nt, 'ShaderNodeMapRange', clamp=True)
    if smooth:
        n.interpolation_type = 'SMOOTHSTEP'
    lk(nt, v, n.inputs['Value'])
    n.inputs['From Min'].default_value = a
    n.inputs['From Max'].default_value = b
    n.inputs['To Min'].default_value = lo
    n.inputs['To Max'].default_value = hi
    return n.outputs['Result']

def principled(name):
    m, nt = new_mat(name)
    bs = node(nt, 'ShaderNodeBsdfPrincipled')
    out = node(nt, 'ShaderNodeOutputMaterial')
    lk(nt, bs.outputs[0], out.inputs['Surface'])
    return m, nt, bs

def setin(bs, name, v):
    if name not in bs.inputs:
        log('no input', name)
        return
    s = bs.inputs[name]
    if isinstance(v, (list, tuple)) and len(v) == 3 and len(s.default_value) == 4:
        v = (v[0], v[1], v[2], 1.0)
    s.default_value = v

def bump(nt, bs, h, strength, dist):
    b = node(nt, 'ShaderNodeBump')
    b.inputs['Strength'].default_value = strength
    b.inputs['Distance'].default_value = dist
    lk(nt, h, b.inputs['Height'])
    lk(nt, b.outputs['Normal'], bs.inputs['Normal'])

def metal(name, color, rough, finish='bead', grain=0.004, aniso=0.0):
    # grain in metres: 4 mm is about one pixel at the kerb's near end
    m, nt, bs = principled(name)
    setin(bs, 'Base Color', color)
    setin(bs, 'Metallic', 1.0)
    setin(bs, 'Roughness', rough)
    x, y, z = pos(nt)
    if finish == 'long':          # brushed along the road
        v = vec3(nt, M(nt, 'DIVIDE', x, grain), M(nt, 'DIVIDE', y, grain * 260.0), M(nt, 'DIVIDE', z, grain))
        h = noise(nt, v, 1.0, 3.0)
        v2 = vec3(nt, M(nt, 'DIVIDE', x, grain * 5.0), M(nt, 'DIVIDE', y, grain * 900.0), M(nt, 'DIVIDE', z, grain * 5.0))
        h = M(nt, 'MULTIPLY_ADD', h, 0.55, M(nt, 'MULTIPLY', noise(nt, v2, 1.0, 2.0), 0.45))
        mx = node(nt, 'ShaderNodeMix', data_type='RGBA', blend_type='MIX')
        lk(nt, h, mx.inputs[0])
        mx.inputs[6].default_value = (color[0] * 0.7, color[1] * 0.7, color[2] * 0.7, 1.0)
        mx.inputs[7].default_value = (min(1, color[0] * 1.2), min(1, color[1] * 1.2), min(1, color[2] * 1.2), 1.0)
        lk(nt, mx.outputs[2], bs.inputs['Base Color'])
        lk(nt, M(nt, 'MAXIMUM', M(nt, 'MULTIPLY_ADD', M(nt, 'SUBTRACT', h, 0.5), 0.22, rough), 0.03), bs.inputs['Roughness'])
        setin(bs, 'Anisotropic', aniso)
        lk(nt, vec3(nt, 0.0, 1.0, 0.0), bs.inputs['Tangent'])
        bump(nt, bs, h, 0.35, grain * 0.35)
    elif finish == 'bead':
        h = noise(nt, vec3(nt, M(nt, 'DIVIDE', x, grain), M(nt, 'DIVIDE', y, grain), M(nt, 'DIVIDE', z, grain)), 1.0, 4.0)
        lk(nt, M(nt, 'MAXIMUM', M(nt, 'MULTIPLY_ADD', M(nt, 'SUBTRACT', h, 0.5), 0.14, rough), 0.03), bs.inputs['Roughness'])
        bump(nt, bs, h, 0.25, grain * 0.4)
    return m

def matte(name, color, rough=0.75, spec=0.3):
    m, nt, bs = principled(name)
    setin(bs, 'Base Color', color)
    setin(bs, 'Roughness', rough)
    setin(bs, 'Specular IOR Level', spec)
    return m

def emitter(name, color, base, rough, spec=0.5):
    # A smoked acrylic face: black when off; `strength` is set per pass.
    m, nt, bs = principled(name)
    setin(bs, 'Base Color', base)
    setin(bs, 'Roughness', rough)
    setin(bs, 'IOR', 1.49)
    setin(bs, 'Specular IOR Level', spec)
    setin(bs, 'Emission Color', color)
    setin(bs, 'Emission Strength', 0.0)
    m['bs'] = bs.name
    return m

def glow(m, v):
    if 'gain' in m:
        m.node_tree.nodes[m['gain']].inputs[1].default_value = v
        return
    m.node_tree.nodes[m['bs']].inputs['Emission Strength'].default_value = v

def asphalt(name):
    # The road's response to light, without anything that varies along the road (that is the
    # kit's moving layer): grit, tyre-polished tracks, and long streaks.
    m, nt, bs = principled(name)
    x, y, z = pos(nt)
    v = vec3(nt, x, y, 0.0)
    vo = node(nt, 'ShaderNodeTexVoronoi', feature='F1')
    vo.inputs['Scale'].default_value = 70.0
    lk(nt, v, vo.inputs['Vector'])
    stones = M(nt, 'SUBTRACT', 1.0, vo.outputs['Distance'])
    grit = noise(nt, v, 190.0, 2.0)
    def lane(sx, seed, det=3.0):
        return noise(nt, vec3(nt, M(nt, 'MULTIPLY', x, sx), M(nt, 'MULTIPLY', y, 0.004), seed), 1.0, det, 0.6)
    s1, s2, s3 = lane(2.2, 3.0), lane(9.0, 7.0), lane(34.0, 11.0, 2.0)
    ax = M(nt, 'ABSOLUTE', x)
    tr = M(nt, 'DIVIDE', M(nt, 'SUBTRACT', ax, 0.80), 0.30)
    track = M(nt, 'EXPONENT', M(nt, 'MULTIPLY', M(nt, 'MULTIPLY', tr, tr), -1.0))
    st = M(nt, 'ADD', M(nt, 'MULTIPLY', s1, 0.4), M(nt, 'ADD', M(nt, 'MULTIPLY', s2, 0.35), M(nt, 'MULTIPLY', s3, 0.25)))
    st = ramp(nt, st, 0.34, 0.66)
    base = M(nt, 'MULTIPLY_ADD', stones, 0.030, 0.022)
    base = M(nt, 'MULTIPLY', base, M(nt, 'MULTIPLY_ADD', st, 0.9, 0.55))
    base = M(nt, 'MULTIPLY', base, M(nt, 'MULTIPLY_ADD', track, -0.45, 1.0))
    lk(nt, vec3(nt, base, base, M(nt, 'MULTIPLY', base, 1.05)), bs.inputs['Base Color'])
    w = M(nt, 'ADD', M(nt, 'MULTIPLY', track, 0.65), M(nt, 'MULTIPLY', M(nt, 'SUBTRACT', 1.0, st), 0.35))
    lk(nt, M(nt, 'MAXIMUM', M(nt, 'MULTIPLY_ADD', w, -0.36 * float(P.get('wet', 1.0)), 0.56), 0.12), bs.inputs['Roughness'])
    setin(bs, 'IOR', 1.45)
    b = node(nt, 'ShaderNodeBump')
    b.inputs['Distance'].default_value = 0.0030
    lk(nt, M(nt, 'MULTIPLY_ADD', w, -0.45, 0.80), b.inputs['Strength'])
    lk(nt, M(nt, 'MULTIPLY_ADD', stones, 0.7, M(nt, 'MULTIPLY', grit, 0.3)), b.inputs['Height'])
    lk(nt, b.outputs['Normal'], bs.inputs['Normal'])
    return m

def arc(cx, cy, r, a0, a1, n, mat):
    return [(cx + r * math.cos(math.radians(a0 + (a1 - a0) * i / n)), cy + r * math.sin(math.radians(a0 + (a1 - a0) * i / n)), mat) for i in range(n + 1)]

# Material slots of a kerb.
BODY, LIP, WALL, PIPE, LEDGE, TOP, GROOVE = range(7)

def kerb_profile():
    # (u, v) in mm, u outward from the inner foot, v up; the material is that of the segment
    # starting at the point.
    p = [(14, 0, WALL), (14, 14, WALL), (5, 14, BODY)]
    p += arc(5, 19, 5, 270, 180, 4, BODY)            # foot of the plinth
    p += arc(6, 32, 6, 180, 62, 8, LIP)              # inner lip, polished nose
    p += [(12.5, 34, WALL), (15, 38.5, PIPE)]
    a, b = (15, 38.5), (80, 103.5)                   # the light face, 45 degrees, slightly crowned
    n = 10
    for i in range(1, n):
        t = i / n
        s = 4.0 * (1 - (2 * t - 1) ** 2)
        p.append((a[0] + (b[0] - a[0]) * t - 0.7071 * s, a[1] + (b[1] - a[1]) * t + 0.7071 * s, PIPE))
    p += [(80, 103.5, WALL), (79, 108, WALL)]
    p += arc(85, 110, 6, 190, 80, 8, LIP)            # upper lip
    p += [(89, 110.5, LEDGE), (101, 110.5, WALL), (101, 118, LIP)]
    p += arc(105, 118, 4, 180, 95, 5, LIP)           # land
    p += [(107, 122.2, TOP), (150, 124.5, TOP), (163, 124.8, GROOVE), (163.5, 116, GROOVE), (170.5, 116, GROOVE), (171, 124.8, TOP), (186, 124.0, BODY)]
    p += arc(186, 104, 20, 90, 0, 10, BODY)          # rolled outer edge
    p += [(206, 0, BODY)]
    return p

def silhouette():
    p = [(0, 0), (0, 32)] + [(q[0], q[1]) for q in arc(6, 32, 6, 180, 120, 4, 0)]
    p += [(q[0], q[1]) for q in arc(85, 110, 6, 130, 90, 4, 0)] + [(107, 122.2), (150, 125.5), (186, 125.0)]
    p += [(q[0], q[1]) for q in arc(186, 104, 21, 90, 0, 8, 0)] + [(207, 0)]
    return p

def prism(name, prof, y0, y1, side, mats, sharp=32.0, ny=1, only=None):
    bm = bmesh.new()
    rows = []
    for j in range(ny + 1):
        y = y0 + (y1 - y0) * j / ny
        rows.append([bm.verts.new((side * (X0 + u * 0.001 * KK), y, v * 0.001 * KK)) for (u, v, _) in prof])
    for j in range(ny):
        for i in range(len(prof) - 1):
            if only is not None and (prof[i][2] == PIPE) != only:
                continue
            vs = (rows[j][i], rows[j][i + 1], rows[j + 1][i + 1], rows[j + 1][i])
            f = bm.faces.new(vs if side > 0 else tuple(reversed(vs)))
            f.material_index = prof[i][2]
            f.smooth = True
    bmesh.ops.recalc_face_normals(bm, faces=bm.faces)
    ob = mesh_obj(name, bm)
    for m in mats:
        ob.data.materials.append(m)
    ob.data.set_sharp_from_angle(angle=math.radians(sharp))
    return ob

def plate_y(name, pts, y, thick, bevel, mats, side=1.0, segs=4):
    # A plate from an outline in (x, z) metres facing the driver (-Y).
    bm = bmesh.new()
    vs = [bm.verts.new((side * x, y, z)) for (x, z) in pts]
    f = bm.faces.new(vs)
    res = bmesh.ops.extrude_face_region(bm, geom=[f])
    top = [g for g in res['geom'] if isinstance(g, bmesh.types.BMVert)]
    bmesh.ops.translate(bm, vec=(0.0, -thick, 0.0), verts=top)
    faces = [g for g in res['geom'] if isinstance(g, bmesh.types.BMFace)]
    if bevel > 0:
        bmesh.ops.bevel(bm, geom=list(faces[0].edges), offset=bevel, offset_type='OFFSET', segments=segs, profile=0.5, affect='EDGES', clamp_overlap=True)
    bmesh.ops.recalc_face_normals(bm, faces=bm.faces)
    for f in bm.faces:
        f.smooth = True
        if len(mats) > 1 and abs(f.normal.y) < 0.98 and f.calc_area() < 0.02:
            f.material_index = 1
    ob = mesh_obj(name, bm)
    for m in mats:
        ob.data.materials.append(m)
    ob.data.set_sharp_from_angle(angle=math.radians(35))
    return ob

def lathe_y(name, prof, c, mats, segs=96):
    # Profile of (r, d, mat): r from the axis, d toward the driver, m; axis along -Y through c.
    bm = bmesh.new()
    rings = []
    for (r, d, _) in prof:
        if r < 1e-6:
            rings.append([bm.verts.new((c[0], c[1] - d, c[2]))])
        else:
            rings.append([bm.verts.new((c[0] + r * math.cos(2 * math.pi * k / segs), c[1] - d, c[2] + r * math.sin(2 * math.pi * k / segs))) for k in range(segs)])
    for i in range(len(rings) - 1):
        a, b = rings[i], rings[i + 1]
        for k in range(segs):
            k2 = (k + 1) % segs
            if len(a) == 1:
                vs = (a[0], b[k], b[k2])
            elif len(b) == 1:
                vs = (a[k], a[k2], b[0])
            else:
                vs = (a[k], a[k2], b[k2], b[k])
            f = bm.faces.new(vs)
            f.material_index = prof[i][2]
            f.smooth = True
    bmesh.ops.recalc_face_normals(bm, faces=bm.faces)
    ob = mesh_obj(name, bm)
    for m in mats:
        ob.data.materials.append(m)
    ob.data.set_sharp_from_angle(angle=math.radians(35))
    return ob

sc = reset()
AL = [0.84, 0.88, 0.95]
body = metal('body', [0.085, 0.086, 0.096], 0.36, 'bead', 0.004)
top = metal('top', [0.13, 0.132, 0.142], 0.30, 'long', 0.0035, 0.85)
ledge = metal('ledge', [0.16, 0.165, 0.18], 0.34, 'long', 0.003, 0.85)
lip = metal('lip', [0.913, 0.922, 0.924], 0.15, 'none')
capm = metal('cap', [0.40, 0.406, 0.42], 0.34, 'bead', 0.004)
wall = matte('wall', [0.012, 0.012, 0.014])
groove = matte('groove', [0.006, 0.006, 0.007], 0.6)
SMOKE = P.get('smoke', [0.0085, 0.009, 0.0105])
pipe = emitter('pipe', (1, 1, 1), SMOKE, 0.30, float(P.get('smoke_spec', 0.30)))
road = asphalt('road')
def hot(m):
    nt = m.node_tree
    bs = nt.nodes[m['bs']]
    x, y, z = pos(nt)
    t = M(nt, 'DIVIDE', M(nt, 'ADD', M(nt, 'MULTIPLY_ADD', M(nt, 'SUBTRACT', M(nt, 'ABSOLUTE', x), X0), 1000.0 / KK, -15.0), M(nt, 'MULTIPLY_ADD', z, 1000.0 / KK, -38.5)), 130.0)
    q = M(nt, 'DIVIDE', M(nt, 'SUBTRACT', t, 0.52), 0.24)
    h = M(nt, 'EXPONENT', M(nt, 'MULTIPLY', M(nt, 'MULTIPLY', q, q), -1.0))
    led = M(nt, 'MULTIPLY_ADD', M(nt, 'COSINE', M(nt, 'MULTIPLY', y, 2.0 * math.pi / 0.125)), 0.06, 0.94)
    g = M(nt, 'MULTIPLY', M(nt, 'MULTIPLY_ADD', h, 0.40, 0.58), led)
    lo = node(nt, 'ShaderNodeMath', operation='GREATER_THAN')
    lo.name = 'from'
    lk(nt, y, lo.inputs[0])
    lo.inputs[1].default_value = 0.0
    up = node(nt, 'ShaderNodeMath', operation='LESS_THAN')
    up.name = 'to'
    lk(nt, y, up.inputs[0])
    up.inputs[1].default_value = 1e6
    g = M(nt, 'MULTIPLY', g, M(nt, 'MULTIPLY', lo.outputs[0], up.outputs[0]))
    k = node(nt, 'ShaderNodeMath', operation='MULTIPLY')
    k.name = 'gain'
    lk(nt, g, k.inputs[0])
    k.inputs[1].default_value = 0.0
    lk(nt, k.outputs[0], bs.inputs['Emission Strength'])
    m['gain'] = 'gain'
hot(pipe)

KMATS = [body, lip, wall, pipe, ledge, top, groove]
KERBS, FACES, CAPS = [], [], []
for side in (-1.0, 1.0):
    KERBS.append(prism('kerb%d' % side, kerb_profile(), ZN, ZF, side, KMATS, only=False))
    FACES.append(prism('face%d' % side, kerb_profile(), ZN, ZF, side, KMATS, only=True))
    # End plate facing the driver, with a chamfer that catches the key.
    sil = [(X0 + u * 0.001 * KK, max(v, 1.0) * 0.001 * KK) for (u, v) in silhouette()]
    CAPS.append(plate_y('cap%d' % side, sil, ZN + 0.002, 0.012, 0.003 * KK, [capm, lip], side))
    for (u, v) in ((36.0, 24.0), (165.0, 92.0), (165.0, 28.0)):
        cx = side * (X0 + u * 0.001 * KK)
        z = v * 0.001 * KK
        yy = ZN - 0.010
        CAPS.append(lathe_y('screw', [(a * KK, b, c) for (a, b, c) in ((0.0095, 0.0, 1), (0.0080, 0.0006, 1), (0.0062, 0.0004, 0), (0.0040, 0.0004, 2), (0.0036, -0.004, 2), (0.0, -0.004, 2))], (cx, yy, z), [body, lip, wall], 32))
    CAPS.append(plate_y('far%d' % side, sil, ZF + 0.012, 0.012, 0.003 * KK, [capm, lip], side))

# The marker lamp on the gear end of each kerb: bezel, seat, lens.
lens = emitter('lens', (1, 1, 1), SMOKE, 0.16, 0.30)
nt = lens.node_tree
bs = nt.nodes[lens['bs']]
bs.inputs['Coat Weight'].default_value = 0.35
bs.inputs['Coat Roughness'].default_value = 0.02
LAMPS = []
R = float(P['bead_px']) * 0.5 * (ZF + 0.02) / F / 0.99   # the lens is the strobe's box
for side in (-1.0, 1.0):
    c = (side * (X0 + 0.105 * KK), ZF + 0.02, 0.150 * KK + R * 1.22)
    k = R
    bez = [(k * 1.22, -0.10, 0), (k * 1.22, 0.02, 0), (k * 1.20, 0.040, 1), (k * 1.155, 0.048, 1), (k * 1.13, 0.047, 2), (k * 1.12, 0.036, 2), (k * 1.075, 0.036, 1), (k * 1.065, 0.050, 1), (k * 1.03, 0.052, 3), (k * 1.01, 0.012, 3), (k * 0.99, 0.012, 3)]
    LAMPS.append(lathe_y('bezel', bez, c, [body, lip, ledge, wall], 128))
    dome = [(k * 0.99, 0.010, 0)]
    steps = 5
    for i in range(steps):
        ra, rb = k * 0.97 * (1 - i / steps), k * 0.97 * (1 - (i + 0.92) / steps)
        dome += [(ra, 0.014, 0), (rb if i < steps - 1 else 0.0, 0.014 + 0.030, 0)]
    LAMPS.append(lathe_y('lens', dome, c, [lens], 128))
    # Neck between the lamp and the kerb.
    n = [(c[0] - 0.05 * KK, 0.118 * KK), (c[0] + 0.05 * KK, 0.118 * KK), (c[0] + 0.035 * KK, c[2] - R * 1.1), (c[0] - 0.035 * KK, c[2] - R * 1.1)]
    LAMPS.append(plate_y('neck', n, ZF + 0.05, 0.05, 0.004, [body, lip], 1.0))

# The road between the kerbs, a little past both ends.
bm = bmesh.new()
y0, y1 = float(P.get('road_near', 5.6)), float(P.get('road_far', 60.0))
xw = float(P.get('road_half', 7.0))
rows = []
yy = y0
while yy < y1:
    rows.append(yy)
    yy *= 1.03
rows.append(y1)
vr = [[bm.verts.new((-xw + 2 * xw * i / 24, y, 0.0)) for i in range(25)] for y in rows]
for j in range(len(rows) - 1):
    for i in range(24):
        bm.faces.new((vr[j][i], vr[j][i + 1], vr[j + 1][i + 1], vr[j + 1][i]))
ROAD = mesh_obj('road', bm)
ROAD.data.materials.append(road)

# The next gate: one portal, its light guide let into the front face.
guide = emitter('guide', (1, 1, 1), [0.40, 0.41, 0.43], 0.34)
GATES = []
def portal(g):
    # Two posts and a lintel, lower than the eye, so that no gate ever rises over the horizon.
    w, h, t, depth, r = (float(g.get(k, d)) for k, d in (('w', 2.4), ('h', 1.0), ('t', 0.16), ('depth', 0.24), ('r', 0.30)))
    def ring(hw, h, t, r, n=10):
        o = [(-hw, 0.0)] + [(-hw + r + r * math.cos(math.radians(a)), h - r + r * math.sin(math.radians(a))) for a in [180 - 90 * i / n for i in range(n + 1)]]
        o += [(hw - r + r * math.cos(math.radians(a)), h - r + r * math.sin(math.radians(a))) for a in [90 - 90 * i / n for i in range(n + 1)]] + [(hw, 0.0)]
        ri = max(r - t, 0.02)
        i_ = [(hw - t, 0.0)] + [(hw - t - ri + ri * math.cos(math.radians(a)), h - t - ri + ri * math.sin(math.radians(a))) for a in [90 * i / n for i in range(n + 1)]]
        i_ += [(-hw + t + ri + ri * math.cos(math.radians(a)), h - t - ri + ri * math.sin(math.radians(a))) for a in [90 + 90 * i / n for i in range(n + 1)]] + [(-hw + t, 0.0)]
        return o + i_
    M_ = Matrix.Translation((float(g['x']), float(g['z']), 0.0)) @ Matrix.Rotation(-math.radians(float(g.get('yaw', 0.0))), 4, 'Z')
    gap = float(g.get('gap', 0.0))
    if gap > 0.0:                      # seen once: the lintel is still open in the middle
        def half(hw, h, t, r, gp, n=10):
            o = [(-hw, 0.0)] + [(-hw + r + r * math.cos(math.radians(a)), h - r + r * math.sin(math.radians(a))) for a in [180 - 90 * i / n for i in range(n + 1)]]
            ri = max(r - t, 0.02)
            i_ = [(-hw + t + ri + ri * math.cos(math.radians(a)), h - t - ri + ri * math.sin(math.radians(a))) for a in [90 + 90 * i / n for i in range(n + 1)]] + [(-hw + t, 0.0)]
            return o + [(-gp, h), (-gp, h - t)] + i_
        obs = []
        for side in (1.0, -1.0):
            obs.append(plate_y('gate_body', half(w / 2, h, t, r, gap / 2), depth, depth, 0.020, [body, lip], side))
            k = t * 0.54
            e = (t - k) / 2
            obs.append(plate_y('gate_well', [(p[0], max(p[1], 0.05)) for p in half(w / 2 - e, h - e, k, r - e, gap / 2 + e)], 0.001, 0.003, 0.0, [wall], side))
            k = t * 0.32
            e = (t - k) / 2
            obs.append(plate_y('gate_guide', [(p[0], max(p[1], 0.07)) for p in half(w / 2 - e, h - e, k, r - e, gap / 2 + e)], -0.001, 0.010, 0.004, [guide], side))
        for ob in obs:
            ob.matrix_world = M_ @ ob.matrix_world
        return obs
    obs = [plate_y('gate_body', ring(w / 2, h, t, r), depth, depth, 0.020, [body, lip])]
    # the recess and, in it, the light guide
    k = t * 0.54
    e = (t - k) / 2
    obs.append(plate_y('gate_well', [(p[0], max(p[1], 0.05)) for p in ring(w / 2 - e, h - e, k, r - e)], 0.001, 0.003, 0.0, [wall]))
    k = t * 0.32
    e = (t - k) / 2
    obs.append(plate_y('gate_guide', [(p[0], max(p[1], 0.07)) for p in ring(w / 2 - e, h - e, k, r - e)], -0.001, 0.010, 0.004, [guide]))
    for ob in obs:
        ob.matrix_world = M_ @ ob.matrix_world
    return obs
for g in P.get('gates', []):
    GATES.append((g['name'], portal(g)))

# The gear's sill: a short bar that floats just over the horizon, a smoked lens in a machined frame.
sillm = emitter('sill', (1, 1, 1), SMOKE, 0.22, 0.25)
SILL = []
if P.get('sill'):
    d, cy, hw_, hh = P['sill']
    px = d / F
    zc = EYE - (cy - VP) * px
    def bar(hw_, hh, n=10):
        q = [(hw_ - hh + hh * math.cos(math.radians(a)), hh * math.sin(math.radians(a))) for a in [90 - 180 * i / n for i in range(n + 1)]]
        q += [(-hw_ + hh + hh * math.cos(math.radians(a)), hh * math.sin(math.radians(a))) for a in [270 - 180 * i / n for i in range(n + 1)]]
        return [(x * px, zc + z * px) for (x, z) in q]
    SILL.append(plate_y('sill_body', bar(hw_, hh), d + 0.08, 0.08, 1.6 * px, [body, lip]))
    SILL.append(plate_y('sill_well', bar(hw_ - 2.4, hh - 2.4), d - 0.0005, 0.0025, 0.0, [wall]))
    SILL.append(plate_y('sill_lens', bar(hw_ - 3.4, hh - 3.4), d - 0.002, 0.006, 1.2 * px, [sillm]))

# Hood only: the road's near edge, a polished rim from one kerb's foot to the other's.
RIM = []
if P.get('tray'):
    t_ = P['tray']
    xe, yn, yb, r = (float(t_[k]) for k in ('xe', 'yn', 'yb', 'r'))
    pts = [(-xe, yn)] + [(-xe + r - r * math.cos(math.radians(a)), yb - r + r * math.sin(math.radians(a))) for a in range(0, 91, 9)]
    pts += [(-x, y) for (x, y) in reversed(pts)]
    cu = bpy.data.curves.new('rim', 'CURVE')
    cu.dimensions = '3D'
    cu.bevel_depth = float(t_.get('radius', 0.011))
    cu.bevel_resolution = 6
    sp = cu.splines.new('POLY')
    sp.points.add(len(pts) - 1)
    for q, (x, y) in zip(sp.points, pts):
        zz = F * EYE / (y - VP)
        q.co = (x * zz / F, zz, float(t_.get('radius', 0.011)), 1.0)
    for s_ in cu.splines:
        s_.use_smooth = True
    ob = bpy.data.objects.new('rim', cu)
    link(ob)
    cu.materials.append(metal('rim', [0.30, 0.30, 0.33], 0.16, 'none'))
    RIM.append(ob)

# Camera: eye at 1.1 m, looking level down the road, the horizon at local y = VP.
cd = bpy.data.cameras.new('cam')
cd.sensor_fit = 'HORIZONTAL'
cd.sensor_width = 36.0
cd.lens = 36.0 * F / W
cd.shift_y = (VP - (Y0 + H / 2)) / W
cd.clip_start = 0.05
cd.clip_end = 400.0
cam = bpy.data.objects.new('cam', cd)
cam.location = (0.0, 0.0, EYE)
cam.rotation_euler = (math.radians(90.0), 0.0, 0.0)
link(cam)
sc.camera = cam
resolution(sc, round(W * SC), round(H * SC))
dev = gpu_cycles(sc, samples=SAMPLES, denoise=True, bounces=8)
sc.cycles.sample_clamp_indirect = 10.0
sc.cycles.caustics_reflective = False
sc.cycles.caustics_refractive = False
view(sc, 'Standard', None, 0.0)
log('device', dev)

LIGHTS = []
def soft(name, loc, target, sx, sy, radiance, color=(1, 1, 1)):
    d = bpy.data.lights.new(name, 'AREA')
    d.shape = 'RECTANGLE'
    d.size = sx
    d.size_y = sy
    d.energy = radiance * math.pi * sx * sy
    d.color = color
    ob = bpy.data.objects.new(name, d)
    ob.location = loc
    ob.rotation_euler = (Vector(target) - Vector(loc)).to_track_quat('-Z', 'Y').to_euler()
    link(ob)
    ob.visible_camera = False
    LIGHTS.append(ob)
    ob.light_linking.receiver_collection = METAL if name in ('horizon', 'sky') else EVERY
    return ob

# The broad lights are there for the metal to mirror. A smoked lens seen this flat would mirror
# them as brightly as it glows, so it sees only the key and the rims.
METAL = bpy.data.collections.new('metal')
EVERY = bpy.data.collections.new('every')
ALL_GATES = [ob for (_, g) in GATES for ob in g]
for ob in KERBS + FACES + CAPS + LAMPS + SILL + RIM + ALL_GATES:
    EVERY.objects.link(ob)
    if ob.data.materials[0].name not in (pipe.name, lens.name, sillm.name, guide.name) and ob not in FACES:
        METAL.objects.link(ob)
for l in P['studio']:
    soft(l['name'], l['loc'], l['target'], l['size'][0], l['size'][1], l['radiance'], tuple(l.get('color', (1, 1, 1))))
studio_world(sc, float(P.get('hdri', 0.08)), 'studio.exr', math.radians(float(P.get('hdri_rot', 0.0))), visible=False)
BG = sc.world.node_tree.nodes['Background'].inputs['Strength']

def lights(on):
    for ob in LIGHTS:
        ob.hide_render = not on
    BG.default_value = float(P.get('hdri', 0.08)) if on else 0.0

def stretch(a, c):
    n = pipe.node_tree.nodes
    n['from'].inputs[1].default_value = a
    n['to'].inputs[1].default_value = c

def want(n):
    return not ONLY or n in ONLY

def shot(n, exr=True):
    save(sc, os.path.join(OUT, n + ('.exr' if exr else '.png')), exr=exr)

E = [pipe, lens, guide, sillm]
HW = KERBS + FACES + CAPS + LAMPS + SILL + RIM
SEG = int(P.get('segments', 10))
Hc = EYE - 0.071 * KK                          # the lamp face's middle under the eye
YA, YB = F * Hc / ZN, F * Hc / ZF              # screen heights of the lamp line's ends, below the horizon
def show(road=False, hw=False, gate=None):
    ROAD.visible_camera = road
    for ob in HW:
        ob.visible_camera = hw
        ob.hide_render = gate is not None
    for (n, obs) in GATES:
        for ob in obs:
            ob.hide_render = n != gate
            ob.visible_camera = not road
def res(k):
    resolution(sc, round(W * SC * k), round(H * SC * k))
if P.get('crop'):
    x0_, y0_, x1_, y1_ = (float(v) for v in P['crop'])
    sc.render.use_border = True
    sc.render.use_crop_to_border = True
    sc.render.border_min_x, sc.render.border_max_x = (x0_ + W / 2) / W, (x1_ + W / 2) / W
    sc.render.border_min_y, sc.render.border_max_y = 1 - (y1_ - Y0) / H, 1 - (y0_ - Y0) / H
for m in E:
    glow(m, 0.0)
show(hw=True)
if want('hw'):
    lights(True)
    shot('hw')
lights(False)
if want('face'):
    glow(pipe, 1.0)
    shot('face')
if want('mspill'):
    glow(pipe, 16.0)
    for ob in FACES:
        ob.visible_camera = False
    shot('mspill')
    for ob in FACES:
        ob.visible_camera = True
glow(pipe, 0.0)
if want('lens'):
    glow(lens, 1.0)
    shot('lens')
    glow(lens, 0.0)
if want('sill') and SILL:
    glow(sillm, 1.0)
    shot('sill')
    glow(sillm, 0.0)
show(road=True)
if want('rspill'):
    glow(pipe, 16.0)
    for i in range(SEG):
        a, c = YA + (YB - YA) * i / SEG, YA + (YB - YA) * (i + 1) / SEG
        stretch(F * Hc / a - (1.0 if i == 0 else 0.0), F * Hc / c + (1.0 if i == SEG - 1 else 0.0))
        res(0.5)
        shot('rspill_%02d' % i)
    res(1.0)
    stretch(0.0, 1e6)
    glow(pipe, 0.0)
if want('beam'):
    B = []
    for side in (-1.0, 1.0):
        d = bpy.data.lights.new('beam', 'SPOT')
        d.energy = 5200.0
        d.spot_size = math.radians(62.0)
        d.spot_blend = 0.9
        d.shadow_soft_size = 0.09
        d.color = (1.0, 0.96, 0.90)
        ob = bpy.data.objects.new('beam', d)
        ob.location = (side * 0.72, 1.9, 0.66)
        ob.rotation_euler = (Vector((side * 1.0, 17.0, 0.0)) - Vector(ob.location)).to_track_quat('-Z', 'Y').to_euler()
        link(ob)
        B.append(ob)
    shot('beam')
    for ob in B:
        ob.hide_render = True
for (n, obs) in GATES:
    if want('gates'):
        show(gate=n)
        lights(True)
        shot(n + '_hw')
        lights(False)
        glow(guide, 1.0)
        shot(n + '_guide')
        show(road=True, gate=n)
        glow(guide, 16.0)
        shot(n + '_spill')
        glow(guide, 0.0)
# Coverage masks: emitters only, everything else black.
blk, bnt = new_mat('blk')
emission_out(bnt, vec3(bnt, 0.0, 0.0, 0.0))
def flat(col):
    m, nt = new_mat('flat')
    emission_out(nt, vec3(nt, *col))
    return m
sol = {pipe.name: flat((1, 0, 0)), sillm.name: flat((0, 1, 0)), lens.name: flat((0, 0, 1)), guide.name: flat((0, 1, 0))}
if want('mask'):
    gpu_cycles(sc, samples=32, denoise=False, bounces=1)
    for ob in list(bpy.data.objects):
        if ob.type == 'MESH':
            for sl in ob.material_slots:
                sl.material = sol.get(sl.material.name, blk) if sl.material else blk
    show(hw=True)
    shot('mask')
    for (n, obs) in GATES:
        show(gate=n)
        shot(n + '_mask')
done()
