//! CarplayIsland's dial body (Blender, Cycles): one lit scene with true heights. From the outside
//! in: a dark land, a polished foot, a turned aluminium cone, a polished lip, the black gap the
//! kit's live sapphire sits over, and the scale's channel with its two leaning walls.
//!
//! The sapphire itself is never in the picture: the family rule keeps the glass live
//! (`docs/design/families/liquid-glass.md`), so the script leaves its seat empty.
//!
//! Passes, all of one scene: `metal_<key>.png` under the studio (exposure −3 stops, one render per
//! light azimuth) and `light.png`, the scale's own light alone, on the floor and on the walls that
//! mirror it.

/// The scene. Lengths are 4K pixels round the dial's centre, z 0 is the face of the panel.
pub const SCRIPT: &str = r#"
import numpy as np

U = 0.01                                     # one 4K pixel
RO, RI = float(ARGS['ro']), float(ARGS['ri'])  # crests of the channel's outer and inner wall
DO, DI = RO - 207.9, RI - 127.9              # the profiles below are drawn for 207.9 and 127.9
FLOOR_IN, FLOOR_OUT = RI + 4.5, RO - 4.3

sc = reset()
gpu_cycles(sc, samples=int(ARGS['samples']), denoise=True, bounces=10)
resolution(sc, ARGS['size'], ARGS['size'])
ortho_cam(sc, float(ARGS['span']) * U, clip_end=60.0)


def principled(name, **inputs):
    m = bpy.data.materials.new(name)
    m.use_nodes = True
    n = m.node_tree.nodes['Principled BSDF']
    for k, v in inputs.items():
        n.inputs[k.replace('_', ' ')].default_value = v
    return m


def fillet(cx, cz, r, a0, a1, n=8):
    # A rounded edge: n + 1 points of a circle, angles in degrees.
    a = np.radians(np.linspace(a0, a1, n + 1))
    return [(cx + r * math.cos(t), cz + r * math.sin(t)) for t in a]


def lathe(name, profile, mat, shift=0.0, seg=1440, sharp=35.0):
    # A profile of (radius, height) in pixels, turned once round the dial's axis.
    p = np.array([(max(r + shift, 0.01), z) for r, z in profile], float) * U
    a = np.linspace(0.0, 2.0 * math.pi, seg, endpoint=False)
    k = len(p)
    v = np.stack([np.outer(np.cos(a), p[:, 0]), np.outer(np.sin(a), p[:, 0]), np.tile(p[:, 1], (seg, 1))], -1)
    i = np.arange(seg)[:, None] * k + np.arange(k - 1)[None]
    j = ((np.arange(seg) + 1) % seg)[:, None] * k + np.arange(k - 1)[None]
    f = np.stack([i, j, j + 1, i + 1], -1).reshape(-1, 4)
    me = bpy.data.meshes.new(name)
    me.from_pydata(v.reshape(-1, 3).tolist(), [], f.tolist())
    me.update()
    me.polygons.foreach_set('use_smooth', np.ones(len(me.polygons), bool))
    me.materials.append(mat)
    me.set_sharp_from_angle(angle=math.radians(sharp))
    return link(bpy.data.objects.new(name, me))


def turned(name, colour, rough, pitch, depth, aniso):
    # A face cut on a lathe: grooves of uneven depth round the axis, so the light fans out along
    # the radius. The tangent is the radius (Cycles spreads the highlight across it).
    m = principled(name, Base_Color=(*colour, 1.0), Metallic=1.0, Roughness=rough, Anisotropic=aniso)
    nt = m.node_tree
    b = nt.nodes['Principled BSDF']
    geo = node(nt, 'ShaderNodeNewGeometry')
    flat = node(nt, 'ShaderNodeVectorMath', operation='MULTIPLY')
    flat.inputs[1].default_value = (1.0, 1.0, 0.0)
    lk(nt, geo.outputs['Position'], flat.inputs[0])
    unit = node(nt, 'ShaderNodeVectorMath', operation='NORMALIZE')
    lk(nt, flat.outputs[0], unit.inputs[0])
    lk(nt, unit.outputs[0], b.inputs['Tangent'])
    radius = node(nt, 'ShaderNodeVectorMath', operation='LENGTH')
    lk(nt, flat.outputs[0], radius.inputs[0])
    along = node(nt, 'ShaderNodeCombineXYZ')
    lk(nt, radius.outputs['Value'], along.inputs[0])
    cut = node(nt, 'ShaderNodeTexNoise')
    cut.inputs['Scale'].default_value = 1.0 / (pitch * U)
    cut.inputs['Detail'].default_value = 1.5
    lk(nt, along.outputs[0], cut.inputs['Vector'])
    bump = node(nt, 'ShaderNodeBump')
    bump.inputs['Strength'].default_value = depth
    bump.inputs['Distance'].default_value = 0.5 * U
    lk(nt, cut.outputs[0], bump.inputs['Height'])
    lk(nt, bump.outputs[0], b.inputs['Normal'])
    wear = node(nt, 'ShaderNodeMapRange')
    for k, v in (('From Min', 0.3), ('From Max', 0.7), ('To Min', rough - 0.05), ('To Max', rough + 0.07)):
        wear.inputs[k].default_value = v
    lk(nt, cut.outputs[0], wear.inputs['Value'])
    lk(nt, wear.outputs[0], b.inputs['Roughness'])
    return m


