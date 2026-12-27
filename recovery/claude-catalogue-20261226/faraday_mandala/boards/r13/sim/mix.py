"""Mixes the single-light renders offline: loads one set as linear light, applies powers, grades and measures. mix.py <E14> [a|b]"""
import sys, json, os; sys.path.insert(0, sys.argv[1]); from grade import lin, enc, load; import numpy as np; from PIL import Image; from scipy.ndimage import map_coordinates
D = "D:/FH6/dashes/faraday_mandala/renders/2026-12-22_look-plate-v25/"; N = json.load(open(sys.argv[1] + "/../look25/names.json"))
def cache(s):
    f = sys.argv[1] + "/lights_%s.npz" % s
    if not os.path.isfile(f):
        A = [load(D + "%s/beauty_%d.png" % (s, i)).astype(np.float32) for i in range(len(N))]; np.savez_compressed(f, a=A[0][..., 3], **{n: a[..., :3] * 32 for n, a in zip(N, A)})
    return np.load(f)
def mix(L, w): return sum(float(v) * L[k] for k, v in w.items())
def grade(c, g, knee=.12, cap=.34):
    c = c * g; Y = c @ np.array([.2126, .7152, .0722]); s = cap - knee; r = np.where(Y > knee, knee + s * (1 - np.exp(-(Y - knee) / s)), Y); return c * (r / np.maximum(Y, 1e-9))[..., None]
yy, xx = np.mgrid[:560, :1400]; X, Y0 = xx + .5 - 700, yy + .5 - 320
def rr(cx, w, h, r): qx, qy = np.abs(X - cx) - w / 2 + r, np.abs(Y0) - h / 2 + r; return np.hypot(np.maximum(qx, 0), np.maximum(qy, 0)) + np.minimum(np.maximum(qx, qy), 0) - r
FR = {s: (rr(x, 318, 150, 64) < -3) & (rr(x, 306, 108, 41) > 2) for s, x in (("L", -465), ("R", 465))}; NK = {s: (np.abs(X - x * 274) < 27) & (np.abs(Y0) < 41) for s, x in (("L", -1), ("R", 1))}; WN = {s: rr(x, 296, 98, 36) < -4 for s, x in (("L", -465), ("R", 465))}; BZ = {s: (rr(x, 306, 108, 41) < 0) & (rr(x, 296, 98, 36) > 0) for s, x in (("L", -465), ("R", 465))}
def ring(Y, r0, r1, n=720):
    a = np.arange(n) * 2 * np.pi / n; r = np.linspace(r0, r1, 10); v = map_coordinates(Y, [320 + r[:, None] * np.sin(a) - .5, 700 + r[:, None] * np.cos(a) - .5], order=1).mean(0); k = 20; w = np.convolve(np.concatenate([v[-k:], v, v[:k]]), np.ones(k) / k, "same")[k:-k]; return w.max() / max(w.min(), 1e-5), w.min(), w.max(), int(np.degrees(a[w.argmax()]))
def report(c, a, nm=""):
    Y = c @ np.array([.2126, .7152, .0722]); q = lambda m: np.percentile(Y[m], [5, 50, 95]); f = lambda r: "%.1fx (%.3f..%.3f @%d)" % r; h = lambda m: "%.1fx (%.3f %.3f %.3f)" % ((lambda v: (v[2] / max(v[0], 1e-5), *v))(q(m)))
    print("%-10s lip in %s land %s out %s band %s\n           pod L %s R %s neck L %s R %s\n           edge L %s window L %s R %s  all p95 %.3f max %.2f" % (nm, f(ring(Y, 203.5, 206)), f(ring(Y, 208.3, 212)), f(ring(Y, 212.5, 215.8)), f(ring(Y, 223, 237)), h(FR["L"]), h(FR["R"]), h(NK["L"]), h(NK["R"]), h(BZ["L"]), h(WN["L"]), h(WN["R"]), np.percentile(Y[a > .5], 95), Y.max()))
