import time
T0 = time.time()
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
# The cell body: a pyramidal soma whose flanks run up, hollow, into the trunk. Half widths of its
# outline (left, right) against y, and the five roots joined to it as round cones
# ((x, y, r) to (x, y, r)).
BODY_Y = [-112, -100, -88, -76, -64, -52, -40, -28, -14, 0, 20, 44, 70, 100, 130, 156, 178, 196, 208, 214]
BODY_L = [11.2, 11.0, 11.2, 12.0, 14.0, 17.8, 24, 34, 51, 70, 92, 110, 122, 131, 134, 127, 109, 80, 45, 0]
BODY_R = [11.2, 11.0, 11.2, 12.0, 13.8, 17.2, 23, 32, 47, 65, 88, 107, 121, 129, 131, 126, 112, 86, 50, 0]
ROOTS = [
    ((-84, 142, 22), (-128, 158, 12.5)),  # lower left
    ((-100, 96, 16), (-131, 88, 8.6)),    # left
    ((86, 146, 20), (113, 166, 10.0)),    # axon hillock, lower right
    ((98, 84, 15), (122, 66, 7.6)),       # right
    ((-50, 176, 18), (-67, 201, 8.6)),    # under
]


def axis(y):
    """The middle line: straight up through the body, then along the trunk to its fork."""
    t = max(0.0, min(1.0, (y + 60) / 90))
    t = t * t * (3 - 2 * t)
    u = max(0.0, min(1.0, (-56 - y) / 56))
    return -7.0 * (1 - t) - 6.0 * u * u * (3 - 2 * u) * 0.35 - 6.0 * u * 0.65


def table(widths):
    """The outline every half px, smoothed three times, its two ends kept."""
    ys = [BODY_Y[0] + 0.5 * i for i in range(int((BODY_Y[-1] - BODY_Y[0]) * 2) + 1)]
    out = []
    for y in ys:
        k = max(i for i in range(len(BODY_Y) - 1) if BODY_Y[i] <= y) if y < BODY_Y[-1] else len(BODY_Y) - 2
        t = (y - BODY_Y[k]) / (BODY_Y[k + 1] - BODY_Y[k])
        out.append(widths[k] + (widths[k + 1] - widths[k]) * t)
    for _ in range(3):
        s = out[:]
        for i in range(1, len(out) - 1):
            r = min(10, i, len(out) - 1 - i)
            s[i] = sum(out[i - r:i + r + 1]) / (2 * r + 1)
        out = s
    return ys, out


TAB_Y, TAB_L = table(BODY_L)
_, TAB_R = table(BODY_R)


def half_width(y, left):
    """Half width of the body at `y` (px)."""
    tab = TAB_L if left else TAB_R
    i = (y - TAB_Y[0]) * 2
    if i <= 0:
        return tab[0]
    if i >= len(tab) - 1:
        return 0.01
    k = int(i)
    return max(0.01, tab[k] + (tab[k + 1] - tab[k]) * (i - k))
import numpy as np

PX = 0.01                         # Blender units per local 4K px
CELL = json.load(open(ARGS['cell'], encoding='utf-8'))
SKIN = np.load(ARGS['skin'])
TREE = CELL['fibres']
LOOK = {
    # Lampworked borosilicate: clear in the body, milk glass in the trunk, crown and roots.
    'tint': (0.97, 0.985, 1.0), 'rough': 0.02, 'ior': 1.47, 'wave': 0.10, 'wave_scale': 2.6,
    # Blown thin inside the first radius round the body's middle, solid rod outside the second.
    'blown': (1.55, 1.95),
    'milk': 7.0, 'milk_colour': (0.78, 0.84, 0.88), 'milk_forward': 0.2,
    # The light guides: share of the fibre's radius, and the unlit milk glass of each part.
    'core': 0.36, 'strands': 26,
    'core_colour': (0.70, 0.73, 0.75), 'strand_colour': (0.80, 0.83, 0.85), 'hair_colour': (0.62, 0.66, 0.69),
    # Strength of each light pass. The dash scales them again; these only set the balance
    # between the light in a guide and what the glass round it catches.
    'lit_tree': 1.6, 'lit_bud': 1.7, 'lit_strand': 2.4, 'lit_spark': 6.0, 'lit_hair': 0.6, 'lit_crown': 1.6,
    'membrane': 1.3, 'membrane_power': 3.0,
    # Softboxes: azimuth from the key, elevation (deg), length, width (px), power, colour. They
    # stand low and behind, so the glass shows its edges and the body stays dark for the gear.
    'lights': [
        ('key', 0, -8, 300, 300, 1.5, (1, 0.99, 0.97)),
        ('edge_left', 315, -46, 900, 300, 0.52, (0.9, 0.96, 1)),
        ('edge_right', 135, -46, 900, 300, 0.42, (0.94, 0.97, 1)),
        ('top', 45, -34, 1700, 330, 0.50, (0.9, 0.96, 1)),
        ('sky', 40, 74, 1500, 1500, 0.010, (0.94, 0.97, 1)),
    ],
}
LOOK.update(ARGS.get('look', {}))

