# the compact at the GT-R's size (0.438): each box is the drawn type with 10 px of black round it, or as much as there is before the next part
import os, re, subprocess
from concurrent.futures import ThreadPoolExecutor
os.environ["ISO_LAYOUT"] = "compact"
import render as R
VR = os.path.expandvars("%USERPROFILE%/Documents/Dash_Tools/bin/visual-review.exe"); S = os.environ["ISO_CACHE"] + "/states/"
K = 526 / 1200; NEED = dict(gear=7, speed=4.5, mph=2.5, num2=2.5, logo=2.5, wing=3)
def boxes(n):
    st = R.STATES[n]; o = {}
    gy, scap, sw, sy, ucap, uw, gap = (34, 90, 620, 142, 42, 740, 12)
    o["gear"] = R.text(st["gear"], 0, gy, 168, 800, tab=False)[2]
    cell, uwide = R.digit_cell(scap, sw), R.font_cap(ucap * 4, uw).getlength("MPH") / 4; right = (3 * cell - gap - uwide) / 2
    o["speed"] = R.text(str(st["mph"]), right - cell * len(str(st["mph"])) / 2, sy, scap, sw)[2]; o["mph"] = R.text("MPH", right + gap, sy, ucap, uw, align="l", tab=False)[2]
    o["num2"] = R.text("2", R.C.rpm_x(2000.0, R.LIMITER), R.C.LE - 14, 46, 820)[2]; o["logo"] = R.logo_mask(0, 191.5, 580, 42.0, "porsche_dial.png")[2]
    return o
ROOM = dict(gear=(10, 10, 10, 4), speed=(10, 5, 4, 5), mph=(4, 10, 8, 5), num2=(10, 10, 10, 3), logo=(8, 4, 8, 4))       # left, top, right, bottom, in screen px
def one(n):
    a = [VR, "glance", f"{S}gtr_{n}_white.png", "--anchor", "cockpit", "--zone", "wing:-226,-93,452,48:3", "--out", os.environ["ISO_CACHE"] + "/gl/gtr_" + n]
    for k, b in boxes(n).items():
        q = [b[0] * K, (b[1] + 40) * K, b[2] * K, (b[3] + 40) * K]; m = ROOM[k]; x0, y0, x1, y1 = round(q[0] - m[0]), round(q[1] - m[1]), round(q[2] + m[2]), round(q[3] + m[3])
        a += ["--zone", f"{k}:{x0},{y0},{x1 - x0},{y1 - y0}:{NEED[k]}"]
    t = subprocess.run(a, capture_output=True, text=True, encoding="utf-8", errors="replace").stdout
    return f"GT-R {n}: " + ", ".join(f"{q[0]} {q[1]}{'' if q[2] == 'yes' else ' NO'}" for q in re.findall(r"zone (\S+) at .*?contrast ([\d.]+):1, needs [\d.]+:1: (\w+)", t))
with ThreadPoolExecutor(3) as ex:
    for l in ex.map(one, ("02_mid_cruise", "04_drift_braking", "03a_shift")): print(l)
