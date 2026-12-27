//! CarplayIsland's plan-view car (Blender, Cycles): a generic grand tourer, no maker's shape and no
//! badge. The body is a height field sculpted from smooth curves, so its reflections run clean;
//! the shut lines are real grooves.
//!
//! Passes: `car_<key>.png` under the studio, one per light key, with the tail lamps at their rest
//! level, and `car_brake.png`, the tail lamps alone at braking level with the light they throw.
//!
//! A weak light from all round (the world at 0.1) keeps every panel just above black in all three
//! keys, as a real car's paint is; the caps and the shape come from the key and the two strips.
//! The room is dark for the brake lamps, so that their picture holds red light alone.
//!
//! The roof and the bonnet have a key each. Both rise from the dark side to the light one, and the
//! bonnet's also towards the windscreen: a panel that mirrors an even light comes out as one grey
//! card, and only a light that changes over the whole panel can be bright. Their shapes were
//! fitted to the mirror directions of this body. The bonnet's hangs a metre lower: at the height
//! of the other, the front edge of the roof would mirror it as a patch.

/// The scene. s is metres from the nose, x metres from the centre line, z up.
pub const SCRIPT: &str = r#"
import numpy as np

L = 4.62                                     # overall length
VIEW = [float(v) for v in ARGS['view']]      # the picture's width and height in metres


def curve(points):
    # A monotone cubic through control points (Fritsch-Carlson): no overshoot between them.
    p = np.array(points, float)
    xs, ys = p[:, 0], p[:, 1]
    h = np.diff(xs)
    d = np.diff(ys) / h
    m = np.zeros_like(ys)
    safe = np.where(d == 0, 1.0, d)
    m[1:-1] = np.where(d[:-1] * d[1:] > 0, 2.0 / (1.0 / safe[:-1] + 1.0 / safe[1:]), 0.0)
    m[0], m[-1] = d[0], d[-1]

    def f(v):
        v = np.clip(v, xs[0], xs[-1])
        i = np.clip(np.searchsorted(xs, v, 'right') - 1, 0, len(h) - 1)
        t = (v - xs[i]) / h[i]
        return (ys[i] * (1 + 2 * t) * (1 - t) ** 2 + m[i] * h[i] * t * (1 - t) ** 2
                + ys[i + 1] * t * t * (3 - 2 * t) + m[i + 1] * h[i] * t * t * (t - 1))
    return f


def ss(a, b, v):
    t = np.clip((v - a) / (b - a), 0, 1)
    return t * t * (3 - 2 * t)


def gauss(v, c, w):
    return np.exp(-((v - c) / w) ** 2)


# Half width, bonnet and boot height, sill height, roof height, greenhouse half width at the belt
# and at the roof rail, each along the car.
W = curve([(0, .02), (.012, .30), (.04, .50), (.09, .66), (.17, .775), (.30, .865), (.48, .925), (.70, .955),
           (.95, .965), (1.25, .950), (1.6, .922), (2.1, .905), (2.6, .910), (3.0, .940), (3.35, .978),
           (3.62, .985), (3.92, .965), (4.2, .915), (4.38, .855), (4.49, .785), (4.56, .69), (4.60, .52),
           (4.614, .34), (4.62, .02)])
HOOD = curve([(0, .50), (.10, .585), (.30, .655), (.6, .705), (1.0, .755), (1.4, .800), (1.7, .830), (2.4, .84),
              (3.2, .86), (3.8, .885), (4.15, .905), (4.36, .925), (4.46, .905), (4.56, .82), (4.62, .70)])
SILL = curve([(0, .40), (.3, .47), (1., .54), (2.3, .58), (3.6, .62), (4.3, .60), (4.62, .50)])
ROOF = curve([(1.45, .70), (1.66, .835), (1.95, 1.020), (2.22, 1.150), (2.45, 1.212), (2.72, 1.232), (3.0, 1.214),
              (3.3, 1.150), (3.65, 1.030), (4.0, .915), (4.25, .80)])
