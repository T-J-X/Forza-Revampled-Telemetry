"""Runs the draw code of mod.rs on the plates, in numpy, from the numbers in tree.rs and mod.rs (scratch).
    python sim7.py <plates folder> <fonts dir> <out.png>   -> a climb in frames, and the light's sum against the front's place
"""
import json, math, os, re, sys
import numpy as np
from PIL import Image, ImageDraw, ImageFont
from scipy.ndimage import gaussian_filter
sys.path.insert(0, "D:/FH6/dashes/neural_cyber_synapse/boards/r7_src"); sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "port"))
import comp7 as c7, board7 as b7
here = os.path.dirname(os.path.abspath(__file__)); src = open(os.path.join(here, "mod.rs")).read(); tree = open(os.path.join(here, "tree.rs")).read()
num = lambda n: float(re.search(r"const %s: f32 = ([-\d.]+);" % n, src).group(1))
arr = lambda n: [float(v) for v in re.search(r"const %s: \[f32; \w+\] = \[([^\]]+)\];" % n, src).group(1).split(",") if v.strip()]
HUE, HOT, MARGIN, REST_FROM, SETTLE = [num(n) for n in ("HUE", "HOT", "STROKE_MARGIN", "REST_FROM", "SETTLE_LEVELS")]
EDGE, SETTLED, STR, LIML, HEAD_R = [arr(n) for n in ("EDGE", "SETTLED", "STRANDS", "LIMITER_LEVELS", "HEAD_R")]; HEAD = num("HEAD")
RAMP = np.array(eval("["+re.search(r"const HEAD_RAMP: [^=]+= \[(.*?)\n\];", src, re.S).group(1)+"]"))
F = []
for m in re.finditer(r"fibre\((\d), ([\d.]+), \[(.*?)\]\),", tree): F.append((int(m[1]), float(m[2]), np.array(eval("[%s]" % m[3]))))
B = [tuple(map(float, re.findall(r"-?[\d.]+", m[1]))) for m in re.finditer(r"\n    bud\((.*?)\),", tree)]
S = int(os.environ.get("PLATE_SCALE", "1")); X0, Y0, W, H = c7.X0, c7.Y0, c7.W*S, c7.H*S      # W, H in picture pixels
def grid(y0=0, y1=None, x0=0, x1=None):
    yy, xx = np.mgrid[y0:(H if y1 is None else y1), x0:(W if x1 is None else x1)].astype(np.float32); return (yy+.5)/S+Y0, (xx+.5)/S+X0
smooth = lambda a, b, x: (lambda t: t*t*(3-2*t))(min(1, max(0, (x-a)/(b-a))))
def at(f, s): s = min(1, max(0, s))*8; i = min(int(s), 7); return f[2][i]+(f[2][i+1]-f[2][i])*(s-i)
def cut(f, s):
    s = min(1, max(0, s))*8
    if s < 1e-3: return None
    k = int(s); q = list(f[2][:k+1])
    if s-k > 1e-3: q.append(at(f, s/8))
    return np.array(q)
def cover(m, q, r):
    """max-coverage of a round stroke of radius r along q"""
    x0, y0 = np.floor((q.min(0)-r-2-[X0, Y0])*S).astype(int); x1, y1 = np.ceil((q.max(0)+r+2-[X0, Y0])*S).astype(int); x0, y0 = max(0, x0), max(0, y0); x1, y1 = min(W, x1), min(H, y1)
    yy, xx = grid(y0, y1, x0, x1); d = np.full(xx.shape, 1e9, np.float32)
    for a, b in zip(q[:-1], q[1:]):
        v = b-a; t = np.clip(((xx-a[0])*v[0]+(yy-a[1])*v[1])/max(1e-9, v@v), 0, 1); d = np.minimum(d, np.hypot(xx-a[0]-v[0]*t, yy-a[1]-v[1]*t))
    c = np.zeros_like(m); c[y0:y1, x0:x1] = np.clip((r-d)*S+.5, 0, 1); return c
