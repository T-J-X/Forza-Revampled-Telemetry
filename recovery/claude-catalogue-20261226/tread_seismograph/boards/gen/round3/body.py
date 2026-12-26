# TreadSeismograph hardware: one lit assembly in the dash's own perspective.
#
# Model units are "model px": 1 px = 1/273.33 m, the on-screen size of a part at the front pens in
# the cockpit view. x right, y down the screen, z towards the viewer; `v3` turns them into Blender
# units. The road plane is y = GROUND, the front drums' crowns sit at z = 0, the rear ones 2.6 m
# (710.7 px) further away. The camera is the board's pinhole: level, its horizon at `yh`.
PXU = 0.01
GROUND = 206.0

def v3(x, y, z):
    return Vector((x * PXU, -y * PXU, z * PXU))

LAYER = {}

def put(ob, layer, mats):
    for m in mats:
        ob.data.materials.append(MATS[m])
    LAYER.setdefault(layer, []).append(ob)
    return ob

def turned(layer, name, at, prof, mats, s=1.0, segs=128):
    # Revolves (u, r, slot, hard) stations about the screen x axis through `at`; s = -1 mirrors.
    bm = bmesh.new()
    rings = []
    for (u, r, mi, hard) in prof:
        if r < 1e-4:
            rings.append([bm.verts.new((u * s * PXU, 0.0, 0.0))])
        else:
            rings.append([bm.verts.new((u * s * PXU, r * PXU * math.cos(2 * math.pi * k / segs),
                                        r * PXU * math.sin(2 * math.pi * k / segs))) for k in range(segs)])
    for i in range(len(rings) - 1):
        a, b = rings[i], rings[i + 1]
        for k in range(segs):
            k2 = (k + 1) % segs
            if len(a) == 1 and len(b) == 1:
                continue
            vs = (a[0], b[k], b[k2]) if len(a) == 1 else ((a[k], a[k2], b[0]) if len(b) == 1 else (a[k], a[k2], b[k2], b[k]))
            try:
                f = bm.faces.new(vs)
            except ValueError:
                continue
            f.material_index = int(prof[i][2])
            f.smooth = True
    bm.edges.ensure_lookup_table()
    hard = set()
    for i, st in enumerate(prof):
        if st[3] and len(rings[i]) > 1:
            hard.update(rings[i])
    for e in bm.edges:
        if e.verts[0] in hard and e.verts[1] in hard and abs(e.verts[0].co.x - e.verts[1].co.x) < 1e-6:
            e.smooth = False
    bmesh.ops.recalc_face_normals(bm, faces=bm.faces)
    ob = mesh_obj(name, bm)
    ob.location = v3(*at)
    return put(ob, layer, mats)

def box(layer, name, x0, x1, y0, y1, z0, z1, bevel, mats, segs=4):
    # A block whose edges are rounded over by `bevel` px in slot 1 (the polished edge).
    bm = bmesh.new()
    bmesh.ops.create_cube(bm, size=1.0)
    for vert in bm.verts:
        c = vert.co
        vert.co = ((c.x * (x1 - x0)) * PXU, (c.y * (y1 - y0)) * PXU, (c.z * (z1 - z0)) * PXU)
    bmesh.ops.bevel(bm, geom=list(bm.edges), offset=bevel * PXU, offset_type='OFFSET', segments=segs,
                    profile=0.5, affect='EDGES', clamp_overlap=True, material=1)
    for f in bm.faces:
        f.smooth = f.material_index == 1
    mark_flat(bm)
    ob = mesh_obj(name, bm)
    ob.location = v3((x0 + x1) / 2, (y0 + y1) / 2, (z0 + z1) / 2)
    return put(ob, layer, mats)

def mark_flat(bm):
    # Flat faces stay flat beside smooth fillets: their border edges are hard.
    for e in bm.edges:
        fs = e.link_faces
        if len(fs) == 2 and fs[0].smooth != fs[1].smooth:
            e.smooth = False

def slab(layer, name, x0, x1, pts, bevel, mats, pocket=None, segs=4):
    # A plate in the y-z plane (outline `pts` = (y, z) px) from x0 to x1; both rims rounded over in
    # slot 1; `pocket` = (rim px, depth px) mills a pocket into the x1 face (walls in slot 2).
    bm = bmesh.new()
    vs = [bm.verts.new((x0 * PXU, -y * PXU, z * PXU)) for (y, z) in pts]
    f0 = bm.faces.new(vs)
    res = bmesh.ops.extrude_face_region(bm, geom=[f0])
    nv = [g for g in res['geom'] if isinstance(g, bmesh.types.BMVert)]
    bmesh.ops.translate(bm, vec=((x1 - x0) * PXU, 0, 0), verts=nv)
    caps = [f for f in bm.faces if len(f.verts) == len(pts)]
    bmesh.ops.recalc_face_normals(bm, faces=bm.faces)
    rim = [e for f in caps for e in f.edges]
    bmesh.ops.bevel(bm, geom=rim, offset=bevel * PXU, offset_type='OFFSET', segments=segs, profile=0.5,
                    affect='EDGES', clamp_overlap=True, material=1)
    bm.faces.ensure_lookup_table()
    big = sorted(bm.faces, key=lambda f: -f.calc_area())[:2]
    for f in bm.faces:
        f.smooth = f not in big
    if pocket:
        face = max(big, key=lambda f: f.calc_center_median().x * (1 if x1 > x0 else -1))
        rimw, depth = pocket
        r1 = bmesh.ops.inset_region(bm, faces=[face], thickness=rimw * PXU, depth=0.0, use_even_offset=True)
        r2 = bmesh.ops.inset_region(bm, faces=[face], thickness=0.7 * PXU, depth=-depth * PXU, use_even_offset=True)
        for f in r2['faces']:
            f.material_index = 1
            f.smooth = False
        face.material_index = 2
        for f in r1['faces']:
            f.smooth = False
    mark_flat(bm)
    ob = mesh_obj(name, bm)
    return put(ob, layer, mats)

