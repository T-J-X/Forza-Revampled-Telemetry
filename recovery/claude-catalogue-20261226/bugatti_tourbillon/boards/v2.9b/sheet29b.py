"""Board v2.9b: traced prints composited on the Blender plate at 1:1, beside ref 02 at the same scale, plus measures."""
import math, os, subprocess, sys
import numpy as np
from PIL import Image, ImageDraw, ImageFont
W = "C:/Users/Terry/Documents/FOV and Dash digtal clusters/.claude/worktrees/admiring-cray-fd889f/"
B = "D:/FH6/dashes/bugatti_tourbillon/boards/v2.9b/"
PL = W + "assets/clusters/bugatti_tourbillon/plate_cockpit_k1.png"
REF = "D:/FH6/dashes/bugatti_tourbillon/references/ref_02_02_sjx_fixed_hub.jpg"
EDGE = "C:/Program Files (x86)/Microsoft/Edge/Application/msedge.exe"
f = ImageFont.truetype("arial.ttf", 20)
def lum(im):
    g = np.asarray(im.convert("RGB")).astype(float) / 255
    l = np.where(g <= .04045, g / 12.92, ((g + .055) / 1.055) ** 2.4)
    return l @ np.array([.2126, .7152, .0722])
pl = Image.open(PL).convert("RGBA"); print("plate", pl.size)
black = Image.new("RGBA", pl.size, (0, 0, 0, 255)); black.alpha_composite(pl)
pb = black.convert("RGB"); pb.save(B + "plate_on_black.png")
subprocess.run(["node", B + "gen29b.mjs", B, W + "assets/fonts", PL], check=True)
ids = ["01_rest", "02_mid_cruise", "03_build_up", "04_shift", "05_limiter", "05b_limiter_off"]
for i in ids:
    subprocess.run([EDGE, "--headless=new", "--disable-gpu", "--hide-scrollbars", "--window-size=3840,2160", f"--screenshot={B}{i}.png", f"file:///{B}{i}.svg"], capture_output=True, timeout=120)
# plate measures
a = lum(pb); lit = a[a > .02]; print("plate lit median %.3f p95 %.3f p99 %.3f max %.3f" % (np.median(lit), np.percentile(lit, 95), np.percentile(lit, 99), a.max()))
cx, cy, R = 720, 244, 210
def ring(r0, r1, x0=cx, y0=cy, r=R):
    y, x = np.ogrid[:a.shape[0], :a.shape[1]]; d = np.hypot(x - x0, y - y0) / r; return float(np.median(a[(d > r0) & (d < r1)]))
for n, p in {"speed ring": (.80, .97), "tick ring": (.715, .76), "open gap": (.59, .69), "rev ring": (.475, .565), "hub": (.0, .05)}.items(): print("%-10s %.3f" % (n, ring(*p)))
for deg in (45, 135, 225, 315):
    x, y = cx + .3 * R * math.sin(math.radians(deg)), cy - .3 * R * math.cos(math.radians(deg)); print("X arm %d: %.3f" % (deg, np.median(a[int(y) - 3:int(y) + 4, int(x) - 3:int(x) + 4])))
# the limiter strobe box on the composite
d = np.abs(np.asarray(Image.open(B + "05_limiter.png").convert("RGB")).astype(int) - np.asarray(Image.open(B + "05b_limiter_off.png").convert("RGB")).astype(int)).max(2) > 12
ys, xs = np.where(d)
if len(xs): print("strobe box %d x %d px" % (xs.max() - xs.min() + 1, ys.max() - ys.min() + 1))
# sheets: the real car scaled so its centre dial has our radius; same crop window
raw = Image.open(REF).convert("RGB"); k = raw.width / 1600 * 1.0
def real(box):  # board px box -> ref px (MEASURED.md is in ref px at the file's own size)
    s = 1.0244; q = [792 + (box[0] - 1920) / s, 345 + (box[1] - 1759) / s, 792 + (box[2] - 1920) / s, 345 + (box[3] - 1759) / s]
    return raw.crop([round(v) for v in q]).resize((box[2] - box[0], box[3] - box[1]), Image.LANCZOS)
print("ref size", raw.size)
def pair(name, box, st):
    r, o = real(box), Image.open(f"{B}{st}.png").convert("RGB").crop(box); w, h = r.size; wide = w > 900
    s = Image.new("RGB", (w if wide else 2 * w + 10, 2 * h + 74 if wide else h + 32), (14, 14, 16)); g = ImageDraw.Draw(s)
    g.text((8, 5), "REAL Tourbillon", fill="white", font=f); s.paste(r, (0, 32))
    p = (0, h + 42) if wide else (w + 10, 0); g.text((p[0] + 8, p[1] + 5), "OURS: board v2.9b, " + st, fill="white", font=f); s.paste(o, (p[0], p[1] + 32)); s.save(B + name)
pair("P2_v2.9b_vs_real.png", (1390, 1505, 2450, 2075), "02_mid_cruise")
pair("P2_v2.9b_centre_1to1.png", (1695, 1534, 2145, 1984), "04_shift")
print("sheets written")
