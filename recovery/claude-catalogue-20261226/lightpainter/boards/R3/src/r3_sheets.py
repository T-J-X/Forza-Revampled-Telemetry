"""Sheets, full 4K frames and in-car fits of board R3 (after r3_board.py)."""
import os, sys
import numpy as np
from PIL import Image, ImageDraw, ImageFont
O = "D:/FH6/dashes/lightpainter/boards/R3/out"
F = "assets/fonts/titillium-web/TitilliumWeb-SemiBold.ttf"
ENV = {"cockpit": (1200, 1515, 1440, 560), "hood": (1040, 1540, 1760, 400)}
ST = [("A_rest", "A · rest"), ("B_buildup", "B · build-up from 0.75 × shift (steady)"), ("C_shift", "C · shift point (steady)"),
      ("D_limiter", "D · limiter, strobe lit: only the two chevrons flash, 10 Hz white"), ("D_limiter_off", "D · limiter, dark half: the steady limiter picture"),
      ("E_drift", "E · drift 31° with braking: head-lamp trail (front axle) and tail-lamp trail (rear axle), gap ×6, near 200 m"),
      ("G_straight", "G · flat fast road, the everyday picture")]
f = lambda s: ImageFont.truetype(F, s)
env = lambda v, k: Image.open(f"{O}/R3_{v}_{k}_env.png").convert("RGB")


def lin(a): a = np.asarray(a, np.float32) / 255; return np.where(a <= .04045, a / 12.92, ((a + .055) / 1.055) ** 2.4)
def enc(a): return (np.clip(np.where(a <= .0031308, a * 12.92, 1.055 * np.maximum(a, 1e-9) ** (1 / 2.4) - .055), 0, 1) * 255 + .5).astype(np.uint8)


def scaled(im, w, h):
    """Down-scale in linear light, as the renderer would draw it at that size."""
    L = lin(im); ch = [np.asarray(Image.fromarray(L[..., c]).resize((w, h), Image.LANCZOS)) for c in range(3)]
    return Image.fromarray(enc(np.stack(ch, -1)))


def stack(v):
    w, h = ENV[v][2:]
    s = Image.new("RGB", (w, (h + 46) * len(ST)), (0, 0, 0)); d = ImageDraw.Draw(s)
    for i, (k, t) in enumerate(ST):
        y = i * (h + 46); d.rectangle([0, y, w, y + 45], fill=(16, 16, 18)); d.text((12, y + 8), f"Lightpainter R3 · {v} · {t}", font=f(24), fill=(168, 170, 176)); s.paste(env(v, k), (0, y + 46))
    s.save(f"{O}/R3_sheet_{v}.png")


def frames():
    for v, (x, y, w, h) in ENV.items():
        for k, _ in ST:
            a = Image.new("RGB", (3840, 2160)); a.paste(env(v, k), (x, y)); a.save(f"{O}/R3_{v}_{k}.png")


def rounded(w, h, r):
    k = 4; m = Image.new("L", (w * k, h * k)); ImageDraw.Draw(m).rounded_rectangle([0, 0, w * k - 1, h * k - 1], r * k, fill=255); return m.resize((w, h), Image.LANCZOS)


def cars():
    g = Image.open("D:/FH6/orchestrators/scrim/compact/gtr_box_1to1.png").convert("RGB")
    sub = Image.open("D:/FH6/osd/plate-study/renders_game/plate-study/subaru_legacy/fill100lip_plate.png").convert("RGB")
    rows = []
    for car, im, box, crop in (("GT-R R35, 0.438×", g, (538, 362, 526, 237), (300, 230, 1300, 760)), ("Subaru Legacy, 0.674×", sub, (560, 590, 809, 364), (465, 470, 1465, 1060))):
        for k in ("A_rest", "C_shift", "E_drift"):
            a = im.copy(); x, y, w, h = box
            if car.startswith("GT"):
                ImageDraw.Draw(a).rounded_rectangle([x - 3, y - 3, x + w + 3, y + h + 3], 38, fill=(5, 5, 6))
            a.paste(scaled(env("compact", k), w, h), (x, y), rounded(w, h, int(80 * w / 1200))); rows.append((f"{car} · {k}", a.crop(crop)))
    W = 1000; H = sum(r.height + 40 for _, r in rows[::3]) ; s = Image.new("RGB", (W * 3 + 20, H + 0)); d = ImageDraw.Draw(s); y = 0
    for r in range(2):
        for c in range(3):
            t, im = rows[r * 3 + c]; d.text((c * (W + 10) + 10, y + 6), t, font=f(22), fill=(170, 172, 178)); s.paste(im, (c * (W + 10), y + 40))
        y += rows[r * 3][1].height + 40
    s.save(f"{O}/R3_compact_in_cars.png")
    rows[1][1].save(f"{O}/R3_compact_gtr_shift_1to1.png"); rows[0][1].save(f"{O}/R3_compact_gtr_rest_1to1.png")


def reference(ph):
    p = Image.open(ph).convert("RGB").transpose(Image.FLIP_LEFT_RIGHT); p = p.crop((p.width - 1440 if p.width > 1440 else 0, 420, p.width, 980))
    s = Image.new("RGB", (1440, 1220)); d = ImageDraw.Draw(s)
    d.text((12, 8), "Reference: one car, 240 s at 15 mm, Stelvio Pass (EGU Photo Competition 2022), mirrored", font=f(24), fill=(168, 170, 176)); s.paste(p, (0, 44))
    d.text((12, 618), "Board R3, cockpit, rest, 1:1", font=f(24), fill=(168, 170, 176)); s.paste(env("cockpit", "A_rest"), (0, 654)); s.save(f"{O}/R3_vs_reference.png")


stack("cockpit"); stack("hood"); frames(); cars(); reference(sys.argv[1])
