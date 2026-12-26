import sys; exec(open(sys.argv[1] + "/m3.py").read())
R2, R4, R3 = base("02_mid_cruise.png"), base("04_drift_braking.png"), base("h1_shift_held.png"); OR = hexc("#FF5A1F"); rows = []
TILT = ((6.5, 10.0), (6.0, 10.5), (7.0, 9.5)); faint = dict(BOX3, L=.03)
for nm, rpm, R, bx in [("squares 3,000", 3000, R2, None), ("squares 3,000, sheen .03", 3000, R2, faint), ("hexagons 5,200", 5200, R2, None), ("hexagons, sheen .03", 5200, R2, faint), ("twelve-fold 7,100", 7100, R4, None)]:
    row = []
    for thr in (.10, .42, 1.0):
        d, im = metal3(rpm, thr, box=bx); print("%-26s thr %3d%% tilt %4.1f  %s" % (nm, thr * 100, np.degrees(d.tilt), st(im))); row.append(("%s, %d%% (%.1f deg)" % (nm, thr * 100, np.degrees(d.tilt)), put(R, d, im)))
    rows.append(row)
show([rows[0], rows[1], rows[3], rows[4]], sys.argv[1] + "/look4.png", 1.2)
