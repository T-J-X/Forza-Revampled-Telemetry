
import bpy, bmesh, sys, json, math, os, random
from mathutils import Vector, Matrix, Euler

ARGS = json.load(open(sys.argv[sys.argv.index('--') + 1], encoding='utf-8'))
SKIN = ARGS.get('skin')                                       # the film's skin slices: one of skins3d.SKINS (or 'aluminium'), else the scene as the hero library builds it
if SKIN:
    sys.path.insert(0, ARGS['src']); import importlib; SK = importlib.import_module(ARGS.get('skins_module', 'skins3d'))     # skins3d_recipe: TJX's recipe 1:1 (v4); skins3d: the v3 guesses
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
    for t in ('OPTIX',):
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
    log('cycles devices', [(d.name, d.type, d.use) for d in prefs.devices])
    if dev != 'GPU': raise RuntimeError('no OptiX device: refusing to fall back')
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


P = None
MATS = {}

def M(nt, op, a, b=None, c=None):
    n = node(nt, 'ShaderNodeMath', operation=op)
    for i, v in enumerate((a, b, c)):
        if v is None:
            continue
        if isinstance(v, (int, float)):
            n.inputs[i].default_value = float(v)
        else:
            lk(nt, v, n.inputs[i])
    return n.outputs[0]

def tri(nt, x):
    # Triangle wave 0..1..0 with period 1.
    f = M(nt, 'FRACT', x)
    return M(nt, 'MULTIPLY', M(nt, 'ABSOLUTE', M(nt, 'SUBTRACT', f, 0.5)), 2.0)

def coords(nt):
    # Object-space position in px (parts are built round their own origin).
    tc = node(nt, 'ShaderNodeTexCoord')
    sp = node(nt, 'ShaderNodeSeparateXYZ')
    lk(nt, tc.outputs['Object'], sp.inputs[0])
    x = M(nt, 'MULTIPLY', sp.outputs['X'], 100.0)
    y = M(nt, 'MULTIPLY', sp.outputs['Y'], 100.0)
    z = M(nt, 'MULTIPLY', sp.outputs['Z'], 100.0)
    r = M(nt, 'SQRT', M(nt, 'ADD', M(nt, 'MULTIPLY', x, x), M(nt, 'MULTIPLY', y, y)))
    th = M(nt, 'ARCTAN2', y, x)
    return x, y, z, r, th

def vec3(nt, a, b, c):
    n = node(nt, 'ShaderNodeCombineXYZ')
    for i, v in enumerate((a, b, c)):
        if isinstance(v, (int, float)):
            n.inputs[i].default_value = float(v)
        else:
            lk(nt, v, n.inputs[i])
    return n.outputs[0]

def bump(nt, bs, height, strength, distance_px):
    b = node(nt, 'ShaderNodeBump')
    b.inputs['Strength'].default_value = strength
    b.inputs['Distance'].default_value = distance_px * 0.01
    lk(nt, height, b.inputs['Height'])
    lk(nt, b.outputs['Normal'], bs.inputs['Normal'])
    return b

def noise(nt, vec, scale, detail=4.0):
    n = node(nt, 'ShaderNodeTexNoise')
    n.inputs['Scale'].default_value = scale
    n.inputs['Detail'].default_value = detail
    lk(nt, vec, n.inputs['Vector'])
    return n.outputs[0]

def principled(name):
    m, nt = new_mat(name)
    bs = node(nt, 'ShaderNodeBsdfPrincipled')
    out = node(nt, 'ShaderNodeOutputMaterial')
    lk(nt, bs.outputs[0], out.inputs['Surface'])
    return m, nt, bs

def setin(bs, name, v):
    try:
        s = bs.inputs[name]
    except Exception:
        log('no input', name)
        return
    if isinstance(v, (list, tuple)) and len(v) == 3 and len(s.default_value) == 4:
        v = (v[0], v[1], v[2], 1.0)
    s.default_value = v

def finish_rough(nt, bs, base, var, vec, scale):
    # Roughness with a little variation so big faces never read as CG-flat.
    n = noise(nt, vec, scale, 6.0)
    r = M(nt, 'MULTIPLY_ADD', M(nt, 'SUBTRACT', n, 0.5), var, base)
    lk(nt, M(nt, 'MAXIMUM', r, 0.01), bs.inputs['Roughness'])

