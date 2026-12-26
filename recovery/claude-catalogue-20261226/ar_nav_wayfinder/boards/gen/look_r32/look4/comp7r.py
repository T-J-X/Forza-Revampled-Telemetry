# Look test 4 / board R3.2: puts the passes of look4.py together the way the dash will at run time.
#   python comp6.py <view> <passes dir> <tag> [state ...]     (view: cockpit, hood, compact)
# Env: OUTSC (pixels per local px), N (samples of the road per pixel), NOTEXT=1 (light and hardware only).
import json, os, sys
import cv2
import numpy as np
from PIL import Image, ImageDraw, ImageFont

REPO = 'C:/Users/Terry/Documents/FOV and Dash digtal clusters/.claude/worktrees/affectionate-feynman-8494b3/assets/'
HERE = os.path.dirname(os.path.abspath(__file__))
VIEW, DIR, TAG = sys.argv[1:4]
P = json.load(open(os.path.join(HERE, VIEW + '.json')))
ZR = 5.4; P['zn'] = float(os.environ.get('ZS', 6.02))      # the metal runs from 5.4 m, the scale starts where the kerb comes into the picture
SC = float(os.environ.get('OUTSC', 1))
NS = int(os.environ.get('N', 12))
TEXT = not os.environ.get('NOTEXT')
W, H = int(P['w'] * SC), int(P['h'] * SC)
F, VP, Y0, EYE, SEG = P['f'], P['vp'], P['y0'], 1.1, 10
KK = P['kerb_k']
YA, YB = VP + F * (EYE - .071 * KK) / P['zn'], VP + F * (EYE - .071 * KK) / P['zf']     # the lamp line's ends
XA, XB = P['x0'] * F / P['zn'], P['x0'] * F / P['zf']
SHIFT = .90
YR = VP + F * (EYE - .071 * KK) / ZR
CRUISE = float(os.environ.get('CRUISE', 1.15))

BLUE = np.array([0.055, 0.30, 1.0]); VIO = np.array([0.36, 0.17, 1.0]); AMB = np.array([1.0, 0.36, 0.035])
CYN = np.array([0.03, 0.46, 0.95]); INK = np.array([.905, .93, .965]); LUM = np.array([.2126, .7152, .0722])

def enc(x):
    x = np.clip(x, 0, 1)
    return np.where(x <= 0.0031308, x * 12.92, 1.055 * np.power(np.maximum(x, 1e-9), 1 / 2.4) - 0.055)
def dec(s):
    s = np.asarray(s, np.float32)
    return np.where(s <= 0.04045, s / 12.92, ((s + 0.055) / 1.055) ** 2.4)
MUTED = dec(np.array([0x70, 0x7C, 0x88]) / 255); NOTE = dec(np.array([0x8B, 0x97, 0xA3]) / 255); GOOD = dec(np.array([0x2B, 0xE3, 0x7A]) / 255); BAD = dec(np.array([0xFF, 0x5A, 0x63]) / 255)

def rd(n):
    a = np.load(os.path.join(DIR, n + '.npy'))
    a = np.clip(a, 0, None)
    return a if a.shape[:2] == (H, W) else cv2.resize(a, (W, H), interpolation=cv2.INTER_CUBIC if a.shape[1] < W else cv2.INTER_AREA).clip(0)
def lum(x): return (x[..., :3] * LUM).sum(-1)
def smooth(x, a, b):
    t = np.clip((x - a) / (b - a), 0, 1)
    return t * t * (3 - 2 * t)
def knee(x, k=.07, cap=.27):
    # the ledger's roll-off: untouched to k, then towards cap without ever reaching it
    y = lum(x)
    o = np.where(y > k, k + (cap - k) * (1 - np.exp(-(np.maximum(y, k) - k) / (cap - k))), y)
    s = x[..., :3] * (o / np.maximum(y, 1e-6))[..., None]
    return np.minimum(s, cap * 1.6)

