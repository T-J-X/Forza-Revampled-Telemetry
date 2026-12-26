# The tablet's housing (scratch look-dev): a swept machined frame and the logo plinth, ortho, hero rig, -3 stops.
# usage: blender -b --python house.py -- house.json
import bpy, sys, json, math, glob, os
from mathutils import Vector
A = json.loads(open(sys.argv[sys.argv.index('--') + 1], encoding='utf-8').read()); G = lambda k, d: A.get(k, d)
PX = 0.01; FX, FY, FW, FH = -720.0, -320.0, 1440.0, 560.0; SC = G('scale', 2.0)
bpy.ops.wm.read_factory_settings(use_empty=True); sc = bpy.context.scene; col = sc.collection
def node(nt, t, **kw):
    n = nt.nodes.new(t)
    for k, v in kw.items(): setattr(n, k, v)
    return n
def seti(bs, **kw):
    for k, v in kw.items():
        i = bs.inputs[k.replace('_', ' ')]; i.default_value = (*v, 1.0) if isinstance(v, (tuple, list)) and len(v) == 3 and i.type == 'RGBA' else v
def metal(name, base, rough, var=0.03, bead=0.0, metallic=1.0, coat=0.0):
    m = bpy.data.materials.new(name); m.use_nodes = True; nt = m.node_tree; bs = nt.nodes['Principled BSDF']; seti(bs, Base_Color=base, Metallic=metallic, Roughness=rough)
    if coat: seti(bs, Coat_Weight=coat, Coat_Roughness=0.03)
    tc = node(nt, 'ShaderNodeTexCoord'); t = node(nt, 'ShaderNodeTexNoise'); t.inputs['Scale'].default_value = 9.0; t.inputs['Detail'].default_value = 8.0; nt.links.new(tc.outputs['Object'], t.inputs['Vector'])
    r = node(nt, 'ShaderNodeMath', operation='MULTIPLY_ADD'); nt.links.new(t.outputs[0], r.inputs[0]); r.inputs[1].default_value = var * 2; r.inputs[2].default_value = rough - var; nt.links.new(r.outputs[0], bs.inputs['Roughness'])
    if bead:
        n2 = node(nt, 'ShaderNodeTexNoise'); n2.inputs['Scale'].default_value = 1.0 / (2.4 * PX); n2.inputs['Detail'].default_value = 3.0; nt.links.new(tc.outputs['Object'], n2.inputs['Vector'])
        b = node(nt, 'ShaderNodeBump'); b.inputs['Strength'].default_value = 1.0; b.inputs['Distance'].default_value = bead * PX; nt.links.new(n2.outputs[0], b.inputs['Height']); nt.links.new(b.outputs[0], bs.inputs['Normal'])
    return m
