//! The two Blender scripts of the sail film. Both run after `recipes::PRELUDE` and need only bpy and
//! the numpy that Blender ships.

/// The film of both wings as height grids: `film_l.npy` and `film_r.npy`, rows down and columns
/// outward from the mast. The long folds are drawn as tension makes them, fanning out of the
/// fittings; the short crinkle comes from Blender's cloth. CPU only: no render, no GPU device.
pub const HEIGHTS: &str = r##"
# The film of both wings as height grids (no render, no GPU). Lengths are screen px of the flat
# wing: x from the mast, y down, 0 on the wing's centre line.
import numpy as np, time
from numpy.fft import rfft2, irfft2, rfftfreq, fftfreq
SPAN, TALL, PPX, MARGIN = float(ARGS['span']), float(ARGS['tall']), int(ARGS['ppx']), float(ARGS['margin'])

def f4(a):
    return np.asarray(a, 'f4')

def step(a, b, v):
    q = np.clip((v - a) / (b - a), 0, 1); return q * q * (3 - 2 * q)

def crease(z, X, Y, x0, y0, angle, length, width, steep, rng, free):
    """Adds one tension fold to the heights `z`: from (x0, y0) at `angle` over `length` px. It bends
    and kinks a little, widens from its start to `width` px and more, and dies out. One side is a
    steep wall of slope `steep`, the other a long shallow flank. `free` folds also grow in slowly."""
    c, s = math.cos(angle), math.sin(angle); u, v = (X - x0) * c + (Y - y0) * s, (Y - y0) * c - (X - x0) * s
    m = (u > 0) & (u < length) & (np.abs(v) < 0.16 * length + 3 * width); u, v = u[m], v[m]
    kinks, turns = np.sort(rng.uniform(0.12, 0.9, 3)) * length, rng.normal(0, 0.055, 3); line = rng.normal(0, 0.05) / length * u * u
    for at, turn in zip(kinks, turns):
        line = line + turn * np.maximum(u - at, 0)
    q, t = u / length, v - line; w = width * (0.35 + q ** 0.6) * (1 - 0.55 * q ** 3)
    grow = step(0, 0.30, q) * (1 - step(0.55, 1, q)) if free else step(0, 0.10, q) * (1 - q ** 1.7)
    wall, flank = np.maximum(0.30 * w, 0.8), np.maximum(w, 1.6)
    z[m] += steep * grow * wall * np.maximum(np.where(t > 0, 1 - t / flank, 1 + t / wall), 0) * (1 if rng.random() < 0.62 else -1)

def tension(p, X, Y, rng):
    """The folds of one wing: a fan out of each fitting (x, y, count, first and last angle in deg,
    shortest and longest), the ones along the wing the longest, and free folds between them."""
    z = np.zeros(X.shape)
    for x0, y0, n, a0, a1, short, long in p['fans']:
        for j in range(int(n)):
            a = math.radians(a0 + (a1 - a0) * (j + rng.uniform(0.15, 0.85)) / n)
            along = max(1 - abs(math.degrees(math.atan2(math.sin(a), abs(math.cos(a))))) / 75, 0)
            size = (short + (long - short) * along ** 1.5) * rng.uniform(0.6, 1.15)
            crease(z, X, Y, x0 + rng.normal(0, 2.5), y0 + rng.normal(0, 3), a, size, rng.uniform(4, 9), rng.uniform(0.28, 0.62), rng, False)
    for _ in range(int(p['free'])):
        x0, y0 = rng.uniform(60, 560), rng.uniform(-70, 70); a = math.radians(rng.choice([-1, 1]) * rng.uniform(6, 34))
        crease(z, X, Y, x0, y0, a, rng.uniform(45, 150), rng.uniform(3.5, 8), rng.uniform(0.22, 0.5), rng, True)
    return z

