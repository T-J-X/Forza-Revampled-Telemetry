# CarplayIsland: the plan-view car (study for board R8). Run: blender -b -P car_study.py -- out.png [key] [px]
# A grand tourer sculpted as a height field: every surface is a smooth function of (s, x), so its
# reflections run clean. s = metres from the nose, x = metres from the centre line, z up.
import bpy, sys, math, numpy as np
argv = sys.argv[sys.argv.index('--') + 1:]
OUT = argv[0]; KEY = float(argv[1]) if len(argv) > 1 else 0.0; PX = int(argv[2]) if len(argv) > 2 else 1100
SPP = int(argv[3]) if len(argv) > 3 else 96; PASS = argv[4] if len(argv) > 4 else 'beauty'
L = 4.62

def curve(pts):
    """Monotone cubic through control points (Fritsch-Carlson)."""
    p = np.array(pts, float); xs, ys = p[:, 0], p[:, 1]; h = np.diff(xs); d = np.diff(ys)/h
    m = np.zeros_like(ys); m[1:-1] = np.where(d[:-1]*d[1:] > 0, 2/(1/np.where(d[:-1] == 0, 1, d[:-1]) + 1/np.where(d[1:] == 0, 1, d[1:])), 0)
    m[0], m[-1] = d[0], d[-1]
    def f(v):
        v = np.clip(v, xs[0], xs[-1]); i = np.clip(np.searchsorted(xs, v, 'right') - 1, 0, len(h) - 1); t = (v - xs[i])/h[i]
        return ys[i]*(1+2*t)*(1-t)**2 + m[i]*h[i]*t*(1-t)**2 + ys[i+1]*t*t*(3-2*t) + m[i+1]*h[i]*t*t*(t-1)
    return f
def ss(a, b, v): t = np.clip((v - a)/(b - a), 0, 1); return t*t*(3 - 2*t)
def smax(a, b, k): return np.logaddexp(a*k, b*k)/k
def gauss(v, c, w): return np.exp(-((v - c)/w)**2)

W = curve([(0, .02), (.012, .30), (.04, .50), (.09, .66), (.17, .775), (.30, .865), (.48, .925), (.70, .955), (.95, .965), (1.25, .950), (1.6, .922),
           (2.1, .905), (2.6, .910), (3.0, .940), (3.35, .978), (3.62, .985), (3.92, .965), (4.2, .915), (4.38, .855), (4.49, .785), (4.56, .69), (4.60, .52), (4.614, .34), (4.62, .02)])
HOOD = curve([(0, .50), (.10, .585), (.30, .655), (.6, .705), (1.0, .755), (1.4, .800), (1.7, .830), (2.4, .84), (3.2, .86), (3.8, .885), (4.15, .905), (4.36, .925), (4.46, .905), (4.56, .82), (4.62, .70)])
SIDE = curve([(0, .40), (.3, .47), (1., .54), (2.3, .58), (3.6, .62), (4.3, .60), (4.62, .50)])
CAB = curve([(1.45, .70), (1.66, .835), (1.95, 1.020), (2.22, 1.150), (2.45, 1.212), (2.72, 1.232), (3.0, 1.214), (3.3, 1.150), (3.65, 1.030), (4.0, .915), (4.25, .80)])
CB = curve([(1.45, .66), (1.7, .700), (2.1, .735), (2.6, .735), (3.0, .690), (3.4, .605), (3.8, .505), (4.25, .42)])   # greenhouse half-width at the belt
CR = curve([(1.45, .60), (1.7, .610), (2.2, .575), (2.7, .540), (3.1, .485), (3.6, .400), (4.25, .33)])                    # and at the roof rail

def surface(s, x):
    ax = np.abs(x); w = W(s); t = np.clip(ax/w, 0, 1)
    z = HOOD(s) + .022*(1 - (ax/.72)**2)
    # fenders and haunches: long crests that swell over each axle
    z += .092*gauss(s, .98, .52)*gauss(ax, .755 + .03*(s - .98), .150)
    z += .086*gauss(s, 3.60, .62)*gauss(ax, .775 - .05*(s - 3.6), .185)
    # the bonnet's two creases, from the lamps to the screen pillars, and a shallow spine
    cx = .335 + .150*ss(.35, 1.65, s); z += .016*np.exp(-np.abs(ax - cx)/.050)*ss(.30, .60, s)*(1 - ss(1.60, 1.80, s))
    z += .006*gauss(ax, 0, .16)*ss(.4, .9, s)*(1 - ss(1.3, 1.7, s))
    # waist: the body side turns down past the shoulder
    side = SIDE(s); z = side + (z - side)*np.power(np.clip(1 - t**9, 0, 1), .42)
    # tail lip
    z += .020*gauss(s, 4.40, .045)*(1 - ss(.60, .80, ax))
    # greenhouse
    belt = HOOD(s) - .02; top = CAB(s); r, b = CR(s), CB(s)
    g = np.clip((ax - r)/(b - r), 0, 1.6); prof = np.where(g < 0, 0, g**1.25)
    cab = top - .030*(ax/np.maximum(r, .1))**2*np.clip(1, 0, 1) - (top - belt)*prof
    cab = np.where((s > 1.45) & (s < 4.25), cab, -1)
    return smax(z, cab, 46.0), z, cab