ALU = (0.84, 0.88, 0.95)
def carbon(tow):
    "2x2 twill: the tangent turns with each tow, the clear coat stays flat"
    m = bpy.data.materials.new('carbon'); m.use_nodes = True; nt = m.node_tree; bs = nt.nodes['Principled BSDF']; seti(bs, Base_Color=G('carbon_col', (0.30, 0.315, 0.345)), Metallic=0.85, Roughness=G('c_rough', 0.40), Coat_Weight=1.0, Coat_Roughness=0.03, Anisotropic=0.9)
    def mt(op, a, b=None, c=None):
        n = node(nt, 'ShaderNodeMath', operation=op)
        for i, v in enumerate((a, b, c)):
            if v is None: continue
            if hasattr(v, 'links'): nt.links.new(v, n.inputs[i])
            else: n.inputs[i].default_value = v
        return n.outputs[0]
    g = node(nt, 'ShaderNodeNewGeometry'); se = node(nt, 'ShaderNodeSeparateXYZ'); nt.links.new(g.outputs['Position'], se.inputs[0]); T = tow * PX
    u, v = mt('DIVIDE', se.outputs[0], T), mt('DIVIDE', se.outputs[1], T); iu, iv = mt('FLOOR', u), mt('FLOOR', v); w = mt('LESS_THAN', mt('FLOORED_MODULO', mt('ADD', iu, iv), 4.0), 2.0)      # 1 = warp on top
    fu, fv = mt('FRACT', u), mt('FRACT', v); across = mt('ADD', mt('MULTIPLY', w, fu), mt('MULTIPLY', mt('SUBTRACT', 1.0, w), fv)); along = mt('ADD', mt('MULTIPLY', w, v), mt('MULTIPLY', mt('SUBTRACT', 1.0, w), u))
    ph = mt('FLOORED_MODULO', mt('ADD', iu, iv), 4.0); lw = mt('MULTIPLY', mt('ADD', ph, fv), 0.5); lh = mt('MULTIPLY', mt('ADD', mt('SUBTRACT', ph, 2.0), fu), 0.5); lo = mt('ADD', mt('MULTIPLY', w, lw), mt('MULTIPLY', mt('SUBTRACT', 1.0, w), lh))     # 0 to 1 along the float
    dome = lambda v_, p_: mt('POWER', mt('MAXIMUM', mt('SUBTRACT', 1.0, mt('POWER', mt('ABSOLUTE', mt('SUBTRACT', mt('MULTIPLY', v_, 2.0), 1.0)), p_)), 0.0), 0.5)
    hgt = mt('MULTIPLY', dome(across, 2.6), dome(lo, 4.0)); fil = node(nt, 'ShaderNodeTexNoise'); fil.inputs['Scale'].default_value = 1.0; fil.inputs['Detail'].default_value = 2.0
    cb = node(nt, 'ShaderNodeCombineXYZ'); nt.links.new(mt('MULTIPLY', across, 15.0), cb.inputs[0]); nt.links.new(mt('MULTIPLY', along, 1.1), cb.inputs[1]); nt.links.new(mt('ADD', mt('MULTIPLY', w, 7.0), mt('MULTIPLY', mt('ADD', mt('MULTIPLY', iu, w), mt('MULTIPLY', iv, mt('SUBTRACT', 1.0, w))), 3.7)), cb.inputs[2]); nt.links.new(cb.outputs[0], fil.inputs['Vector'])
    bp = node(nt, 'ShaderNodeBump'); bp.inputs['Strength'].default_value = 1.0; bp.inputs['Distance'].default_value = G('carbon_bump', 0.9) * PX; nt.links.new(mt('MULTIPLY_ADD', fil.outputs[0], G('fil', 0.22), hgt), bp.inputs['Height']); nt.links.new(bp.outputs[0], bs.inputs['Normal'])
    tg = node(nt, 'ShaderNodeCombineXYZ'); nt.links.new(w, tg.inputs[0]); nt.links.new(mt('SUBTRACT', 1.0, w), tg.inputs[1]); nt.links.new(tg.outputs[0], bs.inputs['Tangent'])      # the highlight stretches across the fibres
    cm = node(nt, 'ShaderNodeMix', data_type='RGBA'); cm.inputs[6].default_value = (*G('weft', (0.10, 0.104, 0.112)), 1); cm.inputs[7].default_value = (*G('warp', (0.30, 0.31, 0.335)), 1); nt.links.new(w, cm.inputs[0])
    sh = node(nt, 'ShaderNodeMapRange'); nt.links.new(hgt, sh.inputs[0]); sh.inputs[1].default_value = 0.10; sh.inputs[2].default_value = 0.80; sh.inputs[3].default_value = 0.05; sh.inputs[4].default_value = 1.0; sh.interpolation_type = 'SMOOTHSTEP'
    ml = node(nt, 'ShaderNodeVectorMath', operation='SCALE'); nt.links.new(cm.outputs[2], ml.inputs[0]); nt.links.new(sh.outputs[0], ml.inputs['Scale']); nt.links.new(ml.outputs[0], bs.inputs['Base Color'])
    return m