BELT_X = curve([(1.45, .66), (1.7, .700), (2.1, .735), (2.6, .735), (3.0, .690), (3.4, .605), (3.8, .505), (4.25, .42)])
RAIL_X = curve([(1.45, .60), (1.7, .610), (2.2, .575), (2.7, .540), (3.1, .485), (3.6, .400), (4.25, .33)])


def body(s, x):
    # Heights of the whole surface, of the body alone and of the greenhouse alone.
    ax = np.abs(x)
    t = np.clip(ax / W(s), 0, 1)
    z = HOOD(s) + .022 * (1 - (ax / .72) ** 2)
    # Fenders and haunches: long crests that swell over each axle.
    z += .092 * gauss(s, .98, .52) * gauss(ax, .755 + .03 * (s - .98), .150)
    z += .086 * gauss(s, 3.60, .62) * gauss(ax, .775 - .05 * (s - 3.6), .185)
    # Two bonnet creases from the lamps to the screen pillars, and a shallow spine.
    crease = .335 + .150 * ss(.35, 1.65, s)
    z += .016 * np.exp(-np.abs(ax - crease) / .050) * ss(.30, .60, s) * (1 - ss(1.60, 1.80, s))
    z += .006 * gauss(ax, 0, .16) * ss(.4, .9, s) * (1 - ss(1.3, 1.7, s))
    # The side turns down past the shoulder; the tail carries a small lip.
    side = SILL(s)
    z = side + (z - side) * np.power(np.clip(1 - t ** 9, 0, 1), .42)
    z += .020 * gauss(s, 4.40, .045) * (1 - ss(.60, .80, ax))
    belt, top, r, b = HOOD(s) - .02, ROOF(s), RAIL_X(s), BELT_X(s)
    g = np.clip((ax - r) / (b - r), 0, 1.6)
    # The glass falls away from its rail even where the roof line starts under the belt, so the
    # greenhouse grows out of the body and never stands up at the wing's edge.
    cab = top - .030 * (ax / np.maximum(r, .1)) ** 2 - np.maximum(top - belt, .10) * g ** 1.25
    cab = np.where((s > 1.45) & (s < 4.25), cab, -1)
    return np.logaddexp(z * 46.0, cab * 46.0) / 46.0, z, cab


STEP = .0025                                 # fine enough for a shut line's lip to run clean
S, X = np.meshgrid(np.arange(0, L + STEP, STEP), np.arange(-1.0, 1.0 + STEP, STEP), indexing='ij')
AX = np.abs(X)
Z, Z_BODY, Z_CAB = body(S, X)
INSIDE = AX <= W(S) + 1e-6

# What each part is made of.
PAINT, GLASS, TRIM, LAMP, TAIL, RUNNING = range(6)
part = np.full(S.shape, PAINT)
r, b = RAIL_X(S), BELT_X(S)
on_cab = Z_CAB > Z_BODY + .004
cowl, header = 1.640 + .215 * (AX / .70) ** 2, 2.225 + .085 * (AX / .56) ** 2
windscreen = (S > cowl) & (S < header) & (AX < r + .010 - .030 * ss(1.7, 2.2, S)) & (S > 1.6)
backlight = (S > 3.080 + .050 * (AX / .46) ** 2) & (S < 3.900 - .100 * (AX / .40) ** 2) & (AX < r - .020)
door_glass = ((S > 1.98) & (S < 3.46) & (AX > r + .040 + .5 * np.clip(S - 3.20, 0, 1)) & (AX < b - .004) & on_cab)
part[windscreen | backlight | door_glass] = GLASS
part[(S > cowl - .060) & (S <= cowl) & (AX < .64)] = TRIM                       # wiper cowl
lamp_x, lamp_w = .655 + .20 * (S - .30) / .55, .050 - .036 * np.clip((S - .30) / .62, 0, 1)
lamp = (S > .30) & (S < .92) & (np.abs(AX - lamp_x) < lamp_w)
part[lamp] = LAMP
part[lamp & (np.abs(AX - lamp_x - .50 * lamp_w) < .0075) & (S > .36) & (S < .84)] = RUNNING
# The tail lamps follow the car's outline at a constant distance.
sq = np.linspace(3.9, L, 1500)
s_out = np.interp(AX, W(sq)[::-1], sq[::-1])
edge = (s_out - S) / np.sqrt(1 + (np.gradient(s_out, axis=1) / STEP) ** 2)
part[(np.abs(edge - .050) < .0125) & (AX > .135) & (S > 4.27) & (AX < .90)] = TAIL
part[(np.abs(AX - (.345 + .10 * (S - 1.0) / .4)) < .020) & (S > 1.02) & (S < 1.36)] = TRIM   # bonnet vents
part[(edge < .024) & (AX < .60) & (S > 4.4)] = TRIM                             # diffuser lip
part[W(S) - AX < .012] = TRIM                                                   # sills and splitter


