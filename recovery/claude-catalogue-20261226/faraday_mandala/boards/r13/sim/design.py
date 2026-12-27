"""Design r13 of the metal, on the CPU copy: the constants the board, the note and the code share."""
import sys; sys.path.insert(0, sys.argv[1]) if len(sys.argv) > 1 else None
from opt4 import *
import opt2, opt3
TURN = np.radians(15.0); ns = {"TURN": TURN, "__name__": "m2"}; exec(compile(open(sys.argv[1] + "/metal.py").read().replace("th = np.pi * i / 6;", "th = np.pi * i / 6 + TURN;"), "metal2", "exec"), ns); Dish2 = ns["Dish"]
RING = dict(al=5, wd=4, so=1.5); BOX = dict(c=18, rh=12, half=65, L=.6, core=(21, 7, 30), floor=.04); BS, GAIN = .35, .6
SHIFT_RPM, MAXR, IDLE = 8439.0, 8700.0, 900.0; TOPS = (8.0, 12.0, 9.0)  # steepest tilt at full throttle: squares, hexagons, twelve-fold
def weights(rpm, idle=IDLE, top=SHIFT_RPM):
    sp = top - idle; f = lambda b: float(np.clip((rpm - b) / min(300, sp / 3) + .5, 0, 1)); return f(idle + sp / 3), f(idle + 2 * sp / 3)
def max_tilt(rpm): h, t = weights(rpm); lo = TOPS[0] + (TOPS[1] - TOPS[0]) * h; return lo + (TOPS[2] - lo) * t
def level(rpm, shift=False): return .4 if shift else (.7 if rpm >= .75 * SHIFT_RPM else 1.0)
def scene(R, rpm, thr, col=PAL, shift=False, az=-2.3562, frac=None, brim_=True, flat=False, wall_L=.34):
    tl = 0.0 if flat else tilt_of(thr, max_tilt(rpm)); d = Dish2(rpm, thr, shift=SHIFT_RPM, still=0, ease=1e-3, tilt=tl); fr = rpm / MAXR if frac is None else frac
    im = liquid(d, fr, col=col, box=BOX, az=az, level=level(rpm, shift), bs=BS, **RING) if tl > 0 else np.zeros(d.R.shape); im = wall(im, d, fr, col=col, L=wall_L * (1 if not shift else 1), bs=BS)
    im = im * (1 - np.clip(94 - d.r + .5, 0, 1)[..., None]); im = brim(im, d, L=.22, az=az) if brim_ else im; ed = (d.r > 93) & (d.r <= 97.5); out = np.where((d.r > 97.5)[..., None], im, R); out[ed] = np.maximum(im, R)[ed]; return d, np.where(d.mask[..., None], out, R)
if __name__ == "__main__":
    R1, R2, R4, R3 = base("01_idle.png"), base("02_mid_cruise.png"), base("04_drift_braking.png"), base("h1_shift_held.png"); OR = hexc("#FF5A1F"); rows = []
    for nm, rpm, R in [("squares 1,800", 1800, R2), ("squares 3,000", 3000, R2), ("hexagons 5,200", 5200, R2), ("twelve 7,400", 7400, R4), ("shift held 8,500", 8500, R3)]:
        row = []
        for thr in (.12, .25, .42, .7, 1.0):
            sh = rpm == 8500; d, im = scene(R, rpm, thr, shift=sh, col=OR if sh else PAL); print("%-18s thr %3d%% tilt %4.1f  %s" % (nm, thr * 100, np.degrees(d.tilt), st(im))); row.append(("%s, %d%% (%.1f deg)" % (nm, thr * 100, np.degrees(d.tilt)), im))
        rows.append(row)
    show(rows, sys.argv[1] + "/design.png", 1.25)
