"""Parts of board v4, drawn from MEASURED.md. Local px, origin at the ring centre unless said."""
import numpy as np
from scipy.ndimage import gaussian_filter, distance_transform_edt
from hw import *

ALU = np.array([0.86, 0.89, 0.95], np.float32)
ORANGE = np.array([1.0, 0.245, 0.012], np.float32)     # #FF871C, linear
ORANGE_HOT = np.array([1.0, 0.36, 0.055], np.float32)
RED = np.array([0.86, 0.045, 0.030], np.float32)
WHITEHOT = np.array([1.0, 0.93, 0.80], np.float32)


def polar(c, cx, cy):
    dx, dy = c.X - cx, c.Y - cy
    r = np.hypot(dx, dy) + 1e-6
    a = np.degrees(np.arctan2(-dx, dy)) % 360  # 0 at 6 o'clock, clockwise
    return r, a, dx / r, dy / r


def arc_mask(r, a, a0, a1, soft_px=0.0):
    """Coverage of the angular span a0..a1 (degrees), anti-aliased in px."""
    mid, half = (a0 + a1) / 2, (a1 - a0) / 2
    d = (np.abs((a - mid + 180) % 360 - 180) - half) * np.pi / 180 * r
    return aa(d) if soft_px == 0 else 1 - smooth(-soft_px, 0, d)


def swell(deg, d1, d2, full):
    """How far the rev band has swollen inwards at angle deg, in px."""
    return full * np.clip((deg - d1) / max(d2 - d1, 1e-3), 0, 1)


def ring(c, cx, cy, R, st, a0=0.0, a1=270.0, exposure=0.80, hi=0.35):
    """The machined tachometer ring: rolled lip, turned land, chamfer, black wall, light channel."""
    k = R / 262.0
    c = c.crop(cx - 300 * k, cy - 300 * k, cx + 300 * k, cy + 300 * k)
    r, a, ux, uy = polar(c, cx, cy)
    q = (r - R) / k + 262.0  # radius in the cockpit ring's px
    knots = [(200, -7), (221.0, -7), (222.5, -5.4), (238.0, -5.4), (239.2, -6.4), (240, -7), (253.0, -7), (254.0, -1.5),
             (255.0, 1.2), (257.0, 2.7), (257.6, 2.8), (264.6, 3.35), (265.4, 2.5), (266.8, 2.5), (267.6, 3.5), (269.4, 4.5),
             (271.6, 4.1), (273.2, 2.6), (274.0, 0.0), (276, -1)]
    # machined end faces: the last 2.2 px of the arc roll off along the tangent
    ex = 1.4
    s = np.where(a > (a0 + a1) / 2 + 180, a - 360, a)
    end = np.minimum(s - (a0 - ex), (a1 + ex) - s) * np.pi / 180 * r / k
    near0 = s < (a0 + a1) / 2
    roll = np.clip(1 - end / 2.4, 0, 1) * 0.9
    sgn = np.where(near0, -1.0, 1.0)
    span = arc_mask(r, a, a0 - ex, a1 + ex)
    # the turned land carries fine grooves that fray the highlight
    rng = np.random.default_rng(7)
    grooves = gaussian_filter(rng.normal(0, 1, 641), 0.8)
    # the profile is finer than a pixel: shade the annulus at four radii per sample and average
    sel = (q > 218) & (q < 277) & (span > 0)
    pick = lambda v: v[sel][:, None]
    qs, uxs, uys, rl = pick(q), pick(ux), pick(uy), pick(roll * sgn)
    acc = 0
    for o in (-0.375, -0.125, 0.125, 0.375):
        qq = qs + o / SS / k
        n = profile_normal(qq, uxs, uys, knots)
        n[..., 0] += rl * -uys
        n[..., 1] += rl * uxs
        n = norm(n)
        polished, turned, satin = reflect_env(n, 0.10), spun(n, -uys, uxs), reflect_env(n, 0.42)
        between = lambda lo, hi_: ((qq >= lo) & (qq < hi_)).astype(np.float32)
        turned = turned * (1 + 0.20 * np.interp(qq, np.linspace(200, 280, 641), grooves).astype(np.float32))
        m = (between(266.0, 999) * polished * 0.92 + between(257.2, 265.2) * turned * 1.05 + between(265.2, 266.0) * satin * 0.10
             + between(253.6, 257.2) * polished * 0.80)[..., None] * ALU * exposure
        m = knee(m, 0.12, hi)
        m += (between(221.0, 239.6) * satin * 0.020 + between(239.6, 253.6) * 0.002)[..., None] * np.array([1.0, 1.0, 1.05], np.float32)
        acc = acc + m
    m = np.zeros(q.shape + (3,), np.float32)
    m[sel] = acc[:, 0] / 4
    cov = aa(q - 274.0) * aa(221.0 - q) * span
    c.shade(gaussian_filter((aa(q - 275.0) * aa(219.0 - q) * span), 5 * SS), 0.6)
    c.over(m, cov)
    return r, a, q, span


