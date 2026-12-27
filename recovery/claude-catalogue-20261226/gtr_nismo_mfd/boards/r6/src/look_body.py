import numpy as np
sc = reset()
gpu_cycles(sc, samples=ARGS['samples'], denoise=False, bounces=6)
sc.render.film_transparent = True
view(sc, 'Standard')
S = float(ARGS['scale'])

# ---- geometry: a cross-section z(d) swept round an outline; d = px inward from the outer edge ----
def rows_of(segs, step=0.12):
    # segs: list of dicts; line: (d0,z0,d1,z1,mat) ; bead: (dc,half,zb,h,mat)
    out = []
    for s in segs:
        if s[0] == 'line':
            _, d0, z0, d1, z1, m = s
            n = max(2, int(math.hypot(d1 - d0, z1 - z0) / step) + 1)
            for i in range(n):
                t = i / (n - 1)
                out.append((d0 + (d1 - d0) * t, z0 + (z1 - z0) * t, m))
        else:
            _, dc, half, zb, h, m = s
            n = max(9, int(math.pi * half / step) + 1)
            for i in range(n):
                a = math.pi * (1.0 - i / (n - 1))
                out.append((dc + half * math.cos(a), zb + h * math.sin(a), m))
    clean = [out[0]]
    for r in out[1:]:
        if abs(r[0] - clean[-1][0]) + abs(r[1] - clean[-1][1]) > 1e-5:
            clean.append(r)
        else:
            clean[-1] = (clean[-1][0], clean[-1][1], r[2])
    return clean

def sweep(name, kind, W, H, R0, rows, mats, segs):
    pts = []
    for (d, z, _) in rows:
        if kind == 'ring':
            r = W * 0.5 - d
            n = segs * 4
            a = np.arange(n) * (2 * math.pi / n)
            xy = np.stack([np.cos(a) * r, np.sin(a) * r], 1)
        else:
            r = max(R0 - d, 0.05)
            cx, cy = W * 0.5 - R0, H * 0.5 - R0
            xy = []
            for (sx, sy, a0) in ((1, 1, 0.0), (-1, 1, 90.0), (-1, -1, 180.0), (1, -1, 270.0)):
                a = np.radians(a0 + 90.0 * np.arange(segs + 1) / segs)
                xy.append(np.stack([sx * cx + r * np.cos(a), sy * cy + r * np.sin(a)], 1))
            xy = np.concatenate(xy)
            n = len(xy)
        pts.append(np.concatenate([xy, np.full((n, 1), z)], 1))
    V = np.concatenate(pts)
    k = len(rows)
    i = np.arange(n)
    j = (i + 1) % n
    F = []
    M = []
    for q in range(k - 1):
        F.append(np.stack([q * n + i, q * n + j, (q + 1) * n + j, (q + 1) * n + i], 1))
        M.append(np.full(n, rows[q][2]))
    F = np.concatenate(F); M = np.concatenate(M)
    me = bpy.data.meshes.new(name)
    me.vertices.add(len(V)); me.vertices.foreach_set('co', V.astype(np.float32).ravel())
    me.loops.add(F.size); me.loops.foreach_set('vertex_index', F.astype(np.int32).ravel())
    me.polygons.add(len(F)); me.polygons.foreach_set('loop_start', np.arange(0, F.size, 4, dtype=np.int32))
    me.polygons.foreach_set('material_index', M.astype(np.int32))
    me.polygons.foreach_set('use_smooth', np.ones(len(F), dtype=bool))
    me.update(calc_edges=True); me.validate()
    ob = bpy.data.objects.new(name, me); link(ob)
    for m in mats:
        me.materials.append(m)
    return ob

