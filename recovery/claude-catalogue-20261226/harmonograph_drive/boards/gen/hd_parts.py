"""HarmonographDrive hardware as meshes, in local 4K px (x right, y down, z to the viewer).
Four builders only, so that the asset-forge recipe can carry the same ones: loft (inset outlines, optionally bent round a
centre), turned (a lathe whose axis lies in the plane), ring (a lathe round z, optionally toothed) and disc (a small
height field, for slotted heads). Every builder returns dict(verts, faces, mats, smooth)."""
import math
D = math.pi / 180

def quads(n0, n1, m, mat, faces, mats, closed=True):
    for k in range(m if closed else m - 1):
        k2 = (k + 1) % m; faces.append([n0 + k, n0 + k2, n1 + k2, n1 + k]); mats.append(mat)

def fil(pts, segs=5):
    """profile with fillets: [(a, z, mat, radius)] -> [(a, z, mat)], plus support points so that flats stay flat under smooth shading"""
    out = []
    n = len(pts)
    for i, (a, z, m, r) in enumerate(pts):
        if i in (0, n - 1) or r <= 0:
            out.append((a, z, m)); continue
        pa, pz = pts[i - 1][:2]; na, nz = pts[i + 1][:2]
        ua, uz = pa - a, pz - z; va, vz = na - a, nz - z; lu, lv = math.hypot(ua, uz), math.hypot(va, vz)
        if lu < 1e-6 or lv < 1e-6: out.append((a, z, m)); continue
        ua, uz, va, vz = ua / lu, uz / lu, va / lv, vz / lv; c = max(-1, min(1, ua * va + uz * vz)); th = math.acos(c)
        if th < 1e-3 or math.pi - th < 1e-3: out.append((a, z, m)); continue
        t = min(r / math.tan(th / 2), 0.49 * lu, 0.49 * lv); rr = t * math.tan(th / 2)
        ba, bz = ua + va, uz + vz; lb = math.hypot(ba, bz); h = rr / math.sin(th / 2); ca, cz = a + ba / lb * h, z + bz / lb * h
        p0 = (a + ua * t, z + uz * t); p1 = (a + va * t, z + vz * t); a0 = math.atan2(p0[1] - cz, p0[0] - ca); a1 = math.atan2(p1[1] - cz, p1[0] - ca); d = (a1 - a0 + math.pi) % (2 * math.pi) - math.pi
        for j in range(segs + 1):
            q = a0 + d * j / segs; out.append((ca + rr * math.cos(q), cz + rr * math.sin(q), pts[i - 1][2] if j == 0 else m))
    # support points: a long straight band next to a fillet gets a point close to each of its ends
    res = []
    for i, p in enumerate(out):
        res.append(p)
        if i + 1 < len(out):
            q = out[i + 1]; L = math.hypot(q[0] - p[0], q[1] - p[1])
            if L > 1.6:
                for f in (0.35 / L, 1 - 0.35 / L): res.append((p[0] + (q[0] - p[0]) * f, p[1] + (q[1] - p[1]) * f, p[2]))
    return res