def band(c, cx, cy, r, a, q, span, st, R):
    """The light in the ring: passed revs bright, the rest dim, a swell from stage 1, the shift sector."""
    k = R / 262.0
    c = c.crop(cx - 300 * k, cy - 300 * k, cx + 300 * k, cy + 300 * k)
    an, a1, ash, alim, amax = st['deg'], st['stage1'], st['shift'], st['limit'], 270.0
    core = np.exp(-(((q - 246.6) / 5.6) ** 4))
    edge = aa(q - 252.9) * aa(240.2 - q)
    lit = arc_mask(r, a, 0, max(an, 0.01))
    dimv = st.get('dim', 0.20)
    live = st.get('live', 1.0)
    dimv = dimv * min(1.0, 0.35 + 0.65 * live)
    col = (ORANGE[None, None] * (1 - 0.55 * core[..., None]) + ORANGE_HOT[None, None] * 0.55 * core[..., None])
    e = col * ((0.35 + 0.65 * core) * edge * span * (dimv + (live - dimv) * lit) * (1 if st.get('calm') else 1 - arc_mask(r, a, ash, amax)))[..., None]
    # beyond the shift point the unlit guide is dark red, beyond the limiter it is off
    red_dim = arc_mask(r, a, ash, alim)
    tail = arc_mask(r, a, alim, amax)
    s_on = st.get('sector', 'off')
    # the band swells inwards from stage 1 and turns from orange to red-orange towards the shift point
    if st.get('calm') or st.get('nocue'):
        a1 = ash = alim = amax = 270.0
    swl = swell(a, a1, ash, 17.5)
    inner = 240.2 - swl
    sw = aa(inner - q) * aa(q - 241.0) * arc_mask(r, a, a1, ash) * span
    heat = smooth(st['stage3'] - 5, ash, a)[..., None]
    hot = ORANGE_HOT * (1 - heat) + np.array([1.0, 0.115, 0.012], np.float32) * heat
    sw_live = (0.35 + 0.65 * smooth(222.7, 236.0, q)) * 0.95
    e = e * (1 - (arc_mask(r, a, a1, ash) * lit)[..., None] * heat * np.array([0.0, 0.5, 0.6], np.float32))
    e += (sw * (0.030 + (sw_live - 0.030) * lit))[..., None] * hot
    # the guide between the shift point and the limiter: dark red, lit as soon as the shift is due (steady)
    guide = aa(q - 252.9) * aa(222.7 - q) * span
    steady = s_on != 'off'
    e += RED[None, None] * (guide * red_dim * (0.11 if not steady else 0.95) * (0.45 + 0.55 * core if steady else 1.0))[..., None]
    e += RED[None, None] * (edge * tail * span * 0.05)[..., None]
    c.add(e)
    # the shift lamp: a glass inlay in the rim (the real rim turns red here); the needle never reaches it
    lamp = aa(q - 272.6) * aa(256.6 - q) * span
    lamp_in = aa(q - 271.2) * aa(258.0 - q) * span
    red_all = arc_mask(r, a, ash, amax + 2)
    ins = 1.4 / np.maximum(r, 1) * 180 / np.pi
    al = st.get('lamp', ash)
    cue = 0.0 if st.get('nocue') or st.get('calm') else 1.0
    cell = arc_mask(r, a, al, alim) * lamp * cue
    cell_in = arc_mask(r, a, al + ins, alim - ins) * lamp_in * cue
    rest = arc_mask(r, a, alim, amax + 2) * lamp * cue
    dome = np.exp(-(((q - 264.6) / 6.4) ** 4))
    c.shade(cell + rest, 1.0)
    c.add(np.array([0.20, 0.205, 0.215], np.float32)[None, None] * ((cell - cell_in).clip(0) * 0.55)[..., None])
    c.add(RED[None, None] * (rest * 0.055 * (0.4 + 0.6 * dome))[..., None])
    if s_on == 'on':
        c.add(WHITEHOT[None, None] * (cell_in * (0.72 + 0.28 * dome))[..., None])
# no halo: RL13 counts it in the changed box
    else:
        c.add(RED[None, None] * (cell_in * 0.115 * (0.35 + 0.65 * dome))[..., None])
        c.add((cell_in * 0.05 * np.exp(-(((q - 269.4) / 1.1) ** 2)))[..., None] * np.array([1.0, 0.55, 0.5], np.float32))
    # spill: the lit guide colours the chamfer, the land's inner edge and the black floor
    glow_lvl = (lit * arc_mask(r, a, 0, ash)).astype(np.float32)
    glow_lvl = gaussian_filter(glow_lvl, 3 * SS * k)
    out = np.where(q >= 253.0, np.exp(-(q - 253.0) / 3.4), 0) + np.where(q <= 240.2, np.exp(-(240.2 - q) / 8.0) * 0.55, 0)
    c.add(ORANGE[None, None] * (out * span * glow_lvl * 0.42 * aa(q - 274) * aa(214 - q))[..., None])
    return e


def wake(c, cx, cy, R, st, inner=0.50):
    """The glow the needle drags behind it (on the real display this is the rpm fill)."""
    c = c.crop(cx - R, cy - R, cx + R, cy + R)
    r, a, _, _ = polar(c, cx, cy)
    d = st['deg'] - a
    d = np.where(d < 0, 999, d)
    back = np.clip(1 - d / 34.0, 0, 1) ** 1.7
    back = back * np.where(st['deg'] < 34, 1, 1)
    rr = r / R
    rad = smooth(inner, 0.84, rr) * (1 - smooth(0.842, 0.848, rr))
    c.add(ORANGE[None, None] * (back * rad * 0.42)[..., None])


