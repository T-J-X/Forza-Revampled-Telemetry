import sys; exec(open(sys.argv[1] + "/compose.py").read())
from count import count as cnt
ph = Image.open(sys.argv[1] + "/p06_crop.png").convert("L"); g = np.asarray(ph).astype(float); P0 = Image.open("D:/FH6/dashes/faraday_mandala/research/references/kudrolli_gollub_1996_p06.png").convert("L"); print("photo page", P0.size, "lit", cnt(np.asarray(P0).astype(float), 557, 430, 150, 220, 1.2))
F = frame(W + "mockups/FaradayMandala/02_mid_cruise.png"); R = OLD[0]; tiles = []
c = lambda o: o[320 - 215:320 + 215, 700 - 215:700 + 215]
s = 36.1 / 24.5; k = P0.resize((int(P0.width * s), int(P0.height * s)), Image.LANCZOS); a = np.asarray(k).astype(float) / 255; cx, cy = int(557 * s), int(430 * s); pt = lin(a[cy - 215:cy + 215, cx - 215:cx + 215])[..., None] * np.ones(3) * .6
tiles.append(pt)
def T(hx): globals()["TILT"] = ((6.5, 10.0), hx, (7.0, 9.5))
for nm, ring, bs, hx in [("5/6/1 at 8.8, .35", dict(al=5, wd=6, so=1), .35, (6, 10.5)), ("4/8/1 at 8.8, .35", dict(al=4, wd=8, so=1), .35, (6, 10.5)), ("4/8/1 at 8.0, .5", dict(al=4, wd=8, so=1), .5, (5.5, 9.5)), ("4/8/1 at 7.2, .5", dict(al=4, wd=8, so=1), .5, (5, 8.5)), ("4/8/1 at 7.2, .7", dict(al=4, wd=8, so=1), .7, (5, 8.5))]:
    T(hx); BS = bs; d, im = metal3(5200, .42, box=SHEEN, ring=ring); im = im * near(d, 5200 / 8700, .5, 105); print("%-20s tilt %.1f %s" % (nm, np.degrees(d.tilt), st(im))); tiles.append(c(compose(F, R, im)))
save(np.concatenate([np.concatenate(tiles[:3], 1), np.concatenate(tiles[3:], 1)], 0), sys.argv[1] + "/try3.png", 1.45)