STEP = .0050
sv = np.arange(0, L + STEP, STEP); xv = np.arange(-1.0, 1.0 + STEP, STEP)
SS, XX = np.meshgrid(sv, xv, indexing='ij'); AX = np.abs(XX)
Z, ZB, ZC = surface(SS, XX)
inside = AX <= W(SS) + 1e-6

# ---- masks: 0 paint, 1 glass, 2 black trim, 3 lamp glass, 4 tail lamp, 5 running light ----
mat = np.zeros_like(SS, int)
cowl = 1.640 + .215*(AX/.70)**2; header = 2.225 + .085*(AX/.56)**2
r, b = CR(SS), CB(SS)
on_cab = ZC > ZB + .004
wind = (SS > cowl) & (SS < header) & (AX < r + .010 - .030*ss(1.7, 2.2, SS)) & (SS > 1.6)
rear_a = 3.080 + .050*(AX/.46)**2; rear_b = 3.900 - .100*(AX/.40)**2
rear = (SS > rear_a) & (SS < rear_b) & (AX < r - .020)
side = (SS > 1.98) & (SS < 3.46) & (AX > r + .040) & (AX < b - .004) & (AX > r + .040 + .5*np.clip(SS - 3.20, 0, 1)) & on_cab
mat[wind | rear | side] = 1
mat[(SS > cowl - .060) & (SS <= cowl) & (AX < .64)] = 2                               # wiper cowl
lampc = .655 + .20*(SS - .30)/.55; lampw = .050 - .036*np.clip((SS - .30)/.62, 0, 1)
lamp = (SS > .30) & (SS < .92) & (np.abs(AX - lampc) < lampw)
mat[lamp] = 3; mat[lamp & (np.abs(AX - lampc - .50*lampw) < .0075) & (SS > .36) & (SS < .84)] = 5
sq = np.linspace(3.9, L, 1500); wq = W(sq)
s_out = np.interp(AX, wq[::-1], sq[::-1]); slope = np.gradient(s_out, axis=1)/STEP
nrm = 1/np.sqrt(1 + slope**2); d_out = (s_out - SS)*nrm
tail = (np.abs(d_out - .050) < .0125) & (AX > .135) & (SS > 4.27) & (AX < .90)
mat[tail] = 4
vent = (np.abs(AX - (.345 + .10*(SS - 1.0)/.4)) < .020) & (SS > 1.02) & (SS < 1.36)
mat[vent] = 2
mat[(d_out < .024) & (AX < .60) & (SS > 4.4)] = 2                                                    # diffuser lip
mat[(W(SS) - AX < .012)] = 2                                                          # sills, splitter

# ---- shut lines: real grooves, 13 mm wide ----
def groove(d, half=.0062): return np.exp(-(d/half)**4)
cut = np.zeros_like(SS)
def rounded(ds, rad):
    """Distance to the edge of the region where every d < 0, its corners rounded by rad."""
    q = [np.maximum(d + rad, 0) for d in ds]; m = ds[0]
    for d in ds[1:]: m = np.maximum(m, d)
    return np.sqrt(sum(v*v for v in q)) + np.minimum(m + rad, 0) - rad
hx = .600 + .070*ss(.42, 1.6, SS)
bon = rounded([AX - hx, (.330 - .150*(1 - (AX/.60)**2)) - SS], .150)
cut = np.maximum(cut, groove(bon)*(SS < 1.74))                                        # bonnet
boot = rounded([AX - (.555 + .02*(SS - 4.0)), (4.02 + .05*(AX/.5)**2) - SS, SS - 4.405], .060)
cut = np.maximum(cut, groove(boot))                                                    # boot lid
for d0, k in ((1.90, .10), (3.02, -.06)): cut = np.maximum(cut, groove(SS - (d0 + k*(AX - .8)))*(AX > b + .012))   # doors
cut = np.maximum(cut, groove(AX - (r + .022), .005)*(SS > 2.24)*(SS < 3.40)*on_cab)     # roof rail
fx, fs = .70, 3.42; cut = np.maximum(cut, groove(np.hypot(XX - fx, SS - fs) - .060, .005)) # filler flap
Zc = Z - .016*cut; mat[(cut > .5) & (mat == 0)] = 2
# glass sits a few millimetres proud with a dark seal round it
Zc = Zc + .004*(mat == 1)

