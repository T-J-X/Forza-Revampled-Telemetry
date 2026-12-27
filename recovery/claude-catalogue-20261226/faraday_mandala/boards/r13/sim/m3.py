"""Design r13 of the metal, second pass (gate terms of 12:32): one set of constants for the board, the note and the code."""
import sys; D = sys.argv[1]; exec(open(D + "/design.py").read().split('if __name__')[0])
RING = dict(al=5, wd=6, so=1)                        # the lamps cover 2..8 degrees off the axis: facets tilted 1..4 degrees
TILT = ((6.0, 10.0), (4.5, 10.5), (4.5, 9.0))        # steepest tilt just after the onset and at full throttle: squares, hexagons, twelve-fold
SPARK = (.65, 1.0)                                   # the lamps' light at the onset and at full throttle
BOX3 = dict(c=18, rh=14, half=75, L=.10, core=(20, 14, 60), floor=.2, er=6.0, ea=30.0)
def drive(thr): return float(np.sqrt(max(np.clip(thr, 0, 1) - .05, 0) / .95))
def tilt3(rpm, thr):
    e = drive(thr)
    if thr <= .05: return 0.0
    h, t = weights(rpm); m = lambda k: (TILT[0][k] + (TILT[1][k] - TILT[0][k]) * h) * (1 - t) + TILT[2][k] * t; return np.radians(m(0) + (m(1) - m(0)) * e)
def metal3(rpm, thr, col=PAL, shift=False, az=-2.3562, frac=None, box=BOX3, brim_=True, wall_L=.34, ring=None, lvl=None, still=0.0, ease=1e-3):
    tl = tilt3(rpm, thr); d = Dish2(rpm, thr, shift=SHIFT_RPM, still=still, ease=ease, tilt=tl); fr = rpm / MAXR if frac is None else frac; r = ring or RING
    if tl > 0:
        a, b = d.ring(r["al"], r["wd"], A0, SW * fr, r["so"]); g = GAIN * (level(rpm, shift) if lvl is None else lvl) * (SPARK[0] + (SPARK[1] - SPARK[0]) * drive(thr)); im = g * col * (a[..., None] + BS * b[..., None])
        if box: im = im + panel2(d, az, **box)
        im = d.F * im
    else: im = np.zeros(d.R.shape)
    im = wall(im, d, fr, col=col, L=wall_L, bs=BS)
    if brim_: im = im * (1 - np.clip(94 - d.r + .5, 0, 1)[..., None]); im = brim(im, d, L=.22, az=az)
    return d, im
def put(R, d, im, r0=97.5): ed = (d.r > r0 - 4.5) & (d.r <= r0); out = np.where((d.r > r0)[..., None], im, R); out[ed] = np.maximum(im, R)[ed]; return np.where(d.mask[..., None], out, R)
