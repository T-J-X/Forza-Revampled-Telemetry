import sys; exec(open(sys.argv[1] + "/m3.py").read())
R2, R4, R3 = base("02_mid_cruise.png"), base("04_drift_braking.png"), base("h1_shift_held.png"); OR = hexc("#FF5A1F"); rows = []
for nm, rpm, R, sh in [("squares 3,000", 3000, R2, 0), ("hexagons 5,200", 5200, R2, 0), ("twelve-fold 7,100", 7100, R4, 0)]:
    row = []
    for thr in (.10, .42, 1.0):
        d, im = metal3(rpm, thr); print("%-18s thr %3d%% tilt %4.1f  %s" % (nm, thr * 100, np.degrees(d.tilt), st(im))); row.append(("%s, %d%% (%.1f deg)" % (nm, thr * 100, np.degrees(d.tilt)), put(R, d, im)))
    rows.append(row)
show(rows, sys.argv[1] + "/look3.png", 1.6)
