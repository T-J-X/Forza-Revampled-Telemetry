"""Board v4.2, hood: the car's own Track screen, its slim strip, the fold between them and the ring that unrolls.

Everything here follows McLaren's film (research/references/film_1..5): one screen with a curved rev band and a
green, red and blue shift bar across its top; the folded head with the bar over a thin scale; the head tips
towards the driver at a steady rate; the ring opens into the band."""
import os, sys, time
from hw import *
from parts import *
import hw, compose, parts
from compose import Svg, lay, logo, STATES, tyre_color, INK, MID, LOW, LBL
from v41 import *
from v41h import brow, encode
from scipy.ndimage import map_coordinates

HERE = os.path.dirname(os.path.abspath(__file__))
OUT = os.path.join(HERE, '..', 'post_r0')
W, H = 1480, 412
O_BOT = 187.0
SEG = (('#0A2110', '#43C657'), ('#2A0C0A', '#FF5445'), ('#071A30', '#45A8FF'))   # shift bar: bed and lit, left to right
RAIL, RED_P, RED_L = '#CFCDD3', '#F6513F', '#FF6A58'


def lin(hexa): return np.array([decode(int(hexa[i:i + 2], 16) / 255.0) for i in (1, 3, 5)], np.float32)
def hx(rgb): return '#%02X%02X%02X' % tuple(int(round(float(np.clip(v, 0, 1)) * 255)) for v in encode(np.clip(np.asarray(rgb, np.float32), 0, 1)))
def dim(hexa, k): return hx(lin(hexa) * k)


# ------------------------------------------------------------------ the scale as one curve: ring at m = 0, band at m = 1

class Curve:
    def __init__(self, m=1.0, half=560.0, sag=26.0, top=-103.0, R0=150.0, top0=-138.0):
        rho1 = (half * half + sag * sag) / (2 * sag)
        k = (1 - m) / R0 + m / rho1
        self.rho, self.m = 1 / k, m
        self.top = (1 - m) * top0 + m * top
        # Keep both ends on the glass as the curvature changes. In particular
        # the red end never sweeps through the speed, even on the 90 ms frame.
        def angle(y):
            return np.arccos(np.clip(1 - (y - self.top) / self.rho, -1, 1))
        left = angle((1 - m)*162 + m*(top+sag))
        right = angle((1 - m)*12 + m*(top+sag))
        self.len = self.rho * (left + right)
        self.u0 = left / (left + right)

    def at(self, u, off=0.0):
        """Point at scale fraction u; off > 0 lies outside the curve (above the band)."""
        f = (u - self.u0) * self.len / self.rho
        r = self.rho + off
        return r * np.sin(f), self.top + self.rho - r * np.cos(f)

    def normal(self, u):
        f = (u - self.u0) * self.len / self.rho
        return np.sin(f), -np.cos(f)


def ribbon(cv, a, b, o0, o1, n=None):
    """Closed path between two offsets from u = a to u = b. o0 and o1 may be functions of u."""
    n = n or max(2, int(abs(b - a) * 160) + 2)
    us = np.linspace(a, b, n)
    f = lambda o: o if callable(o) else (lambda u: o)
    A = [cv.at(u, f(o0)(u)) for u in us]; B = [cv.at(u, f(o1)(u)) for u in us[::-1]]
    return 'M' + 'L'.join(f'{x:.2f} {y:.2f}' for x, y in A + B) + 'Z'