def light(P, x, look="climb", buds=0, throttle=.8, amt=1.0):
    hue = np.zeros((H, W), np.float32); hot = np.zeros_like(hue); names = list(b7.LEVELS.values()); floor = SETTLED[0]+(SETTLED[1]-SETTLED[0])*smooth(3.5, 5, x)
    lv = [floor+(1-floor)*math.exp(-max(0, x-i-1)/SETTLE) for i in range(5)] if look == "climb" else [1.0]*5 if look == "shift" else LIML
    for i, n in enumerate(names):
        share = x-i; a = lv[i]
        if share <= 0 or a < .002: continue
        w = smooth(REST_FROM, 1, share); hue += P.light(n)*a*w; hot += P.core(n)*a*a*w
        if share >= 1: continue
        k = (1-w)/len(EDGE); fs = [f for f in F if f[0] == i+1]
        for f in fs:
            ln = np.hypot(*np.diff(f[2], axis=0).T).sum()
            for e in EDGE:
                q = cut(f, share+e/max(1, ln))
                if q is None or len(q) < 2: continue
                m = cover(hue, q, f[1]+MARGIN); hue += P.light(n)*m*a*k; hot += P.core(n)*m*a*a*k
    if look == "climb" and 0 < x < 5:
        i = int(x); share = x-i; h = lv[i]*HEAD*(.6+.4*throttle)*(.5+.5*smooth(0, .12, share) if i else smooth(0, .12, share))*(smooth(1, .55, share) if i == 4 else 1)
        if h > .01:
            r = float(np.interp(x, [.5, 1.5, 2.5, 3.5, 4.5], HEAD_R)); yy, xx = grid()
            for f in [f for f in F if f[0] == i+1]:
                c = at(f, share); t = np.hypot(xx-c[0], yy-c[1])/r
                hue += np.interp(t, RAMP[:, 0], RAMP[:, 1]).astype(np.float32)*h; hot += np.interp(t, RAMP[:, 0], RAMP[:, 2]).astype(np.float32)*h
    for j, b in enumerate(B):
        a = {"shift": 1.0, "limiter": .62}.get(look, 1.0 if min(j, 15-j) < buds else 0)
        if a: m = cover(hue, np.array([b[:2], b[2:4]]), b[4]+MARGIN); hue += P.light("buds")*m*a; hot += P.core("buds")*m*a*a
    cl = min(1, max(0, x/5)); s = {"climb": STR[0]*cl**1.5, "shift": STR[1], "limiter": 0}[look]; hue += P.light("strands")*s; hot += P.core("strands")*s*s
    if look == "shift" and "cell_light_crown" in P.p: hue += P.light("crown")
    if look == "limiter": hue += P.light("rim")*.8
    return hue, hot
def picture(P, hue, hot, haze, spark=0):
    r = P.p["cell_rest_0"]; tint = .65+.35*c7.P_LIN/c7.P_LIN.max(); img = haze[..., None]*c7.P_LIN*(1-r[..., 3:4])+r[..., :3]*tint
    lit = hue[..., None]*c7.P_LIN*HUE+(hot*HOT)[..., None]; bloom = np.stack([gaussian_filter(lit[..., c], 9*S)*.30+gaussian_filter(lit[..., c], 3*S)*.18 for c in range(3)], -1)
    img = img+lit+bloom
    if spark: img = img+P.p["cell_spark"][..., :3]*spark
    return img
def labels(P, img, st, fonts, logo):
    f = lambda n: os.path.join(fonts, n); img = c7.text(P, img, st["gear"], f("saira-condensed/SairaCondensed-ExtraBold.ttf"), 184, 0, 184, "ms", 1.0); sv = f("saira/Saira[wdth,wght].ttf")
    img = c7.text(P, img, st["speed"], sv, 100, c7.SPEED_R, 100, "rs", .92, [500, 100]); img = c7.text(P, img, "MPH", sv, 28, c7.SPEED_R+14, 100, "ls", .20, [700, 100])
    im = logo.resize((320*S, int(320*S*logo.height/logo.width)), Image.LANCZOS); A = np.asarray(im, np.float32)/255; cx, cy = P.xy(-404, 66); x0, y0 = int(cx-im.width/2), int(cy-im.height/2); al = A[..., 3:4]
    img[y0:y0+im.height, x0:x0+im.width] = img[y0:y0+im.height, x0:x0+im.width]*(1-al)+c7.dec(A[..., :3])*.20/.9*al; img = c7.traces(P, img, st)
    for t, yb in (("THR", 148), ("BRK", 184), ("STR", 212)): img = c7.text(P, img, t, f("chakra-petch/ChakraPetch-Bold.ttf"), 22, c7.TRACE_X[1]+10, yb+11, "ls", .20)
    return img
