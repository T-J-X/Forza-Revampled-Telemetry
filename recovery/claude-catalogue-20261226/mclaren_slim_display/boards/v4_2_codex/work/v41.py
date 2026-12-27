"""Board v4.1: the cockpit redrawn after orch-supercar's five points and the 5x crops of photo 09."""
import os, sys, time
import numpy as np
from hw import *
from parts import *
import hw, compose
from compose import Svg, lay, logo, STATES, tyre_color, INK, MID, LOW, LBL, ORANGE_S, GREEN_S, RED_S, CAP

OUT = os.path.join(os.path.dirname(os.path.dirname(os.path.abspath(__file__))), 'draft')
GEAR_C = '#FF8D18'
WIDE = 0.100   # stroke of the emboldened Michroma, in cap heights


def wide(g, x, y, s, cap, fill, sx=1.0, bold=WIDE, anchor='middle', ls=0.0, op=1.0):
    """The display's wide squared face: Michroma with its stem brought to the real 0.22 of the cap."""
    k = cap / (1 + bold)          # the stroke adds bold/2 on each side
    g.t(x, y, s, 'Michroma', 400, k, fill, sx=sx, bold=k * bold, anchor=anchor, ls=ls, op=op)


def scale(s):
    compose.use(s)
    return lambda v: v / compose.FULL * 270.0


# ---------------------------------------------------------------- the ring

RIM_A = np.array([12, 24, 45, 60, 75, 90, 105, 120, 135, 150, 165, 180, 195, 210, 225, 245, 270], np.float32)
RIM_L = np.array([.20, .30, .36, .44, .60, .66, .80, .91, .97, .95, .96, .86, .84, .74, .66, .60, .56], np.float32)


def rim(c, cx, cy, R, st, level=0.74, a0=0.0, a1=270.0):
    """The white rim line: a thin polished lip, brightest at the top; red grows outside it from the shift point."""
    c = c.crop(cx - R * 1.03, cy - R * 1.03, cx + R * 1.03, cy + R * 1.03)
    r, a, ux, uy = polar(c, cx, cy)
    u = (r / R - 0.9735) / (1.0065 - 0.9735)
    px = 0.033 * R
    soft = 0.55 / px
    on = np.clip((u + soft) / (2 * soft), 0, 1) * np.clip((1 - u + soft) / (2 * soft), 0, 1) * arc_mask(r, a, a0, a1)
    core = 1 - smooth(0.56, 0.80, u)
    white = (0.16 + 0.84 * core) * (0.80 + 0.20 * np.exp(-((u - 0.32) / 0.22) ** 2))
    g = np.interp(a, RIM_A, RIM_L).astype(np.float32)
    sh = 270.0 if st.get('nocue') else st['shift']
    f = smooth(sh - 1.0, sh + 1.0, a)
    # the red starts at the outer edge and takes the whole line towards the end of the scale
    edge = 0.52 - 0.42 * smooth(sh, 270, a)
    red = f * smooth(edge - 0.08, edge + 0.08, u)
    due = st['sector'] != 'off'
    hot = 1.0 if due else 0.60
    if due:  # at the shift the whole end of the rim is red
        edge = np.where(a > sh, -0.2, edge)
    col = (white * g * level)[..., None] * np.array([1.0, 0.975, 0.985], np.float32)
    rl = (np.array([1.0, 0.060, 0.040], np.float32) if due else np.array([0.95, 0.040, 0.034], np.float32)) * hot * (0.70 + 0.30 * np.exp(-((u - 0.62) / 0.30) ** 2))[..., None]
    c.shade(np.clip(1 - np.abs(u - 0.5) / 0.9, 0, 1) * arc_mask(r, a, a0, a1), 0.7)
    c.over(col * (1 - red)[..., None] + rl * red[..., None], on)