def band42(g, top, s, cv, strobe=True, marks=1.0, cap=19.0):
    """The rev band: two rails, a dark channel, the orange fill behind the blade and its wake, clips and numerals."""
    F, T, S, L = compose.FULL, compose.STEP, compose.SHIFT, compose.LIM
    due, lim, cue = bool(s.get('shift')), bool(s.get('limiter')), not s.get('nocue')
    m, U = cv.m, lambda v: v / F
    ur, ush, ulm = U(s['rpm']), U(S) if cue else 1.0, U(L) if cue else 1.0
    q = 0.60 if lim else 1.0
    live, bed = np.array([1.0, 0.318, 0.045]) * q, np.zeros(3)
    ring_bed = np.array([0.530, 0.119, 0.006])
    ahead = ring_bed * (1 - m) ** 2 + bed * (1 - (1 - m) ** 2)
    in_, out = -21.0 * m - 12.0 * (1 - m), -3.0
    g.raw(f'<path d="{ribbon(cv, 0, ulm if cue else 1.0, in_, out)}" fill="{hx(ahead)}"/>')
    # wake under the lower rail, tallest at the blade, as in the film
    n = 46
    back = lambda u: np.clip(1 - (ur - u) / 0.22, 0, 1)
    lo = lambda u: in_ - (3 + 12 * m) * back(u) ** 1.7 - 1.0
    for i in range(n):
        a, b = max(ur - 0.22, 0) + min(0.22, ur) * i / n, max(ur - 0.22, 0) + min(0.22, ur) * (i + 1) / n
        lv = back(b) ** 1.5
        g.raw(f'<path d="{ribbon(cv, a, min(b + 0.0010, ur), lo, in_ + 0.5, 4)}" fill="{hx(np.array([0.13, 0.033, 0.003]) * lv * q)}"/>')
    for i in range(n):
        a, b = ur * i / n, ur * (i + 1) / n
        k = 0.50 + 0.50 * (b / max(ur, 1e-3)) ** 1.5 if m > 0.5 else 1.0
        if due and cue: k = 1.0
        hot = np.clip((b - 0.90 * ush) / max(0.10 * ush, 1e-3), 0, 1) if cue else 0
        col = live * k * (1 - hot) + np.array([1.0, 0.16, 0.02]) * q * hot
        g.raw(f'<path d="{ribbon(cv, a, min(b + 0.0012, ur), in_, out, 3)}" fill="{hx(col)}"/>')
    # rails: white, red from the live shift point on
    end = 1.0 + 0.012 * m
    x0_, y0_ = cv.at(-0.020 * m, 0); x1_, y1_ = cv.at(0.03, 0)
    if m > 0.5:
        g.defs.append(f'<linearGradient id="rl{len(g.defs)}" gradientUnits="userSpaceOnUse" x1="{x0_:.1f}" y1="0" x2="{x1_:.1f}" y2="0"><stop offset="0" stop-color="{RAIL}" stop-opacity="0"/><stop offset="1" stop-color="{RAIL}"/></linearGradient>')
        rail = f'url(#rl{len(g.defs) - 1})'
    else:
        rail = RAIL
    g.raw(f'<path d="{ribbon(cv, -0.020 * m, ush, -2.4, 1.6)}" fill="{rail}"/>')
    if m > 0.3:
        g.raw(f'<path d="{ribbon(cv, -0.020 * m, ush, in_ - 1.6, in_ + 0.2)}" fill="#8E8B94" fill-opacity="{(m - .3) / .7:.2f}"/>')
    if cue:
        g.raw(f'<path d="{ribbon(cv, ush, end, -3.4 if due else -2.4, 2.6 if due else 1.6)}" fill="{"#FF3B2E" if due else "#D0392C"}"/>')
        if m > 0.3:
            g.raw(f'<path d="{ribbon(cv, ush, end, in_ - 1.6, in_ + 0.2)}" fill="#A32A20" fill-opacity="{(m - .3) / .7:.2f}"/>')
    n = int(round(F / T))
    for i in range(0, 2 * n + 1):
        v = i * T / 2; u = U(v); red = cue and v > S
        nx, ny = cv.normal(u); tx, ty = -ny, nx
        P = lambda a, o: (cv.at(u, o)[0] + tx * a, cv.at(u, o)[1] + ty * a)
        if i % 2:
            (xa, ya), (xb, yb) = P(0, in_ + 1), P(0, in_ + 8)
            g.raw(f'<line x1="{xa:.2f}" y1="{ya:.2f}" x2="{xb:.2f}" y2="{yb:.2f}" stroke="{"#7A2A22" if red else ("#342416" if ur>u else "#ACAAB1")}" stroke-width="2.3"/>')
            continue
        if i == 0 and m > 0.5: continue
        c_ = '#D8443A' if red else '#DEDBE1'
        hw_, o0, o1 = 4.2, in_ - 6 * m, 6.0 * m + 1.0
        pts = [P(-hw_, o0), P(-hw_, o1), P(hw_, o1), P(hw_, o0)]
        g.raw('<path d="M' + 'L'.join(f'{x:.2f} {y:.2f}' for x, y in pts) + f'Z" fill="#050506" fill-opacity="{0.55 * m:.2f}" stroke="{c_}" stroke-width="1.9" stroke-linejoin="round" stroke-opacity="{marks:.2f}"/>')
    # Composite both edges of the blade over the scale on the last layer.
    nx, ny = cv.normal(ur); tx, ty = -ny, nx
    def blade(e):
        lo = in_ - 4.0 - 22.0 * smooth(.75,1.,np.float32(m))
        P = [(-1.0, lo), (-7.8, -4.0), (-7.0, 16.0), (7.0, 16.0), (7.8, -4.0), (1.0, lo)]
        out_ = []
        for a, o in P:
            a = a + np.sign(a) * e; o = o + (e if o > 0 else (-e if o < -10 else 0))
            x, y = cv.at(ur, o)
            if m > .99 and o < -26: y = min(y,-25.0+e)
            out_.append((x + tx * a, y + ty * a))
        return 'M' + 'L'.join(f'{x:.2f} {y:.2f}' for x, y in out_) + 'Z'
    top.raw(f'<path d="{blade(2.1)}" fill="#000" stroke="#000" stroke-width="1" stroke-linejoin="round"/>')
    x_, y_ = cv.at(ur, 0)
    top.defs.append(f'<linearGradient id="bl{len(top.defs)}" gradientUnits="userSpaceOnUse" x1="{x_ - tx * 6:.1f}" y1="{y_ - ty * 6:.1f}" x2="{x_ + tx * 6:.1f}" y2="{y_ + ty * 6:.1f}"><stop offset="0" stop-color="#FFFFFF"/><stop offset="0.46" stop-color="#FFFFFF"/><stop offset="0.54" stop-color="#C9CACF"/><stop offset="1" stop-color="#D6D7DB"/></linearGradient>')
    top.raw(f'<path d="{blade(0)}" fill="url(#bl{len(top.defs) - 1})"/>')



    for i in range(0 if m < 0.5 else 1, n + 1):
        v = T * i; u = U(v); red = cue and v > S; near = abs(v - s['rpm']) < T / 2
        x, y = cv.at(u, in_ - 11 * m - 14 * (1 - m) - cap / 2)
        if m >= 0.5 and i == 0: continue
        if abs(u-ur)*cv.len < (30 if v >= 10000 else 19) and m > .85:
            wide(g, x, y, f'{v / 1000:.0f}', cap+4, '#000000', bold=0.32)
        wide(g, x, y, f'{v / 1000:.0f}', cap, ('#FF9883' if v >= 10000 else RED_L if due else RED_P) if red else '#DCDCDD', bold=0.15 if red else 0.10)

