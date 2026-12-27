# r3: the light in the tyres without the walls, the clear space round the logo, the GT-R glance, colour vision
import os, re, subprocess, sys
import numpy as np
from concurrent.futures import ThreadPoolExecutor
from PIL import Image
import render as R
S = os.environ["ISO_CACHE"] + "/states/"; L = R.LUM
VR = os.path.expandvars("%USERPROFILE%/Documents/Dash_Tools/bin/visual-review.exe")
for n in ("01_idle", "02_mid_cruise", "04_drift_braking"):
    for lt in ("white", "blue"):
        cv = R.Canvas(); R.tyres(cv, R.STATES[n], lt, {}); y = R.s2l(np.asarray(cv.image()) / 255.) @ L; o = []
        for k in ("fl", "fr", "rl", "rr"):
            b, _, _ = R.TYRE_FACE[k[0]]; s = -1 if k[1] == "l" else 1; x0, x1 = sorted((s * (b[0] + R.C.SIDE), s * (b[2] - R.C.SIDE)))
            f = y[int(b[1] + R.C.WALL[0] + 320):int(b[3] - sum(R.C.WALL) + 320), int(x0 + 720):int(x1 + 720)]
            o.append(f"{k} brightest {f.max():.3f}, free edges {max(f[:2].mean(), f[-2:].mean()):.4f}")
        print("tyre light alone", n, lt, "|", " | ".join(o))
y = R.s2l(np.asarray(Image.open(S + "02_mid_cruise_white_env.png").convert("RGB")) / 255.) @ L
m = R.logo_mask(0, 189.45, 233, 16.9, "porsche_dial.png")[2]
a = (y[450:560, 600:840] > .03).mean(1) > .02; rows = np.where(a)[0] + 450 - 320
print("logo", [round(v, 1) for v in m], "clear above", int(m[1] - 1 - max(r for r in rows if r < m[1] - 2)), "below", int(min(r for r in rows if r > m[3] + 1) - m[3]), "px at luminance 0.03")
def run(a): return subprocess.run([VR, *a], capture_output=True, text=True, encoding="utf-8", errors="replace").stdout
def gtr(n):
    t = run(["glance", f"{S}compact_gtr_{n}_white.png", "--anchor", "cockpit", "--zone", "gear:-36,-44,72,80:7", "--zone", "speed:-48,40,96,41:4.5", "--zone", "wing:-226,-102,452,40:3", "--out", os.environ["ISO_CACHE"] + "/gl/gtr_" + n])
    return f"GT-R {n}: " + ", ".join(f"{q[0]} {q[1]} ({q[3]})" for q in re.findall(r"zone (\S+) at .*?contrast ([\d.]+):1, needs ([\d.]+):1: (\w+)", t))
def cvd(n): run(["cvd", f"{S}{n}_white.png", "--view", "cockpit", "--out", os.environ["ISO_CACHE"] + "/cvd/" + n]); return "cvd " + n
with ThreadPoolExecutor(3) as ex:
    for f in [ex.submit(gtr, n) for n in ("02_mid_cruise", "03a_shift")] + [ex.submit(cvd, n) for n in ("02b_build_up", "03a_shift", "03b_limiter_on")]: print(f.result())