ALU = (0.84, 0.88, 0.95)                     # real reflectance; the exposure does the darkening
SEAT = turned('seat', ALU, 0.30, 2.3, 0.28, 0.75)
FOOT = principled('foot', Base_Color=(*ALU, 1.0), Metallic=1.0, Roughness=0.13)
LIP = principled('lip', Base_Color=(0.42, 0.44, 0.475, 1.0), Metallic=1.0, Roughness=0.13)  # dark nickel
LAND = principled('land', Base_Color=(0.035, 0.038, 0.042, 1.0), Metallic=1.0, Roughness=0.36)
GROOVE = principled('groove', Base_Color=(0.05, 0.062, 0.072, 1.0), Metallic=1.0, Roughness=0.24)
WALL = principled('wall', Base_Color=(0.60, 0.63, 0.67, 1.0), Metallic=1.0, Roughness=0.20)
BLACK = principled('black', Base_Color=(0.0, 0.0, 0.0, 1.0), Roughness=1.0, Specular_IOR_Level=0.0)
# The unlit floor: smoked acrylic with a polished coat.
ACRYLIC = principled('acrylic', Base_Color=(0.0035, 0.0100, 0.0150, 1.0), Roughness=0.20, IOR=1.6,
                     Coat_Weight=1.0, Coat_Roughness=0.03)

lathe('land', [(244.2, -16), (243.6, -16), (243.0, -4.2)] + fillet(242.2, -4.0, 0.8, 0, 80, 4), LAND, DO)
lathe('foot', [(242.2, -3.2)] + fillet(241.0, -2.9, 1.3, 0, 78) + [(240.6, -1.7)], FOOT, DO)
# The cone: 32 degrees at its foot, 22 at its crown, so the key and the kick land on it.
lathe('seat', [(240.6, -1.7), (236.6, 0.75), (232.6, 2.95), (228.4, 5.0), (224.6, 6.55)], SEAT, DO)
lathe('groove', [(224.6, 6.55), (224.3, 5.7), (223.9, 5.7)], GROOVE, DO)
# The lip: a rounded crest and, inside it, a flat polished bevel of 51 degrees (two more points
# near its ends keep its shading flat). Straight down on it one looks along its mirror over the
# channel's wall and onto the floor, so the ring shines beside the lit part of the scale and stays
# dark beside the rest.
BEVEL = [(223.0, 6.26), (221.38, 4.26)]
lathe('lip', [(224.1, 5.7)] + fillet(223.5, 6.0, 0.55, 0, 141, 8) + BEVEL + fillet(221.65, 3.87, 0.45, 141, 180, 4)
      + [(220.9, -4)], LIP, DO)
lathe('gap', [(220.9, -4), (208.6, -4)], BLACK, DO)
# The walls lean, so they mirror the lit floor and the channel reads as deep.
lathe('outer_wall', [(208.6, -4), (208.6, 0.4)] + fillet(207.9, 0.4, 0.7, 0, 116) + [(203.6, -8.2)], WALL, DO)
FLOOR = lathe('floor', [(FLOOR_OUT, -8.2), (FLOOR_OUT - 3.6, -8.7), (FLOOR_OUT - 13.6, -9.0),
                        ((FLOOR_IN + FLOOR_OUT) / 2, -9.2), (FLOOR_IN + 13.6, -9.0),
                        (FLOOR_IN + 3.6, -8.7), (FLOOR_IN, -8.2)], ACRYLIC)
lathe('inner_wall', [(132.4, -8.2)] + fillet(127.9, 0.4, 0.7, 64, 180) + [(127.0, -6)], WALL, DI)
lathe('well', [(127.0, -6), (0.0, -6)], BLACK, DI)


