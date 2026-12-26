import sys; sys.path.insert(0, sys.argv[1]); import metal as M; from opt4 import *
src = open(sys.argv[1] + "/metal.py").read().replace("th = np.pi * i / 6;", "th = np.pi * i / 6 + TURN;"); ns = {"TURN": 0.0, "__name__": "m2"}; exec(compile(src, "metal2", "exec"), ns)
import opt3
class D2(ns["Dish"]): pass
opt3.Dish = D2; R2, R4 = base("02_mid_cruise.png"), base("04_drift_braking.png"); bx = dict(c=18, rh=12, half=65, L=.6, core=(21, 7, 30), floor=.04); ring = dict(al=5, wd=4, so=1.5); rows = []
for deg_ in (0, 15, 30, 45):
    ns["TURN"] = np.radians(deg_); row = []
    for nm, rpm, thr, R in [("squares 3,000", 3000, .37, R2), ("squares 3,000", 3000, 1.0, R2), ("squares 1,800", 1800, .6, R2), ("hexagons 5,200", 5200, .42, R2), ("twelve 7,400", 7400, .6, R4)]:
        d, im = opt3.dish(R, rpm, thr, rpm / 8700, ring=ring, box=bx, level=.7 if rpm > 6300 else 1); row.append(("%s, %d%%, turned %d" % (nm, thr * 100, deg_), im))
    rows.append(row)
show(rows, sys.argv[1] + "/opt6.png", 1.25)
