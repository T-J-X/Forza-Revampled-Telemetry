"""Board v4: puts the Blender ring (beauty, lamp pass, screen-light pass) and the car's logo over the TFT drawing.
usage: compose_v4.py TFT_DIR RING_DIR OUT_DIR [state,state...] [beauty index]     board tooling on D:, not repo code"""
import json, os, sys
import cv2
import numpy as np
from PIL import Image
TFT, RING, OUT = sys.argv[1:4]
ONLY = sys.argv[4].split(",") if len(sys.argv) > 4 and sys.argv[4] else None
KEY = int(sys.argv[5]) if len(sys.argv) > 5 else 0
REPO = os.environ["FH6_REPO"]
J = json.load(open(os.path.join(TFT, "states.json")))
CX, CY, RI = J["CX"], J["CY"], J["RI"]
s2l = lambda c: np.where(c <= .04045, c / 12.92, ((c + .055) / 1.055) ** 2.4)
l2s = lambda c: np.where(c <= .0031308, c * 12.92, 1.055 * np.clip(c, 0, None) ** (1 / 2.4) - .055)
LW = np.array([.2126, .7152, .0722])
def read16(p):
    import cv2
    im = cv2.imread(p, cv2.IMREAD_UNCHANGED); k = 65535. if im.dtype == np.uint16 else 255.
    im = im.astype(np.float32) / k
    return im[..., [2, 1, 0, 3]] if im.shape[2] == 4 else np.dstack([im[..., ::-1], np.ones(im.shape[:2], np.float32)])
def half(a): return (a[0::2, 0::2] + a[1::2, 0::2] + a[0::2, 1::2] + a[1::2, 1::2]) / 4
def plate(p):                       # linear, premultiplied, at 4K size
    a = read16(p); rgb = s2l(a[..., :3]); return half(np.dstack([rgb * a[..., 3:], a[..., 3:]]))
def knee(x, k=.45, cap=.75):        # one factor for all three channels, so the hue holds
    y = (x * LW).sum(-1); t = np.where(y > k, k + (cap - k) * (1 - np.exp(-(y - k) / (cap - k))), y); return x * (t / np.maximum(y, 1e-6))[..., None]
B = plate(os.path.join(RING, f"beauty_{KEY}.png")); N = B.shape[0]
B[..., :3] = knee(B[..., :3])
_l = (B[..., :3] @ LW)[B[..., 3] > .99]; P95, PEAK = float(np.percentile(_l, 95)), float(_l.max())
_d = min(1., .195 / P95, .35 / PEAK); METAL = {"real": 1., "dim": _d ** .5, "dark": _d}     # the shared Face light rule for metal
print(f"ring p50 {np.percentile(_l, 50):.3f} p95 {P95:.3f} peak {PEAK:.3f}; metal factor dim {METAL['dim']:.2f} dark {METAL['dark']:.2f}")
def opt(d):
    p = os.path.join(RING, "..", d, "emission.png"); return plate(p)[..., :3] if os.path.exists(p) else None
SET = os.path.basename(os.path.normpath(RING))      # ring_rigs, ring2_rigs, ...: its lamp and screen passes stand beside it
LAMP, SCR = opt(SET.replace("rigs", "lamps")), opt(SET.replace("rigs", "screen"))
yy, xx = np.mgrid[0:N, 0:N] + .5 - N / 2
R = np.hypot(xx, yy); ANG = np.degrees(np.arctan2(xx, -yy)) % 360
COL = {"white": (.88, .94, 1), "red": (1, .10, .05), "g1": (.15, .83, .40), "g2": (1, .70, .12), "g3": (1, .29, .11), "hot": (1, .95, .90)}
COL = {k: s2l(np.array(v)) for k, v in COL.items()}
logo = Image.open(os.path.join(REPO, "assets/logos/porsche_dial.png")).convert("RGBA")
bx = logo.getchannel("A").getbbox() if logo.getchannel("A").getextrema()[0] < 255 else logo.convert("L").getbbox(); logo = logo.crop(bx)
def logo_mask(w):
    h = round(logo.size[1] * w / logo.size[0]); a = logo.getchannel("A") if logo.getchannel("A").getextrema()[0] < 255 else logo.convert("L")
    return np.asarray(a.resize((w, h), Image.LANCZOS)).astype(np.float32) / 255
for name, st in J["states"].items():
    p = os.path.join(TFT, name + ".png")
    if (ONLY and name not in ONLY) or not os.path.exists(p): continue
    T = s2l(np.asarray(Image.open(p).convert("RGB")).astype(np.float32) / 255).astype(np.float32); cx = CX + st["slide"]
    # the logo zone in the disc's foot
    m = logo_mask(160); h, w = m.shape; x0, y0 = cx - w // 2, CY + 111 - h // 2
    lev = {"real": .60, "dim": .342, "dark": .195}[st["face"]]; col = s2l(np.array([.93, .96, 1.])); col = col * lev / (col @ LW)
    # a 4 px black keyline round it, as every other line in the disc has: the needle passes under it at idle
    big = np.pad(m, 6); d = cv2.dilate(big, cv2.getStructuringElement(cv2.MORPH_ELLIPSE, (9, 9))); d = cv2.GaussianBlur(d, (0, 0), .8)[..., None]
    T[y0 - 6:y0 + h + 6, x0 - 6:x0 + w + 6] *= 1 - d
    T[y0:y0 + h, x0:x0 + w] = T[y0:y0 + h, x0:x0 + w] * (1 - m[..., None]) + col * m[..., None]
    x0, y0 = cx - N // 2, CY - N // 2; win = T[y0:y0 + N, x0:x0 + N]
    # the face's own light, angle by angle, for the reflection in the barrel (read inside the rev band, so the strobing keystone never shows in the metal)
    if SCR is not None:
        ring = np.zeros((360, 3)); band = (R > 190) & (R < 211); ai = ANG.astype(int)
        for c in range(3):
            s = np.bincount(ai[band], win[..., c][band], 360); n = np.bincount(ai[band], minlength=360); ring[:, c] = s / np.maximum(n, 1)
        k = np.exp(-.5 * (np.arange(-24, 25) / 7.) ** 2); k /= k.sum()
        ring = np.stack([np.convolve(np.r_[ring[-24:, c], ring[:, c], ring[:24, c]], k, "valid") for c in range(3)], 1)
        i0 = np.floor(ANG).astype(int) % 360; fr = (ANG - np.floor(ANG))[..., None]; tint = ring[i0] * (1 - fr) + ring[(i0 + 1) % 360] * fr
    a = B[..., 3:] ; o = win * (1 - a) + B[..., :3] * METAL[st["face"]]
    if SCR is not None: o = o + SCR * tint * (R > RI + .3)[..., None]
    if LAMP is not None:
        for c, pi in enumerate(st["pipes"]):
            if pi["L"] <= 0: continue
            d = np.abs((ANG - c * 30 + 180) % 360 - 180) < 15; o = o + LAMP * (COL[pi["col"]] * pi["L"]) * d[..., None]
    T[y0:y0 + N, x0:x0 + N] = o
    os.makedirs(OUT, exist_ok=True)
    Image.fromarray((np.clip(l2s(T), 0, 1) * 255 + .5).astype(np.uint8)).save(os.path.join(OUT, name + ".png")); print("composed", name)