def crumple(p):
    """The short crinkle: a sheet with a jittered mesh that grows by `growth` inside a fixed border
    (Blender cloth, CPU). Returns its heights in px, one row of vertices per row."""
    nx, ny = int(p['nx']), int(p['ny']); c = 0.0135; W, H = nx * c, ny * c; rng = np.random.default_rng(p['seed'])
    sc = reset(); sc.gravity = (0.0, 0.0, 0.0)
    gx, gy = np.meshgrid(np.linspace(-W / 2, W / 2, nx + 1), np.linspace(-H / 2, H / 2, ny + 1))
    jx, jy = rng.uniform(-0.33 * c, 0.33 * c, gx.shape), rng.uniform(-0.33 * c, 0.33 * c, gx.shape); jx[:, [0, -1]] = 0; jy[[0, -1], :] = 0
    V = np.stack([gx + jx, gy + jy, rng.normal(0, 1, gx.shape) * 0.0006], -1).reshape(-1, 3)
    i = np.arange(len(V)).reshape(ny + 1, nx + 1); a, b, d, e = i[:-1, :-1].ravel(), i[:-1, 1:].ravel(), i[1:, 1:].ravel(), i[1:, :-1].ravel()
    flip = rng.random(a.size) < 0.5
    T = np.concatenate([np.where(flip[:, None], np.stack([a, b, d], 1), np.stack([a, b, e], 1)), np.where(flip[:, None], np.stack([a, d, e], 1), np.stack([b, d, e], 1))])
    me = bpy.data.meshes.new('crumple'); me.vertices.add(len(V)); me.vertices.foreach_set('co', f4(V).ravel())
    me.loops.add(len(T) * 3); me.loops.foreach_set('vertex_index', T.astype('i4').ravel())
    me.polygons.add(len(T)); me.polygons.foreach_set('loop_start', np.arange(0, len(T) * 3, 3, dtype='i4')); me.update(calc_edges=True); me.validate()
    ob = bpy.data.objects.new('crumple', me); bpy.context.collection.objects.link(ob); bpy.context.view_layer.objects.active = ob
    pin = ob.vertex_groups.new(name='pin'); pin.add(np.nonzero((np.abs(V[:, 0]) > W / 2 - 1.5 * c) | (np.abs(V[:, 1]) > H / 2 - 1.5 * c))[0].tolist(), 1.0, 'REPLACE')
    cl = ob.modifiers.new('Cloth', 'CLOTH'); s = cl.settings; s.quality = 6; s.mass = 0.15; s.bending_model = 'ANGULAR'
    s.tension_stiffness = s.compression_stiffness = 40; s.shear_stiffness = 20; s.bending_stiffness = float(p['bending'])
    s.tension_damping = s.compression_damping = s.shear_damping = 5; s.bending_damping = 0.5; s.air_damping = 1.0
    s.effector_weights.gravity = 0.0; s.vertex_group_mass = 'pin'; s.pin_stiffness = 1.0; s.shrink_min = s.shrink_max = -float(p['growth'])
    cl.collision_settings.use_collision = cl.collision_settings.use_self_collision = False
    n = int(p['frames']); sc.frame_start, sc.frame_end = 1, n; cl.point_cache.frame_start, cl.point_cache.frame_end = 1, n
    for f in range(1, n + 1):
        sc.frame_set(f)
    m = ob.evaluated_get(bpy.context.evaluated_depsgraph_get()).data; q = np.empty(len(V) * 3, 'f4'); m.vertices.foreach_get('co', q)
    return q.reshape(-1, 3)[:, 2].reshape(ny + 1, nx + 1).astype(float) * 100.0