sc = reset()
if gpu_cycles(sc, samples=64, denoise=True, bounces=24) == 'CPU':
    raise RuntimeError('no OptiX or CUDA device: this scene is for the graphics card')
sc.cycles.use_adaptive_sampling = True
sc.cycles.adaptive_threshold = 0.012
sc.cycles.volume_bounces = 4
sc.cycles.transparent_max_bounces = 16
sc.cycles.sample_clamp_indirect = 8.0
sc.cycles.film_transparent_glass = True
sc.cycles.film_transparent_roughness = 0.1
X, Y, W, H = ARGS['frame']
ortho_cam(sc, W * PX, center=((X + W / 2) * PX, -(Y + H / 2) * PX), z=30.0)
resolution(sc, round(W * ARGS['scale']), round(H * ARGS['scale']))
world = bpy.data.worlds.new('dark')
sc.world = world
world.use_nodes = True
world.node_tree.nodes['Background'].inputs[0].default_value = (0, 0, 0, 1)

# ---- shapes

def mesh(name, v, q, glow=None, inside_out=False):
    """`v` in local px (y down), `q` quads. The normals face out, or in for a hollow."""
    v = np.asarray(v, np.float32) * PX
    v[:, 1] *= -1
    q = np.asarray(q, np.int32)
    a, b, c = v[q[:, 0]], v[q[:, 1]], v[q[:, 2]]
    if (float((np.cross(a, b) * c).sum()) < 0) != inside_out:
        q = q[:, ::-1]
    me = bpy.data.meshes.new(name)
    me.vertices.add(len(v))
    me.vertices.foreach_set('co', v.ravel())
    me.loops.add(q.size)
    me.loops.foreach_set('vertex_index', q.ravel())
    me.polygons.add(len(q))
    me.polygons.foreach_set('loop_start', np.arange(0, q.size, 4, dtype=np.int32))
    me.update(calc_edges=True)
    me.shade_smooth()
    if glow is not None:
        me.attributes.new('glow', 'FLOAT', 'POINT').data.foreach_set('value', np.asarray(glow, np.float32))
    return link(bpy.data.objects.new(name, me))

