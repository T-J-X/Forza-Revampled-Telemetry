//! What the two scenes of CarplayIsland share: the lights of TJX's film render, the metals, the glass
//! and the shapes they are turned and cut to. The script of [`super::dial`] or [`super::glass`]
//! follows it.
//!
//! A length is a 4K pixel, x right and y up from the middle of the dash, z towards the viewer with 0
//! at the face of the panel. The light stands where it does in the film. For a corner it swings round
//! the dash by the degrees in `swings`: the lamps turn together, the ceiling hangs still and only
//! leans its brightness to that side, and the cabin the glass mirrors does not move at all.

/// The shared head of both scripts.
pub const SCENE: &str = r#"
import numpy as np

U = 0.01                                     # one 4K pixel
SCALE = int(ARGS['scale'])
sc = reset()
gpu_cycles(sc, samples=int(ARGS['samples']), denoise=True, bounces=12)
SAMPLES = sc.cycles.samples
sc.cycles.transparent_max_bounces = 64       # a ray passes every lamp in front of the one it mirrors
MOVES = []                                   # called with the light's swing, -1 to 1


def look_at(x, y, w, h):
    # The picture: w x h pixels of the dash round (x, y), seen straight on.
    resolution(sc, w * SCALE, h * SCALE)
    ortho_cam(sc, w * U, center=(x * U, y * U), z=30.0, clip_end=80.0)


# ------------------------------------------------------------------------------------- the shapes

def fillet(cx, cz, r, a0, a1, n=8):
    # A rounded edge: n + 1 points of a circle, angles in degrees.
    a = np.radians(np.linspace(a0, a1, n + 1))
    return [(cx + r * math.cos(t), cz + r * math.sin(t)) for t in a]


def quads(name, v, mat, sharp, closed):
    # `v` holds loops of points: v[i, k] is point i of loop k. `closed` fills the first and the last.
    seg, k = v.shape[0], v.shape[1]
    i = np.arange(seg)[:, None] * k + np.arange(k - 1)[None]
    j = ((np.arange(seg) + 1) % seg)[:, None] * k + np.arange(k - 1)[None]
    f = np.stack([i, j, j + 1, i + 1], -1).reshape(-1, 4).tolist()
    if closed:
        f.append([s * k for s in range(seg)][::-1])
        f.append([s * k + k - 1 for s in range(seg)])
    me = bpy.data.meshes.new(name)
    me.from_pydata(v.reshape(-1, 3).tolist(), [], f)
    me.update()
    me.polygons.foreach_set('use_smooth', np.ones(len(me.polygons), bool))
    me.materials.append(mat)
    me.set_sharp_from_angle(angle=math.radians(sharp))
    ob = link(bpy.data.objects.new(name, me))
    ob.hide_render = True
    return ob


def lathe(name, profile, mat, at, seg=1440, sharp=35.0):
    # A profile of (radius, height), turned once round `at`.
    p = np.array([(max(r, 0.01), z) for r, z in profile], float) * U
    a = np.linspace(0.0, 2.0 * math.pi, seg, endpoint=False)
    v = np.stack([np.outer(np.cos(a), p[:, 0]), np.outer(np.sin(a), p[:, 0]), np.tile(p[:, 1], (seg, 1))], -1)
    ob = quads(name, v, mat, sharp, False)
    ob.location = (at[0] * U, at[1] * U, 0.0)
    return ob


def bend(total, ramp, n):
    # A bend through `total` radians whose curvature rises and falls without a jump.
    t = np.linspace(0.0, 1.0, n)
    q = lambda x: np.clip(x, 0.0, 1.0) ** 2 * (3.0 - 2.0 * np.clip(x, 0.0, 1.0))
    k = q(t / ramp) * q((1.0 - t) / ramp)
    phi = np.concatenate([[0.0], np.cumsum((k[1:] + k[:-1]) / 2.0)])
    phi *= total / phi[-1]
    mid = (phi[1:] + phi[:-1]) / 2.0
    return phi, np.concatenate([[0.0], np.cumsum(np.cos(mid))]), np.concatenate([[0.0], np.cumsum(np.sin(mid))])