def mat_metal(d):
    m, nt, bs = principled(d['name'])
    setin(bs, 'Base Color', d.get('color', (0.9, 0.9, 0.9)))
    setin(bs, 'Metallic', d.get('metallic', 1.0))
    rough = d.get('rough', 0.2)
    setin(bs, 'Roughness', rough)
    x, y, z, r, th = coords(nt)
    fin = d.get('finish', 'polished')
    grain = max(d.get('grain', 1.0), 0.05)
    aniso = d.get('aniso', 0.0)
    # Grain: (across, along) coordinates per finish. Hairlines no finer than 2 px across, so
    # they survive the render scale and the denoiser, plus wider streak bands (8x) that carry
    # the visible brushing; both stretched far along the grain.
    fine = max(grain, 2.0)
    if fin == 'linear':
        a, b = y, x
        tang = vec3(nt, 1.0, 0.0, 0.0)
    elif fin == 'sunray':
        # Grain runs along the radius: across = angle × reference radius.
        a, b = M(nt, 'MULTIPLY', th, 200.0), r
        tang = vec3(nt, x, y, 0.0)
    elif fin == 'spun':
        a, b = r, M(nt, 'MULTIPLY', th, 200.0)
        tang = vec3(nt, M(nt, 'MULTIPLY', y, -1.0), x, 0.0)
    else:
        a = b = None
        tang = None
    if a is not None:
        def grain_vec(sa, sb, w):
            # The angle wraps at ±180°, so an angular coordinate goes in as a circle (cos, sin)
            # of the same circumference, or the grain shows a seam at 9 o'clock (batch 3b).
            if fin == 'linear':
                return vec3(nt, M(nt, 'DIVIDE', a, sa), M(nt, 'DIVIDE', b, sb), w)
            ang, lin, k, ls = (th, r, 200.0 / sa, sb) if fin == 'sunray' else (th, r, 200.0 / sb, sa)
            c = M(nt, 'MULTIPLY', M(nt, 'COSINE', ang), k)
            s_ = M(nt, 'MULTIPLY', M(nt, 'SINE', ang), k)
            return vec3(nt, c, s_, M(nt, 'ADD', M(nt, 'DIVIDE', lin, ls), w))
        h1 = noise(nt, grain_vec(fine, fine * 160.0, 0.0), 1.0, 2.0)
        h2 = noise(nt, grain_vec(fine * 8.0, fine * 400.0, 3.7), 1.0, 2.0)
        h = M(nt, 'MULTIPLY_ADD', h1, 0.55, M(nt, 'MULTIPLY', h2, 0.45))
        # Streaks show as a little albedo and roughness variation, as on real brushed stock.
        base = d.get('color', (0.9, 0.9, 0.9))
        mx = node(nt, 'ShaderNodeMix', data_type='RGBA', blend_type='MIX')
        lk(nt, h, mx.inputs[0])
        mx.inputs[6].default_value = (base[0] * 0.82, base[1] * 0.82, base[2] * 0.82, 1.0)
        mx.inputs[7].default_value = (min(base[0] * 1.12, 1.0), min(base[1] * 1.12, 1.0), min(base[2] * 1.12, 1.0), 1.0)
        lk(nt, mx.outputs[2], bs.inputs['Base Color'])
    else:
        h = noise(nt, vec3(nt, x, y, z), 1.0 / grain, 6.0)
    if tang is not None and aniso > 0:
        setin(bs, 'Anisotropic', aniso)
        nm = node(nt, 'ShaderNodeVectorMath', operation='NORMALIZE')
        lk(nt, tang, nm.inputs[0])
        lk(nt, nm.outputs[0], bs.inputs['Tangent'])
    if fin == 'polished':
        finish_rough(nt, bs, rough, 0.02, vec3(nt, x, y, z), 0.02)
    else:
        var = 0.12 if fin == 'bead' else 0.2
        lk(nt, M(nt, 'MAXIMUM', M(nt, 'MULTIPLY_ADD', M(nt, 'SUBTRACT', h, 0.5), var, rough), 0.02), bs.inputs['Roughness'])
    hgt = h
    strength = 0.0 if fin == 'polished' else (0.25 if fin == 'bead' else 0.4)
    kn = d.get('knurl', 0.0)
    if kn > 0:
        s = M(nt, 'MULTIPLY', th, M(nt, 'DIVIDE', r, kn))
        rr = M(nt, 'DIVIDE', r, kn)
        if d.get('knurl_kind') == 'reeded':
            hgt = tri(nt, s)
        else:
            hgt = M(nt, 'MINIMUM', tri(nt, M(nt, 'ADD', s, rr)), tri(nt, M(nt, 'SUBTRACT', s, rr)))
        bump(nt, bs, hgt, 1.0, kn * 0.35)
    elif strength > 0:
        bump(nt, bs, hgt, strength, (grain if fin == 'bead' else fine) * 0.5)
    if d.get('coat', 0.0) > 0:
        setin(bs, 'Coat Weight', d['coat'])
        setin(bs, 'Coat Roughness', d.get('coat_rough', 0.05))
        if 'coat_tint' in d:
            setin(bs, 'Coat Tint', d['coat_tint'])
    return m

def mat_guilloche(d):
    m, nt, bs = principled(d['name'])
    setin(bs, 'Base Color', d.get('color', (0.8, 0.8, 0.8)))
    setin(bs, 'Metallic', d.get('metallic', 1.0))
    setin(bs, 'Roughness', d.get('rough', 0.2))
    x, y, z, r, th = coords(nt)
    p = max(d.get('pitch', 8.0), 0.5)
    pat = d.get('pattern', 'clous')
    if pat == 'rose':
        # Rosette: rings of pitch p whose radius swings by `amp` px with 12 lobes. The swing
        # grows with the radius (full at 12 pitches out), so near the centre, where 12 lobes
        # would crowd under a pixel, the rings stay round instead of pinching into streaks.
        amp = M(nt, 'MULTIPLY', M(nt, 'MINIMUM', M(nt, 'DIVIDE', r, p * 12.0), 1.0), p * 0.35)
        lobes = M(nt, 'MULTIPLY', M(nt, 'SINE', M(nt, 'MULTIPLY', th, 12.0)), amp)
        w = M(nt, 'DIVIDE', M(nt, 'ADD', r, lobes), p / 6.2831853)
        h = M(nt, 'MULTIPLY_ADD', M(nt, 'SINE', w), 0.5, 0.5)
    elif pat == 'wave':
        w = M(nt, 'ADD', M(nt, 'DIVIDE', y, p / 6.2831853), M(nt, 'MULTIPLY', M(nt, 'SINE', M(nt, 'DIVIDE', x, p)), 1.8))
        h = M(nt, 'MULTIPLY_ADD', M(nt, 'SINE', w), 0.5, 0.5)
    else:
        u = M(nt, 'DIVIDE', M(nt, 'ADD', x, y), p * 1.41421356)
        v = M(nt, 'DIVIDE', M(nt, 'SUBTRACT', x, y), p * 1.41421356)
        h = M(nt, 'MINIMUM', tri(nt, u), tri(nt, v))
    bump(nt, bs, h, 1.0, p * 0.2 * d.get('depth', 1.0))
    return m

