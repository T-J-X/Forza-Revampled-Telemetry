# how thin can the two lines get before the outline drops under 2.5:1 at the glance? Edge alone, on black.
import os, sys, numpy as np, cv2
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import car as C, render as R
c = R.common(); o = c["outline"]
X, Y = ((o[:, 0] + 1920 - 1192) / 4).astype(int), ((o[:, 1] + 1835 - 1508) / 4).astype(int)
def glance(L):
    y = L.reshape(R.H, R.SS, R.W, R.SS).mean((1, 3)); y = np.round(R.l2s(y) * 255) / 255; y = R.s2l(y)
    p = np.zeros((576, 1456)); p[7:567, 8:1448] = y
    return cv2.GaussianBlur(p.reshape(144, 4, 364, 4).mean((1, 3)), (0, 0), 1.5)
lum = float((R.hx(R.SECONDARY) / float(R.hx(R.SECONDARY) @ R.LUM)) @ R.LUM)
base = dict(R.EDGE)
from PIL import Image
crops = []
for n, (w0, w1, wall, lw, fw, pipe) in enumerate([(7.5, 2.0, .02, 2.7, 1.9, .04), (8, 2.0, .015, 2.6, 2.3, .03), (8.5, 2.0, .01, 2.9, 2.1, .02), (7.5, 2.5, .03, 2.5, 2.5, .03)]):
    C.WALL = (w0, w1); R.EDGE.update(wall=wall, lw=lw, fw=fw, pipe=pipe)
    E = [R.wall_profile(c[k], 1.0) for k in ("sil", "wing", "rear")]
    under = R.SM(0.5, 2.5, np.maximum(c["wing"], c["rear"])).ravel()[E[0]["i"]]
    for k in ("base", "core", "mask", "lip", "face"): E[0][k] = E[0][k] * (1 - under)
    c["edges"] = E; L = R.edge_light(-118.0)
    g = glance(L); hi = cv2.dilate(g, np.ones((5, 5)))[Y, X]; lo = cv2.erode(g, np.ones((13, 13)))[Y, X]; q = (hi + .05) / (lo + .05); j = int(q.argmin())
    s = L[L > .012]; print(f"{n}: wall {w0}..{w0+w1} clear {wall} lines {lw}/{fw}: contrast min {q.min():.2f} at {o[j]} p2 {np.percentile(q,2):.2f} median {np.median(q):.2f}; under 2.5 {100*(q<2.5).mean():.1f}%; lit p95 {np.percentile(s,95):.3f} max {s.max():.3f}", flush=True)
    y = L.reshape(R.H, R.SS, R.W, R.SS).mean((1, 3)); im = Image.fromarray((R.l2s(y) * 255 + .5).astype(np.uint8)); crops.append(im.crop((930, 40, 1270, 330)).resize((1020, 870), Image.NEAREST))
sheet = Image.new("L", (2052, 1752), 60)
for n, im in enumerate(crops): sheet.paste(im, ((n % 2) * 1032, (n // 2) * 882))
sheet.save(os.path.join(os.environ["ISO_CACHE"], "sweep.png"))
