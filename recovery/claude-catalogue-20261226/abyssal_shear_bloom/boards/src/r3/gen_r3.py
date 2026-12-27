# AbyssalShearBloom board r3 generator (scratch board tool, not in the repo). Water, glass, lamp, ports, print.
# usage: python gen_r3.py [state ...]
import json, math, os, sys
import numpy as np
from PIL import Image, ImageDraw, ImageFont
from scipy.ndimage import map_coordinates
import water as w
from water import xs, ys, d, qq, blur, aa, W, H, X0, Y0

OUT = r"D:\FH6\dashes\abyssal_shear_bloom\boards\r3"
FONT = os.path.expandvars(r"%USERPROFILE%/Documents/FOV and Dash digtal clusters/assets/fonts/exo-2/Exo2[wght].ttf")
AX, AY = 1920, 1835
FRONT = 12.0                                              # no. 247
COL_MID = np.array([0.00, 0.595, 1.00], np.float32)       # with the deep scatter green comes out at 0.53 to 0.56 of blue, as on the photo
COL_DEEP = np.array([0.00, 0.10, 0.60], np.float32)       # far scatter
LAMP = (634.0, 0.0, 12.0, 15.0)
PORTS = {'FL': (45, -1), 'FR': (135, -1), 'RL': (45, 1), 'RR': (135, 1)}


def port(wheel):
    """seat of the port on the inner glass, its reading px, its inward normal"""
    f, side = PORTS[wheel]
    x, y = w.ell(math.radians(f))
    i = int(np.argmin(np.hypot(w.PX - x, w.PY - y)))
    return w.PX[i], (w.PY[i] if side < 0 else -w.PY[i]), w.PQ[i], w.NX[i], (w.NY[i] if side < 0 else -w.NY[i])


def water_light(st):
    rpm, thr = st['rpm'], st['thr']
    lim, shift = st.get('limiter', False), rpm >= w.SHIFT
    stage = 0.0 if rpm < w.P1 else min((rpm - w.P1) / (w.SHIFT - w.P1), 1.0)
    U = 0.35 + 0.65 * thr
    # the limiter cuts the drive: the walls give their light to the eddies (RL11)
    gain = st.get('gain', LIM_GAIN if lim else 1.0 + 0.6 * stage + (0.5 if shift else 0.0))
    amp = U * gain * 1.05
    q = w.q_of(rpm)
    fl = w.Flow()
    on = w.wall_flow(fl, q, FRONT if q < w.LIP_Q else 0.0, lim)
    lit = lambda e: w.peak_for(e / (amp * FREE_RHO))
    if lim:                                               # the arms meet at the pole and throw an eddy pair inward;
        w.pair(fl, 626, 0, -1, 0, 626 - EDDY_X, EDDY_Y, EDDY_R, lit(LIM_EDDY), lit(LIM_SHEET), 13, 5.0)
    for wheel, (amt, run) in st.get('slip', {}).items():
        # thrown along the glass into the free pocket beside the gear, clear of three digits, MPH and a gear 10
        x, y, _, nx_, ny_ = port(wheel)
        gx_, gy_ = (POCKET_L if wheel[1] == 'L' else POCKET_R), math.copysign(POCKET_Y, y)
        far = math.hypot(gx_ - x, gy_ - y)
        ax, ay = (gx_ - x) / far, (gy_ - y) / far
        x, y = x + nx_ * 5, y + ny_ * 5
        short = lim and wheel[1] == 'R'                   # the limiter's pair outranks them: a stem, no whirls
        w.pair(fl, x, y, ax, ay, 34.0 if short else far * run, 24, 6.0 + 3.0 * amt, lit(PAIR * (0.6 + 0.4 * amt)),
               lit(0.85 * PAIR * (0.6 + 0.4 * amt)), 5.0, 2.6, whirl=not short)
    for (x, y, rc, light, sgn) in st.get('shed', []):
        fl.eddy(x, y, rc, sgn * w.peak_for(light / (amp * FREE_RHO)))
    near = np.clip((46 - d) / 26, 0, 1)
    free_rho = np.exp(0.22 * w.FREE)
    if lim or st.get('slip') or st.get('shed'):           # eddies wind the plankton into spiral threads
        th = w.wind(w.WOUND, fl.u, fl.v, st.get('age', 3.0))
        free_rho = free_rho * FREE_RHO * (0.16 + 0.92 * np.exp(1.05 * th - 0.55))
    # a sheet is one drawn-out layer: its light runs even along it, no loose beads
    even = 0.75 * np.clip(1.5 * fl.sheet / (fl.sheet.max() + 1e-6), 0, 1) if fl.sheet.max() > 0 else 0.0
    free_rho = free_rho * (1 - even) + FREE_RHO * even
    rho = w.PATCH * near + free_rho * (1 - near)
    hold = np.exp(-np.clip(q - qq, 0, None) / 34) * (qq <= q + 2) * near      # no patch hides the front
    rho = rho * (1 - hold) + np.maximum(rho, 1.0) * hold
    # torn threads: laid along the glass near it, carried round by the water elsewhere
    free, fine, spark = w.carry([(w.THREAD, 0.60), (w.DUST, 0.30), (w.SPARK, 0.15)], fl.u, fl.v)
    free = free / (free[w.in_cell].std() + 1e-6)
    E = w.law(fl.rate(), 0.12 * w.TEAR * near + 0.045 * free * (1 - near) * (1 - even)) * amp * rho * (d > -2)
    # the front: a thin shear layer, its tip the exact rpm
    bead = np.zeros((H, W), np.float32)
    if q < w.LIP_Q:
        xt = w.CH_X0 + q
        xm = xt - FRONT * (ys / w.CH_H) ** 2
        behind = np.where(xs < xm, 8.5, 1.8)              # sharp ahead, trailing off behind
        men = np.exp(-((xs - xm) / behind) ** 2) * w.in_ch * (1 - 0.28 * np.abs(ys) / w.CH_H)
        E = np.maximum(E, men * max(U * gain, 0.55) * 1.0)
        bead = np.exp(-(((xs - xt + 2) / 3.8) ** 2 + (ys / 12.0) ** 2)) * 1.2
    elif not lim:
        bead = np.exp(-(((qq - q + 13) / 10.0) ** 2 + ((d - 4) / 4.0) ** 2)) * np.clip((q - qq) / 9.0, 0, 1) * 1.0
    # grain: single cells, carried by the water; still at the glass, a short streak further in
    fine = np.exp(0.55 * fine * 1.6)
    tex = 0.22 + 0.34 * fine / fine[w.water].mean() + 1.25 * spark
    E = E * (tex * (1 - even) + 0.85 * even)
    E = E + bead * (d > -2) * (0.75 + 0.25 * np.clip(spark * 1.6, 0, 1.6))
    return np.clip(E * keep_out(st), 0, None), fl, amp