def groove(d, half=.0062):
    return np.exp(-(d / half) ** 4)


def rounded(sides, radius):
    # Distance to the edge of the region where every side is below 0, with rounded corners.
    outer = np.sqrt(sum(np.maximum(d + radius, 0) ** 2 for d in sides))
    return outer + np.minimum(np.maximum.reduce(sides) + radius, 0) - radius


# Shut lines: 13 mm wide, 16 mm deep.
bonnet = rounded([AX - (.600 + .070 * ss(.42, 1.6, S)), (.330 - .150 * (1 - (AX / .60) ** 2)) - S], .150)
boot = rounded([AX - (.555 + .02 * (S - 4.0)), (4.02 + .05 * (AX / .5) ** 2) - S, S - 4.405], .060)
cuts = [groove(bonnet) * (S < 1.74), groove(boot), groove(AX - (r + .022), .0065) * (S > 2.24) * (S < 3.40) * on_cab,
        groove(np.hypot(X - .70, S - 3.42) - .060, .005)]                       # roof rail, filler flap
for start, lean in ((1.90, .10), (3.02, -.06)):                                 # doors
    cuts.append(groove(S - (start + lean * (AX - .8))) * (AX > b + .012))
cut = np.maximum.reduce(cuts)
part[(cut > .5) & (part == PAINT)] = TRIM
Z = Z - .016 * cut + .004 * (part == GLASS)                                     # glass stands a little proud

sc = reset()
gpu_cycles(sc, samples=int(ARGS['samples']), denoise=True, bounces=6)
index = -np.ones(S.shape, int)
index[INSIDE] = np.arange(INSIDE.sum())
verts = np.stack([X[INSIDE], L / 2 - S[INSIDE], Z[INSIDE]], 1)
quad = INSIDE[:-1, :-1] & INSIDE[1:, :-1] & INSIDE[1:, 1:] & INSIDE[:-1, 1:]
faces = np.stack([index[:-1, :-1][quad], index[1:, :-1][quad], index[1:, 1:][quad], index[:-1, 1:][quad]], 1)
me = bpy.data.meshes.new('car')
me.vertices.add(len(verts))
me.vertices.foreach_set('co', verts.astype(np.float32).ravel())
me.loops.add(faces.size)
me.loops.foreach_set('vertex_index', faces.astype(np.int32).ravel())
me.polygons.add(len(faces))
me.polygons.foreach_set('loop_start', np.arange(0, faces.size, 4, dtype=np.int32))
me.polygons.foreach_set('material_index', part[:-1, :-1][quad].astype(np.int32))
me.polygons.foreach_set('use_smooth', np.ones(len(faces), bool))
me.update(calc_edges=True)
me.validate()
link(bpy.data.objects.new('car', me))


def principled(name, **inputs):
    m = bpy.data.materials.new(name)
    m.use_nodes = True
    n = m.node_tree.nodes['Principled BSDF']
    for k, v in inputs.items():
        n.inputs[k.replace('_', ' ')].default_value = v
    return m


