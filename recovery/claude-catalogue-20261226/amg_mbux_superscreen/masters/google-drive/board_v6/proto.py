# High-fidelity light prototype of AmgMbuxSuperscreen v6 ("MBUX 1:1, but better").
# Scratchpad tool, never in the repo. Linear-light emission at 4K 1:1, then sRGB.
import math, os, sys
import numpy as np
from PIL import Image, ImageDraw, ImageFont

OUT = os.path.dirname(os.path.abspath(__file__))
REPO = sys.argv[1]
FONTS = os.path.join(REPO, "assets", "fonts", "barlow-semi-condensed")
SKY = os.path.join(REPO, "assets", "clusters", "amg_mbux_superscreen", "sky.png")
LOGO = os.path.join(REPO, "assets", "logos", "porsche_mono.png")

X0, Y0, W, H = -760, -340, 1520, 640
ys, xs = np.mgrid[0:H, 0:W].astype(np.float32)
X = xs + X0 + 0.5
Y = ys + Y0 + 0.5

LIMITER, SHIFT = 8700.0, 0.93
TUN = np.array([0.0, -36.0]); FAR = np.array([0.0, -60.0]); FAR_R = 64.0
CR, CW, CH = 300.0, 84.0, math.radians(48)
RINGS, RED, EASE = 12, 3, 1.7
R1 = CR - CW - 14.0
HOR = -58.0
TH, FB, BH = 44.0, 200.0, 214.0

def srgb_to_lin(c): c = np.asarray(c, np.float32) / 255.0; return np.where(c <= 0.04045, c / 12.92, ((c + 0.055) / 1.055) ** 2.4)
def lin_to_srgb(c): c = np.clip(c, 0, 1); return np.where(c <= 0.0031308, c * 12.92, 1.055 * np.power(c, 1 / 2.4) - 0.055)

PRIMARY = srgb_to_lin([227, 18, 46])
HOTC = srgb_to_lin([255, 90, 106])
WHITE = np.array([1.0, 1.0, 1.0], np.float32)
INK = srgb_to_lin([244, 247, 251])

def aa(d): return np.clip(0.5 - d, 0.0, 1.0)
def sstep(a, b, x): t = np.clip((x - a) / (b - a), 0, 1); return t * t * (3 - 2 * t)

def box(img, r, axis):
    if r < 1: return img
    c = np.cumsum(np.pad(img, [(r + 1, r) if a == axis else (0, 0) for a in range(img.ndim)], mode="constant"), axis=axis)
    n = img.shape[axis]
    a = np.take(c, np.arange(2 * r + 1, 2 * r + 1 + n), axis=axis)
    b = np.take(c, np.arange(0, n), axis=axis)
    return (a - b) / (2 * r + 1)

def blur(img, sigma):
    r = max(1, int(round(sigma * 0.9)))
    for _ in range(3):
        img = box(box(img, r, 0), r, 1)
    return img

def add(L, mask, color, k=1.0):
    L += mask[..., None] * (np.asarray(color, np.float32) * k)[None, None, :]

def over(L, mask, color):
    m = mask[..., None]
    L *= (1 - m); L += m * np.asarray(color, np.float32)

def ring_of(k):
    e = ((k + 1) / RINGS) ** EASE
    return FAR + (TUN - FAR) * e, FAR_R + (R1 - FAR_R) * e

def poly_mask(pts, ss=4):
    im = Image.new("L", (W * ss, H * ss), 0)
    ImageDraw.Draw(im).polygon([((x - X0) * ss, (y - Y0) * ss) for x, y in pts], fill=255)
    return np.asarray(im.resize((W, H), Image.BOX), np.float32) / 255.0

def text_mask(s, size, weight="Light", slant=0.0, anchor="mm", pos=(0, 0), tracking=0):
    font = ImageFont.truetype(os.path.join(FONTS, f"BarlowSemiCondensed-{weight}.ttf"), int(size * 4))
    ss = 4
    im = Image.new("L", (W * ss, H * ss), 0)
    d = ImageDraw.Draw(im)
    x, y = (pos[0] - X0) * ss, (pos[1] - Y0) * ss
    if tracking:
        widths = [d.textlength(ch, font=font) for ch in s]
        total = sum(widths) + tracking * ss * (len(s) - 1)
        cx = x - total / 2
        for ch, w in zip(s, widths):
            d.text((cx, y), ch, font=font, fill=255, anchor="lm"); cx += w + tracking * ss
    else:
        d.text((x, y), s, font=font, fill=255, anchor=anchor)
    if slant:
        im = im.transform(im.size, Image.AFFINE, (1, slant, -slant * y, 0, 1, 0), resample=Image.BICUBIC)
    return np.asarray(im.resize((W, H), Image.BOX), np.float32) / 255.0

