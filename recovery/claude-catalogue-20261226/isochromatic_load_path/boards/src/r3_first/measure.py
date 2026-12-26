# r3 measurements: my own scan of the whole outline at the glance, then the official tool on named zones.
import os, re, subprocess, sys
import cv2
import numpy as np
from concurrent.futures import ThreadPoolExecutor
from PIL import Image
HERE = os.path.dirname(os.path.abspath(__file__)); sys.path.insert(0, HERE)
CACHE = os.environ["ISO_CACHE"]
VR = os.path.expandvars("%USERPROFILE%/Documents/Dash_Tools/bin/visual-review.exe")
D = sys.argv[1]
AX, AY = 1920, 1835
LUM = np.array([.2126, .7152, .0722])
def lin(p):
    c = np.asarray(Image.open(p).convert("RGB"), np.float64) / 255
    return np.where(c <= .04045, c / 12.92, ((c + .055) / 1.055) ** 2.4)
def outline(name):
    """contrast of the outline at the 960x540 glance: brightest within 2 px of the edge against the black 6 px outside it"""
    y = lin(f"{D}/{name}.png") @ LUM
    g = cv2.GaussianBlur(y.reshape(540, 4, 960, 4).mean((1, 3)), (0, 0), 1.5)
    o = np.load(os.path.join(CACHE, "car.npz"))["outline"]
    X, Y = (o[:, 0] + AX) / 4, (o[:, 1] + AY) / 4
    k = 1 + 2 * 2
    hi = cv2.dilate(g, np.ones((k, k)))[Y.astype(int), X.astype(int)]
    lo = cv2.erode(g, np.ones((13, 13)))[Y.astype(int), X.astype(int)]
    c = (hi + .05) / (lo + .05)
    i = np.argsort(c)
    print(f"outline {name}: {len(c)} points, contrast min {c.min():.2f} p5 {np.percentile(c,5):.2f} median {np.median(c):.2f}; under 2.5: {(c<2.5).mean()*100:.1f}%; weakest at", [tuple(int(v) for v in o[j]) for j in i[:1]], [tuple(int(v) for v in o[j]) for j in i[len(i)//50:len(i)//50+1]])
Z = {"wing_le_left": "-460,-276,120,34:2.5", "wing_te_right": "120,-196,160,40:2.5", "wing_end_r": "546,-250,34,60:2.5", "blade_fl": "-360,-124,120,30:2.5", "blade_rr": "230,104,120,40:2.5", "tyre_fl_top": "-510,-172,84,30:2.5",
     "tyre_rr_out": "520,70,44,100:2.5", "tyre_rl_bot": "-510,186,100,38:2.5", "sidepod_r": "296,-20,44,50:2.5", "rear_wing_bot": "-200,212,160,40:2.5", "rear_end_l": "-330,170,34,46:2.5",
     "gear": "-80,-134,160,180:7", "speed": "-100,56,206,94:4.5", "numerals": "-492,-308,320,38:2.5", "logo": "-133,180,266,28:2.5"}
def vr(*a):
    r = subprocess.run([VR, *a], capture_output=True, text=True, encoding="utf-8", errors="replace"); return r.stdout + r.stderr
def glance(name):
    a = ["glance", f"{D}/{name}.png", "--anchor", "cockpit"]
    for k, v in Z.items(): a += ["--zone", f"{k}:{v}"]
    t = vr(*a, "--out", os.path.join(CACHE, "gl", name))
    out = []
    for m in re.finditer(r"zone (\S+) at .*?contrast ([\d.]+):1, needs ([\d.]+):1: (\w+)", t): out.append(f"{m[1]} {m[2]}{'' if m[4]=='yes' else ' NO'}")
    return f"glance {name}: " + ", ".join(out) if out else t[-600:]
names = sys.argv[2].split(",")
for n in names: outline(n)
with ThreadPoolExecutor(3) as ex:
    for s in ex.map(glance, names): print(s)