def keep_out(st):
    """no fluid light on the gear or the speed (family rule): soft boxes round the glyphs that are drawn"""
    k = np.ones((H, W), np.float32)
    for (x0, y0, x1, y1) in glyph_boxes(st):
        r = 18.0
        dx = np.maximum(np.abs(xs - (x0 + x1) / 2) - (x1 - x0) / 2 + r - 12, 0)
        dy = np.maximum(np.abs(ys - (y0 + y1) / 2) - (y1 - y0) / 2 + r - 12, 0)
        s = np.hypot(dx, dy) - r                          # < 0 inside
        k *= 1 / (1 + np.exp(-(s - 3) / 3.0))
    return k


def light_rgb(E):
    """scatter in the water, then a roll-off that keeps the hue"""
    edge = aa(d)
    mid = E * 0.72 + blur(E, 1.4) * 0.42 + blur(E, 6.0) * 0.20 * edge
    deep = (blur(E, 20.0) * 0.42 + blur(E, 52.0) * 0.30) * edge
    # outside the glass there is no water to scatter: a trace of veil, nothing like a neon halo
    mid = mid * edge + blur(E, 5.0) * 0.030 * (1 - edge)
    deep = deep + blur(E, 14.0) * 0.045 * (1 - edge)
    return mid[..., None] * COL_MID + deep[..., None] * COL_DEEP


def roll(rgb, cap):
    """soft shoulder up to `cap`, all channels by one factor, so the hue stays"""
    m = rgb.max(-1, keepdims=True) + 1e-6
    return rgb / np.sqrt(1 + (m / cap) ** 2)


def cap_of(st):
    """the reading stays at 0.50 or less until the build-up begins; then it may rise"""
    if st.get('limiter'):
        return 0.80
    k = min(max((st['rpm'] - w.P1) / (w.SHIFT - w.P1), 0), 1)
    return 0.50 + 0.47 * k