def ring_light(c, cx, cy, R, st, level=1.0, quiet=False):
    """The orange band: whole at every rpm, 0.20 ahead of the needle and 0.45 behind it (Lead · Design, 07:50),
    all of it full at the shift, 60 % on the limiter; the dark inner band, and the swell that fills it from stage 1."""
    c = c.crop(cx - R, cy - R, cx + R, cy + R)
    r, a, ux, uy = polar(c, cx, cy)
    q = r / R
    pr = lambda e0, e1: aa((q - e1) * R) * aa((e0 - q) * R)
    span = arc_mask(r, a, 0, 270)
    nd, a1, ash, alim = st['deg'], st['stage1'], st['shift'], st['limit']
    if st.get('nocue') or quiet:
        a1 = ash = alim = 270.0
    lit = arc_mask(r, a, 0, max(nd, 0.01))
    steady, lim = st['sector'] != 'off' and not quiet, st.get('on_limiter', False) and not quiet
    dimmed = 0.60 if lim else 1.0
    b = pr(0.915, 0.971) * span
    cr = np.exp(-(((q - 0.943) / 0.0235) ** 4))
    # linear light: the car's band is (252,130,36), 0.37; ours is 0.20 ahead of the needle and 0.45 behind it
    ahead_c = np.array([0.524, 0.116, 0.0060], np.float32)
    live_c = np.array([1.0, 0.318, 0.045], np.float32)
    on = np.ones_like(lit) if steady else lit
    if quiet:
        on = np.zeros_like(lit)
    e = (ahead_c[None, None] * (1 - on)[..., None] + live_c[None, None] * on[..., None]) * (b * (0.86 + 0.14 * cr) * 1.03 * level * dimmed)[..., None]
    # the inner band: dark brown, warmer near the needle
    inner = pr(0.844, 0.915) * span
    near = np.where(a <= nd, np.exp(-(nd - a) / 46.0), np.exp(-(a - nd) / 30.0)) if not quiet else 0 * a
    e += (inner * (0.030 + 0.055 * near) * dimmed)[..., None] * np.array([1.0, 0.13, 0.03], np.float32)
    # the swell: from stage 1 the band grows inwards over the brown one, red-orange towards the shift point
    w = 0.071 * np.clip((a - a1) / max(ash - a1, 1e-3), 0, 1)
    seg = arc_mask(r, a, a1, ash) * span
    sw = aa((q - 0.9155) * R) * aa((0.915 - w - q) * R) * seg
    heat = smooth(st['stage3'] - 8, ash, a)[..., None]
    hot = live_c * (1 - heat) + np.array([1.0, 0.115, 0.012], np.float32) * heat
    e += (sw * lit * (0.62 + 0.38 * smooth(0.844, 0.905, q)) * dimmed)[..., None] * hot
    e = e * (1 - (seg * lit)[..., None] * heat * np.array([0.0, 0.42, 0.5], np.float32))
    c.add(e)


def lamp(c, cx, cy, R, st, strobe):
    """The shift lamp: a glass block on the red rim that ends at the limiter."""
    if st.get('nocue') or st.get('calm'):
        return
    c = c.crop(cx, cy - R * 1.12, cx + R * 1.12, cy + R * 0.2)
    r, a, ux, uy = polar(c, cx, cy)
    al, ae = st['lamp'], st['limit']
    k = R / 260.0
    ro, ri = R * 1.0065 + k * 19.0, R * 1.0065 + k * 3.4
    if R == 252.0:  # compact only, 15.4 px radial clearance before AA
        ri += 7
        ro += 7
        al = ae - (ae - al) * (ro - 7) / ro
    def cell(ins):
        i = ins / np.maximum(r, 1) * 180 / np.pi
        return aa(r - (ro - ins)) * aa(ri + ins - r) * arc_mask(r, a, al + i, ae - i)
    full, core = cell(0.0), cell(1.6 * k)
    c.shade(full, 1.0)
    on = st.get('on_limiter') and strobe
    if on:
        c.add(np.array([1.0, 0.93, 0.80], np.float32)[None, None] * full[..., None] * 0.98)
    else:
        c.add(RED[None, None] * ((full - core).clip(0) * 0.50)[..., None])
        c.add(RED[None, None] * (core * 0.085 * (0.5 + 0.5 * smooth(ri, ro, r)))[..., None])


def wedge41(c, cx, cy, R, deg, red, level=0.50):
    """The hour marker as drawn on the car: black, with a light outline and rounded corners."""
    ro, ri, wo, wi = 0.9725 * R, 0.838 * R, 0.0235 * R, 0.0125 * R
    P = lambda g: rounded([tuple(np.add((cx, cy), rot(*p, deg))) for p in
                           [(ro - g, -(wo - g)), (ro - g, wo - g), (ri + g, wi - g * 0.9), (ri + g, -(wi - g * 0.9))]], 0.009 * R, 5)
    e = max(1.3, 0.0072 * R)
    c = c.around(P(0), 6)
    o, _ = outline_mask(c, P(0)); i, _ = outline_mask(c, P(e))
    tint = np.array([1.0, 0.97, 0.94], np.float32) * level if not red else np.array([0.90, 0.035, 0.025], np.float32) * 0.85
    c.shade(gaussian_filter(o, 1.2 * SS), 0.6)
    c.over(np.broadcast_to(tint, c.rgb.shape), o)
    c.over(np.full(c.rgb.shape, 0.0016, np.float32), i)


