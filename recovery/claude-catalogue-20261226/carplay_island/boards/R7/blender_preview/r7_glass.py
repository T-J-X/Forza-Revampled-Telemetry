# CarplayIsland R7 Blender preview: the board's light layer as an emitter, the island, card and
# dial lenses as real sapphire glass over it, lit by the dash's own baked studio (six cube faces).
# Run: blender -b --factory-startup --python r7_glass.py -- <dir> <samples> <scale> <state> [<state> ...]
import bpy, sys, os, math
import numpy as np

argv = sys.argv[sys.argv.index('--') + 1:]
D = argv[0]
SAMPLES = int(argv[1])
SCALE = float(argv[2])          # 1.0 = 2880 x 1120 (2x the board)
STATES = argv[3:]
MASTERS = r'D:\FH6\dashes\carplay_island\masters'
ENV = os.path.join(D, 'studio_equirect.exr')
IOR = 1.768                     # synthetic sapphire, n_d (family rule)
FACES = [('px', (1, 0, 0), (0, 1, 0)), ('nx', (-1, 0, 0), (0, 1, 0)),
         ('py', (0, 1, 0), (0, 0, -1)), ('ny', (0, -1, 0), (0, 0, 1)),
         ('pz', (0, 0, 1), (0, 1, 0)), ('nz', (0, 0, -1), (0, 1, 0))]
FOV = 94.0

def build_equirect(W=2048, H=1024):
    u = (np.arange(W) + 0.5) / W
    v = (np.arange(H) + 0.5) / H              # row 0 = bottom (Blender pixel order)
    uu, vv = np.meshgrid(u, v)
    lon = (0.5 - uu) * 2 * math.pi
    lat = (vv - 0.5) * math.pi
    d = np.stack([np.cos(lat) * np.cos(lon), np.cos(lat) * np.sin(lon), np.sin(lat)], -1)
    fs = [np.array(f, np.float64) for _, f, _ in FACES]
    best = np.argmax(np.stack([d @ f for f in fs], -1), -1)
    out = np.zeros((H, W, 4), np.float32)
    out[..., 3] = 1.0
    t = math.tan(math.radians(FOV / 2))
    for k, (name, f, up) in enumerate(FACES):
        m = best == k
        if not m.any():
            continue
        f = np.array(f, np.float64); up = np.array(up, np.float64); r = np.cross(f, up)
        img = bpy.data.images.load(os.path.join(MASTERS, f'studio_{name}.exr'))
        w, h = img.size
        px = np.empty(w * h * 4, np.float32)
        img.pixels.foreach_get(px)
        px = px.reshape(h, w, 4)
        dm = d[m]
        dot = dm @ f
        x = (dm @ r) / dot / t
        y = (dm @ up) / dot / t
        col = np.clip(((x + 1) * 0.5 * w).astype(np.int64), 0, w - 1)
        row = np.clip(((y + 1) * 0.5 * h).astype(np.int64), 0, h - 1)
        out[m, :3] = px[row, col, :3]
        bpy.data.images.remove(img)
        del px
    im = bpy.data.images.new('equirect', W, H, alpha=True, float_buffer=True)
    im.pixels.foreach_set(out.ravel())
    im.filepath_raw = ENV
    im.file_format = 'OPEN_EXR'
    im.save()
    print('EQUIRECT', W, H, float(out[..., :3].max()))

def setup_gpu(sc):
    sc.render.engine = 'CYCLES'
    prefs = bpy.context.preferences.addons['cycles'].preferences
    for kind in ('OPTIX', 'CUDA'):
        try:
            prefs.compute_device_type = kind
            prefs.get_devices()
            devs = [x for x in prefs.devices if x.type == kind]
            if devs:
                for x in prefs.devices:
                    x.use = x.type == kind
                break
        except Exception:
            continue
    sc.cycles.device = 'GPU'
    sc.cycles.samples = SAMPLES
    sc.cycles.use_denoising = True
    sc.cycles.seed = 18_501
    sc.cycles.max_bounces = 24
    sc.cycles.transmission_bounces = 24
    sc.cycles.glossy_bounces = 12
    sc.cycles.transparent_max_bounces = 8
    sc.cycles.caustics_reflective = True
    sc.cycles.caustics_refractive = True
    sc.view_settings.view_transform = 'Standard'
    sc.view_settings.look = 'None'

def glass_material():
    m = bpy.data.materials.new('sapphire')
    m.use_nodes = True
    nt = m.node_tree
    nt.nodes.clear()
    o = nt.nodes.new('ShaderNodeOutputMaterial')
    g = nt.nodes.new('ShaderNodeBsdfGlass')
    g.inputs['IOR'].default_value = IOR
    g.inputs['Roughness'].default_value = 0.0
    g.inputs['Color'].default_value = (1, 1, 1, 1)
    nt.links.new(g.outputs[0], o.inputs['Surface'])
    return m

