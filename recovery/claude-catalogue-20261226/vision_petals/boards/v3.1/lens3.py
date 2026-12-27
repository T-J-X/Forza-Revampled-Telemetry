# Optics evidence for VisionPetals board v3.1 (scratch, outside the repo).
# Clear sapphire dome petals (n 1.768) floating over ONE lit 1000 rpm ring scale centred on the
# flower; Cycles shows how each dome bends the same rings, so they break at every petal edge.
import bpy, bmesh, math, sys, json
argv = sys.argv[sys.argv.index('--') + 1:]
out, gear, rpm = argv[0], argv[1], float(argv[2])
R, IDLE, LIMIT = 110.0, 800.0, 8700.0
SHIFT = 0.97 * LIMIT
S = 0.01  # px -> m
def opening(r): return max(0.0, min(1.0, (r - IDLE) / (SHIFT - IDLE)))
n = 1 if gear in ('N', 'R') else int(gear)
f = 0.0 if gear == 'N' else opening(rpm)
d, p = R * f, 360.0 / n
base = 90.0 if gear == 'R' else -90.0
cs = [(d * math.cos(math.radians(base - i * p - p * f)), d * math.sin(math.radians(base - i * p - p * f))) for i in range(n)]
for o in list(bpy.data.objects): bpy.data.objects.remove(o)
sc = bpy.context.scene
sc.render.engine = 'CYCLES'
pr = bpy.context.preferences.addons['cycles'].preferences
for t in ('OPTIX', 'CUDA'):
    try:
        pr.compute_device_type = t; pr.get_devices(); break
    except Exception: pass
for dv in pr.devices: dv.use = True
sc.cycles.device = 'GPU'; sc.cycles.samples = 1536; sc.cycles.use_denoising = True
sc.cycles.max_bounces = 24; sc.cycles.transmission_bounces = 24; sc.cycles.glossy_bounces = 12
sc.cycles.caustics_refractive = False; sc.cycles.caustics_reflective = False
sc.cycles.sample_clamp_direct = 4.0; sc.cycles.sample_clamp_indirect = 1.5; sc.cycles.blur_glossy = 1.0
sc.render.resolution_x, sc.render.resolution_y = 1440, 560
sc.view_settings.view_transform = 'Standard'; sc.view_settings.look = 'None'
sc.world = bpy.data.worlds.new('w'); sc.world.use_nodes = True
sc.world.node_tree.nodes['Background'].inputs[0].default_value = (0, 0, 0, 1)
def emit(name, col, k):
    m = bpy.data.materials.new(name); m.use_nodes = True; nt = m.node_tree
    for x in list(nt.nodes): nt.nodes.remove(x)
    e = nt.nodes.new('ShaderNodeEmission'); e.inputs[0].default_value = (*col, 1); e.inputs[1].default_value = k
    o = nt.nodes.new('ShaderNodeOutputMaterial'); nt.links.new(e.outputs[0], o.inputs[0]); return m
def lin(c): return tuple(((v / 255) ** 2.2) for v in c)
# the pool of light under the flower: one disc, radial falloff, centred on the flower
bpy.ops.mesh.primitive_circle_add(vertices=128, radius=(2 * R + 24) * S, fill_type='NGON', location=(0, 0, 0))
pool = bpy.context.object
m = bpy.data.materials.new('pool'); m.use_nodes = True; nt = m.node_tree
for x in list(nt.nodes): nt.nodes.remove(x)
tc = nt.nodes.new('ShaderNodeTexCoord'); gr = nt.nodes.new('ShaderNodeTexGradient'); gr.gradient_type = 'SPHERICAL'
mp = nt.nodes.new('ShaderNodeMapping'); mp.inputs['Scale'].default_value = (1 / ((2 * R + 24) * S),) * 3
cr = nt.nodes.new('ShaderNodeValToRGB'); el = cr.color_ramp.elements
el[0].position, el[0].color = 0.0, (0, 0, 0, 1)
el[1].position, el[1].color = 1.0, (*lin((40, 96, 150)), 1)
el.new(0.55).color = (*lin((22, 58, 96)), 1)
e = nt.nodes.new('ShaderNodeEmission'); e.inputs[1].default_value = 1.0
o = nt.nodes.new('ShaderNodeOutputMaterial')
nt.links.new(tc.outputs['Object'], mp.inputs[0]); nt.links.new(mp.outputs[0], gr.inputs[0])
nt.links.new(gr.outputs[1], cr.inputs[0]); nt.links.new(cr.outputs[0], e.inputs[0]); nt.links.new(e.outputs[0], o.inputs[0])
pool.data.materials.append(m)
# ONE ring scale (every 1000 rpm), centred on the flower, a hair above the pool
ringm = emit('ring', lin((128, 196, 255)), 2.2)
for k in range(1, 9):
    if k * 1000 <= IDLE: continue
    rr = R * (1 + opening(k * 1000)) * S
    bpy.ops.mesh.primitive_torus_add(major_radius=rr, minor_radius=1.0 * S, major_segments=256, minor_segments=8, location=(0, 0, 0.002))
    bpy.context.object.data.materials.append(ringm)
