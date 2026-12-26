# which white lamp keeps the tyre colours clean at the 0.20 idle cap? One tyre, four lamps, three loads.
import math, os, sys
import numpy as np
from PIL import Image, ImageDraw, ImageFont
import physics as P
LUM = P.LUM
def l2s(c):
    c = np.clip(c, 0, 1); return np.where(c <= .0031308, c * 12.92, 1.055 * c ** (1 / 2.4) - .055)
def led(lams, widths, gains, nmax=8.0, n=4096):
    """a light box with three LED bands: exact spectral sum, balanced so that open field is `gains` white"""
    lam = np.arange(380.0, 781.0, 1.0); xyz = np.stack(P.cie(lam)); R = np.linspace(0, nmax, n) * 577.0
    I = np.sin(math.pi * R[:, None] / lam[None]) ** 2
    out = 0
    bands = []
    for l, w in zip(lams, widths):
        s = np.exp(-.5 * ((lam - l) / w) ** 2)
        bands.append((xyz * s) @ np.ones(len(lam)))
    B = np.stack(bands, 1)                    # XYZ of each band
    rgbB = P.M_XYZ @ B                        # its linear sRGB
    k = np.linalg.solve(rgbB, np.array(gains))  # band powers for the wanted white
    for l, w, kk in zip(lams, widths, k):
        s = np.exp(-.5 * ((lam - l) / w) ** 2) * kk
        out = out + (I * s) @ xyz.T
    rgb = out @ P.M_XYZ.T
    y = rgb @ LUM; mn = rgb.min(1)
    t = np.where(mn < 0, y / np.maximum(y - mn, 1e-9), 1.0)
    rgb = np.clip(y[:, None] + (rgb - y[:, None]) * t[:, None], 0, None)
    return rgb / max((rgb @ LUM).max(), 1e-9)
tabs = {
    "flat white (RESEARCH 4.6)": P.white_table(),
    "LED light box 455/530/625, D65": led((455, 530, 625), (9, 14, 8), (1, 1, 1)),
    "LED light box, cool (palette primary)": led((455, 530, 625), (9, 14, 8), (.62, .82, 1.25)),
    "LED 455/530/625, half way to primary": led((455, 530, 625), (9, 14, 8), (.82, .92, 1.10)),
}
SS, S = 3, 162
ys, xs = np.mgrid[0:S * SS, 0:S * SS]; X = (xs + .5) / SS - S / 2; Y = (ys + .5) / SS - S / 2
D = float(S)
cells = []
for f, A, tilt in ((1.0, .20, 0.0), (1.0, .35, -9.4), (1.593, .56, 23.6)):
    diff, al, _ = P.disc_field(X, Y, (0, 0), D, 1, tilt, hub=41, hub_half_deg=40)
    N = diff / (8 / (math.pi * D)) * 2.0 * f
    gy, gx = np.gradient(N); per = 1 / np.maximum(np.hypot(gx, gy) * SS, 1e-6)
    m = P.smoothstep(2.6, 4.6, per) * (1 - P.smoothstep(7, 8, N))
    ins = P.smoothstep(-.6, .6, D / 2 - np.hypot(X, Y))
    row = []
    for t in tabs.values():
        i = np.clip(N / 8 * (len(t) - 1), 0, len(t) - 1).astype(int)
        c = (t[i] * m[..., None] + .5 * (1 - m[..., None]) * (t[2048:].mean(0) * 2 * .5 / .5)) * (A * ins)[..., None]
        row.append(c.reshape(S, SS, S, SS, 3).mean((1, 3)))
    cells.append(row)
Z = 2
W = 60 + len(tabs) * (S * Z + 30); Hh = 60 + len(cells) * (S * Z + 40)
im = Image.new("RGB", (W, Hh)); d = ImageDraw.Draw(im); ft = ImageFont.truetype(os.path.join(os.environ["FH6_REPO"], "assets/fonts/inter/Inter[opsz,wght].ttf"), 17)
for j, n in enumerate(tabs): d.text((40 + j * (S * Z + 30), 14), n, font=ft, fill=(200, 210, 220))
for r, row in enumerate(cells):
    d.text((40, 44 + r * (S * Z + 40) + S * Z + 8), ("static load, peak 0.20", "static load, peak 0.35", "load 1.59, peak 0.56")[r], font=ft, fill=(130, 140, 150))
    for j, c in enumerate(row):
        t = Image.fromarray((l2s(c) * 255 + .5).astype(np.uint8)).resize((S * Z, S * Z), Image.NEAREST)
        im.paste(t, (40 + j * (S * Z + 30), 44 + r * (S * Z + 40)))
im.save(sys.argv[1]); print(im.size)
