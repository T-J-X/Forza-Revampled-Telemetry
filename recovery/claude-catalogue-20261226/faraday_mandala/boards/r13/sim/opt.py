import sys; sys.path.insert(0, sys.argv[1]); from metal import *; from count import count
from PIL import ImageDraw, ImageFont
B = "D:/FH6/dashes/faraday_mandala/review/r13/baseline_6da2adaa/"; PAL = hexc("#9AD8FF"); A0, SW = .75 * np.pi, 1.5 * np.pi
def base(name): return lin(np.asarray(Image.open(B + name).convert("RGB").crop((1710, 1625, 2130, 2045))) / 255.)
def panel(d, az, lo=8, hi=22, half=50, L=.35, es=3.0):
    """One soft panel in the dark: `lo`..`hi` degrees off the view axis, `half` degrees wide each side of `az`; edges roll off over `es`."""
    th = np.degrees(np.arccos(np.clip(d.R[..., 2], -1, 1))); a = np.degrees((np.arctan2(d.R[..., 1], d.R[..., 0]) - az + np.pi) % (2 * np.pi) - np.pi)
    s = lambda x: np.clip(x, 0, 1) ** 2 * (3 - 2 * np.clip(x, 0, 1)); w = np.maximum(np.degrees(d.spread) * .5, es)
    return L * (s((th - lo + w) / (2 * w)) * s((hi - th + w) / (2 * w)) * s((half - np.abs(a) + 14) / 28))[..., None] * np.ones(3)
def soft_tilt(d, t0): return 1.0 if not t0 else np.minimum((d.slope / t0) ** 2, 1.0)
def metal(d, frac, col=PAL, gain=.6, al=5, wd=3, so=1, bs=.35, t0=6, key=False, pan=None, az=-2.3562):
    a, b = d.ring(al, wd, A0, SW * frac, so); w = np.asarray(soft_tilt(d, t0)); w = w[..., None] if w.ndim else w
    im = gain * col * (a[..., None] + bs * b[..., None]) * w
    if pan: im = im + panel(d, az, **pan)
    im = d.F * im
    if key: im = im + d.key(np.full(3, .64 * np.sqrt(d.tilt / np.radians(12))), az=az)
    return im
def over(R, d, im): m = (d.mask & (d.r > d.still))[..., None]; return np.where(m, im, R)
def show(rows, path, z=2):
    f = ImageFont.truetype("C:/Windows/Fonts/segoeui.ttf", 24); W = int(420 * z); img = Image.new("RGB", (W * len(rows[0]), (W + 34) * len(rows)), (20, 20, 24)); dr = ImageDraw.Draw(img)
    for j, row in enumerate(rows):
        for i, (t, im) in enumerate(row):
            img.paste(Image.fromarray((enc(im) * 255).round().astype(np.uint8)).resize((W, W), Image.LANCZOS), (i * W, j * (W + 34) + 34)); dr.text((i * W + 8, j * (W + 34) + 2), t, font=f, fill=(230, 230, 230))
    img.save(path)
def st(im): c = count(lum(im), 209.5, 209.5, 125, 196); return "net %.2f in %d, lit %.2f, p5 %.4f, mean %.3f" % (c["big"], c["pieces"], c["lit"], c["p5"], c["mean"])
if __name__ == "__main__":
    R = base("02_mid_cruise.png"); fr = 5200 / 8700; d = Dish(5200, .42, shift=8439); az = -2.3562 + np.radians(25) * .18 / 1.5
    A = metal(d, fr, al=10, bs=.04, t0=0, key=True, az=az); opts = [("today", A)]
    for t, kw in [("ring 5, base .04, no lobe", dict(bs=.04, t0=0)), ("ring 5, base .35, no lobe", dict(t0=0)), ("+ fall-off under 6 deg", dict()), ("+ panel 8 to 22 deg", dict(pan=dict(), az=az)), ("+ panel 6 to 24, wider, .5", dict(pan=dict(lo=6, hi=24, half=75, L=.5), az=az))]: opts.append((t, metal(d, fr, **kw)))
    for t, im in opts: print("%-30s %s" % (t, st(im)))
    o = [(t, over(R, d, im)) for t, im in opts]; show([o[:3], o[3:]], sys.argv[1] + "/opt1.png", 2)
