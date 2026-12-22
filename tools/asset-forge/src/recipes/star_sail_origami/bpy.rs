//! The two Blender scripts of the sail film. Both run after `recipes::PRELUDE` and need only bpy and
//! the numpy that Blender ships.

/// The film of both wings as height grids: `film_l.npy` and `film_r.npy`, rows down and columns
/// outward from the mast. The long folds come from a thin-plate solver, the short crinkle from
/// Blender's cloth. CPU only: no render, no GPU device.
pub const HEIGHTS: &str = r##"
# The film of both wings as height grids (no render, no GPU). Lengths are screen px of the flat
# wing: x from the mast, y down, 0 on the wing's centre line.
import numpy as np, time
from numpy.fft import rfft2, irfft2, rfftfreq, fftfreq
SPAN, TALL, PPX, MARGIN = float(ARGS['span']), float(ARGS['tall']), int(ARGS['ppx']), float(ARGS['margin'])

def f4(a):
    return np.asarray(a, 'f4')

def noise(shape, corr, rng, along=1.0):
    """A smooth random field, sd 1: correlated over `corr` px, and `along` times that in x."""
    ky, kx = 2 * np.pi * fftfreq(shape[0])[:, None], 2 * np.pi * rfftfreq(shape[1])[None]
    f = irfft2(rfft2(f4(rng.standard_normal(shape))) * f4(np.exp(-((kx * along) ** 2 + ky ** 2) * corr * corr / 4)), s=shape)
    return f4(f / f.std())

def folds(p, nx=768, ny=256):
    """The long folds: a thin plate (Foeppl-von Karman) pulled from its fittings `src` (x, y, pull).
    The film is a little too long across the pull (`ec`, and `ec_end` more within `reach` of a
    fitting) and a little too short along it (`et`), so it buckles into folds that fan out of the
    fittings, `lam` px wide in the field and `lam_end` at a fitting. Preconditioned descent."""
    rng = np.random.default_rng(p['seed']); shape = (ny, nx)
    X, Y = np.meshgrid(f4(np.arange(nx) + 0.5 - (nx - SPAN) / 2), f4(np.arange(ny) + 0.5 - ny / 2))
    dx, dy, near = np.zeros(shape), np.zeros(shape), np.full(shape, 1e9)
    for x0, y0, q in p['src']:
        ax, ay = X - x0, Y - y0; r2 = ax * ax + ay * ay + 9.0
        dx += q * ax / r2; dy += q * ay / r2; near = np.minimum(near, np.sqrt(r2))
    n = np.maximum(np.hypot(dx, dy), 1e-9); dx, dy = dx / n, dy / n
    a = p['swirl'] * noise(shape, 60.0, rng); dx, dy = np.cos(a) * dx - np.sin(a) * dy, np.sin(a) * dx + np.cos(a) * dy
    lam, reach, et = p['lam'], p['reach'], p['et']
    e = (p['ec'] + p['ec_end'] * np.exp(-near / reach)) * np.clip(1 + p['patch'] * 0.7 * (noise(shape, 0.9 * lam, rng, 7.0) + noise(shape, 40.0, rng, 2.0)), 0.03, 2.8)
    grow = [f4(e * dy * dy - et * dx * dx), f4(e * dx * dx - et * dy * dy), f4(-(e + et) * dx * dy)]
    q = (lam / (2 * np.pi)) ** 4; K0 = p['ecrit'] / 2 / math.sqrt(q); B = K0 * q
    end = np.clip(np.exp(-np.maximum(X[0] + 20, 0) / reach) + np.exp(-np.maximum(SPAN + 20 - X[0], 0) / reach), 0, 1)
    K = f4(K0 * (1 + ((lam / p['lam_end']) ** 4 - 1) * end)[None] * np.exp(p['vary'] * noise(shape, 1.6 * lam, rng, 5.0)))
    kx, ky = f4(2 * np.pi * rfftfreq(nx))[None], f4(2 * np.pi * fftfreq(ny))[:, None]
    k2 = kx * kx + ky * ky; ik4 = 1 / np.maximum(k2 * k2, 1e-12); ik4[0, 0] = 0
    keep = (np.abs(kx) < 2 / 3 * np.pi) & (np.abs(ky) < 2 / 3 * np.pi); inv = lambda s: irfft2(s, s=shape)
    gh, gm, nu = [rfft2(g) for g in grow], [float(g.mean()) for g in grow], 0.3
    wh = rfft2(f4(0.02 * noise(shape, 3.0, rng))) * keep; v = np.zeros_like(wh)
    for it in range(int(p['steps'])):
        wx, wy, w = inv(1j * kx * wh), inv(1j * ky * wh), inv(wh); s = [0.5 * wx * wx, 0.5 * wy * wy, 0.5 * wx * wy]; load = min(1.0, (it + 1) / 80)
        ex, ey, exy = [rfft2(c) - load * g for c, g in zip(s, gh)]; mx, my, mxy = [float(c.mean()) - load * g for c, g in zip(s, gm)]
        ph = (ky * ky * ex + kx * kx * ey - 2 * kx * ky * exy) * ik4
        sxx = inv(ky * ky * ph) + (mx + nu * my) / (1 - nu * nu); syy = inv(kx * kx * ph) + (my + nu * mx) / (1 - nu * nu); sxy = -inv(kx * ky * ph) + mxy / (1 + nu)
        f = 1j * kx * rfft2(sxx * wx + sxy * wy) + 1j * ky * rfft2(sxy * wx + syy * wy) - B * k2 * k2 * wh - rfft2(K * w)
        stiff = float(max(np.abs(sxx).max(), np.abs(syy).max(), np.abs(sxy).max())) + 0.35 * float((s[0] + s[1]).max())
        v = 0.9 * v + 0.5 * keep / (B * k2 * k2 + stiff * k2 + 4 * K0) * f; wh = wh + v
        if not np.isfinite(mx):
            raise RuntimeError('the fold solver diverged at step %d' % it)
    return inv(wh).astype(float)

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