def shiftbar(g, top, s, x0, x1, y, h, strobe, op=1.0):
    """Three contiguous, equal sections. Only the end lamp can flash."""
    if op <= 0: return
    ratio = s['rpm'] / compose.SHIFT
    due, lim = bool(s.get('shift')), bool(s.get('limiter'))
    stage = [np.clip((ratio-.75)/.18,0,1), np.clip((ratio-.93)/.07,0,1), 0]
    if due or lim: stage = [1, 1, 1]
    grow = 0.0
    q = .60 if lim else 1.0
    w = (x1 - x0) / 3
    on = lim and strobe
    light = '#FFF9EB' if on else '#11161D'
    top.raw(f'<rect x="{x1+12}" y="{y}" width="26" height="{h}" rx="2.2" fill="{light}" opacity="{op}"/>')
    if s.get('nocue'): return
    gap = 1.5
    for i, (bed, lit) in enumerate(SEG):
        xa = x0 + w * i + gap / 2
        g.raw(f'<rect x="{xa:.2f}" y="{y - grow:.2f}" width="{w - gap:.2f}" height="{h + 2 * grow:.2f}" fill="{bed}" fill-opacity="{op}"/>')
        f = float(stage[i])
        if f > 0.001:
            # The folded panel has shorter blocks. Keep them solid like the film.
            paint = dim(('#45C85B', '#FF8270', '#5AB9FF')[i] if h == 18 else lit, .78 if lim and h == 18 and i == 1 else q)
            g.raw(f'<rect x="{xa:.2f}" y="{y - grow:.2f}" width="{(w - gap) * f:.2f}" height="{h + 2 * grow:.2f}" fill="{paint}" fill-opacity="{op}"/>')


# ------------------------------------------------------------------ the housing

def opening42():
    X = np.linspace(-600, 600, 61)
    return rounded([(-606, O_BOT), (-660, 86), (-672, -24), (-650, -112)] + [(x, -167 + 34 * (abs(x) / 600) ** 3.4) for x in X] + [(650, -112), (672, -24), (660, 86), (606, O_BOT)],
                   [12, 80, 70, 54] + [60] * 61 + [54, 70, 80, 12])


def outer42():
    X0 = np.linspace(-600, 600, 61)
    return rounded([(-655, 199), (-716, 92), (-728, -6), (-692, -96)] + [(x, -199 + brow(x)) for x in X0] + [(692, -96), (728, -6), (716, 92), (655, 199)],
                   [22, 90, 110, 130] + [60] * 61 + [130, 110, 90, 22])


def lip_and_well(c, cov, win, lip_w, wall_w, lip_gain, wall_gain):
    cv, dist = outline_mask(c, win)
    dist = gaussian_filter(dist, 1.1 * SS)
    gy_, gx_ = np.gradient(dist, 1.0 / SS)
    lean = np.clip((dist + lip_w) / lip_w, 0, 1.0) * 2 - 1
    nl = norm(np.stack([gx_ * lean * 1.1, gy_ * lean * 1.1, np.ones_like(gx_)], -1).astype(np.float32))
    c.shade(np.clip(1 - np.maximum(dist, 0) / 5.0, 0, 1) * (dist > 0), 0.55)
    c.over(knee(reflect_env(nl, 0.12)[..., None] * ALU * lip_gain, 0.12, 0.35), aa(dist) * aa(-lip_w - dist) * cov)
    depth = np.clip((-lip_w - dist) / wall_w, 0, 1)
    nw = norm(np.stack([-gx_, -gy_, np.ones_like(gx_)], -1).astype(np.float32))
    lv = wall_gain * reflect_env(nw, 0.34) * (1 - depth) ** 1.3 * (depth < 1)
    c.over(lv[..., None] * np.array([0.95, 0.98, 1.04], np.float32), aa(dist + lip_w))
    return dist