def mat_carbon(d):
    tex = d.get('texture')
    if tex and os.path.isfile(tex):
        return mat_forged(d, tex)
    m, nt, bs = principled(d['name'])
    setin(bs, 'Base Color', d.get('color', (0.02, 0.02, 0.02)))
    setin(bs, 'Metallic', 0.6)
    setin(bs, 'Roughness', d.get('rough', 0.3))
    x, y, z, r, th = coords(nt)
    t = max(d.get('tow', 8.0), 1.0)
    u = M(nt, 'FLOOR', M(nt, 'DIVIDE', x, t))
    v = M(nt, 'FLOOR', M(nt, 'DIVIDE', y, t))
    o = M(nt, 'LESS_THAN', M(nt, 'FLOORED_MODULO', M(nt, 'ADD', u, v), 4.0), 2.0)
    # Horizontal tows (o = 1) bulge across y, vertical tows across x.
    hy = M(nt, 'SINE', M(nt, 'MULTIPLY', M(nt, 'FRACT', M(nt, 'DIVIDE', y, t)), 3.14159265))
    hx = M(nt, 'SINE', M(nt, 'MULTIPLY', M(nt, 'FRACT', M(nt, 'DIVIDE', x, t)), 3.14159265))
    h = M(nt, 'ADD', M(nt, 'MULTIPLY', o, hy), M(nt, 'MULTIPLY', M(nt, 'SUBTRACT', 1.0, o), hx))
    bump(nt, bs, h, 0.6, t * 0.15)
    setin(bs, 'Anisotropic', d.get('aniso', 0.8))
    lk(nt, vec3(nt, o, M(nt, 'SUBTRACT', 1.0, o), 0.0), bs.inputs['Tangent'])
    setin(bs, 'Coat Weight', 1.0)
    setin(bs, 'Coat Roughness', 0.02)
    return m

def mat_forged(d, tex):
    # Forged (chopped-fibre) carbon from a seamless texture: the chips' luminance sets the base
    # colour between two dark levels, a little metallic sparkle and roughness, and a fine bump;
    # a mirror clear coat on top, as on resin-cast forged composite.
    m, nt, bs = principled(d['name'])
    x, y, z, r, th = coords(nt)
    im = node(nt, 'ShaderNodeTexImage', interpolation='Cubic', extension='REPEAT')
    im.image = bpy.data.images.load(tex, check_existing=True)
    im.image.colorspace_settings.name = 'Non-Color'
    tile = d.get('tile_px', 512.0)
    # `origin_px`: where a tile starts in the part's own px, so a seam can be kept off a face.
    ox, oy = d.get('origin_px', (0.0, 0.0))
    u = M(nt, 'DIVIDE', M(nt, 'SUBTRACT', x, ox), tile)
    v = M(nt, 'DIVIDE', M(nt, 'SUBTRACT', y, oy), tile)
    lk(nt, vec3(nt, u, v, 0.0), im.inputs['Vector'])
    bw = node(nt, 'ShaderNodeRGBToBW')
    lk(nt, im.outputs['Color'], bw.inputs[0])
    lo, hi = d.get('dark', 0.006), d.get('light', 0.06)
    col = node(nt, 'ShaderNodeMapRange', clamp=True)
    lk(nt, bw.outputs[0], col.inputs['Value'])
    col.inputs['To Min'].default_value = lo
    col.inputs['To Max'].default_value = hi
    lk(nt, col.outputs['Result'], bs.inputs['Base Color'])
    met = node(nt, 'ShaderNodeMapRange', clamp=True)
    lk(nt, bw.outputs[0], met.inputs['Value'])
    met.inputs['To Min'].default_value = 0.2
    met.inputs['To Max'].default_value = d.get('sparkle', 0.85)
    lk(nt, met.outputs['Result'], bs.inputs['Metallic'])
    ro = node(nt, 'ShaderNodeMapRange', clamp=True)
    lk(nt, bw.outputs[0], ro.inputs['Value'])
    ro.inputs['To Min'].default_value = d.get('rough', 0.42)
    ro.inputs['To Max'].default_value = d.get('rough', 0.42) * 0.55
    lk(nt, ro.outputs['Result'], bs.inputs['Roughness'])
    bump(nt, bs, bw.outputs[0], 0.25, 0.8)
    dtex = d.get('direction')
    if dtex and os.path.isfile(dtex):
        # Fibre direction per flake (R = cos*0.5+0.5, G = sin*0.5+0.5, angle measured with y down
        # the image; resin = 0.5, 0.5): each flake's anisotropic lobe follows its own fibre, so the
        # rig's key, not a baked sheen, picks which flakes flash silver. The image's v runs up,
        # so the tangent is (cos, -sin); resin (no direction) fades to isotropic.
        di = node(nt, 'ShaderNodeTexImage', interpolation='Linear', extension='REPEAT')
        di.image = bpy.data.images.load(dtex, check_existing=True)
        di.image.colorspace_settings.name = 'Non-Color'
        lk(nt, vec3(nt, u, v, 0.0), di.inputs['Vector'])
        sc = node(nt, 'ShaderNodeSeparateColor')
        lk(nt, di.outputs['Color'], sc.inputs[0])
        dx = M(nt, 'MULTIPLY_ADD', sc.outputs[0], 2.0, -1.0)
        dy = M(nt, 'MULTIPLY_ADD', sc.outputs[1], -2.0, 1.0)
        lk(nt, vec3(nt, dx, dy, 0.0), bs.inputs['Tangent'])
        ln = M(nt, 'SQRT', M(nt, 'ADD', M(nt, 'MULTIPLY', dx, dx), M(nt, 'MULTIPLY', dy, dy)))
        # How much of this point is fibre: 0 on resin, 1 inside a flake. The map's anti-aliased
        # flake edges blend toward resin (short vectors); ramping metal and anisotropy together
        # over 0.6..0.9 fades an edge to dark resin. Ramping metal faster than anisotropy left
        # every flake outlined by an isotropic metal rim that caught the key.
        fib = node(nt, 'ShaderNodeMapRange', clamp=True)
        lk(nt, ln, fib.inputs['Value'])
        fib.inputs['From Min'].default_value = 0.6
        fib.inputs['From Max'].default_value = 0.9
        an = d.get('aniso', 0.85)
        lk(nt, M(nt, 'MULTIPLY', fib.outputs['Result'], an), bs.inputs['Anisotropic'])
        # Fibre reflects only specularly (metallic 1, its F0 the base colour); the resin between
        # the flakes is a black dielectric under the coat. A luminance-driven metallic left half
        # of each mid flake diffuse at albedo ~0.1, a grey floor the key lit everywhere.
        lk(nt, fib.outputs['Result'], bs.inputs['Metallic'])
        # ...and the resin's own colour stays the dark level (a dielectric diffuses its base
        # colour, so the flake's F0 there would paint a grey rim instead).
        rc = node(nt, 'ShaderNodeMix', data_type='RGBA', blend_type='MIX')
        lk(nt, fib.outputs['Result'], rc.inputs[0])
        rc.inputs[6].default_value = (lo, lo, lo, 1.0)
        lk(nt, col.outputs['Result'], rc.inputs[7])
        lk(nt, rc.outputs[2], bs.inputs['Base Color'])
    setin(bs, 'Coat Weight', d.get('coat', 1.0))
    setin(bs, 'Coat Roughness', d.get('coat_rough', 0.03))
    return m