# the black core (gear lens seat)
bpy.ops.mesh.primitive_cylinder_add(vertices=128, radius=70 * S, depth=0.004, location=(0, 0, 0.004))
bpy.context.object.data.materials.append(emit('core', (0, 0, 0), 0))
# sapphire dome petals: plano-convex caps, each floating at its own height (stacked pieces)
gl = bpy.data.materials.new('sapphire'); gl.use_nodes = True; nt = gl.node_tree
for x in list(nt.nodes): nt.nodes.remove(x)
g = nt.nodes.new('ShaderNodeBsdfGlass'); g.inputs['IOR'].default_value = 1.768; g.inputs['Roughness'].default_value = 0.0
g.inputs['Color'].default_value = (0.97, 0.98, 1.0, 1)
o = nt.nodes.new('ShaderNodeOutputMaterial'); nt.links.new(g.outputs[0], o.inputs[0])
h = 0.16 * R * S; a = R * S; rho = (a * a + h * h) / (2 * h); edge = 0.05 * R * S
# lathe profile: flat base, a short straight edge (so each dome reads as an object), then the
# spherical cap; smooth everywhere but the base/edge creases
prof = [(0.0, 0.0), (a, 0.0), (a, edge)]
N_CAP = 96
th0 = math.asin(a / rho)
for j in range(1, N_CAP + 1):
    th = th0 * (1 - j / N_CAP)
    prof.append((rho * math.sin(th), edge + rho * math.cos(th) - (rho - h)))
for i, (x, y) in enumerate(cs):
    bm = bmesh.new()
    vs = [bm.verts.new((r, 0.0, z)) for (r, z) in prof]
    es = [bm.edges.new((vs[k], vs[k + 1])) for k in range(len(vs) - 1)]
    bmesh.ops.spin(bm, geom=vs + es, cent=(0, 0, 0), axis=(0, 0, 1), angle=math.tau, steps=256, use_merge=True)
    bmesh.ops.remove_doubles(bm, verts=bm.verts, dist=1e-7)
    bmesh.ops.recalc_face_normals(bm, faces=bm.faces)
    me = bpy.data.meshes.new(f'petal{i}'); bm.to_mesh(me); bm.free()
    for poly in me.polygons: poly.use_smooth = True
    me.set_sharp_from_angle(angle=math.radians(40))
    ob = bpy.data.objects.new(f'petal{i}', me); sc.collection.objects.link(ob)
    ob.location = (x * S, -y * S, 0.06 + i * (h + edge + 0.006)); ob.data.materials.append(gl)
# one studio: key softbox upper-left, a faint far strip lower-right (optics.md §7 placement)
bpy.ops.object.light_add(type='AREA', location=(-6, 4, 5)); k = bpy.context.object
k.data.shape = 'RECTANGLE'; k.data.size, k.data.size_y = 5, 0.5; k.data.energy = 1500; k.data.color = (1.0, 0.95, 0.88)
k.rotation_euler = (math.radians(-35), math.radians(-45), math.radians(-35))
bpy.ops.object.light_add(type='AREA', location=(6, -4, 4)); fl = bpy.context.object
fl.data.size, fl.data.size_y = 5, 0.4; fl.data.energy = 350; fl.data.color = (0.75, 0.85, 1.0)
fl.rotation_euler = (math.radians(40), math.radians(45), math.radians(35))
for l in (k, fl): l.visible_camera = False
for l in (k, fl): l.data.spread = math.radians(60)
# the studio's horizon ring (optics.md 7): a band 0..9 deg above the horizon, nothing above it,
# so each dome's edge (grazing view) picks up a thin rim and its face stays clear
wn = sc.world.node_tree; bg = wn.nodes['Background']
tcw = wn.nodes.new('ShaderNodeTexCoord'); sep = wn.nodes.new('ShaderNodeSeparateXYZ')
rmp = wn.nodes.new('ShaderNodeValToRGB'); e2 = rmp.color_ramp.elements
e2[0].position, e2[0].color = 0.0, (1.6, 1.65, 1.75, 1)
e2[1].position, e2[1].color = 0.16, (0.0, 0.0, 0.0, 1)
wn.links.new(tcw.outputs['Generated'], sep.inputs[0]); wn.links.new(sep.outputs['Z'], rmp.inputs[0])
lpn = wn.nodes.new('ShaderNodeLightPath'); mx = wn.nodes.new('ShaderNodeMix'); mx.data_type = 'RGBA'
wn.links.new(lpn.outputs['Is Camera Ray'], mx.inputs['Factor'])
wn.links.new(rmp.outputs[0], mx.inputs[6]); mx.inputs[7].default_value = (0, 0, 0, 1)
# below the horizon (the room under the dash) is black, so clamp the ring to z >= 0
mth = wn.nodes.new('ShaderNodeMath'); mth.operation = 'GREATER_THAN'; mth.inputs[1].default_value = -0.001
wn.links.new(sep.outputs['Z'], mth.inputs[0])
mx2 = wn.nodes.new('ShaderNodeMix'); mx2.data_type = 'RGBA'
wn.links.new(mth.outputs[0], mx2.inputs['Factor']); mx2.inputs[6].default_value = (0, 0, 0, 1)
wn.links.new(mx.outputs[2], mx2.inputs[7])
wn.links.new(mx2.outputs[2], bg.inputs[0]); bg.inputs[1].default_value = 1.0
bpy.ops.object.camera_add(location=(0, 0, 50)); cam = bpy.context.object
cam.data.type = 'ORTHO'; cam.data.ortho_scale = 14.4; sc.camera = cam
cam.location = (0, -(280 - 270) * S, 50)
sc.render.filepath = out; bpy.ops.render.render(write_still=True)
print('LENS OK', out, json.dumps(cs))