def poly_mask(c, pts):
    """Anti-aliased convex polygon coverage; pts clockwise on screen."""
    m = np.full(c.X.shape, -1e9, np.float32)
    p = np.array(pts, np.float32)
    area = 0.0
    for i in range(len(p)):
        x0, y0 = p[i]
        x1, y1 = p[(i + 1) % len(p)]
        area += x0 * y1 - x1 * y0
    s = 1.0 if area > 0 else -1.0
    for i in range(len(p)):
        x0, y0 = p[i]
        x1, y1 = p[(i + 1) % len(p)]
        ex, ey = x1 - x0, y1 - y0
        L = np.hypot(ex, ey) + 1e-6
        m = np.maximum(m, s * ((c.X - x0) * ey - (c.Y - y0) * ex) / L)
    return aa(m), m


def rot(px, py, deg):
    """A point given as (radius, sideways) at scale angle deg."""
    a = np.radians(deg)
    # radial unit and clockwise tangent
    ux, uy = -np.sin(a), np.cos(a)
    tx, ty = -np.cos(a), -np.sin(a)
    return ux * px + tx * py, uy * px + ty * py


def facet(nrad, ntan, up, deg, rough=0.10):
    """Radiance of a flat facet whose normal is given along the radius, the tangent and up."""
    a = np.radians(deg)
    ux, uy = -np.sin(a), np.cos(a)
    tx, ty = -np.cos(a), -np.sin(a)
    n = norm(np.array([[[ux * nrad + tx * ntan, uy * nrad + ty * ntan, up]]], np.float32))
    return float(reflect_env(n, rough)[0, 0])


def wedge(c, cx, cy, R, deg, passed, red):
    """A black ceramic hour marker across the channel, with a polished edge."""
    ro, ri, wo, wi = 0.978 * R, 0.842 * R, 0.0235 * R, 0.012 * R
    def quad(g):
        return [tuple(np.add((cx, cy), rot(*p, deg))) for p in
                [(ro + g, -(wo + g)), (ro + g, wo + g), (ri - g, wi + g), (ri - g, -(wi + g))]]
    e = max(1.25, 1.55 * R / 262)
    c = c.around(quad(0), 8)
    outer, d_out = poly_mask(c, quad(0))
    inner, _ = poly_mask(c, quad(-e))
    shadow, _ = poly_mask(c, quad(1.6))
    c.shade(gaussian_filter(shadow, 1.6 * SS), 0.75)
    dx, dy = c.X - cx, c.Y - cy
    a = np.radians(deg)
    side = dx * -np.cos(a) + dy * -np.sin(a)
    left = facet(0, -0.55, 1, deg, 0.22)
    right = facet(0, 0.55, 1, deg, 0.22)
    lv = np.where(side < 0, left, right)
    base = 0.17 if not passed else 0.42
    tint = np.array([0.92, 0.94, 1.0], np.float32) if not red else np.array([1.0, 0.10, 0.08], np.float32)
    lum = np.clip(base * (0.62 + 0.38 * np.clip(lv, 0, 1.6)), 0, 0.62)
    c.over((lum[..., None] * tint).astype(np.float32), outer)
    c.over(np.full(c.rgb.shape, 0.0016, np.float32), inner)


def notch(c, cx, cy, R, deg):
    """A 500 rpm notch: a small triangle that points inwards."""
    ro, ri, w = 0.9165 * R, 0.889 * R, 0.0185 * R
    pts = [tuple(np.add((cx, cy), rot(*p, deg))) for p in [(ro, -w), (ro, w), (ri, 0.0)]]
    c = c.around(pts, 4)
    m, _ = poly_mask(c, pts)
    c.over(np.full(c.rgb.shape, 0.0016, np.float32), m)


def needle(c, cx, cy, R, deg, tip=0.43, tail=0.966, live=0.80):
    """The white spear: two polished facets with a ridge, a dark hairline round it and its shadow."""
    pts = [(tip * R, 0.0), (0.86 * R, 0.0425 * R), (tail * R, 0.010 * R), (tail * R, -0.010 * R), (0.86 * R, -0.0425 * R)]
    def place(ps):
        return [tuple(np.add((cx, cy), rot(*p, deg))) for p in ps]
    c = c.around(place(pts), 0.09 * R + 6)
    full, d = poly_mask(c, place(pts))
    sh = [(x + 0, y) for x, y in place(pts)]
    s_m, _ = poly_mask(c, [(x + 0.016 * R, y + 0.024 * R) for x, y in sh])
    c.shade(gaussian_filter(s_m, 0.012 * R * SS), 0.80)
    halo = np.clip(1 - np.maximum(d, 0) / 2.0, 0, 1)
    c.shade(halo, 0.85)
    dx, dy = c.X - cx, c.Y - cy
    a = np.radians(deg)
    side = dx * -np.cos(a) + dy * -np.sin(a)
    rad = (dx * -np.sin(a) + dy * np.cos(a)) / R
    f0, f1 = facet(-0.10, -0.50, 1, deg, 0.30), facet(-0.10, 0.50, 1, deg, 0.30)
    lo, hi = min(f0, f1), max(f0, f1)
    t0 = 0.55 + 0.45 * (f0 - lo) / max(hi - lo, 1e-3) if hi - lo > 0.02 else 0.85
    t1 = 0.55 + 0.45 * (f1 - lo) / max(hi - lo, 1e-3) if hi - lo > 0.02 else 0.72
    mix = smooth(-0.6, 0.6, side)
    lum = live * (t0 * (1 - mix) + t1 * mix) * (0.86 + 0.14 * smooth(0.45, 0.9, rad))
    ridge = np.exp(-(side / 0.9) ** 2) * 0.12
    c.over(np.clip(lum + ridge, 0, 0.95)[..., None] * np.array([1.0, 0.985, 0.955], np.float32), full)