def notch41(c, cx, cy, R, deg, tone):
    """The 500 rpm mark: a small orange tooth that points inwards from the band."""
    ro, ri, w = 0.917 * R, 0.889 * R, 0.0185 * R
    pts = [tuple(np.add((cx, cy), rot(*p, deg))) for p in [(ro, -w), (ro, w), (ri, 0.0)]]
    c = c.around(pts, 4)
    m, _ = poly_mask(c, pts)
    c.over(np.broadcast_to(np.asarray(tone, np.float32), c.rgb.shape), m)


def ring41(c, cx, cy, R, s, strobe=True, wake_in=0.54, calm=False, level=1.0, marks=True):
    st = compose.scale_state(s, strobe)
    st['on_limiter'] = bool(s.get('limiter'))
    if s.get('limiter'):
        st['sector'] = 'on'
    if calm:
        st.update(sector='off', calm=True)
    d = lambda v: v / compose.FULL * 270.0
    st['deg'] = max(st['deg'], 14.0)
    ring_light(c, cx, cy, R, st, level, quiet=calm)
    if not calm:
        wake41(c, cx, cy, R, st, wake_in)
    n = int(round(compose.FULL / compose.STEP))
    if marks:
        for i in range(n):
            dg = d((i + 0.5) * compose.STEP)
            inside = st['stage1'] < dg < st['shift'] and dg < st['deg'] and not calm
            if not inside:
                on = (dg < st['deg'] or st['sector'] != 'off') and not calm
                notch41(c, cx, cy, R, dg, np.array([1.0, 0.318, 0.045] if on else [0.524, 0.116, 0.006]) * (0.6 if st['on_limiter'] and not calm else 1.0) * level)
        for i in range(1, n + 1):
            v = compose.STEP * i
            wedge41(c, cx, cy, R, d(v), v > compose.SHIFT and not calm and not st.get('nocue'))
    rim(c, cx, cy, R, st)
    lamp(c, cx, cy, R, st, strobe)
    return st


def tab(c, g, cx, cy, R, text, cap=None, foot=1.012):
    """The START/STOP tab's place: it covers the end of the ring; it holds the car's driven axle."""
    k = R
    pts = [(-0.2245 * k, foot * k), (-0.184 * k, 0.700 * k), (0.184 * k, 0.700 * k), (0.2245 * k, foot * k)]
    P = rounded([(cx + x, cy + y) for x, y in pts], [0.5, 0.034 * k, 0.034 * k, 0.5], 8)
    v = c.crop(cx - 0.30 * k, cy + 0.60 * k, cx + 0.30 * k, cy + 1.05 * k)
    m, d = outline_mask(v, P)
    v.shade(np.clip(1 - np.maximum(d, 0) / (0.014 * k), 0, 1), 1.0)
    v.over(np.full(v.rgb.shape, 0.0012, np.float32), m)
    line = aa(np.abs(d + 1.2) - 1.25 * max(1, k / 260)) * smooth(foot * k, (foot - 0.10) * k, v.Y - cy)
    v.add(ORANGE[None, None] * (line * 0.92)[..., None])
    wide(g, cx, cy + 0.822 * k, text, cap or 0.066 * k, '#FF9650', sx=1.0, bold=0.11, ls=0.6)


def ring_text(g, cx, cy, R, s, cap=None, rr=0.742):
    n = int(round(compose.FULL / compose.STEP))
    cap = cap or 0.119 * R
    for i in range(1, n * 5):
        if i % 5 == 0:
            continue
        dg = i * compose.STEP / 5 / compose.FULL * 270
        if dg < 15:
            continue
        (x0, y0), (x1, y1) = rot(0.69 * R, 0, dg), rot(0.80 * R, 0, dg)
        near = 0 <= s['rpm'] / compose.FULL * 270 - dg < 26
        g.raw(f'<line x1="{cx + x0:.2f}" y1="{cy + y0:.2f}" x2="{cx + x1:.2f}" y2="{cy + y1:.2f}" stroke="{"#FFB46A" if near else "#2C2A31"}" stroke-opacity="{0.55 if near else 1}" stroke-width="{0.0062 * R:.2f}"/>')
    for i in range(1, n + 1):
        v = compose.STEP * i
        x, y = rot(rr * R, 0, v / compose.FULL * 270)
        if v >= 10000:   # two digits: keep the outer edge where one digit has it
            x -= np.sign(x) * 0.42 * cap * min(1.0, abs(x) / (0.6 * R))
        near = abs(v - s['rpm']) < compose.STEP / 2
        red = v > compose.SHIFT and not s.get('nocue')
        fill = ('#FF4A3A' if near else '#F8665A') if red else ('#FFFFFF' if near else ('#BDBBC2' if cap >= 42 else '#9E99A3'))
        c2 = cap * (0.86 if compose.FULL > 10000 else 1)
        wide(g, cx + x, cy + y, f'{v / 1000:.0f}', c2, fill, sx=0.97, bold=0.14 if red else 0.075)