def lit(name, colour, power):
    m, nt = new_mat(name)
    em = node(nt, 'ShaderNodeEmission')
    em.inputs['Color'].default_value = (*colour, 1.0)
    em.inputs['Strength'].default_value = power
    out = node(nt, 'ShaderNodeOutputMaterial')
    lk(nt, em.outputs[0], out.inputs['Surface'])
    return m, em


# Liquid metal paint under a clear coat, with a fine orange peel.
paint = principled('paint', Base_Color=(.70, .73, .78, 1.0), Metallic=1.0, Roughness=.16, Coat_Weight=1.0,
                   Coat_Roughness=.035)
nt = paint.node_tree
peel, bump = node(nt, 'ShaderNodeTexNoise'), node(nt, 'ShaderNodeBump')
peel.inputs['Scale'].default_value = 900
bump.inputs['Strength'].default_value = .035
bump.inputs['Distance'].default_value = .002
lk(nt, peel.outputs[0], bump.inputs['Height'])
lk(nt, bump.outputs[0], nt.nodes['Principled BSDF'].inputs['Normal'])
trim = principled('trim', Base_Color=(.006, .006, .007, 1.0), Roughness=.45)
tail, tail_light = lit('tail', (1.0, .035, .03), .55)
running, running_light = lit('running', (.86, .93, 1.0), .42)
for m in (paint, principled('glass', Base_Color=(.004, .005, .007, 1.0), Roughness=.02, IOR=1.52), trim,
          principled('lamp', Base_Color=(.012, .014, .017, 1.0), Roughness=.03, IOR=1.55), tail, running):
    me.materials.append(m)
for side in (-1, 1):                                                            # door mirrors
    bpy.ops.mesh.primitive_uv_sphere_add(segments=48, ring_count=24, radius=1, location=(side * 1.005, L / 2 - 1.96, .92))
    ob = bpy.context.object
    ob.scale, ob.rotation_euler = (.105, .058, .055), (0, 0, -.28 * side)
    ob.data.materials.append(paint)
    bpy.ops.object.shade_smooth()
    bpy.ops.mesh.primitive_cube_add(size=1, location=(side * .885, L / 2 - 1.955, .875))
    ob = bpy.context.object
    ob.scale = (.12, .030, .018)
    ob.data.materials.append(trim)


def dome(nt, socket, power):
    # Bright in the middle of 0 to 1 and gone at both ends.
    c = math_node(nt, 'MULTIPLY_ADD', socket, vb=2.0)
    c.node.inputs[2].default_value = -1.0
    d = math_node(nt, 'POWER', math_node(nt, 'SUBTRACT', b=math_node(nt, 'MULTIPLY', c, c), va=1.0), vb=power)
    d.node.use_clamp = True
    return d


def ramp(nt, socket, rise, end):
    # Rises from 0 by the power `rise`, and is gone at 1: the higher `end`, the later it falls.
    last = math_node(nt, 'SUBTRACT', b=math_node(nt, 'POWER', socket, vb=end), va=1.0)
    return math_node(nt, 'MULTIPLY', math_node(nt, 'POWER', socket, vb=rise), last)


def soft_box(name, loc, size, glow, rot=(0.0, 0.0, 0.0), colour=(1.0, 1.0, 1.0)):
    # A light the camera cannot see. `glow` is its brightness: a power, for one that is bright in
    # the middle and gone at its edges, or a function of its two sides, each from 0 to 1. It lets
    # through what shines behind it, so that lights which cross add up.
    bpy.ops.mesh.primitive_plane_add(size=1, location=loc, rotation=rot)
    ob = bpy.context.object
    ob.scale = (size[0], size[1], 1.0)
    m, nt = new_mat(name)
    tc = node(nt, 'ShaderNodeTexCoord')
    uv = node(nt, 'ShaderNodeSeparateXYZ')
    lk(nt, tc.outputs['Generated'], uv.inputs[0])
    x, y = uv.outputs['X'], uv.outputs['Y']
    if callable(glow):
        light = glow(nt, x, y)
    else:
        light = math_node(nt, 'MULTIPLY', math_node(nt, 'MULTIPLY', dome(nt, x, 2.6), dome(nt, y, 2.2)), vb=glow)
    em = node(nt, 'ShaderNodeEmission')
    em.inputs['Color'].default_value = (*colour, 1.0)
    lk(nt, light, em.inputs['Strength'])
    both = node(nt, 'ShaderNodeAddShader')
    lk(nt, em.outputs[0], both.inputs[0])
    lk(nt, node(nt, 'ShaderNodeBsdfTransparent').outputs[0], both.inputs[1])
    out = node(nt, 'ShaderNodeOutputMaterial')
    lk(nt, both.outputs[0], out.inputs['Surface'])
    ob.data.materials.append(m)
    ob.visible_camera = False
    ob.visible_shadow = False
    return ob