def glow_poly(c, pts_mask, color, level, sigma):
    c.add(np.asarray(color, np.float32)[None, None] * (gaussian_filter(pts_mask, sigma * SS) * level)[..., None])


# ------------------------------------------------------------------ the car, seen from above

def car(L=200.0, brake=False, lights=False, steer=0.0, yaw=0.0):
    """A mid-engined supercar from above as a height field, lit like the real display's picture.

    Returns (rgb, alpha) at SS, on a canvas of 0.62 L x 1.12 L with the nose up."""
    w, h = int(np.ceil(0.64 * L / 2) * 2), int(np.ceil(1.12 * L / 2) * 2)
    c = Canvas(-w / 2, -h / 2, w, h)
    y = c.Y / L  # -0.5 nose .. 0.5 tail
    x = c.X / L
    ax = np.abs(x)
    # half width along the length: nose, front arches, waist, haunches, tail
    ys = np.array([-0.505, -0.500, -0.485, -0.455, -0.40, -0.33, -0.25, -0.16, -0.06, 0.05, 0.16, 0.27, 0.36, 0.43, 0.475, 0.492, 0.500, 0.505])
    ws = np.array([0.0, 0.055, 0.115, 0.158, 0.193, 0.209, 0.207, 0.193, 0.186, 0.194, 0.210, 0.218, 0.214, 0.203, 0.185, 0.160, 0.110, 0.0])
    from scipy.interpolate import PchipInterpolator
    hw = PchipInterpolator(ys, ws)(np.clip(y, -0.505, 0.505)).astype(np.float32)
    body = (ax < hw) & (np.abs(y) < 0.503)
    d = distance_transform_edt(body).astype(np.float32) / (SS * L)
    # crown of the body from the edge distance, softened
    z = 0.050 * np.sqrt(np.clip(1 - (1 - np.clip(d / 0.075, 0, 1)) ** 2, 0, 1))
    # fenders over the four wheels
    for wy, wx, s, hgt in [(-0.315, 0.150, 0.075, 0.030), (0.300, 0.158, 0.085, 0.036)]:
        z += hgt * np.exp(-(((y - wy) / s) ** 2 + ((ax - wx) / 0.046) ** 2))
    # the nose drops between the fenders, two channels run back from it
    z -= 0.016 * np.exp(-(((y + 0.33) / 0.09) ** 2 + (x / 0.075) ** 2))
    # cabin: teardrop glasshouse
    cy0 = -0.045
    cab = np.sqrt(((y - cy0) / np.where(y < cy0, 0.165, 0.275)) ** 2 + (x / (0.128 - 0.05 * np.clip(y - 0.02, 0, 1))) ** 2)
    zc = 0.060 * np.sqrt(np.clip(1 - np.clip(cab, 0, 1) ** 2.2, 0, 1))
    z = z + zc
    # engine cover spine and rear deck channels
    z += 0.010 * np.exp(-((x / 0.018) ** 2)) * smooth(0.10, 0.20, y) * (1 - smooth(0.40, 0.46, y))
    z -= 0.014 * np.exp(-(((ax - 0.085) / 0.022) ** 2 + ((y - 0.30) / 0.10) ** 2))
    # rear wing edge
    z += 0.012 * smooth(0.445, 0.452, y) * (1 - smooth(0.480, 0.488, y))
    z = gaussian_filter(z, 0.9 * SS)
    gy, gx = np.gradient(z * L, 1.0 / SS)
    n = norm(np.stack([-gx * 1.25, -gy * 1.25, np.ones_like(gx)], -1).astype(np.float32))
    spec = reflect_env(n, 0.16)
    rim = np.clip(1 - n[..., 2], 0, 1)
    fres = 0.05 + 0.95 * rim ** 2.4
    paint = np.array([0.010, 0.0105, 0.012], np.float32)
    rgb = paint[None, None] + (spec * (0.10 + 0.9 * fres))[..., None] * np.array([0.93, 0.96, 1.0], np.float32) * 0.80
    # silver edge light, as on the real display
    edge = np.exp(-(d * L / 2.2) ** 2) * body
    lightside = 0.5 + 0.5 * np.clip(-(gx * 0.45 + gy * 0.75), -1, 1)
    rgb += (edge * 0.34)[..., None] * np.array([0.92, 0.95, 1.0], np.float32)
    # glass: windscreen, side windows, rear window, split by the roof
    glass = (cab < 0.93)
    roof = (np.abs(x) < 0.070 - 0.02 * smooth(0.0, 0.2, y)) & (y > -0.075) & (y < 0.095)
    pillar = np.abs(ax - (0.090 - 0.10 * np.clip(y - 0.02, 0, 1))) < 0.0045
    g = glass & ~roof & ~pillar
    gm = gaussian_filter(g.astype(np.float32), 0.6 * SS)[..., None]
    sky = (np.clip(spec, 0, 2) * 0.20)[..., None] * np.array([0.80, 0.90, 1.0], np.float32)
    rgb = rgb * (1 - gm) + (0.004 + sky) * gm
    seam = np.exp(-((cab - 0.95) / 0.018) ** 2) * body
    rgb *= (1 - 0.75 * seam)[..., None]
    # door cut lines and vents
    for (lx0, ly0, lx1, ly1) in [(0.120, -0.150, 0.186, -0.185), (0.140, 0.085, 0.196, 0.095)]:
        t = np.clip(((ax - lx0) * (lx1 - lx0) + (y - ly0) * (ly1 - ly0)) / ((lx1 - lx0) ** 2 + (ly1 - ly0) ** 2), 0, 1)
        dd = np.hypot(ax - lx0 - t * (lx1 - lx0), y - ly0 - t * (ly1 - ly0))
        rgb *= (1 - 0.7 * np.exp(-(dd / 0.0040) ** 2))[..., None]
    vent = np.exp(-(((ax - 0.150) / 0.016) ** 2 + ((y - 0.135) / 0.045) ** 2))
    rgb *= (1 - 0.85 * vent)[..., None]
    for yy in (0.205, 0.235, 0.265, 0.295):
        rgb *= (1 - 0.65 * np.exp(-(((y - yy) / 0.0055) ** 2)) * (ax < 0.052))[..., None]
    # lamps
    lamp = np.exp(-(((ax - 0.128) / 0.026) ** 2 + ((y + 0.415 + (ax - 0.128) * -0.9) / 0.010) ** 2))
    rgb += (lamp * (0.85 if lights else 0.22))[..., None] * np.array([0.95, 0.98, 1.0], np.float32)
    tail = np.exp(-(((ax - 0.115) / 0.055) ** 4 + ((y - 0.470) / 0.0075) ** 2))
    rgb += (tail * (0.95 if brake else 0.10))[..., None] * np.array([1.0, 0.035, 0.02], np.float32)
    # mirrors
    mir = np.hypot((ax - 0.213) / 0.022, (y + 0.120 - (ax - 0.213) * 0.4) / 0.012)
    mm = aa((mir - 1) * 0.012 * L)
    rgb = rgb * (1 - mm[..., None]) + (0.05 + 0.22 * smooth(1.0, 0.3, mir) * (y < -0.118))[..., None] * mm[..., None]
    cov = np.maximum(gaussian_filter(body.astype(np.float32), 0.45 * SS), mm)
    rgb = knee(rgb.astype(np.float32), 0.14, 0.42)
    c.rgb, c.a = rgb, cov
    return c