def needle41(c, cx, cy, R, deg, tip=0.43, tail=0.985):
    """The white spear of the car: a ridge down its back, one side a shade darker, a black hairline round it."""
    pts = [(tip * R, 0.0), (0.845 * R, 0.0425 * R), (0.90 * R, 0.040 * R), (tail * R, 0.012 * R), (tail * R, -0.012 * R), (0.90 * R, -0.040 * R), (0.845 * R, -0.0425 * R)]
    place = lambda ps: [tuple(np.add((cx, cy), rot(*p, deg))) for p in ps]
    c = c.around(place(pts), 0.09 * R + 6)
    full, d = poly_mask(c, place(pts))
    s_m, _ = poly_mask(c, [(x + 0.014 * R, y + 0.022 * R) for x, y in place(pts)])
    c.shade(gaussian_filter(s_m, 0.012 * R * SS), 0.75)
    c.shade(np.clip(1 - np.maximum(d, 0) / 2.0, 0, 1), 0.9)
    dx, dy = c.X - cx, c.Y - cy
    a = np.radians(deg)
    side = dx * -np.cos(a) + dy * -np.sin(a)
    # the light comes from above left: the side that faces it is the brighter one
    face = np.array([-np.cos(a), -np.sin(a)]) @ np.array([-0.55, -0.83])
    hi, lo = 0.90, 0.60
    l1, l0 = (hi, lo) if face > 0 else (lo, hi)
    m = smooth(-0.7, 0.7, side)
    lum = l0 * (1 - m) + l1 * m + 0.10 * np.exp(-(side / 0.9) ** 2)
    c.over(np.clip(lum, 0, 0.95)[..., None] * np.array([1.0, 0.985, 0.955], np.float32), full)


def wake41(c, cx, cy, R, st, inner=0.54, gain=0.62):
    """The light the needle drags behind it, strongest beside it and at the outer edge."""
    c = c.crop(cx - R, cy - R, cx + R, cy + R)
    r, a, _, _ = polar(c, cx, cy)
    d = st['deg'] - a
    d = np.where(d < 0, 999, d)
    back = np.clip(1 - d / 30.0, 0, 1) ** 1.35
    rr = r / R
    rad = smooth(inner, 0.86, rr) ** 1.15 * aa((rr - 0.838) * R)
    mix = np.clip(back * rad * 1.3, 0, 1)[..., None]
    c.add((ORANGE * (1 - 0.45 * mix) + ORANGE_HOT * 0.45 * mix) * (back * rad * gain)[..., None])


# ---------------------------------------------------------------- the panels

