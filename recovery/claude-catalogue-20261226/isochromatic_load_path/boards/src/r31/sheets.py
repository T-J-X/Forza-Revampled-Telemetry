# r3.1: the one picture Lead · Design asked for, and the compact at the GT-R's size.
import os, sys
import cv2
import numpy as np
from PIL import Image, ImageDraw, ImageFont
B = "D:/FH6/dashes/isochromatic_load_path/boards/"; S = os.environ["ISO_CACHE"] + "/states/"; O = B + "r31/"
FT = os.path.join(os.environ["FH6_REPO"], "assets/fonts/inter/Inter[opsz,wght].ttf")
def f(s, w=500):
    t = ImageFont.truetype(FT, s)
    try: t.set_variation_by_axes([min(32, max(14, s)), w])
    except Exception: pass
    return t
def lin(im):
    c = np.asarray(im.convert("RGB"), np.float32) / 255
    return np.where(c <= .04045, c / 12.92, ((c + .055) / 1.055) ** 2.4).astype(np.float32)
def srgb(a):
    a = np.clip(a, 0, 1); a = np.where(a <= .0031308, a * 12.92, 1.055 * np.power(a, 1 / 2.4) - .055)
    return Image.fromarray((a * 255 + .5).astype(np.uint8), "RGB")
def scaled(im, w, h, interp=cv2.INTER_AREA):
    return srgb(cv2.resize(lin(im), (w, h), interpolation=interp))
env = lambda n: Image.open(f"{S}{n}_env.png").convert("RGB")
G, T = (150, 158, 168), (224, 232, 240)
def label(d, x, y, t, s=22, c=G, w=500): d.text((x, y), t, font=f(s, w), fill=c)

def rounded(w, h, r):
    k = 4; m = Image.new("L", (w * k, h * k)); ImageDraw.Draw(m).rounded_rectangle([0, 0, w * k - 1, h * k - 1], r * k, fill=255); return m.resize((w, h), Image.LANCZOS)

def gtr(n):
    """the compact at the GT-R's own size, in the car (1:1 crop), and as a full frame for the glance test"""
    a = Image.open("D:/FH6/orchestrators/scrim/compact/gtr_box_1to1.png").convert("RGB"); bx, by, bw, bh = 538, 362, 526, 237
    ImageDraw.Draw(a).rounded_rectangle([bx - 3, by - 3, bx + bw + 3, by + bh + 3], 38, fill=(5, 5, 6))
    c = scaled(env("compact_" + n).crop((120, 10, 1320, 550)), bw, bh); a.paste(c, (bx, by), rounded(bw, bh, int(80 * bw / 1200)))
    k = Image.new("RGB", (3840, 2160)); k.paste(c, (1920 - bw // 2, 1835 - bh // 2)); k.save(f"{S}gtr_{n}.png", compress_level=1)
    return a

def one():
    W, h, g, top = 1440, 560, 24, 44; cw, ch = 952, 500
    s = Image.new("RGB", (W * 2 + g, 3 * (h + top) + top + ch), (10, 11, 13)); d = ImageDraw.Draw(s)
    for i, (n, t) in enumerate((("02_mid_cruise_white", "Cruise: 5,200 rpm"), ("04_drift_braking_white", "Braking into a left-hander: 0.58 g along, 0.96 g across"), ("02c_full_throttle_white", "Full throttle: 6,400 rpm, 0.62 g"),
                                ("03a_shift_white", "Shift, steady: 8,500 rpm"), ("03b_limiter_on_white", "Limiter, puck lit: 8,680 rpm"), ("03c_limiter_off_white", "Limiter, puck dark"))):
        x, y = (i % 2) * (W + g), (i // 2) * (h + top); label(d, x + 12, y + 9, t, c=T, w=600); s.paste(env(n), (x, y + top))
    y = 3 * (h + top)
    for i, (n, t) in enumerate((("02_mid_cruise_white", "cruise"), ("04_drift_braking_white", "braking into a left-hander"), ("03a_shift_white", "shift"))):
        x = i * (cw + g); label(d, x + 12, y + 9, f"Compact in the GT-R, 1:1 · {t}", c=T, w=600); s.paste(gtr(n).crop((325, 240, 325 + cw, 240 + ch)), (x, y + top))
    os.makedirs(O, exist_ok=True); s.save(O + "r31_board.png"); return s.size

if __name__ == "__main__":
    print(one())