def cubic(a, ty, tx):
    """Catmull-Rom samples of `a` at the rows `ty` and the columns `tx`."""
    for ax, t in ((0, ty), (1, tx)):
        i = np.floor(t).astype(int); u = t - i; n = a.shape[ax]; b = 0.0
        w = ((-0.5 * u + 1) * u - 0.5) * u, (1.5 * u - 2.5) * u * u + 1, ((-1.5 * u + 2) * u + 0.5) * u, (0.5 * u - 0.5) * u * u
        for k in range(4):
            c = np.take(a, np.clip(i - 1 + k, 0, n - 1), axis=ax); b = b + (c * w[k][:, None] if ax == 0 else c * w[k][None])
        a = b
    return a

def wide(a, s):
    """The Gaussian mean of `a` over `s` samples, with reflected edges."""
    for ax in (0, 1):
        b = np.moveaxis(a, ax, 0); n = b.shape[0]; p = min(int(3 * s) + 1, n - 1); w = np.exp(-0.5 * (np.arange(-p, p + 1) / s) ** 2); w /= w.sum()
        b = np.concatenate([b[p:0:-1], b, b[-2:-p - 2:-1]]); m = b.shape[0] + 2 * p
        a = np.moveaxis(np.fft.irfft(np.fft.rfft(b, axis=0, n=m) * np.fft.rfft(w, n=m)[:, None], axis=0, n=m)[2 * p:2 * p + n], 0, ax)
    return a

def patchy(shape, sy, sx, rng):
    """A smooth random field, sd 1, correlated over `sy` by `sx` samples, without a wrap."""
    H, W = shape; M, N = int(H + 6 * sy), int(W + 6 * sx); ky, kx = 2 * np.pi * fftfreq(M)[:, None], 2 * np.pi * rfftfreq(N)[None]
    f = irfft2(rfft2(rng.standard_normal((M, N))) * np.exp(-0.5 * ((ky * sy) ** 2 + (kx * sx) ** 2)), s=(M, N))[3 * sy:3 * sy + H, 3 * sx:3 * sx + W]
    return f / f.std()

def slope(z):
    gy, gx = np.gradient(z, 1.0 / PPX); return float(np.sqrt((gx * gx + gy * gy).mean()))

def sheet(crinkle, p, m):
    """One wing's film: the tension folds, the crinkle in patches, and a slow billow. The last two
    are scaled to their rms slopes in `m`."""
    nx, ny = int((SPAN + 2 * MARGIN) * PPX), int((TALL + 2 * MARGIN) * PPX)
    x, y = (np.arange(nx) + 0.5) / PPX, (np.arange(ny) + 0.5) / PPX; rng = np.random.default_rng(p['seed'])
    X, Y = np.meshgrid(x - MARGIN, y - MARGIN - TALL / 2); z = wide(tension(p, X, Y, rng), 0.55 * PPX)
    c = crinkle[::-1, ::-1] if p['turn'] else crinkle; cy, cx = m['cell']
    g = cubic(wide(c, m['soft']), y / cy + (c.shape[0] - 1 - (TALL + 2 * MARGIN) / cy) / 2, x / cx + p['from'])
    g = g - wide(g, 40.0); g = g * np.clip(1 + m['patch'] * patchy((ny, nx), 26, 60, rng), 0.6, 2.0); b = patchy((ny, nx), 70, 60, rng)
    return z + g * (m['crinkle'] / slope(g)) + b * (m['billow'] / slope(b))

t0 = time.time(); fine = crumple(ARGS['crumple']); log('crinkle', fine.shape, round(time.time() - t0, 1), 's')
for name in ('l', 'r'):
    z = sheet(fine, ARGS['wings'][name], ARGS['mix']); np.save(os.path.join(OUT, 'film_%s.npy' % name), f4(z))
    log('film', name, z.shape, 'rms slope', round(slope(z), 3), 'range', round(float(z.min()), 1), round(float(z.max()), 1), 'px', round(time.time() - t0, 1), 's')
print('FORGE-OK')
"##;