def lathe_z(layer, name, at, prof, mats, segs=64, rot=None):
    # Revolves (r, z, slot, hard) about the axis towards the viewer (screws, bosses, caps).
    p = {'name': name, 'profile': [(r * PXU, z * PXU, m, h) for (r, z, m, h) in prof], 'segs': segs}
    ob = build_lathe(p)
    ob.location = v3(*at)
    if rot:
        ob.rotation_euler = rot
    return put(ob, layer, mats)

def screw(layer, name, at, r, rot=None):
    # A cap screw: rounded head, hex-dark socket.
    prof = [(0.0, 0.1 * r, 1, False), (0.46 * r, 0.1 * r, 1, True), (0.52 * r, 0.72 * r, 0, True), (0.80 * r, 0.76 * r, 0, False),
            (0.95 * r, 0.62 * r, 0, False), (r, 0.36 * r, 0, False), (r, -0.4 * r, 0, True)]
    return lathe_z(layer, name, at, prof, ['bright', 'void'], 40, rot)

def smax(a, b, k):
    h = max(k - abs(a - b), 0.0) / k
    return max(a, b) + h * h * k * 0.25

def conrod(y1, r1, y2, r2, web, z, n=44):
    # An upright's outline: an eye round the rod (y1, r1), an eye round the axle (y2, r2), a waisted web.
    top, bot = y1 - r1, y2 + r2
    right = []
    for i in range(n + 1):
        t = i / n
        y = top + (bot - top) * (0.5 - 0.5 * math.cos(math.pi * t))
        w1 = math.sqrt(max(r1 * r1 - (y - y1) ** 2, 0.0))
        w2 = math.sqrt(max(r2 * r2 - (y - y2) ** 2, 0.0))
        w = max(w1, w2)
        if y1 < y < y2:
            w = smax(w, web, 6.0)
        right.append((y, z + w))
    left = [(y, 2 * z - zz) for (y, zz) in reversed(right)]
    pts = []
    for q in right + left:
        if not pts or abs(q[0] - pts[-1][0]) + abs(q[1] - pts[-1][1]) > 0.02:
            pts.append(q)
    if abs(pts[0][0] - pts[-1][0]) + abs(pts[0][1] - pts[-1][1]) < 0.02:
        pts.pop()
    return pts

# ---------------------------------------------------------------- materials of this dash
def mat_turned(d):
    # Metal turned on a lathe about the screen x axis: the grain runs round the part, so a light
    # draws out along the axis and the finish shows as fine rings.
    m, nt, bs = principled(d['name'])
    base = d.get('color', (0.6, 0.6, 0.6))
    setin(bs, 'Metallic', 1.0)
    x, y, z, r, th = coords(nt)
    rr = M(nt, 'SQRT', M(nt, 'ADD', M(nt, 'MULTIPLY', y, y), M(nt, 'MULTIPLY', z, z)))
    ang = M(nt, 'ARCTAN2', z, y)
    g = d.get('grain', 0.5)
    c, s_ = M(nt, 'MULTIPLY', M(nt, 'COSINE', ang), 0.12), M(nt, 'MULTIPLY', M(nt, 'SINE', ang), 0.12)
    # End faces carry the grain along the radius instead of the axis.
    ax = M(nt, 'DIVIDE', M(nt, 'ADD', x, M(nt, 'MULTIPLY', rr, 1.0)), g)
    h1 = noise(nt, vec3(nt, ax, c, s_), 1.0, 2.0)
    h2 = noise(nt, vec3(nt, M(nt, 'DIVIDE', ax, 7.0), c, s_), 1.0, 2.0)
    h = M(nt, 'MULTIPLY_ADD', h1, 0.55, M(nt, 'MULTIPLY', h2, 0.45))
    mx = node(nt, 'ShaderNodeMix', data_type='RGBA', blend_type='MIX')
    lk(nt, h, mx.inputs[0])
    mx.inputs[6].default_value = (base[0] * 0.80, base[1] * 0.80, base[2] * 0.80, 1.0)
    mx.inputs[7].default_value = (min(base[0] * 1.14, 1), min(base[1] * 1.14, 1), min(base[2] * 1.14, 1), 1.0)
    lk(nt, mx.outputs[2], bs.inputs['Base Color'])
    ro = d.get('rough', 0.24)
    lk(nt, M(nt, 'MAXIMUM', M(nt, 'MULTIPLY_ADD', M(nt, 'SUBTRACT', h, 0.5), 0.16, ro), 0.03), bs.inputs['Roughness'])
    setin(bs, 'Anisotropic', d.get('aniso', 0.75))
    # Tangent: the axis crossed with the normal, the way the tool ran.
    geo = node(nt, 'ShaderNodeNewGeometry')
    cr = node(nt, 'ShaderNodeVectorMath', operation='CROSS_PRODUCT')
    cr.inputs[0].default_value = (1.0, 0.0, 0.0)
    lk(nt, geo.outputs['Normal'], cr.inputs[1])
    nm = node(nt, 'ShaderNodeVectorMath', operation='NORMALIZE')
    lk(nt, cr.outputs[0], nm.inputs[0])
    lk(nt, nm.outputs[0], bs.inputs['Tangent'])
    bump(nt, bs, h, d.get('bump', 0.22), g * 0.5)
    return m