# ---- glass: a half-round bead, 13 wide and 8 high, air outside, water inside ----
# soft boxes on planes above the dash: (x0, x1, y0, y1, height, strength); the glass mirrors them with clear ends
BOXES = [(-600, -170, -1300, -480, 560, 8.0), (-40, 200, -1300, -480, 560, 3.6), (560, 1100, -900, -330, 420, 6.5),
         (-960, -300, 520, 900, 420, 2.6), (420, 900, 420, 1000, 420, 2.2)]
# the same boxes as light from behind for the outer edge: (x, y, strength)
BACK = [(-470, -900, 1.0), (840, -640, 0.9), (-760, 640, 0.42), (520, 820, 0.34)]


def fresnel(c, n):
    c = np.clip(c, 0, 1)
    g = np.sqrt(np.maximum(n * n - 1 + c * c, 0))
    a = ((g - c) / (g + c + 1e-9)) ** 2
    return 0.5 * a * (1 + ((c * (g + c) - 1) / (c * (g - c) + 1 + 1e-9)) ** 2)


def port_shape():
    """ground collar and slot of all four ports, in glass coordinates; e = distance outside the slot"""
    collar = np.zeros((H, W), np.float32)
    edge = np.zeros((H, W), np.float32)
    e = np.full((H, W), 99.0, np.float32)
    for wheel, (f, side) in PORTS.items():
        _, _, qp, _, _ = port(wheel)
        s = qq - qp
        mine = (ys < 0) == (side < 0)
        collar = np.maximum(collar, aa(21 - np.abs(s)) * mine)
        edge = np.maximum(edge, np.exp(-((np.abs(s) - 21) / 0.9) ** 2) * mine)
        one = np.hypot(np.maximum(np.abs(s) - 6, 0), np.maximum(-d - 4, 0)) - 4
        e = np.where(mine & (np.abs(s) < 40), one, e)
    gy, gx = np.gradient(np.clip(e, -6, 12))
    n = np.hypot(gx, gy) + 1e-6
    return collar, edge, e, gx / n, gy / n


COLLAR, CEDGE, SLOT_E, SGX, SGY = port_shape()
SLOT = aa(-SLOT_E)


