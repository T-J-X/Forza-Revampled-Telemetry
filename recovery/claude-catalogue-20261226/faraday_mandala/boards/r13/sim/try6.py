import sys; exec(open(sys.argv[1] + "/compose.py").read())
F2 = frame(W + "mockups/FaradayMandala/02_mid_cruise.png"); c = lambda o: o[320 - 215:320 + 20, 700 - 215:700 + 20]; row = []; big = []
for nm, ring, bs in [("4/8 soft 1, base .45", dict(al=4, wd=8, so=1), .45), ("4/8 soft 2", dict(al=4, wd=8, so=2), .45), ("4/8 soft 3", dict(al=4, wd=8, so=3), .45), ("5/5 soft 2.5, base .35", dict(al=5, wd=5, so=2.5), .35)]:
    BS = bs; d, im = metal3(5200, .42, box=None, ring=ring); im = im * near(d, 5200 / MAXR); print("%-30s %s" % (nm, st(im))); o = compose(F2, OLD[0], im); row.append(c(o)); big.append(o[320 - 215:320 + 215, 700 - 215:700 + 215])
save(np.concatenate([np.concatenate(row[:2], 1), np.concatenate(row[2:], 1)], 0), sys.argv[1] + "/try6.png", 4); save(np.concatenate(big, 1), sys.argv[1] + "/try6_1to1.png")