/// The film sheets folded along the Miura creases and rendered at every fold step (Cycles, one
/// picture per wing and step): `step_KK_l.png` and `step_KK_r.png`, 16-bit RGBA.
pub const SAIL: &str = r##"
# Both wings at every fold step: the film sheets folded along the Miura creases and rendered as
# aluminised film. Lengths are screen px (100 px = 1 BU). Sheet axes: x from the root, y down.
# Screen axes: x right, y down, z toward the viewer.
import numpy as np, time
PANELS, GAMMA = int(ARGS['panels']), math.pi / 3
ROOT, SPAN, SIDE = float(ARGS['root']), float(ARGS['span']), float(ARGS['side'])
PPX, MARGIN, BLEED, ROUND = float(ARGS['ppx']), float(ARGS['margin']), float(ARGS['bleed']), float(ARGS['round'])
W, H, SS, ROWS = int(ARGS['cell'][0]), int(ARGS['cell'][1]), int(ARGS['ss']), int(ARGS['rows'])
B = SPAN / PANELS / math.sin(GAMMA)
S0, V0 = B * math.sin(GAMMA), B * math.cos(GAMMA)

def zigzag(x):
    """The panel under sheet x, the share of it, and the sheet's zigzag there."""
    i = np.clip(np.floor(x / S0), 0, PANELS - 1).astype(int); a = x / S0 - i
    return i, a, np.where(i % 2 == 0, a, 1 - a) * V0

def fold(x, y, th, side):
    """Sheet points on the wing folded to the angle `th`, with the normals of their facets."""
    c, t, s, sg = math.cos(th), math.tan(GAMMA), math.sin(th), math.sin(GAMMA); d = math.sqrt(1 + c * c * t * t)
    h, w, l, v = SIDE * s * sg, B * c * t / d, SIDE * math.sqrt(max(0.0, 1 - s * s * sg * sg)), B / d
    i, a, z = zigzag(x); row = (y - z >= SIDE).astype(int); b = (y - z) / SIDE - row; even = i % 2 == 0
    p = np.stack([side * (ROOT + (i + a) * w), (row + b) * l + np.where(even, a, 1 - a) * v - (2 * l + v) / 2, np.where(row == 0, b, 1 - b) * h], 1)
    n = np.empty_like(p)
    for e in (True, False):
        for r in (0, 1):
            f = np.cross([side * w, v if e else -v, 0.0], [0.0, l, h if r == 0 else -h]); n[(even == e) & (row == r)] = f / np.linalg.norm(f) * np.sign(f[2])
    return p, n

def folded(film, th, side, taut):
    """The film on the folded wing in Blender units: its creases rounded over `ROUND` px, its height
    (times `taut`) along the normal."""
    x, y, z, _ = film; p, n = fold(x, y, th, side)
    for k in range(6):
        q, m = fold(x + ROUND * math.cos(math.pi / 6 * (2 * k + 1)), y + ROUND * math.sin(math.pi / 6 * (2 * k + 1)), th, side); p += q; n += m
    p = p / 7 + n / np.linalg.norm(n, axis=1, keepdims=True) * (z[:, None] * taut)
    return np.stack([p[:, 0], -p[:, 1], p[:, 2]], 1) * 0.01

def load_film(path):
    """The sheet's points (x, y, height) and triangles, cut to the wing and its bleed."""
    z = np.load(path).astype(float); ny, nx = z.shape; x, y = np.meshgrid((np.arange(nx) + 0.5) / PPX - MARGIN, (np.arange(ny) + 0.5) / PPX - MARGIN)
    i = np.arange(nx * ny).reshape(ny, nx); p, q, r, s = i[:-1, :-1].ravel(), i[:-1, 1:].ravel(), i[1:, 1:].ravel(), i[1:, :-1].ravel()
    x, y, z, tris = x.ravel(), y.ravel(), z.ravel(), np.concatenate([np.stack([p, s, r], 1), np.stack([p, r, q], 1)])
    v = y - zigzag(x)[2]; keep = (x > -BLEED) & (x < SPAN + BLEED) & (v > -BLEED) & (v < 2 * SIDE + BLEED)
    tris = tris[keep[tris].all(1)]; used = np.unique(tris); new = np.full(len(x), -1); new[used] = np.arange(len(used))
    return x[used], y[used], z[used], new[tris]