def glass(E):
    band = np.clip(-d + 0.5, 0, 1) * np.clip(d + w.WALL + 0.5, 0, 1)
    ox, oy = -w.nx, -w.ny
    refl = np.zeros((H, W), np.float32)
    rim = np.zeros((H, W), np.float32)
    for off in (-0.375, -0.125, 0.125, 0.375):
        x = np.clip(-(d + off) - w.WALL / 2, -6.45, 6.45)
        sl = 8.0 * x / (6.5 ** 2 * np.sqrt(1 - (x / 6.5) ** 2))
        nz = 1 / np.sqrt(1 + sl * sl)
        px, py = ox * sl * nz, oy * sl * nz
        rx, ry, rz = 2 * nz * px, 2 * nz * py, 2 * nz * nz - 1
        F = np.where(x > 0, fresnel(nz, 1.5), fresnel(nz, 1.125))
        L = np.zeros((H, W), np.float32)
        up = np.maximum(rz, 0.02)
        for x0, x1, y0, y1, h, power in BOXES:            # where the mirrored ray meets the box's plane
            hx, hy = xs + rx / up * h, ys + ry / up * h
            soft = 26.0 / up                              # edges soften where the ray leaves at a flat angle
            L += power * (rz > 0.02) * smooth(hx, x0, x1, 90.0) * smooth(hy, y0, y1, soft)
        refl += F * L / 4
        # the photo of the filled glass: light from behind gathers in a strip that ends sharply at the outer edge
        # and fades inward; the middle of the wall stays dark
        rim += np.exp(-np.clip(6.0 - x, 0, None) / 1.15) / (1 + np.exp((x - 6.1) / 0.18)) / 4
    r = np.zeros((H, W), np.float32)
    for lx, ly, power in BACK:
        vx, vy = lx - xs, ly - ys
        n = np.hypot(vx, vy)
        r += power * np.clip((ox * vx + oy * vy) / n, 0, 1) ** 9 * np.clip(900.0 / n, 0, 1.5) ** 2
    rim *= 0.022 + 0.27 * r
    inner = np.exp(-((d + 1.2) / 0.9) ** 2) * (0.004 + 0.018 * r)
    clear = 1 - COLLAR
    tint = np.array([0.80, 0.93, 1.08], np.float32)
    out = (refl * clear + rim * (1 - 0.55 * COLLAR) + inner * clear)[..., None] * tint
    out += np.array([0.0024, 0.0033, 0.0054], np.float32)
    # ground collar: matt, so it takes light from everywhere, between two polished edges
    grit = 1 + 0.30 * w.DUST
    out += (COLLAR * (0.012 + 0.055 * r) * grit)[..., None] * tint
    out += (CEDGE * (0.020 + 0.10 * r))[..., None] * tint
    out = roll(out, 0.55)                                 # the brightest glint stays under 0.35
    # light out of the water: enters at the water side, dies across the wall, gathers at the outer edge and the lips
    src = blur(E, 4.0)
    ix = xs - 0.5 - X0 + w.nx * (np.clip(-d, 0, 14) + 6)
    iy = ys - 0.5 - Y0 + w.ny * (np.clip(-d, 0, 14) + 6)
    src = np.clip(map_coordinates(src, [iy, ix], order=1), 0, 2.2)
    t = np.clip(-d / w.WALL, 0, 1)
    turn = np.exp(-((qq - w.LIP_Q) / 20) ** 2)            # the lips
    ridge = np.exp(-((SLOT_E - 0.9) / 0.9) ** 2)          # the slot's polished edge
    blue = src * (0.26 * np.exp(-t / 0.16) + 0.022 + 0.20 * np.exp(-((t - 0.93) / 0.055) ** 2))
    blue += src * (0.22 * turn * np.exp(-((t - 0.55) / 0.22) ** 2) + 0.30 * ridge + 0.08 * COLLAR)
    out = out + blue[..., None] * COL_MID
    # that edge is lit on the side that faces the key (from the upper left) and dark on the other
    face = np.clip(SGX * 0.62 + SGY * 0.78, -1, 1)
    out += (ridge * (0.012 + 0.17 * np.clip(face, 0, 1) ** 1.5))[..., None] * tint
    # inside the slot: its far wall catches a little light, its mouth is dark water
    deep = SLOT * np.clip(-d / 8.0, 0, 1) * (d < 0)
    wall_ = (deep * (0.004 + 0.022 * np.clip(-face, 0, 1)))[..., None] * tint
    wall_ = wall_ + (deep * src * 0.07)[..., None] * COL_MID
    solid = band
    return out * (1 - SLOT)[..., None] * solid[..., None] + wall_, solid * (1 - SLOT * (d > -0.5))


def smooth(v, a, b, s):
    """1 between a and b, with an edge s wide"""
    f = lambda t: t * t * (3 - 2 * t)
    return f(np.clip((v - a) / s + 0.5, 0, 1)) * f(np.clip((b - v) / s + 0.5, 0, 1))


def lamp(rgb, st):
    """the photophore: a clear lens in a dark collar, set into the glass; it covers what is behind it"""
    cx, cy, rx, ry = LAMP
    ex, ey = (xs - cx) / rx, (ys - cy) / ry
    r = np.hypot(ex, ey)
    dist = (1 - r) * 13.0                                 # px inside the lens
    lens = aa(dist)
    coll = aa(dist + 3.2)
    lim = st.get('limiter', False)
    if lim:                                               # steady light on the glass round it, on and off alike
        rr = np.hypot(xs - cx, ys - cy)
        glow = np.exp(-(rr / 17) ** 2) * 0.55 + np.exp(-(rr / 30) ** 2) * 0.12
        rgb = rgb + glow[..., None] * np.array([0.42, 0.72, 1.0], np.float32) * 0.62
    ring = np.exp(-((dist + 1.6) / 0.9) ** 2)
    up = np.clip(-(ex * 0.6 + ey * 0.8), -1, 1)
    c = np.array([0.80, 0.93, 1.08], np.float32)
    metal = (0.010 + ring * (0.030 + 0.150 * np.clip(up, 0, 1) ** 2))[..., None] * c
    rgb = rgb * (1 - coll[..., None]) + metal * coll[..., None]
    # unlit: silver bowl seen through the lens, darker towards its floor, two window glints, a lit far edge
    bowl = 0.012 + 0.050 * np.clip(r, 0, 1) ** 3 * np.clip(0.45 - 0.75 * up, 0, 1)
    g1 = np.exp(-(((ex + 0.34) / 0.17) ** 2 + ((ey + 0.44) / 0.13) ** 2)) * 0.25
    g2 = np.exp(-(((ex - 0.02) / 0.10) ** 2 + ((ey + 0.56) / 0.09) ** 2)) * 0.10
    far = np.exp(-((r - 0.86) / 0.07) ** 2) * np.clip(-up, 0, 1) ** 2 * 0.14
    dark = (bowl + g1 + g2 + far)[..., None] * c
    lvl = (1.0 if st.get('strobe_on') else 0.18) if lim else 0.0
    if lvl:
        core = np.exp(-(r / 0.50) ** 2)
        lit = (0.30 + 0.25 * np.clip(r, 0, 1) ** 2)[..., None] * np.array([0.62, 0.86, 1.0], np.float32)
        lit = lit + (core * 1.25)[..., None] * np.array([0.95, 0.99, 1.0], np.float32)
        dark = dark + np.clip(lit, 0, 1) * lvl
    return rgb * (1 - lens[..., None]) + np.clip(dark, 0, 1) * lens[..., None]