def text_width(s, size, weight="Light"):
    font = ImageFont.truetype(os.path.join(FONTS, f"BarlowSemiCondensed-{weight}.ttf"), int(size * 4))
    return ImageDraw.Draw(Image.new("L", (8, 8))).textlength(s, font=font) / 4

def halftone(pitch, radius_map, angle=0.0):
    # hex-ish dot screen in screen space; radius_map in px per pixel
    u = X / pitch; v = Y / (pitch * 0.866)
    row = np.floor(v)
    u2 = u + 0.5 * (row % 2)
    cx = (np.floor(u2) + 0.5 - 0.5 * (row % 2)) * pitch
    cy = (row + 0.5) * pitch * 0.866
    d = np.hypot(X - cx, Y - cy) - radius_map
    return aa(d)

STATES = {
    "01_idle":           dict(rpm=900,  gear="N", up="1", dn="R", mph=0,   torque=0,   power=0,   boost=-1.6, glat=0.0,  glon=0.0,  brake=0.0, rain=0.0, scroll=0),
    "02_mid_cruise":     dict(rpm=5200, gear="4", up="5", dn="3", mph=118, torque=105, power=104, boost=5.6,  glat=0.18, glon=0.08, brake=0.0, rain=0.0, scroll=300),
    "03_redline_strobe": dict(rpm=8680, gear="5", up="6", dn="4", mph=152, torque=187, power=416, boost=16.0, glat=0.05, glon=0.42, brake=0.0, rain=0.0, scroll=640),
    "04_drift_braking":  dict(rpm=7100, gear="3", up="4", dn="2", mph=74,  torque=104, power=102, boost=3.4,  glat=-0.96, glon=-0.58, brake=0.62, rain=0.0, scroll=120),
    "05_rain_cruise":    dict(rpm=4600, gear="4", up="5", dn="3", mph=96,  torque=180, power=160, boost=2.9,  glat=0.10, glon=0.05, brake=0.0, rain=1.0, scroll=460),
}

sky_img = np.asarray(Image.open(SKY).convert("RGB").resize((1024, 224), Image.LANCZOS), np.float32)
sky_lin = srgb_to_lin(sky_img)
logo_img = Image.open(LOGO).convert("RGBA").getchannel("A")