def mat_smoked(d):
    # Smoked paper fixed in shellac. The drum turned while it was smoked, so the soot's density runs
    # in bands along the belt (reference 04, the Wiechert drum in Taipei); the paper glows through
    # warm where the soot is thin. The fine grain is not here: it runs with the paper, so the dash
    # lays it over the plate itself.
    m, nt, bs = principled(d['name'])
    uvn = node(nt, 'ShaderNodeUVMap', uv_map='belt')
    sp = node(nt, 'ShaderNodeSeparateXYZ')
    lk(nt, uvn.outputs[0], sp.inputs[0])
    u = sp.outputs['X']
    # Bands: three widths of streak, all drawn out along the belt.
    n1 = noise(nt, vec3(nt, M(nt, 'DIVIDE', u, 34.0), 0.37, d.get('seed', 0.0)), 1.0, 3.0)
    n2 = noise(nt, vec3(nt, M(nt, 'DIVIDE', u, 7.0), 1.71, d.get('seed', 0.0) + 5.0), 1.0, 4.0)
    n3 = noise(nt, vec3(nt, M(nt, 'DIVIDE', u, 1.6), 2.93, d.get('seed', 0.0) + 9.0), 1.0, 3.0)
    dens = M(nt, 'ADD', M(nt, 'MULTIPLY', n1, 0.50), M(nt, 'ADD', M(nt, 'MULTIPLY', n2, 0.32), M(nt, 'MULTIPLY', n3, 0.18)))
    ramp = node(nt, 'ShaderNodeMapRange', clamp=True)
    lk(nt, dens, ramp.inputs['Value'])
    ramp.inputs['From Min'].default_value = d.get('lo', 0.36)
    ramp.inputs['From Max'].default_value = d.get('hi', 0.68)
    ramp.interpolation_type = 'SMOOTHSTEP'
    mx = node(nt, 'ShaderNodeMix', data_type='RGBA', blend_type='MIX')
    lk(nt, ramp.outputs['Result'], mx.inputs[0])
    mx.inputs[6].default_value = tuple(d.get('soot', (0.006, 0.0056, 0.0052))) + (1.0,)
    mx.inputs[7].default_value = tuple(d.get('thin', (0.060, 0.046, 0.034))) + (1.0,)
    lk(nt, mx.outputs[2], bs.inputs['Base Color'])
    setin(bs, 'Metallic', 0.0)
    lk(nt, M(nt, 'MULTIPLY_ADD', ramp.outputs['Result'], -0.10, d.get('rough', 0.56)), bs.inputs['Roughness'])
    setin(bs, 'Specular IOR Level', d.get('spec', 0.5))
    if d.get('coat', 0.0) > 0:
        setin(bs, 'Coat Weight', d['coat'])
        setin(bs, 'Coat Roughness', d.get('coat_rough', 0.42))
        setin(bs, 'Coat IOR', 1.52)
    return m

BUILDERS['turned'] = mat_turned
BUILDERS['smoked'] = mat_smoked

# ---------------------------------------------------------------- geometry
DRUM_R = 11.0          # paper radius: the drum is 22 px across at the front pens
HALF_W = 60.13         # half the paper: 0.22 m
AXLE_Y = GROUND + DRUM_R
ROD_Y = 171.0          # the bridge rod, 35 px over the paper
ROD_R = 3.5

def belt_path(z0, part):
    # (y, z, s): the paper's surface from under the drum round its front to the crown ('wrap'),
    # or from the crown away along the road ('back'); s runs with the belt.
    pts = []
    if part == 'wrap':
        n = 40
        for i in range(n + 1):
            a = math.radians(-70.0 + 160.0 * i / n)    # -70 = under and in front, 90 = the crown
            pts.append((AXLE_Y - DRUM_R * math.sin(a), z0 + DRUM_R * math.cos(a), -DRUM_R * math.radians(90.0 - math.degrees(a))))
    elif part == 'lip':
        pts = [(GROUND, z0 + 5.0, -5.0), (GROUND, z0, 0.0)]
    else:
        length, n = 34987.0, 220
        for i in range(n + 1):
            d = length * (i / n) ** 3.0
            pts.append((GROUND, z0 - d, d))
    return pts

