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
    'milk': 1.0, 'milk_colour': (0.78, 0.84, 0.88), 'milk_forward': 0.2,
    # The light guides: share of the fibre's radius (the glass round it shows it 1.47 times as
    # wide, so the light fills the fibre), how much an unlit one covers, and its milk glass.
    'core': 0.60, 'core_cover': 0.35, 'strands': 26,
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
        ('strip', 20, 38, 1500, 46, 0.16, (1, 0.99, 0.97)),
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
        p[:, 3] = np.maximum(p[:, 3] * 0.5, 0.3)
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
        p[:, 3] = np.maximum(p[:, 3] * 0.62, 0.30)
        out.append((p, np.clip(np.linspace(0.35, 1.5, len(p)), 0, 1)))
    return tubes('buds', out, 18)

def spark():
    """The limiter's one piece: a slim drop of light where the trunk enters the body."""
    q = np.linspace(-1, 1, 9)
    r = 5.6 * np.sqrt(np.clip(1 - q * q, 0, 1)) + 0.02
    p = np.column_stack([np.full(9, -7.0), np.linspace(-84, -48, 9), np.full(9, 12.0), r])
    return tubes('spark', [(p, np.ones(9))], 14)

def strands():
    """Milk threads in the wall of the body: they pass either side of the gear, never nearer to it
    than 64 px from the middle, and run together into the trunk."""
    rng = np.random.default_rng(7)
    out = []
    for side in (-1, 1):
        for _ in range(LOOK['strands']):
            face = rng.uniform(-math.radians(44), math.radians(44))
            twist = rng.uniform(-0.3, 0.3)
            foot = rng.uniform(96, 176)
            deep = rng.uniform(2.6, 4.6)
            beat, phase = rng.uniform(1.2, 2.6), rng.uniform(0, 6.28)
            c = []
            for y in np.linspace(foot, -104, 90):
                w = max(4.0, half_width(float(y), side < 0) - deep - 1.5)
                f = face + twist * (foot - y) / 200 + 0.05 * math.sin(y / 31 * beat + phase)
                u = min(1, max(0, (-18 - y) / 56))
                f *= 1 - 0.55 * u
                clear = min(1, max(0, (y + 34) / 44))
                off = max(w * math.cos(f), min(w - 0.5, 64 * clear * clear * (3 - 2 * clear)))
                dz = w * 78 / math.sqrt(w * w * 0.36 + 78 * 78) - 1
                x = axis(float(y)) + side * off * (1 - 0.25 * u)
                c.append((x, y, dz * math.copysign(math.sqrt(max(0.0, 1 - (off / w) ** 2)), f)))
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

def solid(name, colour, rough, cover=1.0):
    """Milk glass; with `cover` under 1 it is only clouded, and what lies behind shows through."""
    m, nt = new_mat(name)
    b = node(nt, 'ShaderNodeBsdfPrincipled')
    b.inputs['Base Color'].default_value = (*colour, 1)
    b.inputs['Roughness'].default_value = rough
    seen = b.outputs[0]
    if cover < 1:
        mix = node(nt, 'ShaderNodeMixShader')
        mix.inputs[0].default_value = cover
        lk(nt, node(nt, 'ShaderNodeBsdfTransparent').outputs[0], mix.inputs[1])
        lk(nt, seen, mix.inputs[2])
        seen = mix.outputs[0]
    lk(nt, seen, node(nt, 'ShaderNodeOutputMaterial').inputs['Surface'])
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
unlit_guide = solid('unlit_guide', LOOK['core_colour'], 0.40, LOOK['core_cover'])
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
done()