def brushed(name, base, rough, aniso=0.85, streak=0.10):
    "straight grain along x: the highlight stretches across the grain and fades where the lamp ends"
    m = bpy.data.materials.new(name); m.use_nodes = True; nt = m.node_tree; bs = nt.nodes['Principled BSDF']; seti(bs, Base_Color=base, Metallic=1.0, Roughness=rough, Anisotropic=aniso)
    tg = node(nt, 'ShaderNodeCombineXYZ'); tg.inputs[1].default_value = 1.0; nt.links.new(tg.outputs[0], bs.inputs['Tangent']); g = node(nt, 'ShaderNodeNewGeometry'); mp = node(nt, 'ShaderNodeMapping'); mp.inputs['Scale'].default_value = (0.9, 1.0 / (0.9 * PX), 1.0); nt.links.new(g.outputs['Position'], mp.inputs['Vector'])
    t = node(nt, 'ShaderNodeTexNoise'); t.inputs['Scale'].default_value = 1.0; t.inputs['Detail'].default_value = 5.0; t.inputs['Roughness'].default_value = 0.65; nt.links.new(mp.outputs[0], t.inputs['Vector'])
    r = node(nt, 'ShaderNodeMath', operation='MULTIPLY_ADD'); nt.links.new(t.outputs[0], r.inputs[0]); r.inputs[1].default_value = streak * 2; r.inputs[2].default_value = rough - streak; nt.links.new(r.outputs[0], bs.inputs['Roughness'])
    cr = node(nt, 'ShaderNodeMapRange'); nt.links.new(t.outputs[0], cr.inputs[0]); cr.inputs[1].default_value = .3; cr.inputs[2].default_value = .7; cr.inputs[3].default_value = .72; cr.inputs[4].default_value = 1.22
    mx = node(nt, 'ShaderNodeVectorMath', operation='SCALE'); mx.inputs[0].default_value = base; nt.links.new(cr.outputs[0], mx.inputs['Scale']); nt.links.new(mx.outputs[0], bs.inputs['Base Color']); return m
MATS = [metal('land', ALU, 0.30, bead=0.35), metal('polish', tuple(G('lip', (0.30, 0.31, 0.335))), G('lip_rough', 0.20), 0.05), metal('ledge', (0.16, 0.165, 0.18), 0.34), metal('wall', (0.012, 0.012, 0.014), 0.7, metallic=0.0), brushed('ti', tuple(G('ti_col', (0.20, 0.205, 0.225))), G('ti_rough', 0.30)), metal('pocket', (0.002, 0.0022, 0.0026), G('pk_rough', 0.16), 0.02, metallic=0.0, coat=1.0), metal('glass', (0.0025, 0.0028, 0.0035), 0.30, metallic=0.0, coat=1.0), carbon(G('tow', 5.2)), metal('satin', ALU, 0.34, bead=0.25)]
def corner(cx, cy, r, a0, a1, n): return [(cx + r * math.cos(math.radians(a0 + (a1 - a0) * i / n)), cy + r * math.sin(math.radians(a0 + (a1 - a0) * i / n))) for i in range(n + 1)]
def rrect(x0, y0, x1, y1, rt, rb, step=3.0):
    "clockwise on screen (y down), dense, with softened corners"
    p = corner(x0 + rt, y0 + rt, rt, 180, 270, 40) + corner(x1 - rt, y0 + rt, rt, 270, 360, 40) + corner(x1 - rb, y1 - rb, rb, 0, 90, 30) + corner(x0 + rb, y1 - rb, rb, 90, 180, 30)
    return dense(p, step)
def dense(p, step):
    out = []
    for a, b in zip(p, p[1:] + p[:1]):
        d = math.dist(a, b); n = max(1, int(d / step)); out += [(a[0] + (b[0] - a[0]) * i / n, a[1] + (b[1] - a[1]) * i / n) for i in range(n)]
    return out
def rounded(pts, r, seg=16):
    out = []; n = len(pts)
    for i in range(n):
        a, b, c = Vector(pts[i - 1]), Vector(pts[i]), Vector(pts[(i + 1) % n]); u, v = (a - b).normalized(), (c - b).normalized(); ang = u.angle(v); rr = r[i] if isinstance(r, list) else r
        t = min(rr / math.tan(ang / 2), 0.48 * min((a - b).length, (c - b).length)); rr = t * math.tan(ang / 2)
        if rr < 0.05: out.append(tuple(b)); continue
        ctr = b + (u + v).normalized() * (rr / math.sin(ang / 2)); p0, p1 = b + u * t, b + v * t; a0, a1 = math.atan2(*(p0 - ctr).yx), math.atan2(*(p1 - ctr).yx); d = (a1 - a0 + math.pi) % (2 * math.pi) - math.pi
        out += [tuple(ctr + Vector((math.cos(a0 + d * k / seg), math.sin(a0 + d * k / seg))) * rr) for k in range(seg + 1)]
    return out