def engrave(text, font, cap, radius, height, slope_deg, centre_deg):
    # Filled engraving round the cone, the letters standing on its outer edge: each glyph is a
    # paint fill in a slightly wider dark cut.
    paint = principled('paint', Base_Color=(0.80, 0.83, 0.86, 1.0), Roughness=0.55, Specular_IOR_Level=0.2,
                       Emission_Color=(0.80, 0.84, 0.88, 1.0), Emission_Strength=1.35)
    cut = principled('cut', Base_Color=(0.004, 0.004, 0.005, 1.0), Roughness=0.6, Specular_IOR_Level=0.1)
    face = bpy.data.fonts.load(font)
    size = cap / 0.727 * U                   # the face's cap height is 0.727 em
    gap, r = 1.7 * U, radius * U
    glyphs, total = [], -gap
    for ch in text:
        pair = []
        for mat, grow in ((cut, 0.0050), (paint, 0.0028)):
            cu = bpy.data.curves.new('glyph', 'FONT')
            cu.body, cu.font, cu.size, cu.offset, cu.resolution_u = ch, face, size, grow, 6
            cu.materials.append(mat)
            pair.append(link(bpy.data.objects.new('glyph', cu)))
        bpy.context.view_layer.update()
        xs = [c[0] for c in pair[1].bound_box]
        blank = ch == ' '
        w = 0.30 * size if blank else max(xs) - min(xs)
        glyphs.append((pair, w, 0.0 if blank else min(xs)))
        total += w + gap
    slope = math.radians(slope_deg)
    a = math.radians(-centre_deg) - total / 2 / r
    for pair, w, x0 in glyphs:
        t = a + w / 2 / r
        out = Vector((math.cos(t), math.sin(t), 0.0))
        x = Vector((-math.sin(t), math.cos(t), 0.0))
        y = -out * math.cos(slope) + Vector((0.0, 0.0, math.sin(slope)))
        n = x.cross(y)
        for i, ob in enumerate(pair):
            p = out * r + Vector((0.0, 0.0, height * U)) - x * (w / 2 + x0) - y * (cap * U / 2) + n * ((0.30 + 0.12 * i) * U)
            ob.matrix_world = Matrix(((x.x, y.x, n.x, p.x), (x.y, y.y, n.y, p.y), (x.z, y.z, n.z, p.z), (0, 0, 0, 1)))
        a += (w + gap) / r


if ARGS.get('legend'):
    engrave(ARGS['legend'], ARGS['font'], 12.0, 232.6 + DO, 2.95, 27.0, 141.0)

# The studio: soft boxes round the dial, turned together for each light key.
RIG = link(bpy.data.objects.new('rig', None))


def soft_box(name, azimuth, elevation, size, power, fall, colour=(1.0, 1.0, 1.0)):
    # Azimuth clockwise from 3 o'clock on the screen, elevation above the panel, both in degrees.
    az, el = math.radians(-azimuth), math.radians(elevation)
    d = Vector((math.cos(el) * math.cos(az), math.cos(el) * math.sin(az), math.sin(el)))
    bpy.ops.mesh.primitive_plane_add(size=1, location=d * 9.0)
    ob = bpy.context.object
    ob.scale = (size[0], size[1], 1.0)
    ob.rotation_mode = 'QUATERNION'
    ob.rotation_quaternion = (-d).to_track_quat('Z', 'Y')
    m, nt = new_mat(name)
    tc = node(nt, 'ShaderNodeTexCoord')
    centred = node(nt, 'ShaderNodeVectorMath', operation='SUBTRACT')
    centred.inputs[1].default_value = (0.5, 0.5, 0.5)
    lk(nt, tc.outputs['Generated'], centred.inputs[0])
    far = node(nt, 'ShaderNodeVectorMath', operation='LENGTH')
    lk(nt, centred.outputs[0], far.inputs[0])
    near = math_node(nt, 'MULTIPLY_ADD', far.outputs['Value'], vb=-2.0)
    near.node.inputs[2].default_value = 1.0
    near.node.use_clamp = True
    glow = math_node(nt, 'MULTIPLY', math_node(nt, 'POWER', near, vb=1.0 / fall), vb=power)
    em = node(nt, 'ShaderNodeEmission')
    em.inputs['Color'].default_value = (*colour, 1.0)
    lk(nt, glow, em.inputs['Strength'])
    out = node(nt, 'ShaderNodeOutputMaterial')
    lk(nt, em.outputs[0], out.inputs['Surface'])
    ob.data.materials.append(m)
    ob.visible_camera = False
    ob.parent = RIG
    return ob


COOL = (0.84, 0.92, 1.0)
LIGHTS = [
    soft_box('key', 238, 38, (12.5, 5.0), 6.2, 1.7),
    soft_box('kick', 60, 30, (9.0, 3.6), 3.5, 1.7, COOL),
    soft_box('side', 326, 32, (5.0, 2.8), 2.4, 2.4),
    soft_box('low', 146, 30, (5.0, 2.8), 1.9, 2.4, COOL),
    soft_box('strip', 262, 58, (5.2, 0.30), 16.0, 1.4),   # the thin line in the polished lips
]
world = bpy.data.worlds.new('room')
world.use_nodes = True
sc.world = world
ROOM = world.node_tree.nodes['Background']
ROOM.inputs['Color'].default_value = (0.92, 0.96, 1.0, 1.0)

