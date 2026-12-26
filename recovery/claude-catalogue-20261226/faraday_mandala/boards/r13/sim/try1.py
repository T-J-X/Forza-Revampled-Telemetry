import sys; exec(open(sys.argv[1] + "/compose.py").read())
F = frame(W + "mockups/FaradayMandala/02_mid_cruise.png"); L, P = light(F); R = OLD[0]
r = np.abs(F - P)[(RR > 242) & (R[..., 3] > .99) & ~WIN]; print("plate against the frame off the band: mean %.5f p99 %.5f" % (r.mean(), np.percentile(r, 99)))
d, im = metal3(5200, .42, box=SHEEN); out = compose(F, R, im); save(out, sys.argv[1] + "/try1.png"); save(F, sys.argv[1] + "/try1_before.png")