def render_state(name):
    bpy.ops.wm.read_factory_settings(use_empty=True)
    sc = bpy.context.scene
    setup_gpu(sc)
    W, H = int(2880 * SCALE), int(1120 * SCALE)
    sc.render.resolution_x, sc.render.resolution_y = W, H
    sc.render.resolution_percentage = 100
    # World: the dash's studio.
    world = bpy.data.worlds.new('studio'); sc.world = world
    world.use_nodes = True
    wn = world.node_tree; wn.nodes.clear()
    wo = wn.nodes.new('ShaderNodeOutputWorld'); bg = wn.nodes.new('ShaderNodeBackground')
    env = wn.nodes.new('ShaderNodeTexEnvironment'); env.image = bpy.data.images.load(ENV)
    wn.links.new(env.outputs[0], bg.inputs[0]); wn.links.new(bg.outputs[0], wo.inputs[0])
    bg.inputs['Strength'].default_value = float(os.environ.get('R7_ENV_GAIN', '1.0'))
    # Glass shapes from the board (1 board px = 1 mm).
    before = set(bpy.data.objects)
    bpy.ops.import_curve.svg(filepath=os.path.join(D, f'{name}_glass.svg'))
    objs = [o for o in bpy.data.objects if o not in before and o.type == 'CURVE']
    bpy.context.view_layer.update()
    def bbox(o):
        cs = [o.matrix_world @ __import__('mathutils').Vector(c) for c in o.bound_box]
        return min(c.x for c in cs), max(c.x for c in cs), min(c.y for c in cs), max(c.y for c in cs)
    # The reference rect is the biggest one: it maps board px to metres.
    ref = max(objs, key=lambda o: (bbox(o)[1] - bbox(o)[0]))
    x0, x1, y0, y1 = bbox(ref)
    s = 1.440 / (x1 - x0)
    cx, cy = (x0 + x1) / 2, (y0 + y1) / 2
    objs = [o for o in objs if o != ref]
    bpy.data.objects.remove(ref)
    mat = glass_material()
    for o in objs:
        o.location = ((o.location.x - cx) * s, (o.location.y - cy) * s, 0.0)
        o.scale = (o.scale.x * s, o.scale.y * s, o.scale.z * s)
    bpy.context.view_layer.update()
    for o in objs:
        bx0, bx1, by0, by1 = bbox(o)
        short = min(bx1 - bx0, by1 - by0)      # metres
        cu = o.data
        cu.dimensions = '2D'
        cu.fill_mode = 'BOTH'
        if short < 0.06:                       # island capsule (40 px tall)
            thick, edge = 0.012, 0.0055
        elif abs((bx1 - bx0) - (by1 - by0)) < 0.002:   # dial lens (round)
            thick, edge = 0.010, 0.0045
        else:                                  # centre card / fused union
            thick, edge = 0.014, 0.0060
        # Curve units are pre-scale: divide by the object's scale.
        k = 1.0 / o.scale.x
        cu.extrude = (thick / 2 - edge) * k
        cu.bevel_depth = edge * k
        cu.bevel_resolution = 8
        cu.offset = -edge * k
        cu.resolution_u = 48
        o.location.z = 0.0015 + thick / 2
        o.data.materials.clear(); o.data.materials.append(mat)
    for o in objs:
        bpy.context.view_layer.objects.active = o
        for x in bpy.context.view_layer.objects: x.select_set(x == o)
        bpy.ops.object.convert(target='MESH')
        bpy.ops.object.shade_smooth_by_angle(angle=math.radians(30))
    # The board's light layer as the emitter under the glass.
    bpy.ops.mesh.primitive_plane_add(size=1.0)
    pl = bpy.context.active_object
    pl.scale = (1.440, 0.560, 1.0)
    em = bpy.data.materials.new('light'); em.use_nodes = True
    nt = em.node_tree; nt.nodes.clear()
    o_ = nt.nodes.new('ShaderNodeOutputMaterial'); e_ = nt.nodes.new('ShaderNodeEmission')
    tx = nt.nodes.new('ShaderNodeTexImage')
    tx.image = bpy.data.images.load(os.path.join(D, f'{name}_light.png'))
    tx.interpolation = 'Cubic'
    nt.links.new(tx.outputs['Color'], e_.inputs['Color']); e_.inputs['Strength'].default_value = 1.0
    nt.links.new(e_.outputs[0], o_.inputs['Surface'])
    pl.data.materials.append(em)
    # Orthographic camera on the view axis (the kit's viewer), framing the board exactly.
    cam = bpy.data.cameras.new('cam'); cam.type = 'ORTHO'; cam.ortho_scale = 1.440
    cam.clip_start = 0.01; cam.clip_end = 10.0
    co = bpy.data.objects.new('cam', cam); co.location = (0, 0, 2.0)
    sc.collection.objects.link(co); sc.camera = co
    sc.render.image_settings.file_format = 'PNG'
    sc.render.image_settings.color_mode = 'RGB'
    sc.render.filepath = os.path.join(D, f'{name}_blender.png')
    bpy.ops.render.render(write_still=True)
    print('RENDERED', name, W, H, len(objs), 'glass pieces')

if not os.path.isfile(ENV):
    build_equirect()
for st in STATES:
    render_state(st)
print('DONE-R7')
