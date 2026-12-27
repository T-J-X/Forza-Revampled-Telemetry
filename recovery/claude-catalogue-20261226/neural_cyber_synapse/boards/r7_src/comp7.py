"""Board r7: puts the rendered cell into the four rev pictures the way the kit will (scratch).

Every light group is a grey plate, tinted by the driver's colour and added in linear light. The
group the front is in is revealed through strokes along its fibres; the others are whole plates.
    python comp7.py <look folder> <variant> <fonts> <out prefix> [scale]
"""
import json, math, os, sys
import numpy as np
from PIL import Image, ImageDraw, ImageFont
from scipy.ndimage import gaussian_filter
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import grow7body as gb
X0, Y0, W, H = -720, -320, 1440, 560
SPARK = (-7.0, -66.0)
SPEED_R = 492.0
TRACE_X = (226.0, 528.0)
REST_K = float(os.environ.get('REST_K', '1'))
HAZE = r"D:/FH6/dashes/neural_cyber_synapse/masters/comfyui/neural_cyber_synapse_neuropil_haze_a.png"
PRIMARY = np.array([0, 237, 205])/255.0
dec = lambda v: np.where(v <= .04045, v/12.92, ((v+.055)/1.055)**2.4)
enc = lambda v: np.where(v <= .0031308, v*12.92, 1.055*np.clip(v, 0, None)**(1/2.4)-.055)
LUM = np.array([.2126, .7152, .0722])
P_LIN = dec(PRIMARY)
class Look:
    def __init__(self, folder, name, scale=1):
        self.s = scale; L = lambda n: np.load(os.path.join(folder, "%s_%s.npy" % (name, n))).astype(np.float32)
        self.rest = L("rest"); a, b, c = L("lit1"), L("lit2"), L("lit3")
        self.level = {1: a[..., 0], 2: a[..., 1], 3: a[..., 2], 4: b[..., 0], 5: b[..., 1]}
        self.ends = b[..., 2]; self.strands = c[..., 0]; self.spark = c[..., 1]
        p = os.path.join(folder, "%s_lit4.npy" % name); self.membrane = np.load(p).astype(np.float32)[..., 0] if os.path.exists(p) else None
        self.cell = json.load(open(os.path.join(folder, "cell7.json")))
        self.h, self.w = self.rest.shape[:2]
        # the strobing piece keeps to its own box: 42 px across, its glow included
        yy, xx = np.mgrid[0:self.h, 0:self.w].astype(np.float32); cx, cy = self.xy(*SPARK); r = np.hypot(xx-cx, yy-cy)/scale
        core = self.spark/max(1e-6, float(self.spark.max())); self.spark = np.clip(1.5*core, 0, 1)*smooth(20, 13, r)+.42*np.exp(-(r/7.5)**2)*smooth(20.5, 9, r)
    def xy(self, x, y): return (x-X0)*self.s, (y-Y0)*self.s
def smooth(e0, e1, x):
    t = np.clip((x-e0)/(e1-e0), 0, 1); return t*t*(3-2*t)
def reveal(L, level, f, tail=46.0):
    """The front inside one level: lit behind it, falling over `tail` px in front of nothing."""
    S = 2; im = Image.new("L", (L.w*S, L.h*S), 0); d = ImageDraw.Draw(im); g = np.zeros((L.h, L.w), np.float32)
    for fb in L.cell["fibres"]:
        if fb["level"] != level: continue
        P = np.array(fb["pts"]); s = np.r_[0, np.cumsum(np.hypot(*np.diff(P[:, :2], axis=0).T))]; end = f*s[-1]
        n = int(max(2, s[-1])); t = np.linspace(0, s[-1], n); x = np.interp(t, s, P[:, 0]); y = np.interp(t, s, P[:, 1]); r = np.interp(t, s, P[:, 3])
        v = smooth(end+7, end-7, t)
        o = np.argsort(v)
        for i in o:
            if v[i] <= .004: continue
            cx, cy = L.xy(x[i], y[i]); q = (r[i]+9)*L.s*S; d.ellipse((cx*S-q, cy*S-q, cx*S+q, cy*S+q), fill=int(255*v[i]))
    m = np.asarray(im.resize((L.w, L.h), Image.BOX), np.float32)/255
    return gaussian_filter(m, 1.6*L.s)
