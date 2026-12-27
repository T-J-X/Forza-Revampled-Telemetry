# Look test 3 for the AmgOneF1 lit hall (scratch only; the recipe is written in Rust later).
# One-point perspective: 1 BU = 100 px at the gear's front plane, eye 800 px in front of it, vanishing point (0, VPY).
# usage: blender -b --python hall3.py -- jobs.json      jobs.json = {"base": {...}, "jobs": [{...,"out":...}, ...]}
import bpy, sys, json, math, os, time
import numpy as np
from mathutils import Vector
SPEC = json.loads(open(sys.argv[sys.argv.index('--') + 1], encoding='utf-8').read())
F, D0, VPY = 800.0, 8.0, -64.0
FX, FY, FW, FH = -720.0, -320.0, 1440.0, 560.0
FOOT_Y, FLOOR_Y, LEDGE_Y = 28.0, 40.0, 84.0        # numeral foot, the floor under it, the stage's front lip (local px)
E = (FLOOR_Y - VPY) * 0.01                          # eye height over the floor
floor_depth = lambda y: F * E / (y - VPY)
ALU = (0.84, 0.88, 0.95)

def W(x, y, Y):
    k = 0.01 * Y / D0
    return Vector((x * k, Y, -(y - VPY) * k))
def node(nt, t, **kw):
    n = nt.nodes.new(t)
    for k, v in kw.items(): setattr(n, k, v)
    return n
def M(nt, op, a, b=None, c=None):
    n = node(nt, 'ShaderNodeMath', operation=op)
    for i, v in enumerate((a, b, c)):
        if v is None: continue
        if hasattr(v, 'links'): nt.links.new(v, n.inputs[i])
        else: n.inputs[i].default_value = v
    return n.outputs[0]
def pos(nt):
    g = node(nt, 'ShaderNodeNewGeometry'); s = node(nt, 'ShaderNodeSeparateXYZ'); nt.links.new(g.outputs['Position'], s.inputs[0]); return s.outputs
def obj(nt):
    g = node(nt, 'ShaderNodeTexCoord'); s = node(nt, 'ShaderNodeSeparateXYZ'); nt.links.new(g.outputs['Object'], s.inputs[0]); return s.outputs
def sstep(nt, a, b, x):
    n = node(nt, 'ShaderNodeMapRange', interpolation_type='SMOOTHSTEP', clamp=True); nt.links.new(x, n.inputs['Value'])
    for k, v in (('From Min', a), ('From Max', b), ('To Min', 0.0), ('To Max', 1.0)): n.inputs[k].default_value = v
    return n.outputs['Result']
def tri(nt, x, period, phase=0.0):      # 0 at the cell's middle, .5 at its border
    return M(nt, 'ABSOLUTE', M(nt, 'SUBTRACT', M(nt, 'FRACT', M(nt, 'ADD', M(nt, 'DIVIDE', x, period), phase)), 0.5))
def seti(bs, **kw):
    for k, v in kw.items():
        i = bs.inputs[k.replace('_', ' ')]
        i.default_value = (*v, 1.0) if isinstance(v, (tuple, list)) and len(v) == 3 and i.type == 'RGBA' else v
def mat(name):
    m = bpy.data.materials.new(name); m.use_nodes = True; nt = m.node_tree; return m, nt, nt.nodes['Principled BSDF']
def metal(name, base, rough, var=0.0, brushed=None, coat=0.0, coat_rough=0.05, coat_tint=None, bump=0.0, scale=14.0):
    m, nt, bs = mat(name); seti(bs, Base_Color=base, Metallic=1.0, Roughness=rough)
    if coat: seti(bs, Coat_Weight=coat, Coat_Roughness=coat_rough)
    if coat_tint: seti(bs, Coat_Tint=coat_tint)
    if var or bump:
        tc = node(nt, 'ShaderNodeTexCoord'); mp = node(nt, 'ShaderNodeMapping'); mp.inputs['Scale'].default_value = brushed or (1, 1, 1); nt.links.new(tc.outputs['Object'], mp.inputs[0])
        t = node(nt, 'ShaderNodeTexNoise'); t.inputs['Scale'].default_value = scale; t.inputs['Detail'].default_value = 8.0; nt.links.new(mp.outputs[0], t.inputs['Vector'])
        if var: nt.links.new(M(nt, 'MULTIPLY_ADD', t.outputs[0], var * 2.0, rough - var), bs.inputs['Roughness'])
        if bump:
            b = node(nt, 'ShaderNodeBump'); b.inputs['Strength'].default_value = 1.0; b.inputs['Distance'].default_value = bump; nt.links.new(t.outputs[0], b.inputs['Height']); nt.links.new(b.outputs[0], bs.inputs['Normal'])
    return m
def emis(name, color, strength):
    m = bpy.data.materials.new(name); m.use_nodes = True; nt = m.node_tree; nt.nodes.clear(); o = node(nt, 'ShaderNodeOutputMaterial'); e = node(nt, 'ShaderNodeEmission')
    e.inputs['Color'].default_value = (*color, 1.0); e.inputs['Strength'].default_value = strength; nt.links.new(e.outputs[0], o.inputs[0]); return m, nt, e
def link(ob): bpy.context.scene.collection.objects.link(ob); return ob
def mesh_obj(name, verts, faces, mats, idx=None, smooth=None):
    me = bpy.data.meshes.new(name); me.from_pydata([tuple(v) for v in verts], [], faces)
    for m in mats: me.materials.append(m)
    if idx: me.polygons.foreach_set('material_index', idx)
    if smooth: me.polygons.foreach_set('use_smooth', smooth if isinstance(smooth, list) else [True] * len(me.polygons))
    me.update(); return link(bpy.data.objects.new(name, me))