def ink(rgb, mask, hexcol):
    c = np.array([int(hexcol[i:i + 2], 16) / 255 for i in (1, 3, 5)], np.float32)
    c = np.where(c <= 0.04045, c / 12.92, ((c + 0.055) / 1.055) ** 2.4)
    return rgb * (1 - mask[..., None]) + c * mask[..., None]


def print_layer(rgb, st):
    """ticks, red zone, limiter mark: all placed by the one map"""
    out = (d < 0)
    for k in range(1, 9):
        q = w.q_of(k * 1000)
        rgb = ink(rgb, aa(1.0 - np.abs(qq - q)) * aa(5.0 - np.abs(-d - 21)) * out * (ys < 0), '#55606C')
    live = st['rpm'] >= w.SHIFT or st.get('limiter')
    m = aa(2.0 - np.abs(-d - 20)) * aa(qq - w.Q_SHIFT) * aa(w.Q_POLE - 29 - qq) * out
    rgb = ink(rgb, m, '#96161E' if live else '#580E12')
    return ink(rgb, aa(1.5 - np.abs(xs - 656)) * aa(26 - np.abs(ys)), '#78828E')


def srgb(c):
    c = np.clip(c, 0, 1)
    return np.where(c <= 0.0031308, 12.92 * c, 1.055 * np.power(c, 1 / 2.4) - 0.055)


# ---- lettering: live text on its own layer (no letter is baked into the picture) ----
_fonts = {}


def cap_font(weight, cap):
    if (weight, cap) not in _fonts:
        f = ImageFont.truetype(FONT, 400)
        f.set_variation_by_axes([weight])
        b = f.getbbox('H')
        f = ImageFont.truetype(FONT, 400 * cap / (b[3] - b[1]))
        f.set_variation_by_axes([weight])
        _fonts[(weight, cap)] = f
    return _fonts[(weight, cap)]


# print passes 2.5:1 at the 960 x 540 glance by size and weight, at 0.199 of light (the static cap is 0.20)
PRINT, NUM = '#6F7D8C', 28


def texts(st):
    """(name, text, weight, cap, x, y of the cap's middle, align, colour)"""
    shift = st['rpm'] >= w.SHIFT and not st.get('limiter')
    t = [('gear', st['gear'], 800, 200 if len(st['gear']) == 1 else 156, GEARX(), w.GEAR[1], 'c',
          '#C8ECFF' if shift else '#EEF4FF')]
    f = cap_font(300, 112)
    adv = f.getbbox('0')[2] + 1
    x = w.SPEED[0] - adv * len(st['speed']) / 2
    for i, ch in enumerate(st['speed']):
        t.append((f'speed_{i}', ch, 300, 112, x + adv * (i + 0.5), w.SPEED[1], 'c', '#D6E2F0'))
    # raised off the baseline: there it stood in the lit layer of the lower right wall
    t.append(('unit', 'MPH', 900, 16, x + adv * len(st['speed']) + 2, w.SPEED[1] + 26, 'l', PRINT))
    for k in range(1, 9):
        q = w.q_of(k * 1000)
        ax_, ay_, _, _ = w.at(q, 0)
        bx_, by_, _, _ = w.at(q, 1)                       # 10 px between each tick (it ends 26 px out) and its numeral
        off = 36 + abs(bx_ - ax_) * 8.5 + abs(by_ - ay_) * NUM / 2
        nx_, ny_, _, _ = w.at(q, off)
        t.append((f'rpm_{k}', str(k), 800, NUM, nx_, ny_, 'c', PRINT))
    t.append(('rpm_9', '9', 800, NUM, w.CX + w.CA + 58, -2, 'c', PRINT))
    t.append(('rpm_unit', 'RPM x1000', 800, 17, w.CH_X0 + 8, -w.CH_H - 83, 'l', PRINT))
    t.append(('model', 'MODEL', 800, 17, 40, w.CH_H + 39, 'r', PRINT))
    return t