def loft(w, h, r, prof, seg=8, bend=None, crown=None, along=0, cap=None, sub=0):
    """rounded rectangle w x h, corner r. prof = [(inset, z, mat)] from the outside in. crown(x, y) is added to z where z > 0.
    bend = (r0, a_mid): x runs along the arc of radius r0 round the origin, y outwards. along = extra points on the long sides, sub = on all four (a crowned block needs them, or its short sides stay straight). cap = material of the last face"""
    V, F_, M = [], [], []; hw, hh = w / 2, h / 2; m = 0; rings = []
    for d, z, mat in prof:
        a, b = max(hw - d, 0.02), max(hh - d, 0.02); rr = min(max(r - d, 0.01), a, b); pts = []
        for sx, sy, a0 in ((1, 1, 0), (-1, 1, 90), (-1, -1, 180), (1, -1, 270)):
            for i in range(seg + 1): q = (a0 + 90 * i / seg) * D; pts.append((sx * (a - rr) + rr * math.cos(q), sy * (b - rr) + rr * math.sin(q)))
            if along and (sx, sy) in ((1, 1), (-1, -1)):   # the two long sides
                x0, y0 = pts[-1]; x1 = -sx * (a - rr)
                for i in range(1, along): pts.append((x0 + (x1 - x0) * i / along, y0))
            if sub:
                x0, y0 = pts[-1]; e = (-sx * (a - rr), y0) if (sx, sy) in ((1, 1), (-1, -1)) else (x0, -sy * (b - rr))
                for i in range(1, sub): pts.append((x0 + (e[0] - x0) * i / sub, y0 + (e[1] - y0) * i / sub))
        m = len(pts); rings.append(len(V))
        for x, y in pts:
            zz = z + (crown(x, y) if crown and z > 0 else 0.0)
            if bend: r0, am = bend; q = am * D + x / r0; V.append([(r0 + y) * math.cos(q), (r0 + y) * math.sin(q), zz])
            else: V.append([x, y, zz])
    for i in range(len(prof) - 1): quads(rings[i], rings[i + 1], m, prof[i][2], F_, M)
    if bend or along:   # a long cap would be a bad polygon: a strip of quads across it
        b0 = rings[-1]; n1 = seg + 1 + (along - 1 if along else 0); A = list(range(b0, b0 + n1)); B_ = list(range(b0 + n1, b0 + m)); B_.reverse()
        # corner fans fold into the strip: walk both sides from the +x end to the -x end
        up = [b0 + k for k in range(m)]; half = m // 2; s0 = seg // 2; L0 = [up[(s0 + k) % m] for k in range(half + 1)]; L1 = [up[(s0 - k) % m] for k in range(half + 1)]
        for k in range(half):
            f = [L0[k], L0[k + 1], L1[k + 1], L1[k]]; f = [v for j, v in enumerate(f) if v not in f[:j]]
            if len(f) > 2: F_.append(f); M.append(prof[-1][2] if cap is None else cap)
    else: F_.append([rings[-1] + k for k in range(m)]); M.append(prof[-1][2] if cap is None else cap)
    return dict(verts=V, faces=F_, mats=M, smooth=True)

def turned(axis, prof, n=72):
    """prof = [(s, radius, mat)] along +x (axis 'x') or +y (axis 'y')"""
    V, F_, M = [], [], []; rings = []
    for s, r, mat in prof:
        rings.append(len(V))
        for k in range(n):
            q = 2 * math.pi * k / n; c, z = max(r, 0.01) * math.cos(q), max(r, 0.01) * math.sin(q); V.append([s, c, z] if axis == 'x' else [c, s, z])
    for i in range(len(prof) - 1): quads(rings[i], rings[i + 1], n, prof[i][2], F_, M)
    return dict(verts=V, faces=F_, mats=M, smooth=True)

def ring(prof, n=288, teeth=0, depth=0.0, a0=0.0, a1=360.0):
    """prof = [(r, z, mat, tooth weight)] round z; teeth = coin edge: rounded grooves cut `depth` px into the weighted points"""
    V, F_, M = [], [], []; rings = []; n = teeth * 10 if teeth else n
    for p in prof:
        r, z, mat = p[:3]; w = p[3] if len(p) > 3 else 0.0; rings.append(len(V))
        for k in range(n):
            q = 2 * math.pi * k / n; g = (1 - abs(math.sin(teeth * q / 2)) ** 0.7) if teeth else 0.0; rr = r - depth * w * g; V.append([rr * math.cos(q), rr * math.sin(q), z - 0.35 * depth * w * g])
    for i in range(len(prof) - 1): quads(rings[i], rings[i + 1], n, prof[i][2], F_, M)
    return dict(verts=V, faces=F_, mats=M, smooth=True)

def disc(R, f, mat, rings=22, segs=96):
    V, F_, M = [[0, 0, f(0, 0)]], [], []
    for i in range(1, rings + 1):
        r = R * (i / rings) ** 0.8
        for k in range(segs): q = 2 * math.pi * k / segs; x, y = r * math.cos(q), r * math.sin(q); V.append([x, y, f(x, y)])
    for k in range(segs): F_.append([0, 1 + k, 1 + (k + 1) % segs]); M.append(mat)
    for i in range(rings - 1): quads(1 + i * segs, 1 + (i + 1) * segs, segs, mat, F_, M)
    return dict(verts=V, faces=F_, mats=M, smooth=True)

# ---------------------------------------------------------------- the parts of the dash
def arc(cx, r, h, n=9, lo=-1.0, hi=1.0): return [(cx + r * math.sin(q), h * math.cos(q)) for q in [(lo + (hi - lo) * i / (n - 1)) * math.pi / 2 for i in range(n)]]