def round_path(pts, r, seg=18):
    out = [Vector(pts[0])]
    for a, b, c in zip(pts, pts[1:], pts[2:]):
        a, b, c = Vector(a), Vector(b), Vector(c); u, v = (a - b).normalized(), (c - b).normalized(); ang = u.angle(v)
        t = min(r / math.tan(ang / 2), 0.49 * min((a - b).length, (c - b).length)); rr = t * math.tan(ang / 2); m = (u + v).normalized(); ctr = b + m * (rr / math.sin(ang / 2))
        p0, p1 = b + u * t, b + v * t; a0 = math.atan2(*(p0 - ctr).yx); a1 = math.atan2(*(p1 - ctr).yx); d = (a1 - a0 + math.pi) % (2 * math.pi) - math.pi
        out += [ctr + Vector((math.cos(a0 + d * i / seg), math.sin(a0 + d * i / seg))) * rr for i in range(seg + 1)]
    out.append(Vector(pts[-1])); return out
def catmull(pts, k=18):
    out = []; P = [pts[0]] + pts + [pts[-1]]
    for i in range(1, len(P) - 2):
        p0, p1, p2, p3 = [Vector(q) for q in P[i - 1:i + 3]]
        for j in range(k):
            t = j / k; out.append(0.5 * ((2 * p1) + (p2 - p0) * t + (2 * p0 - 5 * p1 + 4 * p2 - p3) * t * t + (3 * p1 - p0 - 3 * p2 + p3) * t ** 3))
    out.append(Vector(pts[-1])); return out
def sweep(name, path, prof, mats, z0, smooth=False):
    "prof = [(out, up, material of the band that ends here)]; the path is in plan, seen from the driver's side"
    n = len(path); V, FC, IX = [], [], []
    for i in range(n):
        t = (path[min(i + 1, n - 1)] - path[max(i - 1, 0)]).normalized(); nr = Vector((t.y, -t.x))
        for (o, z, _) in prof: q = path[i] + nr * o; V.append((q.x, q.y, z0 + z))
    m = len(prof)
    for i in range(n - 1):
        for j in range(m - 1): FC.append([i * m + j, (i + 1) * m + j, (i + 1) * m + j + 1, i * m + j + 1]); IX.append(prof[j + 1][2])
    ob = mesh_obj(name, V, FC, mats, IX, True); md = ob.modifiers.new('e', 'EDGE_SPLIT'); md.split_angle = math.radians(12 if not smooth else 40); return ob
def curve(name, loops, m, extrude, bevel, offset, loc, res=4):
    cu = bpy.data.curves.new(name, 'CURVE'); cu.dimensions = '2D'; cu.fill_mode = 'BOTH'
    for lp in loops:
        sp = cu.splines.new('POLY'); sp.points.add(len(lp) - 1); sp.use_cyclic_u = True
        for i, (x, y) in enumerate(lp): sp.points[i].co = (x, y, 0, 1)
    cu.extrude = extrude * 0.5; cu.bevel_depth = bevel; cu.bevel_resolution = res; cu.offset = offset
    ob = link(bpy.data.objects.new(name, cu)); cu.materials.append(m); ob.rotation_euler = (math.pi / 2, 0, 0); ob.location = (loc[0], loc[1] + extrude * 0.5 + bevel, loc[2]); return ob
def area(name, loc, target, sx, sy, power, color, spread=None):
    li = bpy.data.lights.new(name, 'AREA'); li.shape = 'RECTANGLE'; li.size = sx; li.size_y = sy; li.energy = power; li.color = color
    if spread: li.spread = math.radians(spread)
    ob = link(bpy.data.objects.new(name, li)); ob.location = loc; ob.rotation_euler = (Vector(target) - Vector(loc)).to_track_quat('-Z', 'Y').to_euler(); ob.visible_camera = False; return ob