def gauge41(g, cx, cy, hh, bulge, frac, side, w, uid):
    """The gauge beside the car, as on the car: dark channel, white line on its outer edge, tapered ticks,
    a green fill along the inner half and a white blade across it at the value."""
    rad = (hh ** 2 + bulge ** 2) / (2 * bulge)
    ox = cx - side * (rad - bulge)
    ang = np.arcsin(hh / rad)
    def pt(t, dr=0.0):
        a = ang * (1 - 2 * t)
        return ox + side * (rad + dr) * np.cos(a), cy + (rad + dr) * np.sin(a)
    def arc(t0, t1, dr):
        (x0, y0), (x1, y1) = pt(t0, dr), pt(t1, dr)
        return f'M{x0:.2f} {y0:.2f}A{rad + dr:.2f} {rad + dr:.2f} 0 0 {0 if side > 0 else 1} {x1:.2f} {y1:.2f}'
    def blade(t, dr0, dr1, h0, h1, fill, extra=''):
        (x0, y0), (x1, y1) = pt(t, dr0), pt(t, dr1)
        dx, dy = x1 - x0, y1 - y0
        L = np.hypot(dx, dy); nx, ny = -dy / L, dx / L
        g.raw(f'<path d="M{x0 + nx * h0:.2f} {y0 + ny * h0:.2f}L{x1 + nx * h1:.2f} {y1 + ny * h1:.2f}L{x1 - nx * h1:.2f} {y1 - ny * h1:.2f}L{x0 - nx * h0:.2f} {y0 - ny * h0:.2f}Z" fill="{fill}" stroke-linejoin="round" {extra}/>')
    f = min(max(frac, 0.0), 1.0)
    g.raw(f'<path d="{arc(0, 1, 0)}" fill="none" stroke="#1B1920" stroke-width="{w}"/>')
    if f > 0.004:
        (_, yb), (_, yt) = pt(0), pt(f)
        g.defs.append(f'<linearGradient id="gg{uid}" gradientUnits="userSpaceOnUse" x1="0" y1="{yb:.1f}" x2="0" y2="{min(yt, yb - 1):.1f}"><stop offset="0" stop-color="#1E6A1C"/><stop offset="0.35" stop-color="#2F9E2A"/><stop offset="1" stop-color="#55CC43"/></linearGradient>')
        t0, t1, ro_, ri_ = 0.004, max(0.006, f), w * 0.05, -w * 0.47
        (xa, ya), (xb, yb_) = pt(t0, ro_), pt(t1, ro_); (xc, yc), (xd, yd) = pt(t1, ri_), pt(t0, ri_)
        sw_ = 0 if side > 0 else 1
        g.raw(f'<path d="M{xa:.2f} {ya:.2f}A{rad + ro_:.2f} {rad + ro_:.2f} 0 0 {sw_} {xb:.2f} {yb_:.2f}L{xc:.2f} {yc:.2f}A{rad + ri_:.2f} {rad + ri_:.2f} 0 0 {1 - sw_} {xd:.2f} {yd:.2f}Z" fill="url(#gg{uid})"/>')
    g.raw(f'<path d="{arc(0, 1, w / 2 - 0.8)}" fill="none" stroke="#D9D6DC" stroke-width="1.9"/>')
    for i in range(1, 8):
        t = i / 8
        if i % 2:
            blade(t, w / 2 - 1, w * 0.08, 0.9, 0.7, '#B9B6BE')
        else:
            blade(t, w / 2 + 1, -w * 0.42, 1.5, 0.35, '#DAD8DC')
    for t in (0.0, 1.0):
        blade(t, w / 2 + 1, -w / 2 - 1, 2.1, 0.7, '#F0EEF2')
    blade(f, w / 2 + 4.6, -w / 2 - 10.0, 5.0, 3.6, '#000')
    blade(f, w / 2 + 3.0, -w / 2 - 8.2, 2.6, 1.1, '#FFFFFF')


def pedals41(g, x, y, w, h, thr, brk):
    """The fuel bar's place: throttle in green from the left, brake in red from the right."""
    sl = h * 0.16
    seg = w / 4
    g.raw(f'<path d="M{x + sl} {y - h / 2}H{x + w + sl}L{x + w - sl} {y + h / 2}H{x - sl}Z" fill="#1B1920" stroke="#83868C" stroke-width="2.4"/>')
    if thr == 0 and brk == 0:
        for origin in (x, x+w):
            g.raw(f'<path d="M{origin + sl} {y - h * .55}L{origin - sl} {y + h * .55}" fill="none" stroke="#F4F5F6" stroke-width="12" stroke-linecap="round"/>')
    for uid, (f, a, b, c0, c1) in enumerate(((thr, x, x + w * thr, '#6BE057', '#3DBB36'), (brk, x + w * (1 - brk), x + w, '#FF7E6C', '#E8452F'))):
        if f <= 0.01:
            continue
        g.defs.append(f'<linearGradient id="pd{uid}" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="{c0}"/><stop offset="1" stop-color="{c1}"/></linearGradient>')
        g.raw(f'<path d="M{a + sl:.2f} {y - h * 0.42}H{b + sl:.2f}L{b - sl:.2f} {y + h * 0.42}H{a - sl:.2f}Z" fill="url(#pd{uid})"/>')
    for i in range(1, 4):
        X = x + seg * i
        g.raw(f'<path d="M{X + sl} {y - h / 2 - 0.5}L{X - sl} {y + h / 2 + 0.5}" stroke="#000" stroke-width="3.2"/><path d="M{X + sl * 0.4} {y + h * 0.18}L{X - sl} {y + h / 2 + 1.5}" stroke="#DAD8DC" stroke-width="4.7"/>')
    for X in (x, x + w):
        g.raw(f'<path d="M{X + sl} {y - h * 0.62}L{X - sl} {y + h * 0.62}" stroke="#DAD8DC" stroke-width="3.2"/>')
    for f, X in ((thr, x + w * thr), (brk, x + w * (1 - brk))):
        if f > 0.01:
            g.raw(f'<path d="M{X + sl * 1.9} {y - h * 0.86}L{X - sl * 1.9} {y + h * 0.86}" stroke="#000" stroke-width="7.5"/><path d="M{X + sl * 1.9} {y - h * 0.84}L{X - sl * 1.9} {y + h * 0.84}" stroke="#FFF" stroke-width="3.6" stroke-linecap="round"/>')