def soft_outline(w, h, r, n=97, side=40):
    # Points and outward normals of a rounded rectangle, counter-clockwise. Its corners bend without a
    # jump, so no reflection breaks where one begins, and cut as much off the diagonal as a circle of
    # radius r. The end of a rod is one bend of half a turn.
    P, N = [], []
    rod = h < 2.6 * r
    phi, x, y = bend(math.pi, 0.30, 2 * n - 1) if rod else bend(math.pi / 2.0, 0.42, n)
    if rod:
        k = h / y[-1]
        x, y, e = x * k, y * k, x.max() * k
    else:
        m = len(phi) // 2
        k = (math.sqrt(2.0) - 1.0) * r / math.hypot(x[-1] - x[m], y[m])
        x, y, e = x * k, y * k, x[-1] * k
    turns = 2 if rod else 4
    for q in range(turns):
        a = q * 2.0 * math.pi / turns
        c, s = math.cos(a), math.sin(a)
        W, H = (h, w) if (not rod and q % 2) else (w, h)
        ex = np.linspace(-(W / 2 - e), W / 2 - e, side)[1:-1]
        px, py = np.r_[ex, W / 2 - e + x], np.r_[np.full_like(ex, -H / 2), -H / 2 + y]
        f = np.r_[np.zeros_like(ex), phi]
        nx, ny = np.sin(f), -np.cos(f)
        P.append(np.c_[c * px - s * py, s * px + c * py])
        N.append(np.c_[c * nx - s * ny, s * nx + c * ny])
    return np.vstack(P), np.vstack(N)


def slab(name, w, h, r, profile, mat, at, sharp=8.0):
    # A solid whose edge runs round a rounded rectangle: profile = (inset from the outline, height).
    P, N = soft_outline(w, h, r)
    v = np.stack([np.c_[P - N * d, np.full(len(P), z)] * U for d, z in profile], 1)
    ob = quads(name, v, mat, sharp, True)
    ob.location = (at[0] * U, at[1] * U, 0.0)
    return ob


def rolled(top, wide, drop, p=2.2, n=30):
    # An edge from the outline to the level top: steep outside, level inside, no crease.
    t = np.linspace(0.0, 1.0, n + 1)
    return [(wide * u, top - drop * (1.0 - u) ** p) for u in t]


# ---------------------------------------------------------------------------------- the materials

def principled(name, **inputs):
    m = bpy.data.materials.new(name)
    m.use_nodes = True
    n = m.node_tree.nodes['Principled BSDF']
    for k, v in inputs.items():
        n.inputs[k.replace('_', ' ')].default_value = v
    return m


def turned(name, colour, rough, pitch, depth, aniso):
    # Cut on a lathe: grooves of uneven depth round the part's own axis, so the light fans out along
    # the radius. The tangent is the radius (Cycles spreads the highlight across it).
    m = principled(name, Base_Color=(*colour, 1.0), Metallic=1.0, Roughness=rough, Anisotropic=aniso)
    nt = m.node_tree
    b = nt.nodes['Principled BSDF']
    flat = node(nt, 'ShaderNodeVectorMath', operation='MULTIPLY')
    flat.inputs[1].default_value = (1.0, 1.0, 0.0)
    lk(nt, node(nt, 'ShaderNodeTexCoord').outputs['Object'], flat.inputs[0])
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


def glass(name, tint, ior=1.52):
    # Solid glass. The lamps shine through it onto what lies below without a search for caustics.
    m, nt = new_mat(name)
    g = node(nt, 'ShaderNodeBsdfGlass')
    g.inputs['Color'].default_value = (*tint, 1.0)
    g.inputs['Roughness'].default_value = 0.0
    g.inputs['IOR'].default_value = ior
    t = node(nt, 'ShaderNodeBsdfTransparent')
    t.inputs['Color'].default_value = (0.90, 0.92, 0.93, 1.0)
    mix = node(nt, 'ShaderNodeMixShader')
    lk(nt, node(nt, 'ShaderNodeLightPath').outputs['Is Shadow Ray'], mix.inputs[0])
    lk(nt, g.outputs[0], mix.inputs[1])
    lk(nt, t.outputs[0], mix.inputs[2])
    out = node(nt, 'ShaderNodeOutputMaterial')
    lk(nt, mix.outputs[0], out.inputs['Surface'])
    return m