view(sc, 'Standard', exposure=-3.0)
ROOM.inputs['Strength'].default_value = 0.10
for i, swing in enumerate(ARGS['swings']):
    RIG.rotation_euler = (0.0, 0.0, math.radians(-float(swing)))
    save(sc, os.path.join(OUT, '%s_metal_%d.png' % (ARGS['name'], i)))


def caustics(w=1056, h=88, seed=18):
    # Light through a softly rippled sheet, counted where the rays land; mean 1. It wraps round.
    gw, gh = w * 2, h * 4
    fu, fv = np.fft.fftfreq(gw, 0.5)[None, :], np.fft.fftfreq(gh, 0.5)[:, None]

    def ripples(lu, lv, s):
        noise = np.random.default_rng(seed + s).standard_normal((gh, gw))
        k = np.hypot(fu * lu, fv * lv)
        f = np.fft.ifft2(np.fft.fft2(noise) * np.exp(-3.0 * (k * 1.05) ** 2) * (k > 0.12)).real
        return f / f.std()

    sheet = ripples(74, 40, 0) + 0.42 * ripples(34, 21, 1)
    du, dv = np.gradient(sheet, axis=1) * 2, np.gradient(sheet, axis=0) * 2
    rng = np.random.default_rng(seed)
    hits = np.zeros((gh, gw))
    v, u = np.mgrid[0:gh, 0:gw].astype(float)
    for _ in range(9):
        a = (u + rng.random((gh, gw)) - du * 150) % gw
        b = np.clip(v + rng.random((gh, gw)) - dv * 150, 0, gh - 1e-3)
        hits += np.histogram2d(b.ravel(), a.ravel(), bins=(gh, gw), range=((0, gh), (0, gw)))[0]
    hits = np.fft.ifft2(np.fft.fft2(hits / hits.mean()) * np.exp(-110.0 * (fu ** 2 + fv ** 2))).real
    c = hits[gh // 4: gh // 4 + h * 2]
    return (c / c.mean()).astype(np.float32)


def lit_floor():
    # The light guide under the scale: one even light across the band, as on the real display, a
    # touch brighter towards the outer wall, with caustics held well under the print.
    c = caustics()
    h, w = c.shape
    im = bpy.data.images.new('caustics', w, h, float_buffer=True, is_data=True)
    im.pixels.foreach_set(np.stack([c, c, c, np.ones_like(c)], -1).ravel())
    m, nt = new_mat('lit_floor')
    geo = node(nt, 'ShaderNodeNewGeometry')
    xyz = node(nt, 'ShaderNodeSeparateXYZ')
    lk(nt, geo.outputs['Position'], xyz.inputs[0])
    x, y = xyz.outputs['X'], xyz.outputs['Y']
    r = math_node(nt, 'SQRT', math_node(nt, 'ADD', math_node(nt, 'MULTIPLY', x, x), math_node(nt, 'MULTIPLY', y, y)))
    turn = math_node(nt, 'DIVIDE', math_node(nt, 'ARCTAN2', y, x), vb=2.0 * math.pi)
    across = math_node(nt, 'DIVIDE', math_node(nt, 'SUBTRACT', r, vb=FLOOR_IN * U), vb=(FLOOR_OUT - FLOOR_IN) * U)
    uv = node(nt, 'ShaderNodeCombineXYZ')
    lk(nt, turn, uv.inputs[0])
    lk(nt, across, uv.inputs[1])
    tex = node(nt, 'ShaderNodeTexImage')
    tex.image, tex.extension = im, 'REPEAT'
    lk(nt, uv.outputs[0], tex.inputs['Vector'])
    ripple = math_node(nt, 'ADD', math_node(nt, 'MULTIPLY', math_node(nt, 'SUBTRACT', tex.outputs[0], vb=1.0), vb=0.045), vb=1.0)
    guide = math_node(nt, 'ADD', math_node(nt, 'MULTIPLY', across, vb=0.07), vb=0.96)
    em = node(nt, 'ShaderNodeEmission')
    lk(nt, math_node(nt, 'MULTIPLY', math_node(nt, 'MULTIPLY', ripple, guide), vb=0.62), em.inputs['Strength'])
    out = node(nt, 'ShaderNodeOutputMaterial')
    lk(nt, em.outputs[0], out.inputs['Surface'])
    return m


if ARGS.get('light'):
    for ob in LIGHTS:
        ob.hide_render = True
    ROOM.inputs['Strength'].default_value = 0.0
    FLOOR.data.materials[0] = lit_floor()
    view(sc, 'Standard', exposure=0.0)
    save(sc, os.path.join(OUT, ARGS['name'] + '_light.png'))
done()
"#;