def belt(layer, name, X, z0, part, mats):
    # The paper: soot-covered face, a hair-thin unsmoked margin and the cut edge (paper core).
    # A shallow crown towards the edges catches the light where real paper lifts off its drum.
    th, m0 = 0.55, 1.5
    xs = [(-HALF_W, -th, 1), (-HALF_W, 0.0, 1), (-HALF_W + m0, 0.0, 0)]
    k = 24
    for i in range(1, k):
        xs.append((-HALF_W + m0 + (2 * (HALF_W - m0)) * i / k, 0.0, 0))
    xs += [(HALF_W - m0, 0.0, 1), (HALF_W, 0.0, 1), (HALF_W, -th, 1)]
    path = belt_path(z0, part)
    bm = bmesh.new()
    uv = bm.loops.layers.uv.new('belt')
    rows = []
    for i, (y, z, s) in enumerate(path):
        a = path[max(i - 1, 0)]
        b = path[min(i + 1, len(path) - 1)]
        dy, dz = b[0] - a[0], b[1] - a[1]
        l = math.hypot(dy, dz) or 1.0
        ny, nz = dz / l, -dy / l                       # surface normal in (y, z)
        if ny > 0:
            ny, nz = -ny, -nz
        if part == 'wrap':
            ca = (z - z0) / DRUM_R
            sa = (AXLE_Y - y) / DRUM_R
            ny, nz = -sa, ca
        row = []
        for (xx, off, mi) in xs:
            q = bm.verts.new(v3(X + xx, y + ny * off, z + nz * off))
            row.append((q, xx, s))
        rows.append(row)
    for i in range(len(rows) - 1):
        for j in range(len(xs) - 1):
            a, b, c, d = rows[i][j], rows[i][j + 1], rows[i + 1][j + 1], rows[i + 1][j]
            f = bm.faces.new((a[0], b[0], c[0], d[0]))
            f.material_index = xs[j][2]
            f.smooth = True
            for lp, q in zip(f.loops, (a, b, c, d)):
                lp[uv].uv = (q[1], q[2])
    bm.edges.ensure_lookup_table()
    bmesh.ops.recalc_face_normals(bm, faces=bm.faces)
    ob = mesh_obj(name, bm)
    return put(ob, layer, mats)

def spinner(tag, at, obs):
    # The parts that turn, on one axis: over frames 1..2 they pass exactly one spoke pitch, so a
    # full-frame shutter averages the five holes into the ring a running wheel shows.
    hub = bpy.data.objects.new(tag + '_spin', None)
    hub.location = v3(*at)
    link(hub)
    bpy.context.view_layer.update()
    for ob in obs:
        ob.parent = hub
        ob.matrix_parent_inverse = hub.matrix_world.inverted()
    bpy.context.preferences.edit.keyframe_new_interpolation_type = 'LINEAR'
    for (frame, deg) in ((1, 0.0), (2, 72.0)):
        hub.rotation_euler = (math.radians(deg), 0.0, 0.0)
        hub.keyframe_insert('rotation_euler', frame=frame)

def wheel(layer, tag, X, z0, side):
    # One recorder: drum on its axle, carried on the outside only (as references 04 and 05 are), so
    # its spoked end face shows towards the middle. side = +1 when the middle lies to the right.
    s = float(side)
    at = (X, AXLE_Y, z0)
    wheels = []
    # Barrel: turned steel shoulders either side of the paper.
    turned(layer, tag + '_barrel', at, [(-63.6, 8.0, 0, True), (-63.6, 10.45, 0, True), (63.6, 10.45, 0, True), (63.6, 8.0, 0, True)],
           ['turned_steel'], s)
    for e in (-1.0, 1.0):
        # Flange: blackened, its rim rounded over and polished, a groove at its foot.
        prof = [(60.9, 10.45, 1, True), (61.2, 11.05, 1, False), (61.9, 11.3, 1, False), (62.5, 11.05, 1, False), (62.7, 10.3, 2, True),
                (63.3, 10.3, 2, True), (63.3, 12.5, 0, True), (63.5, 12.95, 1, False), (63.95, 13.2, 1, False), (64.7, 13.25, 0, True),
                (66.0, 13.25, 1, True), (66.6, 13.1, 1, False), (66.95, 12.6, 1, False), (67.0, 12.0, 0, True)]
        if e > 0:
            # Middle side: rim land, chamfer into a web 1.7 px deep, a hub boss with its axle nut.
            prof += [(67.0, 11.2, 1, True), (65.6, 10.7, 0, True), (65.3, 10.6, 0, False), (65.3, 4.9, 1, True), (66.6, 4.6, 0, True),
                     (68.4, 4.5, 1, False), (68.9, 4.2, 1, False), (69.0, 3.6, 0, True), (69.0, 2.7, 3, True), (70.6, 2.7, 3, True),
                     (71.3, 2.3, 3, False), (71.6, 1.4, 3, False), (71.65, 0.0, 3, False)]
        else:
            prof += [(67.0, 6.4, 3, True), (69.2, 6.4, 1, True), (69.7, 5.9, 1, True), (69.7, 3.9, 4, True), (75.0, 3.9, 4, True)]
        spins = e > 0
        ob = turned(layer + '_flange' + tag[-1] if spins else layer, tag + ('_flange_in' if spins else '_flange_out'), at, prof,
                    ['black_iron', 'knee', 'void', 'turned_steel', 'straw_axle'], s * e)
        if spins:
            wheels.append(ob)
    # Five lightening holes through the web on the middle side: dark cups with a bright lip.
    for i in range(5):
        a = math.radians(90.0 + 72.0 * i)
        oy, oz = -7.75 * math.sin(a), 7.75 * math.cos(a)
        wheels.append(turned(layer + '_flange' + tag[-1], tag + '_hole%d' % i, (X, AXLE_Y + oy, z0 + oz),
                             [(65.34, 2.55, 0, True), (65.55, 2.35, 0, False), (65.42, 2.1, 1, True), (65.36, 0.0, 1, True)],
                             ['knee', 'void'], s, 40))
    spinner(tag, at, wheels)
    # The upright: a machined con-rod between the bridge rod and the axle, outside the drum.
    xi, xo = X - s * 75.0, X - s * 86.0
    pts = conrod(ROD_Y, 9.0, AXLE_Y, 12.0, 5.6, z0)
    slab(layer, tag + '_upright', xo, xi, pts, 1.3, ['cast', 'edge', 'pocket'], pocket=(2.6, 2.2))
    # Bearing cap on its outer face and the clamp screws on its edge, facing the driver.
    screw(layer, tag + '_clamp', (X - s * 80.5, ROD_Y, z0 + 8.8), 2.7)
    screw(layer, tag + '_pinch', (X - s * 80.5, AXLE_Y, z0 + 11.8), 2.9)

