//! The Blender scene of the massif plate: the grown land under the curtain's own light.
//!
//! The curtain is the only lamp. Twenty-four panels hang where the dash draws the arc and shine
//! down on snow, rock and black lake ice. They are coded in three light groups, so one render
//! holds them all: red for the outer third of the arc on both sides, green for the middle third,
//! blue for the inner third over the gear. Every surface is grey, so the three never mix, and the
//! dash lights the land live by adding each group in the curtain's colour of that moment. A second
//! render holds the night sky's own faint light, which is what fills the shadows.
//!
//! One Blender unit is one local 4K px. `x` runs across the dash, `y` away from the driver and `z`
//! up from the ice.

/// The bpy body. `ARGS`: `land` (raw little-endian `f32`: all heights, then all snow), `nx`, `ny`,
/// `step`, `width` (the render's width in px) and `samples`. Writes `massif_lit.exr` and
/// `massif_sky.exr`.
pub const BODY: &str = r#"
import numpy as np
sc = reset()
nx, ny, step = int(ARGS['nx']), int(ARGS['ny']), float(ARGS['step'])
FRAME_W, FRAME_H, TOP = 1440.0, 260.0, 1836.0      # the plate's frame in 4K px
ICE_ROW = 2008.0                                   # the 4K row of the ice at the near shore's foot
APEX, RADIUS, HALF_SPAN = 1712.0, 2162.5, 650.0    # the dash's arc

# --- the land ---------------------------------------------------------------------------------
raw = np.fromfile(ARGS['land'], dtype='<f4').reshape(2, ny, nx)
x = (np.arange(nx) + 0.5) * step - nx * step * 0.5
y = (np.arange(ny) + 0.5) * step
cols = np.abs(x) <= FRAME_W * 0.5 + 45.0
rows = (y >= 36.0) & (y <= 604.0)
hs, snow = (raw[k][rows][:, cols] for k in (0, 1))
x, y = x[cols], y[rows]
gx, gy = np.meshgrid(x, y)
co = np.stack([gx, gy, hs], -1).reshape(-1, 3).astype(np.float32)
i = np.arange(hs.size, dtype=np.int32).reshape(hs.shape)
q = np.stack([i[:-1, :-1], i[:-1, 1:], i[1:, 1:], i[1:, :-1]], -1).reshape(-1, 4)
q = q[(hs.reshape(-1)[q] > 0.0).any(1)]            # nothing under the ice
me = bpy.data.meshes.new('land')
me.vertices.add(len(co))
me.vertices.foreach_set('co', co.ravel())
me.loops.add(q.size)
me.loops.foreach_set('vertex_index', q.ravel())
me.polygons.add(len(q))
me.polygons.foreach_set('loop_start', np.arange(0, q.size, 4, dtype=np.int32))
me.polygons.foreach_set('use_smooth', np.ones(len(q), dtype=bool))
at = me.attributes.new('snow', 'FLOAT', 'POINT')
at.data.foreach_set('value', snow.ravel())
me.update(calc_edges=True)
link(bpy.data.objects.new('land', me))
log('land', len(co), 'points')

def noise(nt, co_, scale, detail, rough=0.55):
    n = node(nt, 'ShaderNodeTexNoise')
    n.inputs['Scale'].default_value = scale
    n.inputs['Detail'].default_value = detail
    n.inputs['Roughness'].default_value = rough
    lk(nt, co_, n.inputs['Vector'])
    return n.outputs['Fac']

def remap(nt, src, lo, hi, a, b):
    r = node(nt, 'ShaderNodeMapRange', clamp=True)
    lk(nt, src, r.inputs['Value'])
    for k, v in (('From Min', lo), ('From Max', hi), ('To Min', a), ('To Max', b)):
        r.inputs[k].default_value = v
    return r.outputs['Result']

def stretched(nt, scale):
    geo = node(nt, 'ShaderNodeNewGeometry')
    m = node(nt, 'ShaderNodeMapping')
    lk(nt, geo.outputs['Position'], m.inputs['Vector'])
    m.inputs['Scale'].default_value = scale
    return m.outputs['Vector']

def bump(nt, height, strength, distance):
    b = node(nt, 'ShaderNodeBump')
    b.inputs['Strength'].default_value = strength
    b.inputs['Distance'].default_value = distance
    lk(nt, height, b.inputs['Height'])
    return b.outputs['Normal']

def surface(nt, albedo, rough, spec, normal):
    p = node(nt, 'ShaderNodeBsdfPrincipled')
    lk(nt, albedo, p.inputs['Base Color'])
    p.inputs['Roughness'].default_value = rough
    p.inputs['Specular IOR Level'].default_value = spec
    lk(nt, normal, p.inputs['Normal'])
    return p.outputs[0]