# ---- mesh ----
idx = -np.ones(SS.shape, int); keep = inside.copy(); idx[keep] = np.arange(keep.sum())
verts = np.stack([XX[keep], L/2 - SS[keep], Zc[keep]], 1)
q = keep[:-1, :-1] & keep[1:, :-1] & keep[1:, 1:] & keep[:-1, 1:]
i0, i1, i2, i3 = idx[:-1, :-1][q], idx[:-1, 1:][q], idx[1:, 1:][q], idx[1:, :-1][q]
faces = np.stack([i0, i3, i2, i1], 1); fm = mat[:-1, :-1][q]
bpy.ops.wm.read_factory_settings(use_empty=True); sc = bpy.context.scene
me = bpy.data.meshes.new('car'); me.vertices.add(len(verts)); me.vertices.foreach_set('co', verts.astype(np.float32).ravel())
me.loops.add(faces.size); me.loops.foreach_set('vertex_index', faces.astype(np.int32).ravel())
me.polygons.add(len(faces)); me.polygons.foreach_set('loop_start', np.arange(0, faces.size, 4, dtype=np.int32))
me.polygons.foreach_set('material_index', fm.astype(np.int32)); me.polygons.foreach_set('use_smooth', np.ones(len(faces), bool))
me.update(calc_edges=True); me.validate(); car = bpy.data.objects.new('car', me); sc.collection.objects.link(car)

def principled(name, **kw):
    m = bpy.data.materials.new(name); m.use_nodes = True; n = m.node_tree.nodes['Principled BSDF']
    for k, v in kw.items(): n.inputs[k.replace('_', ' ')].default_value = v
    return m
def emit(name, col, power):
    m = bpy.data.materials.new(name); m.use_nodes = True; nt = m.node_tree; nt.nodes.clear()
    e = nt.nodes.new('ShaderNodeEmission'); e.inputs[0].default_value = (*col, 1); e.inputs[1].default_value = power
    o = nt.nodes.new('ShaderNodeOutputMaterial'); nt.links.new(e.outputs[0], o.inputs[0]); return m
paint = principled('paint', Base_Color=(.70, .73, .78, 1), Metallic=1.0, Roughness=.30, Coat_Weight=1.0, Coat_Roughness=.035)
nt = paint.node_tree; nz = nt.nodes.new('ShaderNodeTexNoise'); nz.inputs['Scale'].default_value = 900; bp = nt.nodes.new('ShaderNodeBump')
bp.inputs['Strength'].default_value = .035; bp.inputs['Distance'].default_value = .002; nt.links.new(nz.outputs[0], bp.inputs['Height']); nt.links.new(bp.outputs[0], nt.nodes['Principled BSDF'].inputs['Normal'])
mats = [paint, principled('glass', Base_Color=(.004, .005, .007, 1), Roughness=.02, IOR=1.52, Coat_Weight=0.0),
        principled('trim', Base_Color=(.006, .006, .007, 1), Roughness=.45),
        principled('lamp', Base_Color=(.012, .014, .017, 1), Roughness=.03, IOR=1.55),
        emit('tail', (1, .035, .03), (.55 if PASS != 'brake' else 14.0)), emit('drl', (.86, .93, 1), .42)]
for m in mats: me.materials.append(m)
# mirrors
for sx in (-1, 1):
    bpy.ops.mesh.primitive_uv_sphere_add(segments=48, ring_count=24, radius=1, location=(sx*1.005, L/2 - 1.96, .92)); o = bpy.context.object
    o.scale = (.105, .058, .055); o.rotation_euler = (0, 0, sx*-.28); o.data.materials.append(paint); bpy.ops.object.shade_smooth()
    bpy.ops.mesh.primitive_cube_add(size=1, location=(sx*.885, L/2 - 1.955, .875)); a = bpy.context.object; a.scale = (.12, .030, .018); a.data.materials.append(mats[2])

