import sys; exec(open(sys.argv[1] + "/compose.py").read())
F2 = frame(W + "mockups/FaradayMandala/02_mid_cruise.png"); c = lambda o: o[320 - 215:320 + 20, 700 - 215:700 + 20]; row = []
for nm, bx in [("no panel", None), ("wide .04", dict(BOX3, L=.04)), ("crescent 8..18 core 10, .10", dict(c=13, rh=5.5, half=85, L=.10, core=(9.5, 4.5, 70), floor=.0, er=3.0, ea=40.0)), ("crescent .2", dict(c=13, rh=5.5, half=85, L=.20, core=(9.5, 4.5, 70), floor=.0, er=3.0, ea=40.0))]:
    d, im = metal3(5200, .42, box=bx); im = im * near(d, 5200 / MAXR); print("%-30s %s" % (nm, st(im))); row.append(c(compose(F2, OLD[0], im)))
save(np.concatenate([np.concatenate(row[:2], 1), np.concatenate(row[2:], 1)], 0), sys.argv[1] + "/try5.png", 4)
for t in [(7.8, 9.8), (7.5, 9.5)]:
    TILT = (TILT[0], TILT[1], t)
    for thr in (.1, .3, .42, 1.0): d, im = metal_r13(7100, thr); print("twelve-fold", t, "thr %3d%% tilt %4.1f  %s" % (thr * 100, np.degrees(d.tilt), st(im)))