def glowing(name):
    # A part that is only light: its material and the socket for how much.
    m, nt = new_mat(name)
    em = node(nt, 'ShaderNodeEmission')
    em.inputs['Color'].default_value = (1.0, 1.0, 1.0, 1.0)
    out = node(nt, 'ShaderNodeOutputMaterial')
    lk(nt, em.outputs[0], out.inputs['Surface'])
    return m, em.inputs['Strength']


BLACK = principled('black', Base_Color=(0.0, 0.0, 0.0, 1.0), Roughness=1.0, Specular_IOR_Level=0.0)
NICKEL = principled('nickel', Base_Color=(0.42, 0.44, 0.475, 1.0), Metallic=1.0, Roughness=0.15)


# ------------------------------------------------------------------------------------- the lights

# Azimuth clockwise from 3 o'clock on the screen, elevation above the panel (degrees), distance and
# size in widths of the full dash, all of it 2.2 times as far and as large as the film has it.
WIDTH, FAR = 14.4, 2.2
RIG = link(bpy.data.objects.new('rig', None))
LAMPS = {}


def lamp(name, az, el, dist, w, h, power, tint=(1.0, 1.0, 1.0), strip=False):
    a, e, d = math.radians(az), math.radians(el), dist * WIDTH * FAR
    at = Vector((math.cos(a) * math.cos(e) * d, -math.sin(a) * math.cos(e) * d, math.sin(e) * d))
    ob = area_light(name, at, (0, 0, 0), w * WIDTH * FAR, power * 10.0 * d * d, tint, h * WIDTH * FAR)
    if strip:                                # its long side level, across the line to the dash
        f = (-at).normalized()
        x = f.cross(Vector((0, 0, 1))).normalized()
        ob.rotation_euler = Matrix((x, x.cross(f), -f)).transposed().to_euler()
    ob.parent = RIG
    ob.hide_render = True
    LAMPS.setdefault(name, []).append(ob)


def shine(nt, em):
    # The surface of a flat lamp: it adds its light to what lies behind it, so no lamp hides another.
    both = node(nt, 'ShaderNodeAddShader')
    lk(nt, em.outputs[0], both.inputs[0])
    lk(nt, node(nt, 'ShaderNodeBsdfTransparent').outputs[0], both.inputs[1])
    out = node(nt, 'ShaderNodeOutputMaterial')
    lk(nt, both.outputs[0], out.inputs['Surface'])


def panel(name, at, size, strength, tint):
    # A flat lamp that hangs over the dash and never throws itself into the picture.
    bpy.ops.mesh.primitive_plane_add(size=1, location=[v * U for v in at])
    ob = bpy.context.object
    ob.scale = (size[0] * U, size[1] * U, 1.0)
    m, nt = new_mat(name)
    em = node(nt, 'ShaderNodeEmission')
    em.inputs['Color'].default_value = (*tint, 1.0)
    shine(nt, em)
    ob.data.materials.append(m)
    ob.visible_camera = False
    ob.hide_render = True
    LAMPS.setdefault(name, []).append(ob)
    lk(nt, strength(nt), em.inputs['Strength'])
    return ob


def smooth(nt, v, lo, hi):
    r = node(nt, 'ShaderNodeMapRange', interpolation_type='SMOOTHSTEP')
    r.inputs['From Min'].default_value, r.inputs['From Max'].default_value = lo, hi
    lk(nt, v, r.inputs['Value'])
    return r.outputs[0]