def shell42(c):
    cov, d = outline_mask(c, outer42())
    ytop = (-199 + brow(np.abs(c.X))).astype(np.float32)
    ax = np.abs(c.X)
    up = np.clip((c.Y - ytop) / 34.0, 0, 1)
    ay = np.where(up < 1, 1.25 * (1 - up) ** 1.25 + 0.06 - 0.55 * smooth(0.62, 1.0, up), 0.10 - 0.55 * np.clip((c.Y + 100) / 300.0, 0, 1))
    ay = gaussian_filter(ay.astype(np.float32), 2.0 * SS)
    n = tilt(ay, np.sign(c.X) * (0.95 * smooth(560, 735, ax) ** 1.1))
    edge = np.clip(1 + d / 9.0, 0, 1)
    gy, gx = np.gradient(gaussian_filter(d, 1.0 * SS), 1.0 / SS)
    n[..., 0] += gx * edge ** 2 * 1.4; n[..., 1] += gy * edge ** 2 * 1.4
    m = shell_materials(c, norm(n), tow=4.75, turn=0.16, joint=-12.0)
    c.over(knee(m, 0.12, 0.35), cov)
    lip_and_well(c, cov, opening42(), 3.4, 9.0, 0.80, 0.055)


def cached(name, draw):
    p = os.path.join(HERE, f'_{name}_{hw.SS}.npz')
    c = Canvas(-W // 2, -H // 2, W, H)
    if os.path.exists(p) and not os.environ.get('NOCACHE'):
        z = np.load(p); c.rgb[:], c.a[:] = z['rgb'], z['a']
    else:
        draw(c); np.savez(p, rgb=c.rgb, a=c.a)
    return c


# ------------------------------------------------------------------ the pictures on the two screens

def screen42(name, strobe=True, m=1.0, side=1.0, bar=1.0, tag=None, primary=True):
    """The full display's picture alone, on black. m: 0 ring, 1 band. side: level of the two side panels."""
    s = STATES[name]; scale(s)
    p = Canvas(-W // 2, -H // 2, W, H)
    g, top = Svg(-W // 2, -H // 2, W, H), Svg(-W // 2, -H // 2, W, H)
    cv = Curve(m)
    if bar > 0.01:
        shiftbar(g, top, s, -282, 282, -153, 22, strobe, op=bar)
    band42(g, top, s, cv, strobe, marks=bar if m < 1 else 1.0)
    k = m
    if primary:
        wide(g, -24 * k, 12 * (1 - k) + 38 * k, s['gear'], 104 * (1 - k) + 124 * k, '#FFFFFF' if s.get('shift') else GEAR_C, sx=0.887)
        wide(g, 186 * (1 - k) + 132 * k, 118 * (1 - k) + 113 * k, f"{s['mph']}", 50 * (1 - k) + 48 * k, INK, sx=1.0, bold=0.135, ls=3*k)
        wide(g, 186 * (1 - k) + 132 * k, 160 * (1 - k) + 158 * k, s.get('unit', 'MPH'), 15, '#DAD8DC', bold=0.16)
    if primary: logo(p, 338, -144, 202, 36, level=.735)
    if side > 0.01:
        q = Svg(-W // 2, -H // 2, W, H)
        compose.ORANGE_S = "#BC6620"
        hairlines41(q, 0, 0, 592, 214, 150, -12, 164, 24, 2.0, cut=304)
        x0, gy = 446, 72
        hh, w = 64, 15.5
        gauge41(q, x0 - 104, gy, hh, 12, left_gauge(s)[2], -1, w, 1)
        gauge41(q, x0 + 104, gy, hh, 12, s['hp'] / s.get('hpmax', 800), 1, w, 2)
        lv, lu, lf = left_gauge(s)
        q.t(x0 - 134, 30, lv, 'Saira', 600, 22, INK, anchor='end')
        q.t(x0 - 134, 55, lu, 'Titillium Web', 600, 15, LBL, anchor='end', ls=0.5)
        q.t(x0 + 135, 30, f"{s['hp']}", 'Saira', 600, 22, INK, anchor='start')
        q.t(x0 + 136, 55, 'HP', 'Titillium Web', 600, 14, LBL, anchor='start', ls=0.5)
        for i, (sx, sy) in enumerate(((-1, -1), (1, -1), (-1, 1), (1, 1))):
            if not s.get('tyre'): continue
            q.t(x0 + sx * 62, gy + sy * 34 + 1, f"{s['tyre'][i]}", 'Saira', 600, 19.5, INK)
        for sx in (-1, 1):
            if not s.get('tyre'): continue
            q.t(x0 + sx * 62, gy + 1, '°C', 'Titillium Web', 600, 15, LBL)
        beta, peak = EXTRA.get(name, (0, 0))
        px, py = -452, 120
        fan_start = len(q.body)
        fan(q, px, py, 36, 106, beta, peak, k=0.86)
        for idx in range(fan_start,len(q.body)):
            q.body[idx] = q.body[idx].replace('#D9D6DC','#797779').replace('#DAD8DC','#797779').replace('#8F8C95','#686970')
        q.t(px + 4, py - 1, f'{abs(beta):.0f}°', 'Saira', 600, 21, INK)
        q.t(px, py + 23, 'DRIFT', 'Titillium Web', 600, 15, LBL, ls=0.8)
        if s['lap'] is not None:
            q.t(-576, 94, 'LAP', 'Titillium Web', 600, 14, LBL, ls=0.8)
            q.t(-576, 121, s['lap'], 'Saira', 600, 22, INK)
            q.t(-316, 94, 'BEST', 'Titillium Web', 600, 14, LBL, ls=0.8)
            q.t(-316, 121, '1:31.7', 'Saira', 600, 19.5, MID)
        else:
            q.t(-576, 94, 'TRIP', 'Titillium Web', 600, 16.5, LBL, ls=0.8)
            q.t(-576, 121, s['trip']+' mi', 'Saira', 600, 24, INK)
            q.t(-316, 94, 'DRIVE', 'Titillium Web', 600, 16.5, LBL, ls=0.8)
            q.t(-316, 121, s.get('axle','RWD'), 'Saira', 600, 24, INK)
        z = Canvas(-W // 2, -H // 2, W, H)
        lay(z, q, 'h42q_' + (tag or name), bloom=[(5, 0.015)])
        paste(z, car(140, brake=s['brk'] > 0.05), x0, gy)
        t = Svg(-W // 2, -H // 2, W, H)
        for i, (sx, wy) in enumerate(((-1, -38), (1, -38), (-1, 43), (1, 43))):
            if not s.get('tyre'): continue
            x, y = x0 + sx * 25, gy + wy
            t.raw(f'<rect x="{x - 6.4}" y="{y - 11.6}" width="12.8" height="23.2" rx="2.6" fill="#050506" stroke="#DAD8DC" stroke-width="1.7"/>'
                  f'<rect x="{x - 3.8}" y="{y - 9}" width="7.6" height="18" rx="1.4" fill="{tyre_color(s["tyre"][i])}"/>')
        if s.get('tyre'): lay(z, t, 'h42w_' + (tag or name))
        p.rgb += z.rgb * side
    lay(p, g, 'h42_' + (tag or name), bloom=[(5, 0.015)])
    lay(p, top, 'h42t_' + (tag or name))
    return p


def hood42(name, strobe=True, tag=None, m=1.0, side=1.0, bar=1.0):
    c = cached('shell42c', shell42)
    a = c.a.copy()
    p = screen42(name, strobe, m, side, bar, tag)
    out = os.path.join(OUT, f'v42_hood_{tag or name}.png')
    save(out, down(c.rgb + p.rgb), down(a[..., None])[..., 0])
    return out


# ------------------------------------------------------------------ the folded head

GLASS_S = [(-592, 90), (-556, 166), (556, 166), (592, 90)]          # the glass: slanted ends, as in the film


def recess42():
    X = np.linspace(-560, 560, 61)
    return rounded([(-640, 124)] + [(x, 78 + 11 * (abs(x) / 560) ** 4) for x in X] + [(640, 124)] + [(560, 170), (0, 171), (-560, 170)], [5] + [60] * 61 + [5, 120, 900, 120])


def head42(c):
    top_y = lambda x: 56.0 + brow(x)
    X0 = np.linspace(-600, 600, 61)
    out = rounded([(-640, 199), (-716, 170), (-702, 128)] + [(x, top_y(x)) for x in X0] + [(702, 128), (716, 170), (640, 199)], [60, 40, 60] + [60] * 61 + [60, 40, 60])
    cov, d = outline_mask(c, out)
    ax = np.abs(c.X); ytop = top_y(np.abs(c.X)).astype(np.float32)
    up = np.clip((c.Y - ytop) / 30.0, 0, 1)
    k = np.clip((c.Y - 171) / 28.0, 0, 1)
    ay = np.where(c.Y < 150, 1.25 * (1 - up) ** 1.25 + 0.06 - 0.5 * smooth(0.6, 1.0, up), 0.62 - 1.35 * k ** 1.1)
    roll = smooth(560, 650, ax)
    ay = ay * (1 - roll) + (0.9 - 1.9 * np.clip((c.Y - ytop) / np.maximum(199 - ytop, 1), 0, 1)) * roll
    ay = gaussian_filter(ay.astype(np.float32), 2.0 * SS)
    n = tilt(ay, np.sign(c.X) * (0.95 * smooth(560, 735, ax) ** 1.1))
    edge = np.clip(1 + d / 9.0, 0, 1)
    gy, gx = np.gradient(gaussian_filter(d, 1.0 * SS), 1.0 / SS)
    n[..., 0] += gx * edge ** 2 * 1.4; n[..., 1] += gy * edge ** 2 * 1.4
    c.over(knee(carbon(c, norm(n), tow=4.75, turn=0.16)*0.49, 0.09, 0.24), cov)
    # the recess: a lens-shaped cut with satin walls that run back to the glass
    dist = lip_and_well(c, cov, recess42(), 3.0, 6.0, 0.80, 0.050)
    inside = aa(dist + 9.0)
    c.over(np.zeros(3, np.float32)[None, None] + 0.0, inside)
    gm, gd = outline_mask(c, GLASS_S)
    side = np.clip((np.abs(c.X) - 556) / 84.0, 0, 1)
    wall = (0.002 + 0.022 * side ** 0.8 * (0.35 + 0.65 * smooth(170, 96, c.Y))) * (1 - 0.65 * np.exp(-(np.maximum(gd, 0) / 5.0)))
    c.over(wall[..., None] * np.array([0.96, 0.98, 1.03], np.float32), inside * (1 - gm))
    c.over(np.zeros(3, np.float32)[None, None] + 0.0, gm * inside)


def strip42(name, strobe=True, tag=None, primary=True):
    """The slim strip's picture alone, on black: gear, shift bar over the thin scale, speed, logo; then its mirror in the ledge."""
    s = STATES[name]; scale(s)
    F, T, S, L = compose.FULL, compose.STEP, compose.SHIFT, compose.LIM
    due, lim, cue = bool(s.get('shift')), bool(s.get('limiter')), not s.get('nocue')
    p = Canvas(-W // 2, -H // 2, W, H)
    g, top = Svg(-W // 2, -H // 2, W, H), Svg(-W // 2, -H // 2, W, H)
    x0, x1, ly = -351.0, 99.0, 126.0
    X = lambda v: x0 + (x1 - x0) * v / F
    if primary: shiftbar(g, top, s, -430, 178, 90, 18, strobe)
    xr, q = X(s['rpm']), (0.60 if lim else 1.0)
    # The passed length reaches the blade, with a fixed black-to-white sweep.
    start = x0
    end_ink = '#EDEDED' if due else '#BABABA'
    if xr > start+1:
        g.defs.append(f'<linearGradient id="sf" gradientUnits="userSpaceOnUse" x1="{start:.1f}" y1="0" x2="{xr:.1f}" y2="0"><stop offset="0" stop-color="#18191D"/><stop offset="0.68" stop-color="{"#BABABA" if due else "#909196"}"/><stop offset="1" stop-color="{end_ink}"/></linearGradient>')
        g.raw(f'<rect x="{start:.1f}" y="{ly + 1.0:.1f}" width="{xr-start:.1f}" height="9" fill="url(#sf)"/>')
    sh = X(S) if cue else x1
    g.defs.append(f'<linearGradient id="sl" gradientUnits="userSpaceOnUse" x1="{x0 - 26:.1f}" y1="0" x2="{x0 + 14:.1f}" y2="0"><stop offset="0" stop-color="#D5D2D8" stop-opacity="0"/><stop offset="1" stop-color="#D5D2D8"/></linearGradient>')
    g.raw(f'<rect x="{x0 - 26:.1f}" y="{ly - 1.2:.1f}" width="{sh - x0 + 26:.1f}" height="2.4" fill="url(#sl)"/>')
    if cue:
        g.raw(f'<rect x="{sh:.1f}" y="{ly - (2.2 if due else 1.4):.1f}" width="{x1 + 16 - sh:.1f}" height="{4.4 if due else 2.8}" fill="{"#FF3B2E" if due else "#D0392C"}"/>')
    n = int(round(F / T))
    for i in range(1, n + 1):
        v = T * i; red = cue and v > S; near = abs(v - s['rpm']) < T / 2
        g.raw(f'<rect x="{X(v) - 1.5:.2f}" y="{ly - 6}" width="3" height="12" rx="1.4" fill="{"#E0483C" if red else "#DEDBE1"}"/>')
    b = lambda e: f'M{xr-3.6-e:.2f} {ly-8-e:.2f}H{xr+3.6+e:.2f}L{xr+0.9+e:.2f} {ly+21+e:.2f}H{xr-0.9-e:.2f}Z'
    top.raw(f'<path d="{b(1.7)}" fill="#000"/><path d="{b(0)}" fill="#FFFFFF"/>')
    for i in range(1,n+1):
        v = T * i; red = cue and v > S
        if abs(X(v)-xr) < (25 if v >= 10000 else 15):
            wide(g, X(v), ly + 23.5, f'{v / 1000:.0f}', 21, '#000000', bold=0.32)
        wide(g, X(v), ly + 23.5, f'{v / 1000:.0f}', 17, ('#FF9883' if F >= 10000 else RED_L if due else RED_P) if red else '#DCDDE0', bold=0.15 if red else 0.10)
    if primary:
        wide(g, -508, 126, s['gear'], 58, '#FFFFFF' if s.get('shift') else '#E2DCCF', sx=0.90, bold=0.15)
        wide(g, 314, 119, f"{s['mph']}", 45, INK, sx=0.98, bold=0.13, ls=2)
        wide(g, 314, 153, s.get('unit', 'MPH'), 13, '#DAD8DC', bold=0.16)
    lay(p, g, 's42_' + (tag or name), bloom=[(5, 0.015)])
    lay(p, top, 's42t_' + (tag or name))
    if primary: logo(p, 414, 98, 144, 52, level=.735)
    # the ledge under the glass is gloss: it mirrors what is lit, softly and only a little way down (film_3)
    y_g = 166.0
    row = lambda y: int(round((y - p.y0) * SS))
    a, h = row(y_g), int(12 * SS)
    src = gaussian_filter(p.rgb[row(118):row(166)], (3.0 * SS, 2.2 * SS, 0))[::-1]
    take = np.linspace(0, src.shape[0] - 1, h).astype(int)
    fade = (np.linspace(1, 0, h) ** 1.3)[:, None, None]
    m = np.clip(1 - np.maximum(np.abs(p.X[0]) - 548, 0) / 14, 0, 1)[None, :, None]
    p.rgb[a:a + h] += src[take] * fade * 0.30 * m
    return p


def slim42(name, strobe=True, tag=None):
    c = cached('head42c', head42)
    a = c.a.copy(); p = strip42(name, strobe, tag)
    out = os.path.join(OUT, f'v42_slim_{tag or name}.png')
    save(out, down(c.rgb + p.rgb), down(a[..., None])[..., 0])
    return out


# ------------------------------------------------------------------ the fold, as in the film

def lerp(a, b, t): return a + (b - a) * t


def fold42(th, name='cruise'):
    """One solid body with two faces, seen from straight ahead: the screen (front) and the strip (top). It turns
    towards the driver about its lower edge: the screen shrinks with cos, the strip opens with sin. The strip's
    glass is flat, so its lines stay level; only the carbon round it bends down to the front edge."""
    A, B = cached('shell42c', shell42), cached('head42c', head42)
    # Mutually exclusive, on either direction of travel. Both faces stay lit.
    strip_owns = th >= 60.0
    pa = screen42(name, tag='f' + name, primary=not strip_owns, bar=0 if strip_owns else 1)
    pb = strip42(name, tag='f' + name, primary=strip_owns)
    t = np.radians(th); C, S_ = max(np.cos(t), 1e-3), np.sin(t)
    c = Canvas(-W // 2, -H // 2, W, H)
    n = c.X.shape[1]; col = np.arange(n)
    ax = np.abs(c.X[0])
    # Use the distance of seven screen heights in RESEARCH 4. At mid-travel
    # the near join is full width. The seat behind it narrows with depth.
    # At the two stops the frontal face is drawn at its measured size.
    # the outlines as drawn: top of the front face, and the lowest row of the folded head, at every column
    def first(al, last=False):
        on = al > 0.5
        r = (on.shape[0] - 1 - np.argmax(on[::-1], 0)) if last else np.argmax(on, 0)
        return np.where(on.any(0), r / SS + c.y0, np.nan)
    ftop, hbot = first(A.a), first(B.a, True)
    fall = np.nan_to_num(ftop + 199, nan=250.0).astype(np.float32)                    # how far the front edge has dropped at x
    dg = fall * smooth(600, 700, ax.astype(np.float32))                               # the carbon tips follow it, the glass does not
    hb = np.nan_to_num(hbot, nan=150.0) - 1.5
    k0 = np.minimum(171.0, hb - 6)
    rise = max(0.0, np.hypot(398, 143) * np.cos(t - np.arctan2(143, 398)) - 398)      # it sinks into its base, the top never climbs
    base = 199 + rise
    edge = base - (398 - fall) * C
    ylip = np.minimum(base - (398 - dg) * C - (199 - k0) * S_, edge - 0.5)
    Y = c.Y
    front = Y > edge[None]
    yf = np.where(front, 199 - (base - Y) / C, 999)
    lip = (~front) & (Y > ylip[None])
    yt = np.where(lip, lerp(k0[None], hb[None], (Y - ylip[None]) / np.maximum(edge - ylip, 0.5)[None]), k0[None] - (ylip[None] - Y) / max(S_, 1e-3))
    yt = np.where(front, 999, yt)
    # the head is drawn 12 px narrower than the screen's body: widen only its carbon tips while both show
    grow = 1 + (728 / 716 - 1) * min(1.0, C/.2)
    xs = np.where(ax > 600, np.sign(c.X[0]) * (600 + (ax - 600) / (1 + (grow - 1) * 728 / 128)), c.X[0])
    xi = (xs - c.x0) * SS - 0.5
    def take(im, y, xk):
        r = (y - c.y0) * SS - 0.5; k = np.broadcast_to(xk.astype(np.float32), r.shape)
        ok = (r > 0) & (r < im.shape[0] - 1)
        return np.stack([map_coordinates(im[..., j], [np.where(ok, r, 0), k], order=1, mode='constant') * ok for j in range(im.shape[2])], -1)
    perspective = (398.0 / (7 * 398)) * S_ * min(1.0, C / .7)
    def depth_x(x, depth):
        return (x - (n-1)/2) * (1 + perspective * np.clip(depth,0,1)) + (n-1)/2
    fa = take(np.concatenate([A.rgb, A.a[..., None], pa.rgb], -1), yf, depth_x(col.astype(np.float32), (yf+199-fall[None])/398)) if C > 0.02 else np.zeros(c.rgb.shape[:2] + (7,), np.float32)
    fb = take(np.concatenate([B.rgb, B.a[..., None], pb.rgb], -1), yt, depth_x(xi,(hb[None]-yt)/398))
    shade_a, shade_b = 0.22 + 0.78 * C ** 1.5, 1.0 + 0.5 * C          # the screen's face turns to the floor, the head to the sky
    lcd = float(smooth(82, 60, np.float32(th)))                         # the picture fades with the viewing angle
    alpha = np.where(front, fa[..., 3], fb[..., 3])
    rgb = np.where(front[..., None], fa[..., :3] * shade_a + fa[..., 4:] * lcd, fb[..., :3] * shade_b + fb[..., 4:])
    # the rounded edge between the two faces: one soft highlight along it, dark just under
    if 3 < th < 88:
        e = Y - edge[None]
        m = alpha * smooth(735, 690, ax.astype(np.float32))[None]
        roll, under = np.exp(-((e + 3) / 5.0) ** 2) * m, np.exp(-((e - 6) / 7.0) ** 2) * m
        rgb = rgb * (1 - 0.45 * roll - 0.35 * under)[..., None] + (roll * 0.10)[..., None] * np.array([0.96, 0.99, 1.03], np.float32)
    keep = (Y < 199) * (np.clip((199-Y)/20.0,0.0,1.0) if 0 < th < 60 else 1.0)
    return rgb * keep[..., None], alpha * keep


def foldframe(th, name='cruise'):
    rgb, a = fold42(float(th), name)
    out = os.path.join(OUT, f'v42_fold_{int(th):02d}.png')
    save(out, np.clip(down(rgb), 0, 1), down(a[..., None])[..., 0])
    return out


def unroll(ms, name='cruise'):
    """ms after the view changes to the hood: the ring opens into the band in 450 ms (film: 0.44 s)."""
    t = np.clip(ms / 450.0, 0, 1); e = 1 - (1 - t) ** 2.2 if t < 1 else 1.0
    side = float(np.clip((ms - 330) / 170.0, 0, 1)); bar = float(np.clip((ms - 330) / 120.0, 0, 1))
    c = cached('shell42c', shell42); a = c.a.copy()
    p = screen42(name, True, float(e), side, bar, f'u{int(ms)}')
    out = os.path.join(OUT, f'v42_unroll_{int(ms):03d}.png')
    save(out, down(c.rgb + p.rgb), down(a[..., None])[..., 0])
    return out


STATES['at7'] = dict(STATES['build'],rpm=7000)
STATES['at8'] = dict(STATES['build'],rpm=8000)
if __name__ == '__main__':
    for a in sys.argv[1:]:
        t0 = time.time(); what, name = a.split(':'); off = name == 'limiter_off'; st = 'limiter' if off else name
        f = dict(hd=lambda: hood42(st, strobe=not off, tag=name), sl=lambda: slim42(st, strobe=not off, tag=name),
                 fold=lambda: foldframe(float(name)), un=lambda: unroll(float(name)))[what]
        print(f(), f'{time.time() - t0:.0f} s', flush=True)
