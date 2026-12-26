# IsochromaticLoadPath r2 board: the laser-cut polycarbonate car plate (Blender 5.3, headless).
# Board proof render (scratch, not in the repo); the master comes from the asset-forge recipe after R0.
# Run: blender -b --factory-startup -P blender_plate.py -- geom.json out_dir
import bpy, json, math, os, sys

argv = sys.argv[sys.argv.index("--") + 1:]
GEOM, OUTDIR = argv[0], argv[1]
SAMPLES = int(argv[2]) if len(argv) > 2 else 384
S = 0.001  # 1 px = 1 mm
g = json.load(open(GEOM, encoding="utf-8"))
EX0, EY0, EX1, EY1 = g["env"]
W, H = int(EX1 - EX0), int(EY1 - EY0)
CX, CY = (EX0 + EX1) / 2, (EY0 + EY1) / 2

bpy.ops.wm.read_factory_settings(use_empty=True)
sc = bpy.context.scene
sc.render.engine = "CYCLES"
prefs = bpy.context.preferences.addons["cycles"].preferences
for dt in (() if os.environ.get("PLATE_CPU") else ("OPTIX", "CUDA")):
    try:
        prefs.compute_device_type = dt
        prefs.get_devices()
        if any(d.type == dt for d in prefs.devices):
            for d in prefs.devices:
                d.use = d.type == dt
            sc.cycles.device = "GPU"
            break
    except Exception:
        pass
sc.cycles.samples = SAMPLES
sc.cycles.use_denoising = True
sc.cycles.max_bounces = 16
sc.cycles.transmission_bounces = 16
sc.cycles.glossy_bounces = 8
sc.cycles.caustics_refractive = True
sc.cycles.caustics_reflective = True
sc.render.resolution_x, sc.render.resolution_y = W, H
sc.render.resolution_percentage = 100
sc.render.film_transparent = False
sc.view_settings.view_transform = "Standard"
sc.view_settings.look = "None"
sc.render.image_settings.file_format = "PNG"
sc.render.image_settings.color_depth = "16"
sc.render.image_settings.color_mode = "RGB"

world = bpy.data.worlds.new("black")
world.use_nodes = True
world.node_tree.nodes["Background"].inputs["Color"].default_value = (0, 0, 0, 1)
world.node_tree.nodes["Background"].inputs["Strength"].default_value = 0.0
sc.world = world


def to_b(x, y):
    return ((x - CX) * S, -(y - CY) * S)


# polycarbonate: clear, n = 1.585, polished, with a faint satin on the top face from use
pc = bpy.data.materials.new("polycarbonate")
pc.use_nodes = True
nt = pc.node_tree
bsdf = nt.nodes["Principled BSDF"]
bsdf.inputs["Base Color"].default_value = (0.97, 0.985, 1.0, 1.0)
bsdf.inputs["Roughness"].default_value = 0.035
bsdf.inputs["IOR"].default_value = 1.585
bsdf.inputs["Transmission Weight"].default_value = 1.0

lens = bpy.data.materials.new("lens_cell")
lens.use_nodes = True
lb = lens.node_tree.nodes["Principled BSDF"]
lb.inputs["Base Color"].default_value = (0.9, 0.95, 1.0, 1.0)
lb.inputs["Roughness"].default_value = 0.02
lb.inputs["IOR"].default_value = 1.585
lb.inputs["Transmission Weight"].default_value = 1.0

THICK = 6.0 * S
BEVEL = 2.2 * S


def plate(name, outer, holes, z, mat, thick=THICK, bevel=BEVEL):
    cu = bpy.data.curves.new(name, "CURVE")
    cu.dimensions = "2D"
    cu.fill_mode = "BOTH"
    cu.extrude = thick / 2
    cu.bevel_depth = bevel
    cu.bevel_resolution = 6
    cu.resolution_u = 2
    for poly in [outer] + list(holes):
        sp = cu.splines.new("POLY")
        sp.points.add(len(poly) - 1)
        for i, (x, y) in enumerate(poly):
            bx, by = to_b(x, y)
            sp.points[i].co = (bx, by, 0.0, 1.0)
        sp.use_cyclic_u = True
    ob = bpy.data.objects.new(name, cu)
    ob.location.z = z
    ob.data.materials.append(mat)
    sc.collection.objects.link(ob)
    return ob


for p in g["parts"]:
    plate(p["name"], p["outer"], p["holes"], p["z"] * (THICK + 2 * BEVEL + 0.5 * S), pc)

# the 13 lens cells: domed pills machined into the flap
flap_z = 1 * (THICK + 2 * BEVEL + 0.5 * S)
for i, c in enumerate(g["cells"]):
    (cx, cy), w, h = c["c"], c["w"], c["h"]
    r = h / 2
    pts = []
    for cxx, a0 in ((cx + w / 2 - r, -90), (cx - w / 2 + r, 90)):
        for k in range(13):
            a = math.radians(a0 + 180 * k / 12)
            pts.append((cxx + r * math.cos(a), cy + r * math.sin(a)))
    plate(f"cell_{i:02d}", pts, [], flap_z + THICK / 2 + 0.6 * S, lens, thick=0.4 * S, bevel=h * 0.42 * S)

# camera: orthographic, straight down, 1 px = 1 mm
cam_d = bpy.data.cameras.new("cam")
cam_d.type = "ORTHO"
cam_d.ortho_scale = W * S
cam = bpy.data.objects.new("cam", cam_d)
cam.location = (0, 0, 2.0)
sc.collection.objects.link(cam)
sc.camera = cam

# the studio: low grazing strips round the plate, nothing overhead (dark field)
rig = bpy.data.objects.new("rig", None)
sc.collection.objects.link(rig)


def strip(name, pos, size, power, colour=(1, 1, 1)):
    ld = bpy.data.lights.new(name, "AREA")
    ld.shape = "RECTANGLE"
    ld.size, ld.size_y = size
    ld.energy = power
    ld.color = colour
    lo = bpy.data.objects.new(name, ld)
    lo.location = pos
    sc.collection.objects.link(lo)
    lo.parent = rig
    tc = lo.constraints.new("TRACK_TO")
    tgt = bpy.data.objects.get("target") or bpy.data.objects.new("target", None)
    if tgt.name not in sc.collection.objects:
        sc.collection.objects.link(tgt)
    tc.target = tgt
    tc.track_axis = "TRACK_NEGATIVE_Z"
    tc.up_axis = "UP_Y"
    return lo


strip("key_front", (0.0, 0.95, 0.20), (2.2, 0.05), 260.0, (0.92, 0.97, 1.0))
strip("fill_rear", (0.0, -0.95, 0.24), (2.2, 0.05), 90.0, (0.92, 0.97, 1.0))
strip("side_l", (-1.35, 0.10, 0.30), (0.05, 1.2), 150.0)
strip("side_r", (1.35, -0.10, 0.30), (0.05, 1.2), 150.0)

os.makedirs(OUTDIR, exist_ok=True)
for tag, rotz in (("neutral", 0.0), ("gswing", 28.0)):
    rig.rotation_euler.z = math.radians(rotz)
    sc.render.filepath = os.path.join(OUTDIR, f"plate_{tag}.png")
    bpy.ops.render.render(write_still=True)
    print("WROTE", sc.render.filepath)