def mat_dielectric(d):
    m, nt, bs = principled(d['name'])
    setin(bs, 'Base Color', d.get('color', (0.5, 0.5, 0.5)))
    setin(bs, 'Metallic', 0.0)
    setin(bs, 'Roughness', d.get('rough', 0.5))
    if 'spec' in d:
        setin(bs, 'Specular IOR Level', d['spec'])
    if d.get('coat', 0.0) > 0:
        setin(bs, 'Coat Weight', d['coat'])
        setin(bs, 'Coat Roughness', d.get('coat_rough', 0.03))
    if d.get('sss', 0.0) > 0:
        setin(bs, 'Subsurface Weight', d['sss'])
        setin(bs, 'Subsurface Radius', (0.02, 0.02, 0.02))
    if d.get('emit_strength', 0.0) > 0:
        setin(bs, 'Emission Color', d.get('emit', d.get('color')))
        setin(bs, 'Emission Strength', d['emit_strength'])
    return m

def mat_glass(d):
    m, nt, bs = principled(d['name'])
    setin(bs, 'Base Color', d.get('color', (1, 1, 1)))
    setin(bs, 'Metallic', 0.0)
    setin(bs, 'Roughness', d.get('rough', 0.0))
    setin(bs, 'IOR', d.get('ior', 1.5))
    setin(bs, 'Transmission Weight', 1.0)
    if d.get('film_nm', 0.0) > 0:
        setin(bs, 'Thin Film Thickness', d['film_nm'])
        setin(bs, 'Thin Film IOR', d.get('film_ior', 1.38))
    return m

def glow_strength(nt, d, peak):
    # Emission strength with a hot centre: full across the face, 2.2x in the middle, falling
    # off over the cap's own radius (d['radius'] px), like a die behind a diffuser.
    x, y, z, r, th = coords(nt)
    rad = max(d.get('radius', 10.0), 1.0)
    q = M(nt, 'DIVIDE', r, rad * 0.55)
    hot = M(nt, 'EXPONENT', M(nt, 'MULTIPLY', M(nt, 'MULTIPLY', q, q), -1.0))
    return M(nt, 'MULTIPLY', M(nt, 'MULTIPLY_ADD', hot, 1.2, 1.0), peak)

def mat_led(d):
    # An LED cap as a sprite: an opaque diffuser under a clear lens coat. (A transmissive lens
    # renders transparent with film_transparent_glass, so only its Fresnel rim showed.)
    m, nt, bs = principled(d['name'])
    c = d.get('color', (1, 0, 0))
    glow = d.get('emit_strength', 0.0)
    if glow > 0:
        # A dark die under the diffuser, so the emission alone sets the brightness and the hot
        # centre reads over the rim instead of clipping flat (batch 3).
        setin(bs, 'Base Color', [0.06 + 0.1 * v for v in c])
        setin(bs, 'Emission Color', d.get('emit', c))
        lk(nt, glow_strength(nt, d, glow), bs.inputs['Emission Strength'])
    else:
        # Unlit: a smoked coloured lens over a dark die.
        setin(bs, 'Base Color', [0.035 + 0.16 * v for v in c])
    setin(bs, 'Roughness', 0.45)
    setin(bs, 'Subsurface Weight', 0.25)
    setin(bs, 'Subsurface Radius', (0.02, 0.02, 0.02))
    setin(bs, 'Coat Weight', 1.0)
    setin(bs, 'Coat Roughness', d.get('rough', 0.04))
    setin(bs, 'Coat IOR', d.get('ior', 1.49))
    return m

def mat_jewel(d):
    # A synthetic jewel (ruby, sapphire, crystal) as a sprite: an opaque saturated body with
    # a mirror-polished surface, so its facets flash the lights and its colour shows on black.
    m, nt, bs = principled(d['name'])
    c = d.get('color', (0.6, 0.02, 0.03))
    setin(bs, 'Base Color', c)
    setin(bs, 'Metallic', 0.0)
    setin(bs, 'Roughness', 0.02)
    setin(bs, 'IOR', d.get('ior', 1.76))
    setin(bs, 'Subsurface Weight', 0.5)
    setin(bs, 'Subsurface Radius', (0.03, 0.03, 0.03))
    setin(bs, 'Coat Weight', 1.0)
    setin(bs, 'Coat Roughness', 0.0)
    setin(bs, 'Coat IOR', d.get('ior', 1.76))
    glow = d.get('emit_strength', 0.0)
    if glow > 0:
        setin(bs, 'Emission Color', d.get('emit', c))
        lk(nt, glow_strength(nt, d, glow), bs.inputs['Emission Strength'])
    return m