# ---- the studio: gradient soft boxes the camera cannot see ----
def soft(name, loc, size, power, rot=(0, 0, 0), falloff=1.0, col=(1, 1, 1)):
    bpy.ops.mesh.primitive_plane_add(size=1, location=loc, rotation=rot); o = bpy.context.object; o.scale = (size[0], size[1], 1)
    m = bpy.data.materials.new(name); m.use_nodes = True; nt = m.node_tree; nt.nodes.clear()
    tc = nt.nodes.new('ShaderNodeTexCoord'); sep = nt.nodes.new('ShaderNodeSeparateXYZ'); nt.links.new(tc.outputs['Generated'], sep.inputs[0])
    def bump(sock, p):
        a = nt.nodes.new('ShaderNodeMath'); a.operation = 'MULTIPLY_ADD'; a.inputs[1].default_value = 2; a.inputs[2].default_value = -1; nt.links.new(sock, a.inputs[0])
        b = nt.nodes.new('ShaderNodeMath'); b.operation = 'MULTIPLY'; nt.links.new(a.outputs[0], b.inputs[0]); nt.links.new(a.outputs[0], b.inputs[1])
        c = nt.nodes.new('ShaderNodeMath'); c.operation = 'SUBTRACT'; c.inputs[0].default_value = 1; nt.links.new(b.outputs[0], c.inputs[1])
        d = nt.nodes.new('ShaderNodeMath'); d.operation = 'POWER'; d.use_clamp = True; d.inputs[1].default_value = p; nt.links.new(c.outputs[0], d.inputs[0]); return d
    u, v = bump(sep.outputs['X'], 2.6*falloff), bump(sep.outputs['Y'], 2.2*falloff)
    k = nt.nodes.new('ShaderNodeMath'); k.operation = 'MULTIPLY'; nt.links.new(u.outputs[0], k.inputs[0]); nt.links.new(v.outputs[0], k.inputs[1])
    s = nt.nodes.new('ShaderNodeMath'); s.operation = 'MULTIPLY'; s.inputs[1].default_value = power; nt.links.new(k.outputs[0], s.inputs[0])
    e = nt.nodes.new('ShaderNodeEmission'); e.inputs[0].default_value = (*col, 1); nt.links.new(s.outputs[0], e.inputs[1])
    out = nt.nodes.new('ShaderNodeOutputMaterial'); nt.links.new(e.outputs[0], out.inputs[0])
    o.data.materials.append(m); o.visible_camera = False; o.visible_shadow = False; return o
if PASS == 'beauty':
    soft('key', (.95 + .9*KEY, .10, 3.0), (2.2, 8.2), 1.55, (math.pi, 0, 0))
    soft('left', (-3.3, 0, 2.1), (1.2, 9.0), 1.5, (0, math.radians(-122), 0), col=(.86, .93, 1))
    soft('right', (3.3, 0, 2.1), (1.2, 9.0), 3.0, (0, math.radians(122), 0), col=(.86, .93, 1))
    soft('nose', (0, 4.6, 2.4), (4.4, 2.2), 1.3, (math.radians(118), 0, 0)); soft('tailbox', (0, -4.6, 2.4), (4.4, 2.2), 1.1, (math.radians(-118), 0, 0))
sc.world = bpy.data.worlds.new('w'); sc.world.use_nodes = True; sc.world.node_tree.nodes['Background'].inputs[1].default_value = 0.0

cam = bpy.data.objects.new('cam', bpy.data.cameras.new('cam')); sc.collection.objects.link(cam); sc.camera = cam
cam.data.type = 'ORTHO'; cam.location = (0, 0, 9); cam.data.ortho_scale = 4.90; cam.data.clip_end = 30
sc.render.engine = 'CYCLES'; import os as _os
if not _os.environ.get('CAR_CPU'):
    pr = bpy.context.preferences.addons['cycles'].preferences
    for t in ('OPTIX', 'CUDA'):
        try: pr.compute_device_type = t; pr.get_devices(); break
        except Exception: pass
    for d in pr.devices: d.use = d.type != 'CPU'
import os
sc.cycles.device = 'CPU' if os.environ.get('CAR_CPU') else 'GPU'; sc.cycles.samples = SPP; sc.cycles.use_denoising = True; sc.cycles.max_bounces = 6; sc.cycles.seed = 18401
sc.render.resolution_x = int(PX*2.30/4.90); sc.render.resolution_y = PX; sc.render.film_transparent = True
sc.view_settings.view_transform = 'Raw' if False else 'Standard'; sc.view_settings.exposure = 0
sc.render.image_settings.file_format = 'OPEN_EXR' if OUT.endswith('.exr') else 'PNG'; sc.render.image_settings.color_mode = 'RGBA'; sc.render.image_settings.color_depth = '16'
sc.render.filepath = OUT; bpy.ops.render.render(write_still=True); print('WROTE', OUT, len(verts), 'verts')
