# Count the net: the share of the lit area that hangs together, on the ring of waves (SKILLS.md, "Count the net").
import sys, numpy as np
from PIL import Image
from scipy.ndimage import label, gaussian_filter
def lin(a): a = a / 255.0; return np.where(a <= .04045, a / 12.92, ((a + .055) / 1.055) ** 2.4)
def lum(path, box=None):
    im = Image.open(path).convert("RGB")
    if box: im = im.crop(box)
    a = lin(np.asarray(im, dtype=np.float64)); return a @ np.array([.2126, .7152, .0722])
def count(Y, cx, cy, r0, r1, blur=0):
    if blur: Y = gaussian_filter(Y, blur)
    y, x = np.mgrid[:Y.shape[0], :Y.shape[1]]; r = np.hypot(x - cx, y - cy); m = (r >= r0) & (r <= r1)
    v = Y[m]; lit = m & (Y > .2 * np.percentile(v, 99)); lab, n = label(lit, np.ones((3, 3)))
    sizes = np.bincount(lab.ravel())[1:]; big = sizes.max() if n else 0
    return dict(big=round(big / max(lit.sum(), 1), 3), pieces=n, lit=round(lit.sum() / m.sum(), 3), p5=round(float(np.percentile(v, 5)), 4), p50=round(float(np.percentile(v, 50)), 4), p95=round(float(np.percentile(v, 95)), 3), p99=round(float(np.percentile(v, 99)), 3), mean=round(float(v.mean()), 4))
if __name__ == "__main__":
    P = "D:/FH6/dashes/faraday_mandala/research/references/kudrolli_gollub_1996_p06.png"
    g = np.asarray(Image.open(P).convert("L"), dtype=np.float64)
    for b in (1.2, 2.0): print("photo 1a blur", b, count(g, 557, 430, 150, 220, b))
    for p in sys.argv[1:]:
        print(p.replace("\\", "/").split("/")[-1], count(lum(p), 1920, 1835, 125, 196))