def mat_leather(d):
    m, nt, bs = principled(d['name'])
    x, y, z, r, th = coords(nt)
    g = max(d.get('grain', 3.0), 0.3)
    tex = d.get('texture')
    if tex and os.path.isfile(tex):
        im = node(nt, 'ShaderNodeTexImage')
        im.image = bpy.data.images.load(tex, check_existing=True)
        im.extension = 'REPEAT'
        tile = d.get('tile_px', 512.0)
        lk(nt, vec3(nt, M(nt, 'DIVIDE', x, tile), M(nt, 'DIVIDE', y, tile), 0.0), im.inputs['Vector'])
        tint = node(nt, 'ShaderNodeMix', data_type='RGBA', blend_type='MULTIPLY')
        tint.inputs[0].default_value = 1.0
        lk(nt, im.outputs['Color'], tint.inputs[6])
        tint.inputs[7].default_value = tuple(list(d.get('tint', (1.0, 1.0, 1.0))) + [1.0])
        lk(nt, tint.outputs[2], bs.inputs['Base Color'])
        bw = node(nt, 'ShaderNodeRGBToBW')
        lk(nt, im.outputs['Color'], bw.inputs[0])
        bump(nt, bs, bw.outputs[0], 0.6, g * 0.4)
    else:
        vo = node(nt, 'ShaderNodeTexVoronoi', feature='DISTANCE_TO_EDGE')
        vo.inputs['Scale'].default_value = 1.0 / g
        lk(nt, vec3(nt, x, y, z), vo.inputs['Vector'])
        crease = node(nt, 'ShaderNodeMapRange', clamp=True)
        lk(nt, vo.outputs['Distance'], crease.inputs['Value'])
        crease.inputs['From Min'].default_value = 0.0
        crease.inputs['From Max'].default_value = 0.18
        n = noise(nt, vec3(nt, x, y, z), 0.02, 3.0)
        h = M(nt, 'ADD', crease.outputs['Result'], M(nt, 'MULTIPLY', n, 0.3))
        bump(nt, bs, h, 0.7, g * 0.35)
        c = d.get('color', (0.03, 0.025, 0.02))
        mix = node(nt, 'ShaderNodeMix', data_type='RGBA', blend_type='MIX')
        lk(nt, M(nt, 'MULTIPLY_ADD', n, 0.6, M(nt, 'MULTIPLY', crease.outputs['Result'], 0.4)), mix.inputs[0])
        mix.inputs[6].default_value = (c[0] * 0.55, c[1] * 0.55, c[2] * 0.55, 1.0)
        mix.inputs[7].default_value = (c[0] * 1.25, c[1] * 1.25, c[2] * 1.25, 1.0)
        lk(nt, mix.outputs[2], bs.inputs['Base Color'])
        rr = M(nt, 'MULTIPLY_ADD', crease.outputs['Result'], -0.18, d.get('rough', 0.5) + 0.1)
        lk(nt, rr, bs.inputs['Roughness'])
    setin(bs, 'Sheen Weight', d.get('sheen', 0.35))
    setin(bs, 'Sheen Roughness', 0.45)
    if tex and os.path.isfile(tex):
        setin(bs, 'Roughness', d.get('rough', 0.5))
    return m

def mat_alcantara(d):
    m, nt, bs = principled(d['name'])
    x, y, z, r, th = coords(nt)
    c = d.get('color', (0.03, 0.03, 0.03))
    n = noise(nt, vec3(nt, x, y, z), 0.6, 10.0)
    mix = node(nt, 'ShaderNodeMix', data_type='RGBA', blend_type='MIX')
    lk(nt, n, mix.inputs[0])
    mix.inputs[6].default_value = (c[0] * 0.7, c[1] * 0.7, c[2] * 0.7, 1.0)
    mix.inputs[7].default_value = (c[0] * 1.3, c[1] * 1.3, c[2] * 1.3, 1.0)
    lk(nt, mix.outputs[2], bs.inputs['Base Color'])
    setin(bs, 'Roughness', d.get('rough', 0.92))
    setin(bs, 'Sheen Weight', d.get('sheen', 1.0))
    setin(bs, 'Sheen Roughness', 0.35)
    bump(nt, bs, n, 0.15, 0.6)
    return m

def mat_emission(d):
    m, nt = new_mat(d['name'])
    em = node(nt, 'ShaderNodeEmission')
    c = d.get('color', (1, 1, 1))
    em.inputs['Color'].default_value = (c[0], c[1], c[2], 1.0)
    em.inputs['Strength'].default_value = d.get('emit_strength', 1.0)
    out = node(nt, 'ShaderNodeOutputMaterial')
    lk(nt, em.outputs[0], out.inputs['Surface'])
    return m

BUILDERS = {
    'metal': mat_metal, 'guilloche': mat_guilloche, 'carbon': mat_carbon,
    'dielectric': mat_dielectric, 'glass': mat_glass, 'led': mat_led, 'jewel': mat_jewel,
    'leather': mat_leather, 'alcantara': mat_alcantara, 'emission': mat_emission,
}

def make_mat(d):
    m = BUILDERS.get(d.get('kind'), mat_dielectric)(d)
    m['forge_rough'] = float(d.get('rough', 0.5))
    m['forge_metal'] = 1.0 if d.get('kind') in ('metal', 'guilloche') else (0.6 if d.get('kind') == 'carbon' else 0.0)
    return m

def assign(ob, names):
    for n in names:
        ob.data.materials.append(MATS.get(n))

def build_lathe(p):
    prof = p['profile']
    segs = int(p.get('segs', 256))
    bm = bmesh.new()
    rings = []
    for (r, z, mi, sharp) in prof:
        if r < 1e-6:
            rings.append([bm.verts.new((0.0, 0.0, z))])
        else:
            rings.append([bm.verts.new((r * math.cos(2 * math.pi * k / segs), r * math.sin(2 * math.pi * k / segs), z)) for k in range(segs)])
    for i in range(len(rings) - 1):
        a, b = rings[i], rings[i + 1]
        mi = int(prof[i][2])
        for k in range(segs):
            k2 = (k + 1) % segs
            if len(a) == 1 and len(b) == 1:
                continue
            if len(a) == 1:
                vs = (a[0], b[k], b[k2])
            elif len(b) == 1:
                vs = (a[k], a[k2], b[0])
            else:
                vs = (a[k], a[k2], b[k2], b[k])
            try:
                f = bm.faces.new(vs)
                f.material_index = mi
                f.smooth = True
            except ValueError:
                pass
    bm.edges.ensure_lookup_table()
    for i, (r, z, mi, sharp) in enumerate(prof):
        if sharp and len(rings[i]) > 1 and 0 < i < len(prof) - 1:
            ring = set(rings[i])
            for e in bm.edges:
                if e.verts[0] in ring and e.verts[1] in ring:
                    e.smooth = False
    bmesh.ops.remove_doubles(bm, verts=bm.verts, dist=1e-7)
    bmesh.ops.recalc_face_normals(bm, faces=bm.faces)
    ob = mesh_obj(p['name'], bm)
    return ob