def spindle(layer, name, p0, p1, prof, mats, segs=48):
    # Revolves (t px along p0->p1, r, slot, hard) about the line from p0 to p1 (model px).
    ob = turned(layer, name, (0.0, 0.0, 0.0), prof, mats, 1.0, segs)
    a, b = v3(*p0), v3(*p1)
    ob.location = a
    ob.rotation_euler = (b - a).to_track_quat('X', 'Z').to_euler()
    return ob

def carriage(layer, tag, X, z0):
    # The pen carriage: a servo recorder's. A black motor box slides on the ground rod (the box and
    # rod of reference 06) and carries a rigid stylus arm down to the crown, so the pen never
    # changes length: the whole carriage moves with the trace.
    y0, y1 = ROD_Y - 9.5, ROD_Y + 8.5
    x0, x1 = X - 15.0, X + 15.0
    box(layer, tag + '_motor', x0, x1, y0, y1, z0 - 14.0, z0 + 9.0, 1.5, ['black_box', 'edge_dark'])
    box(layer, tag + '_cover', x0 + 2.4, x1 - 2.4, y0 + 2.4, y1 - 7.2, z0 + 8.4, z0 + 10.2, 0.7, ['brushed_cover', 'edge'])
    box(layer, tag + '_cap', x0 + 3.2, x1 - 3.2, y0 - 1.8, y0 + 0.6, z0 - 10.5, z0 + 5.5, 0.8, ['brushed_cover', 'edge'])
    for sx in (-1, 1):
        screw(layer, tag + '_s%d' % sx, (X + sx * 9.6, y0 + 6.6, z0 + 10.2), 1.9)
        turned(layer, tag + '_collar%d' % sx, (X + sx * 15.0, ROD_Y, z0 - 2.0),
               [(0.0, 3.6, 0, True), (0.0, 5.0, 1, True), (0.6, 5.7, 1, False), (1.3, 5.9, 0, True), (4.2, 5.9, 1, True), (4.9, 5.7, 1, False),
                (5.5, 5.0, 0, True), (5.5, 3.6, 0, True)], ['turned_steel', 'knee'], float(sx), 64)
    # The needle bar: it slides in a turned sleeve, clamped to the cover by a round boss, and leans
    # back so that its jewel sits on the crown. `LIFTS` are its poses: down, half way, up.
    cy, cz = y1 - 2.4, z0 + 10.6
    lathe_z(layer, tag + '_boss', (X, cy, cz - 1.8),
            [(0.0, 5.6, 0, False), (1.6, 5.5, 0, False), (2.0, 5.1, 2, True), (2.4, 4.7, 2, False), (2.5, 0.0, 0, True)], ['spun_ring', 'void', 'knee'], 72)
    foot = (X, GROUND - 0.4, z0 + 0.5)
    a, b = v3(X, cy, cz + 2.4), v3(*foot)
    d = (b - a).normalized()
    def along(t):
        q = a + d * (t * PXU)
        return (q.x / PXU, -q.y / PXU, q.z / PXU)
    spindle(layer, tag + '_sleeve', along(-3.6), along(4.4),
            [(0.0, 1.5, 1, True), (0.0, 2.9, 1, True), (0.5, 3.3, 1, False), (1.4, 3.3, 0, True), (1.7, 2.9, 0, True), (5.6, 2.9, 0, True), (5.9, 3.3, 1, True),
             (7.4, 3.3, 1, False), (8.0, 2.9, 1, False), (8.0, 1.5, 2, True)], ['pen_alu', 'knee', 'void'])
    n = (b - a).length / PXU
    for (i, up) in enumerate(LIFTS):
        L = n + 7.2
        spindle(layer + '_bar%d' % i, tag + '_bar%d' % i, along(-7.2 - up), along(n - up),
                [(0.0, 0.0, 0, False), (0.0, 1.7, 1, True), (0.4, 2.1, 1, False), (1.9, 2.1, 1, False), (2.3, 1.7, 1, True), (2.3, 1.5, 0, True),
                 (L - 6.2, 1.5, 0, True), (L - 6.2, 1.95, 1, True), (L - 5.8, 2.2, 1, False), (L - 4.0, 2.2, 1, False), (L - 3.6, 1.95, 1, True),
                 (L - 3.6, 1.05, 0, True), (L - 0.4, 0.40, 0, False), (L, 0.0, 0, False)], ['needle', 'knee'])

LIFTS = (0.0, 4.4, 8.8)