def tubes(name, chains, sides):
    """One mesh of tubes with round ends. `chains`: (points (m, 4) as x, y, z, radius; glow (m,)).
    The ends reach a radius past the last points, so rods that meet at a fork leave no gap."""
    caps = ((0.55, 0.80), (0.90, 0.40), (1.0, 0.03))
    vs, qs, gs = [], [], []
    base = 0
    for pts, glow in chains:
        pts = np.asarray(pts, float)
        glow = np.asarray(glow, float)
        head, tail = pts[0, :3] - pts[1, :3], pts[-1, :3] - pts[-2, :3]
        head, tail = head / (np.linalg.norm(head) + 1e-9), tail / (np.linalg.norm(tail) + 1e-9)
        r0, r1 = pts[0, 3], pts[-1, 3]
        first = [(*(pts[0, :3] + head * r0 * d), r0 * k) for d, k in reversed(caps)]
        last = [(*(pts[-1, :3] + tail * r1 * d), r1 * k) for d, k in caps]
        pts = np.vstack([first, pts, last])
        glow = np.concatenate([np.full(3, glow[0]), glow, np.full(3, glow[-1])])
        m = len(pts)
        c, r = pts[:, :3], pts[:, 3]
        t = np.gradient(c, axis=0)
        t /= np.linalg.norm(t, axis=1)[:, None] + 1e-9
        u = np.cross(t, np.array([0.12, 0.07, 1.0]))
        u /= np.linalg.norm(u, axis=1)[:, None] + 1e-9
        w = np.cross(t, u)
        an = np.arange(sides) * 2 * math.pi / sides
        ring = u[:, None] * np.cos(an)[None, :, None] + w[:, None] * np.sin(an)[None, :, None]
        vs.append((c[:, None] + ring * r[:, None, None]).reshape(-1, 3))
        gs.append(np.repeat(glow, sides))
        i, j = np.arange(m - 1)[:, None] * sides, np.arange(sides)[None]
        a, b = (i + j).ravel(), (i + (j + 1) % sides).ravel()
        qs.append(np.stack([a, b, b + sides, a + sides], 1) + base)
        base += m * sides
    return mesh(name, np.concatenate(vs), np.concatenate(qs), np.concatenate(gs))

def of_level(items, level):
    return [f for f in items if TREE[f['host']]['level'] == level]

def light_guide(level):
    """The core inside every fibre of one level, and the stubs of the blind twigs on it."""
    out = []
    for f in TREE:
        if f['level'] != level:
            continue
        p = np.array(f['pts'])
        p[:, 3] = np.maximum(p[:, 3] * LOOK['core'], 0.55)
        if level == 1:
            p[:, 3] *= np.clip(np.linspace(0, 2.2, len(p)), 0.04, 1) ** 0.8
        out.append((p, np.ones(len(p))))
    for f in of_level(CELL['twigs'], level):
        p = np.array(f['pts'])
        p[:, 3] = np.maximum(p[:, 3] * 0.3, 0.3)
        out.append((p, np.linspace(0.30, 0.0, len(p))))
    return tubes('guide%d' % level, out, 10)

def hair(level):
    """The branchlets of one level: hair rods of milk glass that glow faintly from the root."""
    out = []
    for f in of_level(CELL['lets'], level):
        p = np.array(f['pts'])[::2]
        p[:, 3] = np.maximum(p[:, 3], 0.30)
        root, tip = ((0.55, 0.30), (0.34, 0.18), (0.20, 0.06))[f['depth']]
        out.append((p, np.linspace(root, tip, len(p))))
    return tubes('hair%d' % level, out, 8)

def buds():
    out = []
    for e in CELL['ends']:
        p = np.array(e['pts'])[:-1]
        p[:, 3] = np.maximum(p[:, 3] * 0.50, 0.30)
        out.append((p, np.clip(np.linspace(0.35, 1.5, len(p)), 0, 1)))
    return tubes('buds', out, 18)

def spark():
    """The limiter's one piece: a slim drop of light where the trunk enters the body."""
    q = np.linspace(-1, 1, 9)
    r = 5.6 * np.sqrt(np.clip(1 - q * q, 0, 1)) + 0.02
    p = np.column_stack([np.full(9, -7.0), np.linspace(-84, -48, 9), np.full(9, 4.0), r])
    return tubes('spark', [(p, np.ones(9))], 14)