def paste(dst, src, cx, cy, gain=1.0):
    """Lays a small canvas over a big one, centred on (cx, cy)."""
    h, w = src.a.shape
    x = int(round((cx - dst.x0) * SS - w / 2))
    y = int(round((cy - dst.y0) * SS - h / 2))
    a = src.a[..., None]
    v = dst.rgb[y:y + h, x:x + w]
    v *= 1 - a
    v += src.rgb * a * gain


# ------------------------------------------------------------------ the G dish and its bead

def dish(c, cx, cy, R):
    """A turned black dish in a small machined rim, engraved at 0.5 g and 1 g."""
    k = R / 92.0
    c = c.crop(cx - R - 12, cy - R - 12, cx + R + 12, cy + R + 12)
    dx, dy = c.X - cx, c.Y - cy
    r = np.hypot(dx, dy) + 1e-6
    ux, uy = dx / r, dy / r
    q = r / k
    knots = [(0, -9.0), (30, -8.4), (60, -5.6), (78, -1.6), (80.5, -0.8), (81.0, 0.9), (82.0, 1.5), (87.5, 2.0), (88.2, 1.4), (88.8, 1.4), (89.4, 2.2), (90.6, 2.4), (92.0, 0.4), (94, 0)]
    n = profile_normal(q, ux, uy, knots)
    polished = reflect_env(n, 0.12)
    turned = spun(n, -uy, ux)
    rng = np.random.default_rng(3)
    groove = np.interp(q, np.linspace(0, 96, 700), gaussian_filter(rng.normal(0, 1, 700), 0.8)).astype(np.float32)
    turned = turned * (1 + 0.22 * groove)
    rim = (q >= 80.8).astype(np.float32)
    land = ((q >= 82.0) & (q < 87.6)).astype(np.float32)
    m = (rim * (land * turned * 1.05 + (1 - land) * polished * 0.9))[..., None] * ALU * 0.80
    m = knee(m, 0.12, 0.35)
    floor = (1 - rim) * (0.0035 + turned * 0.028)
    m += floor[..., None] * np.array([0.95, 0.98, 1.05], np.float32)
    # engraved lines: a bright and a dark lip each
    for rr in (36.0, 72.0):
        m += ((1 - rim) * (0.135 * np.exp(-((q - rr) / 0.75) ** 2)))[..., None]
        m *= (1 - 0.8 * (1 - rim) * np.exp(-((q - rr - 1.5) / 0.7) ** 2))[..., None]
    for u, v in ((dx / k, dy / k), (dy / k, dx / k)):
        m += ((1 - rim) * (0.060 * np.exp(-(u / 0.7) ** 2)) * (np.abs(v) < 76))[..., None]
    for i in range(24):
        t = np.radians(i * 15)
        along = (dx * np.cos(t) + dy * np.sin(t)) / k
        side = (-dx * np.sin(t) + dy * np.cos(t)) / k
        lo = 70 if i % 6 == 0 else 74
        m += ((1 - rim) * 0.20 * np.exp(-(side / 0.75) ** 2) * ((along > lo) & (along < 78.5)))[..., None]
    c.shade(gaussian_filter(aa(r - R - 1), 5 * SS), 0.6)
    c.over(m.astype(np.float32), aa(r - R))