def row(layer, z0, lane):
    for side, tag in ((1, 'L'), (-1, 'R')):
        X = -side * lane
        wheel(layer, layer + tag, X, z0, side)
        carriage(layer + '_pen' + tag, layer + '_pen' + tag, X, z0)
    e = lane + 90.0
    turned(layer, layer + '_rod', (0.0, ROD_Y, z0 - 2.0),
           [(-e, 0.0, 0, True), (-e, 2.6, 1, True), (-e + 0.9, ROD_R, 0, True), (e - 0.9, ROD_R, 1, True), (e, 2.6, 1, True), (e, 0.0, 0, True)],
           ['ground_rod', 'knee'])

# ---------------------------------------------------------------- the rpm scale's hardware
def rr_loop(w, h, r, n=10):
    # Rounded-rectangle loop with the same point count for any size, so loops can be skinned.
    r = max(min(r, w * 0.5, h * 0.5), 0.0)
    pts = []
    for (sx, sy, a0) in ((1, 1, 0.0), (-1, 1, 90.0), (-1, -1, 180.0), (1, -1, 270.0)):
        for i in range(n + 1):
            a = math.radians(a0 + 90.0 * i / n)
            pts.append((sx * (w * 0.5 - r) + r * math.cos(a), sy * (h * 0.5 - r) + r * math.sin(a)))
    return pts

def nested(layer, name, at, stations, mats, k=1.0, floor=True, cap=True):
    # Skins rounded-rect loops (w, h, r, z, slot, hard) from the back of a part over its front and
    # down into its window: every band the cutter leaves is one station with its own material.
    bm = bmesh.new()
    loops = [[bm.verts.new((x * k * PXU, y * k * PXU, st[3] * k * PXU)) for (x, y) in rr_loop(st[0], st[1], st[2])] for st in stations]
    n = len(loops[0])
    for i in range(len(loops) - 1):
        for j in range(n):
            f = bm.faces.new((loops[i][j], loops[i][(j + 1) % n], loops[i + 1][(j + 1) % n], loops[i + 1][j]))
            f.material_index = stations[i][4]
            f.smooth = True
    if cap:
        f = bm.faces.new(loops[-1])
        f.material_index = stations[-1][4]
        f.smooth = False
    if floor:
        bm.faces.new(list(reversed(loops[0]))).material_index = stations[0][4]
    ring = {}
    for i, st in enumerate(stations):
        for q in loops[i]:
            ring[q] = i if st[5] else -1
    for e in bm.edges:
        a, b = ring[e.verts[0]], ring[e.verts[1]]
        if a >= 0 and a == b:
            e.smooth = False
    bmesh.ops.recalc_face_normals(bm, faces=bm.faces)
    ob = mesh_obj(name, bm)
    ob.location = v3(*at)
    return put(ob, layer, mats)

def pill_dome(w, h, z0, zh, slot, steps=9):
    # A clear lens: the rounded rect rolls over its whole half-width, like a cast cabochon.
    out = []
    r = w * 0.5
    for i in range(steps + 1):
        a = math.radians(88.0 * i / steps)
        q = r * (1.0 - math.cos(a)) * 0.98
        out.append((w - 2 * q, h - 2 * q, r - q, z0 + zh * math.sin(a), slot, False))
    return out

def rpm_unit(view, R):
    # Everything the scale rides on, placed at screen px of `view` in the z = 0 plane; `u` is the
    # size of the hardware (1 in the big views).
    V = P['views'][view]
    u, k = R['u'], V['dist_px'] / V['f']
    ku = k * u
    ye = GROUND - V['eye_px']
    def at(x, y, z=0.0):
        return (x * k, ye + (y - V['yh']) * k, z * k)
    L = 'rpm_' + view
    x0, x1, line, rail, H = R['x0'], R['x1'], R['line'], R['rail'], R['stop_h']
    # The ground rail, between a small end block and the stop.
    spindle(L, L + '_rail', at(x0 - 12.0 * u, rail), at(x1 + 10.0 * u, rail),
            [(0.0, 0.0, 0, False), (0.0, 2.0 * ku, 0, True), ((x1 - x0) * k + 22.0 * ku, 2.0 * ku, 0, True), ((x1 - x0) * k + 22.0 * ku, 0.0, 0, False)], ['ground_rod'])
    nested(L, L + '_end', at(x0 - 13.0 * u, rail), [(9.0, 15.0, 1.6, -3.0, 0, True), (9.0, 15.0, 1.6, 3.0, 1, True), (8.6, 14.6, 1.5, 3.6, 1, False),
           (8.0, 14.0, 1.4, 4.0, 0, True), (7.8, 13.8, 1.4, 4.0, 0, False)], ['cast', 'edge'], ku)
    screw(L, L + '_end_screw', at(x0 - 13.0 * u, rail, 4.0 * u), 2.3 * ku)
    # The limiter stop: a steel block, the lens window milled into its face.
    sx = x1 + 14.5 * u
    nested(L, L + '_stop', at(sx, line), [
        (12.0, H, 2.0, -5.0, 0, True), (12.0, H, 2.0, 6.2, 1, True), (11.6, H - 0.4, 1.9, 7.0, 1, False), (10.9, H - 1.1, 1.7, 7.5, 0, True),
        (9.9, H - 2.1, 1.9, 7.5, 1, True), (9.3, H - 2.7, 1.8, 7.2, 1, False), (9.0, H - 3.0, 1.7, 6.5, 2, True), (8.6, H - 3.4, 1.6, 6.4, 2, True),
        (8.5, H - 3.5, 1.5, 2.0, 3, True), (8.3, H - 3.7, 1.5, 2.0, 3, False)], ['cast', 'edge', 'ledge', 'void'], ku)
    nested(L + '_lens', L + '_lens', at(sx, line), pill_dome(8.0, H - 6.0, 3.0, 3.4, 0), ['lens'], ku)
    nested(L + '_lamp', L + '_lamp', at(sx, line), [(6.6, H - 7.6, 1.6, 2.2, 0, True), (6.4, H - 7.8, 1.6, 2.4, 0, False)], ['lamp_white'], ku)

