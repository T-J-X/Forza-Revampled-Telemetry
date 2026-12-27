# which size and weight of the printed type reaches 2.5:1 at the glance, by the official tool
import os, re, subprocess
import numpy as np
import render as R
lab = R.hx(R.LABEL) * np.float32(0.965); cv = R.Canvas(); Z = []
def put(s, x, y, cap, w):
    a, at, b = R.text(s, x, y, cap, w, tab=False); cv.add(a, lab, at); Z.append((f"{s}_{cap}_{w}", b))
for i, (cap, w) in enumerate([(24, 720), (24, 800), (24, 900), (26, 800), (26, 900), (28, 800), (28, 900)]):
    put("MPH", -640 + i * 190, -240, cap, w); put("RPM", -640 + i * 190, -160, cap, w)
for i, (cap, w) in enumerate([(32, 700), (32, 800), (34, 700), (34, 800), (36, 700), (42, 640), (42, 700)]): put("2", -640 + i * 190, -60, cap, w)
for i, (cap, w) in enumerate([(14, 600), (24, 640), (22, 720), (20, 800), (24, 680), (42, 560), (42, 600)]): put('MPH' if cap < 40 else '5', -640 + i * 190, 60, cap, w)
p = os.environ["ISO_CACHE"] + "/type.png"; R.full(cv.image()).save(p, compress_level=1)
a = [os.path.expandvars("%USERPROFILE%/Documents/Dash_Tools/bin/visual-review.exe"), "glance", p, "--anchor", "cockpit", "--out", os.environ["ISO_CACHE"] + "/gl/type"]
for n, b in Z: a += ["--zone", f"{n}:{int(b[0]) - 10},{int(b[1]) - 10},{int(b[2] - b[0]) + 20},{int(b[3] - b[1]) + 20}:2.5"]
t = subprocess.run(a, capture_output=True, text=True, encoding="utf-8", errors="replace").stdout
for m in re.finditer(r"zone (\S+) at .*?contrast ([\d.]+):1", t):
    b = dict(Z)[m[1]]; print(m[1], m[2], f"{b[2] - b[0]:.0f} px wide")