def bead(c, cx, cy, rad, x, y, trail=()):
    """A lit glass bead on the dish: core, clear edge, one catch, its light on the floor."""
    if trail:
        t = c.crop(cx - 110, cy - 110, cx + 110, cy + 110)
        for i, (tx, ty, lv) in enumerate(trail):
            d2 = ((t.X - tx) ** 2 + (t.Y - ty) ** 2) / (rad * 0.42) ** 2
            t.add(ORANGE[None, None] * (np.exp(-d2) * lv)[..., None])
    c = c.crop(x - 9 * rad, y - 9 * rad, x + 9 * rad, y + 9 * rad)
    dx, dy = c.X - x, c.Y - y
    r = np.hypot(dx, dy)
    c.add(ORANGE[None, None] * (0.20 * np.exp(-(r / (2.3 * rad)) ** 2) + 0.05 * np.exp(-(r / (4.5 * rad)) ** 2))[..., None])
    sh = np.hypot(dx - 0.35 * rad, dy - 0.5 * rad)
    c.shade(np.clip(1.25 - sh / (1.15 * rad), 0, 1) * (r > rad * 0.9), 0.7)
    u = np.clip(r / rad, 0, 1)
    nz = np.sqrt(np.clip(1 - u ** 2, 0, 1))
    n = np.stack([dx / rad, dy / rad, nz + 1e-3], -1)
    n = norm(n.astype(np.float32))
    core = 0.30 + 0.70 * np.clip(nz, 0, 1) ** 1.2
    low = np.clip((dx * 0.45 + dy * 0.75) / rad, 0, 1)  # light gathers on the far side of a glass ball
    col = ORANGE * 0.75
    rgb = (core * 0.85 + low * 0.55)[..., None] * (ORANGE_HOT * 0.5 + col * 0.5)
    rgb = rgb + np.clip(reflect_env(n, 0.09) * (0.04 + 0.5 * (1 - nz) ** 4), 0, 0.8)[..., None]
    rgb *= (1 - 0.75 * smooth(0.86, 1.0, u))[..., None]
    c.over(np.clip(rgb, 0, 1).astype(np.float32), aa(r - rad))


# ------------------------------------------------------------------ the folding unit (hood view)

def spline_mask(c, pts, closed=True, n=600):
    """Coverage and signed distance (px, negative inside) of a smooth closed outline."""
    from scipy.interpolate import splprep, splev
    from PIL import Image, ImageDraw
    p = np.array(pts, np.float64)
    tck, _ = splprep([np.r_[p[:, 0], p[0, 0]], np.r_[p[:, 1], p[0, 1]]], s=0, per=True, k=3)
    x, y = splev(np.linspace(0, 1, n), tck)
    return outline_mask(c, list(zip(x, y)))


def outline_mask(c, pts):
    """Coverage and signed distance of a polygon outline."""
    from PIL import Image, ImageDraw
    up = 3
    H, W = c.X.shape
    im = Image.new('L', (W * up, H * up), 0)
    x0, y0 = c.X[0, 0] - 0.5 / SS, c.Y[0, 0] - 0.5 / SS
    ImageDraw.Draw(im).polygon([((x - x0) * SS * up, (y - y0) * SS * up) for x, y in pts], fill=255)
    cov = np.asarray(im, np.float32).reshape(H, up, W, up).mean((1, 3)) / 255
    ins = cov > 0.5
    d = np.where(ins, -distance_transform_edt(ins), distance_transform_edt(~ins)).astype(np.float32) / SS
    return cov, d


def rounded(pts, radii, n=10):
    """A polygon with each corner rounded by its own radius."""
    out = []
    m = len(pts)
    for i in range(m):
        p0, p1, p2 = np.array(pts[i - 1], float), np.array(pts[i], float), np.array(pts[(i + 1) % m], float)
        r = radii[i] if isinstance(radii, (list, tuple)) else radii
        a, b = p0 - p1, p2 - p1
        la, lb = np.linalg.norm(a), np.linalg.norm(b)
        a, b = a / la, b / lb
        ang = np.arccos(np.clip(a @ b, -1, 1))
        t = min(r / np.tan(ang / 2), la * 0.49, lb * 0.49)
        s, e = p1 + a * t, p1 + b * t
        for f in np.linspace(0, 1, n):
            out.append(tuple((1 - f) ** 2 * s + 2 * f * (1 - f) * p1 + f ** 2 * e))
    return out


def height_normal(z, gain=1.0):
    gy, gx = np.gradient(z, 1.0 / SS)
    return norm(np.stack([-gx * gain, -gy * gain, np.ones_like(gx)], -1).astype(np.float32))


CARBON_LIGHTS = [(100, 48, 0.55, 1.7), (125, 40, 0.28, 3.4), (58, 30, 0.22, 2.4), (182, 24, 0.40, 0.7), (-2, 24, 0.40, 0.6), (270, 30, 0.40, 0.45)]