# ---- materials ----
def metal(name, base, rough, grain=0.0, gsize=1.2, coat=0.0):
    m, NT = new_mat(name)
    out = node(NT, 'ShaderNodeOutputMaterial')
    b = node(NT, 'ShaderNodeBsdfPrincipled')
    b.inputs['Base Color'].default_value = (*base, 1.0)
    b.inputs['Metallic'].default_value = 1.0
    b.inputs['Roughness'].default_value = rough
    if grain > 0:
        tc = node(NT, 'ShaderNodeTexCoord')
        nz = node(NT, 'ShaderNodeTexNoise')
        nz.inputs['Scale'].default_value = 1.0 / gsize
        nz.inputs['Detail'].default_value = 2.0
        lk(NT, tc.outputs['Object'], nz.inputs['Vector'])
        bp = node(NT, 'ShaderNodeBump')
        bp.inputs['Strength'].default_value = 1.0
        bp.inputs['Distance'].default_value = grain
        lk(NT, nz.outputs[0], bp.inputs['Height'])
        lk(NT, bp.outputs['Normal'], b.inputs['Normal'])
    lk(NT, b.outputs['BSDF'], out.inputs['Surface'])
    return m

def dull(name, base, rough, spec=0.5):
    m, NT = new_mat(name)
    out = node(NT, 'ShaderNodeOutputMaterial')
    b = node(NT, 'ShaderNodeBsdfPrincipled')
    b.inputs['Base Color'].default_value = (*base, 1.0)
    b.inputs['Roughness'].default_value = rough
    b.inputs['Specular IOR Level'].default_value = spec
    lk(NT, b.outputs['BSDF'], out.inputs['Surface'])
    return m

BLACK = dull('black', (0.004, 0.004, 0.005), 0.6, 0.1)
LIP = metal('lip', (0.913, 0.922, 0.924), 0.13)
DCHR = metal('dark_chrome', (0.30, 0.30, 0.32), 0.12)
CAP = dull('cap', (0.030, 0.026, 0.025), 0.42, 0.5)

def ring_rows(rim, tilt, lip=4.5, ro=2.0):
    # satin cone rising to the inner lip, a groove, two polished beads, the wall
    t = math.tan(math.radians(tilt))
    f1 = rim - lip - 1.1
    zi = 6.0
    z0 = zi - (f1 - ro) * t
    hb = lip / 4.0
    return rows_of([
        ('line', 0.0, z0 - 9.0, 0.02, z0 - ro, 2),
        *[('line', ro * (1 - math.cos(a0)), z0 - ro + ro * math.sin(a0), ro * (1 - math.cos(a1)), z0 - ro + ro * math.sin(a1), 0)
          for a0, a1 in [(math.radians(9 * k), math.radians(9 * (k + 1))) for k in range(10)]],
        ('line', ro, z0, f1, zi, 0),
        ('line', f1, zi, f1 + 0.12, zi - 2.2, 2),
        ('line', f1 + 0.12, zi - 2.2, f1 + 1.0, zi - 2.2, 2),
        ('line', f1 + 1.0, zi - 2.2, f1 + 1.1, zi - 0.3, 1),
        ('bead', f1 + 1.1 + hb, hb, zi - 0.3, hb * 1.05, 1),
        ('bead', f1 + 1.1 + 3 * hb, hb, zi - 0.5, hb * 1.0, 1),
        ('line', rim, zi - 0.5, rim + 0.05, zi - 14.0, 2),
    ])

def mfm_rows(w=21.5):
    return rows_of([
        ('line', 0.0, -10.0, 0.02, -1.2, 0),
        ('bead', 0.9, 0.9, -1.2, 0.9, 0),
        ('line', 1.2, -0.35, 5.6, 4.0, 0),
        ('bead', 6.5, 1.0, 4.0, 1.0, 0),
        ('line', 7.5, 4.0, 8.9, 3.9, 0),
        ('bead', 9.9, 1.05, 3.9, 1.05, 0),
        ('line', 10.9, 3.9, w - 0.1, -4.5, 0),
        ('line', w - 0.1, -4.5, w, -16.0, 1),
    ])

def hub_rows():
    # R = 29: chrome ring, black gap, satin cap with a thin polished edge
    return rows_of([
        ('line', 0.0, -4.0, 0.02, 0.0, 0),
        ('bead', 2.35, 2.33, 0.0, 2.2, 0),
        ('line', 4.7, 0.0, 4.75, -5.0, 1),
        ('line', 4.75, -5.0, 8.3, -5.0, 1),
        ('line', 8.3, -5.0, 8.35, 2.4, 1),
        ('line', 8.35, 2.4, 9.2, 3.1, 0),
        ('line', 9.2, 3.1, 28.9, 4.2, 2),
    ])

