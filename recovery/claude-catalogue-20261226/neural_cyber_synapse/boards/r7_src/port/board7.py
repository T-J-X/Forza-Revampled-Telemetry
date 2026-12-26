"""Board r7 from the dash's own runtime plates, added up the way the kit will (scratch).
    python board7.py <plates folder> <cell7.json> <fonts dir> <out prefix> [state ...]     (PLATE_SCALE as in plates.py)
"""
import json, math, os, sys
import numpy as np
from PIL import Image
from scipy.ndimage import gaussian_filter
sys.path.insert(0, "D:/FH6/dashes/neural_cyber_synapse/boards/r7_src")
import comp7 as c7
from comp7 import dec, enc, P_LIN, smooth, X0, Y0, W, H, LUM
LEVELS = {1: "trunk", 2: "arms", 3: "boughs", 4: "branches", 5: "fibres"}
TINT = .35            # how far the unlit glass leans to the driver's colour
HOT = .55             # strength of the white-hot core at full light
HUE = 1.05            # strength of the coloured light at full light
class Plates:
    def __init__(self, folder, cell, scale):
        self.s = scale; self.w, self.h = W*scale, H*scale; T = json.load(open(os.path.join(folder, "plates.json"))); self.cell = json.load(open(cell)); self.p = {}
        for n, t in T.items():
            a = np.asarray(Image.open(os.path.join(folder, n+".png")).convert("RGBA"), np.float32)/255; f = np.zeros((self.h, self.w, 4), np.float32); x, y, w, h = t["rect"]
            x0, y0 = (x-X0)*scale, (y-Y0)*scale; q = a.copy(); q[..., :3] = dec(a[..., :3])*a[..., 3:4]; q[..., :3] *= t["gain"]; f[y0:y0+a.shape[0], x0:x0+a.shape[1]] = q; self.p[n] = f
    def xy(self, x, y): return (x-X0)*self.s, (y-Y0)*self.s
    def light(self, n): return self.p["cell_light_"+n][..., 0]
    def core(self, n): q = self.p.get("cell_core_"+n); return 0 if q is None else q[..., 0]
def frame(P, st, fonts, logo, haze, key=0):
    img = np.zeros((P.h, P.w, 3), np.float32); r = P.p["cell_rest_%d" % key]; tint = (1-TINT)+TINT*P_LIN/P_LIN.max()
    if haze is not None: img += haze[..., None]*P_LIN
    img = img*(1-r[..., 3:4])+r[..., :3]*tint
    hue = np.zeros((P.h, P.w), np.float32); hot = np.zeros_like(hue)
    def add(n, amt, m=1.0):
        nonlocal hue, hot
        hue = hue+P.light(n)*amt*m; hot = hot+P.core(n)*max(0.0, amt)**2*m
    X = st["x"]; g = st.get("gain", {})
    for lv, n in LEVELS.items():
        behind = X-lv
        if lv in g: add(n, g[lv])
        elif behind >= 0: add(n, st["floor"]+(1-st["floor"])*math.exp(-behind/1.1))
        elif behind > -1: add(n, 1.0, c7.reveal(P, lv, behind+1))
    if 0 < X < 5 and st.get("head", 1): q = st["head"]*c7.heads(P, int(X)+1, X-int(X)); hue += .9*q; hot += .7*q
    if st.get("strand"): add("strands", st["strand"])
    if st.get("crown") and "cell_light_crown" in P.p: hue = hue+P.light("crown")*st["crown"]
    if st.get("ends") is not None:
        m = np.zeros((P.h, P.w), np.float32)
        for e in P.cell["ends"]:
            on = st["ends"](e["j"]); cx, cy = P.xy(*e["c"][:2]); q = 27*P.s; x0, x1, y0, y1 = [int(round(v)) for v in (cx-q, cx+q, cy-q, cy+q)]
            if on > 0: m[max(0, y0):y1, max(0, x0):x1] = on
        hue += P.light("buds")*m; hot += P.core("buds")*m*m
    if st.get("ring"): hue += P.light("rim")*st["ring"]
    if st.get("spark"): sp = P.p["cell_spark"][..., :3]*st["spark"]
    lit = hue[..., None]*P_LIN*HUE*st.get("k", 1)+(hot*HOT)[..., None]*np.ones(3, np.float32)*st.get("k", 1)
    bloom = np.stack([gaussian_filter(lit[..., c], 9*P.s)*.30+gaussian_filter(lit[..., c], 3*P.s)*.18 for c in range(3)], -1)
    img = img+lit+bloom
    if st.get("spark"): img = img+sp
    f = lambda n: os.path.join(fonts, n); L = P
    if not st.get("text", 1): return c7.traces(L, img, st)
    img = c7.text(L, img, st["gear"], f("saira-condensed/SairaCondensed-ExtraBold.ttf"), 184, 0, 184, "ms", 1.0); sv = f("saira/Saira[wdth,wght].ttf")
    img = c7.text(L, img, st["speed"], sv, 100, c7.SPEED_R, 100, "rs", .92, [500, 100]); img = c7.text(L, img, "MPH", sv, 28, c7.SPEED_R+14, 100, "ls", .20, [700, 100])
    lw = 320*L.s; im = logo.resize((int(lw), int(lw*logo.height/logo.width)), Image.LANCZOS); A = np.asarray(im, np.float32)/255
    cx, cy = L.xy(-404, 66); x0, y0 = int(cx-im.width/2), int(cy-im.height/2); al = A[..., 3:4]; reg = img[y0:y0+im.height, x0:x0+im.width]
    img[y0:y0+im.height, x0:x0+im.width] = reg*(1-al)+dec(A[..., :3])*.20/.9*al
    img = c7.traces(L, img, st)
    for t, yb in (("THR", 148), ("BRK", 184), ("STR", 212)): img = c7.text(L, img, t, f("chakra-petch/ChakraPetch-Bold.ttf"), 22, c7.TRACE_X[1]+10, yb+11, "ls", .20)
    return img
S = {k: dict(v) for k, v in c7.STATES.items()}
S["3_near_shift"].update(floor=.62, strand=.60)
S["4_shift"].update(gain={i: 1.0 for i in range(1, 6)}, strand=1.05, crown=1.0)
if __name__ == "__main__":
    folder, cell, fonts, out = sys.argv[1:5]; want = sys.argv[5:]; sc = int(os.environ.get("PLATE_SCALE", "1"))
    P = Plates(folder, cell, sc); hz = c7.tissue(P, c7.HAZE); lg = Image.open(os.path.join(fonts, "..", "logos", "porsche_dial.png")).convert("RGBA"); keep = {}
    for k, st in S.items():
        if want and k not in want: continue
        im = frame(P, st, fonts, lg, hz); keep[k] = im; c7.to8(im).save("%s_%s.png" % (out, k)); y = im@LUM; print(k, "max lit %.2f" % y.max())
    if "5_limiter_on" in keep and "6_limiter_off" in keep: print("limiter changes %d x %d px" % c7.diff_sheet(c7.to8(keep["5_limiter_on"]), c7.to8(keep["6_limiter_off"]), fonts, "%s_limiter_diff.png" % out))