def carbon(c, n, tow=12.0, gloss=1.0, turn=0.0):
    """Glossy 2x2 twill under lacquer: tows flash by their direction, the coat mirrors the lights."""
    ct, sn = np.cos(turn), np.sin(turn)
    u, v = (c.X * ct + c.Y * sn) / tow, (c.Y * ct - c.X * sn) / tow
    i, j = np.floor(u), np.floor(v)
    warp = np.mod(i + j, 4) < 2
    # position inside a float (two tows long, one tow wide)
    fx, fy = u - i - 0.5, v - j - 0.5
    ang = np.where(warp, np.pi / 2, 0.0) + turn
    t = np.stack([np.cos(ang), np.sin(ang), np.zeros_like(ang)], -1).astype(np.float32)
    across = np.where(warp, fx, fy)
    nn = n.copy()
    nn[..., 0] += np.where(warp, across * 0.42, 0)
    nn[..., 1] += np.where(warp, 0, across * 0.42)
    nn = norm(nn)
    t = norm(t - nn * (t * nn).sum(-1, keepdims=True))
    bt = np.cross(nn, t)
    fib = np.zeros(c.X.shape, np.float32)
    for az, el, size, rad in CARBON_LIGHTS:
        h = norm(direction(az, el) + np.array([0, 0, 1], np.float32))
        hn = np.maximum((nn * h).sum(-1), 1e-3)
        ht, hb = (t * h).sum(-1) / hn, (bt * h).sum(-1) / hn
        fib += rad * np.exp(-((ht / np.hypot(0.13, size * 0.42)) ** 2 + (hb / np.hypot(0.42, size * 0.5)) ** 2))
    rng = np.random.default_rng(11)
    lot = rng.uniform(0.72, 1.22, (97, 97)).astype(np.float32)
    lot = lot[np.mod((i + np.where(warp, 0, 40)).astype(int), 97), np.mod(j.astype(int), 97)]
    valley = 1 - 0.55 * smooth(0.36, 0.5, np.abs(across))
    base = 0.0028 + fib * 0.060 * lot * valley
    coat = reflect_env(n, 0.075)
    f = 0.045 + 0.955 * np.clip(1 - n[..., 2], 0, 1) ** 5
    return (base[..., None] * np.array([0.96, 0.985, 1.04], np.float32) + (coat * f * gloss)[..., None]).astype(np.float32)


def suede(c, n, seed=5):
    """Black Alcantara: no gloss, a soft sheen at the turned edges and a short directional nap."""
    rng = np.random.default_rng(seed)
    g = gaussian_filter(rng.normal(0, 1, c.X.shape).astype(np.float32), (0.7 * SS, 0.45 * SS)) * 2.2 * SS ** 0.5
    big = gaussian_filter(rng.normal(0, 1, c.X.shape).astype(np.float32), 9 * SS)
    big = big / (big.std() + 1e-6)
    key = np.clip((n * direction(112, 48)).sum(-1), 0, 1)
    fill = np.clip((n * direction(60, 30)).sum(-1), 0, 1)
    sheen = np.clip(1 - n[..., 2], 0, 1) ** 1.6
    v = 0.0045 + 0.021 * key ** 1.4 + 0.006 * fill + 0.050 * sheen * (0.25 + key)
    v = v * np.clip(1 + 0.20 * g + 0.10 * big, 0.45, 1.8)
    return (v[..., None] * np.array([0.97, 0.98, 1.04], np.float32)).astype(np.float32)


def tilt(ay, ax):
    """A normal leaning ay up the screen and ax to the right, in radians."""
    n = np.stack([np.sin(ax) * np.cos(ay), -np.sin(ay), np.cos(ay) * np.cos(ax)], -1)
    return norm(n.astype(np.float32))


def suede2(c, n, seed=5):
    """Black Alcantara: short nap, brushed patches, a velvet sheen where it turns away, no gloss."""
    rng = np.random.default_rng(seed)
    f = rng.normal(0, 1, c.X.shape).astype(np.float32)
    nap = gaussian_filter(f, (0.9 * SS, 0.35 * SS)); nap /= nap.std()
    big = gaussian_filter(rng.normal(0, 1, c.X.shape).astype(np.float32), (7 * SS, 16 * SS)); big /= big.std()
    key = np.clip((n * direction(115, 46)).sum(-1), 0, 1)
    fill = np.clip((n * direction(58, 28)).sum(-1), 0, 1)
    sheen = np.clip(1 - n[..., 2], 0, 1) ** 1.3
    v = 0.0035 + 0.026 * key ** 1.6 + 0.007 * fill + 0.095 * sheen * (0.2 + key)
    v = v * np.clip(1 + 0.26 * nap + 0.16 * big, 0.35, 2.0)
    return (v[..., None] * np.array([0.96, 0.98, 1.05], np.float32)).astype(np.float32)


def shell_materials(c, n, tow=12.0, gloss=1.0, turn=0.0, joint=-12.0):
    """Carbon above the joint, Alcantara cheeks and sill below it, a satin trim in the joint."""
    out = carbon(c, n, tow, gloss, turn)
    ax = np.abs(c.X)
    line = joint + 0.10 * np.maximum(ax - 640, 0)
    # the cheek is a padded roll: it turns towards the opening and away at the outer edge
    m = aa(line + 3.2 - c.Y)
    trim_on = smooth(600, 625, ax)
    s = suede2(c, n)
    out = out * (1 - m[..., None]) + s * m[..., None]
    t = c.Y - line
    trim = aa(np.abs(t - 1.6) - 1.7) * trim_on
    ny = np.clip((t - 1.6) / 1.7, -1, 1) * 0.8
    nt = norm(np.stack([n[..., 0], n[..., 1] + ny, n[..., 2]], -1).astype(np.float32))
    tr = knee(reflect_env(nt, 0.22)[..., None] * ALU * 0.9, 0.12, 0.35)
    groove = trim_on * (np.exp(-((t + 1.4) / 1.0) ** 2) + np.exp(-((t - 4.6) / 1.2) ** 2))
    out = out * (1 - 0.8 * np.clip(groove, 0, 1))[..., None]
    return out * (1 - trim[..., None]) + tr * trim[..., None]


