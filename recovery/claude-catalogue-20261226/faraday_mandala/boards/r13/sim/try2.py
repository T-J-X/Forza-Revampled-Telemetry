import sys; exec(open(sys.argv[1] + "/compose.py").read())
F = frame(W + "mockups/FaradayMandala/02_mid_cruise.png"); R = OLD[0]; row = []
d, im = metal3(5200, .42, box=SHEEN); c = lambda o: o[320 - 245:320 + 245, 700 - 245:700 + 245]
for nm, deep, reach in [("even light", 0, 90), ("falls to .55 on the far side", .45, 100), ("falls to .4", .6, 110)]:
    m = im * near(d, 5200 / 8700, deep, reach) if deep else im; print(nm, st(m)); row.append(c(compose(F, R, m)))
save(np.concatenate(row, 1), sys.argv[1] + "/try2.png", 1.33)