def fan(g, px, py, r0, r1, beta, peak, k=1.0, show_scale=True):
    """Our left panel: nine blades hinged at one pivot. They stack at zero and spread to the side the car
    slides to (Variable Drift Control has nine levels). The white blade points where the car travels."""
    P = lambda r, deg: (px + r * np.sin(np.radians(deg)), py - r * np.cos(np.radians(deg)))
    def arc(r, d0, d1):
        (x0, y0), (x1, y1) = P(r, d0), P(r, d1)
        return f'M{x0:.2f} {y0:.2f}A{r:.2f} {r:.2f} 0 0 1 {x1:.2f} {y1:.2f}'
    rs = r1 + 11 * k
    if show_scale:
        g.raw(f'<path d="{arc(rs - 5.5 * k, -46, 46)}" fill="none" stroke="#1B1920" stroke-width="{11 * k:.1f}"/>')
        g.raw(f'<path d="{arc(rs, -46, 46)}" fill="none" stroke="#D9D6DC" stroke-opacity="0.85" stroke-width="{1.8 * k:.2f}"/>')
        for t in range(-45, 46, 5):
            big = t % 15 == 0
            (x0, y0), (x1, y1) = P(rs, t), P(rs - (10.5 if big else 6) * k, t)
            g.raw(f'<line x1="{x0:.2f}" y1="{y0:.2f}" x2="{x1:.2f}" y2="{y1:.2f}" stroke="{"#DAD8DC" if big else "#8F8C95"}" stroke-width="{(2.2 if big else 1.4) * k:.2f}"/>')
    b = float(np.clip(beta, -60, 60))
    sg = 1 if b >= 0 else -1
    ht, hr = np.tan(np.radians(2.42)) * r1, max(2.2 * k, np.tan(np.radians(2.42)) * r0)
    g.defs.append(f'<linearGradient id="bl" gradientUnits="userSpaceOnUse" x1="0" y1="{-r0}" x2="0" y2="{-r1}"><stop offset="0" stop-color="#4A1B05"/><stop offset="0.45" stop-color="#B94A0B"/><stop offset="1" stop-color="#FF8D18"/></linearGradient>')
    body = f'M{-hr:.2f} {-r0:.2f}L{-ht:.2f} {-(r1 - 5 * k):.2f}L{-ht + 3 * k:.2f} {-r1:.2f}H{ht - 3 * k:.2f}L{ht:.2f} {-(r1 - 5 * k):.2f}L{hr:.2f} {-r0:.2f}Z'
    edge = f'M{sg * hr:.2f} {-r0:.2f}L{sg * ht:.2f} {-(r1 - 5 * k):.2f}L{sg * (ht - 3 * k):.2f} {-r1:.2f}'
    g.raw(f'<path d="{arc(r0 - 5 * k, -46, 46)}" fill="none" stroke="#6E6B74" stroke-width="{1.5 * k:.2f}"/>')
    # the fixed guard blade: the car's nose
    g.raw(f'<g transform="translate({px},{py})"><path d="{body}" fill="#0A0A0C" stroke="#8F8C95" stroke-width="{1.7 * k:.2f}" stroke-linejoin="round"/></g>')
    if abs(b) > 0.6:
        for i in range(1, 10):
            g.raw(f'<g transform="translate({px},{py}) rotate({b * i / 9:.3f})"><path d="{body}" fill="url(#bl)" stroke="#120601" stroke-width="{2.2 * k:.2f}" stroke-linejoin="round"/><path d="{edge}" fill="none" stroke="#FFC48A" stroke-width="{1.3 * k:.2f}"/></g>')
    # the leading blade: a white marker like the gauges'
    tip, root = r1 + 15 * k, r1 - 58 * k
    mk = lambda a, w0, w1: f'M{-w0:.2f} {-root:.2f}L{-w1:.2f} {-tip:.2f}H{w1:.2f}L{w0:.2f} {-root:.2f}Z'
    g.raw(f'<g transform="translate({px},{py}) rotate({b:.3f})"><path d="{mk(0, 2.2 * k, 5.2 * k)}" fill="#000"/><path d="{mk(0, 0.9 * k, 3.1 * k)}" fill="#FFFFFF"/></g>')
    if peak and abs(peak) > abs(b) + 2:
        (x0, y0), (x1, y1) = P(rs + 3 * k, peak), P(rs + 12 * k, peak - 2.0)
        (x2, y2) = P(rs + 12 * k, peak + 2.0)
        g.raw(f'<path d="M{x0:.2f} {y0:.2f}L{x1:.2f} {y1:.2f}L{x2:.2f} {y2:.2f}Z" fill="#FF8D18"/>')