LOGO = {'cockpit': .22, 'hood': .25, 'compact': .15}[VIEW]
GAIN = float(os.environ.get('METAL', {'compact': .31, 'hood': .29}.get(VIEW, .38)))
hw = rd('hw'); plate = knee(hw * GAIN); ha = np.clip(hw[..., 3:4], 0, 1)
_y, _x = np.mgrid[0:H, 0:W].astype(np.float32); HE = (smooth(P['h'] - 3 - _y / SC, 0, 46) * smooth(P['w'] / 2 - 4 - np.abs(_x / SC - P['w'] / 2), 0, 70))[..., None]; plate = plate * HE
face, ms, lens, sill, beam, mk = [rd(n) for n in ('face', 'mspill', 'lens', 'sill', 'beam', 'mask')]
face = face * HE; ms = ms * HE
rs = [rd('rspill_%02d' % i)[..., :3] for i in range(SEG)]
# The lamp dims towards its far end on the road, or its streak on the asphalt ends in an upright edge.
TAPER = [1.0] * 6 + [.90, .72, .50, .28]
fm, sm, lm = (np.clip(mk[..., i:i + 1], 0, 1) for i in range(3))
GATE = {}                                  # g: two passes agree; o: seen once, its lintel still open
for k in ('g', 'o'):
    a, b, c, d = [np.load(os.path.join(DIR, '%s_%s.npy' % (k, n))).clip(0) for n in ('hw', 'guide', 'spill', 'mask')]
    GATE[k] = (np.dstack([knee(a * GAIN), a[..., 3:4].clip(0, 1)]).astype(np.float32), b[..., :3].astype(np.float32), c[..., :3].astype(np.float32), d[..., 1:2].astype(np.float32))
GSC = GATE['g'][0].shape[1] / P['w']; GZ = P['gates'][0]['z']

yy, xx = np.mgrid[0:H, 0:W].astype(np.float32)
ly = (yy + .5) / SC + Y0; lx = (xx + .5) / SC - P['w'] / 2
below = ly > VP + 3
z = np.where(below, F * EYE / np.maximum(ly - VP, 1e-3), 1e6).astype(np.float32); gx = (lx * z / F).astype(np.float32)
bottom, half = Y0 + P['h'], P['w'] / 2
# the road runs to black before the envelope's edge
edge = smooth(bottom - 4 - ly, 0, 58) * smooth(half - 6 - np.abs(lx), 0, 90)
road_mask = (below * edge)[..., None].astype(np.float32)

# ---------------------------------------------------------------- the hood view's scene and its sheet of road
def bonnet():
    rng = np.random.default_rng(3); n = cv2.GaussianBlur(rng.random((H, W), np.float32), (0, 0), .8 * SC); n = (n - n.mean()) / n.std()
    road = .20 + .02 * n + .05 * (ly + 220) / 400; line = np.exp(-((lx + 560 + (ly + 220) * 1.6) / 16) ** 2); road = road * (1 - line) + .72 * line
    top = -138 + .00016 * lx ** 2; paint = .74 - .22 * np.clip((ly - top) / 330, 0, 1) + .10 * np.exp(-((np.abs(lx) - 430 - (ly - top) * .5) / 60) ** 2) - .16 * np.exp(-((np.abs(lx) - 520 - (ly - top) * .55) / 22) ** 2)
    t = np.clip((ly - top) / 3 + .5, 0, 1); lip = np.exp(-((ly - top + 5) / 5) ** 2)
    return ((road * (1 - .75 * lip)) * (1 - t) + paint * t)[..., None] * np.array([1.0, 1.0, .985])
def sheet():
    # A piece of road: the kerbs are its borders, their near ends its near edge; past their far ends it
    # narrows with the lane and thins out to the horizon.
    yn, yb, r = VP + F * EYE / P['zn'], 158.0, 26.0; xe = (P['x0'] + .02) * F / P['zn']
    side = (P['x0'] + .02) * np.maximum(ly - VP, 0) / EYE; soft = np.clip((yn - ly) / 60, 0, 1) * 9 + 1.2
    trap = np.clip((side - np.abs(lx)) / soft + .5, 0, 1)
    qx, qy = np.abs(lx) - (xe - r), ly - (yb - r); foot_ = np.clip((r - np.hypot(np.maximum(qx, 0), np.maximum(qy, 0)) - np.minimum(np.maximum(qx, qy), 0) * 0) / 1.2 + .5, 0, 1)
    m = np.where(ly < yn, trap, foot_ * (np.abs(lx) < xe + 1))
    sheet.whole = m
    return (m * smooth(ly, VP + 8, VP + 62) * below)[..., None].astype(np.float32)

