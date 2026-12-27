import sys; sys.path.insert(0, sys.argv[1]); from opt4 import *
R2, R4, R3 = base("02_mid_cruise.png"), base("04_drift_braking.png"), base("h1_shift_held.png"); bx = dict(c=18, rh=12, half=65, L=.6, core=(21, 7, 30), floor=.04); ring = dict(al=5, wd=4, so=1.5); rows = []
for nm, rpm, R in [("squares 3,000", 3000, R2), ("squares 1,800", 1800, R2), ("hexagons 5,200", 5200, R2), ("twelve 7,400", 7400, R4)]:
    row = []
    for tl in (3.5, 5.0, 7.0, 9.0, 12.0):
        thr = .05 + .95 * (tl / 12) ** 2; d, im = dish(R, rpm, thr, min(rpm, 8700) / 8700, ring=ring, box=bx, level=.7 if rpm > 6300 else 1); print("%-16s tilt %4.1f  thr %3d%%  %s" % (nm, tl, thr * 100, st(im))); row.append(("%s, %d%% throttle (%.1f deg)" % (nm, thr * 100, tl), im))
    rows.append(row)
show(rows, sys.argv[1] + "/opt5.png", 1.25)