COOL = (.86, .93, 1.0)
# The two keys model the body from the dark side to the light one. Two long, thin strips over the
# car's flanks draw the crests as crisp lines, which run over the body in a corner. Each light: its
# place, and its share of the swing. A sheet is turned over to shine down, so its second side runs
# from the nose to the tail.


def roof_key(nt, x, y):
    return math_node(nt, 'MULTIPLY', math_node(nt, 'MULTIPLY', ramp(nt, x, 2.26, 16.0), dome(nt, y, 1.14)), vb=2.95)


def bonnet_key(nt, x, y):
    return math_node(nt, 'MULTIPLY', math_node(nt, 'MULTIPLY', ramp(nt, x, 8.31, 8.0), ramp(nt, y, 2.58, 12.0)), vb=4.7)


MOVING = [(soft_box('roof_key', (.446, -.16, 3.0), (2.69, 3.99), roof_key, (math.pi, 0, 0)), .446, .60),
          (soft_box('bonnet_key', (-.532, 1.758, 2.0), (1.823, 1.423), bonnet_key, (math.pi, 0, 0)), -.532, .60),
          (soft_box('strip_right', (1.30, .10, 2.9), (.28, 8.2), 9.5, (math.pi, 0, 0)), 1.30, 1.0),
          (soft_box('strip_left', (-1.30, .10, 2.9), (.28, 8.2), 6.0, (math.pi, 0, 0), COOL), -1.30, 1.0)]
studio = [ob for ob, _, _ in MOVING] + [
          soft_box('left', (-3.3, 0, 2.1), (1.2, 9.0), 1.5, (0, math.radians(-122), 0), COOL),
          soft_box('right', (3.3, 0, 2.1), (1.2, 9.0), 3.0, (0, math.radians(122), 0), COOL),
          soft_box('nose', (0, 4.6, 2.4), (4.4, 2.2), 1.3, (math.radians(118), 0, 0)),
          soft_box('rear', (0, -4.6, 2.4), (4.4, 2.2), 1.1, (math.radians(-118), 0, 0))]
world = bpy.data.worlds.new('room')
world.use_nodes = True
sc.world = world
world.node_tree.nodes['Background'].inputs['Strength'].default_value = 0.1

resolution(sc, ARGS['size'][0], ARGS['size'][1])
cam = ortho_cam(sc, VIEW[0], z=9.0, clip_end=30.0)
# Two stops under, so that the strips keep their shape in the picture; the tone curve lifts it.
view(sc, 'Standard', exposure=-2.0)
for i, shift in enumerate(ARGS['swings']):
    for ob, x, share in MOVING:
        ob.location.x = x + share * float(shift)
    save(sc, os.path.join(OUT, 'car_%d.png' % i))
for ob in studio:
    ob.hide_render = True
# Five times their light at rest. Brighter, the red would clip to pink.
tail_light.inputs['Strength'].default_value = 1.0
world.node_tree.nodes['Background'].inputs['Strength'].default_value = 0.0
running_light.inputs['Strength'].default_value = 0.0
view(sc, 'Standard', exposure=0.0)
save(sc, os.path.join(OUT, 'car_brake.png'))
done()
"#;
