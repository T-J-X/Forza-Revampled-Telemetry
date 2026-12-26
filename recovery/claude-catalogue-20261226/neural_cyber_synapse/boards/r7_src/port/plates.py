"""The recipe's plate step, prototyped (scratch): 3x or 2x EXR passes to the dash's runtime files.
    python plates.py <folder with *.npy> <out folder> [rest gain]
"""
import json, os, sys
import numpy as np
from PIL import Image
X0, Y0, W, H = -720, -320, 1440, 560
LUM = np.array([.2126, .7152, .0722], np.float32)
KNEE, TOP = .12, .33
CORE_AT = .55
SPARK = (-7.0, -66.0)
OUT = int(os.environ.get("PLATE_SCALE", "1"))
enc = lambda v: np.where(v <= .0031308, v*12.92, 1.055*np.clip(v, 0, None)**(1/2.4)-.055)
dec = lambda v: np.where(v <= .04045, v/12.92, ((v+.055)/1.055)**2.4)
smooth = lambda a, b, x: (lambda t: t*t*(3-2*t))(np.clip((x-a)/(b-a), 0, 1))
def down(a):
    """Box average to the output size."""
    w, h = W*OUT, H*OUT; k = a.shape[1]/w
    if abs(k-round(k)) < 1e-6 and k >= 1:
        k = int(round(k)); return a[:h*k].reshape(h, k, w, k, -1).mean((1, 3))
    return np.stack([np.asarray(Image.fromarray(a[..., c]).resize((w, h), Image.BOX if k > 1 else Image.BICUBIC)) for c in range(a.shape[-1])], -1)
def tone(v): return np.where(v > KNEE, KNEE+(TOP-KNEE)*(1-np.exp(-(v-KNEE)/(TOP-KNEE))), v)
def rest(a, gain):
    v = tone(np.clip(a[..., :3]@LUM, 0, None)*gain); al = np.clip(np.maximum(a[..., 3], v), 0, 1)
    c = np.where(al > 1e-4, v/np.maximum(al, 1e-4), 0); return np.dstack([enc(np.clip(c, 0, 1))]*3+[al])
FLOOR = .003     # share of a plate's white below which light is dropped: the glass spreads a trace of it everywhere
def light(l):
    """Light as straight-alpha white: half of it (as a root) in the colour, half in alpha, so
    8 bits stay fine in the dark and the plate still adds as l."""
    r = np.sqrt(np.clip((l-FLOOR)/(1-FLOOR), 0, 1)); return np.dstack([enc(r)]*3+[r])
def box(m, pad=2):
    yy, xx = np.nonzero(m > 1/255/2); q = 2*OUT; pad *= OUT
    return (max(0, xx.min()-pad)//q*q, max(0, yy.min()-pad)//q*q, min(W*OUT, (xx.max()+pad)//q*q+q), min(H*OUT, (yy.max()+pad)//q*q+q))
def save(img, name, out, table, gain, what):
    b = box(img[..., 3]); c = img[b[1]:b[3], b[0]:b[2]]; Image.fromarray((np.clip(c, 0, 1)*255+.5).astype(np.uint8), "RGBA").save(os.path.join(out, name+".png"), optimize=True)
    table[name] = dict(rect=[int(v) for v in (b[0]//OUT+X0, b[1]//OUT+Y0, (b[2]-b[0])//OUT, (b[3]-b[1])//OUT)], gain=round(float(gain), 4), what=what, bytes=os.path.getsize(os.path.join(out, name+".png")))
def build(src, out, gain):
    os.makedirs(out, exist_ok=True); T = {}; L = lambda n: down(np.load(os.path.join(src, n+".npy")).astype(np.float32))
    for i in range(3):
        if not os.path.exists(os.path.join(src, "rest_%d.npy" % i)): continue
        im = rest(L("rest_%d" % i), gain); v = dec(im[..., 0])*im[..., 3]; q = v[v > .002]
        print("rest_%d: p50 %.3f p95 %.3f max %.3f" % (i, np.percentile(q, 50), np.percentile(q, 95), v.max())); save(im, "cell_rest_%d" % i, out, T, 1, "unlit cell")
    a, b, c, d = (L("light_"+n) for n in "abcd")
    parts = dict(trunk=a[..., 0], arms=a[..., 1], boughs=a[..., 2], branches=b[..., 0], fibres=b[..., 1], buds=b[..., 2], strands=c[..., 0], crown=c[..., 2], rim=d[..., 0])
    for n, l in parts.items():
        l = np.clip(l, 0, None); g = max(.05, float(np.percentile(l[l > .02], 99.7))); save(light(l/g), "cell_light_"+n, out, T, g, "light in the "+n)
        if n not in ("rim", "crown"):
            k = np.clip(l-CORE_AT, 0, None)
            if k.max() > .02: g = float(np.percentile(k[k > .005], 99.7)); save(light(k/g), "cell_core_"+n, out, T, g, "white-hot core of the "+n)
    yy, xx = np.mgrid[0:H*OUT, 0:W*OUT].astype(np.float32); r = np.hypot((xx+.5)/OUT+X0-SPARK[0], (yy+.5)/OUT+Y0-SPARK[1]); s = c[..., 1]; s = np.clip(1.5*s/max(1e-6, s.max()), 0, 1)*smooth(20, 13, r)+.42*np.exp(-(r/7.5)**2)*smooth(20.5, 9, r)
    save(light(s), "cell_spark", out, T, 1, "the limiter's one piece"); json.dump(T, open(os.path.join(out, "plates.json"), "w"), indent=1)
    for k, v in T.items(): print("%-22s %-24s gain %.3f %6.1f kB" % (k, v["rect"], v["gain"], v["bytes"]/1000))
    print("total %.0f kB" % (sum(v["bytes"] for v in T.values())/1000))
if __name__ == "__main__": build(sys.argv[1], sys.argv[2], float(sys.argv[3]) if len(sys.argv) > 3 else .5)