def build(A):
    G = lambda k, d: A.get(k, d)
    bpy.ops.wm.read_factory_settings(use_empty=True); sc = bpy.context.scene
    NAVY, COOL = tuple(G('navy', (0.012, 0.075, 0.30))), tuple(G('cool', (0.70, 0.86, 1.0)))
    AMB = tuple(G('amber', (1.0, 0.42, 0.05)))
    satin = metal('satin', (0.30, 0.315, 0.345), 0.36, 0.06, brushed=(0.25, 6, 6)); bright = metal('bright', ALU, 0.15, 0.02); dark = metal('dark', (0.085, 0.086, 0.096), 0.36, 0.05)
    well = mat('well'); seti(well[2], Base_Color=(0.002, 0.002, 0.003), Roughness=0.7); well = well[0]
    # ------------------------------------------------------------ the stage: black anodised plates, slots, lacquer
    YL, SIDE = floor_depth(LEDGE_Y), floor_depth(G('side_y', 138.0))
    edge = round_path([(-(700 * .01 * SIDE / D0), SIDE), (-(300 * .01 * YL / D0), YL), ((300 * .01 * YL / D0), YL), ((700 * .01 * SIDE / D0), SIDE)], 1.6, 90)
    m, nt, bs = mat('floor'); x, y, z = pos(nt)
    px, py = G('slot_x', 0.055), G('slot_y', 0.20)                      # slots run away from the driver, so they read as round holes
    ax = M(nt, 'MULTIPLY', tri(nt, x, px), px); ay = M(nt, 'MULTIPLY', tri(nt, y, py), py)
    half, rad = py * G('slot_fill', 0.30), px * G('slot_r', 0.24)
    dy = M(nt, 'MAXIMUM', M(nt, 'SUBTRACT', ay, half - rad), 0.0); d = M(nt, 'SQRT', M(nt, 'ADD', M(nt, 'MULTIPLY', ax, ax), M(nt, 'MULTIPLY', dy, dy)))
    hole = M(nt, 'SUBTRACT', 1.0, sstep(nt, rad * 0.8, rad * 1.15, d))
    PW, PD = G('plate_w', 1.68), 2.40
    sx, sy = M(nt, 'MULTIPLY', tri(nt, x, PW, 0.5), PW), M(nt, 'MULTIPLY', tri(nt, M(nt, 'SUBTRACT', y, YL - 0.30), PD), PD)
    ex, ey = M(nt, 'SUBTRACT', PW * 0.5, sx), M(nt, 'SUBTRACT', PD * 0.5, sy); rim = M(nt, 'MINIMUM', ex, ey)      # distance to the plate's border
    seam = M(nt, 'SUBTRACT', 1.0, sstep(nt, 0.006, 0.012, rim)); cham = M(nt, 'SUBTRACT', 1.0, sstep(nt, 0.008, 0.022, rim))
    hole = M(nt, 'MULTIPLY', hole, sstep(nt, 0.045, 0.055, rim))
    qx = M(nt, 'DIVIDE', x, G('pool_w', 3.2)); qy = M(nt, 'DIVIDE', M(nt, 'SUBTRACT', y, G('pool_yc', 7.4)), G('pool_d', 2.8))
    pool = M(nt, 'EXPONENT', M(nt, 'MULTIPLY', M(nt, 'ADD', M(nt, 'MULTIPLY', qx, qx), M(nt, 'MULTIPLY', qy, qy)), -1.0))
    seti(bs, Metallic=0.0, Specular_IOR_Level=0.4, Coat_Weight=1.0, Coat_Roughness=G('lacquer_rough', 0.05), Coat_IOR=1.5)
    nz = node(nt, 'ShaderNodeTexNoise'); nz.inputs['Scale'].default_value = 3.0; nz.inputs['Detail'].default_value = 9.0
    nt.links.new(M(nt, 'MULTIPLY_ADD', nz.outputs[0], 0.16, 0.42), bs.inputs['Roughness'])
    dk = M(nt, 'MAXIMUM', hole, seam); mx = node(nt, 'ShaderNodeMix', data_type='RGBA'); mx.inputs[6].default_value = (*G('floor_base', (0.115, 0.130, 0.165)), 1); mx.inputs[7].default_value = (0.002, 0.003, 0.004, 1)
    nt.links.new(dk, mx.inputs[0]); nt.links.new(mx.outputs[2], bs.inputs['Base Color']); nt.links.new(M(nt, 'SUBTRACT', 1.0, dk), bs.inputs['Coat Weight'])
    bp = node(nt, 'ShaderNodeBump'); bp.inputs['Strength'].default_value = 1.0; bp.inputs['Distance'].default_value = G('slot_bump', 0.006)
    nt.links.new(M(nt, 'SUBTRACT', 1.0, M(nt, 'MAXIMUM', cham, hole)), bp.inputs['Height']); nt.links.new(bp.outputs[0], bs.inputs['Normal']); nt.links.new(bp.outputs[0], bs.inputs['Coat Normal'])
    gb = G('plate_glow', 0.16); pat = M(nt, 'MULTIPLY', M(nt, 'MULTIPLY_ADD', hole, 1.0 - gb, gb), M(nt, 'MULTIPLY_ADD', seam, -0.75, 1.0)); glr = node(nt, 'ShaderNodeLightPath').outputs['Is Glossy Ray']; pat = M(nt, 'ADD', M(nt, 'MULTIPLY', pat, M(nt, 'SUBTRACT', 1.0, glr)), M(nt, 'MULTIPLY', glr, G('pool_avg', 0.34)))
    e = M(nt, 'MULTIPLY', pat, pool); mu = node(nt, 'ShaderNodeMath', operation='MULTIPLY'); nt.links.new(e, mu.inputs[1]); mu.inputs[0].default_value = 0.0; POOL = mu.inputs[0]
    bs.inputs['Emission Color'].default_value = (1, 1, 1, 1); nt.links.new(mu.outputs[0], bs.inputs['Emission Strength'])
    vs = [Vector((p[0], p[1], -E)) for p in edge] + [Vector((14, SIDE, -E)), Vector((14, 60, -E)), Vector((-14, 60, -E)), Vector((-14, SIDE, -E))]
    mesh_obj('floor', vs, [list(range(len(vs)))], [m])
    # ------------------------------------------------------------ the stage's front: lip, channel, console
    k = YL / 800.0
    prof = [(-0.02, 0, 0), (0, 0, 0), (0, 2.4 * k, 1), (1.4 * k, 3.8 * k, 1), (4.6 * k, 3.8 * k, 1), (6.4 * k, 1.6 * k, 1), (6.8 * k, -1.4 * k, 2), (8.6 * k, -1.8 * k, 2),
            (9.2 * k, -0.6 * k, 1), (10.4 * k, -1.6 * k, 1), (16.0 * k, -8.0 * k, 0), (13.6 * k, -8.8 * k, 3), (14.4 * k, -15.4 * k, 3), (19.6 * k, -16.2 * k, 0), (25.0 * k, -22.6 * k, 0),
            (25.8 * k, -24.8 * k, 4), (23.8 * k, -26.6 * k, 4), (15 * k, -30 * k, 3), (4 * k, -60 * k, 3)]
    lip, ln, lb = mat('lip'); seti(lb, Metallic=1.0, Roughness=0.17); lx, ly, lz = pos(ln)      # the front lip: its light peaks left of the middle and fades along the edge (local px)
    lpx = M(ln, 'DIVIDE', M(ln, 'MULTIPLY', lx, 800.0), ly); lf = 0.055
    for c_, w_, a_ in G('lip_glints', ((-235.0, 125.0, 0.40), (335.0, 85.0, 0.13), (-620.0, 75.0, 0.10), (640.0, 60.0, 0.07))):
        u_ = M(ln, 'DIVIDE', M(ln, 'SUBTRACT', lpx, c_), w_); lf = M(ln, 'MULTIPLY_ADD', M(ln, 'EXPONENT', M(ln, 'MULTIPLY', M(ln, 'MULTIPLY', u_, u_), -1.0)), a_, lf)
    lv = node(ln, 'ShaderNodeVectorMath', operation='SCALE'); lv.inputs[0].default_value = ALU; ln.links.new(lf, lv.inputs['Scale']); ln.links.new(lv.outputs[0], lb.inputs['Base Color'])
    sweep('ledge', edge, prof, [satin, bright, dark, well, lip], -E)
    r = 3.0 * k; pr = [(13.4 * k + r * math.cos(math.pi * (0.5 - i / 14)), -12.0 * k + r * math.sin(math.pi * (0.5 - i / 14)), 0) for i in range(15)]
    pm = mat('pipe'); seti(pm[2], Base_Color=(0.02, 0.024, 0.032), Roughness=0.08, Coat_Weight=1.0, Coat_Roughness=0.02); sweep('pipe', edge, pr, [pm[0]], -E, True)
    # ------------------------------------------------------------ red anodised blades with a light channel
    ano = metal('ano', G('ano', (0.46, 0.010, 0.016)), 0.30, 0.05, brushed=(1, 1, 1), scale=60.0, bump=0.0016); ano_e = metal('ano_edge', G('ano_edge', (0.80, 0.055, 0.06)), 0.13)
    bl = G('blade_lit', 0.0); chan = pm[0].copy(); cb = chan.node_tree.nodes['Principled BSDF']; seti(cb, Roughness=G('chan_rough', 0.42), Coat_Weight=0.0); cb.inputs['Emission Color'].default_value = (1, 1, 1, 1); cn_ = chan.node_tree; lw_ = node(cn_, 'ShaderNodeLayerWeight'); lw_.inputs['Blend'].default_value = 0.5; core = M(cn_, 'MULTIPLY_ADD', M(cn_, 'POWER', M(cn_, 'SUBTRACT', 1.0, lw_.outputs['Facing']), G('core', 2.2)), 0.82, 0.18); bm_ = node(cn_, 'ShaderNodeMath', operation='MULTIPLY'); bm_.inputs[0].default_value = 0.0; cn_.links.new(core, bm_.inputs[1]); cn_.links.new(bm_.outputs[0], cb.inputs['Emission Strength']); BLADE = bm_.inputs[0]
    def blade(side):
        pts = [(716, 47, 6.4), (570, 29, 6.9), (448, 9, 7.6), (390, -20, 8.2), (352, -84, 8.8), (318, -172, 9.4)]
        path = catmull([W(side * a, b, c) for a, b, c in pts], 48); n = len(path); V, FC, IX = [], [], []; w0 = G('blade_w', 0.235)
        pf = [(-1.0, -1.7, 0), (-1.0, -0.05, 0), (-0.96, 0.10, 1), (-0.70, 0.40, 1), (-0.44, 0.42, 0), (-0.38, 0.32, 1), (-0.34, 0.10, 3)] + [(-0.34 + 0.68 * i_ / 16, 0.10 + 0.24 * math.sin(math.pi * i_ / 16), 2) for i_ in range(1, 17)] + [(0.38, 0.32, 3), (0.44, 0.42, 1), (0.70, 0.40, 0), (0.96, 0.10, 1), (1.0, -0.05, 1), (1.0, -1.7, 0)]
        for i, p in enumerate(path):
            t = (path[min(i + 1, n - 1)] - path[max(i - 1, 0)]).normalized(); f = Vector((0, -1, 0)); s_ = t.cross(f).normalized(); f = s_.cross(t).normalized()
            if s_.z < 0: s_ = -s_
            if f.y > 0: f = -f
            u = i / (n - 1); w = w0 * (1.0 - 0.30 * u) * (1.0 if u < 0.62 else max(0.02, 1 - ((u - 0.62) / 0.38) ** 1.4))
            for (a, b, _) in pf: V.append(p + s_ * (a * w * 0.5) + f * (b * w * 0.5))
        q = len(pf)
        for i in range(n - 1):
            for j in range(q - 1): FC.append([i * q + j, i * q + j + 1, (i + 1) * q + j + 1, (i + 1) * q + j]); IX.append(pf[j + 1][2])
        ob = mesh_obj('blade%+d' % side, V, FC, [ano, ano_e, chan, well], IX, True); md = ob.modifiers.new('e', 'EDGE_SPLIT'); md.split_angle = math.radians(12)
    if G('blades', True): blade(1); blade(-1)
    # ------------------------------------------------------------ the numeral
    GL = json.load(open(G('glyphs', ''), encoding='utf-8'))['glyphs']; g0, CAP, gz, BV = G('glyph', '4'), G('cap', 1.96), -(FOOT_Y - VPY) * 0.01, G('bevel', 0.080)
    FACE = None
    if g0:
        z_ = np.load(G('solid', '') + '/g_' + g0 + '.npz'); gx = G('gear_x', 0.0); SK = CAP / 1.96
        V, Fq, Mi = z_['V'], z_['F'], z_['M']; top = float(V[:, 2].max()); rim_y = D0 + top * 0.01
        body = metal('body', tuple(G('body_col', (0.42, 0.44, 0.48))), 0.30, 0.05, brushed=(6, 0.4, 1), scale=10.0); chis = metal('chisel', tuple(G('chisel_col', (0.62, 0.65, 0.70))), G('chisel_rough', 0.24), 0.04, brushed=(1, 1, 1), scale=30.0)
        fm, fnt, fbs = mat('face'); ox, oy, oz = pos(fnt); g = sstep(fnt, gz, gz + CAP, oz); ft, fb = G('face_top', 0.86), G('face_bot', 0.40)
        seti(fbs, Base_Color=(0.78, 0.80, 0.84), Roughness=0.42, Coat_Weight=0.5, Coat_Roughness=0.12)
        fbs.inputs['Emission Color'].default_value = (1, 1, 1, 1); fu = node(fnt, 'ShaderNodeMath', operation='MULTIPLY'); fu.inputs[0].default_value = 0.0; FACE = fu.inputs[0]; lv0 = M(fnt, 'MULTIPLY_ADD', g, ft - fb, fb)
        try:            # brushed metal: a fine level grain and two soft window lights across the front (local px round the numeral)
            kgr = G('face_grain', 0.045)
            if kgr > 0:
                px, up = M(fnt, 'MULTIPLY', M(fnt, 'SUBTRACT', ox, gx), 100.0), M(fnt, 'MULTIPLY_ADD', oz, 100.0, -VPY); gr = None
                for fy, fx, am_, sd in ((1.4, 83.0, 1.0, 3.7), (0.7, 42.0, 0.6, 11.3), (2.8, 160.0, 0.36, 23.9)):
                    cb = node(fnt, 'ShaderNodeCombineXYZ'); fnt.links.new(M(fnt, 'DIVIDE', px, fx), cb.inputs[0]); cb.inputs[1].default_value = sd; fnt.links.new(M(fnt, 'DIVIDE', up, fy), cb.inputs[2])
                    tn = node(fnt, 'ShaderNodeTexNoise'); tn.inputs['Scale'].default_value = 1.0; tn.inputs['Detail'].default_value = 0.0; fnt.links.new(cb.outputs[0], tn.inputs['Vector'])
                    q = M(fnt, 'MULTIPLY', M(fnt, 'SUBTRACT', tn.outputs[0], 0.5), am_ / 0.13 / 1.22); gr = q if gr is None else M(fnt, 'ADD', gr, q)
                gn = M(fnt, 'MULTIPLY_ADD', gr, kgr, 1.0); ss = M(fnt, 'MULTIPLY_ADD', px, 0.45, up)
                def bell(c_, w_): u_ = M(fnt, 'DIVIDE', M(fnt, 'SUBTRACT', ss, c_), w_); return M(fnt, 'EXPONENT', M(fnt, 'MULTIPLY', M(fnt, 'MULTIPLY', u_, u_), -1.0))
                bd = M(fnt, 'MULTIPLY_ADD', bell(-2.0, 20.0), 0.45, bell(95.0, 46.0)); lv1 = M(fnt, 'MULTIPLY', lv0, M(fnt, 'MULTIPLY', M(fnt, 'MULTIPLY_ADD', bd, G('face_w1', 0.36), G('face_w0', 0.74)), gn))
                vm = node(fnt, 'ShaderNodeVectorMath', operation='SCALE'); vm.inputs[0].default_value = (0.78, 0.80, 0.84); fnt.links.new(gn, vm.inputs['Scale']); fnt.links.new(vm.outputs[0], fbs.inputs['Base Color']); lv0 = lv1
        except Exception as ex: print('Error in the face grain, plain face used:', ex)
        fnt.links.new(lv0, fu.inputs[1]); fnt.links.new(fu.outputs[0], fbs.inputs['Emission Strength'])
        co = np.column_stack([V[:, 0] * 0.01 * SK + gx, D0 + (top - V[:, 2]) * 0.01, V[:, 1] * 0.01 * SK + gz]).astype(np.float32)
        me = bpy.data.meshes.new('gear'); me.vertices.add(len(co)); me.vertices.foreach_set('co', co.ravel()); nf = len(Fq); me.loops.add(nf * 4); me.loops.foreach_set('vertex_index', Fq.ravel()); me.polygons.add(nf); me.polygons.foreach_set('loop_start', np.arange(nf, dtype=np.int32) * 4); me.polygons.foreach_set('loop_total', np.full(nf, 4, np.int32))
        me.materials.append(chis); me.materials.append(fm); me.polygons.foreach_set('material_index', Mi); me.polygons.foreach_set('use_smooth', np.ones(nf, bool)); me.update(calc_edges=True); me.validate(); link(bpy.data.objects.new('gear', me))
        for li in range(int(z_['loops'])):
            lp = z_['l%d' % li]; n = len(lp); th = G('thick', 0.55); VV = [(p[0] * 0.01 * SK + gx, rim_y + q, p[1] * 0.01 * SK + gz) for p in lp for q in (0.0, th)]
            ob = mesh_obj('gear_wall%d' % li, VV, [[2 * i, 2 * i + 1, 2 * ((i + 1) % n) + 1, 2 * ((i + 1) % n)] for i in range(n)], [body], None, True); mod = ob.modifiers.new('e', 'EDGE_SPLIT'); mod.split_angle = math.radians(25)
    # ------------------------------------------------------------ the glass crescents
    CRES = []
    def crescent(side, glow):
        ch, sg = G('cres_h', 0.84), G('cres_w', 0.64); R = (ch * ch + sg * sg) / (2 * sg); a = math.asin(min(1.0, ch / R)); cx = R - sg; f = 1 if side < 0 else -1
        lp = [((cx - R * math.cos(t)) * f, R * math.sin(t)) for t in [(-a + 2 * a * i / 60) for i in range(61)]] + [(-0.12 * math.cos(math.pi * (i / 18 - 0.5)) * f, ch * (1 - 2 * i / 18)) for i in range(1, 18)]
        m, nt, bs = mat('glass%+d' % side); seti(bs, Base_Color=G('glass_tint', (0.50, 0.68, 0.95)), Roughness=0.01, IOR=1.52, Transmission_Weight=1.0)
        ox, oy, oz = obj(nt); dx = M(nt, 'SUBTRACT', ox, cx * f); rr = M(nt, 'DIVIDE', M(nt, 'SQRT', M(nt, 'ADD', M(nt, 'MULTIPLY', dx, dx), M(nt, 'MULTIPLY', oy, oy))), R)
        lv = M(nt, 'MULTIPLY', M(nt, 'POWER', rr, G('cres_pow', 24.0)), M(nt, 'ADD', 0.30, M(nt, 'MULTIPLY', sstep(nt, ch * 0.8, -ch, oy), 0.70)))
        lv = M(nt, 'ADD', lv, G('cres_fill', 0.003)); gu = node(nt, 'ShaderNodeMath', operation='MULTIPLY'); gu.inputs[0].default_value = 0.0; nt.links.new(lv, gu.inputs[1]); CRES.append(gu.inputs[0])
        bs.inputs['Emission Color'].default_value = (1, 1, 1, 1); nt.links.new(gu.outputs[0], bs.inputs['Emission Strength'])
        curve('cres%+d' % side, [lp], m, 0.24, 0.055, -0.055, (side * G('cres_x', 1.60), D0 + 0.05, -(G('cres_y', -72.0) - VPY) * 0.01), 6)
    if G('crescents', True): crescent(1, G('glow_next', 0.22)); crescent(-1, G('glow_prev', 0.22))
    # ------------------------------------------------------------ the ring of nine glass blocks
    RING = []
    def ring(cx, cy, ro, ri, n=9, gap=62.0, sep=5.0):
        m = mat('ringglass'); seti(m[2], Base_Color=(0.012, 0.017, 0.030), Roughness=0.20, Coat_Weight=1.0, Coat_Roughness=0.03); m[2].inputs['Emission Color'].default_value = (1, 1, 1, 1); m[2].inputs['Emission Strength'].default_value = 0.0; RING.append(m[2].inputs['Emission Strength']); m = m[0]; rm = metal('ringrim', ALU, 0.16); q = 0.01; span = (360.0 - gap - sep * (n - 1)) / n
        for i in range(n):
            s0 = math.radians(270.0 - gap / 2.0 - i * (span + sep)); s1 = s0 - math.radians(span)
            for (r0, r1, mm, th, zf, b) in ((ri + 2.2, ro, m, 0.10, 0.0, 0.014),):
                st = 16; lp = [(r1 * math.cos(s0 + (s1 - s0) * j / st) * q, r1 * math.sin(s0 + (s1 - s0) * j / st) * q) for j in range(st + 1)] + [(r0 * math.cos(s1 + (s0 - s1) * j / st) * q, r0 * math.sin(s1 + (s0 - s1) * j / st) * q) for j in range(st + 1)]
                curve('rg', [lp], mm, th, b, -b, (cx * q, D0 + zf, -(cy - VPY) * q), 3)
    if G('ring', True): ring(*G('ring_geo', (512, -88, 84, 68)))
    # ------------------------------------------------------------ the ceiling: light channels between machined fins
    LINE, YC = G('line', -232.0), G('ceil_depth', 8.6); CZ = -(LINE - VPY) * 0.01 * YC / D0; CN = F * CZ / (308.0 + VPY); SX = lambda q: q * 0.01 * YC / D0
    N, KX, X0, X1 = int(G('channels', 60)), 1.3, -590.0, 590.0
    rx = lambda r: X0 + (X1 - X0) * (math.exp(KX * r) - 1) / (math.exp(KX) - 1)
    m, nt, e = emis('diffuser', (1, 1, 1), 1.0); x, y, z = pos(nt); fall = M(nt, 'POWER', sstep(nt, CN, YC, y), G('fall', 1.25))
    lp_ = node(nt, 'ShaderNodeLightPath'); mul = node(nt, 'ShaderNodeMath', operation='MULTIPLY'); mul.inputs[0].default_value = 0.0
    nt.links.new(mul.outputs[0], e.inputs['Strength']); nt.links.new(fall, mul.inputs[1]); sc['ceil'] = 1; CEIL = mul.inputs[0]
    fin, fin_e = metal('fin', (0.085, 0.086, 0.096), 0.38, 0.05, brushed=(8, 0.2, 1)), metal('fin_edge', ALU, 0.20)
    V, FC, IX = [], [], []; DV, DF = [], []; h = 0.030
    cut = [SX(rx(i / N)) for i in range(N + 1)]
    ext = [cut[0] - (cut[1] - cut[0]) * i for i in range(int((720 - 590) / (cut[1] - cut[0]) * 0.0109) + 3, 0, -1)] + cut + [cut[-1] + (cut[-1] - cut[-2]) * i for i in range(1, 8)]
    for i, c in enumerate(ext):         # a fin stands on each border between two channels
        p = min(ext[min(i + 1, len(ext) - 1)] - c if i + 1 < len(ext) else 9, c - ext[i - 1] if i else 9); hw = p * G('fin_w', 0.19)
        fp = [(-hw, 0.012, 0), (-hw, -h * 0.5, 0), (-hw * 0.6, -h, 1), (hw * 0.6, -h, 0), (hw, -h * 0.5, 1), (hw, 0.012, 0)]; b0 = len(V); lean = G('lean', 1.0) / CZ
        for Y in (CN - 0.5, YC):
            for (a_, b_, _) in fp: V.append(((c + a_) * (1 + lean * (b_ + h)), Y, CZ + b_))
        for j in range(5): FC.append([b0 + j, b0 + j + 1, b0 + 7 + j, b0 + 6 + j]); IX.append(fp[j + 1][2])
    ob = mesh_obj('fins', V, FC, [fin, fin_e], IX); ob.visible_shadow = False
    LN = 1 + G('lean', 1.0) / CZ * (h + 0.012)
    ob = mesh_obj('diffuser', [(ext[0] * LN, CN - 0.5, CZ + 0.012), (ext[-1] * LN, CN - 0.5, CZ + 0.012), (ext[-1] * LN, YC, CZ + 0.012), (ext[0] * LN, YC, CZ + 0.012)], [[0, 1, 2, 3]], [m]); ob.visible_shadow = False
    ob = mesh_obj('blind', [(-9, CN - 0.5, CZ + 0.020), (9, CN - 0.5, CZ + 0.020), (9, YC, CZ + 0.020), (-9, YC, CZ + 0.020)], [[0, 1, 2, 3]], [well]); ob.visible_shadow = False
    # the header the scale is cut into
    hb = [(0.0, 0.06, 0), (0.0, -0.050, 0), (0.012, -0.066, 1), (0.05, -0.075, 1), (0.10, -0.060, 0)]
    V = [(sx_, YC + a, CZ + b) for sx_ in (-9, 9) for (a, b, _) in hb]; ob = mesh_obj('header', V, [[j, j + 1, 6 + j, 5 + j] for j in range(4)], [satin, bright], [hb[j + 1][2] for j in range(4)]); ob.visible_shadow = False
    # ------------------------------------------------------------ side walls: dark ribbed panels
    if G('walls', True):
        rib, rib_e = metal('panel', G('panel', (0.060, 0.063, 0.074)), 0.40, 0.05, brushed=(1, 0.15, 6), scale=7.0), metal('panel_edge', G('panel_edge', (0.10, 0.105, 0.12)), 0.34); XW = 7.45
        for s in (-1, 1):
            V, FC, IX = [], [], []; Y = G('panel_y0', 0.5); st = G('panel_len', 60.0); q = 0.020
            while Y < 24:
                b0 = len(V); wp = [(0.0, 0.0, 0), (0.0, 0.10 - q, 0), (q, 0.10, 1), (st - 0.055 - q, 0.10, 0), (st - 0.055, 0.10 - q, 1), (st - 0.055, 0.0, 2), (st, 0.0, 2)]
                for zz in (-E, CZ):
                    for (a, b, _) in wp: V.append((s * (XW - b), Y + a, zz))
                for j in range(6): FC.append([b0 + j, b0 + j + 1, b0 + 8 + j, b0 + 7 + j]); IX.append(wp[j + 1][2])
                Y += st
            mesh_obj('wall%+d' % s, V, FC, [rib, rib_e, well], IX)
    # ------------------------------------------------------------ two glass rods for boost, in machined collars
    if G('rods', True):
        rg = mat('rodglass'); seti(rg[2], Base_Color=(0.020, 0.021, 0.026), Roughness=0.10, Coat_Weight=1.0, Coat_Roughness=0.02); rcol = metal('collar', ALU, 0.17)
        for s in (-1, 1):
            for (a, b, rad_, mm) in ((56.0, 118.0, 4.1, rg[0]), (51.5, 57.0, 5.9, rcol), (117.0, 121.5, 5.5, rcol)):
                bpy.ops.mesh.primitive_cylinder_add(vertices=48, radius=rad_ * 0.01, depth=(b - a) * 0.01, location=((-505 + s * (a + b) / 2) * 0.01, D0, -(G('rod_y', -94.0) - VPY) * 0.01), rotation=(0, math.pi / 2, 0)); o_ = bpy.context.object; o_.data.materials.append(mm)
                for f_ in o_.data.polygons: f_.use_smooth = len(f_.vertices) == 4
                bv = o_.modifiers.new('b', 'BEVEL'); bv.width = 0.008; bv.segments = 3; bv.limit_method = 'ANGLE'
    # ------------------------------------------------------------ light
    SEG = []
    for i in range(12):
        a_, b_ = SX(rx(i / 12)), SX(rx((i + 1) / 12)); w = b_ - a_
        SEG.append(area('seg%02d' % (i + 1), ((a_ + b_) / 2, (CN + YC) / 2 + G('seg_back', 0.35), CZ - 0.05), ((a_ + b_) / 2 * 0.86, (CN + YC) / 2 + 0.2, -9), w * G('seg_widen', 1.0), (YC - CN) * 0.8, G('seg_w', 26.0), (1, 1, 1)))
    AMBL = []; HEAD = {}
    for r_ in G('heads', []):
        hxx = SX(rx(r_)); HEAD['head%04d' % round(r_ * 1000)] = [area('head', (hxx, YC + G('head_back', 0.7), CZ - 0.06), (hxx * 0.25, D0 - 0.6, -E * 0.6), G('head_size', 0.42), 0.28, G('head_w', 60.0), (1, 1, 1))]
    am = G('amb', 1.0)
    if am > 0:       # four large soft sources round the hall and a strip, so every rolled edge finds a light
        AMBL = [area('left', (-13, 1, 5), (0, 8, 0), 9, 6, 300 * am, (0.82, 0.91, 1.0)), area('right', (13, 1, 5), (0, 8, 0), 9, 6, 220 * am, (0.82, 0.91, 1.0)),
                area('front', (-2, -7, 5.5), (0, 8, 0), 12, 2.5, 200 * am, (0.92, 0.96, 1.0)), area('top', (0, 7, 11), (0, 7.5, 0), 12, 5, 220 * am, (0.86, 0.93, 1.0)),
                area('strip', (-6, 2.5, 6.0), (0, 7, 0), 7, 0.25, 90 * am, (1.0, 0.98, 0.95))]
    if G('haze', 0.0) > 0:
        bpy.ops.mesh.primitive_cube_add(size=1, location=(0, 8.2, 0.55)); hz = bpy.context.object; hz.scale = (15, 5.0, 3.0); hm = bpy.data.materials.new('haze'); hm.use_nodes = True; nt = hm.node_tree; nt.nodes.clear()
        o = node(nt, 'ShaderNodeOutputMaterial'); v = node(nt, 'ShaderNodeVolumeScatter'); v.inputs['Density'].default_value = G('haze', 0.0); v.inputs['Anisotropy'].default_value = 0.3; nt.links.new(v.outputs[0], o.inputs['Volume']); hz.data.materials.append(hm)
    w = bpy.data.worlds.new('w'); sc.world = w; w.use_nodes = True; w.node_tree.nodes['Background'].inputs['Color'].default_value = (0, 0, 0, 1)
    # ------------------------------------------------------------ camera and render
    cam = bpy.data.cameras.new('c'); cam.sensor_fit = 'HORIZONTAL'; cam.sensor_width = 36.0; cam.lens = 36.0 * F / FW; cam.shift_y = -((FY + FH / 2) - VPY) / FW; cam.clip_end = 200
    co = link(bpy.data.objects.new('c', cam)); co.rotation_euler = (math.pi / 2, 0, 0); sc.camera = co
    SC = G('scale', 1.0); r = sc.render; r.engine = 'CYCLES'; r.resolution_x = int(FW * SC); r.resolution_y = int(FH * SC); r.resolution_percentage = 100
    r.image_settings.file_format = 'PNG'; r.image_settings.color_mode = 'RGB'; r.image_settings.color_depth = '16'; r.use_persistent_data = False
    if G('crop', None):
        cx, cy, cw, chh = A['crop']; r.use_border = True; r.use_crop_to_border = True; r.border_min_x = (cx - FX) / FW; r.border_max_x = (cx + cw - FX) / FW; r.border_max_y = 1 - (cy - FY) / FH; r.border_min_y = 1 - (cy + chh - FY) / FH
    sc.view_settings.view_transform = 'Standard'; sc.view_settings.look = 'None'; sc.view_settings.exposure = G('exposure', 0.0)
    c = sc.cycles; c.samples = int(G('samples', 64)); c.use_denoising = True; c.max_bounces = 10; c.transmission_bounces = 10; c.sample_clamp_indirect = 6.0; c.caustics_reflective = False; c.caustics_refractive = False
    if G('cpu', False): r.threads_mode = 'FIXED'; r.threads = 6
    try:
        if G('cpu', False): raise RuntimeError('cpu preview')
        pr = bpy.context.preferences.addons['cycles'].preferences; pr.compute_device_type = 'OPTIX'; pr.get_devices()
        for d in pr.devices: d.use = d.type == 'OPTIX'
        c.device = 'GPU'; c.denoiser = 'OPTIX'
    except Exception as ex: print('gpu', ex)
    r.use_persistent_data = True
    SW = {'pool': POOL, **({'face': FACE} if FACE else {}), 'blade': BLADE, 'next': CRES[0], 'prev': CRES[1], 'ceil': CEIL, **({'ring': RING[0]} if RING else {})}; UP = {'pool': G('pool', 3.0)}
    names = {'amb': AMBL, 'all': SEG, **HEAD, **{'seg%02d' % (i + 1): [l] for i, l in enumerate(SEG)}}; every = AMBL + SEG + [l[0] for l in HEAD.values()]
    blk = bpy.data.materials.new('black'); blk.use_nodes = True; blk.node_tree.nodes['Principled BSDF'].inputs['Base Color'].default_value = (0, 0, 0, 1); blk.node_tree.nodes['Principled BSDF'].inputs['Specular IOR Level'].default_value = 0.0
    wn = w.node_tree; vs_ = node(wn, 'ShaderNodeVolumeScatter'); vs_.inputs['Density'].default_value = G('haze_d', 0.045); vs_.inputs['Anisotropy'].default_value = 0.35; wo = [n for n in wn.nodes if n.type == 'OUTPUT_WORLD'][0]
    for p in A['passes']:
        if os.path.exists(A['out'] + '_' + p + '.png'): continue        # a run that was stopped goes on where it was
        shaft = p.startswith('shaft'); key = 'all' if p == 'shaftall' else 'head' + p[5:] if shaft else p
        for l in every: l.hide_render = l not in names.get(key, [])
        for k_, inp in SW.items(): inp.default_value = UP.get(k_, 1.0) if k_ == p else 0.0
        bpy.context.view_layer.material_override = blk if shaft else None
        if shaft and not wo.inputs['Volume'].links: wn.links.new(vs_.outputs[0], wo.inputs['Volume'])
        if not shaft and wo.inputs['Volume'].links: wn.links.remove(wo.inputs['Volume'].links[0])
        for l in HEAD.get(key, []): l.data.spread = math.radians(G('shaft_spread', 46.0) if shaft else 180.0)
        sc.view_settings.exposure = A.get('stops', {}).get(p, 0.0)
        ks = SC * (0.5 if p[:3] in ('seg', 'hea') and SC > 1 else 0.5 / SC if shaft else 1.0) if not G('crop', None) else SC; r.resolution_x = int(round(FW * ks)); r.resolution_y = int(round(FH * ks)); c.samples = int(G('samples', 64) * (2 if shaft else 1))
        fp = A['out'] + '_' + p; r.filepath = fp + '.tmp.png'; t = time.time(); bpy.ops.render.render(write_still=True); os.replace(fp + '.tmp.png', fp + '.png'); print('SAVED %s.png %.1f s' % (os.path.basename(fp), time.time() - t), flush=True)
import time
for j in SPEC['jobs']:
    if all(os.path.exists(j['out'] + '_' + p + '.png') for p in j['passes']): print('have', os.path.basename(j['out'])); continue
    t = time.time(); build({**SPEC.get('base', {}), **j}); print('TOOK %.1f s' % (time.time() - t))