def slot_head(R, dome, slot_w, slot_d, ang):
    c, s = math.cos(ang * D), math.sin(ang * D)
    def f(x, y):
        q = min(math.hypot(x, y) / R, 1.0); z = dome * (1 - q ** 2.4); u = abs(-x * s + y * c); e = max(0.0, min(1.0, (slot_w / 2 + 0.35 - u) / 0.7)); return z - slot_d * e
    return f

def build(L, rough=(0.10, 0.22)):
    """-> (materials, parts) of one layout. Heights: scale 0, channel 2 to 12, bobs 0 to 18, card 8 to 14, rods and rail on an axis at 24, blocks to 36, maker's plate 30 to 38"""
    full = L['name'] == 'full'; B, A, C, rl, pl = L['B'], L['A'], L['C'], L['rail'], L['plate']; P = []; by = L['bobY']; top = rl['y']; AX = 24.0
    def add(name, mesh, at, z, mats, rot=0.0): P.append(dict(name=name, mesh=mesh, at=at, z=z, mats=mats, rot=rot))
    BR, SA, ST, SD, BK, EN = 'brass', 'brass_satin', 'steel', 'steel_dark', 'black', 'enamel'
    def pillow(hw, hh, deg):   # a hand-polished face: full tilt `deg` at the narrow edges, a third of it at the ends of the long side
        t = math.tan(deg * D); kx, ky = (t, t / 3) if hw < hh else (t / 3, t)
        return lambda x, y: -(hw * kx * (x / hw) ** 2 + hh * ky * (y / hh) ** 2) / 2
    def block(name, x, y, w, h, r, z0, z1, roll, deg, mat=BR):
        pr = fil([(0, 0, 0, 0), (0, z1 - z0, 0, roll), (min(w, h) / 2 - .05, z1 - z0, 0, 0)], 7); n = 10; last = pr[-1]; pr = pr[:-2]; d0 = pr[-1][0]   # the flat's end and the support point before it make way for even steps
        pr += [(d0 + (last[0] - d0) * i / n, z1 - z0, 0) for i in range(1, n + 1)]
        add(name, loft(w, h, r, pr, 8, crown=pillow(w / 2, h / 2, deg), sub=14), (x, y), z0, [mat])
    # rail: one turned bar with a ball at each end, standing proud of its collars
    x1 = rl['x']; R = rl['r']; bal = 11.0; pf = [(-x1 - 6 - bal, 0.01, 0)] + [(-x1 - 6 - bal * math.cos(q), bal * math.sin(q), 0) for q in [i * math.pi / 2 / 12 for i in range(1, 22)]]
    pf = [p for p in pf if p[0] < -x1 + 3.2]; pf += [(-x1 + 4.0, 6.0, 0), (-x1 + 5.0, 6.0, 0), (-x1 + 6.2, R, 0), (-x1 + 6.6, R, 0)]; pf = pf + [(x, R, 0) for x in range(int(-x1 + 40), int(x1 - 39), 40)]
    left = [p for p in pf if p[0] < 0]; pf = left + [(0, R, 0)] + [(-s, r, m) for s, r, m in reversed(left)]; add('rail', turned('x', pf), (0, top), AX, [BR])
    for sd in (-1, 1):
        tag = 'l' if sd < 0 else 'r'; cx = sd * L['bobs']
        if full:
            add('post_' + tag, turned('y', [(-40, 6, 0), (-30, 6, 0), (-10, 6, 0), (0, 6, 0)]), (sd * (x1 - 14), top), AX, [BR]); block('knuckle_' + tag, sd * (x1 - 14), top, 26, 26, 3, 10, 36, 3.2, 20); add('kscrew_' + tag, disc(4.6, slot_head(4.6, 1.6, 1.3, 1.3, 20 + 50 * sd), 0), (sd * (x1 - 14), top), 35.0, [SD])
        y0, y1 = top, by - B['r'] + 6; add('rod_' + tag, turned('y', [(y, 5.5, 0) for y in (0, 20, 60, 100, y1 - y0 - 30, y1 - y0)]), (cx, y0), AX, [BR])
        block('cross_' + tag, cx, top, 44, 28, 3, 10, 36, 4.0, 20); add('cscrew_' + tag, disc(6.2, slot_head(6.2, 2.0, 1.5, 1.7, 38 * sd), 0), (cx, top), 35.2, [SD])
        block('collar_' + tag, cx, by - B['r'] - 4, 26, 22, 3, 12, 32, 3.4, 22)
        # bob: coin edge | groove | half-round | dark ledge | polished chamfer | black well
        g = B['glass']; Ro = B['r']; w = Ro - g; k0 = Ro - .36 * w; k1 = k0 - .07 * w; t1 = g + .22 * w; t0 = t1 + .05 * w
        ed = [(k0, 6.0, 0, 0), (k0, 13.2, 0, 0)] + [(k0 + (Ro - k0) * (1 - math.cos(q)) ** .8 * .98 + .2, 13.2 + 1.6 * math.sin(min(q * 2, math.pi / 2)) - 9.5 * (1 - math.cos(q)), 0, min(1.0, .35 + q)) for q in [i * math.pi / 2 / 9 for i in range(1, 10)]] + [(Ro, 0.0, 0, 1.0), (Ro, -4.0, 0, 1.0)]
        add('coin_' + tag, ring(ed, teeth=B['teeth'], depth=1.5), (cx, by), 0, [SA])
        mid, hw = (k1 + t0) / 2, (k1 - t0) / 2; add('round_' + tag, ring([(mid - hw, 4, 0)] + [(a, 11.5 + 4.2 * z / 1.0 if False else 11.5 + z, 0) for a, z in arc(mid, hw, 5.2, 13)] + [(mid + hw, 4, 0)]), (cx, by), 0, [BR])
        add('chamfer_' + tag, ring([(g, -8, 1), (g, 6.2, 0)] + [(g + (t1 - g) * u, 6.2 + 6.6 * (u ** .72), 0) for u in (.08, .2, .35, .5, .65, .8, .92)] + [(t1, 12.8, 0), (t1 + .3, 12.6, 1), (t1 + .35, 3, 1)]), (cx, by), 0, [BR, BK])
        add('well_' + tag, ring([(0.01, -2, 0), (g + 1, -2, 0)], n=96), (cx, by), 0, [BK]); add('gap_' + tag, ring([(t1, 3.5, 0), (k0 + .6, 3.5, 0)]), (cx, by), 0, [BK])
        lr, lw = B['lampR'], B['lampW'] / 2; add('tube_' + tag, ring([(lr + lw * math.cos(q), lw * math.sin(q), 0) for q in [i * math.pi / 14 for i in range(15)]]), (cx, by), -1.0, ['opal'])
        # rev arc: channel with polished lips round a dark glass tube; on the full layout an enamel scale outside it
        am = 180.0 if sd < 0 else 0.0; Ls = A['sweep'] * D * A['r'] + 2 * A['cap']; hw = A['w'] / 2
        ch = fil([(0, 0, 0, 0), (0, 10, 0, 1.5), (3.0, 10, 0, 1.2), (3.0, 3.2, 1, 0), (3.4, 2.6, 1, 0)], 5); add('channel_' + tag, loft(Ls, A['w'], 7.0, ch, 7, bend=(A['r'], am), along=90, cap=1), (cx, by), 2, [ST, BK])
        tr = 4.6; tb = [(max(0.0, 6.0 - tr * math.cos(q)), 1.0 + tr * math.sin(q), 0) for q in [i * math.pi / 2 / 8 for i in range(9)]]; add('pipe_' + tag, loft(Ls - 2, A['w'] - 2 * 4.4, 5.8, [(d, z, 0) for d, z in [(tr * (1 - math.cos(q)), 1.0 + tr * math.sin(q)) for q in [i * math.pi / 2 / 8 for i in range(8)]]], 7, bend=(A['r'], am), along=90), (cx, by), 4, ['pipe'])
        if A['c1']:
            wd = A['c1'] - A['c0']; rm = (A['c1'] + A['c0']) / 2; Lc = (A['sweep'] + 2 * A['over']) * D * rm; en = fil([(0, -3, 0, 0), (0, 3.4, 0, 1.0), (2.4, 3.4, 0, 1.0), (3.4, 2.4, 1, .5), (6, 2.4, 1, 0)], 5)
            add('scale_' + tag, loft(Lc, wd, 3.0, en, 5, bend=(rm, am), along=90, cap=1), (cx, by), 0, [ST, EN])
        for f in (.12, .5, .88):
            a = (A['a0'] + f * A['sweep']) if sd < 0 else (180 - A['a0'] - f * A['sweep']); r0, r1 = Ro - 3, A['r'] - hw + 1.5; add(f'stub_{tag}_{int(f * 100)}', turned('x', [(r0, 4.6, 0), (r0 + 3, 4.6, 0), (r0 + 3.6, 3.4, 0), (r1 - 3.6, 3.4, 0), (r1 - 3, 4.6, 0), (r1, 4.6, 0)], 40), (cx, by), 6, [SD], rot=a)
    # card: a thick plate of dark glass, clamped at the top, resting on two feet
    ge = fil([(0, 0, 0, 0), (0, 6, 0, 1.6), (4.2, 6, 0, 0)], 6); add('card', loft(2 * C['hw'], 2 * C['hh'], C['rad'], ge + [(4.3, 6, 1)], 8, cap=1), (C['cx'], C['cy']), 8, ['glass_edge', BK])
    ct, cb = C['cy'] - C['hh'], C['cy'] + C['hh']
    for sd in (-1, 1):
        tag = 'l' if sd < 0 else 'r'; yb = ct + 24; block('clip_' + tag, sd * L['clip'], (top + yb) / 2, 34, yb - top, 4, 15, 23, 3.2, 24); kx, ky = sd * L['clip'], ct + 11
        kn = [(9.0, 0, 0, 1.0), (9.0, 3.6, 0, 1.0), (8.6, 4.6, 0, .9), (7.8, 5.2, 0, .5), (6.9, 5.3, 0, 0), (6.5, 4.7, 1, 0), (6.2, 4.6, 1, 0), (4.5, 4.9, 1, 0), (2.5, 5.2, 1, 0), (.01, 5.3, 1, 0)]; add('knob_' + tag, ring(kn, teeth=26, depth=1.3), (kx, ky), 22.2, [SA, BR])
        block('foot_' + tag, sd * L['foot'], cb - 1, 38, 18, 3, 6, 21, 3.0, 24)
    # maker's plate: a moulded brass frame (lip, cove, half-round, wall) round black lacquer
    fr = [(0, -6, 0), (0, 2.6, 0)] + [(1.2 - 1.2 * math.cos(q), 2.6 + 1.2 * math.sin(q), 0) for q in [i * math.pi / 2 / 5 for i in range(1, 6)]] + [(1.7, 3.7, 0), (2.1, 3.0, 0)] + [(4.5 - 2.4 * math.cos(q), 3.0 + 3.2 * math.sin(q), 0) for q in [i * math.pi / 12 for i in range(1, 12)]] + [(6.95, 2.6, 1), (7.0, .9, 1), (7.5, .7, 1)]
    add('maker', loft(2 * pl['hw'], 2 * pl['hh'], 7, fr, 8, cap=1), (0, pl['y']), 32, [BR, 'lacquer'])
    for sd in (-1, 1): add('mscrew_' + ('l' if sd < 0 else 'r'), disc(4.4, slot_head(4.4, 1.5, 1.2, 1.2, 25 + 60 * sd), 0), (sd * (pl['hw'] - 16), pl['y']), 32.8, [BR])
    return P