m, nt = new_mat('snow_and_rock')
here = stretched(nt, (1.0, 1.0, 1.0))
# Rock: dark basalt, streaked down the fall line, broken to a couple of px.
streak = noise(nt, stretched(nt, (1.0, 0.6, 0.28)), 0.35, 8, 0.62)
tone = math_node(nt, 'MULTIPLY', remap(nt, streak, 0.30, 0.72, 0.022, 0.120), remap(nt, noise(nt, here, 0.09, 5), 0.3, 0.7, 0.7, 1.35))
rock = surface(nt, tone, 0.62, 0.45, bump(nt, streak, 0.85, 1.6))
# Snow: old and wind-packed, bright but not white, with a broad sheen and low ripples.
ripple = noise(nt, stretched(nt, (0.35, 1.0, 1.6)), 0.22, 6, 0.5)
pack = surface(nt, remap(nt, noise(nt, here, 0.03, 3), 0.3, 0.7, 0.70, 0.86), 0.48, 0.35, bump(nt, ripple, 0.40, 0.9))
# Where the snow is thin the rock comes through in grains, not along a line.
fac = node(nt, 'ShaderNodeAttribute', attribute_name='snow').outputs['Fac']
cover = math_node(nt, 'ADD', fac, remap(nt, noise(nt, here, 0.55, 6, 0.7), 0.25, 0.75, -0.34, 0.34))
mix = node(nt, 'ShaderNodeMixShader')
lk(nt, remap(nt, cover, 0.40, 0.62, 0.0, 1.0), mix.inputs['Fac'])
lk(nt, rock, mix.inputs[1])
lk(nt, pack, mix.inputs[2])
lk(nt, mix.outputs[0], node(nt, 'ShaderNodeOutputMaterial').inputs['Surface'])
me.materials.append(m)

# --- the lake: black ice, polished by the wind in streaks ----------------------------------------
ice = bpy.data.meshes.new('ice')
ice.from_pydata([(-900, -400, 0.02), (900, -400, 0.02), (900, 700, 0.02), (-900, 700, 0.02)], [], [(0, 1, 2, 3)])
link(bpy.data.objects.new('ice', ice))
m, nt = new_mat('black_ice')
wind = noise(nt, stretched(nt, (0.012, 0.09, 1.0)), 1.0, 6, 0.6)
p = node(nt, 'ShaderNodeBsdfPrincipled')
lk(nt, remap(nt, wind, 0.52, 0.78, 0.003, 0.030), p.inputs['Base Color'])
lk(nt, remap(nt, wind, 0.45, 0.75, 0.10, 0.42), p.inputs['Roughness'])
p.inputs['IOR'].default_value = 1.31
lk(nt, p.outputs[0], node(nt, 'ShaderNodeOutputMaterial').inputs['Surface'])
ice.materials.append(m)

# --- the curtain as the lamp, in its three groups ------------------------------------------------
PANELS, BLEND = 24, 0.07
def share(e, lo, hi):
    return max(0.0, min(1.0, (e - lo) / BLEND + 0.5, (hi - e) / BLEND + 0.5))
half = math.asin(HALF_SPAN / RADIUS)
lamps = []
for k in range(PANELS):
    s = (k + 0.5) / PANELS
    e = min(s, 1.0 - s)                            # distance from the nearer end of the arc
    g = (share(e, -1.0, 0.17), share(e, 0.17, 0.335), share(e, 0.335, 1.0))
    a = -half + 2.0 * half * s
    px, pz = RADIUS * math.sin(a), ICE_ROW - (APEX + RADIUS - RADIUS * math.cos(a)) + 14.0
    d = bpy.data.lights.new('curtain', 'AREA')
    d.shape, d.size, d.size_y = 'RECTANGLE', 58.0, 60.0
    d.color = tuple(v / sum(g) for v in g)
    d.energy = 6.0e5
    ob = link(bpy.data.objects.new('curtain', d))
    ob.location = (px, 196.0, pz)
    ob.rotation_euler = (Vector((px * 1.02, 262.0, 40.0)) - ob.location).to_track_quat('-Z', 'Y').to_euler()
    ob.visible_camera = False
    lamps.append(ob)
world = bpy.data.worlds.new('night')
sc.world = world
world.use_nodes = True
wt = world.node_tree
wt.nodes.clear()

# --- the driver's eye: orthographic, 3.6 degrees down, registered to the plate's frame ------------
tilt = math.radians(3.6)
up = ICE_ROW - (TOP + FRAME_H * 0.5)
cd = bpy.data.cameras.new('cam')
cd.type, cd.ortho_scale, cd.sensor_fit, cd.clip_end = 'ORTHO', FRAME_W, 'HORIZONTAL', 6000.0
cam = link(bpy.data.objects.new('cam', cd))
cam.rotation_euler = (math.pi / 2 - tilt, 0.0, 0.0)
cam.location = (0.0, -2000.0 * math.cos(tilt) + up * math.sin(tilt), 2000.0 * math.sin(tilt) + up * math.cos(tilt))
sc.camera = cam
resolution(sc, ARGS['width'], round(ARGS['width'] * FRAME_H / FRAME_W))
log('device', gpu_cycles(sc, samples=int(ARGS['samples']), denoise=True, bounces=6))
sc.cycles.caustics_reflective = False
sc.cycles.sample_clamp_indirect = 4.0
view(sc, 'Raw')
save(sc, os.path.join(OUT, 'massif_lit.exr'), exr=True)

# --- the night sky alone: soft, from above, nothing from the horizon ------------------------------
for ob in lamps:
    ob.hide_render = True
z = node(wt, 'ShaderNodeSeparateXYZ')
lk(wt, node(wt, 'ShaderNodeTexCoord').outputs['Generated'], z.inputs[0])
bg = node(wt, 'ShaderNodeBackground')
lk(wt, remap(wt, z.outputs['Z'], -0.05, 0.9, 0.05, 1.0), bg.inputs['Color'])
lk(wt, bg.outputs[0], node(wt, 'ShaderNodeOutputWorld').inputs['Surface'])
save(sc, os.path.join(OUT, 'massif_sky.exr'), exr=True)
done()
"#;