def hairlines41(g, cx, cy, xo, xi, xe, y1, y2, dy, w, cut=None):
    compose.hairlines(g, cx, cy, xo, xi, xe, y1, y2, dy, w, cut=cut)


EXTRA = {  # drift angle, its best in this run, driven axle
    'idle': (0.0, 0.0), 'cruise': (3.0, 0.0), 'build': (1.0, 0.0), 'shift': (1.0, 0.0), 'limiter': (1.0, 0.0), 'brake': (-9.0, -14.0),
    'drift': (31.0, 36.0), 'early': (2.0, 0.0), 'f1': (1.0, 0.0), 'ev': (4.0, 0.0), 'diesel': (0.0, 0.0),
}
STATES.setdefault('drift', dict(rpm=6900, gear='3', mph=71, thr=0.78, brk=0.0, glat=0.98, glong=0.12, hp=598, bar=1.0, tyre=(86, 88, 101, 104), trip='3.2', lap='1:31.0', slip=31))


def left_gauge(s):
    """Boost on a car that has ever shown boost; torque (power over engine speed) on every other car."""
    if 'tq' in s:
        return f"{s['tq']}", s.get('tqunit', 'LB FT'), s['tq'] / s['tqmax']
    return f"{s['bar']:.1f}", 'BAR', s['bar'] / s.get('barmax', 1.5)


# the GT3 of the review set: no turbo, limiter 9,000
STATES.setdefault('na', dict(lim=9000.0, sh=8730.0, rpm=7600, gear='3', mph=84, thr=1.0, brk=0.0, glat=0.2, glong=0.5, hp=468, hpmax=502, bar=0.0, tq=323, tqmax=346, tyre=(82, 83, 88, 89), trip='3.7', lap='0:52.6'))
EXTRA['na'] = (2.0, 0.0)
# a big electric car: four-digit torque and power
STATES['ev'].update(tq=1016, tqmax=1740)


STATES['roam'] = dict(STATES['cruise'], lap=None, tyre=None)


