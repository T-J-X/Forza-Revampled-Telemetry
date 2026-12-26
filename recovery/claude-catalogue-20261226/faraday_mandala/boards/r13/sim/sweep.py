"""How the joined net depends on the waves' steepest tilt and on the lamp ring, without the panel."""
import sys, time; sys.argv.append(""); D = sys.argv[1]; src = open(D + "/design.py").read().split('if __name__')[0]; exec(src)
RINGS = {"5/4/1.5": dict(al=5, wd=4, so=1.5), "5/6/1": dict(al=5, wd=6, so=1), "4/6/1": dict(al=4, wd=6, so=1), "3.5/7/1 (disc)": dict(al=3.5, wd=7, so=1)}
CASES = [("squares 3000", 3000), ("hexagons 5200", 5200), ("twelve 7400", 7400)]
TILTS = (3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 14)
t0 = time.time()
for nm, rpm in CASES:
    ds = [Dish2(rpm, .5, shift=SHIFT_RPM, still=0, ease=1e-3, tilt=np.radians(t)) for t in TILTS]
    print(nm, "lambda %.1f px" % ds[0].lam, " tilts", TILTS)
    for rn, r in RINGS.items():
        out = []
        for d in ds:
            a, b = d.ring(r["al"], r["wd"], A0, SW * rpm / MAXR, r["so"]); im = d.F * (GAIN * PAL * (a[..., None] + BS * b[..., None])); im = wall(im, d, rpm / MAXR, L=.34, bs=BS); im = im * (1 - np.clip(94 - d.r + .5, 0, 1)[..., None])
            c = count(lum(im), 209.5, 209.5, 125, 196); out.append("%.2f/%3d/%.2f" % (c["big"], c["pieces"], c["lit"]))
        print("  %-15s %s" % (rn, "  ".join(out)))
print("%.0f s" % (time.time() - t0))