def render(name, s):
    L = np.zeros((H, W, 3), np.float32)
    fill = min(max(s["rpm"] / LIMITER, 0), 1)
    over_shift = fill >= SHIFT
    tilt = math.radians(max(min(s["glat"] * 5.0, 8), -8))
    wet = s["rain"]

    # ---- ambient: a faint deep-violet stage, true black 40 px past the parts
    st = np.hypot(X / 470.0, (Y + 36) / 320.0)
    add(L, np.clip(1 - st, 0, 1) ** 1.6, srgb_to_lin([22, 14, 34]), 1.0)

    # ---- tunnel coordinates: continuous ring index per pixel
    q = np.stack([X - FAR[0], Y - FAR[1]], -1)
    dv = TUN - FAR; dr = R1 - FAR_R
    a = dv @ dv - dr * dr
    b = -2 * (q @ dv + FAR_R * dr)
    c = (q * q).sum(-1) - FAR_R ** 2
    disc = np.maximum(b * b - 4 * a * c, 0)
    e = (-b - np.sqrt(disc)) / (2 * a)
    e2 = (-b + np.sqrt(disc)) / (2 * a)
    e = np.where((e >= -1.0) & (e <= 1.2), e, e2)
    kk = RINGS * np.clip(e, 0, None) ** (1 / EASE) - 1  # rib k sits at kk == k
    (nc, nr) = ring_of(RINGS - 1)
    rn = np.hypot(X - nc[0], Y - nc[1])
    inside = aa(rn - nr)
    cy_e = FAR[1] + dv[1] * np.clip(e, 0, 1)
    rad_e = FAR_R + dr * np.clip(e, 0, 1)
    el = np.arctan2(-(Y - cy_e), np.abs(X - 0.0) + 1e-3)  # elevation of the wall point

    # horizon in the leaned frame
    hy = (Y - HOR) * math.cos(tilt) - X * math.sin(tilt)  # >0 below the horizon
    above = sstep(1.5, -1.5, hy)

    # ---- sky through the tunnel (kept: the clouds), leaned with lateral G
    xr = X * math.cos(tilt) + (Y - HOR) * math.sin(tilt)
    yr = hy + HOR
    u = ((xr + 512 + s["scroll"]) % 1024).astype(np.int32)
    v = np.clip((yr + 282).astype(np.int32), 0, 223)
    sky = sky_lin[v, u]
    gain = 0.95 * (1 - 0.35 * wet)
    if wet: sky = sky * 0.6 + sky.mean(-1, keepdims=True) * 0.4
    warm = max(0.0, (fill - 0.72) / 0.28) * 0.55
    if warm:
        t = np.clip((yr - (HOR - 180)) / 180, 0, 1)[..., None]
        sky = sky * (1 - warm * t * 0.5) + srgb_to_lin([255, 122, 58]) * warm * t * 0.5
    vig = np.clip(1 - (np.hypot(X - nc[0], Y - (nc[1] + nr * 0.25)) / nr - 0.55) / 0.45, 0.12, 1.0)
    tube = 1 - 0.78 * np.clip(e, 0, 1) ** 1.3
    skym = inside * above * vig * tube
    L += sky * (skym * gain)[..., None]

    # ---- tunnel walls: halftone bands lit far to near (the rev counter), dim when unlit
    lit = fill * RINGS
    band = np.floor(kk + 1)  # ring index this band belongs to (between rib band-1 and band)
    frac = kk - (band - 1)   # 0 at the outer rib .. 1 at the inner? (kk grows outward)
    frac = 1 - np.clip(frac, 0, 1)  # 0 at the inner (far) rib, 1 at the outer (near) rib
    valid = (kk > -1) & (band <= RINGS - 1) & (band >= 0)
    share = np.clip(lit - band + 0.5, 0, 1) * valid
    u_d = (band + 1) / RINGS
    prof = np.where(el < 0, np.cos(np.clip((el + 0.14) / 1.15, -1.5, 1.5) * 1.0) ** 2, 0.30 + 0.70 * np.clip(1 - el / 0.55, 0.0, 1) ** 1.5)
    prof = np.clip(prof, 0, 1) * (0.18 + 0.82 * np.clip(np.abs(X) / (rad_e + 1), 0, 1) ** 0.6)
    across = 0.35 + 0.65 * (1 - frac) ** 1.6  # bright at the far edge of each band, like a lit lip
    redz = band >= RINGS - RED
    hot = np.where(redz, 1.0, 0.0)
    intensity = share * prof * across * (0.35 + 0.95 * u_d)
    dots = halftone(4.2, 0.55 + 1.25 * np.clip(intensity, 0, 1))
    em = intensity * (0.30 + 0.85 * dots)
    col = np.broadcast_to(PRIMARY, L.shape).copy()
    if fill > 0.80:
        col = col * (1 - hot[..., None] * 0.6) + HOTC * (hot[..., None] * 0.6)
    if over_shift:
        col = col * (1 - hot[..., None] * 0.5) + srgb_to_lin([255, 120, 136]) * (hot[..., None] * 0.5)
    wall_em = col * (em * inside * 1.25)[..., None]
    # unlit walls: a dim wine halftone with the same light shape (the real display at idle)
    dim = (1 - share) * valid * prof * (0.05 + 0.06 * u_d) * (0.3 + 0.7 * halftone(4.2, 0.9))
    wall_em += srgb_to_lin([150, 20, 40]) * (dim * inside)[..., None]
    # ribs: thin satin-graphite lines lit from the vanishing point
    spacing = np.maximum(np.gradient(kk, axis=0) ** 2 + np.gradient(kk, axis=1) ** 2, 1e-6) ** -0.5
    rib_d = np.abs(kk - np.round(kk)) * spacing
    rib_w = 0.6 + 1.6 * np.clip((np.round(kk) + 1) / RINGS, 0, 1)
    rib = aa(rib_d - rib_w * 0.5) * (np.round(kk) >= 0) * (np.round(kk) <= RINGS - 1) * inside
    rib_lit = np.clip(lit - np.round(kk) + 0.5, 0, 1)
    rib_col = 0.025 + 0.20 * rib_lit * prof
    wall_em += srgb_to_lin([200, 205, 215]) * (rib * rib_col * (0.4 + 0.6 * prof))[..., None]
    # above the horizon the walls let the sky through: emission only, fading towards the top
    L *= (1 - (rib * 0.55 * above)[..., None])
    L += wall_em
    # the light at the end of the tunnel (the real display's glowing disc), warm haze on the horizon
    g1 = np.exp(-((X / 120) ** 2 + ((Y - HOR + 6) / 46) ** 2))
    add(L, g1 * inside, srgb_to_lin([255, 236, 220]), 0.22 + 0.25 * fill)
    hz = np.exp(-(hy / 9) ** 2) * np.clip(1 - np.abs(xr) / nr, 0, 1) ** 0.8 * inside
    add(L, hz, srgb_to_lin([255, 232, 214]), 0.35)

    # ---- the road (it covers the walls below the horizon): asphalt to black, edges, lanes
    def road_half(yy): s_ = np.clip((yy - HOR) / (FB - HOR), 0, 1); return TH + (BH - TH) * s_
    rd = np.maximum(np.abs(X) - road_half(Y), np.maximum(HOR - Y, Y - FB))
    rcov = aa(rd) * aa(rn - nr - 30)
    sv = np.clip((Y - HOR) / (FB - HOR), 0, 1)
    road = srgb_to_lin([34, 35, 41]) * (1 - sv[..., None]) ** 1.6 * (1 - 0.45 * wet)
    road = road * (1 - sstep(0.62, 1.0, sv))[..., None]
    sheen = np.exp(-(X / (18 + 60 * sv)) ** 2) * (1 - sv) ** 2.2 * (0.05 + 0.10 * wet)
    road = road + srgb_to_lin([255, 236, 220]) * sheen[..., None]
    over(L, rcov, road)
    # wet: the sky mirrored in the road (Fresnel, n 1.333)
    if wet:
        below = np.clip(hy, 0, None)
        inc = math.pi / 2 - np.arctan(below / 312.0)
        ci = np.cos(inc); stt = np.sin(inc) / 1.333; ct = np.sqrt(np.maximum(1 - stt * stt, 0))
        R = (((ci - 1.333 * ct) / (ci + 1.333 * ct)) ** 2 + ((ct - 1.333 * ci) / (ct + 1.333 * ci)) ** 2) / 2
        mv = np.clip((HOR - below + 282).astype(np.int32), 0, 223)
        mir = sky_lin[mv, u] * 0.6
        L += mir * (R * rcov * (1 - above) * 0.9)[..., None]
    # TJX: the road starts to glow towards the limiter, from the horizon towards the driver
    gl = min(max((fill - 0.80) / (SHIFT - 0.80), 0), 1)
    if gl > 0:
        reach = HOR + (FB - HOR) * gl
        front = sstep(reach + 2, reach - 26, Y)
        glow_col = PRIMARY * 0.7 + HOTC * 0.3
        k = (1 - sv) ** 0.6 * front * (0.55 + 0.45 * (1.0 if over_shift else gl))
        add(L, rcov * k, glow_col, 0.9)
        add(L, rcov * np.exp(-((Y - HOR) / 14) ** 2), srgb_to_lin([255, 214, 220]), 0.5 * gl)
    if s["brake"]:
        add(L, rcov * (1 - sv) ** 1.3, PRIMARY, 0.35 * s["brake"])
    # edge lines: bright at the horizon, fading to the driver
    for sx in (-1, 1):
        p0 = np.array([sx * TH, HOR]); p1 = np.array([sx * BH, FB])
        dd = p1 - p0; t = np.clip(((X - p0[0]) * dd[0] + (Y - p0[1]) * dd[1]) / (dd @ dd), 0, 1)
        dist = np.hypot(X - (p0[0] + dd[0] * t), Y - (p0[1] + dd[1] * t))
        add(L, aa(dist - (0.6 + 0.9 * t)) * (1 - t) ** 1.2, srgb_to_lin([230, 236, 244]), 0.75)
    # lane dashes in perspective
    lanes = np.zeros((H, W), np.float32)
    for i in range(6):
        s0 = (i + 0.35 + (s["scroll"] % 50) / 50.0) / 6; s1 = s0 + 0.42 / 6
        if s1 > 1: continue
        for sx in (-0.5, 0.5):
            y0 = HOR + (FB - HOR) * s0 * s0; y1 = HOR + (FB - HOR) * s1 * s1
            x0 = sx * (TH + (BH - TH) * s0 * s0); x1 = sx * (TH + (BH - TH) * s1 * s1)
            dd = np.array([x1 - x0, y1 - y0]); t = np.clip(((X - x0) * dd[0] + (Y - y0) * dd[1]) / (dd @ dd), 0, 1)
            dist = np.hypot(X - (x0 + dd[0] * t), Y - (y0 + dd[1] * t))
            lanes = np.maximum(lanes, aa(dist - (0.5 + 0.9 * s0)) * (0.55 - 0.4 * s0) * (0.4 + 0.6 * np.sin(np.pi * t)))
    add(L, lanes * rcov, srgb_to_lin([200, 206, 214]), 0.55)
    # the car's logo painted on the road, elongated like a road legend; glossy when wet
    lw, lh = 230, int(230 * 273 / 4096 * 1.0)
    lg = logo_img.resize((lw * 4, max(1, int(lh * 4 * 0.9))), Image.LANCZOS)
    canvas = Image.new("L", (W * 4, H * 4), 0)
    canvas.paste(lg, (int((0 - X0 - lw / 2) * 4), int((150 - Y0 - lh * 0.45) * 4)))
    lm = np.asarray(canvas.resize((W, H), Image.BOX), np.float32) / 255.0
    add(L, lm * rcov, srgb_to_lin([200, 205, 214]), 0.10 + 0.10 * wet)

    # ---- the horizon: haze, and on the limiter the strobe line (lit frame)
    if over_shift:
        line = aa(np.abs(hy) - 2.0) * np.clip(1 - np.abs(xr) / (nr - 6), 0, 1) ** 0.3 * inside
        add(L, line, WHITE, 1.2)
        add(L, blur(line, 6), srgb_to_lin([255, 220, 226]), 0.9)
    elif s["brake"]:
        add(L, aa(np.abs(hy) - 0.8) * np.clip(1 - np.abs(xr) / nr, 0, 1) * inside, PRIMARY, 0.9 * s["brake"])

    # ---- rain: streaks from the physical source, beads on the near ribs
    if wet:
        v = s["mph"] / 2.23694
        src = np.array([0.0, HOR - min(312 * 6.5 / max(v, 0.5), 1200)])
        rng = np.random.default_rng(11)
        streak = np.zeros((H, W), np.float32)
        for i in range(72):
            ang = rng.uniform(0, 2 * math.pi); sph = rng.uniform(0.1, 1.0)
            dvv = np.array([math.cos(ang), math.sin(ang)])
            dist0 = 40 + sph ** 2 * 300
            hd = src + dvv * dist0; ln = 5 + 45 * sph ** 2; tl = hd - dvv * ln
            if np.hypot(*(hd - nc)) > nr - 4 or np.hypot(*(tl - nc)) > nr - 4: continue
            dd = hd - tl
            x0, x1 = int(min(hd[0], tl[0]) - X0 - 3), int(max(hd[0], tl[0]) - X0 + 4)
            y0, y1 = int(min(hd[1], tl[1]) - Y0 - 3), int(max(hd[1], tl[1]) - Y0 + 4)
            sl = (slice(max(y0, 0), min(y1, H)), slice(max(x0, 0), min(x1, W)))
            t = np.clip(((X[sl] - tl[0]) * dd[0] + (Y[sl] - tl[1]) * dd[1]) / (dd @ dd), 0, 1)
            dist = np.hypot(X[sl] - (tl[0] + dd[0] * t), Y[sl] - (tl[1] + dd[1] * t))
            streak[sl] = np.maximum(streak[sl], aa(dist - (0.45 + 0.4 * sph)) * t * (0.15 + 0.35 * sph))
        add(L, streak, srgb_to_lin([220, 230, 242]), 0.9)
        for i in range(24):
            k = RINGS - 1 - (i % 3); (cc, r) = ring_of(k)
            an = math.radians(rng.uniform(18, 70) if i % 2 else rng.uniform(110, 162))
            bx, by = cc[0] + r * math.cos(an), cc[1] + r * math.sin(an)
            if by < HOR + 8 or abs(bx) < road_half(np.float32(by)) + 4: continue
            dd_ = np.hypot(X - bx, Y - by)
            add(L, aa(dd_ - 2.4) * 0.5, srgb_to_lin([150, 165, 185]), 0.25)
            add(L, aa(np.hypot(X - bx + 0.8, Y - by + 0.9) - 0.8), WHITE, 0.6)

    # ---- crescents: emitters (hot outer rim, red body, fine halftone, fading tips) with glow
    def cres_pts(side, inset=1.0):
        pts = []
        n = 96
        for i in range(n + 1):
            t = i / n; a_ = math.pi - CH + 2 * CH * t
            pts.append((math.cos(a_) * CR * (1 if side < 0 else -1), math.sin(a_) * CR + TUN[1]))
        for i in range(n, -1, -1):
            t = i / n; a_ = math.pi - CH + 2 * CH * t
            w = CW * max(math.sin(math.pi * t), 0) ** 0.38 * inset
            r = CR - w
            pts.append((math.cos(a_) * r * (1 if side < 0 else -1), math.sin(a_) * r + TUN[1]))
        return pts
    cm = poly_mask(cres_pts(-1)) + poly_mask(cres_pts(1))
    rr = np.hypot(X - TUN[0], Y - TUN[1])
    ang = np.arctan2(Y - TUN[1], np.abs(X - TUN[0]))  # 0 at 3/9 o'clock
    tpos = np.clip(0.5 + ang / (2 * CH), 0, 1)
    wloc = CW * np.maximum(np.sin(np.pi * tpos), 1e-3) ** 0.38
    across_c = np.clip((CR - rr) / wloc, 0, 1)  # 0 outer edge .. 1 inner edge
    tips = sstep(0.0, 0.16, tpos) * sstep(1.0, 0.84, tpos)
    heat = 0.62 + 0.38 * sstep(0.55, 0.95, fill)
    body = (0.42 + 0.58 * np.exp(-across_c * 2.6)) * heat
    rim = np.exp(-((CR - rr - 1.5) / 1.6) ** 2) * 0.9 * heat
    inner = np.exp(-((across_c - 1) * wloc / 2.0) ** 2) * 0.35 * heat
    dots_c = halftone(3.6, 0.65 + 0.9 * body)
    c_em = (body * (0.55 + 0.45 * dots_c) + inner) * tips
    crescent = PRIMARY[None, None, :] * (c_em * cm)[..., None] * 1.15 + HOTC[None, None, :] * (rim * cm * tips)[..., None]
    glow = blur(crescent, 16) * 0.55 + blur(crescent, 5) * 0.35
    L = L * (1 - cm[..., None] * 0.92) + crescent + glow

    # ---- side scales: polished hairline rims, fine ticks, numerals on black, live fill
    A0, A1 = math.radians(150), math.radians(216)
    BOUT, BIN = 392.0, 312.0
    sp = (0.08, 0.92)
    for nm, val, full, unit, side in (("torque", s["torque"], 600.0, "lb-ft", -1), ("power", s["power"], 600.0, "hp", 1)):
        def ang_of(t): a_ = A0 + (A1 - A0) * t; return a_ if side < 0 else math.pi - a_
        aa_ = np.arctan2(Y - TUN[1], X - TUN[0])
        if side > 0: aa_ = math.pi - aa_
        aa_ = np.mod(aa_, 2 * math.pi)
        tt = (aa_ - A0) / (A1 - A0)
        inarc = sstep(-0.02, 0.06, tt) * sstep(1.02, 0.94, tt)
        # faint violet band (the real display's dark band), very low
        bandm = aa(BIN - rr) * aa(rr - BOUT) * inarc * (1 - cm)
        add(L, bandm * (0.4 + 0.6 * ((rr - BIN) / (BOUT - BIN))), srgb_to_lin([38, 30, 52]), 0.35)
        rimline = aa(np.abs(rr - BOUT) - 0.9) * inarc * np.sin(np.pi * np.clip(tt, 0, 1)) ** 0.5
        add(L, rimline, srgb_to_lin([205, 212, 222]), 0.42)
        add(L, aa(np.abs(rr - BIN) - 0.5) * inarc, srgb_to_lin([120, 110, 140]), 0.25)
        for i in range(21):
            t = sp[0] + (sp[1] - sp[0]) * i / 20; a_ = ang_of(t)
            major = i % 5 == 0
            p0 = TUN + np.array([math.cos(a_), math.sin(a_)]) * (BOUT - 2)
            p1 = TUN + np.array([math.cos(a_), math.sin(a_)]) * (BOUT - (20 if major else 10))
            dd = p1 - p0; tq = np.clip(((X - p0[0]) * dd[0] + (Y - p0[1]) * dd[1]) / (dd @ dd), 0, 1)
            dist = np.hypot(X - (p0[0] + dd[0] * tq), Y - (p0[1] + dd[1] * tq))
            add(L, aa(dist - (1.1 if major else 0.6)), srgb_to_lin([200, 206, 216]), 0.2 if major else 0.12)
            if major:
                q_ = TUN + np.array([math.cos(a_), math.sin(a_)]) * 346
                add(L, text_mask(str(int(full * i / 20)), 25, "Light", 0.10, "mm", (q_[0], q_[1])), srgb_to_lin([200, 206, 216]), 0.22)
        vt = sp[0] + (sp[1] - sp[0]) * min(val / full, 1)
        fillm = aa(np.abs(rr - (BOUT + 4)) - 1.6) * sstep(sp[0] - 0.005, sp[0] + 0.005, tt) * sstep(vt + 0.004, vt - 0.004, tt)
        if val > 0:
            add(L, fillm, WHITE, 1.0); add(L, blur(fillm, 5), WHITE, 0.6)
        vx = side * 400
        add(L, text_mask(str(int(val)), 40, "Light", 0.10, "mm", (vx, 161)), INK, 0.92)
        add(L, text_mask(unit, 17, "Medium", 0, "mm", (vx, 190)), srgb_to_lin([160, 166, 176]), 0.6)

    # ---- G-Force: smoked lens with red rings (the real display's red disc), crosshair, hot dot
    gx, gy, wr = -500.0, -52.0, 76.0
    gd = np.hypot(X - gx, Y - gy)
    disc_m = aa(gd - wr)
    lensc = srgb_to_lin([40, 4, 12]) * (0.25 + 0.75 * (gd / wr) ** 2)[..., None]
    L += lensc * disc_m[..., None]
    for rr_, k_ in ((wr * 0.5, 0.55), (wr - 2.5, 0.9)):
        add(L, aa(np.abs(gd - rr_) - 0.8), PRIMARY, k_)
    add(L, blur(aa(np.abs(gd - (wr - 2.5)) - 0.8), 4), PRIMARY, 0.5)
    cross = (aa(np.abs(Y - gy) - 0.5) * aa(np.abs(X - gx) - (wr - 10))) + (aa(np.abs(X - gx) - 0.5) * aa(np.abs(Y - gy) - (wr - 10)))
    add(L, np.clip(cross, 0, 1), srgb_to_lin([180, 60, 76]), 0.35)
    spec = np.exp(-(((X - gx + 24) / 30) ** 2 + ((Y - gy + 34) / 12) ** 2)) * disc_m
    dx, dy = gx - s["glat"] / 1.5 * (wr - 8), gy + s["glon"] / 1.5 * (wr - 8)
    dot = aa(np.hypot(X - dx, Y - dy) - 7.0)
    add(L, dot, HOTC, 1.3); add(L, blur(dot, 6), PRIMARY, 1.4); add(L, aa(np.hypot(X - dx, Y - dy) - 2.5), WHITE, 0.8)
    add(L, text_mask("G-Force", 21, "Regular", 0, "mm", (gx, gy - wr - 30)), WHITE, 0.62)

    # ---- Engine data: hairline dial, fine ticks, numerals, hot red boost arc
    bx, by = 500.0, -52.0
    bd = np.hypot(X - bx, Y - by)
    L *= (1 - aa(bd - wr) * 0.9)[..., None]
    add(L, aa(np.abs(bd - wr) - 0.8), srgb_to_lin([180, 186, 196]), 0.3)
    ba = np.mod(np.arctan2(Y - by, X - bx) - math.radians(135), 2 * math.pi) / math.radians(270)
    for i in range(21):
        a_ = math.radians(135) + math.radians(270) * i / 20; major = i % 5 == 0
        p0 = np.array([bx, by]) + np.array([math.cos(a_), math.sin(a_)]) * (wr - 6)
        p1 = np.array([bx, by]) + np.array([math.cos(a_), math.sin(a_)]) * (wr - (17 if major else 11))
        dd = p1 - p0; tq = np.clip(((X - p0[0]) * dd[0] + (Y - p0[1]) * dd[1]) / (dd @ dd), 0, 1)
        dist = np.hypot(X - (p0[0] + dd[0] * tq), Y - (p0[1] + dd[1] * tq))
        add(L, aa(dist - (0.9 if major else 0.5)), WHITE, 0.35 if major else 0.2)
    bt = (min(max(s["boost"] / 14.5038, -1), 2) + 1) / 3; zt = 1 / 3
    lo_, hi_ = min(bt, zt), max(bt, zt)
    if hi_ - lo_ > 0.004:
        arcm = aa(np.abs(bd - (wr - 3)) - 2.5) * sstep(lo_ - 0.003, lo_ + 0.003, ba) * sstep(hi_ + 0.003, hi_ - 0.003, ba)
        add(L, arcm, PRIMARY, 1.1); add(L, blur(arcm, 5), PRIMARY, 0.9)
        add(L, aa(np.abs(bd - (wr - 3)) - 0.5) * (arcm > 0.5), HOTC, 0.8)
    add(L, text_mask(f"{s['boost']:.1f}", 38, "Light", 0.10, "mm", (bx, by - 4)), INK, 0.92)
    add(L, text_mask("psi", 16, "Medium", 0, "mm", (bx, by + 26)), srgb_to_lin([160, 166, 176]), 0.6)
    add(L, text_mask("Engine data", 21, "Regular", 0, "mm", (bx, by - wr - 30)), WHITE, 0.62)
    add(L, text_mask("Boost", 17, "Regular", 0, "mm", (bx, by + wr + 26)), srgb_to_lin([160, 166, 176]), 0.55)

    # ---- speed (rank 2): light, slanted, large; unit under it as on the real display
    sp_ = str(int(s["mph"]))
    add(L, text_mask(sp_, 104, "Light", 0.10, "mm", (0, -206)), INK, 1.0)
    add(L, text_mask("mph", 21, "Regular", 0, "mm", (0, -146)), srgb_to_lin([180, 186, 196]), 0.6)
    ln_ = aa(np.abs(Y + 160) - 0.5) * np.clip(1 - np.abs(np.abs(X) - 150) / 90, 0, 1) * (np.abs(X) > 70)
    add(L, ln_, srgb_to_lin([200, 206, 216]), 0.35)
    # ---- rpm on the road: quieter than the speed
    rp = str(int(round(s["rpm"] / 100) * 100))
    add(L, text_mask(rp, 50, "Light", 0.10, "mm", (0, 60)), INK, 0.85)
    add(L, text_mask("rpm", 17, "Regular", 0, "mm", (0, 94)), srgb_to_lin([170, 176, 186]), 0.55)
    # ---- gear (rank 1) and the selector column
    add(L, text_mask(s["gear"], 160, "Regular", 0, "mm", (642, 142)), INK, 1.0)
    add(L, text_mask(s["up"], 26, "Regular", 0, "mm", (568, 108)), INK, 0.4)
    add(L, text_mask("M", 26, "SemiBold", 0, "mm", (568, 142)), PRIMARY, 1.2)
    add(L, text_mask(s["dn"], 26, "Regular", 0, "mm", (568, 176)), INK, 0.4)

    # soft shoulder on highlights, then sRGB
    Lc = np.where(L > 0.8, 0.8 + (1 - np.exp(-(L - 0.8) * 2.5)) * 0.2, L)
    img = (lin_to_srgb(Lc) * 255 + 0.5).astype(np.uint8)
    crop = Image.fromarray(img, "RGB")
    crop.save(os.path.join(OUT, f"proto_v6_{name}_crop.png"))
    full = Image.new("RGB", (3840, 2160), (0, 0, 0))
    full.paste(crop, (1920 + X0, 1835 + Y0))
    full.save(os.path.join(OUT, f"proto_v6_{name}.png"))

if __name__ == "__main__":
    which = sys.argv[2:] or list(STATES)
    for n in which:
        render(n, STATES[n]); print("rendered", n)