def film_object(name, film, mat):
    n, t = len(film[0]), film[3]; me = bpy.data.meshes.new(name); me.vertices.add(n)
    me.loops.add(len(t) * 3); me.loops.foreach_set('vertex_index', t.astype('i4').ravel())
    me.polygons.add(len(t)); me.polygons.foreach_set('loop_start', np.arange(0, len(t) * 3, 3, dtype='i4'))
    me.polygons.foreach_set('use_smooth', np.ones(len(t), dtype=bool)); me.update(calc_edges=True)
    me.materials.append(mat); return link(bpy.data.objects.new(name, me))

def sky(path):
    """What the film mirrors at one step: raw RGB floats in Blender's environment layout."""
    px = np.ones((ROWS * 2 * ROWS, 4), 'f4'); px[:, :3] = np.fromfile(path, 'f4').reshape(-1, 3)
    im = bpy.data.images.new('sky', 2 * ROWS, ROWS, float_buffer=True, alpha=False); im.colorspace_settings.name = 'Non-Color'
    im.pixels.foreach_set(px.ravel()); im.update()
    wd = bpy.data.worlds.new('sky'); wd.use_nodes = True; nt = wd.node_tree; nt.nodes.clear()
    out, bg, tx = node(nt, 'ShaderNodeOutputWorld'), node(nt, 'ShaderNodeBackground'), node(nt, 'ShaderNodeTexEnvironment', image=im)
    lk(nt, tx.outputs['Color'], bg.inputs['Color']); lk(nt, bg.outputs[0], out.inputs['Surface']); return wd, im

sc = reset()
mat, nt = new_mat('film'); bs, out = node(nt, 'ShaderNodeBsdfPrincipled'), node(nt, 'ShaderNodeOutputMaterial'); lk(nt, bs.outputs[0], out.inputs['Surface'])
bs.inputs['Base Color'].default_value = (0.913, 0.922, 0.924, 1.0); bs.inputs['Metallic'].default_value = 1.0; bs.inputs['Roughness'].default_value = float(ARGS['rough'])
wings = {}
for side, name in ((-1, 'l'), (1, 'r')):
    film = load_film(ARGS['films'] + '/film_%s.npy' % name); wings[side] = (name, film, film_object('wing_' + name, film, mat))
resolution(sc, W * SS, H * SS); cam = ortho_cam(sc, W * 0.01)
dev = 'dry' if ARGS.get('dry') else gpu_cycles(sc, samples=int(ARGS['samples']), denoise=False, bounces=8)
sc.cycles.sample_clamp_indirect = 20.0; sc.render.filter_size = 1.0; view(sc, 'Standard')
t0 = time.time(); log('device', dev, 'points', {n: len(f[0]) for n, f, _ in wings.values()})
for k in ARGS['steps']:
    wd, im = sky(ARGS['skies'] + '/sky_%02d.f32' % k); sc.world = wd
    for side, (name, film, ob) in wings.items():
        ob.data.vertices.foreach_set('co', folded(film, math.radians(ARGS['theta'][k]), side, ARGS['taut'][k]).astype('f4').ravel()); ob.data.update()
        for s, w in wings.items():
            w[2].hide_render = s != side
        cam.location = (side * (ROOT + SPAN / 2) * 0.01, 0.0, 20.0)
        if dev != 'dry':
            save(sc, os.path.join(OUT, 'step_%02d_%s.png' % (k, name)))
    bpy.data.worlds.remove(wd); bpy.data.images.remove(im)
log('steps', len(ARGS['steps']), round(time.time() - t0, 1), 's')
print('FORGE-OK')
"##;