# TJX's own white pearl logo (file of Lead · TJX desk), as wide as the car name it replaces; print, so as light as
# the print beside it: darker by its light only
LOGO = r"D:\FH6\shared\logos\tjx\tjx_dial.png"
LOGO_W, LOGO_AT, LOGO_LIGHT = 98, (w.CH_X0 + 8, w.CH_H + w.WALL + 12), 0.230


def logo_layer():
    im = Image.open(LOGO).convert('RGBA')
    im = im.crop(im.getbbox())
    a = np.asarray(im).astype(np.float32) / 255
    rgb, al = a[..., :3], a[..., 3:]
    rgb = np.where(rgb <= 0.04045, rgb / 12.92, ((rgb + 0.055) / 1.055) ** 2.4) * LOGO_LIGHT * al
    size = (LOGO_W, round(LOGO_W * im.size[1] / im.size[0]))
    ch = [np.asarray(Image.fromarray(c).resize(size, Image.LANCZOS)) for c in (*np.moveaxis(rgb, -1, 0), al[..., 0])]
    al = np.clip(ch[3], 0, 1)
    out = np.stack([srgb(np.clip(c / np.maximum(al, 1e-4), 0, 1)) for c in ch[:3]] + [al], -1)
    lay = Image.new('RGBA', (W, H), (0, 0, 0, 0))
    lay.paste(Image.fromarray((out * 255 + 0.5).astype(np.uint8), 'RGBA'),
              (round(LOGO_AT[0] - X0), round(LOGO_AT[1] - Y0)))
    return lay


def GEARX():
    return w.GEAR[0]


def text_layer(st):
    im = Image.new('RGBA', (W, H), (0, 0, 0, 0))
    dr = ImageDraw.Draw(im)
    for name, s, wt, cap, x, y, al, col in texts(st):
        f = cap_font(wt, cap)
        b = f.getbbox('H')
        tw = dr.textlength(s, font=f)
        px = x - X0 - (tw / 2 if al == 'c' else tw if al == 'r' else 0)
        dr.text((px, y - Y0 - (b[1] + b[3]) / 2), s, font=f, fill=col)
    return im


def glyph_boxes(st):
    out = []
    dr = ImageDraw.Draw(Image.new('L', (4, 4)))
    for name, s, wt, cap, x, y, al, _ in texts(st):
        if name == 'gear' or name.startswith('speed') or name == 'unit':
            f = cap_font(wt, cap)
            h0 = f.getbbox('H')
            b = f.getbbox(s)
            tw = dr.textlength(s, font=f)
            left = x - (tw / 2 if al == 'c' else 0)
            mid = (h0[1] + h0[3]) / 2
            out.append((left + b[0], y + b[1] - mid, left + b[2], y + b[3] - mid))
    return out


def frame(st, name=None):
    E, fl, amp = water_light(st)
    rgb = roll(light_rgb(E), cap_of(st))
    if 'after' in st:                                     # the light on the screen goes out with a time constant of 25 ms
        rpm0, frames = st['after']
        gone = math.exp(-frames / 60.0 / 0.025)
        old = {k: v for k, v in st.items() if k not in ('after', 'shed')} | dict(rpm=rpm0)
        E0, _, _ = water_light(old)
        rgb = np.maximum(rgb, roll(light_rgb(E0), cap_of(old)) * gone)
        E = np.maximum(E, E0 * gone)
    g, solid = glass(E)
    rgb = rgb * (1 - solid[..., None]) + g
    rgb = lamp(rgb, st)
    rgb = print_layer(rgb, st)
    pic = Image.fromarray((srgb(rgb) * 255 + 0.5).astype(np.uint8), 'RGB')
    txt = text_layer(st)
    env = pic.copy()
    env.paste(txt, (0, 0), txt)
    logo = logo_layer()
    env.paste(logo, (0, 0), logo)
    if name:
        os.makedirs(os.path.join(OUT, 'layers'), exist_ok=True)
        pic.save(os.path.join(OUT, 'layers', name + '_picture.png'))
        txt.save(os.path.join(OUT, 'layers', name + '_text.png'))
        logo.save(os.path.join(OUT, 'layers', 'logo_tjx.png'))
        np.save(os.path.join(OUT, 'layers', name + '_E.npy'), E.astype(np.float16))
        env.save(os.path.join(OUT, name + '_env.png'))
        full = Image.new('RGB', (3840, 2160))
        full.paste(env, (AX + X0, AY + Y0))
        full.save(os.path.join(OUT, name + '.png'))
    return env, rgb, E