def strands():
    """Milk threads in the wall of the body: they pass either side of the gear and run together
    into the trunk."""
    rng = np.random.default_rng(7)
    out = []
    for side in (-1, 1):
        for _ in range(LOOK['strands']):
            face = rng.uniform(-math.radians(48), math.radians(48))
            twist = rng.uniform(-0.5, 0.5)
            foot = rng.uniform(96, 176)
            deep = rng.uniform(2.6, 4.6)
            beat, phase = rng.uniform(1.2, 2.6), rng.uniform(0, 6.28)
            c = []
            for y in np.linspace(foot, -104, 90):
                w = max(4.0, half_width(float(y), side < 0) - deep - 1.5)
                f = face + twist * (foot - y) / 200 + 0.05 * math.sin(y / 31 * beat + phase)
                u = min(1, max(0, (-18 - y) / 56))
                f *= 1 - 0.55 * u
                dz = w * 78 / math.sqrt(w * w * 0.36 + 78 * 78) - 1
                x = axis(float(y)) + side * w * math.cos(f) * (1 - 0.25 * u)
                c.append((x, y, dz * math.sin(f)))
            c = np.array(c)
            y = c[:, 1]
            r = rng.uniform(0.5, 0.95) * np.clip((foot - y) / 40 + 0.25, 0.25, 1) * np.clip((y + 104) / 26 + 0.12, 0.12, 1)
            out.append((np.column_stack([c, r]), np.clip(1 - (y + 30) / 215, 0.05, 1) ** 1.5))
    return tubes('strands', out, 6)

glass_ob = mesh('skin', SKIN['skin_v'], SKIN['skin_q'])
hollow_ob = mesh('hollow', SKIN['cavity_v'], SKIN['cavity_q'], inside_out=True)
guides = {lv: light_guide(lv) for lv in range(1, 6)}
hairs = {lv: hair(lv) for lv in range(2, 6)}
bud_ob, spark_ob, strand_ob = buds(), spark(), strands()
log('parts built')

# ---- materials

def dress(ob, m):
    ob.data.materials.clear()
    ob.data.materials.append(m)

def ramp(nt, value, lo, hi, a, b):
    n = node(nt, 'ShaderNodeMapRange', interpolation_type='SMOOTHSTEP')
    for k, v in (('From Min', lo), ('From Max', hi), ('To Min', a), ('To Max', b)):
        n.inputs[k].default_value = v
    lk(nt, value, n.inputs['Value'])
    return n.outputs['Result']

def glass(milky):
    m, nt = new_mat('blown_glass')
    out = node(nt, 'ShaderNodeOutputMaterial')
    b = node(nt, 'ShaderNodeBsdfGlass')
    b.inputs['Color'].default_value = (*LOOK['tint'], 1)
    b.inputs['Roughness'].default_value = LOOK['rough']
    b.inputs['IOR'].default_value = LOOK['ior']
    tc = node(nt, 'ShaderNodeTexCoord')
    # The slow unevenness of glass worked in a flame.
    wave = node(nt, 'ShaderNodeTexNoise')
    wave.inputs['Scale'].default_value = LOOK['wave_scale']
    wave.inputs['Detail'].default_value = 2.0
    bump = node(nt, 'ShaderNodeBump')
    bump.inputs['Strength'].default_value = LOOK['wave']
    bump.inputs['Distance'].default_value = 0.05
    lk(nt, tc.outputs['Object'], wave.inputs['Vector'])
    lk(nt, wave.outputs[0], bump.inputs['Height'])
    lk(nt, bump.outputs[0], b.inputs['Normal'])
    # The body is blown thin: its wall mirrors at a glance but does not bend what lies behind it.
    # The trunk, the crown and the roots are drawn from solid rod.
    sp = node(nt, 'ShaderNodeSeparateXYZ')
    lk(nt, tc.outputs['Object'], sp.inputs[0])
    dx = math_node(nt, 'MULTIPLY', sp.outputs['X'], vb=1.10)
    dy = math_node(nt, 'SUBTRACT', sp.outputs['Y'], vb=-1.02)
    r2 = math_node(nt, 'ADD', math_node(nt, 'MULTIPLY', dx, dx), math_node(nt, 'MULTIPLY', dy, dy))
    r = math_node(nt, 'SQRT', r2)
    mirror = node(nt, 'ShaderNodeBsdfGlossy')
    mirror.inputs['Color'].default_value = (*LOOK['tint'], 1)
    mirror.inputs['Roughness'].default_value = LOOK['rough']
    lk(nt, bump.outputs[0], mirror.inputs['Normal'])
    # A pane: light leaves the wall at the angle it came in at, so its back face mirrors as much
    # as its front one. The node turns the index over on a back face; this turns it back.
    grazing = node(nt, 'ShaderNodeFresnel')
    behind = node(nt, 'ShaderNodeNewGeometry').outputs['Backfacing']
    swing = math_node(nt, 'MULTIPLY', behind, vb=1 / LOOK['ior'] - LOOK['ior'])
    lk(nt, math_node(nt, 'ADD', swing, vb=LOOK['ior']), grazing.inputs['IOR'])
    lk(nt, bump.outputs[0], grazing.inputs['Normal'])
    wall = node(nt, 'ShaderNodeMixShader')
    lk(nt, grazing.outputs[0], wall.inputs[0])
    lk(nt, node(nt, 'ShaderNodeBsdfTransparent').outputs[0], wall.inputs[1])
    lk(nt, mirror.outputs[0], wall.inputs[2])
    both = node(nt, 'ShaderNodeMixShader')
    lk(nt, ramp(nt, r, LOOK['blown'][0], LOOK['blown'][1], 0.0, 1.0), both.inputs[0])
    lk(nt, wall.outputs[0], both.inputs[1])
    lk(nt, b.outputs[0], both.inputs[2])
    lk(nt, both.outputs[0], out.inputs['Surface'])
    if milky:
        # Milk glass away from the body, clear inside it.
        v = node(nt, 'ShaderNodeVolumePrincipled')
        v.inputs['Color'].default_value = (*LOOK['milk_colour'], 1)
        v.inputs['Anisotropy'].default_value = LOOK['milk_forward']
        lk(nt, ramp(nt, r, 1.45, 1.95, 0.0, LOOK['milk']), v.inputs['Density'])
        lk(nt, v.outputs[0], out.inputs['Volume'])
    return m

