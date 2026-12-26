"""The hood unit folded to its slim position: brow, strip window and chin only (photo 05). CPU draft."""
import sys, time
from hw import *
from parts import *
from compose import *
import compose, hw


def slim_unit(c):
    top_y = lambda x: 56.0 + 40 * abs(x / 610) ** 2.5
    X0 = np.linspace(-600, 600, 61)
    out = rounded([(-640, 199), (-716, 168), (-700, 130)] + [(x, top_y(x)) for x in X0] + [(700, 130), (716, 168), (640, 199)],
                  [60, 40, 60] + [60] * 61 + [60, 40, 60])
    cov, d = outline_mask(c, out)
    up_pts = [p for p in out if p[1] < 150]
    xs = np.array([p[0] for p in up_pts]); ys = np.array([p[1] for p in up_pts]); o = np.argsort(xs)
    ytop = np.interp(c.X[0], xs[o], ys[o]).astype(np.float32)[None, :] * np.ones_like(c.Y)
    wt, wb = (lambda x: 88 + 17 * (x / 600) ** 2.4), 164
    X = np.linspace(-588, 588, 61)
    win = rounded([(-612, 122)] + [(x, wt(abs(x))) for x in X] + [(612, 122)] + [(584, 161), (0, 164), (-584, 161)], [8] + [30] * 61 + [8, 16, 900, 16])
    wc, wd = outline_mask(c, win)
    c.shade(gaussian_filter(cov, 8 * SS), 0.5)
    up = np.clip((c.Y - ytop) / 36.0, 0, 1)
    brow = 1.25 * (1 - up) ** 1.25 + 0.06
    chin = np.clip((c.Y - 164) / 34.0, 0, 1)
    ay = gaussian_filter(np.where(c.Y < 164, brow, 0.62 - 1.75 * chin ** 1.1).astype(np.float32), 2.0 * SS)
    n = tilt(ay, np.sign(c.X) * (0.95 * smooth(560, 720, np.abs(c.X)) ** 1.1))
    edge_out = np.clip(1 + d / 9.0, 0, 1)
    gy, gx = np.gradient(gaussian_filter(d, 1.0 * SS), 1.0 / SS)
    n[..., 0] += gx * edge_out ** 2 * 1.4
    n[..., 1] += gy * edge_out ** 2 * 1.4
    c.over(knee(carbon(c, norm(n), turn=0.16), 0.12, 0.35), cov)
    dist = gaussian_filter(wd, 1.1 * SS)
    gy, gx = np.gradient(dist, 1.0 / SS)
    lean = np.clip((dist + 3.4) / 3.4, 0, 1) * 2 - 1
    nl = norm(np.stack([gx * lean * 1.1, gy * lean * 1.1, np.ones_like(gx)], -1).astype(np.float32))
    c.shade(np.clip(1 - np.maximum(dist, 0) / 4.0, 0, 1) * (dist > 0), 0.55)
    c.over(knee(reflect_env(nl, 0.12)[..., None] * ALU * 0.85, 0.12, 0.35), aa(dist) * aa(-3.4 - dist) * cov)
    depth = np.clip((-3.4 - dist) / 11.0, 0, 1)
    nw = norm(np.stack([-gx, -gy, np.ones_like(gx)], -1).astype(np.float32))
    lv = 0.0012 + 0.060 * reflect_env(nw, 0.34) * (1 - depth) ** 1.3 * (depth < 1)
    c.over(lv[..., None] * np.array([0.95, 0.98, 1.04], np.float32), aa(dist + 3.4))


def slim(name, strobe=True, tag=None):
    s = STATES[name]
    W, H = 1480, 412
    c = Canvas(-W / 2, -H / 2, W, H)
    slim_unit(c)
    base_a = c.a.copy()
    g = Svg(-W // 2, -H // 2, W, H)
    lamp = strip(c, g, s, strobe, -416, 330, 127, 144.6, 14.5)
    g.t(-508, 127, s['gear'], 'Saira', 800, 50, '#FFFFFF' if s.get('shift') else GEAR_S, sx=1.12)
    g.t(478, 125, f"{s['mph']}", 'Saira', 700, 42, INK, sx=1.12, anchor='end')
    g.t(488, 139, 'MPH', 'Saira', 700, 14, INK, anchor='start', sx=1.1)
    lay(c, g, 'sl_' + (tag or name), bloom=[(6, 0.02)])
    lay(c, lamp, 'sm_' + (tag or name))
    logo(c, -170, 163, 340, 34, level=0.42)
    out = os.path.join(OUT, f'slim_{tag or name}.png')
    save(out, down(c.rgb), down(base_a[..., None])[..., 0])
    return out


if __name__ == '__main__':
    for n in sys.argv[1:]:
        t0 = time.time()
        off = n == 'limiter_off'
        print(slim('limiter' if off else n, strobe=not off, tag=n), f'{time.time() - t0:.0f} s', flush=True)
