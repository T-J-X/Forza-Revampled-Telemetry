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
def glance_view(name):
    """the 960x540 glance of the envelope (the rest of the frame is black), in the frame's own 4 px grid"""
    y = lin(f"{D}/{name}_env.png") @ LUM                     # envelope at 1200,1515
    p = np.zeros((576, 1456)); p[3 + 4:3 + 4 + 560, 8:1448] = y      # grid origin 1192,1508
    return cv2.GaussianBlur(p.reshape(144, 4, 364, 4).mean((1, 3)), (0, 0), 1.5)
def outline(name):
    """contrast of the outline at the 960x540 glance: brightest within 2 px of the edge against the black 6 px outside it"""
    g = glance_view(name)
    o = np.load(os.path.join(CACHE, "car_compact.npz" if name.startswith("compact") else "car.npz"))["outline"]
    X, Y = (o[:, 0] + AX - 1192) / 4, (o[:, 1] + AY - 1508) / 4
    k = 1 + 2 * 2
    hi = cv2.dilate(g, np.ones((k, k)))[Y.astype(int), X.astype(int)]
    lo = cv2.erode(g, np.ones((13, 13)))[Y.astype(int), X.astype(int)]
    c = (hi + .05) / (lo + .05)
    i = np.argsort(c)
    print(f"outline {name}: {len(c)} points, contrast min {c.min():.2f} p5 {np.percentile(c,5):.2f} median {np.median(c):.2f}; under 2.5: {(c<2.5).mean()*100:.1f}%; weakest at", [tuple(int(v) for v in o[j]) for j in i[:1]], [tuple(int(v) for v in o[j]) for j in i[len(i)//50:len(i)//50+1]])
Z = {"wing_le_left": "-460,-276,120,34:2.5", "wing_te_right": "120,-196,160,40:2.5", "wing_end_r": "528,-250,34,60:2.5", "blade_fl": "-360,-124,120,30:2.5", "blade_rr": "230,106,110,44:2.5", "tyre_fl_top": "-510,-172,84,30:2.5",
     "tyre_rr_out": "520,66,44,100:2.5", "tyre_rl_bot": "-510,181,100,38:2.5", "floor_r": "322,-10,44,50:2.5", "rear_wing_bot": "-200,212,160,40:2.5", "rear_end_l": "-330,170,34,46:2.5",
     "gear": "-80,-137,160,180:7", "speed": "-108,52,216,94:4.5", "num2": "-302,-317,46,54:2.5", "rpm": "-500,-308,91,44:2.5", "mph": "56,106,95,44:2.5", "logo": "-127,171,254,37:1.5"}
def wing_level(name):
    """the wing's face at the glance: mean and brightest luminance over the lit part"""
    g = glance_view(name)
    f = g[(AY - 244 - 1508) // 4:(AY - 190 - 1508) // 4, (AX - 500 - 1192) // 4:(AX + 460 - 1192) // 4]; q = f[:, f.mean(0) > 0.02]
    print(f"wing {name}: lit {q.shape[1] * 4} px long, mean {q.mean():.3f}, brightest {q.max():.3f}, against black {(q.mean() + .05) / .05:.1f}:1")
def total(name):
    """all the light in the frame, and the light of the load path and tyres alone"""
    y = lin(f"{D}/{name}_env.png") @ LUM; g = glance_view(name)
    side = np.concatenate([g[(1835 - 146 - 1508) // 4:(1835 + 204 - 1508) // 4, (1920 + a - 1192) // 4:(1920 + b - 1192) // 4].ravel() for a, b in ((-540, -192), (192, 540))])
    print(f"light {name}: frame {y.sum() / 1000:.1f}k, tyres and sheet at the glance brightest {side.max():.3f}, mean {side.mean():.3f}")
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
for n in names: outline(n); wing_level(n); total(n)
with ThreadPoolExecutor(3) as ex:
    for s in ex.map(glance, names): print(s)