def flat_world(strength):
    w = bpy.data.worlds.new('flat'); sc.world = w
    w.use_nodes = True
    nt = w.node_tree; nt.nodes.clear()
    o = node(nt, 'ShaderNodeOutputWorld'); b = node(nt, 'ShaderNodeBackground')
    b.inputs['Color'].default_value = (strength, strength, strength, 1.0)
    lk(nt, b.outputs[0], o.inputs['Surface'])

def at(az, el, d):
    a, e = math.radians(az), math.radians(el)
    return (math.cos(a) * math.cos(e) * d, -math.sin(a) * math.cos(e) * d, math.sin(e) * d)

def light(spec):
    kind = spec['kind']
    objs = []
    flat_world(0.0)
    if kind == 'soft':
        d = 1500.0
        size = spec['size']
        L = spec.get('rad', 1.0)          # radiance; energy = L * pi * area (one sided area light)
        sy = spec.get('size_y', size)
        objs.append(area_light('l', at(spec['az'], spec['el'], d), (0, 0, 0), size, L * math.pi * size * sy, size_y=sy))
    elif kind == 'halo':
        # a thin emissive hoop all round, seen by the metal only
        d = 1500.0
        e = math.radians(spec['el'])
        bpy.ops.mesh.primitive_torus_add(major_radius=d * math.cos(e), minor_radius=spec['tube'], major_segments=256,
                                         minor_segments=12, location=(0, 0, d * math.sin(e)))
        ob = bpy.context.active_object
        m, nt = new_mat('halo')
        o = node(nt, 'ShaderNodeOutputMaterial'); em = node(nt, 'ShaderNodeEmission')
        em.inputs['Strength'].default_value = 1.0
        lk(nt, em.outputs[0], o.inputs['Surface'])
        ob.data.materials.append(m)
        ob.visible_camera = False
        objs.append(ob)
    elif kind == 'hdri':
        studio_world(sc, strength=1.0, rotation=math.radians(spec.get('rot', 0.0)), visible=False)
    elif kind == 'flat':
        flat_world(1.0)
    return objs

def grab(path):
    img = bpy.data.images.load(path)
    w, h = img.size
    a = np.empty(w * h * 4, dtype=np.float32); img.pixels.foreach_get(a)
    a = a.reshape(h, w, 4)[::-1]
    np.save(path[:-4] + '.npy', a.astype(np.float32))
    bpy.data.images.remove(img)
    os.remove(path)

cam = None
for part in ARGS['parts']:
    k = part['kind']
    W, H = part['w'], part['h']
    span_x, span_y = W + 12.0, H + 12.0
    resolution(sc, round(span_x * S), round(span_y * S))
    if cam:
        bpy.data.objects.remove(cam, do_unlink=True)
    cam = ortho_cam(sc, span_x, z=900.0, clip_end=2000.0)
    if k == 'ring':
        sat = metal('satin', (0.86, 0.87, 0.88), part['rough'], grain=part['grain'], gsize=part['gsize'])
        ob = sweep('ring', 'ring', W, H, 0, ring_rows(part['rim'], part['tilt'], part.get('lip', 4.5)), [sat, LIP, BLACK], 192)
    elif k == 'mfm':
        ob = sweep('mfm', 'rrect', W, H, 31.0, mfm_rows(), [DCHR, BLACK], 48)
    else:
        ob = sweep('hub', 'ring', W, H, 0, hub_rows(), [LIP, BLACK, CAP], 64)
    for spec in part.get('lights', ARGS['lights']):
        ls = light(spec)
        p = os.path.join(OUT, '%s_%s.exr' % (part['stem'], spec['name']))
        save(sc, p, exr=True)
        grab(p)
        for o in ls:
            bpy.data.objects.remove(o, do_unlink=True)
    bpy.data.objects.remove(ob, do_unlink=True)
done()
