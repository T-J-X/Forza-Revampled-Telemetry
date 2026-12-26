# r3 sheets: before/after, tyre light choice, rev limiter pictures, compact layout in the two cars.
import os, sys
import cv2
import numpy as np
from PIL import Image, ImageDraw, ImageFont
B = "D:/FH6/dashes/isochromatic_load_path/boards/"; S = os.environ["ISO_CACHE"] + "/states/"; O = B + "r3/"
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

def before_after():
    W, h = 1440, 560; s = Image.new("RGB", (W * 2 + 24, (h + 44) * 3), (10, 11, 13)); d = ImageDraw.Draw(s)
    rows = (("r2_02_mid_cruise", "02_mid_cruise_white", "5,200 rpm", "5,200 rpm"), ("r2_03_redline_strobe", "03a_shift_white", "limiter, 8,680 rpm", "shift point, 8,500 rpm"), ("r2_04_drift_braking", "04_drift_braking_white", "braking into a left-hander, 7,100 rpm", "the same"))
    for i, (a, b, t, u) in enumerate(rows):
        y = i * (h + 44)
        label(d, 12, y + 9, f"Board r2 · {t}"); label(d, W + 36, y + 9, f"Board r3 · {u}", c=T, w=600)
        s.paste(Image.open(f"{B}r2/{a}_env.png").convert("RGB"), (0, y + 44)); s.paste(env(b), (W + 24, y + 44))
    s.save(O + "r3_vs_r2.png"); return s.size

def tyres():
    W, h = 1440, 560; Z = 2; cw, ch = 200, 190
    boxF, boxR = (1090, 160, 1290, 350), (1080, 352, 1280, 542)
    s = Image.new("RGB", (W * 2 + 24, 44 + h + 60 + ch * Z + 20), (10, 11, 13)); d = ImageDraw.Draw(s)
    for j, (k, t) in enumerate((("white", "Tyres in white light"), ("blue", "Tyres in one colour"))):
        x0 = j * (W + 24); label(d, x0 + 12, 9, t, c=T, w=600); s.paste(env(f"04_drift_braking_{k}"), (x0, 44))
        y = 44 + h + 50
        for i, (n, bx, c) in enumerate((("01_idle", boxF, "idle, front"), ("04_drift_braking", boxF, "braking, outer front"), ("04_drift_braking", boxR, "braking, outer rear"))):
            s.paste(env(f"{n}_{k}").crop(bx).resize((cw * Z, ch * Z), Image.NEAREST), (x0 + i * (cw * Z + 12), y)); label(d, x0 + i * (cw * Z + 12) + 6, y - 28, c + ", 2×", 18)
    ph = Image.open(B + "../references/photos/Isochromatic.jpg").convert("RGB")
    p = ph.crop((640, 170, 1100, 600)).rotate(-90, expand=True)
    p = p.resize((int(p.width * ch * Z / p.height * .52), int(ch * Z * .52)), Image.LANCZOS)
    s.paste(p, (3 * (cw * Z + 12), 44 + h + 50)); label(d, 3 * (cw * Z + 12), 44 + h + 22, "ring photo", 18)
    s.save(O + "r3_tyres_white_or_blue.png"); return s.size

def rev():
    w, h = 1080, 420; gw, gh = 540, 210; s = Image.new("RGB", (w * 2 + 24, 3 * (44 + h + gh + 14)), (10, 11, 13)); d = ImageDraw.Draw(s)
    for i, (n, t) in enumerate((("01_idle_white", "Rest: idle, 900 rpm"), ("02_mid_cruise_white", "Rest: cruise, 5,200 rpm"), ("02b_build_up_white", "Build-up: 8,300 rpm"), ("03a_shift_white", "Shift, steady: 8,500 rpm"), ("03b_limiter_on_white", "Limiter, puck lit: 8,680 rpm"), ("03c_limiter_off_white", "Limiter, puck dark"))):
        x, y = (i % 2) * (w + 24), (i // 2) * (44 + h + gh + 14); label(d, x + 12, y + 9, t, c=T, w=600)
        e = env(n); s.paste(scaled(e, w, h), (x, y + 44))
        g = cv2.GaussianBlur(cv2.resize(lin(e), (360, 140), interpolation=cv2.INTER_AREA), (0, 0), 1.5); s.paste(srgb(g).resize((gw, gh), Image.LANCZOS), (x + 180, y + 44 + h + 4)); label(d, x + 12, y + 44 + h + 90, "at a glance", 18)
    s.save(O + "r3_rev_pictures.png"); return s.size

def rounded(w, h, r):
    k = 4; m = Image.new("L", (w * k, h * k)); ImageDraw.Draw(m).rounded_rectangle([0, 0, w * k - 1, h * k - 1], r * k, fill=255); return m.resize((w, h), Image.LANCZOS)

def cars():
    g = Image.open("D:/FH6/orchestrators/scrim/compact/gtr_box_1to1.png").convert("RGB")
    sub = Image.open("D:/FH6/osd/plate-study/renders_game/plate-study/subaru_legacy/fill100lip_plate.png").convert("RGB")
    s = Image.new("RGB", (2024, 44 + 530 + 44 + 590), (10, 11, 13)); d = ImageDraw.Draw(s); y = 0
    for car, im, (bx, by, bw, bh), crop in (("GT-R R35", g, (538, 362, 526, 237), (300, 230, 1300, 760)), ("Subaru Legacy", sub, (560, 590, 809, 364), (465, 470, 1465, 1060))):
        for j, (n, t) in enumerate((("02_mid_cruise_white", "cruise"), ("03a_shift_white", "shift"))):
            a = im.copy()
            if car[0] == "G": ImageDraw.Draw(a).rounded_rectangle([bx - 3, by - 3, bx + bw + 3, by + bh + 3], 38, fill=(5, 5, 6))
            c = scaled(env(n).crop((120, 10, 1320, 550)), bw, bh); a.paste(c, (bx, by), rounded(bw, bh, int(80 * bw / 1200)))
            label(d, j * 1024 + 12, y + 9, f"{car}, 1:1, {bw / 1200:.3f}× · {t}", c=T, w=600); s.paste(a.crop(crop), (j * 1024, y + 44))
            if car[0] == "G":
                k = Image.new("RGB", (3840, 2160)); k.paste(c, (1920 - bw // 2, 1835 - bh // 2)); k.save(f"{S}compact_gtr_{n}.png", compress_level=1)
        y += 44 + crop[3] - crop[1]
    s.save(O + "r3_compact_in_cars.png"); return s.size

if __name__ == "__main__":
    for fn in (before_after, tyres, rev, cars):
        if len(sys.argv) < 2 or fn.__name__ in sys.argv[1:]: print(fn.__name__, fn())