# ---------------------------------------------------------------- the asphalt
def tile():
    ph = cv2.imread(os.environ.get('GROUND', 'D:/FH6/dashes/ar_nav_wayfinder/masters/ar_nav_wayfinder_ground_e_photo.png')).astype(np.float32)[..., 1] / 255
    ph = dec(ph).astype(np.float32); n = ph.shape[0]
    ph = ph / cv2.GaussianBlur(np.tile(ph, (3, 3)), (0, 0), 120)[n:2 * n, n:2 * n]
    w = np.clip(np.minimum(np.arange(n), n - 1 - np.arange(n)) / 90.0, 0, 1); w = w[:, None] * w[None]
    return (ph * w + np.roll(ph, (n // 2, n // 2), (0, 1)) * (1 - w)).astype(np.float32)
TILE = tile(); TN = TILE.shape[0]; TP = np.pad(TILE, ((0, 1), (0, 1)), 'wrap')
TM = float(os.environ.get('TILE', 1.8)); CON = float(os.environ.get('CON', 2.6))
_det = {}
def asphalt(travel, beta, shutter):
    """The grain as the eye keeps it: averaged over the pixel's own ground and over `shutter` metres
    of the car's real path, so that a slide draws it sideways."""
    key = (round(travel, 2), round(beta, 3), round(shutter, 3))
    if key not in _det:
        out = np.zeros((H, W), np.float32); foot = z * z / (F * EYE) / SC
        rng = np.random.default_rng(5); jit = rng.random((H, W), np.float32) - .5
        for i in range(NS):
            o = (i + .5 + jit * .9) / NS - .5
            m = o * shutter
            v = z + travel + o * foot * (shutter < .02) + m * np.cos(beta) + (((i * 5) % NS + .5) / NS - .5) * foot
            u = gx + m * np.sin(beta) + (((i * 7) % NS + .5) / NS - .5) * z / F / SC
            out += cv2.remap(TP, ((u / TM * TN) % TN).astype(np.float32), ((v / TM * TN) % TN).astype(np.float32), cv2.INTER_LINEAR)
        d = np.clip(1 + (out / NS - 1) * CON, .2, 2.8)
        _det[key] = np.where(below, d, 1)[..., None].astype(np.float32)
    return _det[key]

# ---------------------------------------------------------------- the way ahead
LINE_END = {'cockpit': 189, 'hood': 116, 'compact': 194}[VIEW]
NEAR_END = F * EYE / (LINE_END - VP)                    # the line ends above the logo's row
def path(curve, beta=0.0, off=0.0, reach=420.0, ds=0.25):
    """The remembered line from the car: `curve` is [(from m, curvature 1/m)], right positive."""
    n = int(reach / ds); s = np.arange(n) * ds
    k = np.zeros(n); ramp = 12.0
    for (a, kk), (_, k0) in zip(curve, [(0, curve[0][1])] + curve[:-1]):
        t = np.clip((s - a) / ramp + .5, 0, 1); k = np.where(s > a - ramp / 2, k0 + (kk - k0) * t, k)
    h = beta + np.concatenate([[0], np.cumsum(k * ds)[:-1]])
    x = off + np.concatenate([[0], np.cumsum(np.sin(h) * ds)[:-1]]); zz = np.concatenate([[0], np.cumsum(np.cos(h) * ds)[:-1]])
    bad = np.where((np.cos(h) < .12) | (np.gradient(zz) <= 0))[0]
    e = bad[0] if len(bad) else n
    return dict(s=s[:e], x=x[:e], z=zz[:e], h=h[:e])
def at(p, s): return [float(np.interp(s, p['s'], p[k])) for k in ('x', 'z', 'h')]
def ribbon(p, spans, half_w=.8, rest=CYN):
    """The remembered line as light on the road: two soft edges, a breath of light between them, in the
    colour of the pedal it was driven with. `spans` is [(from m, to m, colour)]."""
    zc = np.minimum(z, 1e5); xr = np.interp(zc, p['z'], p['x']); hr = np.interp(zc, p['z'], p['h']); sr = np.interp(zc, p['z'], p['s'])
    inside = zc < p['z'][-1]
    c = np.cos(hr); lat = (gx - xr) * c
    # one pixel on the screen, as metres across the line: near the horizon the line lies flat, so the rows count too
    px = np.hypot(zc / F * c, (lx / F * c - np.sin(hr)) * zc * zc / (F * EYE))
    sig = np.maximum(1.5 * px, .030); hold = np.minimum(1, .030 / sig + .45)
    e = np.exp(-((np.abs(lat) - half_w) / sig) ** 2) * hold
    body = np.clip((half_w - np.abs(lat)) / (px * 1.5) + .5, 0, 1)
    far = smooth(ly, VP + 4, VP + 60) ** .8; near = smooth(zc, NEAR_END, NEAR_END * 1.17) * (1 - smooth(sr, 110, 280))
    col = np.broadcast_to(rest, (H, W, 3)).astype(np.float32).copy()
    for a, b, cc in spans:
        t = (smooth(sr, a - 1.5, a + 1.5) * (1 - smooth(sr, b - 6, b + 6)))[..., None]; col = col * (1 - t) + np.asarray(cc) * t
    return ((e * .95 + body * .055) * far * near * inside * below)[..., None] * col

# ---------------------------------------------------------------- the gate: one sprite at every distance
def gate(p, s, kind='g'):
    g_plate, g_guide, g_spill, g_mask = GATE[kind]
    x, zg, h = at(p, s); k = GZ / zg; cx = np.cos(h)
    ys, xs = VP + F * EYE / zg, F * x / zg
    ys0 = VP + F * EYE / GZ
    # sprite: scale about the foot; turn = foreshortening only
    M = np.array([[k * cx * SC / GSC, 0, (xs + P['w'] / 2) * SC - P['w'] / 2 * SC * k * cx], [0, k * SC / GSC, (ys - Y0) * SC - (ys0 - Y0) * SC * k]], np.float32)
    src = [g_plate, g_guide, g_mask]
    r = k * SC / GSC
    out = []
    for a in src:
        if r < .7: a = cv2.GaussianBlur(a, (0, 0), .45 / r)
        o = cv2.warpAffine(a, M, (W, H), flags=cv2.INTER_LINEAR); out.append(o if o.ndim == 3 else o[..., None])
    # its light on the road, by ground position
    zs = GZ + (z - zg); X = (gx - x) * cx
    u = (F * X / np.maximum(zs, .5) + P['w'] / 2) * GSC - .5; v = (VP + F * EYE / np.maximum(zs, .5) - Y0) * GSC - .5
    sp = cv2.remap(g_spill, u.astype(np.float32), v.astype(np.float32), cv2.INTER_LINEAR) * ((zs > 6) & below)[..., None]
    return out + [sp]

# ---------------------------------------------------------------- lettering
FD = REPO + 'fonts/'
FONT = {'cond8': (FD + 'saira-condensed/SairaCondensed-ExtraBold.ttf', None), 'cond6': (FD + 'saira-condensed/SairaCondensed-Bold.ttf', None),
        'light': (FD + 'saira/Saira[wdth,wght].ttf', 300), 'medium': (FD + 'saira/Saira[wdth,wght].ttf', 500), 'regular': (FD + 'saira/Saira[wdth,wght].ttf', 400), 'tit': (FD + 'titillium-web/TitilliumWeb-Bold.ttf', None)}
def text(x, y, s, fam, size, anchor='ls', track=0):
    p, wg = FONT[fam]; f = ImageFont.truetype(p, int(round(size * SC)))
    if wg: f.set_variation_by_axes([wg, 100] if f.get_variation_axes()[0]['name'] in (b'Weight', 'Weight') else [100, wg])
    im = Image.new('L', (W, H)); dr = ImageDraw.Draw(im); X, Y = (x + P['w'] / 2) * SC, (y - Y0) * SC
    if track:
        tot = sum(f.getlength(c) + track * SC for c in s) - track * SC; X = X - tot if anchor[0] == 'r' else X
        for c in s: dr.text((X, Y), c, 255, f, 'ls'); X += f.getlength(c) + track * SC
    else: dr.text((X, Y), s, 255, f, anchor)
    return (np.asarray(im, np.float32) / 255)[..., None]
def width(s, fam, size):
    return ImageFont.truetype(FONT[fam][0], int(round(size * SC))).getlength(s) / SC
def pict(x, y, w, h, open_=False):
    # the gate on the road as a small sign: two posts and a lintel, the lintel open in the middle for a corner seen once
    t = max(w * .20, 9.2 if VIEW == 'hood' else 8.6); cx, cy, r_ = x + w / 2, y - h + 200, w * .24; hw_, hh = w / 2 - t / 2, 200 - t / 2
    qx, qy = np.abs(lx - cx) - (hw_ - r_), np.abs(ly - cy) - (hh - r_)
    d = np.abs(np.hypot(np.maximum(qx, 0), np.maximum(qy, 0)) + np.minimum(np.maximum(qx, qy), 0) - r_) - t / 2
    m = np.clip(.5 - d * SC, 0, 1) * np.clip((y - ly) * SC + .5, 0, 1)
    if open_: m = m * np.clip((np.abs(lx - cx) - w * .17) * SC + .5, 0, 1)
    return m[..., None].astype(np.float32)
def over(img, a, c): return img * (1 - a) + a * np.asarray(c, np.float32)
def rrect(cx, cy, hw_, hh):
    return np.clip(hh - np.hypot(np.maximum(np.abs(lx - cx) - (hw_ - hh), 0), ly - cy) + .5 / SC, 0, 1)[..., None]
def logo(cx, cy, w, name='porsche_dial.png'):
    im = Image.open(REPO + 'logos/' + name).convert('RGBA'); im = im.crop(im.getchannel('A').getbbox()); h = w * im.height / im.width
    im = im.resize((int(w * SC), int(h * SC)), Image.LANCZOS); can = Image.new('RGBA', (W, H)); can.paste(im, (int((cx + P['w'] / 2 - w / 2) * SC), int((cy - Y0 - h / 2) * SC)))
    return (np.asarray(can, np.float32) / 255)[..., 3:4]

LAY = {
    'cockpit': dict(gear=(0, -128, 214), speed=(-200, -128, 160, 'light'), unit=(-200, -87, 36), status=(230, -186, 40), delta=(230, -186, 100), dlab=(230, -152, 36),
                    dist=(230, -102, 56, 42), ghost=(70, -144, 84), ghostlab=(70, -214, 34), tick=(116, -157, 7, 26, 14), logo=(0, 206, 300)),
    'hood': dict(gear=(0, -86, 160), speed=(-170, -86, 100, 'regular'), unit=(-170, -49, 36), status=(200, -116, 36), delta=(200, -116, 76), dlab=(200, -86, 34),
                 dist=(200, -45, 46, 38), ghost=(62, -94, 66), ghostlab=(62, -150, 32), tick=(98, -104, 6, 21, 12), logo=(0, 133, 300)),
    'compact': dict(gear=(0, -84, 240), speed=(-150, -84, 134, 'medium'), unit=None, status=None, delta=(158, -156, 84), dlab=None,
                    dist=(158, -84, 74, 0), ghost=(158, -156, 116), ghostlab=None, tick=(230, -183, 11, 50, 22), logo=(0, 222, 560), swap=True),
}[VIEW]

KEY, POOL = float(os.environ.get('KEY', 3.2)), float(os.environ.get('POOL', .92))
def halo(a, r=KEY):
    # what holds a glyph on a white bonnet: a black edge
    k = cv2.getStructuringElement(cv2.MORPH_ELLIPSE, (int(2 * r * SC) | 1,) * 2); d = cv2.GaussianBlur(cv2.dilate(a[..., 0].astype(np.float32), k), (0, 0), .7 * SC)
    return (d * .95)[..., None]
def night():
    """The hood's dark ground: one soft arch on the car's axis, from kerb to kerb over the gear. Numbers, lamps and gate
    stand in it; below, the kerbs and the road close it. On black it is not there."""
    cx, w0, top, base = 10.0, float(os.environ.get('NW', 470)), -220.0, 40.0
    t = np.clip((ly - top) / (base - top), 0, 1); half = w0 * (1 - (1 - t) ** 2.7) ** .5
    m = smooth(half - np.abs(lx - cx), 0, 84) * smooth(ly, top, top + 24)
    kerb = YB + (np.abs(lx) - XB) * (YA - YB) / (XA - XB)          # the kerb's own line; the arch ends behind its metal
    cut = np.where(np.abs(lx) > XB, np.clip((kerb + 5 - ly) / 3 + .5, 0, 1), 1)
    m = m * np.maximum(cut, sheet.whole) * (1 - smooth(ly, YB + 30, YB + 100))
    return (m * POOL)[..., None].astype(np.float32)

def shear(st):
    # the kerbs stand on the same ground
    par = st.get('par', 0.0); mx = ((lx - par * np.maximum(ly - VP, 0) / (F * EYE / P['zn']) + P['w'] / 2) * SC - .5).astype(np.float32)
    return [cv2.remap(a.astype(np.float32), mx, yy, cv2.INTER_CUBIC).reshape(H, W, -1).clip(0) for a in (plate, ha, face[..., :3], ms[..., :3], fm)]

def frame(st):
    global plate, ha, face, ms, fm
    keep = (plate, ha, face, ms, fm)
    if st.get('par'): plate, ha, face, ms, fm = shear(st)
    try: return frame_(st)
    finally: plate, ha, face, ms, fm = keep

def frame_(st):
    rpm = st['rpm']; shift = rpm >= SHIFT; col = VIO if shift else BLUE; fr = 1.0 if shift else rpm
    heat = np.clip((rpm - .75) / (SHIFT - .75), 0, 1)
    held = .60 if st.get('bead') else 1.0
    level = 1.55 * held if shift else CRUISE                                         # up to 0.50 in cruise; full light only from the shift point on
    v = st['speed'] * .44704; beta = np.radians(st.get('slip', 0)); p = path(st['curve'], beta, st.get('off', 0.0))
    gate_s = st.get('gate')
    # --- the road
    light = beam[..., :3] * .5
    for i in range(SEG): light = light + rs[i] * TAPER[i] * np.clip((YR - (YA + (YB - YA) * fr)) / (YR - YB) * SEG - i, 0, 1) * col * (1.25 * held if shift else .85 + .3 * heat)
    spans = [(gate_s, gate_s + st.get('brake', 70), AMB)] if gate_s is not None else [(0, st['amber'], AMB)] if st.get('amber') else []
    if st.get('braking'): spans = [(-9, st['braking'], AMB)] + spans
    light = light + ribbon(p, spans, rest=CYN if st.get('charted', True) else np.array([.30, .36, .42])) * st.get('rib', .42) * (1 if st.get('charted', True) else (1 - smooth(z, 25, 60))[..., None])
    gl = gate(p, gate_s, 'o' if st.get('open') else 'g') if gate_s is not None else None
    g2 = gate(p, st['gate2'], 'o' if st.get('open2') else 'g') if st.get('gate2') else None
    seen = float(1 - smooth(np.float32(gate_s), 170, 240)) if gate_s is not None else 0.0   # a far gate is only its distance: it stands on the road once it is wide enough to see
    if gl: light = light + gl[3] * AMB * 1.8 * st.get('glow', 1.0) * seen
    lx_, ly_, lw_ = LAY['logo']; lh = lw_ * 70 / 966
    lg = text(lx_, ly_ + lh * .62, st['name'], 'cond8', lh * 1.72, 'ms', 0) if st.get('name') else logo(lx_, ly_, lw_)
    light = light + cv2.GaussianBlur(lg, (0, 0), .7 * SC)[..., None] * INK * LOGO + cv2.GaussianBlur(lg, (0, 0), 7 * SC)[..., None] * INK * .012
    img = light * asphalt(st.get('travel', 0.0), beta, v / 60) * road_mask
    A = np.ones((H, W, 1), np.float32)
    if VIEW == 'hood':
        sh = sheet(); A = 1 - (1 - sh * .97) * (1 - night()); img = img * sh
    # --- the gate, which clears the gear and its sill by 12 px
    glyph = text(LAY['gear'][0], LAY['gear'][1], st['gear'], 'cond8', LAY['gear'][2], 'ms')
    s_ = P['sill']; bar = rrect(0, s_[1], s_[2], s_[3])
    if g2:                                 # the one after it: standing, not lit up
        a = g2[0][..., 3:4]; img = img * (1 - a) + g2[0][..., :3] + g2[1] * g2[2] * np.array([.62, .72, .82]) * .30; A = A * (1 - a) + a
    if gl:
        near = cv2.distanceTransform((np.maximum(glyph, bar)[..., 0] < .5).astype(np.uint8), cv2.DIST_L2, 5) / SC
        clear = smooth(near, 1, 13)[..., None] * seen
        if VIEW == 'hood':
            xf, zf_, _ = at(p, gate_s); clear = clear * float(1 - smooth(abs(xf), P['x0'] - 1.4, P['x0'] - .7))
        a = gl[0][..., 3:4] * clear; img = img * (1 - a) + gl[0][..., :3] * clear; A = A * (1 - a) + a
        q = gl[1] * gl[2] * clear; img = img + q * AMB * 1.25 + np.clip(q - .7, 0, None) * .5
    par = st.get('par', 0.0)
    if par:
        M_ = lambda a: cv2.remap(a.astype(np.float32), ((lx - par * np.maximum(ly - VP, 0) / (F * EYE / P['zn']) + P['w'] / 2) * SC - .5).astype(np.float32), yy, cv2.INTER_CUBIC).reshape(H, W, -1)
        img = M_(img); A = M_(A)
    # --- the kerbs
    cut = lambda f, soft: np.ones((H, W, 1)) if f >= 1 else np.clip((ly - (YA + (YB - YA) * f)) / soft + .5, 0, 1)[..., None]
    A = A * (1 - ha) + ha
    img = img * (1 - ha) + plate + ms[..., :3] * (1 - fm) * cut(fr, 5) * col * (.75 * held if shift else .45 + .2 * heat)
    pl = face[..., :3] * fm * cut(fr, 2.5); img = img + pl * level * col + np.clip(pl * level - (.62 if shift else .88), 0, None) * (.55 + .45 * col) * (1.2 if shift else .42)
    if not shift: img = img + (1 - cut(SHIFT, 2)) * fm * face[..., :3] * VIO * .055
    ys_ = YA + (YB - YA) * SHIFT; mark = np.exp(-((ly - ys_) / (1.15 * max(1, KK * .9))) ** 2)[..., None] * fm
    img = img * (1 - mark * .9) + mark * ((VIO * .55 + .10) if not shift else np.array([.95, .93, 1.0]))
    if st.get('bead'):
        q = np.clip(lens[..., :1] / 1.30, 0, 1) ** 2.1; b = {1: 1.0, 2: .2}[st['bead']]
        img = img * (1 - lm) + lm * (plate * (1 - b) + b * (q * 1.28 * np.array([.96, .97, 1.0]) + q * .05 * VIO))
    if shift: img = img + sill[..., :3] * (VIO * 1.35 * held) * sm + np.clip(sill[..., :3] * sm * held - .35, 0, None) * .75
    if VIEW == 'hood':
        # every number's edge and shadow first, then the numbers
        words = [glyph] + [m for m, _ in numbers(st, gate_s)]
        allw = np.maximum.reduce(words); k = halo(allw)
        img = img * (1 - k); A = A * (1 - k) + k
    bare, Ab = img, A                      # the picture under the live text layers
    if TEXT:
        img = over(img, glyph, INK); A = A * (1 - glyph) + glyph
        for m, c in numbers(st, gate_s): img = over(img, m, c); A = A * (1 - m) + m
    if VIEW == 'hood' and os.environ.get('BACK'):
        bg = enc(bonnet() if os.environ['BACK'] == '1' else np.ones((H, W, 3), np.float32)); lay = lambda i, a: dec(np.clip(enc(i) + bg * (1 - np.clip(a, 0, 1)), 0, 1)); img = lay(img, A); bare = lay(bare, Ab)
    frame.alpha = A; frame.bare = bare
    return img

def numbers(st, gate_s):
    out = []; add = lambda m, c: out.append((m, np.asarray(c, np.float32)))
    x, y, size, fam = LAY['speed']; add(text(x, y, str(st['speed']), fam, size, 'rs'), INK)
    if LAY['unit']: add(text(*LAY['unit'][:2], 'mph', 'tit', LAY['unit'][2], 'rs'), MUTED)
    if LAY['status'] and not st.get('charted', True): add(text(*LAY['status'][:2], 'uncharted', 'tit', LAY['status'][2]), MUTED)
    if st.get('delta') and not (LAY.get('swap') and st.get('ghost')):
        add(text(*LAY['delta'][:2], st['delta'], 'cond8', LAY['delta'][2]), BAD if st['delta'][0] == '+' else GOOD)
        if LAY['dlab']: add(text(*LAY['dlab'][:2], 'vs best', 'tit', LAY['dlab'][2]), MUTED)
    if gate_s is not None:
        x, y, size, lab = LAY['dist']; ft = gate_s * 3.28084; step = 25 if ft < 300 else 50; s = f'{int(round(ft / step) * step)}'
        if lab: add(pict(x, y, lab, size * .70, st.get('open')), MUTED); x += lab + 14
        add(text(x, y, s, 'cond6', size), INK); add(text(x + width(s, 'cond6', size) + size * .16, y, 'ft', 'cond6', size), INK * .62 if lab else INK)
    if st.get('ghost') and LAY['ghost'][2]:
        add(text(*LAY['ghost'][:2], st['ghost'], 'cond8', LAY['ghost'][2]), AMB + .02)
        if LAY['ghostlab']: add(text(*LAY['ghostlab'][:2], 'target', 'tit', LAY['ghostlab'][2]), MUTED)
        x, y, w, h, gap = LAY['tick']
        for i in range(st.get('down', 0)): add((np.clip((w / 2 - np.abs(lx - x - i * gap - w / 2)) * SC + .5, 0, 1) * np.clip((h / 2 - np.abs(ly - y)) * SC + .5, 0, 1))[..., None], AMB + .02)
    return out

# The states: one car, speeds and revs that belong together (5th runs out at 204 mph, 4th at 163, 3rd at 127, 2nd at 94).
STATES = {
    'A_cruise': dict(gear='5', speed=112, rpm=.55, curve=[(0, .0009), (110, .0004)], off=-.25, gate=246, delta='−0.42'),
    'B_gate': dict(gear='5', speed=131, rpm=.643, curve=[(0, 0.0), (62, .011)], off=.35, gate=30.5, brake=48, delta='−0.42', ghost='3', down=2),
    'B2_build': dict(gear='4', speed=137, rpm=.84, curve=[(0, .0002), (110, -.0012)], off=.1, gate=340, delta='−0.61'),
    'C_shift': dict(gear='4', speed=151, rpm=.926, curve=[(0, .0002), (110, -.0012)], off=.1, gate=300, delta='−0.61'),
    'C2_limiter': dict(gear='4', speed=163, rpm=1.0, curve=[(0, .0002), (110, -.0012)], off=.1, gate=262, delta='−0.61', bead=1),
    'C3_limiter_off': dict(gear='4', speed=163, rpm=1.0, curve=[(0, .0002), (110, -.0012)], off=.1, gate=262, delta='−0.61', bead=2),
    'D_uncharted': dict(gear='3', speed=74, rpm=.58, curve=[(0, -.0042)], charted=False),
    'G_two_gates': dict(gear='4', speed=96, rpm=.59, curve=[(0, .0006), (45, -.0022)], off=0.0, gate=61, open=True, brake=38, gate2=112, delta='−0.20', ghost='3', down=1),
    'F_depth_1g': dict(gear='5', speed=112, rpm=.55, curve=[(0, .0009), (110, .0004)], off=-.25, gate=246, delta='−0.42', par=4.0),
    'I_braking': dict(gear='4', speed=104, rpm=.638, curve=[(0, 0.0), (30, .011)], off=.35, gate=None, amber=44, delta='−0.42', ghost='3', down=1),
    'H_name': dict(gear='5', speed=112, rpm=.55, curve=[(0, .0009), (110, .0004)], off=-.25, gate=246, delta='−0.42', name='TJX'),
    'E_slide': dict(gear='2', speed=52, rpm=.70, curve=[(0, -.021)], slip=25, off=0.0, gate=None, delta='+0.18', braking=0),
}
FACE = {'cond8': ('Saira Condensed', 800), 'cond6': ('Saira Condensed', 700), 'light': ('Saira', 300), 'regular': ('Saira', 400), 'medium': ('Saira', 500), 'tit': ('Titillium Web', 700)}
def words(st):
    # every live text of a state: name, x, baseline y, string, family, weight, size, colour, anchor, tracking
    global text, pict
    keep, sign, rec = text, pict, []
    def pict(x, y, w, h, open_=False):
        rec.append([x, y, 'gate sign, open' if open_ else 'gate sign', 'shape', w, h, 'ls', 0]); return np.zeros((1, 1, 1), np.float32)
    def text(x, y, t, fam, size, anchor='ls', track=0):
        rec.append([x, y, t, *FACE[fam], size, anchor, track]); return np.zeros((1, 1, 1), np.float32)
    try:
        g = [LAY['gear'][0], LAY['gear'][1], st['gear'], *FACE['cond8'], LAY['gear'][2], 'ms', 0]
        cols = [c for _, c in numbers(st, st.get('gate'))]
        hexs = lambda c: '#' + ''.join('%02X' % int(round(float(enc(np.float32(v))) * 255)) for v in np.clip(c, 0, 1))
        return [g + [hexs(INK)]] + [r + [hexs(c)] for r, c in zip(rec, cols)]
    finally: text, pict = keep, sign
def out(name, img):
    im = (enc(img) * 255 + .5).astype(np.uint8)[..., ::-1]; cv2.imwrite(os.path.join(DIR, name + '.png'), im); return im
if __name__ == '__main__':
    want = sys.argv[4:] or list(STATES)
    import json
    json.dump({n: words(STATES[n]) for n in STATES}, open(os.path.join(DIR, 'words.json'), 'w', encoding='utf-8'), ensure_ascii=False, indent=0)
    for n in want:
        im = frame(STATES[n]); out(TAG + n, im); out(TAG + n + '_bare', frame.bare)
        np.save(os.path.join(DIR, TAG + n + '.lin.npy'), im.astype(np.float32)); print('wrote', TAG + n, flush=True)