def solid(name, colour, rough):
    m, nt = new_mat(name)
    b = node(nt, 'ShaderNodeBsdfPrincipled')
    b.inputs['Base Color'].default_value = (*colour, 1)
    b.inputs['Roughness'].default_value = rough
    lk(nt, b.outputs[0], node(nt, 'ShaderNodeOutputMaterial').inputs['Surface'])
    return m

def lamp(colour, strength, edge):
    """Light from the `glow` attribute, falling off towards the rod's edge so it reads round."""
    m, nt = new_mat('lamp')
    at = node(nt, 'ShaderNodeAttribute', attribute_name='glow')
    lw = node(nt, 'ShaderNodeLayerWeight')
    lw.inputs['Blend'].default_value = 0.5
    facing = math_node(nt, 'SUBTRACT', b=lw.outputs['Facing'], va=1.0)
    rod = math_node(nt, 'POWER', facing, vb=edge)
    e = node(nt, 'ShaderNodeEmission')
    e.inputs['Color'].default_value = (*colour, 1)
    lk(nt, math_node(nt, 'MULTIPLY', math_node(nt, 'MULTIPLY', rod, at.outputs['Fac']), vb=strength), e.inputs['Strength'])
    lk(nt, e.outputs[0], node(nt, 'ShaderNodeOutputMaterial').inputs['Surface'])
    return m

def membrane():
    """The body's rim alone, steady at the limiter: bright where the wall turns away, fading out
    up the trunk."""
    m, nt = new_mat('membrane')
    geo = node(nt, 'ShaderNodeNewGeometry')
    n = node(nt, 'ShaderNodeSeparateXYZ')
    lk(nt, geo.outputs['Normal'], n.inputs[0])
    turned = math_node(nt, 'SUBTRACT', b=math_node(nt, 'ABSOLUTE', n.outputs['Z']), va=1.0)
    rim = math_node(nt, 'POWER', turned, vb=LOOK['membrane_power'])
    at = node(nt, 'ShaderNodeSeparateXYZ')
    lk(nt, geo.outputs['Position'], at.inputs[0])
    e = node(nt, 'ShaderNodeEmission')
    e.inputs['Color'].default_value = (1, 1, 1, 1)
    lk(nt, math_node(nt, 'MULTIPLY', rim, ramp(nt, at.outputs['Y'], 0.30, 0.74, LOOK['membrane'], 0.0)), e.inputs['Strength'])
    lk(nt, e.outputs[0], node(nt, 'ShaderNodeOutputMaterial').inputs['Surface'])
    return m

