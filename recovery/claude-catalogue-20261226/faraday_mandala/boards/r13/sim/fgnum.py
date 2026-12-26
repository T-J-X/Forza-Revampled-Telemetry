"""Film-bar numbers of each light: change round the lip (10-degree windows), the band, across the pod's frame, windows and necks."""
import sys; sys.path.insert(0, sys.argv[1]); from grade import *
from scipy.ndimage import map_coordinates
def ring(Y, r0, r1, n=720):
    a = np.arange(n) * 2 * np.pi / n; r = np.linspace(r0, r1, 12); x = 700 + r[:, None] * np.cos(a) - .5; y = 320 + r[:, None] * np.sin(a) - .5; v = map_coordinates(Y, [y, x], order=1).mean(0); k = 20; w = np.convolve(np.concatenate([v[-k:], v, v[:k]]), np.ones(k) / k, "same")[k:-k]; return w.max() / max(w.min(), 1e-5), w.max(), w.min(), int(np.degrees(a[w.argmax()]))
yy, xx = np.mgrid[:560, :1400]; X, Y0 = xx + .5 - 700, yy + .5 - 320
def rr(cx, w, h, r): qx, qy = np.abs(X - cx) - w / 2 + r, np.abs(Y0) - h / 2 + r; return np.hypot(np.maximum(qx, 0), np.maximum(qy, 0)) + np.minimum(np.maximum(qx, qy), 0) - r
G = float(sys.argv[2]); fr = (rr(-465, 318, 150, 64) < -3) & (rr(-465, 296, 98, 36) > 7); fr2 = (rr(465, 318, 150, 64) < -3) & (rr(465, 296, 98, 36) > 7); wn = rr(-465, 296, 98, 36) < -4; nk = (np.abs(X + 268) < 26) & (np.abs(Y0) < 40)
W = "C:/Users/Terry/Documents/fh6-worktrees/slot-3-faraday/assets/clusters/faraday_mandala/"
for n in ["old"] + ["a/beauty_%d" % i for i in range(6)] + ["b/beauty_0", "b/beauty_1"]:
    p = load(W + "hardware_0.png") if n == "old" else grade(load(D + n + ".png"), G); Y = p[..., :3] @ [.2126, .7152, .0722]; l = ring(Y, 205, 214); b = ring(Y, 223, 237); q = lambda m: np.percentile(Y[m], [5, 50, 95])
    f, g, w, k = q(fr), q(fr2), q(wn), q(nk); print("%-11s lip %5.1fx (%.3f..%.3f, top at %3d)  band %4.1fx (%.3f..%.3f)  pod L %.1fx (%.3f %.3f %.3f) R %.1fx  window %.4f..%.4f  neck %.1fx (%.3f)" % (n, l[0], l[2], l[1], l[3], b[0], b[2], b[1], f[2] / f[0], *f, g[2] / g[0], w[0], w[2], k[2] / k[0], k[1]))