def stylus(view, R, i, X):
    # The stylus on its saddle at x = 0 of the scale: the rail's own small carriage, a turned needle
    # and, round its tip, the glass head that reads the scale and fills with light at the shift.
    V = P['views'][view]
    u, k = R['u'], V['dist_px'] / V['f']
    ku = k * u
    ye = GROUND - V['eye_px']
    def at(x, y, z=0.0):
        return ((X + x) * k, ye + (y - V['yh']) * k, z * k)
    L = 'stylus_%s_%d' % (view, i)
    line, rail = R['line'], R['rail']
    top = rail - 6.0 * u
    nested(L, L + '_saddle', at(0.0, rail + 1.5 * u), [(20.0, 15.0, 2.0, -5.0, 0, True), (20.0, 15.0, 2.0, 6.0, 1, True), (19.4, 14.4, 1.9, 7.0, 1, False),
           (18.4, 13.4, 1.7, 7.5, 0, True), (18.2, 13.2, 1.7, 7.5, 0, False)], ['black_box', 'edge_dark'], ku)
    nested(L, L + '_cover', at(0.0, rail + 2.6 * u), [(15.6, 8.6, 1.2, 7.4, 0, True), (15.6, 8.6, 1.2, 8.2, 1, True), (15.0, 8.0, 1.0, 8.8, 0, True),
           (14.8, 7.8, 1.0, 8.8, 0, False)], ['brushed_cover', 'edge'], ku)
    for sgn in (-1, 1):
        screw(L, L + '_s%d' % sgn, at(sgn * 5.0 * u, rail + 2.6 * u, 8.8 * u), 1.7 * ku)
    a, b = at(0.0, top + u, 2.0 * u), at(0.0, line - 2.0 * u, 2.0 * u)
    n = (v3(*b) - v3(*a)).length / PXU
    spindle(L, L + '_needle', a, b, [(0.0, 0.0, 0, False), (0.0, 2.6 * ku, 0, True), (2.4 * ku, 2.6 * ku, 1, True), (3.0 * ku, 2.2 * ku, 1, False), (3.2 * ku, 1.5 * ku, 0, True),
            (n - 5.0 * ku, 1.05 * ku, 0, False), (n, 0.25 * ku, 0, False), (n, 0.0, 0, False)], ['turned_steel', 'knee'])
    hh = R['head_h']
    nested(L + '_glass', L + '_glass', at(0.0, line), pill_dome(15.0, hh, 0.0, 6.5, 0, 14), ['lens'], ku)
    # The seat the glass is set in: a thin polished collar round its foot, the head's rim.
    ring = [(16.4, hh + 1.4, 8.2, -1.6, 0, True), (16.4, hh + 1.4, 8.2, 0.5, 1, True), (15.9, hh + 0.9, 7.95, 1.1, 1, False), (15.2, hh + 0.2, 7.6, 1.2, 1, True),
            (14.9, hh - 0.1, 7.45, 0.6, 0, True), (14.9, hh - 0.1, 7.45, -1.6, 0, True)]
    nested(L, L + '_collar', at(0.0, line), ring, ['ledge', 'edge'], ku, floor=False, cap=False)
    nested(L + '_lamp', L + '_lamp', at(0.0, line), pill_dome(8.0, hh - 8.0, 1.0, 3.0, 0, 8), ['lamp_white'], ku)

# ---------------------------------------------------------------- scene
def build():
    for view, R in P['rpm'].items():
        rpm_unit(view, R)
        for i in range(R['steps']):
            stylus(view, R, i, R['x0'] + (R['x1'] - R['x0']) * i / (R['steps'] - 1))
    zr = -P['wheelbase_px']
    row('front', 0.0, P['lane_front_px'])
    row('rear', zr, P['lane_rear_px'])
    for (tag, X, z0, seed) in (('FL', -P['lane_front_px'], 0.0, 0), ('FR', P['lane_front_px'], 0.0, 1),
                               ('RL', -P['lane_rear_px'], zr, 2), ('RR', P['lane_rear_px'], zr, 3)):
        ly = 'front' if tag[0] == 'F' else 'rear'
        belt(ly + '_wrap', tag + '_wrap', X, z0, 'wrap', ['smoked%d' % seed, 'paper_core'])
        belt('belts', tag + '_back', X, z0, 'back', ['smoked%d' % seed, 'paper_core'])
        belt('lip', tag + '_lip', X, z0, 'lip', ['smoked%d' % seed, 'paper_core'])

def cam(view):
    # The board's camera: level, `dist` model px in front of the front crowns, its horizon at `yh`.
    v = P['views'][view]
    W, H = v['w'], v['h']
    cd = bpy.data.cameras.new('cam')
    cd.sensor_fit = 'HORIZONTAL'
    cd.sensor_width = 36.0
    cd.lens = v['f'] / W * 36.0
    cx, cy = v['x'] + W / 2, v['y'] + H / 2
    cd.shift_x = cx / W
    cd.shift_y = -(cy - v['yh']) / W
    cd.clip_start = 0.05
    cd.clip_end = 600.0
    ob = bpy.data.objects.new('cam', cd)
    ob.location = (0.0, -(GROUND - v['eye_px']) * PXU, v['dist_px'] * PXU)
    ob.rotation_euler = (0.0, 0.0, 0.0)
    link(ob)
    bpy.context.scene.camera = ob
    return v