def heads(L, level, f):
    out = np.zeros((L.h, L.w), np.float32)
    yy, xx = np.mgrid[0:L.h, 0:L.w].astype(np.float32)
    for fb in L.cell["fibres"]:
        if fb["level"] != level: continue
        P = np.array(fb["pts"]); s = np.r_[0, np.cumsum(np.hypot(*np.diff(P[:, :2], axis=0).T))]
        for back, amp in ((0, 1.0), (9, .5), (18, .22)):
            t = max(0, f*s[-1]-back); cx, cy = L.xy(np.interp(t, s, P[:, 0]), np.interp(t, s, P[:, 1])); r = (np.interp(t, s, P[:, 3])*1.0+1.6)*L.s
            x0, x1, y0, y1 = int(max(0, cx-6*r)), int(min(L.w, cx+6*r+1)), int(max(0, cy-6*r)), int(min(L.h, cy+6*r+1))
            q = ((xx[y0:y1, x0:x1]-cx)**2+(yy[y0:y1, x0:x1]-cy)**2)/(r*r); out[y0:y1, x0:x1] += amp*(np.exp(-q*.9)+.10*np.exp(-q*.12))
    return out
def text(L, img, s, path, cap, x, base, anchor, level, wght=None, track=0):
    f = ImageFont.truetype(path, 1000)
    if wght: f.set_variation_by_axes(wght)
    b = f.getbbox("H", anchor="ls"); size = cap*L.s*1000/(-b[1]); f = ImageFont.truetype(path, size)
    if wght: f.set_variation_by_axes(wght)
    m = Image.new("L", (L.w, L.h), 0); d = ImageDraw.Draw(m); px, py = L.xy(x, base)
    if track:
        ww = sum(f.getlength(c)+track*L.s for c in s)-track*L.s; px -= ww if anchor[0] == "r" else ww/2 if anchor[0] == "m" else 0
        for c in s: d.text((px, py), c, font=f, anchor="ls", fill=255); px += f.getlength(c)+track*L.s
    else: d.text((px, py), s, font=f, anchor=anchor, fill=255)
    a = np.asarray(m, np.float32)[..., None]/255
    col = np.asarray(level, np.float32)*np.ones(3, np.float32); return img*(1-a)+col*a
def frame(L, st, fonts, logo=None, rest_k=1.0, tint=.35, haze=None):
    img = np.zeros((L.h, L.w, 3), np.float32)
    a = np.clip(L.rest[..., 3:4], 0, 1); rgb = L.rest[..., :3]            # Cycles writes premultiplied EXR
    y = rgb@LUM; pt = P_LIN/(P_LIN@LUM); col = y[..., None]*((1-tint)+tint*pt*.8)
    col = np.where(y[..., None] > 0, col, 0)*rest_k
    knee, top = .12, .33; ly = col@LUM; k = np.where(ly > knee, knee+(top-knee)*(1-np.exp(-(ly-knee)/(top-knee))), ly)/np.maximum(ly, 1e-6)
    img = img*(1-a)+col*k[..., None]
    if haze is not None: img = img+(1-a)*haze[..., None]*P_LIN
    X = st["x"]; add = np.zeros_like(img); g = st.get("gain", {})
    lit = np.zeros((L.h, L.w), np.float32)
    for lv in range(1, 6):
        behind = X-lv
        if lv in g: amt = g[lv]*L.level[lv]
        elif behind >= 0: amt = L.level[lv]*(st["floor"]+(1-st["floor"])*math.exp(-behind/1.1))
        elif behind > -1: amt = L.level[lv]*reveal(L, lv, behind+1)
        else: continue
        lit += amt
    if 0 < X < 5 and st.get("head", 1): lit += st["head"]*.9*heads(L, int(X)+1, X-int(X))
    if st.get("strand"): lit += st["strand"]*L.strands
    if st.get("ends") is not None:
        m = np.zeros((L.h, L.w), np.float32)
        for e in L.cell["ends"]:
            on = st["ends"](e["j"])
            if on <= 0: continue
            cx, cy = L.xy(*e["c"][:2]); r = 27*L.s; x0, x1, y0, y1 = [int(round(v)) for v in (cx-r, cx+r, cy-r, cy+r)]; m[max(0, y0):y1, max(0, x0):x1] = on
        lit += m*L.ends*1.25
    core = np.clip(lit-.55, 0, None)
    add = lit[..., None]*P_LIN*1.05 + (core*.55)[..., None]*np.ones(3)
    if st.get("ring") and L.membrane is not None:
        add += st["ring"]*np.clip(L.membrane, 0, 1.2)[..., None]*P_LIN
    elif st.get("ring"):
        S = 4; O = gb.outline(); im = Image.new("L", (L.w*S, L.h*S), 0); d = ImageDraw.Draw(im); pts = [tuple(v*S for v in L.xy(*p)) for p in O]
        d.line(pts, fill=255, width=int(3*L.s*S), joint="curve"); r = np.asarray(im.resize((L.w, L.h), Image.BOX), np.float32)/255
        add += st["ring"]*(r+.35*gaussian_filter(r, 5*L.s))[..., None]*P_LIN
    bloom = np.stack([gaussian_filter(add[..., c], 9*L.s) for c in range(3)], -1)*.35+np.stack([gaussian_filter(add[..., c], 3*L.s) for c in range(3)], -1)*.25
    img = img+add+bloom*st.get("bloom", 1)
    if st.get("spark"): img = img+st["spark"]*L.spark[..., None]
    f = lambda n: os.path.join(fonts, n)
    if not st.get("text", 1): return traces(L, img, st)
    img = text(L, img, st["gear"], f("saira-condensed/SairaCondensed-ExtraBold.ttf"), 184, 0, 184, "ms", 1.0)
    sv = f("saira/Saira[wdth,wght].ttf")
    # three tabular digits end at one edge, so the unit never moves
    img = text(L, img, st["speed"], sv, 100, SPEED_R, 100, "rs", .92, [500, 100])
    img = text(L, img, "MPH", sv, 28, SPEED_R+14, 100, "ls", .20, [700, 100])
    if logo is not None:
        lw = 320*L.s; im = logo.resize((int(lw), int(lw*logo.height/logo.width)), Image.LANCZOS); A = np.asarray(im, np.float32)/255
        cx, cy = L.xy(-404, 66); x0, y0 = int(cx-im.width/2), int(cy-im.height/2); al = A[..., 3:4]; reg = img[y0:y0+im.height, x0:x0+im.width]
        img[y0:y0+im.height, x0:x0+im.width] = reg*(1-al)+dec(A[..., :3])*.20/.9*al
    img = traces(L, img, st)
    for t, yb in (("THR", 148), ("BRK", 184), ("STR", 212)): img = text(L, img, t, f("chakra-petch/ChakraPetch-Bold.ttf"), 22, TRACE_X[1]+10, yb+11, "ls", .20)
    return img
