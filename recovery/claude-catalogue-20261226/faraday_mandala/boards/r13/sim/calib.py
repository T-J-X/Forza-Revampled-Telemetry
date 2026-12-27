import sys; sys.path.insert(0, sys.argv[1]); from metal import *; from count import count, lin as l2
PAL = hexc("#9AD8FF"); A0, SW = .75 * np.pi, 1.5 * np.pi
def today(d, rpm, thr, gain=.6, base=.04, top=8700):
    a, b = d.ring(10, 3, A0, SW * rpm / top, 1); E = np.full(3, 4 * .16 * np.sqrt(d.tilt / np.radians(12)))
    return d.F * (gain * PAL * a[..., None] + gain * base * PAL * b[..., None]) + d.key(E, az=-2.3562 + np.radians(25) * .18 / 1.5)
d = Dish(5200, .42, shift=8439); im = today(d, 5200, .42)
S = Image.open(sys.argv[2]).convert("RGB").crop((1920 - 210, 1835 - 210, 1920 + 210, 1835 + 210)); R = lin(np.asarray(S) / 255.)
m = (d.r > 132) & (d.r < 190); q = lambda I: [round(float(np.percentile(lum(I)[m], p)), 4) for p in (5, 25, 50, 75, 90, 95, 99)]
print("lam %.1f px, tilt %.2f deg" % (d.lam, np.degrees(d.tilt))); print("render", q(R)); print("model ", q(im)); print("corr", np.corrcoef(lum(R)[m], lum(im)[m])[0, 1])
Y = np.zeros((420, 420)); print("count render", count(lum(R), 209.5, 209.5, 125, 196)); print("count model ", count(lum(im), 209.5, 209.5, 125, 196))
side = np.concatenate([R, np.where(d.mask[..., None], im, 0)], 1); Image.fromarray((enc(side) * 255).round().astype(np.uint8)).resize((1680, 840), Image.LANCZOS).save(sys.argv[1] + "/calib.png")