LIM_GAIN, LIM_EDDY, LIM_SHEET, PAIR = 1.10, 1.00, 0.80, 0.80
EDDY_X, EDDY_Y, EDDY_R = 516.0, 68.0, 19.0                 # beside the gear; far enough apart that each ring closes
POCKET_L, POCKET_R, POCKET_Y = 140.0, 560.0, 34.0           # where the four wheel pairs come to rest
FREE_RHO = 0.34                                           # plankton in the still middle, against 1 at the glass
STATES = {
    's01_idle': dict(rpm=900, thr=0.0, gear='N', speed='0'),
    's02_mid_cruise': dict(rpm=4300, thr=0.3, gear='4', speed='72'),
    's03a_buildup': dict(rpm=7950, thr=1.0, gear='3', speed='96'),
    's03b_shift': dict(rpm=8780, thr=1.0, gear='3', speed='104'),
    's03c_limiter_on': dict(rpm=9000, thr=1.0, gear='3', speed='107', limiter=True, strobe_on=True),
    's03d_limiter_off': dict(rpm=9000, thr=1.0, gear='3', speed='107', limiter=True, strobe_on=False),
    's04_drift_brake': dict(rpm=6100, thr=0.45, gear='4', speed='188',
                            slip={'RL': (1.0, 1.0), 'RR': (0.8, 0.94), 'FR': (0.45, 0.74), 'FL': (0.35, 0.62)}),
    'x1_gear10': dict(rpm=8300, thr=1.0, gear='10', speed='188',
                      slip={'RL': (1.0, 1.0), 'RR': (1.0, 1.0), 'FR': (0.6, 1.0), 'FL': (0.6, 1.0)}),
    'x2_drift_on_limiter': dict(rpm=9000, thr=1.0, gear='3', speed='107', limiter=True, strobe_on=True,
                                slip={'RL': (1.0, 1.0), 'RR': (0.9, 1.0)}),
}

def shed(frames):
    """the two heads that a gear change leaves behind: they roll up, drift inward and are gone after 0.5 s"""
    t = frames / 60.0
    fade = max(1 - t / 0.5, 0.0) ** 1.5
    out = []
    for side in (-1, 1):
        x, y, _, _ = w.at(w.q_of(8600) + 16 + 60 * t, -(16 + 30 * t), side)      # carried on by the jet's momentum
        out.append((x, y, 8.0 + 9.0 * t, 0.9 * fade, -side))
    return out


# 3rd to 4th at 8,600 rpm, as frames 41 to 72 of the review sequence: the rpm lands on 6,420 in two frames
CHANGE = {
    'g0_before': dict(rpm=8600, thr=1.0, gear='3', speed='103'),
    'g1_frame0': dict(rpm=8600, thr=1.0, gear='4', speed='103'),
    'g2_frame1': dict(rpm=7510, thr=1.0, gear='4', speed='103', after=(8600, 1), shed=shed(1), age=1.8),
    'g3_frame2': dict(rpm=6420, thr=1.0, gear='4', speed='103', after=(8600, 2), shed=shed(2), age=1.9),
    'g4_frame4': dict(rpm=6430, thr=1.0, gear='4', speed='103', after=(8600, 4), shed=shed(4), age=2.0),
    'g5_frame12': dict(rpm=6480, thr=1.0, gear='4', speed='104', after=(8600, 12), shed=shed(12), age=2.4),
}
STATES.update(CHANGE)

if __name__ == '__main__':
    for n in sys.argv[1:] or [k for k in STATES if k[0] == 's']:
        frame(STATES[n], n)
        print('wrote', n, flush=True)
