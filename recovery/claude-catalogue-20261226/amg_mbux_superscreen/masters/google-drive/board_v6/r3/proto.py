# High-fidelity light prototype of AmgMbuxSuperscreen v6 ("MBUX 1:1, but better").
# Scratchpad tool, never in the repo. Linear-light emission at 4K 1:1, then sRGB.
import math, os, sys
import numpy as np
from PIL import Image, ImageDraw, ImageFilter, ImageFont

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
CR, CW, CH = 300.0, 76.0, math.radians(60)
# lune: the inner edge is one circular arc whose circle (centre pushed toward the axis) meets the
# outer circle exactly at the tips, so the tips are pointed and the inner edge never bends into an S
LUNE_D = (CR ** 2 - (CR - CW) ** 2) / (2 * (CR - CW - CR * math.cos(CH)))
LUNE_R = CR - CW + LUNE_D
RINGS, RED, EASE = 12, 3, 1.7
R1 = 202.0
LUMW = np.array([0.2126, 0.7152, 0.0722], np.float32)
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

XI = X - 0.5; YI = Y - 0.5  # integer pixel coordinates

def halftone(pitch, radius_map, rowp=None):
    # quincunx dot screen locked to the pixel grid: integer pitch, rows offset by an integer half pitch,
    # dot centres on pixel centres, so it never beats against the WOLED subpixels or moires when scaled
    rowp = rowp or pitch
    row = np.floor(YI / rowp)
    off = (row % 2) * (pitch // 2)
    cx = np.floor((XI - off) / pitch) * pitch + off + pitch // 2 + 0.5
    cy = row * rowp + rowp // 2 + 0.5
    return aa(np.hypot(X - cx, Y - cy) - radius_map)

def soft_box(m, pad, feather):
    # a feathered keep-out around a glyph block (its bounding box plus pad)
    yy_, xx_ = np.nonzero(m > 0.05)
    if len(xx_) == 0: return np.zeros((H, W), np.float32)
    bx0, bx1 = xx_.min() + X0 - pad, xx_.max() + X0 + 1 + pad
    by0, by1 = yy_.min() + Y0 - pad, yy_.max() + Y0 + 1 + pad
    dd = np.maximum(np.maximum(bx0 - X, X - bx1), np.maximum(by0 - Y, Y - by1))
    return sstep(feather, 0.0, dd)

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
# the logo as road paint: a 2x texture with a soft wear mask (baked into the plate in the kit)
_la = np.asarray(logo_img.resize((840, 192), Image.LANCZOS), np.float32) / 255.0
_wr = np.random.default_rng(7)
_low = np.asarray(Image.fromarray((_wr.random((12, 48)) * 255).astype(np.uint8)).resize((420, 96), Image.BICUBIC), np.float32) / 255.0
_fine = _wr.random((96, 420)).astype(np.float32)
_fine = np.asarray(Image.fromarray((_fine * 255).astype(np.uint8)).filter(ImageFilter.GaussianBlur(0.8)), np.float32) / 255.0
LOGO_TEX = _la
# road plate stand-ins: an aggregate grain (road-plane UV) and a column noise for the wet streaks
_gr = np.random.default_rng(5)
GRAIN = (_gr.random((128, 128)).astype(np.float32) - 0.5) * 2
_cn = _gr.random(512).astype(np.float32)
_cn = np.convolve(np.concatenate([_cn[-24:], _cn, _cn[:24]]), np.hanning(25) / np.hanning(25).sum(), mode="same")[24:-24]
COLN = np.clip((_cn - _cn.min()) / (_cn.max() - _cn.min()), 0, 1) ** 1.5
_asph = srgb_to_lin([150, 154, 168]); ASPH = _asph / float(_asph @ LUMW)  # neutral-cool, unit luminance
# blue-ish noise for the +-0.5 LSB dither (a high-passed white noise, tiled)
_dn = np.random.default_rng(3).random((H, W)).astype(np.float32)
_hp = _dn - blur(_dn, 1.2)
DITHER = (_hp / np.abs(_hp).max() * 0.5).astype(np.float32)

def render(name, s):
    L = np.zeros((H, W, 3), np.float32)
    fill = min(max(s["rpm"] / LIMITER, 0), 1)
    over_shift = fill >= SHIFT
    tilt = math.radians(max(min(s["glat"] * 5.0, 8), -8))
    wet = s["rain"]

    # the digit blocks first: the rain and the lane dashes keep clear of them
    sp_ = str(int(s["mph"]))
    SPY, SPS = -192.0, 88
    tm = text_mask(sp_, SPS, "Regular", 0.10, "mm", (0, SPY))
    tm_u = text_mask("mph", 21, "Regular", 0, "mm", (0, -134))
    rp = str(int(round(s["rpm"] / 100) * 100))
    RPY, RPS = 34.0, 56
    tr = text_mask(rp, RPS, "Regular", 0.10, "mm", (0, RPY))
    tr_u = text_mask("rpm", 17, "Regular", 0, "mm", (0, 70))

    # ---- ambient: a faint deep wine stage (its hue follows the red sources, no navy halo), true
    # black 40 px past the parts
    st = np.hypot(X / 470.0, (Y + 36) / 320.0)
    # held inside the y -320..240 box: true black beyond it
    add(L, np.clip(1 - st, 0, 1) ** 1.6 * sstep(-320.0, -290.0, Y) * sstep(240.0, 205.0, Y), srgb_to_lin([22, 12, 19]), 1.0)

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
    # no rim: the near walls fade softly into black before the crescents
    soft = sstep(nr + 4, nr - 22, rn)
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
        # warmed by a multiplicative tint, so the clouds keep their local contrast (no flat haze)
        t = np.clip((yr - (HOR - 180)) / 180, 0, 1)[..., None]
        tint = np.array([1.30, 0.80, 0.58], np.float32)
        sky = sky * (1 - warm * t + warm * t * tint)
    vig = np.clip(1 - (np.hypot(X - nc[0], Y - (nc[1] + nr * 0.25)) / nr - 0.70) / 0.32, 0.12, 1.0)
    tube = 1 - 0.40 * np.clip(e, 0, 1) ** 1.6
    skym = soft * above * vig * tube
    skyL = sky * (skym * gain)[..., None]
    # the sky near the horizon capped at 0.10 relative luminance (OLED: the glow at the vanishing
    # point sits in one place), looser higher up: a smooth vertical gain gradient (baked from the
    # plate), so the clouds keep their texture instead of clipping flat; no horizontal band edges
    ls = skyL @ LUMW
    hb = np.clip(np.round(-hy), 0, 320).astype(np.int32)
    peak = np.zeros(321, np.float32)
    np.maximum.at(peak, hb[above > 0.5], ls[above > 0.5])
    capb = 0.17 + 0.48 * sstep(20.0, 110.0, np.arange(321, dtype=np.float32))
    gb = np.minimum(1.0, capb / np.maximum(peak, 1e-6))
    gb = np.minimum(gb, np.convolve(np.pad(gb, 6, mode="edge"), np.ones(13) / 13, mode="valid"))
    skyL *= gb[hb][..., None]
    L += skyL

    # ---- tunnel walls: halftone bands lit far to near (the rev counter), dim when unlit
    lit = fill * RINGS
    band = np.floor(kk + 1)  # ring index this band belongs to (between rib band-1 and band)
    frac = kk - (band - 1)   # 0 at the outer rib .. 1 at the inner? (kk grows outward)
    frac = 1 - np.clip(frac, 0, 1)  # 0 at the inner (far) rib, 1 at the outer (near) rib
    valid = (kk > -1) & (band <= RINGS - 1) & (band >= 0)
    share = np.clip(lit - band + 0.5, 0, 1) * valid
    u_d = (band + 1) / RINGS
    # the halftone fill lives on the side walls and below the horizon; over the sky it fades out by
    # about 40 degrees of elevation, so the clouds stay clean and only the ring lines cross them
    prof = np.where(el < 0, np.cos(np.clip((el + 0.14) / 1.15, -1.5, 1.5) * 1.0) ** 2, np.clip(1 - el / 0.70, 0.0, 1) ** 1.6)
    prof = np.clip(prof, 0, 1) * (0.18 + 0.82 * np.clip(np.abs(X) / (rad_e + 1), 0, 1) ** 0.6)
    across = 0.35 + 0.65 * (1 - frac) ** 1.6  # bright at the far edge of each band, like a lit lip
    redz = band >= RINGS - RED
    hot = np.where(redz, 1.0, 0.0)
    intensity = share * prof * across * (0.35 + 0.95 * u_d)
    dots = halftone(4, 0.55 + 1.25 * np.clip(intensity, 0, 1))
    dots = dots * (1 - 0.35 * hot) + 0.35 * hot
    em = intensity * (0.30 + 0.85 * dots)
    if over_shift:
        em = em * 0.35  # on the limiter the perforation fill recedes and the ribs carry the light
    col = np.broadcast_to(PRIMARY, L.shape).copy()
    if fill > 0.80:
        col = col * (1 - hot[..., None] * 0.3) + HOTC * (hot[..., None] * 0.3)
    # the halftone fill fades over a wider band at the disc's edge than the ribs, so a lit tunnel
    # (the limiter) never reads as a red ball with a hard rim
    soft_f = sstep(nr + 2, nr - 46, rn)
    wall_em = col * (em * soft_f * 1.25)[..., None]
    # unlit walls: a dim wine halftone with the same light shape (the real display at idle)
    dim = (1 - share) * valid * prof * (0.05 + 0.06 * u_d) * (0.3 + 0.7 * halftone(4, 0.9))
    wall_em += srgb_to_lin([150, 20, 40]) * (dim * soft_f)[..., None]
    # ribs: thin satin-graphite lines lit from the vanishing point; the outermost one is not drawn (no rim)
    spacing = np.maximum(np.gradient(kk, axis=0) ** 2 + np.gradient(kk, axis=1) ** 2, 1e-6) ** -0.5
    rib_d = np.abs(kk - np.round(kk)) * spacing
    rib_w = 0.6 + 1.6 * np.clip((np.round(kk) + 1) / RINGS, 0, 1)
    # the road lies on the tunnel floor: no rib line ever crosses it
    _rh = TH + (BH - TH) * np.clip((Y - HOR) / (FB - HOR), 0, 1)
    offroad = 1 - aa(np.maximum(np.abs(X) - _rh - 1.0, HOR + 1.0 - Y))
    rib = aa(rib_d - rib_w * 0.5) * (np.round(kk) >= 0) * (np.round(kk) <= RINGS - 2) * soft * offroad
    rib_lit = np.clip(lit - np.round(kk) + 0.5, 0, 1)
    # unlit ribs: satin graphite that gains light toward the viewer (far ones fine and dim)
    dep = np.clip((np.round(kk) + 1) / RINGS, 0, 1)
    rib_col = (0.010 + 0.040 * dep) * (1 - rib_lit)
    wall_em += srgb_to_lin([200, 205, 215]) * (rib * rib_col * (0.45 + 0.55 * prof))[..., None]
    # lit ribs: crisp emissive red lines with a pink core and a tight glow, also across the sky, so the
    # rev count reads from the rings themselves (about twice the unlit contrast)
    ribL = rib * rib_lit * (0.45 + 0.55 * dep) * (0.55 + 0.45 * np.clip(prof * 2, 0, 1)) * (1 - 0.72 * above * sstep(0.05, 0.45, el))
    wall_em += (PRIMARY * 0.75 + HOTC * 0.35) * ribL[..., None]
    wall_em += PRIMARY * (blur(ribL, 1.5) * 0.6)[..., None]
    if over_shift:
        # the ribs as lit lines: hot red with a white core
        ribl = rib * rib_lit * np.clip(prof, 0, 1) ** 1.5  # lit from the sides, quiet at top and bottom
        wall_em += (HOTC * 0.7 + WHITE * 0.12) * ribl[..., None]
    # above the horizon the walls let the sky through: emission only, fading towards the top
    L *= (1 - (rib * 0.22 * above)[..., None])
    L += wall_em
    # the light at the end of the tunnel (the real display's glowing disc), warm haze on the horizon
    # held low at rest (line + glow peak <= 0.12 relative luminance) so the strobe has contrast
    taper = np.clip(1 - np.abs(xr) / (nr - 6), 0, 1)
    g1 = np.exp(-((X / 120) ** 2 + ((Y - HOR + 6) / 46) ** 2))
    add(L, g1 * soft, srgb_to_lin([255, 236, 220]), 0.035)
    # a soft bright core at the vanishing point: the sky's light source, which gives the tube depth
    # (with the capped sky it stays at or under 0.18 relative luminance outside the limiter)
    core = np.exp(-((X / 60) ** 2 + ((Y - HOR + 12) / 24) ** 2)) * above * soft
    add(L, core, srgb_to_lin([255, 240, 232]), 0.025)
    hz = np.exp(-(hy / 9) ** 2) * taper ** 0.8 * soft
    add(L, hz, srgb_to_lin([255, 232, 214]), 0.05)
    add(L, aa(np.abs(hy) - 0.5) * taper ** 0.6 * soft, srgb_to_lin([255, 236, 224]), 0.045)

    # ---- the road on the tunnel floor (the baked road plate in the kit; this is its procedural
    # fallback): dark asphalt with a faint aggregate grain bound to the road plane, a Fresnel lift
    # toward the horizon and the horizon glow reflected down the centre. It dissolves into the
    # tunnel's dark floor well inside the disc, so no corner of it shows past the rings.
    def road_half(yy): s_ = np.clip((yy - HOR) / (FB - HOR), 0, 1); return TH + (BH - TH) * s_
    rd = np.maximum(np.abs(X) - road_half(Y), np.maximum(HOR - Y, Y - FB))
    rcov0 = aa(rd) * aa(rn - nr + 3)          # the road plane (the paint lies on it)
    rfade = sstep(nr - 24, nr - 84, rn)       # soft dissolve into the floor, never a hard corner
    rcov = rcov0 * rfade
    sv = np.clip((Y - HOR) / (FB - HOR), 0, 1)
    ru = X / road_half(Y)                     # across the road, -1..1
    rz = 1.0 / np.maximum(Y - HOR, 0.75)      # depth (1/z): road texture moves with the plane
    gu = ((np.clip(ru, -1.5, 1.5) * 0.5 + 0.5) * 160).astype(np.int32) % 128
    gv = (rz * 2400 + s["scroll"] * 0.8).astype(np.int32) % 128
    grain = GRAIN[gv, gu] * sstep(0.18, 0.50, sv)  # near only: far grain would alias
    fres = (1 - sv) ** 3
    asphalt = (0.0035 + 0.013 * fres) * (1 + 0.25 * grain) * (1 - 0.45 * wet) * (1 - 0.7 * sstep(0.45, 0.95, sv))
    road = ASPH[None, None, :] * asphalt[..., None]
    glare = np.exp(-(X / (10 + 46 * sv)) ** 2) * (1 - sv) ** (1.6 - 0.7 * wet) * (0.040 + 0.05 * wet)
    road = road + srgb_to_lin([255, 236, 220]) * glare[..., None]
    over(L, rcov, road)
    # wet: darker asphalt, the sky mirrored only as long vertical streaks (Fresnel, n 1.333)
    if wet:
        below = np.clip(hy, 0, None)
        inc = math.pi / 2 - np.arctan(below / 312.0)
        ci = np.cos(inc); stt = np.sin(inc) / 1.333; ct = np.sqrt(np.maximum(1 - stt * stt, 0))
        R = (((ci - 1.333 * ct) / (ci + 1.333 * ct)) ** 2 + ((ct - 1.333 * ci) / (ct + 1.333 * ci)) ** 2) / 2
        mv = np.clip((HOR - below + 282).astype(np.int32), 0, 223)
        mir = sky_lin[mv, u] * 0.6
        mir = box(box(box(mir, 7, 0), 7, 0), 1, 1)  # vertical smear, as on wet asphalt
        streaky = 0.15 + 0.85 * COLN[((np.clip(ru, -1.5, 1.5) * 0.5 + 0.5) * 300).astype(np.int32) % 512]
        far = sstep(0.55, 0.12, sv)
        L += mir * (R * rcov * (1 - above) * far * 0.6 * streaky)[..., None]
        # the horizon light smeared far down the wet road, fading with the Fresnel term
        smear = np.exp(-(X / (12 + 36 * sv)) ** 2) * R * sstep(0.9, 0.0, sv) * rcov
        add(L, smear, srgb_to_lin([255, 232, 214]), 0.09)
    # edge lines: white, bright at the horizon and fading to the driver. Braking turns them into red
    # shoulder strips lit from the driver's end, so braking never shares a shape or a place with the
    # limiter glow, which climbs from the horizon as a fill
    bk = min(1.0, s["brake"] * 1.6)
    edge_far = np.zeros((H, W), np.float32); edge_near = np.zeros((H, W), np.float32)
    for sx in (-1, 1):
        p0 = np.array([sx * TH, HOR]); p1 = np.array([sx * BH, FB])
        dd = p1 - p0; t = np.clip(((X - p0[0]) * dd[0] + (Y - p0[1]) * dd[1]) / (dd @ dd), 0, 1)
        dist = np.hypot(X - (p0[0] + dd[0] * t), Y - (p0[1] + dd[1] * t))
        m_ = aa(dist - (0.6 + 0.9 * t)) * inside * rfade
        edge_far = np.maximum(edge_far, m_ * (1 - t) ** 1.2)
        edge_near = np.maximum(edge_near, m_ * (0.30 + 0.70 * t))
    add(L, edge_far, srgb_to_lin([230, 236, 244]), 0.23 * (1 - bk))
    if bk > 0:
        add(L, edge_near, HOTC, 0.85 * bk); add(L, blur(edge_near, 2.5), PRIMARY, 0.9 * bk)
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
    # masked within 24 px of the rpm block
    rhw = text_width(rp, RPS, "Regular") / 2 + 24
    rbox = np.maximum(np.abs(X) - rhw, np.abs(Y - (RPY + 12)) - (RPS * 0.36 + 24 + 12))
    lanes *= sstep(-6, 6, rbox)
    # the car's logo painted on the road plane through the road's homography: keystoned, foreshortened
    # by true perspective (v linear in 1/z), converging with the lane lines, the wear bound to the
    # plane's UV; long enough (40 px deep) that the foreshortening reads
    LY0, LY1, LAT = 92.0, 126.0, 0.40
    lv = (rz - 1 / (LY0 - HOR)) / (1 / (LY1 - HOR) - 1 / (LY0 - HOR))
    lu = (ru / LAT + 1) * 0.5
    th_, tw_ = LOGO_TEX.shape
    fu = np.clip(lu * tw_ - 0.5, 0, tw_ - 1.001); fv = np.clip(lv * th_ - 0.5, 0, th_ - 1.001)
    iu = fu.astype(np.int32); iv = fv.astype(np.int32); au = fu - iu; av = fv - iv
    lm = (LOGO_TEX[iv, iu] * (1 - au) * (1 - av) + LOGO_TEX[iv, iu + 1] * au * (1 - av)
          + LOGO_TEX[iv + 1, iu] * (1 - au) * av + LOGO_TEX[iv + 1, iu + 1] * au * av)
    lm = lm * (lu >= 0) * (lu <= 1) * (lv >= 0) * (lv <= 1) * rcov0 * (0.45 + 0.55 * rfade)
    lanes *= 1 - np.clip(blur(lm, 4) * 4, 0, 1)
    # TJX: the road starts to glow towards the limiter, from the horizon towards the driver
    gl = min(max((fill - 0.80) / (SHIFT - 0.80), 0), 1)
    add(L, lanes * rcov, srgb_to_lin([200, 206, 214]), 0.55 * (1 - gl))
    # paint at the static cap (<= 0.20 relative luminance) on the dark asphalt; glossier when wet
    add(L, lm, srgb_to_lin([200, 205, 214]), (0.25 + 0.04 * wet) * (1 - gl))
    if gl > 0:
        # light, not paint: the asphalt stays dark and the surface emits through the same halftone
        # screen as the crescents, laid in the road plane (foreshortened, dot size growing with the
        # glow). A hot core at the horizon (about 0.35) decays to about 0.08 under the readout; the
        # glow front runs from the horizon toward the driver as the rpm nears the limiter. It holds
        # steady: only the horizon line strobes.
        reach = HOR + (FB - HOR) * gl
        front = sstep(reach + 4, reach - 44, Y)
        lvl = (0.075 + 0.245 * np.exp(-sv / 0.15)) * front * (0.55 + 0.45 * (1.0 if over_shift else gl))
        cov_r = np.clip(lvl / 0.30, 0, 1) ** 0.8
        NR_, KR_ = 36.0, 2400.0
        row_ = np.floor(KR_ * rz); off_ = (row_ % 2) * 0.5
        col_ = np.floor((np.clip(ru, -1.2, 1.2) * 0.5 + 0.5) * NR_ + off_)
        yc_ = HOR + KR_ / (row_ + 0.5)
        xc_ = ((col_ + 0.5 - off_) / NR_ * 2 - 1) * road_half(yc_)
        cell = np.minimum(2 * road_half(yc_) / NR_, (yc_ - HOR) ** 2 / KR_)
        dts = aa(np.hypot(X - xc_, Y - yc_) - 0.5 * cell * np.sqrt(cov_r) * 1.25)
        scr = dts * sstep(2.5, 4.5, cell) + cov_r * sstep(4.5, 2.5, cell)
        cmix = sstep(0.0, 0.40, sv)[..., None]
        gcol = srgb_to_lin([255, 178, 178]) * (1 - cmix) + PRIMARY * cmix
        gcol = gcol / np.maximum(gcol @ LUMW, 1e-4)[..., None]  # unit luminance: lvl is the luminance
        road_em = gcol * (lvl * (0.22 + 0.78 * scr) * rcov)[..., None]
        L += road_em
        # the lane dashes and edge lines as luminous seams with a tight bloom
        seam = (np.clip(lanes / 0.55, 0, 1) * rcov + np.clip(edge_far * 1.6, 0, 1)) * front
        add(L, seam, srgb_to_lin([255, 214, 220]), 0.55 * gl); add(L, blur(seam, 2.0), HOTC, 0.35 * gl)
        add(L, rcov * np.exp(-((Y - HOR) / 10) ** 2), srgb_to_lin([255, 214, 220]), 0.10 * gl)
        # the light belongs to the scene: a soft spill onto the near rings beside the road
        L += blur(road_em, 14) * (0.18 * sstep(nr - 8, nr - 70, rn))[..., None]  # no hard red rim
        # the logo as paint the glow lights: brighter than the surface, never a dark cut-out
        add(L, lm, srgb_to_lin([255, 222, 224]), 0.42 * gl)

    # ---- the horizon: haze, and on the limiter the strobe line (lit frame)
    if over_shift:
        # a 2-3 px tapered line from the rest floor to 1.0: 3 px at the centre, 1 px at the ends
        hw = 0.5 + 1.0 * taper ** 0.5
        line = aa(np.abs(hy) - hw) * taper ** 0.5 * inside
        add(L, line, WHITE, 1.0)
        add(L, blur(line, 3), srgb_to_lin([255, 210, 218]), 0.22)
    elif s["brake"]:
        add(L, aa(np.abs(hy) - 0.8) * taper * inside, HOTC, 1.0 * s["brake"])

    # ---- rain on the tunnel glass: streaks from the physical rain source, clear lens beads
    if wet:
        # keep-outs: the speed and rpm blocks (digits and units), feathered over 12 px; the rain lives
        # inside the tunnel window and thins out toward its edge
        clear = np.maximum(soft_box(tm + tm_u, 6, 12), soft_box(tr + tr_u, 6, 12))
        win = sstep(nr - 14, nr - 64, rn)
        v = s["mph"] / 2.23694
        src = np.array([0.0, HOR - min(312 * 6.5 / max(v, 0.5), 1200)])
        rng = np.random.default_rng(11)
        streak = np.zeros((H, W), np.float32)
        for i in range(130):
            ang = rng.uniform(0, 2 * math.pi); sph = rng.uniform(0.1, 1.0)
            dvv = np.array([math.cos(ang), math.sin(ang)])
            dist0 = 40 + sph ** 2 * 300
            hd = src + dvv * dist0; ln = 8 + 55 * sph ** 2; tl = hd - dvv * ln
            if np.hypot(*(hd - nc)) > nr - 16 or np.hypot(*(tl - nc)) > nr - 16: continue
            dd = hd - tl
            x0, x1 = int(min(hd[0], tl[0]) - X0 - 5), int(max(hd[0], tl[0]) - X0 + 6)
            y0, y1 = int(min(hd[1], tl[1]) - Y0 - 5), int(max(hd[1], tl[1]) - Y0 + 6)
            sl = (slice(max(y0, 0), min(y1, H)), slice(max(x0, 0), min(x1, W)))
            t = np.clip(((X[sl] - tl[0]) * dd[0] + (Y[sl] - tl[1]) * dd[1]) / (dd @ dd), 0, 1)
            dist = np.hypot(X[sl] - (tl[0] + dd[0] * t), Y[sl] - (tl[1] + dd[1] * t))
            # a drop with its tail: thin and faint at the tail, full at the head; near streaks (sph
            # large) are longer, wider and softer, far ones short, fine and dim
            wd = (0.35 + 0.75 * sph) * (0.35 + 0.65 * t)
            sft = 0.8 + 1.4 * sph
            m_ = np.clip((wd - dist) / sft + 0.5, 0, 1)
            a_ = t ** 1.3 * (1 - 0.4 * sstep(0.92, 1.0, t)) * (0.18 + 0.42 * sph)
            streak[sl] = np.maximum(streak[sl], m_ * a_)
        add(L, streak * (1 - clear) * win, srgb_to_lin([220, 230, 242]), 0.75)
        # beads below the horizon only and never over the readouts (HANDOVER row 14): each one a clear
        # lens that shows the scene ahead, inverted and minified around the vanishing point, with a thin
        # dark rim where it bends the light away, a catch-light toward the key light (the sky) and a faint
        # caustic opposite it; no grey body, no white underside
        Lb = L.copy()
        placed = []
        for i in range(260):
            if len(placed) >= 16: break
            an = rng.uniform(0, 2 * math.pi); rr0 = nr * math.sqrt(rng.uniform(0.02, 0.80))
            bx, by = nc[0] + rr0 * math.cos(an), nc[1] + rr0 * math.sin(an)
            rad = rng.uniform(3.0, 6.5)
            if by < HOR + 6 + rad: continue
            ix, iy = int(bx - X0), int(by - Y0)
            if not (0 <= ix < W and 0 <= iy < H): continue
            if clear[iy, ix] > 0.01 or win[iy, ix] < 0.6: continue
            if any(math.hypot(bx - px_, by - py_) < rad + pr_ + 6 for px_, py_, pr_ in placed): continue
            placed.append((bx, by, rad))
            x0, x1 = max(ix - 10, 0), min(ix + 11, W); y0, y1 = max(iy - 10, 0), min(iy + 11, H)
            sl = (slice(y0, y1), slice(x0, x1))
            dx_ = X[sl] - bx; dy_ = Y[sl] - by
            dd_ = np.hypot(dx_, dy_)
            ib = aa(dd_ - rad)
            # mostly clear: what lies behind the drop, magnified 1.35x (a plano-convex lens on the
            # glass), mixed with the scene ahead inverted and minified around the vanishing point
            mx = np.clip((bx + dx_ / 1.35 - X0).astype(np.int32), 0, W - 1)
            my = np.clip((by + dy_ / 1.35 - Y0).astype(np.int32), 0, H - 1)
            kx = 0.0 - dx_ * 5.0; ky = HOR - 4 - dy_ * 5.0
            sx_ = np.clip((kx - X0).astype(np.int32), 0, W - 1); sy_ = np.clip((ky - Y0).astype(np.int32), 0, H - 1)
            lens = Lb[my, mx] * 0.85 + Lb[sy_, sx_] * 0.22
            L[sl] = L[sl] * (1 - ib[..., None]) + lens * ib[..., None]
            # a thin dark rim, strongest on the upper edge where the light bends away
            rimd = aa(np.abs(dd_ - (rad - 0.5)) - 0.5) * (0.4 + 0.6 * sstep(rad * 0.3, -rad * 0.6, dy_))
            L[sl] *= (1 - 0.25 * rimd)[..., None]
            # the caustic opposite the key light (the sky above): the horizon glow focused into a soft
            # warm meniscus inside the lower edge, and a small catch-light toward the light
            cau = np.exp(-((dd_ - (rad - 1.3)) / 0.8) ** 2) * sstep(-rad * 0.1, rad * 0.7, dy_) * ib
            L[sl] += srgb_to_lin([255, 226, 206]) * (cau * 0.30)[..., None]
            L[sl] += WHITE * (aa(np.hypot(dx_ + rad * 0.34, dy_ + rad * 0.38) - max(0.55, rad * 0.14)) * 0.6)[..., None]

    # ---- crescents: true lunes (two circular arcs meeting at pointed tips), rendered as a lit satin
    # volume behind a perforated mask (the baked plate in the kit; this is its procedural fallback):
    # a dark bevel at the outer edge, a solid core in the outer third, an amplitude-modulated halftone
    # (6 px integer screen) whose dots shrink and dissolve into black toward the tunnel, and a thin
    # light-pipe on the inner edge. Brightest at mid-height, falling toward both tips. Matte-dim at
    # rest (core about 0.10, area median about 0.05); the body, the light-pipe and the glow climb
    # smoothly with rpm over the top of the range (no flashing), so the light hierarchy belongs to
    # the data.
    rr = np.hypot(X - TUN[0], Y - TUN[1])
    ax = np.abs(X - TUN[0])  # both sides mirrored; the inner circle's centre sits toward the axis
    d2 = np.hypot(ax + LUNE_D, Y - TUN[1])
    cm = aa(rr - CR) * aa(LUNE_R - d2)
    d_out = np.maximum(CR - rr, 0); d_in = np.maximum(d2 - LUNE_R, 0)
    across_c = d_out / np.maximum(d_out + d_in, 1e-3)  # 0 outer edge .. 1 inner edge
    ang = np.arctan2(Y - TUN[1], ax)  # 0 at 3/9 o'clock
    tpos = np.clip(0.5 + ang / (2 * CH), 0, 1)
    along = 0.22 + 0.78 * np.sin(np.pi * tpos) ** 0.9
    ramp = sstep(0.80, 0.97, fill)
    tone = 1 - 0.97 * sstep(0.26, 1.0, across_c) ** 0.85
    bevel = 0.40 + 0.60 * sstep(0.0, 9.0, d_out)
    cov_c = np.clip(tone * along, 0, 1)
    dots_c = halftone(4, np.sqrt(16 * np.clip(0.18 + 0.82 * cov_c, 0, 1) / np.pi) * 1.18, 4)
    peak_c = 0.88 + 0.12 * ramp  # x PRIMARY (Y 0.169): the linear red drive stays under 0.47 at rest
    body = dots_c * (0.55 + 0.45 * tone) * along * bevel * peak_c * cm
    crescent = PRIMARY[None, None, :] * body[..., None]
    pipe = np.exp(-(d_in / 1.1) ** 2) * along * cm
    orim = np.exp(-(d_out / 1.6) ** 2) * along * cm
    crescent += PRIMARY[None, None, :] * (orim * 0.55)[..., None]
    crescent += HOTC[None, None, :] * (pipe * (0.30 + 0.70 * ramp))[..., None]
    # the glow follows the source (red) and the rpm: nearly none at rest, so no static part blooms
    glow = blur(crescent, 9) * (0.12 + 0.20 * ramp) * (sstep(-321.0, -308.0, Y) * sstep(240.0, 228.0, Y))[..., None]
    L = L * (1 - cm[..., None] * 0.92) + crescent + glow

    # ---- side scales: polished hairline rims, fine ticks, numerals on black, live fill
    A0, A1 = math.radians(150), math.radians(216)
    BOUT, BIN = 392.0, 312.0
    sp = (0.08, 0.92)
    # full scale from the car's own peak (a running maximum per car ordinal kept in the car profile,
    # rounded up to a clean tick step; real telemetry only): the 2021 911 GT3 peaks near 346 lb-ft and
    # 502 hp, so 400 and 600, and the fills carry visible information for this car
    for nm, val, full, unit, side in (("torque", s["torque"], 400.0, "lb-ft", -1), ("power", s["power"], 600.0, "hp", 1)):
        def ang_of(t): a_ = A0 + (A1 - A0) * t; return a_ if side < 0 else math.pi - a_
        aa_ = np.arctan2(Y - TUN[1], X - TUN[0])
        if side > 0: aa_ = math.pi - aa_
        aa_ = np.mod(aa_, 2 * math.pi)
        tt = (aa_ - A0) / (A1 - A0)
        inarc = sstep(-0.02, 0.06, tt) * sstep(1.02, 0.94, tt)
        # the lit lilac-grey sleeve next to the crescent (the real display's lit band): 0.30 at the
        # top fading to 0.04 at the foot, falling off before the numerals; static, about 0.17 at most;
        # both ends feathered along the arc (no capsule cap in the near-black)
        sleeve = aa(CR + 3 - rr) * aa(rr - BOUT) * sstep(-0.05, 0.25, tt) * sstep(1.06, 0.78, tt) * (1 - cm)
        radial = np.exp(-np.clip(rr - (CR + 3), 0, None) / 13.0)
        add(L, sleeve * radial * (0.04 + 0.255 * np.clip(tt, 0, 1)), srgb_to_lin([150, 140, 175]), 1.0)
        rimline = aa(np.abs(rr - BOUT) - 0.9) * inarc * np.sin(np.pi * np.clip(tt, 0, 1)) ** 0.5
        add(L, rimline, srgb_to_lin([205, 212, 222]), 0.28)
        for i in range(21):
            t = sp[0] + (sp[1] - sp[0]) * i / 20; a_ = ang_of(t)
            major = i % 5 == 0
            # ticks start clear of the rim hairline, so the two never add above the 0.20 static cap
            p0 = TUN + np.array([math.cos(a_), math.sin(a_)]) * (BOUT - (3.5 if major else 2.75))
            p1 = TUN + np.array([math.cos(a_), math.sin(a_)]) * (BOUT - (21 if major else 11))
            dd = p1 - p0; tq = np.clip(((X - p0[0]) * dd[0] + (Y - p0[1]) * dd[1]) / (dd @ dd), 0, 1)
            dist = np.hypot(X - (p0[0] + dd[0] * tq), Y - (p0[1] + dd[1] * tq))
            add(L, aa(dist - (1.5 if major else 0.75)), srgb_to_lin([200, 206, 216]), 0.28 if major else 0.18)
            if major:
                q_ = TUN + np.array([math.cos(a_), math.sin(a_)]) * 346
                add(L, text_mask(str(int(full * i / 20)), 25, "Regular", 0.10, "mm", (q_[0], q_[1])), srgb_to_lin([200, 206, 216]), 0.29)
        vt = sp[0] + (sp[1] - sp[0]) * min(val / full, 1)
        fillm = aa(np.abs(rr - (BOUT + 5)) - 2.4) * sstep(sp[0] - 0.005, sp[0] + 0.005, tt) * sstep(vt + 0.004, vt - 0.004, tt)
        if val > 0:
            # live fill (5 px, 0.45 relative luminance) and a white pointer bar across the tick band at
            # the value, so the scale reads beside the red crescent
            add(L, fillm, WHITE, 0.45); add(L, blur(fillm, 4), WHITE, 0.10)
            pa = ang_of(vt)
            q0 = TUN + np.array([math.cos(pa), math.sin(pa)]) * (BOUT - 24)
            q1 = TUN + np.array([math.cos(pa), math.sin(pa)]) * (BOUT + 9)
            dq = q1 - q0; tq = np.clip(((X - q0[0]) * dq[0] + (Y - q0[1]) * dq[1]) / (dq @ dq), 0, 1)
            pm = aa(np.hypot(X - (q0[0] + dq[0] * tq), Y - (q0[1] + dq[1] * tq)) - 1.6)
            add(L, pm, WHITE, 0.95); add(L, blur(pm, 3), PRIMARY, 0.5)
        vx = side * 400
        add(L, text_mask(str(int(val)), 40, "Light", 0.10, "ms", (vx, 177)), INK, 0.92)
        add(L, text_mask(unit, 17, "Medium", 0, "mm", (vx, 196)), srgb_to_lin([160, 166, 176]), 0.45)

    # ---- G-Force: the real display's dark reticle: a near-black smoked disc (under 0.01) with thin
    # red ring and crosshair lines; the ball and its trail are the only bright parts (rank 4)
    gx, gy, wr = -500.0, -52.0, 76.0
    gd = np.hypot(X - gx, Y - gy)
    disc_m = aa(gd - wr)
    L *= (1 - disc_m * 0.9)[..., None]
    dish = np.clip(gd / wr, 0, 1) ** 2.2
    lensc = srgb_to_lin([22, 4, 8]) * (0.35 + 0.65 * dish)[..., None] + PRIMARY * (0.55 * dish * (0.45 + 0.55 * halftone(4, 0.6 + 1.0 * dish)))[..., None]
    L += lensc * disc_m[..., None]
    for rr_, k_ in ((wr * 0.33, 0.30), (wr * 0.66, 0.38), (wr - 2.5, 0.60)):
        add(L, aa(np.abs(gd - rr_) - 0.6), PRIMARY, k_)
    cross = (aa(np.abs(Y - gy) - 0.5) * aa(np.abs(X - gx) - (wr - 10))) + (aa(np.abs(X - gx) - 0.5) * aa(np.abs(Y - gy) - (wr - 10)))
    add(L, np.clip(cross, 0, 1), srgb_to_lin([180, 60, 76]), 0.28)
    # the dot: white-hot core with a red halo, 1.5x larger, with a short fading trail
    dx, dy = gx - s["glat"] / 1.5 * (wr - 8), gy + s["glon"] / 1.5 * (wr - 8)
    if math.hypot(dx - gx, dy - gy) > 4:
        for f_, r_, k_ in ((0.80, 7.5, 0.30), (0.62, 5.5, 0.17), (0.45, 4.0, 0.08)):
            tx, ty = gx + (dx - gx) * f_, gy + (dy - gy) * f_
            add(L, aa(np.hypot(X - tx, Y - ty) - r_), HOTC, k_)
    dot = aa(np.hypot(X - dx, Y - dy) - 10.5)
    add(L, blur(dot, 5), PRIMARY, 1.2)
    add(L, dot, HOTC, 0.5); add(L, aa(np.hypot(X - dx, Y - dy) - 7.0), WHITE, 0.85)
    add(L, text_mask("G-Force", 21, "Regular", 0, "mm", (gx, gy - wr - 30)), srgb_to_lin([200, 206, 216]), 0.28)

    # ---- Engine data: hairline dial, fine ticks, numerals, hot red boost arc
    bx, by = 500.0, -52.0
    bd = np.hypot(X - bx, Y - by)
    L *= (1 - aa(bd - wr) * 0.9)[..., None]
    face = aa(bd - wr) * (0.004 + 0.014 * np.clip(bd / wr, 0, 1) ** 3)
    add(L, face, srgb_to_lin([200, 196, 220]), 1.0)
    add(L, aa(np.abs(bd - wr) - 0.8), srgb_to_lin([180, 186, 196]), 0.3)
    ba = np.mod(np.arctan2(Y - by, X - bx) - math.radians(135), 2 * math.pi) / math.radians(270)
    # boost scale -15..30 psi over 270 degrees: a tick every 3 psi, numerals at -15, 0, 15 and 30
    for i in range(16):
        a_ = math.radians(135) + math.radians(270) * i / 15; major = i % 5 == 0
        p0 = np.array([bx, by]) + np.array([math.cos(a_), math.sin(a_)]) * (wr - 6)
        p1 = np.array([bx, by]) + np.array([math.cos(a_), math.sin(a_)]) * (wr - (17 if major else 11))
        dd = p1 - p0; tq = np.clip(((X - p0[0]) * dd[0] + (Y - p0[1]) * dd[1]) / (dd @ dd), 0, 1)
        dist = np.hypot(X - (p0[0] + dd[0] * tq), Y - (p0[1] + dd[1] * tq))
        add(L, aa(dist - (0.9 if major else 0.5)), WHITE, 0.18 if major else 0.12)
        if major:
            q_ = np.array([bx, by]) + np.array([math.cos(a_), math.sin(a_)]) * (wr - 29)
            add(L, text_mask(str(-15 + 3 * i), 14, "Medium", 0.10, "mm", (q_[0], q_[1])), srgb_to_lin([200, 206, 216]), 0.29)
    bt = (min(max(s["boost"], -15.0), 30.0) + 15.0) / 45.0; zt = 1 / 3
    lo_, hi_ = min(bt, zt), max(bt, zt)
    if hi_ - lo_ > 0.004:
        arcm = aa(np.abs(bd - (wr - 3)) - 2.5) * sstep(lo_ - 0.003, lo_ + 0.003, ba) * sstep(hi_ + 0.003, hi_ - 0.003, ba)
        add(L, arcm, PRIMARY, 1.1); add(L, blur(arcm, 3), PRIMARY, 0.4)
        add(L, aa(np.abs(bd - (wr - 3)) - 0.5) * (arcm > 0.5), HOTC, 0.8)
    # the needle: 2 px white from a short, wider counterweight base outside the digits to the scale
    na = math.radians(135) + math.radians(270) * bt
    nd_ = np.array([math.cos(na), math.sin(na)])
    for r0_, r1_, w_, k_ in ((50, wr - 4, 1.0, 0.95), (42, 54, 2.2, 0.70)):
        p0 = np.array([bx, by]) + nd_ * r0_; p1 = np.array([bx, by]) + nd_ * r1_
        dd = p1 - p0; tq = np.clip(((X - p0[0]) * dd[0] + (Y - p0[1]) * dd[1]) / (dd @ dd), 0, 1)
        dist = np.hypot(X - (p0[0] + dd[0] * tq), Y - (p0[1] + dd[1] * tq))
        add(L, aa(dist - w_), WHITE, k_)
    add(L, text_mask(f"{s['boost']:.1f}", 38, "Light", 0.10, "mm", (bx, by - 4)), INK, 0.92)
    add(L, text_mask("psi", 16, "Medium", 0, "mm", (bx, by + 26)), srgb_to_lin([160, 166, 176]), 0.45)
    add(L, text_mask("Engine data", 21, "Regular", 0, "mm", (bx, by - wr - 30)), srgb_to_lin([200, 206, 216]), 0.28)

    # ---- speed (rank 2): Regular, slanted, large; a broken 2 px line with fading ends beside the
    # digits, the unit centred under the speed
    # a wide, gentle pool behind the speed digits: it melts into the tube's own falloff, so the sky
    # never ends in a horizontal edge under the digits
    L *= (1 - np.clip(blur(tm, 26) * 2.4, 0, 0.72))[..., None]
    # the unit stays at the static cap (0.19), so it gets a soft black falloff under it instead of
    # more light: the sky behind it drops to near black (no slab, no edge)
    L *= (1 - np.clip(blur(tm_u, 9) * 6, 0, 0.97))[..., None]
    add(L, tm, INK, 1.0)
    add(L, tm_u, srgb_to_lin([200, 206, 216]), 0.26)
    gap = text_width(sp_, SPS, "Regular") / 2 + 22
    ln_ = aa(np.abs(Y + 150) - 1.0) * sstep(gap, gap + 22, np.abs(X)) * sstep(gap + 125, gap + 55, np.abs(X)) * soft
    add(L, ln_, srgb_to_lin([200, 206, 216]), 0.22)
    # ---- rpm on the road: larger, still below the speed
    if gl > 0:
        # on the glowing road the readout sits in a darker pool, so 8700 holds 7:1 or better;
        # an elliptical falloff, no box edge
        rpool = np.exp(-((X / (rhw + 26)) ** 2 + ((Y - (RPY + 8)) / 46) ** 2) ** 1.5)
        L *= (1 - 0.5 * gl * rpool)[..., None]
    L *= (1 - np.clip(blur(tr, 10) * 2.0, 0, 0.7))[..., None]
    add(L, tr, INK, 0.85)
    # the unit: grey at rest, the digits' white on the glowing road (it changes there, so no cap)
    add(L, tr_u, srgb_to_lin([170, 176, 186]) * (1 - gl) + INK * gl, 0.40 + 0.45 * gl)
    # ---- gear (rank 1): bottom right, the real selector's place, pulled inward, its baseline on
    # the torque and power readouts; set in the same slanted numerals as the speed and rpm (one type
    # system); M a matched small cap, tracked close, on the gear's baseline
    GX, GB = 604.0, 177.0
    gw = text_width(s["gear"], 160, "Regular")
    add(L, text_mask(s["gear"], 160, "Regular", 0.10, "ms", (GX, GB)), INK, 1.0)
    add(L, text_mask("M", 36, "Medium", 0.10, "rs", (GX - gw / 2 - 6, GB)), srgb_to_lin([160, 166, 176]), 0.45)
    if SHIFT - 0.08 <= fill < SHIFT:
        # the shift window just before the limiter: the strip lights steady and dim (no flashing), a
        # rank 1 cue next to the rank 1 glyph before the cut
        strip = aa(np.maximum(np.abs(X - GX) - (gw / 2 + 4), np.abs(Y - (GB + 14)) - 1.5))
        add(L, strip, PRIMARY, 0.9); add(L, blur(strip, 3), PRIMARY, 0.15)
    if over_shift:
        # a 3 px strip under the gear strobes in phase with the horizon line (lit frame)
        strip = aa(np.maximum(np.abs(X - GX) - (gw / 2 + 4), np.abs(Y - (GB + 14)) - 1.5))
        add(L, strip, WHITE, 0.55); add(L, strip, HOTC, 0.6); add(L, blur(strip, 3), PRIMARY, 0.3)

    # soft shoulder on highlights, then sRGB
    Lc = np.where(L > 0.8, 0.8 + (1 - np.exp(-(L - 0.8) * 2.5)) * 0.2, L)
    # +-0.5 LSB high-passed noise dither before 8 bits, so the glow tails do not show contour rings
    # on the C1's near-black; pixels that are off get none and stay #000000
    s8 = lin_to_srgb(Lc) * 255
    lit_px = (s8.max(-1) >= 1.0)[..., None]
    img = np.clip(s8 + 0.5 + DITHER[..., None] * lit_px, 0, 255).astype(np.uint8)
    crop = Image.fromarray(img, "RGB")
    crop.save(os.path.join(OUT, f"proto_v6_{name}_crop.png"))
    full = Image.new("RGB", (3840, 2160), (0, 0, 0))
    full.paste(crop, (1920 + X0, 1835 + Y0))
    full.save(os.path.join(OUT, f"proto_v6_{name}.png"))

if __name__ == "__main__":
    which = sys.argv[2:] or list(STATES)
    for n in which:
        render(n, STATES[n]); print("rendered", n)
