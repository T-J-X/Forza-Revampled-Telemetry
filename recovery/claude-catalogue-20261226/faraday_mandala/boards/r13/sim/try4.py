import sys; exec(open(sys.argv[1] + "/compose.py").read())
F2, F4 = frame(W + "mockups/FaradayMandala/02_mid_cruise.png"), frame(W + "mockups/FaradayMandala/04_drift_braking.png"); rows = []; c = lambda o: o[320 - 215:320 + 215, 700 - 215:700 + 215]
for nm, rpm, F in [("squares 3,000", 3000, F2), ("hexagons 5,200", 5200, F2), ("twelve-fold 7,100", 7100, F4)]:
    row = []
    for thr in (.10, .42, 1.0): d, im = metal_r13(rpm, thr); print("%-18s thr %3d%% tilt %4.1f  %s" % (nm, thr * 100, np.degrees(d.tilt), st(im))); row.append(c(compose(F, OLD[0], im)))
    rows.append(np.concatenate(row, 1))
save(np.concatenate(rows, 0), sys.argv[1] + "/try4.png", 1.45)