clear_glass, milk_glass = glass(False), glass(True)
unlit_guide = solid('unlit_guide', LOOK['core_colour'], 0.40)
unlit_strand = solid('unlit_strand', LOOK['strand_colour'], 0.25)
unlit_hair = solid('unlit_hair', LOOK['hair_colour'], 0.16)

def unlit():
    dress(glass_ob, milk_glass)
    dress(hollow_ob, clear_glass)
    for ob in (*guides.values(), bud_ob, spark_ob):
        dress(ob, unlit_guide)
    for ob in hairs.values():
        dress(ob, unlit_hair)
    dress(strand_ob, unlit_strand)

# ---- light

def softbox(name, az, el, length, width, power, colour, away=1500.0):
    """The rig's convention: azimuth clockwise from 3 o'clock on screen, power 1 straight above
    a white plane is about 0.8. The box fades out to its edges, so no reflection has a hard
    side."""
    a, e = math.radians(az), math.radians(el)
    d = away * PX
    ld = bpy.data.lights.new(name, 'AREA')
    ld.shape = 'RECTANGLE'
    ld.size, ld.size_y = length * PX, width * PX
    ld.energy = power * 10 * d * d
    ld.color = colour
    ld.use_nodes = True
    nt = ld.node_tree
    uv = node(nt, 'ShaderNodeSeparateXYZ')
    lk(nt, node(nt, 'ShaderNodeNewGeometry').outputs['Parametric'], uv.inputs[0])

    def window(c):
        k = math_node(nt, 'SUBTRACT', math_node(nt, 'MULTIPLY', c, vb=2.0), vb=1.0)
        inside = math_node(nt, 'SUBTRACT', b=math_node(nt, 'MULTIPLY', k, k), va=1.0)
        return math_node(nt, 'POWER', math_node(nt, 'MAXIMUM', inside, vb=0.0), vb=2.0)

    # 3.52 = 1 / the window's mean, so the power stays as set.
    shade = math_node(nt, 'MULTIPLY', math_node(nt, 'MULTIPLY', window(uv.outputs[0]), window(uv.outputs[1])), vb=3.52)
    lk(nt, shade, [n for n in nt.nodes if n.type == 'EMISSION'][0].inputs['Strength'])
    ob = link(bpy.data.objects.new(name, ld))
    ob.location = (math.cos(a) * math.cos(e) * d, -math.sin(a) * math.cos(e) * d, math.sin(e) * d)
    ob.rotation_euler = (-ob.location).to_track_quat('-Z', 'Y').to_euler()
    ob.visible_camera = False
    return ob

def rig(key):
    for ob in [o for o in sc.objects if o.type == 'LIGHT']:
        bpy.data.objects.remove(ob, do_unlink=True)
    for name, az, el, length, width, power, colour in LOOK['lights']:
        softbox(name, key + az, el, length, width, power, tuple(colour))

def shoot(name, samples):
    sc.cycles.samples = samples
    save(sc, os.path.join(OUT, name + '.exr'), exr=True)

# ---- the passes: the unlit cell under each key, and its own light, one part per channel

PARTS = [o for o in sc.objects if o.type == 'MESH' and o is not spark_ob]
RGB = ((1, 0, 0), (0, 1, 0), (0, 0, 1))

def show(parts):
    for ob in [o for o in sc.objects if o.type == 'MESH']:
        ob.hide_render = ob not in parts

def dark():
    for ob in [o for o in sc.objects if o.type == 'LIGHT']:
        ob.hide_render = True

def rest(i):
    show(PARTS)
    unlit()
    rig(ARGS['keys'][i])
    shoot('rest_%d' % i, ARGS['rest_samples'])

def lit(name, parts, with_spark=False):
    """`parts`: (object, its strength in LOOK, the level whose hair glows with it). The third
    channel of `light_c` is the whole crown's hair: the cell fires, every branchlet lights."""
    show(PARTS + [spark_ob] if with_spark else PARTS)
    unlit()
    dark()
    for colour, (ob, strength, level) in zip(RGB, parts):
        dress(ob, lamp(colour, LOOK[strength], 0.9 if strength == 'lit_tree' else 0.7))
        if level:
            dress(hairs[level], lamp(colour, LOOK['lit_hair'], 0.4))
    if with_spark:
        crown = lamp(RGB[2], LOOK['lit_crown'], 0.4)
        for ob in hairs.values():
            dress(ob, crown)
    shoot(name, ARGS['light_samples'])

