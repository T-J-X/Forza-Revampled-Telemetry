"""Variant of the hood unit: carbon brow and chin, Alcantara cheeks and sill, a satin trim between them."""
import sys, time
from hw import *
from parts import *
import parts, compose, hw

def suede2(c, n, seed=5):
    """Black Alcantara: short nap, brushed patches, a velvet sheen where it turns away, no gloss."""
    rng = np.random.default_rng(seed)
    f = rng.normal(0, 1, c.X.shape).astype(np.float32)
    nap = gaussian_filter(f, (0.9 * SS, 0.35 * SS)); nap /= nap.std()
    big = gaussian_filter(rng.normal(0, 1, c.X.shape).astype(np.float32), (7 * SS, 16 * SS)); big /= big.std()
    key = np.clip((n * direction(115, 46)).sum(-1), 0, 1)
    fill = np.clip((n * direction(58, 28)).sum(-1), 0, 1)
    sheen = np.clip(1 - n[..., 2], 0, 1) ** 1.3
    v = 0.0035 + 0.026 * key ** 1.6 + 0.007 * fill + 0.095 * sheen * (0.2 + key)
    v = v * np.clip(1 + 0.26 * nap + 0.16 * big, 0.35, 2.0)
    return (v[..., None] * np.array([0.96, 0.98, 1.05], np.float32)).astype(np.float32)

_carbon = parts.carbon
def mixed(c, n, tow=12.0, gloss=1.0, turn=0.0):
    out = _carbon(c, n, tow, gloss, turn)
    ax = np.abs(c.X)
    line = -10 + 0.10 * (ax - 640)
    # the cheek is a padded roll: it turns towards the opening and away at the outer edge
    m = aa(line + 3.2 - c.Y)
    s = suede2(c, n)
    out = out * (1 - m[..., None]) + s * m[..., None]
    t = c.Y - line
    trim = aa(np.abs(t - 1.6) - 1.7)
    ny = np.clip((t - 1.6) / 1.7, -1, 1) * 0.8
    nt = norm(np.stack([n[..., 0], n[..., 1] + ny, n[..., 2]], -1).astype(np.float32))
    tr = knee(reflect_env(nt, 0.22)[..., None] * ALU * 0.9, 0.12, 0.35)
    groove = np.exp(-((t + 1.4) / 1.0) ** 2) + np.exp(-((t - 4.6) / 1.2) ** 2)
    out = out * (1 - 0.8 * np.clip(groove, 0, 1))[..., None]
    return out * (1 - trim[..., None]) + tr * trim[..., None]
parts.carbon = mixed

if __name__ == '__main__':
    t0 = time.time()
    compose.HERE_CACHE = None
    # bypass the cache of the all-carbon shell
    c = Canvas(-740, -206, 1480, 412); parts.unit(c)
    np.savez('_unit_cheeks.npz', rgb=c.rgb, a=c.a)
    save('t_cheeks.png', down(c.rgb)); print(time.time() - t0)