def unit(c):
    """The 720S's folding driver display for the hood view: a glossy carbon shell with the slim
    window in its brow and the full display below. 1460 x 400, origin at the envelope centre."""
    top_y = lambda x: -199.0 + 46 * abs(x / 610) ** 2.5
    X0 = np.linspace(-600, 600, 61)
    out = rounded([(-655, 199), (-716, 92), (-728, -6), (-692, -96)] + [(x, top_y(x)) for x in X0] + [(692, -96), (728, -6), (716, 92), (655, 199)],
                  [22, 90, 110, 130] + [60] * 61 + [130, 110, 90, 22])
    cov, d = outline_mask(c, out)
    xs = np.array([p_[0] for p_ in out if p_[1] < 40]); ys_ = np.array([p_[1] for p_ in out if p_[1] < 40])
    o = np.argsort(xs)
    ytop = np.interp(c.X[0], xs[o], ys_[o]).astype(np.float32)[None, :] * np.ones_like(c.Y)
    ax = np.abs(c.X)
    # the slim window and the main opening
    wt = lambda x: -164 + 20 * (x / 600) ** 2.4
    wb = lambda x: -84 - 3 * (x / 580) ** 2
    X = np.linspace(-588, 588, 61)
    win = rounded([(-612, -130)] + [(x, wt(abs(x))) for x in X] + [(612, -130)] + [(584, -87), (0, -84), (-584, -87)], [8] + [30] * 61 + [8, 16, 900, 16])
    opening = rounded([(-606, 186), (-660, 86), (-668, 6), (-640, -30), (0, -44), (640, -30), (668, 6), (660, 86), (606, 186)],
                      [12, 80, 60, 46, 1500, 46, 60, 80, 12])
    wc, wd = outline_mask(c, win)
    oc, od = outline_mask(c, opening)
    c.shade(gaussian_filter(cov, 8 * SS), 0.5)
    # how the shell leans: brow rolls back at the top, a chin under the window, the sides turn away
    up = np.clip((c.Y - ytop) / 40.0, 0, 1)
    brow = 1.25 * (1 - up) ** 1.25 + 0.06
    chin = np.clip((c.Y + 84) / 42.0, 0, 1)
    chin_t = 0.62 - 1.35 * chin ** 1.1
    below = np.clip((c.Y + 42) / 240.0, 0, 1)
    side_t = 0.10 - 0.55 * below
    ay = np.where(c.Y < -84, brow, np.where(c.Y < -42, chin_t, side_t))
    ay = gaussian_filter(ay.astype(np.float32), 2.0 * SS)
    axx = np.sign(c.X) * (0.95 * smooth(560, 735, ax) ** 1.1)
    # both openings roll in, and the outer edge rolls away
    n = tilt(ay, axx)
    edge_out = np.clip(1 + d / 9.0, 0, 1)
    gy, gx = np.gradient(gaussian_filter(d, 1.0 * SS), 1.0 / SS)
    n[..., 0] += gx * edge_out ** 2 * 1.4
    n[..., 1] += gy * edge_out ** 2 * 1.4
    n = norm(n)
    cb = knee(shell_materials(c, n, turn=0.16), 0.12, 0.35)
    c.over(cb, cov)
    # window: polished lip, chamfered satin wall, black glass
    def aperture(dist, cv, lip_w, wall_w, lip_gain, wall_gain):
        dist = gaussian_filter(dist, 1.1 * SS)
        gy_, gx_ = np.gradient(dist, 1.0 / SS)
        q = (dist + lip_w) / lip_w  # 0 inner .. 1 outer
        lean = np.clip(q, 0, 1.0) * 2 - 1
        nl = norm(np.stack([gx_ * lean * 1.1, gy_ * lean * 1.1, np.ones_like(gx_)], -1).astype(np.float32))
        lp = aa(dist) * aa(-lip_w - dist)
        c.shade(np.clip(1 - np.maximum(dist, 0) / 4.0, 0, 1) * (dist > 0), 0.55)
        c.over(knee(reflect_env(nl, 0.12)[..., None] * ALU * lip_gain, 0.12, 0.35), lp * cov)
        inner = aa(dist + lip_w)
        depth = np.clip((-lip_w - dist) / wall_w, 0, 1)
        nw = norm(np.stack([-gx_ * 1.0, -gy_ * 1.0, np.ones_like(gx_)], -1).astype(np.float32))
        lv = 0.0012 + wall_gain * reflect_env(nw, 0.34) * (1 - depth) ** 1.3 * (depth < 1)
        c.over(lv[..., None] * np.array([0.95, 0.98, 1.04], np.float32), inner)
    aperture(wd, wc, 3.4, 11.0, 0.85, 0.060)
    aperture(od, oc, 3.4, 8.0, 0.75, 0.045)
    return c