def rim():
    show([glass_ob])
    dark()
    dress(glass_ob, membrane())
    shoot('light_d', 32)

rest(0)
lit('light_a', ((guides[1], 'lit_tree', None), (guides[2], 'lit_tree', 2), (guides[3], 'lit_tree', 3)))
lit('light_b', ((guides[4], 'lit_tree', 4), (guides[5], 'lit_tree', 5), (bud_ob, 'lit_bud', None)))
lit('light_c', ((strand_ob, 'lit_strand', None), (spark_ob, 'lit_spark', None)), with_spark=True)
rim()
for i in range(1, len(ARGS['keys'])):
    rest(i)

# Scratch only: looks at the unlit cell, one change each, while the hold has time left.
def left():
    return 11.5 * 60 - (time.time() - T0)

def crop(box=None, percent=50):
    r = sc.render
    r.resolution_percentage = percent
    r.use_border = r.use_crop_to_border = box is not None
    if box:
        x, y, w, h = box
        r.border_min_x, r.border_max_x = (x - X) / W, (x + w - X) / W
        r.border_min_y, r.border_max_y = 1 - (y + h - Y) / H, 1 - (y - Y) / H

def look(tag, box=None, percent=50, strip=False, samples=48):
    if left() < 30:
        log('no time for look ' + tag)
        return
    show([o for o in sc.objects if o.type == 'MESH' and o is not spark_ob])
    unlit()
    rig(ARGS['keys'][0])
    if strip:
        softbox('strip', ARGS['keys'][0] + 20, 38, 1500, 46, 0.16, (1, 0.99, 0.97))
    shoot('look_' + tag, samples)

def milk(v):
    for n in milk_glass.node_tree.nodes:
        if n.type == 'MAP_RANGE' and n.outputs[0].links and n.outputs[0].links[0].to_socket.name == 'Density':
            n.inputs['To Max'].default_value = v

def mirrored(on):
    for m in (clear_glass, milk_glass):
        for n in m.node_tree.nodes:
            if n.name in SWING[m.name]:
                n.inputs[1].default_value = 0.0 if on else 1 / LOOK['ior'] - LOOK['ior']

SWING = {m.name: [n.name for n in m.node_tree.nodes if n.type == 'MATH' and n.operation == 'MULTIPLY' and not n.inputs[1].is_linked and abs(n.inputs[1].default_value - (1 / LOOK['ior'] - LOOK['ior'])) < 1e-4] for m in (clear_glass, milk_glass)}
log('swing nodes ' + str(SWING))
BODY_BOX, CROWN = (-190, -110, 380, 340), (-250, -300, 420, 280)
look('crown_base', CROWN, 150)
look('crown_strip', CROWN, 150, strip=True)
milk(2.0)
look('milk2')
look('crown_milk2_strip', CROWN, 150, strip=True)
milk(0.4)
look('milk04_strip', strip=True)
look('crown_milk04_strip', CROWN, 150, strip=True)
milk(LOOK['milk'])
mirrored(True)
look('body_mirrored', BODY_BOX, 100)
mirrored(False)
old = strand_ob
LOOK['strands'] = 44
strand_ob = strands()
bpy.data.objects.remove(old, do_unlink=True)
look('body_dense', BODY_BOX, 100)

def to_npy(folder):
    for f in sorted(os.listdir(folder)):
        if not f.endswith('.exr'):
            continue
        im = bpy.data.images.load(os.path.join(folder, f), check_existing=False)
        w, h = im.size
        a = np.empty(w * h * 4, np.float32)
        im.pixels.foreach_get(a)
        np.save(os.path.join(folder, f[:-4] + '.npy'), a.reshape(h, w, 4)[::-1].astype(np.float16))
        bpy.data.images.remove(im)
to_npy(OUT)

done()