def ceiling(name, k, lower, upper, reach):
    # One long soft lamp straight above the dash. Level glass mirrors it as a sheen that rises from
    # `lower` and ends at `upper` (from, to, in pixels along y, 10 degrees off level). `reach` is how far
    # out its brightness leans when the light swings.
    def strength(nt):
        xyz = node(nt, 'ShaderNodeSeparateXYZ')
        lk(nt, node(nt, 'ShaderNodeNewGeometry').outputs['Position'], xyz.inputs[0])
        x = xyz.outputs['X']
        y = math_node(nt, 'ADD', xyz.outputs['Y'], math_node(nt, 'MULTIPLY', x, vb=0.18))
        band = math_node(nt, 'MULTIPLY', smooth(nt, y, lower[0] * U, lower[1] * U), smooth(nt, y, upper[1] * U, upper[0] * U))
        lean = math_node(nt, 'MULTIPLY', x, vb=0.0)
        MOVES.append(lambda s: setattr(lean.node.inputs[1], 'default_value', 0.35 * s / (reach * U)))
        tilt = math_node(nt, 'ADD', lean, vb=1.0)
        tilt = math_node(nt, 'MAXIMUM', math_node(nt, 'MINIMUM', tilt, vb=1.4), vb=0.6)
        return math_node(nt, 'MULTIPLY', math_node(nt, 'MULTIPLY', band, tilt), vb=6.0 * k)

    panel(name, (0, 0, 700), (4000, 1200), strength, (0.92, 0.96, 1.0))


def cabin(k):
    # The dark cabin behind the driver, out of focus: the ComfyUI plate over the whole dash, so that the
    # two crystals and the pane each mirror their own piece of one room.
    def strength(nt):
        part = node(nt, 'ShaderNodeVectorMath', operation='MULTIPLY_ADD')
        part.inputs[1].default_value, part.inputs[2].default_value = (0.62, 0.54, 0.0), (0.20, 0.46, 0.0)
        lk(nt, node(nt, 'ShaderNodeTexCoord').outputs['Generated'], part.inputs[0])
        tex = node(nt, 'ShaderNodeTexImage')
        tex.image = bpy.data.images.load(ARGS['cabin'])
        lk(nt, part.outputs[0], tex.inputs['Vector'])
        em = next(n for n in nt.nodes if n.type == 'EMISSION')
        lk(nt, tex.outputs[0], em.inputs['Color'])
        value = node(nt, 'ShaderNodeValue')
        value.outputs[0].default_value = 12.0 * k
        return value.outputs[0]

    panel('cabin', (0, 30, 900), (1760, 780), strength, (1.0, 1.0, 1.0))


world = bpy.data.worlds.new('room')
world.use_nodes = True
world.node_tree.nodes['Background'].inputs['Color'].default_value = (0.0, 0.0, 0.0, 1.0)


def studio(k):
    # Blender's own studio picture, faint, for everything between the lamps.
    w = studio_world(sc, 0.08 * k, rotation=math.radians(-135.0), visible=False)
    for turn in [n for n in w.node_tree.nodes if n.type == 'MAPPING']:
        MOVES.append(lambda s, to=turn.inputs['Rotation']: setattr(to, 'default_value', (0.0, 0.0, math.radians(-135.0 + SWING * s))))
    return w


SWING = max(abs(float(d)) for d in ARGS['swings'])


def swing(degrees):
    # Turns the light round the dash, clockwise on the screen.
    RIG.rotation_euler = (0.0, 0.0, math.radians(-float(degrees)))
    for move in MOVES:
        move(float(degrees) / SWING)


def shoot(name, parts, lamps, room, share=1.0):
    # One picture of `parts` under `lamps`, with `share` of the samples.
    for ob in [o for o in sc.objects if o.type == 'MESH']:
        ob.hide_render = True
    for group in LAMPS.values():
        for ob in group:
            ob.hide_render = True
    for ob in parts + [ob for n in lamps for ob in LAMPS[n]]:
        ob.hide_render = False
    sc.world = room
    sc.cycles.samples = max(16, int(SAMPLES * share))
    save(sc, os.path.join(OUT, name + '.png'))
"#;