def normals(p):
    n = len(p); out = []
    for i in range(n):
        t = Vector(p[(i + 1) % n]) - Vector(p[i - 1]); t.normalize(); out.append((-t.y, t.x))      # inward for a clockwise path with y down
    return out
def ring(name, path, prof, cap=None):
    "prof = [(inset px, height px, material)], swept round a closed path; cap = material that closes the inside"
    nr = normals(path); n, m = len(path), len(prof); V, FC, IX, SM = [], [], [], []
    for (x, y), (nx, ny) in zip(path, nr):
        for d, z, _ in prof: V.append(((x + nx * d) * PX, -(y + ny * d) * PX, z * PX))
    for i in range(n):
        j = (i + 1) % n
        for q in range(m - 1): FC.append([i * m + q, i * m + q + 1, j * m + q + 1, j * m + q]); IX.append(prof[q + 1][2]); SM.append(True)
    if cap is not None: FC.append([i * m + m - 1 for i in range(n)]); IX.append(cap); SM.append(False)
    me = bpy.data.meshes.new(name); me.from_pydata(V, [], FC)
    for k in MATS: me.materials.append(k)
    me.polygons.foreach_set('material_index', IX); me.polygons.foreach_set('use_smooth', SM); me.update(); ob = bpy.data.objects.new(name, me); col.objects.link(ob)
    mod = ob.modifiers.new('e', 'EDGE_SPLIT'); mod.split_angle = math.radians(28); return ob
def roll(d0, z0, d1, z1, mat, n=6):
    "a quarter-round from (d0, z0) up to (d1, z1)"
    return [(d0 + (d1 - d0) * (1 - math.cos(math.pi / 2 * i / n)), z0 + (z1 - z0) * math.sin(math.pi / 2 * i / n), mat) for i in range(1, n + 1)]
R = G('rect', [-706, -319, 706, 239]); path = rrect(*R, G('rt', 66), G('rb', 40), 2.0)
B = G('glass_w', 15.0)
frame = [(0, -16, 3), (0, -4.6, 8)] + roll(0, -4.6, 4.2, 0.0, 1, 12) + [(5.6, 0.0, 8), (6.3, -0.5, 1), (6.7, -1.1, 3), (7.2, -1.2, 3), (7.7, -0.75, 6), (8.2, -0.6, 6), (B, -0.6, 6), (B + 0.5, -0.5, 1), (B + 1.5, -0.9, 1), (B + 2.0, -2.0, 3), (B + 2.6, -16, 3)]
ring('frame', path, frame)
CY0, CY1 = G('chin', [213, 233.6]); CX = 700.2
if G('carbon', True):
    # one carbon sill from edge to edge: it runs under the frame's rolled lip and under the plinth, with one bright line where the glass ends
    import bmesh
    x1 = 701.0; pts = rounded([(-x1, CY0), (x1, CY0), (x1, 234.5), (-x1, 234.5)], [0, 0, 35, 35]); me = bpy.data.meshes.new('sill'); bm = bmesh.new(); nx_ = 350
    from bisect import bisect
    def bot(x): ax = abs(x) - (x1 - 35.0); return 234.5 if ax <= 0 else 234.5 - 35.0 + math.sqrt(max(0.0, 35.0 ** 2 - ax ** 2))
    cols = [[bm.verts.new((x * PX, -(CY0 + (max(CY0 + .2, bot(x)) - CY0) * k / 8) * PX, -0.45 * PX)) for k in range(9)] for x in [-x1 + 2 * x1 * i / nx_ for i in range(nx_ + 1)]]
    for a_, b_ in zip(cols, cols[1:]):
        for k in range(8): bm.faces.new((a_[k], a_[k + 1], b_[k + 1], b_[k]))
    bm.to_mesh(me); bm.free(); me.materials.append(MATS[7]); ob = bpy.data.objects.new('sill', me); col.objects.link(ob)
    if me.polygons[0].normal.z < 0: me.flip_normals()
    V, FC = [], []; pr = [(CY0 - 1.5, -0.45), (CY0 - 1.3, -0.1), (CY0 - 0.7, 0.25), (CY0 + 0.1, 0.25), (CY0 + 0.7, -0.1), (CY0 + 0.9, -0.45)]
    for x in (-700.0, 700.0): V += [(x * PX, -y_ * PX, z_ * PX) for y_, z_ in pr]
    for k in range(5): FC.append([k, k + 1, 7 + k, 6 + k])
    me = bpy.data.meshes.new('trim'); me.from_pydata(V, [], FC); me.materials.append(MATS[2]); me.polygons.foreach_set('use_smooth', [True] * 5); me.update()
    if me.polygons[2].normal.z < 0: me.flip_normals()
    col.objects.link(bpy.data.objects.new('trim', me))