def build_extrude(p):
    pts = p['outline']
    cx = sum(q[0] for q in pts) / len(pts)
    cy = sum(q[1] for q in pts) / len(pts)
    rel = [(q[0] - cx, q[1] - cy) for q in pts]
    ob = plate_mesh(p['name'], rel, p['thick'], p['bevel'], segs=10, profile=0.5)
    ob.location.x += cx
    ob.location.y += cy
    return ob

def build_mesh(p):
    bm = bmesh.new()
    vs = [bm.verts.new(tuple(v)) for v in p['verts']]
    fm = p.get('fmats', [])
    for i, f in enumerate(p['faces']):
        try:
            face = bm.faces.new([vs[j] for j in f])
        except ValueError:
            continue
        face.material_index = int(fm[i]) if i < len(fm) else 0
        face.smooth = bool(p.get('smooth', False))
    bmesh.ops.recalc_face_normals(bm, faces=bm.faces)
    for f in bm.faces:
        if f.material_index == 1 and f.normal.z < 0:
            f.normal_flip()
    return mesh_obj(p['name'], bm)

def build_part(p):
    t = p['type']
    ob = build_lathe(p) if t == 'lathe' else (build_extrude(p) if t == 'extrude' else build_mesh(p))
    ob.location = (ob.location.x + p['loc'][0], ob.location.y + p['loc'][1], ob.location.z + p['loc'][2])
    ob.rotation_euler = (0.0, 0.0, p.get('rot', 0.0))
    assign(ob, p['mats'])
    return ob

def camera(sc, f):
    resolution(sc, f['res'][0], f['res'][1])
    c = f['centre']
    if f['type'] == 'ORTHO':
        return ortho_cam(sc, f['ortho_scale'], center=(c[0], c[1]), z=40.0, clip_end=100.0)
    t = math.radians(f.get('tilt', 0.0))
    d = f['distance']
    return persp_cam(sc, (c[0], c[1] - math.sin(t) * d, math.cos(t) * d), (c[0], c[1], 0.0), lens=f['lens'])

LIGHTS = []

def rig(sc, r):
    for ob in LIGHTS:
        bpy.data.objects.remove(ob, do_unlink=True)
    LIGHTS.clear()
    for l in r['lights']:
        ob = area_light(l['name'], l['loc'], l['target'], l['size'][0], l['energy'], tuple(l['color']), size_y=l['size'][1])
        try:
            ob.visible_camera = False
        except Exception:
            pass
        LIGHTS.append(ob)
    # A material may ask for a brighter studio world ('world'): a matcap sphere has to mirror an
    # environment, or a polished ball renders black between the lights.
    boost = max([float(d.get('world', 0.0)) for d in P['materials']] + [0.0])
    studio_world(sc, max(r.get('hdri', 0.0), boost), 'studio.exr', r.get('hdri_rot', 0.0), visible=False)
    sc.view_settings.exposure = r.get('exposure', 0.0)

def swap_rmh(objs, hmin, hmax):
    cache = {}
    saved = []
    for ob in objs:
        if ob.type != 'MESH':
            continue
        saved.append((ob, [s.material for s in ob.material_slots]))
        for s in ob.material_slots:
            src = s.material
            key = src.name if src else '-'
            if key not in cache:
                m, nt = new_mat('rmh_' + key)
                geo = node(nt, 'ShaderNodeNewGeometry')
                sp = node(nt, 'ShaderNodeSeparateXYZ')
                lk(nt, geo.outputs['Position'], sp.inputs[0])
                hz = node(nt, 'ShaderNodeMapRange', clamp=True)
                lk(nt, sp.outputs['Z'], hz.inputs['Value'])
                hz.inputs['From Min'].default_value = hmin
                hz.inputs['From Max'].default_value = hmax
                rough = src.get('forge_rough', 0.5) if src else 0.5
                metal = src.get('forge_metal', 0.0) if src else 0.0
                emission_out(nt, vec3(nt, rough, metal, hz.outputs['Result']))
                cache[key] = m
            s.material = cache[key]
    return saved

def restore(saved):
    for ob, mats in saved:
        for s, m in zip(ob.material_slots, mats):
            s.material = m

# The film's 3D, appended to the hero library's own functions: teardown, tower, reassembly, stills, nameplate.
def post_film(m, d):
    """A thin film on a metal (the heat tint of burnt titanium): its thickness varies across the part, so gold, purple and blue run into each other."""
    nt = m.node_tree; bs = [n for n in nt.nodes if n.type == 'BSDF_PRINCIPLED'][0]
    if 'Thin Film Thickness' not in bs.inputs: return
    x, y, z, r, th = coords(nt); nz = noise(nt, vec3(nt, x, y, z), .035, 3.0); var = float(d.get('film_var', 200.))
    lk(nt, M(nt, 'MULTIPLY_ADD', nz, var, float(d['film_nm']) - var / 2), bs.inputs['Thin Film Thickness']); bs.inputs['Thin Film IOR'].default_value = 1.7
F = ARGS['src']; J = lambda n: json.load(open(os.path.join(F, 'hero_bugatti_%s.json' % n), encoding='utf-8'))
FPS = 60
import time
sc = reset()
P = J('exploded_4')
EX = [J('exploded_%d' % i) for i in range(5)]
SP = {k: J(k) for k in ('wheel24', 'wheel18', 'wheel40', 'brackets', 'hand_speed', 'hand_rpm', 'hand_power', 'hand_torque', 'hub_cap')}
if SKIN and hasattr(SK, 'parts'):
    for j in EX: SK.parts(j, SKIN)                            # the recipe's bezels get their own material (blue on burnt titanium, gold on white ceramic, dark on carbon)