def weight(k):
    """a black iron drum on its rod, seen from the side, held by a brass thumbscrew (sprite: it slides with the gear)"""
    P = []; e = [(-14, .01, 0), (-14, 26.5, 0), (-13.3, 27.8, 0), (-11.6, 28.8, 0), (-10.8, 29, 0), (1.4, 29, 0), (1.9, 28.7, 0), (2.4, 27.4, 0), (3.4, 27.4, 0), (3.9, 28.7, 0), (4.4, 29, 0), (10.8, 29, 0), (11.6, 28.8, 0), (13.3, 27.8, 0), (14, 26.5, 0), (14, .01, 0)]
    P.append(dict(name='drum', mesh=turned('y', e, 120), at=(0, 0), z=24, mats=['iron'], rot=0.0)); kn = [(7.5, 0, 0, 1.0), (7.5, 3.4, 0, 1.0), (7.1, 4.3, 0, .9), (6.4, 4.8, 0, .5), (5.7, 4.9, 0, 0), (5.3, 4.3, 1, 0), (3.5, 4.6, 1, 0), (.01, 4.9, 1, 0)]
    P.append(dict(name='wknob', mesh=ring(kn, teeth=24, depth=1.2), at=(0, -.5), z=52.6, mats=['brass_satin', 'brass'], rot=0.0)); return P