def swing(lights, deg):
    # The studio turns about the vertical through the front row: the light travels along the rods.
    out = []
    a = math.radians(deg)
    for l in lights:
        l = dict(l)
        x, y, z = l['at']
        l['at'] = [x * math.cos(a) + z * math.sin(a), y, -x * math.sin(a) + z * math.cos(a)]
        out.append(l)
    return out

def studio(sc, deg):
    for ob in LIGHTS:
        bpy.data.objects.remove(ob, do_unlink=True)
    LIGHTS.clear()
    for l in swing(P['lights'], deg):
        x, y, z = l['at']
        tx, ty, tz = l.get('aim', [0.0, 190.0, 0.0])
        d = math.sqrt((x - tx) ** 2 + (y - ty) ** 2 + (z - tz) ** 2) * PXU
        ob = area_light(l['name'], v3(x, y, z), v3(tx, ty, tz), l['size'][0] * PXU, l['power'] * 10.0 * d * d,
                        tuple(l.get('color', (1, 1, 1))), size_y=l['size'][1] * PXU)
        ob.visible_camera = False
        # <look-dev>
        if P.get('groups_exr'):
            ob.lightgroup = l['name']
        # </look-dev>
        LIGHTS.append(ob)
    studio_world(sc, P.get('hdri', 0.05), 'studio.exr', math.radians(P.get('hdri_rot', -135.0) + deg), visible=False)
    sc.view_settings.exposure = P.get('exposure', -3.0)
    # <look-dev>
    if P.get('groups_exr'):
        sc.world.lightgroup = 'world'
    # </look-dev>

# <look-dev>
def groups_exr(sc, path):
    # Look-dev only: every light in its own pass, so the balance is found without another render.
    vl = bpy.context.view_layer
    for n in [l['name'] for l in P['lights']] + ['world']:
        if n not in [g.name for g in vl.lightgroups]:
            vl.lightgroups.add(name=n)
    s = sc.render.image_settings
    if hasattr(s, 'media_type'):
        s.media_type = 'MULTI_LAYER_IMAGE'
    s.file_format = 'OPEN_EXR_MULTILAYER'
    s.color_depth = '16'
    s.exr_codec = 'NONE'
    sc.render.filepath = path
    bpy.ops.render.render(write_still=True)
    if hasattr(s, 'media_type'):
        s.media_type = 'IMAGE'
    log('wrote', path)
# </look-dev>

sc = reset()
for d in P['materials']:
    MATS[d['name']] = make_mat(d)
build()
dev = gpu_cycles(sc, samples=int(P.get('samples', 128)), denoise=bool(P.get('denoise', True)), bounces=12)
sc.render.use_persistent_data = bool(P.get('persistent', True))
# <look-dev>
if P.get('cpu'):
    sc.cycles.device = 'CPU'
    sc.render.threads_mode = 'FIXED'
    sc.render.threads = 4
# </look-dev>
sc.cycles.sample_clamp_indirect = 20.0
sc.cycles.film_transparent_glass = True
sc.cycles.film_transparent_roughness = 0.1
view(sc, 'Standard', None, 0.0)
log('device', dev, 'objects', len(bpy.data.objects))
for job in P['jobs']:
    v = cam(job['view'])
    k = job['scale']
    resolution(sc, round(v['w'] * k), round(v['h'] * k))
    x0, y0, w, h = job['rect']
    sc.render.use_border = True
    sc.render.use_crop_to_border = True
    sc.render.border_min_x = (x0 - v['x']) / v['w']
    sc.render.border_max_x = (x0 + w - v['x']) / v['w']
    sc.render.border_max_y = 1.0 - (y0 - v['y']) / v['h']
    sc.render.border_min_y = 1.0 - (y0 + h - v['y']) / v['h']
    for ly, obs in LAYER.items():
        for ob in obs:
            hit = lambda names: any(ly == n or (n.endswith('*') and ly.startswith(n[:-1])) for n in names)
            ob.visible_camera = hit(job['layers'])
            ob.hide_render = hit(job['hide']) and not hit(job['layers'])
    sc.frame_set(1)
    sc.render.use_motion_blur = bool(job.get('spin'))
    sc.render.motion_blur_shutter = 1.0
    sc.render.motion_blur_position = 'START'
    for i, deg in enumerate(job['swing']):
        studio(sc, deg)
        if job.get('lamps'):
            for ob in LIGHTS:
                ob.hide_render = True
            sc.world = None
            sc.view_settings.exposure = job.get('exposure', -3.0)
        # <look-dev>
        if P.get('groups_exr') and not job.get('lamps'):
            groups_exr(sc, os.path.join(OUT, '%s_%d.exr' % (job['name'], i)))
            continue
        # </look-dev>
        path = os.path.join(OUT, '%s_%d.png' % (job['name'], i))
        if os.path.isfile(path):
            continue
        # Moved into place once it is whole: a run that is cut short goes on from here.
        part = path[:-4] + '.part.png'
        save(sc, part, depth='16')
        os.replace(part, path)
done()