def traces(L, img, st):
    # throttle, brake, steer run out along the axon's three branches, newest at the cell
    S = 4; im = Image.new("L", (L.w*S, L.h*S), 0); d = ImageDraw.Draw(im); im2 = Image.new("L", (L.w*S, L.h*S), 0); d2 = ImageDraw.Draw(im2)
    for i, (yb, amp) in enumerate(((148.0, 28.0), (184.0, 28.0), (212.0, 14.0))):
        q = st["trace"][i]; pts = [(TRACE_X[0]+t*(TRACE_X[1]-TRACE_X[0]), yb-q(t)*amp) for t in np.linspace(0, 1, 220)]
        (d2 if st["live"][i] else d).line([tuple(v*S for v in L.xy(*p)) for p in pts], fill=255, width=int((4.5 if st["live"][i] else 3)*L.s*S), joint="curve")
    for m, lv in ((im, np.array([1, 1, 1])*.09), (im2, P_LIN*.35+.55)):
        al = np.asarray(m.resize((L.w, L.h), Image.BOX), np.float32)[..., None]/255; img = img*(1-al)+lv*al
    return img
HAZE_CROP = (0, 0); HAZE_SOFT = 5.0
def tissue(L, path, level=.03, crop=HAZE_CROP, soft=HAZE_SOFT):
    """The neighbours behind the cell, far out of focus: 3 per cent, faded out over 160 px, inside 1200 x 520."""
    v = np.asarray(Image.open(path)).astype(np.float32)/65535; m = int(3*soft)+2; y, x = crop
    v = gaussian_filter(np.pad(v, m, mode="wrap")[y:y+560+2*m, x:x+1440+2*m], soft)[m:-m, m:-m]
    if L.s != 1: v = np.asarray(Image.fromarray(v).resize((L.w, L.h), Image.BICUBIC))
    yy, xx = np.mgrid[0:L.h, 0:L.w].astype(np.float32)
    # an oval pool of light round the crown, never a lit rectangle
    q = np.hypot((xx/L.s+X0)/600, (yy/L.s+Y0+30)/252)
    return (np.clip(v-.06, 0, 1.3)*level*smooth(1.0, .18, q)).astype(np.float32)