def cockpit41(name, strobe=True, tag=None):
    """Every place below is the car's own, in ring radii (MEASURED.md)."""
    s = STATES[name]
    W, H = 1440, 560
    c = Canvas(-W // 2, -H // 2, W, H)
    R = 250.0
    scale(s)
    g = Svg(-W // 2, -H // 2, W, H)
    st = ring41(c, 0, 0, R, s, strobe)
    ring_text(g, 0, 0, R, s)
    tab(c, g, 0, 0, R, s.get('axle', 'RWD'))
    hairlines41(g, 0, 0, 2.52 * R, 1.22 * R, 0.955 * R, -0.60 * R, 0.566 * R, 0.13 * R, 3.1, cut=1.10 * R)
    wide(g, 0, 0.014 * R, s['gear'], 0.52 * R, '#FFFFFF' if s.get('shift') else GEAR_C, sx=0.887)
    wide(g, 0.634 * R, 0.435 * R, f"{s['mph']}", 0.20 * R, INK, sx=1.06, bold=0.15)
    wide(g, 0.634 * R, 0.606 * R, s.get('unit', 'MPH'), 0.068 * R, '#DAD8DC', sx=1.0, bold=0.16)
    wide(g, 0.925 * R, 0.158 * R, 'RPM', 16.5, '#DAD8DC', bold=0.15)
    # right panel
    cx, cy = 1.85 * R, -0.075 * R
    hh, gy, w = 0.385 * R, -0.08 * R, 0.084 * R
    gauge41(g, 1.385 * R, gy, hh, 0.066 * R, left_gauge(s)[2], -1, w, 1)
    gauge41(g, 2.315 * R, gy, hh, 0.066 * R, s['hp'] / s.get('hpmax', 800), 1, w, 2)
    vy, uy = -0.434 * R, -0.324 * R
    lv, lu, lf = left_gauge(s)
    g.t(1.247 * R, vy, lv, 'Saira' if '.' in lv else 'Saira Condensed', 700, 26, INK, anchor='end', bold=0.8)
    g.t(1.247 * R, uy, lu, 'Titillium Web', 600, 16.5, LBL, anchor='end', ls=0.5 if lu == 'BAR' else 0)
    g.t(2.462 * R, vy, f"{s['hp']}", 'Saira', 700, 25, INK, anchor='start')
    g.t(2.468 * R, uy, 'HP', 'Titillium Web', 600, 16.5, LBL, anchor='start', ls=0.5)
    pedals41(g, 1.40 * R, 0.462 * R, 0.86 * R, 20, s['thr'], s['brk'])
    g.t(1.265 * R, 0.462 * R, 'THR', 'Titillium Web', 600, 16.5, LBL, ls=0.6)
    g.t(2.405 * R, 0.462 * R, 'BRK', 'Titillium Web', 600, 16.5, LBL, ls=0.6)
    for i, (sx, sy) in enumerate(((-1, -1), (1, -1), (-1, 1), (1, 1))):
        X, Y = cx + sx * 0.312 * R, (-0.285 if sy < 0 else 0.135) * R
        if not s.get("tyre"): continue
        tt = f"{s['tyre'][i]}"
        g.t(X, Y, tt, 'Saira', 600, 24, INK)
        if sy < 0: g.t(X, cy, '°C', 'Titillium Web', 600, 16.5, '#DAD8DC', bold=1.2)
    g.t(1.94 * R, 0.79 * R, 'TRIP', 'Titillium Web', 600, 16.5, LBL, anchor='end')
    g.t(2.50 * R, 0.79 * R, f"{s['trip']} mi", 'Saira', 600, 24, INK, anchor='end')
    # left panel: the drift fan and the lap
    beta, peak = EXTRA.get(name, (0, 0))
    px, py = -1.80 * R, 0.40 * R
    fan(g, px, py, 0.235 * R, 0.80 * R, beta, peak)
    g.t(px + 5, py - 6, f'{abs(beta):.0f}°', 'Saira', 600, 26, INK)
    g.t(px, py + 23, 'DRIFT', 'Titillium Web', 600, 16.5, LBL, ls=1.0)
    if s['lap'] is not None:
        g.t(-2.31 * R, 0.285 * R, 'LAP', 'Titillium Web', 600, 16.5, LBL, ls=0.8)
        g.t(-2.31 * R, 0.40 * R, s['lap'], 'Saira', 600, 24, INK)
        g.t(-1.29 * R, 0.285 * R, 'BEST', 'Titillium Web', 600, 16.5, LBL, ls=0.8)
        g.t(-1.29 * R, 0.40 * R, '1:31.7', 'Saira', 600, 24, MID)
    if peak:
        g.t(-2.50 * R, 0.79 * R, f'{abs(peak):.0f}° MAX', 'Saira', 600, 24, MID, anchor='start')
    lay(c, g, 'c41_' + (tag or name), bloom=[(6, 0.015)])
    needle41(c, 0, 0, R, st['deg'])
    k = car(0.75 * R, brake=s['brk'] > 0.05)
    paste(c, k, cx, cy)
    t = Svg(-W // 2, -H // 2, W, H)
    for i, (sx, wy) in enumerate(((-1, -0.274), (1, -0.274), (-1, 0.150), (1, 0.150))):
        if not s.get("tyre"): continue
        x, y = cx + sx * 0.132 * R, wy * R
        t.raw(f'<rect x="{x - 8:.1f}" y="{y - 14.6:.1f}" width="16" height="29.2" rx="3" fill="#050506" stroke="#DAD8DC" stroke-width="2"/>'
              f'<rect x="{x - 4.6:.1f}" y="{y - 11.2:.1f}" width="9.2" height="22.4" rx="1.6" fill="{tyre_color(s["tyre"][i])}"/>')
    if s.get('tyre'): lay(c, t, 't41_' + (tag or name))
    logo(c, 1.32 * R, -0.965 * R, 1.13 * R, 0.30 * R)
    out = os.path.join(OUT, f'v41_cockpit_{tag or name}.png')
    save(out, down(c.rgb))
    return out


if __name__ == '__main__':
    kinds = dict(ck=cockpit41)
    for a in sys.argv[1:]:
        t0 = time.time()
        what, name = a.split(':')
        off = name == 'limiter_off'
        print(kinds[what]('limiter' if off else name, strobe=not off, tag=name + os.environ.get('SUFFIX', '')), f'{time.time() - t0:.0f} s', flush=True)