def sheet(fold, crinkle, p, m):
    """One wing's film: the folds with sharp crests, the crinkle in patches, and a slow billow.
    Each part is scaled to its rms slope in `m`."""
    nx, ny = int((SPAN + 2 * MARGIN) * PPX), int((TALL + 2 * MARGIN) * PPX)
    x, y = (np.arange(nx) + 0.5) / PPX - MARGIN, (np.arange(ny) + 0.5) / PPX - MARGIN
    def crest(w):
        a = np.percentile(w, 99); return a * np.exp(m['crest'] * (np.minimum(w / a, 1.25) - 1))
    q = crest(fold) - 0.7 * crest(-fold); q = cubic(q, y - TALL / 2 + q.shape[0] / 2 - 0.5, x + (q.shape[1] - SPAN) / 2 - 0.5)
    c = crinkle[::-1, ::-1] if p['turn'] else crinkle; cy, cx = m['cell']
    g = cubic(wide(c, m['soft']), (y + MARGIN) / cy + (c.shape[0] - 1 - (TALL + 2 * MARGIN) / cy) / 2, (x + MARGIN) / cx + p['from'])
    g = g - wide(g, 40.0); g = g / slope(g); rng = np.random.default_rng(p['patches']); g = g * np.clip(1 + m['patch'] * patchy((ny, nx), 26, 60, rng), 0.5, 2.0)
    b = patchy((ny, nx), 90, 150, rng)
    return q * (m['fold'] / slope(q)) + g * (m['crinkle'] / slope(g)) + b * (m['billow'] / slope(b))

t0 = time.time(); fine = crumple(ARGS['crumple']); log('crinkle', fine.shape, round(time.time() - t0, 1), 's')
for name in ('l', 'r'):
    p = ARGS['wings'][name]; z = sheet(folds(p['folds']), fine, p, ARGS['mix']); np.save(os.path.join(OUT, 'film_%s.npy' % name), f4(z))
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