def tissue(scale=1480, top=60, left=700, soft=5.0, level=.028, lo=.10):
    v = np.asarray(Image.open(c7.HAZE).convert("I").resize((scale, scale), Image.BOX), np.float32)/65535; v = np.tile(np.roll(v, (-top, -left), (0, 1)), (1, 2))[:560, :1440]
    v = gaussian_filter(v, soft); yy, xx = np.mgrid[0:c7.H, 0:c7.W].astype(np.float32); q = np.hypot((xx+X0)/600, (yy+Y0+30)/252)
    v = (np.clip((v-lo)/.6, 0, 1.3)*level*c7.smooth(1.0, .18, q)).astype(np.float32)
    return v if S == 1 else np.asarray(Image.fromarray(v).resize((W, H), Image.BICUBIC), np.float32).clip(0)
if __name__ == "__main__":
    folder, fonts, out = sys.argv[1:4]; P = b7.Plates(folder, os.path.join(here, "..", "look3", "cell7.json"), S); hz = tissue(); font = ImageFont.truetype(os.path.join(fonts, "chakra-petch/ChakraPetch-Bold.ttf"), 26)
    xs = np.array(sorted({round(l+d, 2) for l in range(6) for d in (-.12, -.02, 0, .02, .12, .5) if 0 <= l+d <= 5})); tot = []
    for x in xs: h, k = light(P, x); tot.append(float((h*HUE+k*HOT).sum()))
    d = np.diff(tot); i = int(np.argmax(np.abs(d))); print("light sum 0..5: %.0f..%.0f, falls %d of %d steps (worst %.1f%%), largest step %.1f%% at x %.2f" % (tot[0], tot[-1], (d < -1).sum(), len(d), 100*d.min()/tot[-1], 100*d[i]/tot[-1], xs[i]))
    print(" ".join("%.2f:%.1f" % (x, 100*v/tot[-1]) for x, v in zip(xs, tot))); json.dump(dict(x=xs.tolist(), light=tot), open(out[:-4]+"_sum.json", "w"))
    lg = Image.open(os.path.join(fonts, "..", "logos", "porsche_dial.png")).convert("RGBA"); T4 = c7.STATES["3_near_shift"]["trace"]; T5 = c7.STATES["4_shift"]["trace"]
    shots = [("29% OF THE SHIFT REVS", dict(x=1.4), "52"), ("43%", dict(x=2.4), "70"), ("57%", dict(x=3.5), "88"), ("85%: BUDS LIGHT IN PAIRS", dict(x=5, buds=3), "104"), ("SHIFT", dict(x=5, look="shift"), "112"), ("LIMITER: ONE PIECE FLASHES", dict(x=5, look="limiter"), "117")]
    q = (118, 14, 1322, 560); w, h = q[2]-q[0], q[3]-q[1]; sheet = Image.new("RGB", (3*w+40, 2*(h+46)+10), (0, 0, 0)); dr = ImageDraw.Draw(sheet)
    for n, (t, a, v) in enumerate(shots):
        img = labels(P, picture(P, *light(P, **a), hz, 1.0 if a.get("look") == "limiter" else 0), dict(gear="4", speed=v, trace=T4 if n < 4 else T5, live=[1, 0, 1]), fonts, lg)
        im = c7.to8(img).crop(q); x, y = n % 3*(w+20), n//3*(h+46)+10; sheet.paste(im, (x, y+36)); dr.text((x+10, y), t, font=font, fill=(225, 225, 225))
    sheet.save(out); print(sheet.size)