def arch(w0, w1, top, bot, r0, r1): return dense(rounded([(-w0, top), (w0, top), (w1, bot), (-w1, bot)], [r0, r0, r1, r1]), 1.5)
if G('plinth', True):
    w0, w1, t0 = G('pl0', 164), G('pl1', 246), G('pl_top', 194); p = arch(w0, w1, t0, 239, 34, 5)
    ring('plinth', p, [(0, -14, 3), (0, 1.0, 1)] + roll(0, 1.0, 2.6, 3.6, 1, 10) + [(3.2, 3.6, 1), (3.8, 3.1, 3), (4.4, 3.0, 4)])
    px_, p0, p1 = G('pk', [148, 200, 235]); q = dense(rounded([(-px_, p0), (px_, p0), (px_, p1), (-px_, p1)], 10), 1.0)
    from mathutils.geometry import tessellate_polygon
    nr_ = normals(p); o_ = [Vector(((x + nx * 4.4) * PX, -(y + ny * 4.4) * PX, 3.0 * PX)) for (x, y), (nx, ny) in zip(p, nr_)]; h_ = [Vector((x * PX, -y * PX, 3.0 * PX)) for x, y in q]; me = bpy.data.meshes.new('face'); me.from_pydata([tuple(v) for v in o_ + h_], [], [list(t) for t in tessellate_polygon([o_, h_])]); me.materials.append(MATS[4]); me.update()
    fo = bpy.data.objects.new('face', me); col.objects.link(fo)
    for pl_ in me.polygons:
        if pl_.normal.z < 0: pl_.flip()
    ring('pocket', q, [(0, 3.02, 4), (0.5, 3.0, 1), (0.9, 2.8, 1), (2.6, 1.0, 1), (3.0, 0.7, 3), (3.6, 0.6, 5)], cap=5)
    for sx_ in (-1, 1):                                  # a small hex-socket screw on each shoulder
        bx, by = sx_ * G('scr_x', 182), G('scr_y', 223); circ = lambda r_, n_=64: [(bx + r_ * math.cos(2 * math.pi * i / n_), by + r_ * math.sin(2 * math.pi * i / n_)) for i in range(n_)]
        ring('seat%d' % sx_, circ(6.4), [(0, 3.02, 1), (0.6, 2.9, 1), (1.0, 2.0, 3), (1.4, 1.9, 3)], cap=3); ring('scr%d' % sx_, circ(4.9), [(0, 1.0, 8)] + roll(0, 2.2, 0.9, 3.3, 1, 6) + [(1.1, 3.3, 8)], cap=8)
        ring('hex%d' % sx_, [(bx + 2.3 * math.cos(math.radians(60 * i + 12)), by + 2.3 * math.sin(math.radians(60 * i + 12))) for i in range(6)], [(0, 3.34, 3), (0.1, 3.35, 3)], cap=3)
# lights: the hero rig (rig.rs) with the bright surround of the film
S = G('span', 1440.0); KEY = G('key', -135.0)
def light(name, az, el, dist, sx, sy, power, color=(1, 1, 1), strip=False):
    a, e, d = math.radians(az), math.radians(el), dist * PX; li = bpy.data.lights.new(name, 'AREA'); li.shape = 'RECTANGLE'; li.size = sx * PX; li.size_y = sy * PX; li.energy = power * 10 * d * d; li.color = color
    ob = bpy.data.objects.new(name, li); col.objects.link(ob); ob.location = (math.cos(a) * math.cos(e) * d, -math.sin(a) * math.cos(e) * d + 0.40, math.sin(e) * d); ob.rotation_euler = (Vector((0, 0.40, 0)) - ob.location).to_track_quat('-Z', 'Y').to_euler(); ob.visible_camera = False
