import sys; exec(open(sys.argv[1] + "/compose.py").read())
F2 = frame(W + "mockups/FaradayMandala/02_mid_cruise.png"); q = lambda o: o[320 - 215:320 + 20, 700 - 215:700 + 20]; c = lambda o: o[320 - 215:320 + 215, 700 - 215:700 + 215]; row, big = [], []; YEL = at_lum(hexc("#FFD100"), lum(PAL))
for nm, k in [("tinted base .45, no head", dict(base=.45, head=0)), ("base .12 + head .10", dict()), ("base .05 + head .15", dict(base=.05, head=.15)), ("yellow brand, base .12 + head .10", dict(col=YEL))]:
    d, im = metal_r13(5200, .42, **k); print("%-34s %s" % (nm, st(im))); o = compose(F2, OLD[0], im, recolor=YEL if "yellow" in nm else None); row.append(q(o)); big.append(c(o))
save(np.concatenate([np.concatenate(row[:2], 1), np.concatenate(row[2:], 1)], 0), sys.argv[1] + "/try7.png", 4); save(np.concatenate(big, 1), sys.argv[1] + "/try7_1to1.png")
