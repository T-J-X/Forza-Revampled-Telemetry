"""Board r13 at 1:1: a v25 frame's print and digits, the new plate, the new band, the new metal, all in linear light."""
import sys; exec(open(sys.argv[1] + "/m3.py").read())
W = "C:/Users/Terry/Documents/fh6-worktrees/slot-3-faraday/"; FX, FY, FW, FH = 1220, 1515, 1400, 560
TILT = ((6.5, 10.0), (6.0, 10.5), (7.0, 9.5)); SHEEN = dict(BOX3, L=.04)
def rgba(path, size=(FW, FH)):
    im = Image.open(path)
    a = np.asarray(im).astype(float); a = a / (65535. if a.max() > 255 else 255.)
    if a.shape[2] == 3: a = np.concatenate([a, np.ones(a.shape[:2] + (1,))], -1)
    p = np.concatenate([lin(a[..., :3]) * a[..., 3:], a[..., 3:]], -1)
    k = p.shape[1] // size[0]; return p.reshape(size[1], k, size[0], k, 4).mean((1, 3)) if k > 1 else p
def frame(path): return lin(np.asarray(Image.open(path).convert("RGB").crop((FX, FY, FX + FW, FY + FH))) / 255.)
yy, xx = np.mgrid[:FH, :FW]; X, Y = xx + .5 - 700, yy + .5 - 320; RR = np.hypot(X, Y)
WIN = (np.abs(np.abs(X) - 465) < 147) & (np.abs(Y) < 48); CH = (RR > 216.5) & (RR < 240.5); HUB = RR < 92
OLD = [rgba(W + "assets/clusters/faraday_mandala/hardware_%d.png" % i) for i in range(3)]
def light(F, wts=(1, 0, 0), smoke=.25):
    """What the frame adds to its own plate: digits, the lit band and its glow."""
    P = OLD[0][..., :3].copy()
    for i in (1, 2):
        if wts[i] > 0: P = P * (1 - wts[i] * OLD[i][..., 3:]) + wts[i] * OLD[i][..., :3]
    P = np.where(CH[..., None], P * (1 - smoke), P); return np.clip(F - P, 0, None), P
def compose(F, plate, metal_im, wts=(1, 0, 0), recolor=None, band_gain=1.0):
    L, P = light(F, wts); hw = (OLD[0][..., 3] > .003); nw = plate[..., 3] > .003
    out = np.where(hw[..., None], 0, F) * (1 - plate[..., 3:]) + plate[..., :3]
    keep = WIN | CH | ((RR > 203) & (RR < 216.5)); g = np.where(CH[..., None], band_gain, 1.0) * L
    if recolor is not None: g = np.where(((RR > 203) & (RR < 241))[..., None], lum(g)[..., None] * recolor / lum(recolor), g)
    out = out + np.where(keep[..., None], g, 0)
    m = np.zeros_like(out); m[320 - 210:320 + 210, 700 - 210:700 + 210] = metal_im; gear = np.where(HUB[..., None], F, 0)
    aa = np.clip(METAL_R - RR + .5, 0, 1)[..., None]; return out * (1 - aa) + aa * np.where(HUB[..., None], np.maximum(gear, m), m)
def save(im, path, z=1): I = Image.fromarray((enc(im) * 255).round().astype(np.uint8)); (I if z == 1 else I.resize((int(I.width * z), int(I.height * z)), Image.LANCZOS)).save(path)
def near(d, frac, deep=.45, reach=100.0, p=1.5):
    """Light falls with the distance to the lit lamps: 1 beside the lit arc, 1 - `deep` on the far side at the wall, no change at the middle."""
    a = (np.arctan2(d.y, d.x) - A0) % (2 * np.pi); sw = SW * frac; off = np.where(a <= sw, 0, np.minimum(a - sw, 2 * np.pi - a)); s = np.clip(np.degrees(off) / reach, 0, 1); s = s * s * (3 - 2 * s); return (1 - deep * s * (np.clip(d.r / METAL_R, 0, 1)) ** p)[..., None]
RING = dict(al=4, wd=8, so=1); BS = .45; TILT = ((6.5, 10.0), (5.5, 10.0), (8.5, 11.0))
def near(d, frac, deep=.5):
    """A straight shade over the metal: none up to the middle, `deep` at the wall opposite the lit arc's middle (one linear gradient in the kit)."""
    u = A0 + SW * frac / 2 + np.pi; s = np.clip((d.x * np.cos(u) + d.y * np.sin(u)) / METAL_R, 0, 1); return (1 - deep * s * s * (3 - 2 * s))[..., None]
def metal_r13(rpm, thr, shade=True, **k):
    d, im = metal3(rpm, thr, box=dict(BOX3, L=.04 * weights(rpm)[0]) if weights(rpm)[0] > 0 else None, **k); fr = k.get("frac") or rpm / MAXR; return d, im * near(d, fr) if shade else im
RING = dict(al=4, wd=8, so=1.0); TILT = ((6.5, 10.0), (5.5, 10.0), (7.5, 9.5))
def lamp_head(d, L=.10, lamps=12, wob=.35, r0=4.4, w=2.6, mid=.45, edge=8.5, so=1.2, tint=(.93, .98, 1.05)):
    """The panorama's stand-in: a frosted ring of `lamps` unlit lamps round a darker middle, dark beyond `edge` degrees; neutral light."""
    th = np.degrees(np.arccos(np.clip(d.R[..., 2], -1, 1))); az = np.arctan2(d.R[..., 1], d.R[..., 0]); sm = np.maximum(np.degrees(d.spread) * .5, so)
    rad = mid + (1 - mid) * np.exp(-((th - r0) / w) ** 2); beads = 1 + wob * np.cos(lamps * az) * np.clip(th / r0, 0, 1) ** 2 / (1 + (lamps * np.degrees(d.spread) / np.maximum(np.radians(th), .02) / 57.3 * .3) ** 2)
    return (L * rad * beads * np.clip((edge - th) / (2 * sm) + .5, 0, 1))[..., None] * np.array(tint)
def metal_r13(rpm, thr, col=PAL, shift=False, az=-2.3562, frac=None, shade=True, brim_=True, wall_L=.34, base=.12, head=.10, lvl=None, still=0.0, ease=1e-3, sign=1.0, tilt=None):
    """Board r13's metal: band-coloured light from the lit arc, a little of it all round, the neutral lamp head (the panorama), the fall-off, the wall line, the brim."""
    tl = tilt3(rpm, thr) if tilt is None else tilt; d = Dish2(rpm, thr, shift=SHIFT_RPM, still=still, ease=ease, tilt=tl, sign=sign); fr = rpm / MAXR if frac is None else frac
    if tl > 0:
        a, b = d.ring(RING["al"], RING["wd"], A0, SW * fr, RING["so"]); g = (level(rpm, shift) if lvl is None else lvl) * (SPARK[0] + (SPARK[1] - SPARK[0]) * drive(thr)) * min((np.degrees(tl) / 5.5) ** 2, 1)
        im = d.F * g * (GAIN * col * (a[..., None] + base * b[..., None]) + lamp_head(d, head)); im = im * near(d, fr) if shade else im
    else: im = np.zeros(d.R.shape)
    im = wall(im, d, fr, col=col, L=wall_L, bs=.35)
    if brim_: im = im * (1 - np.clip(94 - d.r + .5, 0, 1)[..., None]); im = brim(im, d, L=.22, az=az)
    return d, im