light('key', KEY, 38, S * 2.2, S * .35, S * .35, G('key_w', 1.6), (1, .97, .92)); light('sky', KEY + 20, 76, S * 2.0, S * 1.6, S * 1.6, G('sky', .14)); light('sky2', KEY + 180, 64, S * 2.2, S * .6, S * .6, .06, (.9, .95, 1))
light('top', -90, 24, S * 1.9, S * 1.7, S * .10, G('top_w', .35), (.95, .97, 1), True); light('rim', KEY + 180, 14, S * 1.8, S * 1.4, S * .08, G('rim_w', 1.2), (.85, .93, 1), True); light('kick', KEY + 95, 18, S * 1.8, S * 1.0, S * .08, G('kick_w', .6), (1, .9, .8), True)
def near(name, x, y, z, tx, ty, sx, sy, power, color=(1, 1, 1)):
    li = bpy.data.lights.new(name, 'AREA'); li.shape = 'RECTANGLE'; li.size = sx * PX; li.size_y = sy * PX; d = math.dist((x, y, z), (tx, ty, 0)) * PX; li.energy = power * 10 * d * d; li.color = color
    ob = bpy.data.objects.new(name, li); col.objects.link(ob); ob.location = (x * PX, -y * PX, z * PX); ob.rotation_euler = (Vector((tx * PX, -ty * PX, 0)) - ob.location).to_track_quat('-Z', 'Y').to_euler(); ob.visible_camera = False
for i, nl in enumerate(G('near', [])): near('near%d' % i, *nl)
for i, az in enumerate((-90, 0, 90, 180)): light('sur%d' % i, az, 30, S * 2.2, S * 1.3, S * 1.3, G('sur', .30))
w = bpy.data.worlds.new('w'); sc.world = w; w.use_nodes = True; bg = w.node_tree.nodes['Background']
h = glob.glob(os.path.join(os.path.dirname(bpy.app.binary_path), '*', 'datafiles', 'studiolights', 'world', 'studio.exr'))
if h: t = node(w.node_tree, 'ShaderNodeTexEnvironment'); t.image = bpy.data.images.load(h[0]); w.node_tree.links.new(t.outputs[0], bg.inputs['Color'])
bg.inputs['Strength'].default_value = 0.08
cam = bpy.data.cameras.new('c'); cam.type = 'ORTHO'; cam.ortho_scale = FW * PX; co = bpy.data.objects.new('c', cam); col.objects.link(co); co.location = ((FX + FW / 2) * PX, -(FY + FH / 2) * PX, 20); sc.camera = co; cam.clip_end = 100
r = sc.render; r.engine = 'CYCLES'; r.resolution_x = int(FW * SC); r.resolution_y = int(FH * SC); r.film_transparent = True; r.image_settings.file_format = 'PNG'; r.image_settings.color_mode = 'RGBA'; r.image_settings.color_depth = '16'
sc.view_settings.view_transform = 'Standard'; sc.view_settings.look = 'None'; sc.view_settings.exposure = G('exposure', -3.0); c = sc.cycles; c.samples = int(G('samples', 96)); c.use_denoising = True; c.max_bounces = 8
if G('cpu', False): r.threads_mode = 'FIXED'; r.threads = 6
try:
    if G('cpu', False): raise RuntimeError('cpu preview')
    pr = bpy.context.preferences.addons['cycles'].preferences; pr.compute_device_type = 'OPTIX'; pr.get_devices()
    for d in pr.devices: d.use = d.type == 'OPTIX'
    c.device = 'GPU'; c.denoiser = 'OPTIX'
except Exception as ex: print('gpu', ex)
if G('crop', None) and isinstance(G('crop', None), list): b_ = G('crop', None); r.use_border = True; r.use_crop_to_border = True; r.border_min_x = (b_[0] - FX) / FW; r.border_max_x = (b_[2] - FX) / FW; r.border_max_y = 1 - (b_[1] - FY) / FH; r.border_min_y = 1 - (b_[3] - FY) / FH
r.filepath = A['out']; bpy.ops.render.render(write_still=True); print('SAVED', r.filepath)

import numpy as np