for j in EX + list(SP.values()):
    for d in j['materials']:
        if d['name'] in MATS: continue
        d = dict(d)
        if d['name'] == 'train_steel': d['color'] = [0.30, 0.312, 0.335]
        if d['name'] == 'gunmetal': d['color'] = [0.022, 0.023, 0.026]
        if d['name'] == 'hand_steel': d['color'] = [0.88, 0.90, 0.94]
        if SKIN: SK.apply(d, SKIN)
        MATS[d['name']] = make_mat(d)
        if SKIN and d.get('film_nm'): post_film(MATS[d['name']], d)
LAYER = [bpy.data.objects.new('layer%d' % i, None) for i in range(8)]
for e in LAYER: link(e)
def put(ob, layer):
    ob.parent = LAYER[layer]; return ob
# Plate parts: 0 floor, 1 springs, 2 number rings, 3 bridge, 4 housing -> layer 5.
for i, j in enumerate(EX):
    for p in j['parts']: put(build_part(p), {4: 5}.get(i, i))
PX = 0.01; CC = (0., -76.); RR = (350., 64.); R = 210.
pol = lambda c, r, a: ((c[0] + r * math.sin(math.radians(a))) * PX, -(c[1] - r * math.cos(math.radians(a))) * PX)
def sprite(n, at, z, layer, rot=0.0):
    e = bpy.data.objects.new(n, None); link(e); e.location = (at[0], at[1], z); e.rotation_euler = (0, 0, -math.radians(rot)); put(e, layer)
    for p in SP[n]['parts']: build_part(p).parent = e
    return e
MAIN = ((.282, 0), (.335, 85), (.267, 180), (.342, 275))
WHEELS = [sprite('wheel24', pol(CC, R * r, a), .045, 1) for r, a in MAIN]
CW = sprite('wheel40', pol(CC, 0, 0), .03, 1)
WR = [sprite('wheel18', pol(RR, 135 * .28, a), .045, 1) for a in (0, 90, 180, 270)]
sprite('brackets', pol(CC, 0, 0), .07, 4)
RUBY = []
def ruby(at, r, z):
    m, nt, bs = principled('ruby%d' % len(RUBY)); setin(bs, 'Base Color', (.42, .004, .022)); setin(bs, 'Roughness', .03); setin(bs, 'IOR', 1.76); setin(bs, 'Coat Weight', 1.0); setin(bs, 'Coat Roughness', 0.0)
    setin(bs, 'Emission Color', (1., .006, .005)); setin(bs, 'Emission Strength', 0.0); RUBY.append(bs)
    bm = bmesh.new(); bmesh.ops.create_uvsphere(bm, u_segments=48, v_segments=24, radius=r * PX)
    for f in bm.faces: f.smooth = True
    ob = mesh_obj('ruby', bm); ob.scale = (1, 1, .62); ob.location = (at[0], at[1], z); ob.data.materials.append(m); put(ob, 4)
for r, a in MAIN: ruby(pol(CC, R * r, a), 7.8, .205)
for a in (0, 90, 180, 270): ruby(pol(RR, 135 * .28, a), 5.4, .15)
if SKIN:
    for bs in RUBY: setin(bs, 'Base Color', SK.JEWEL[SKIN][0]); setin(bs, 'Emission Color', SK.JEWEL[SKIN][1])
H_RPM = sprite('hand_rpm', pol(CC, 0, 0), .245, 6, 71.1); H_SPD = sprite('hand_speed', pol(CC, 0, 0), .295, 6, -39.); sprite('hub_cap', pol(CC, 0, 0), .345, 6)
H_PW = sprite('hand_power', pol(RR, 0, 0), .25, 6, 70.); H_TQ = sprite('hand_torque', pol(RR, 0, 0), .20, 6, 24.)
# The app's live figures on their own plane.
bm = bmesh.new(); vs = [bm.verts.new(v) for v in ((-7.2, -2.4, 0), (7.2, -2.4, 0), (7.2, 3.2, 0), (-7.2, 3.2, 0))]; fc = bm.faces.new(vs); uv = bm.loops.layers.uv.new('uv')
for l, c in zip(fc.loops, ((0, 0), (1, 0), (1, 1), (0, 1))): l[uv].uv = c
fig = mesh_obj('figures', bm); fig.location.z = .232; put(fig, 7)
m, nt = new_mat('figures'); im = node(nt, 'ShaderNodeTexImage'); im.image = bpy.data.images.load(ARGS['prints']); bw = node(nt, 'ShaderNodeSeparateColor', mode='HSV'); lk(nt, im.outputs['Color'], bw.inputs[0])
al = node(nt, 'ShaderNodeMapRange', clamp=True); al.inputs['From Min'].default_value = .004; al.inputs['From Max'].default_value = .30; lk(nt, bw.outputs[2], al.inputs['Value'])
em = node(nt, 'ShaderNodeEmission'); lk(nt, im.outputs['Color'], em.inputs['Color']); em.inputs['Strength'].default_value = 2.0; tr = node(nt, 'ShaderNodeBsdfTransparent'); mx = node(nt, 'ShaderNodeMixShader'); out = node(nt, 'ShaderNodeOutputMaterial')
lk(nt, al.outputs['Result'], mx.inputs[0]); lk(nt, tr.outputs[0], mx.inputs[1]); lk(nt, em.outputs[0], mx.inputs[2]); lk(nt, mx.outputs[0], out.inputs['Surface']); fig.data.materials.append(m); fig.visible_shadow = False; fig.visible_glossy = False

r = json.loads(json.dumps(P['rigs'][0])); K = 2.2
for l in r['lights']:
    t = l['target']; l['loc'] = [t[i] + (l['loc'][i] - t[i]) * K for i in range(3)]; l['size'] = [s * K for s in l['size']]; l['energy'] *= K * K
rig(sc, r)
cam = persp_cam(sc, (0, 0, 30), (0, 0, 0), lens=85.0); cam.data.clip_end = 900.
ss = lambda x: (lambda u: u * u * u * (u * (6 * u - 15) + 10))(min(max(x, 0.), 1.))
mix = lambda a, b, u: [x + (y - x) * u for x, y in zip(a, b)] if isinstance(a, (list, tuple)) else a + (b - a) * u
T0, SEG = 2.6, 2.8; T1 = T0 + 8 * SEG; T2, T3, T4, T5 = T1 + 2.0, T1 + 4.8, T1 + 6.6, T1 + 7.6
TOWER = [v - 7.4 for v in (0., 1.9, 3.8, 5.95, 7.6, 10.9, 13.1, 15.1)]
def pose(k):   # k: the layer in focus; what is below waits under it, what is above has flown off
    return [-3.7 if j < k else 0. if j == k else 7. + 1.5 * (j - k) for j in range(8)]