flat = lambda t: 0.0
step = lambda at, h: (lambda t: h/(1+math.exp((t-at)*60)))       # on for the newest part
lift_off = lambda a, b, h: (lambda t: h/(1+math.exp((t-b)*70))*1/(1+math.exp(-(t-a)*70)))
wave = lambda a: (lambda t: a*math.sin(t*2*math.pi*1.7+.6))
def pairs(n): return lambda j: 1.0 if min(j, 15-j) < n else 0.0
STATES = {
 "1_rest": dict(x=.0, floor=.5, head=0, strand=.0, gear="N", speed="0", trace=[flat]*3, live=[0, 0, 0]),
 "2_build_up": dict(x=3.45, floor=.42, head=.9, strand=.30, gear="4", speed="88", trace=[step(.62, .75), lift_off(.74, .97, .8), wave(.45)], live=[1, 0, 1]),
 "3_near_shift": dict(x=5.0, floor=.60, head=0, strand=.55, ends=pairs(5), gear="4", speed="104", trace=[step(.8, .95), flat, wave(.2)], live=[1, 0, 1]),
 "4_shift": dict(x=5.0, floor=1.0, head=0, gain={i: 1.15 for i in range(1, 6)}, strand=1.25, ends=pairs(8), gear="4", speed="112", trace=[step(.92, 1.0), flat, wave(.12)], live=[1, 0, 1]),
 "5_limiter_on": dict(x=5.0, floor=1.0, head=0, gain={1: 0, 2: 0, 3: .12, 4: .55, 5: .6}, strand=0, ring=.8, spark=1.0, ends=lambda j: .62, gear="4", speed="117", trace=[step(.92, 1.0), flat, wave(.12)], live=[1, 0, 1]),
 "7_brake_corner": dict(x=2.35, floor=.42, head=.9, strand=.18, gear="3", speed="64", trace=[lambda t: .9/(1+math.exp(-(t-.52)*60)), step(.50, .85), lambda t: .95/(1+math.exp((t-.42)*16))], live=[0, 1, 1]),
 "6_limiter_off": dict(x=5.0, floor=1.0, head=0, gain={1: 0, 2: 0, 3: .12, 4: .55, 5: .6}, strand=0, ring=.8, spark=.18, ends=lambda j: .62, gear="4", speed="117", trace=[step(.92, 1.0), flat, wave(.12)], live=[1, 0, 1]),
}
def diff_sheet(on, off, fonts, out):
    """Limiter on, off, and what changed between the two frames, with its box."""
    d = np.abs(np.asarray(on, int)-np.asarray(off, int)).max(-1); yy, xx = np.nonzero(d > 6); x0, x1, y0, y1 = xx.min(), xx.max(), yy.min(), yy.max()
    w, h = x1-x0+1, y1-y0+1; cx, cy = (x0+x1)//2, (y0+y1)//2; q = 90; box = (cx-q, cy-q, cx+q, cy+q); Z = 4
    sheet = Image.new("RGB", (3*Z*2*q+40, Z*2*q+70), (12, 12, 12)); dr = ImageDraw.Draw(sheet); ft = ImageFont.truetype(os.path.join(fonts, "chakra-petch/ChakraPetch-Bold.ttf"), 30)
    dm = Image.fromarray(np.clip(d*3, 0, 255).astype(np.uint8)).convert("RGB")
    for i, (im, t) in enumerate(((on, "LIMITER, LIT HALF"), (off, "LIMITER, DARK HALF"), (dm, "WHAT CHANGES: %d x %d PX (LIMIT 42)" % (w, h)))):
        x = i*(Z*2*q+20); sheet.paste(im.crop(box).resize((Z*2*q, Z*2*q), Image.LANCZOS), (x, 60)); dr.text((x+6, 10), t, font=ft, fill=(230, 230, 230))
        if i == 2: dr.rectangle((x+(x0-box[0])*Z-1, 60+(y0-box[1])*Z-1, x+(x1+1-box[0])*Z, 60+(y1+1-box[1])*Z), outline=(255, 190, 60), width=2)
    sheet.save(out); return w, h
def to8(img): return Image.fromarray((np.clip(enc(np.clip(img, 0, 1)), 0, 1)*255+.5).astype(np.uint8))
if __name__ == "__main__":
    folder, name, fonts, out = sys.argv[1:5]; sc = float(sys.argv[5]) if len(sys.argv) > 5 else 1
    L = Look(folder, name, sc); hz = tissue(L, HAZE) if os.path.exists(HAZE) else None; lg = Image.open(os.path.join(fonts, "..", "logos", "porsche_dial.png")).convert("RGBA")
    keep = {}
    for k, st in STATES.items():
        im = frame(L, st, fonts, lg, rest_k=REST_K, haze=hz); keep[k] = im; to8(im).save("%s_%s.png" % (out, k)); print(k, "p50 lit", float(np.median((im@LUM)[(im@LUM) > .002])))
    w, h = diff_sheet(to8(keep["5_limiter_on"]), to8(keep["6_limiter_off"]), fonts, "%s_limiter_diff.png" % out); print("limiter changes %d x %d px" % (w, h))
    if os.environ.get("PLATES"):
        for k, st in STATES.items(): to8(frame(L, dict(st, text=0), fonts, None, rest_k=REST_K, haze=hz)).save("%s_plate_%s.png" % (out, k))
