import sys; sys.path.insert(0, sys.argv[1]); from opt2 import *
def wall(im, d, frac, col=PAL, L=.34, bs=.35, r=METAL_R - 3.0, w=2.4):
    """The line at the wall: the metal's round edge always mirrors the band; its unlit part takes the ring's base."""
    a = (np.arctan2(d.y, d.x) - A0) % (2 * np.pi); f = np.radians(2); lit = np.clip((SW * frac - a) / f + .5, 0, 1) if frac > 0 else 0 * a; lit = np.maximum(lit, np.clip((a - 2 * np.pi) / f + .5, 0, 1) if frac > 0 else 0)
    k = np.exp(-.5 * ((d.r - r) / (w / 2)) ** 2) * d.mask; return im + (k * (bs + (1 - bs) * lit))[..., None] * at_lum(col, L)
def dish(R, rpm, thr, frac, col=PAL, tilt=None, level=1.0, az=-2.3562, ring=dict(al=5, wd=5, so=1.5), box=dict(L=.25), shift=8439, maxr=8700, brim_=True, kraw=None):
    d = Dish(rpm, thr, shift=shift, maxr=maxr, still=0, ease=1e-3, tilt=tilt); im = liquid(d, frac, col=col, box=box, az=az, level=level, **ring); im = wall(im, d, frac, col=col)
    core = np.clip(94 - d.r + .5, 0, 1)[..., None]; im = im * (1 - core)
    if brim_: im = brim(im, d, L=.22, az=az)
    out = np.where((d.r > 97.5)[..., None], im, R * 0 + R); ed = (d.r > 93) & (d.r <= 97.5); out[ed] = np.maximum(im, R)[ed]; return d, np.where(d.mask[..., None], out, R)
if __name__ == "__main__":
    R2, R4, R3 = base("02_mid_cruise.png"), base("04_drift_braking.png"), base("h1_shift_held.png"); rows = []; OR = hexc("#FF5A1F")
    for nm, ring in [("5 deg, 3 wide, soft 1", dict(al=5, wd=3, so=1)), ("5 deg, 4 wide, soft 1.5", dict(al=5, wd=4, so=1.5)), ("5 deg, 5 wide, soft 1.5", dict(al=5, wd=5, so=1.5))]:
        row = []
        for t, R, a, kw in [("squares 3,000 rpm, full throttle", R2, (3000, 1.0, 3000 / 8700), {}), ("hexagons 5,200 rpm, 42%", R2, (5200, .42, 5200 / 8700), {}), ("twelve-fold 7,100 rpm, 30%", R4, (7100, .30, 7100 / 8700), dict(level=.7)), ("shift held", R3, (8500, 1.0, 8500 / 8700), dict(col=OR, level=.4))]:
            d, im = dish(R, *a, ring=ring, **kw); print("%-26s %-34s %s" % (nm, t, st(im))); row.append((t + "; " + nm, im))
        rows.append(row)
    show(rows, sys.argv[1] + "/opt3.png", 1.5 if False else 2)
