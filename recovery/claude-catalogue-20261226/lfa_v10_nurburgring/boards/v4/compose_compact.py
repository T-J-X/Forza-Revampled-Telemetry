"""LFA compact layout: the Blender ring, lamps, screen light and logo over the 1200x540 TFT drawing, then in the cars at 1:1.
usage: compose_compact.py RING_DIR BEAUTY_INDEX     needs FH6_REPO; board tooling on D:, not repo code"""
import json, os, sys
import numpy as np
from PIL import Image, ImageDraw
HERE = os.path.dirname(os.path.abspath(__file__)); sys.argv = [sys.argv[0], os.path.join(HERE, "compact/tft"), sys.argv[1], os.path.join(HERE, "compact"), "__none__", sys.argv[2]]
src = open(os.path.join(HERE, "compose_v4.py"), encoding="utf-8").read().split("for name, st in J[\"states\"].items():")[0].replace('CX, CY, RI = J["CX"], J["CY"], J["RI"]', 'RI = 227')
exec(src)
J = json.load(open(os.path.join(TFT, "states.json"))); W, H, K = J["W"], J["H"], J["KR"]; M = round(N * K) // 2 * 2
def rs(a):   # linear, premultiplied resize
    return np.stack([np.asarray(Image.fromarray(a[..., c].astype(np.float32)).resize((M, M), Image.LANCZOS)) for c in range(a.shape[2])], -1).clip(0, None)
B2, L2, S2 = rs(B), rs(LAMP), rs(SCR)
yy, xx = np.mgrid[0:M, 0:M] + .5 - M / 2; R = np.hypot(xx, yy); ANG = np.degrees(np.arctan2(xx, -yy)) % 360
SHEETS = "D:/FH6/dashes/sim_input_trace/boards/compact/"   # their GT-R and Subaru frames, taken from the box sheet
CARS = {"gtr": ("c_gtr_01.png", (801, 480), 526 / 1200), "subaru": ("c_subaru_01.png", (800, 571), 809 / 1200)}
os.makedirs(OUT, exist_ok=True)
for name, st in J["states"].items():
    T = s2l(np.asarray(Image.open(os.path.join(TFT, name + ".png")).convert("RGB").crop((0, 0, W, H))).astype(np.float32) / 255).astype(np.float32)
    m = logo_mask(378); h, w = m.shape; x0, y0 = 22, H // 2 + 214 - h // 2; col = s2l(np.array([.93, .96, 1.])); col = col * {'real': .60, 'dim': .342, 'dark': .195}[st['face']] / (col @ LW)
    T[y0:y0 + h, x0:x0 + w] = T[y0:y0 + h, x0:x0 + w] * (1 - m[..., None]) + col * m[..., None]
    y0, x0 = H // 2 - M // 2, W // 2 - M // 2; pad = max(0, -y0); win = T[max(0, y0):y0 + M, x0:x0 + M]; sl = slice(pad, pad + win.shape[0])
    ring = np.zeros((360, 3)); r_, a_ = R[sl], ANG[sl]; band = (r_ > 184) & (r_ < 204); ai = a_.astype(int)
    for c in range(3): ring[:, c] = np.bincount(ai[band], win[..., c][band], 360) / np.maximum(np.bincount(ai[band], minlength=360), 1)
    k = np.exp(-.5 * (np.arange(-24, 25) / 7.) ** 2); k /= k.sum(); ring = np.stack([np.convolve(np.r_[ring[-24:, c], ring[:, c], ring[:24, c]], k, "valid") for c in range(3)], 1)
    tint = ring[np.floor(a_).astype(int) % 360]; b = B2[sl].copy(); b[..., :3] *= METAL[st['face']]; o = win * (1 - b[..., 3:].clip(0, 1)) + b[..., :3] + S2[sl] * tint * (r_ > J["RI"] + .3)[..., None]
    for c, pi in enumerate(st["pipes"]):
        if pi["L"] > 0: o = o + L2[sl] * (COL[pi["col"]] * pi["L"]) * (np.abs((a_ - c * 30 + 180) % 360 - 180) < 15)[..., None]
    T[max(0, y0):y0 + M, x0:x0 + M] = o
    big = Image.new("L", (W * 4, H * 4), 0); ImageDraw.Draw(big).rounded_rectangle((0, 0, W * 4 - 1, H * 4 - 1), 320, fill=255); mask = np.asarray(big.resize((W, H), Image.LANCZOS)).astype(np.float32)[..., None] / 255
    T *= mask; Image.fromarray((np.clip(l2s(T), 0, 1) * 255 + .5).astype(np.uint8)).save(os.path.join(OUT, name + "_full.png"))
    for car, (f_, (cx, cy), sc) in CARS.items():
        F = s2l(np.asarray(Image.open(SHEETS + f_).convert("RGB")).astype(np.float32) / 255); w, h = round(W * sc), round(H * sc)
        q = np.stack([np.asarray(Image.fromarray(np.dstack([T, mask])[..., c].astype(np.float32)).resize((w, h), Image.LANCZOS)) for c in range(4)], -1).clip(0, None)
        x, y = cx - w // 2, cy - h // 2; F[y:y + h, x:x + w] = F[y:y + h, x:x + w] * (1 - q[..., 3:].clip(0, 1)) + q[..., :3]
        Image.fromarray((np.clip(l2s(F), 0, 1) * 255 + .5).astype(np.uint8)).save(os.path.join(OUT, f"{name}_{car}.png"))
        if car == "gtr":      # the same pixels on a black 4K frame at the cockpit anchor, for the glance test
            G = np.zeros((2160, 3840, 3), np.uint8); G[1835 - h // 2:1835 - h // 2 + h, 1920 - w // 2:1920 - w // 2 + w] = (np.clip(l2s(q[..., :3]), 0, 1) * 255 + .5).astype(np.uint8); Image.fromarray(G).save(os.path.join(OUT, f"{name}_glance4k.png"))
    print("composed", name)