#             target z, y, tilt, az, dist, shift
TOP = (0., .36, 0., 0., 31., 0.)
def chapter(k, u): return (-1.0 if k else 0.2, .25, 51., (14. if k % 2 else -14.) * (1 - 2 * u) * .8, {5: 41., 7: 41.}.get(k, 37.5), -.165)
def state(t):
    if t < T0: c = list(TOP); c[4] = 33. - 2. * t / T0; return [0.] * 8, c
    if t < T1:
        n = min(int((t - T0) / SEG), 7); u = (t - T0) / SEG - n; k = 7 - n; q = ss(u / .36)
        a = [0.] * 8 if n == 0 else pose(k + 1); ca = TOP if n == 0 else chapter(k + 1, 1.)
        return mix(a, pose(k), q), mix(ca, chapter(k, u), q)
    tw = lambda t: (0., .3, 57., -20. + 30. * (t - T1) / (T3 - T1), 70., -.135)
    if t < T3: q = ss((t - T1) / (T2 - T1)); return mix(pose(0), TOWER, q), mix(chapter(0, 1.), tw(t), q)
    q = ss((t - T3) / (T4 - T3)); return mix(TOWER, [0.] * 8, q), mix(tw(T3), TOP, q)
SLOW = .85
TOUT = T1 + (T4 - T1) / SLOW; T5O = T5 + (TOUT - T4)
def tmap(tau):
    # output time -> scene time: layers at 1.0x, the tower (T1..T4) at SLOW, then on
    if tau < T1: return tau
    if tau < TOUT: return T1 + (tau - T1) * SLOW
    return T4 + (tau - TOUT)
def pose_frame(t):
    z, (tz, ty, tilt, az, dist, sh) = state(t)
    for j, e in enumerate(LAYER):
        e.location.z = z[j]
        for o in e.children_recursive:
            o.hide_render = z[j] > 8.2
    a, b = math.radians(tilt), math.radians(az); M3 = Matrix.Rotation(b, 3, 'Z') @ Matrix.Rotation(a, 3, 'X')
    cam.rotation_euler = M3.to_euler(); cam.location = Vector((0, ty, tz)) + M3 @ Vector((0, 0, dist)); cam.data.shift_x = sh
    spin = t * 34.
    for i, w in enumerate(WHEELS): w.rotation_euler.z = math.radians(spin + i * 5)
    CW.rotation_euler.z = -math.radians(spin * .6)
    for i, w in enumerate(WR): w.rotation_euler.z = math.radians((spin if i % 2 else -spin) + 7)
    # The hands sweep while they are the subject, the rubies light one by one while they are.
    s = t - (T0 + SEG); w = math.sin(math.pi * min(max((s - .7) / 1.9, 0), 1)) ** 2
    H_RPM.rotation_euler.z = -math.radians(71.1 - 120 * w); H_SPD.rotation_euler.z = -math.radians(-39. + 95 * w); H_PW.rotation_euler.z = -math.radians(70. - 110 * w); H_TQ.rotation_euler.z = -math.radians(24. - 80 * w)
    s = t - (T0 + 3 * SEG)
    for i, bs in enumerate(RUBY):
        on = ss((s - .9 - .28 * (i % 4)) / .2) if s < 2.9 else 1.; bs.inputs['Emission Strength'].default_value = 3.2 * on if s > 0 else 0.
dev = gpu_cycles(sc, samples=int(ARGS['samples']), denoise=True, bounces=4)
if ARGS.get('cpu'): sc.cycles.device = 'CPU'; sc.cycles.denoiser = 'OPENIMAGEDENOISE'
sc.cycles.caustics_reflective = False; sc.cycles.caustics_refractive = False; sc.cycles.sample_clamp_indirect = 10.0; sc.cycles.use_adaptive_sampling = True; sc.cycles.adaptive_threshold = .04
sc.render.use_persistent_data = True; resolution(sc, *ARGS['res']); view(sc, 'Standard', None, -3.0)
log('device', dev, 'end', T5)
def shoot(name):
    p = os.path.join(OUT, name)
    if not os.path.isfile(p):
        t0 = time.time(); save(sc, p, depth='16' if name.startswith('still_') else '8')
        if name in ARGS.get('qc16_names', []):
            st = sc.render.image_settings; st.color_depth = '16'; os.makedirs(ARGS['qc16_dir'], exist_ok=True)
            bpy.data.images['Render Result'].save_render(os.path.join(ARGS['qc16_dir'], name)); st.color_depth = '8'
        log('frame', name, round(time.time() - t0, 2), 's')
# ---- macro close-ups on the assembled, lit model: the camera pushes from the hero view to a detail and holds; DOF narrows as it closes.
from bpy_extras.object_utils import world_to_camera_view
pose_frame(T5); fig.hide_render = False
W_, H_ = ARGS['res']
HERO = dict(target=(0., .36, 0.), dist=31., tilt=0., az=0., lens=85., fstop=32.)
def aim(p):
    a, b = math.radians(p['tilt']), math.radians(p['az']); M3 = Matrix.Rotation(b, 3, 'Z') @ Matrix.Rotation(a, 3, 'X')
    cam.rotation_euler = M3.to_euler(); cam.location = Vector(p['target']) + M3 @ Vector((0, 0, p['dist'])); cam.data.shift_x = 0.; cam.data.lens = p['lens']
    d = cam.data.dof; d.use_dof = True; d.focus_distance = p['dist']; d.aperture_fstop = p['fstop']
def mixp(a, b, u): return {k: (tuple(x + (y - x) * u for x, y in zip(a[k], b[k])) if isinstance(a[k], tuple) else a[k] + (b[k] - a[k]) * u) for k in a}