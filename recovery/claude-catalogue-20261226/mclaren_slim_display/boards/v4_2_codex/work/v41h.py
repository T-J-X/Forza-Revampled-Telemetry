"""Board v4.1: the hood unit (strip and full display), its slim state and the compact layout."""
import os, sys, time
from hw import *
from parts import *
import hw, compose, parts
from compose import Svg, lay, logo, STATES, tyre_color, INK, MID, LOW, LBL, ORANGE_S, GREEN_S, RED_S, CAP
from v41 import *

HERE = os.path.dirname(os.path.abspath(__file__))
LIVE_S, AHEAD_S = '#FF984F', '#C16214'   # 0.45 and 0.20 luminance (checked by levels())


def shell(c, out, windows, chin, pads=True, ends=0.0, joint=-12.0):
    """One pressed carbon cowl with apertures. `windows` = [(outline, lip, wall)], `chin` = (y0, y1) between them."""
    cov, d = outline_mask(c, out)
    top = [p for p in out if p[1] < chin[1]]
    xs = np.array([p[0] for p in top]); ys = np.array([p[1] for p in top]); o = np.argsort(xs)
    ytop = np.interp(c.X[0], xs[o], ys[o]).astype(np.float32)[None, :] * np.ones_like(c.Y)
    ax = np.abs(c.X)
    c.shade(gaussian_filter(cov, 8 * SS), 0.5)
    up = np.clip((c.Y - ytop) / 34.0, 0, 1)
    brow = 1.25 * (1 - up) ** 1.25 + 0.06
    k = np.clip((c.Y - chin[0]) / max(chin[1] - chin[0], 1), 0, 1)
    chin_t = 0.62 - 1.35 * k ** 1.1
    below = np.clip((c.Y - chin[1]) / 240.0, 0, 1)
    ay = np.where(c.Y < chin[0], brow, np.where(c.Y < chin[1], chin_t, 0.10 - 0.55 * below))
    if ends > 0:
        roll = smooth(520, 640, ax) * ends
        mid = 0.62 - 0.95 * np.clip((c.Y - (chin[1] - 74)) / 74.0, 0, 1)
        ay = ay * (1 - roll) + mid * roll
    ay = gaussian_filter(ay.astype(np.float32), 2.0 * SS)
    n = tilt(ay, np.sign(c.X) * (0.95 * smooth(560, 735, ax) ** 1.1))
    edge = np.clip(1 + d / 9.0, 0, 1)
    gy, gx = np.gradient(gaussian_filter(d, 1.0 * SS), 1.0 / SS)
    n[..., 0] += gx * edge ** 2 * 1.4
    n[..., 1] += gy * edge ** 2 * 1.4
    n = norm(n)
    m = shell_materials(c, n, turn=0.16, joint=joint) if pads else carbon(c, n, turn=0.16)
    c.over(knee(m, 0.12, 0.35), cov)
    for win, lip_w, wall_w, lip_gain, wall_gain in windows:
        cv, dist = outline_mask(c, win)
        dist = gaussian_filter(dist, 1.1 * SS)
        gy_, gx_ = np.gradient(dist, 1.0 / SS)
        lean = np.clip((dist + lip_w) / lip_w, 0, 1.0) * 2 - 1
        nl = norm(np.stack([gx_ * lean * 1.1, gy_ * lean * 1.1, np.ones_like(gx_)], -1).astype(np.float32))
        c.shade(np.clip(1 - np.maximum(dist, 0) / 4.0, 0, 1) * (dist > 0), 0.55)
        c.over(knee(reflect_env(nl, 0.12)[..., None] * ALU * lip_gain, 0.12, 0.35), aa(dist) * aa(-lip_w - dist) * cov)
        depth = np.clip((-lip_w - dist) / wall_w, 0, 1)
        nw = norm(np.stack([-gx_, -gy_, np.ones_like(gx_)], -1).astype(np.float32))
        lv = 0.0012 + wall_gain * reflect_env(nw, 0.34) * (1 - depth) ** 1.3 * (depth < 1)
        c.over(lv[..., None] * np.array([0.95, 0.98, 1.04], np.float32), aa(dist + lip_w))


W_TOP, W_BOT, O_TOP, O_BOT = -180.0, -106.0, -86.0, 187.0
brow = lambda x: 38.0 * (abs(x) / 610.0) ** 3.2      # how far the brow falls from its middle
wfall = lambda x: 24.0 * (abs(x) / 572.0) ** 7       # how far the strip window's top edge falls


def unit41(c):
    top_y = lambda x: -199.0 + brow(x)
    X0 = np.linspace(-600, 600, 61)
    out = rounded([(-655, 199), (-716, 92), (-728, -6), (-692, -96)] + [(x, top_y(x)) for x in X0] + [(692, -96), (728, -6), (716, 92), (655, 199)],
                  [22, 90, 110, 130] + [60] * 61 + [130, 110, 90, 22])
    X = np.linspace(-572, 572, 61)
    win = rounded([(-604, -142)] + [(x, W_TOP + wfall(x)) for x in X] + [(604, -142)] + [(576, W_BOT - 3), (0, W_BOT), (-576, W_BOT - 3)], [8] + [30] * 61 + [8, 16, 900, 16])
    opening = rounded([(-606, O_BOT), (-660, 86), (-668, -30), (-640, O_TOP + 12), (0, O_TOP), (640, O_TOP + 12), (668, -30), (660, 86), (606, O_BOT)],
                      [12, 80, 60, 40, 1500, 40, 60, 80, 12])
    shell(c, out, [(win, 3.4, 11.0, 0.85, 0.060), (opening, 3.4, 8.0, 0.75, 0.045)], (W_BOT, O_TOP))


def slim41_unit(c):
    top_y = lambda x: 56.0 + brow(x)
    X0 = np.linspace(-600, 600, 61)
    out = rounded([(-640, 199), (-716, 168), (-700, 130)] + [(x, top_y(x)) for x in X0] + [(700, 130), (716, 168), (640, 199)],
                  [60, 40, 60] + [60] * 61 + [60, 40, 60])
    X = np.linspace(-572, 572, 61)
    win = rounded([(-604, 118)] + [(x, 80 + wfall(x)) for x in X] + [(604, 118)] + [(576, 163), (0, 166), (-576, 163)], [8] + [30] * 61 + [8, 16, 900, 16])
    shell(c, out, [(win, 3.4, 11.0, 0.85, 0.060)], (166, 199), pads=False, ends=1.0)


def strip41(c, g, s, strobe, x0, x1, y, cap=15.0, k=1.0):
    """The strip as on photo 05: a band over a thin scale line, numerals under it, a white blade.
    The band is the ring's: whole at every rpm, brighter behind the blade, swelling upwards from stage 1."""
    X = lambda v: x0 + (x1 - x0) * v / compose.FULL
    S, L, F, T = compose.SHIFT, compose.LIM, compose.FULL, compose.STEP
    due, lim, cue = bool(s.get('shift')), bool(s.get('limiter')), not s.get('nocue')
    s1, sh, lm, xr = X(0.75 * S), X(S), X(L), X(s['rpm'])
    th, full = 10.0 * k, 20.0 * k
    dim = 0.65 if lim else 1.0
    col = lambda rgb: '#%02X%02X%02X' % tuple(int(round(v * 255)) for v in encode(np.array(rgb, np.float32) * dim))
    live, ahead = col([1.0, 0.318, 0.045]), col([0.530, 0.119, 0.006])
    tall = lambda x: th + (full - th) * np.clip((x - s1) / max(sh - s1, 1), 0, 1) * (1 if cue else 0)
    xs = np.linspace(s1, sh, 40)
    def shape(a, b, f=tall):
        pts = [a] + [x for x in xs if a < x < b] + [b]
        return 'M' + ' L'.join(f'{x:.2f} {y - f(x):.2f}' for x in pts) + f' L{b:.2f} {y:.2f} L{a:.2f} {y:.2f}Z'
    flat = lambda x: th
    # the swell's bed, the band ahead, the band behind
    if cue:
        g.raw(f'<path d="{shape(s1, sh)}" fill="#2B0D04"/>')
    xe = lm if cue else x1   # the band ends at the limiter: nothing past it can be reached
    g.raw(f'<path d="{shape(x0, xe, flat)}" fill="{live if due and cue else ahead}"/>')
    if xr > x0 + 1:
        g.defs.append(f'<linearGradient id="sw{int(y)}" gradientUnits="userSpaceOnUse" x1="{X(0.92 * S):.1f}" y1="0" x2="{sh:.1f}" y2="0"><stop offset="0" stop-color="{live}"/><stop offset="1" stop-color="{col([1.0, 0.115, 0.012])}"/></linearGradient>')
        g.raw(f'<path d="{shape(x0, min(xr, sh if cue else x1))}" fill="{f"url(#sw{int(y)})" if cue else live}"/>')
        # the wake behind the blade, under the band (photo 05)
        g.defs.append(f'<linearGradient id="wk{int(y)}" gradientUnits="userSpaceOnUse" x1="{xr - 96 * k:.1f}" y1="0" x2="{xr:.1f}" y2="0"><stop offset="0" stop-color="#FF7A18" stop-opacity="0"/><stop offset="1" stop-color="#FF8A2A" stop-opacity="0.85"/></linearGradient>')
        g.raw(f'<rect x="{max(x0, xr - 96 * k):.2f}" y="{y + 2.2 * k:.2f}" width="{xr - max(x0, xr - 96 * k):.2f}" height="{4.6 * k:.2f}" fill="url(#wk{int(y)})"/>')
    # the scale line with its ticks: white, red from the live shift point on
    ly = y + 4.6 * k
    g.defs.append(f'<linearGradient id="sl{int(y)}" gradientUnits="userSpaceOnUse" x1="{x0 - 26 * k:.1f}" y1="0" x2="{x0 + 14 * k:.1f}" y2="0"><stop offset="0" stop-color="#C9C6CC" stop-opacity="0"/><stop offset="1" stop-color="#C9C6CC"/></linearGradient>')
    end = sh if cue else x1
    g.raw(f'<rect x="{x0 - 26 * k:.1f}" y="{ly - 0.9 * k:.2f}" width="{end - x0 + 26 * k:.1f}" height="{1.8 * k:.2f}" fill="url(#sl{int(y)})" fill-opacity="0.8"/>')
    if cue:
        g.raw(f'<path d="M{sh:.1f} {ly:.2f}H{x1 + 12 * k:.1f}" stroke="{"#FF3B2E" if due else "#B92D22"}" stroke-width="{(4.0 if due else 2.4) * k:.2f}"/>')
    n = int(round(F / T))
    for i in range(0, n * 2 + 1):
        v = i * T / 2
        big = i % 2 == 0
        red = cue and v > S
        g.raw(f'<line x1="{X(v):.2f}" y1="{ly - (4.4 if big else 2.4) * k:.2f}" x2="{X(v):.2f}" y2="{ly + (4.4 if big else 2.4) * k:.2f}" stroke="{"#D8443A" if red else ("#E4E1E7" if big else "#85828B")}" stroke-width="{(2.2 if big else 1.5) * k:.2f}"/>')
    for i in range(1, n + 1):
        v = T * i
        near = abs(v - s['rpm']) < T / 2
        red = cue and v > S
        fill = ('#FF6A58' if due else '#F6513F') if red else ('#FFFFFF' if near else '#A19DA6')
        wide(g, X(v), ly + 4.4 * k + 6.8 * k + cap / 2, f'{v / 1000:.0f}', cap, fill, sx=1.0, bold=0.15 if red else 0.10)
    # the blade
    b = lambda e: (f'M{xr - (2.6 + e) * k:.2f} {y - full - (3 + e) * k:.2f}H{xr + (2.6 + e) * k:.2f}L{xr + (3.6 + e) * k:.2f} {y - 1:.2f}'
                   f'L{xr + (0.8 + e) * k:.2f} {ly + (9.5 + e) * k:.2f}H{xr - (0.8 + e) * k:.2f}L{xr - (3.6 + e) * k:.2f} {y - 1:.2f}Z')
    g.raw(f'<path d="{b(2.4)}" fill="#000"/><path d="{b(0)}" fill="#FFFFFF"/>')
    top = Svg(*g.box)
    if not cue:
        return top
    # the lamp closes the band: just past the limiter mark, where the blade never goes
    a, w_, h_ = lm + 5.5 * k, 27.0 * k, 16.0 * k
    on = lim and strobe
    top.raw(f'<rect x="{a:.2f}" y="{y - h_:.2f}" width="{w_:.2f}" height="{h_:.2f}" rx="{2.6 * k}" fill="{"#FFF6E6" if on else "#2A0705"}" stroke="{"#FFF6E6" if on else "#C0332A"}" stroke-width="{1.5 * k}"/>')
    return top


def quiet_ring(c, cx, cy, R, s):
    """The hood's lower ring: the gear's frame. Band at one low level, white rim, no needle, no numerals.
    It runs under the sill at both sides of six o'clock, so its start is never seen."""
    glass = c.rgb.copy()
    ring41(c, cx, cy, R, s, calm=True, marks=True)
    d = np.degrees(np.arctan2(-(c.X - cx), c.Y - cy)) % 360
    r = np.hypot(c.X - cx, c.Y - cy)
    m = ((r > 0.80 * R) * (r < 1.03 * R) * (d < 60) * (1 - smooth(6, 24, d)))[..., None]
    c.rgb[:] = c.rgb * (1 - m) + glass * m      # fades to the glass, not to black


def hood41(name, strobe=True, tag=None):
    s = STATES[name]
    W, H = 1480, 412
    c = Canvas(-W // 2, -H // 2, W, H)
    cache = os.path.join(HERE, f'_unit41_{hw.SS}.npz')
    if os.path.exists(cache) and os.path.getmtime(cache) > os.path.getmtime(os.path.join(HERE, 'parts.py')) and not os.environ.get('NOCACHE'):
        z = np.load(cache); c.rgb[:], c.a[:] = z['rgb'], z['a']
    else:
        unit41(c); np.savez(cache, rgb=c.rgb, a=c.a)
    base_a = c.a.copy()
    scale(s)
    R = 136.0; cy = O_BOT - 1.0 - 0.90 * R
    g = Svg(-W // 2, -H // 2, W, H)
    box = c.crop(-R * 1.1, O_TOP, R * 1.1, O_BOT - 3.2)   # the sill cuts the ring, as in the car
    quiet_ring(box, 0, cy, R, s)
    top = strip41(c, g, s, strobe, -552, 520, -146)
    xo, y1, y2 = 640, -23, 160
    hairlines41(g, 0, 0, xo, 214, 150, y1, y2, 26, 2.8, cut=300)
    wide(g, 0, cy - 7, s['gear'], 98, '#FFFFFF' if s.get('shift') else GEAR_C, sx=0.887)
    wide(g, 169, 128, f"{s['mph']}", 47, INK, sx=1.02, bold=0.15)
    wide(g, 169, 170, s.get('unit', 'MPH'), 14.5, '#DAD8DC', bold=0.16)
    # right: the car, boost and power
    x0, gy = 452, 66
    hh, w = 66, 15.5
    gauge41(g, x0 - 104, gy, hh, 12, left_gauge(s)[2], -1, w, 1)
    gauge41(g, x0 + 104, gy, hh, 12, s['hp'] / s.get('hpmax', 800), 1, w, 2)
    lv, lu, lf = left_gauge(s)
    g.t(x0 - 134, 26, lv, 'Saira', 600, 22, INK, anchor='end')
    g.t(x0 - 134, 51, lu, 'Titillium Web', 600, 14, LBL, anchor='end', ls=0.5)
    g.t(x0 + 135, 26, f"{s['hp']}", 'Saira', 600, 22, INK, anchor='start')
    g.t(x0 + 136, 51, 'HP', 'Titillium Web', 600, 14, LBL, anchor='start', ls=0.5)
    for i, (sx, sy) in enumerate(((-1, -1), (1, -1), (-1, 1), (1, 1))):
        g.t(x0 + sx * 62, gy + sy * 34 + 1, f"{s['tyre'][i]}", 'Saira', 600, 19.5, INK)
    for sx in (-1, 1):
        g.t(x0 + sx * 62, gy + 1, '°C', 'Titillium Web', 600, 13, LOW)
    # left: the fan and the lap
    beta, peak = EXTRA.get(name, (0, 0))
    px, py = -452, 114
    fan(g, px, py, 36, 116, beta, peak, k=0.86)
    g.t(px + 4, py - 1, f'{abs(beta):.0f}°', 'Saira', 600, 21, INK)
    g.t(px, py + 23, 'DRIFT', 'Titillium Web', 600, 13, LBL, ls=0.8)
    g.t(-576, 88, 'LAP', 'Titillium Web', 600, 14, LBL, ls=0.8)
    g.t(-576, 115, s['lap'], 'Saira', 600, 22, INK)
    g.t(-316, 88, 'BEST', 'Titillium Web', 600, 14, LBL, ls=0.8)
    g.t(-316, 115, '1:31.7', 'Saira', 600, 19.5, MID)
    lay(c, g, 'h41_' + (tag or name), bloom=[(5, 0.015)])
    lay(c, top, 'h41t_' + (tag or name))
    k = car(148, brake=s['brk'] > 0.05)
    paste(c, k, x0, gy)
    t = Svg(-W // 2, -H // 2, W, H)
    for i, (sx, wy) in enumerate(((-1, -40), (1, -40), (-1, 45), (1, 45))):
        x, y = x0 + sx * 26, gy + wy
        t.raw(f'<rect x="{x - 6.6}" y="{y - 12}" width="13.2" height="24" rx="2.6" fill="#050506" stroke="#DAD8DC" stroke-width="1.7"/>'
              f'<rect x="{x - 3.9}" y="{y - 9.3}" width="7.8" height="18.6" rx="1.4" fill="{tyre_color(s["tyre"][i])}"/>')
    lay(c, t, 'h41w_' + (tag or name))
    logo(c, 296, -78, 320, 46)
    out = os.path.join(OUT, f'v41_hood_{tag or name}.png')
    save(out, down(c.rgb), down(base_a[..., None])[..., 0])
    return out


def slim41(name, strobe=True, tag=None):
    s = STATES[name]
    W, H = 1480, 412
    c = Canvas(-W // 2, -H // 2, W, H)
    slim41_unit(c)
    base_a = c.a.copy()
    scale(s)
    g = Svg(-W // 2, -H // 2, W, H)
    top = strip41(c, g, s, strobe, -418, 196, 121, cap=17)
    wide(g, -516, 125, s['gear'], 56, '#FFFFFF' if s.get('shift') else '#FF9C36', sx=0.90, bold=0.15)
    wide(g, 306, 118, f"{s['mph']}", 42, INK, sx=0.98, bold=0.15)
    wide(g, 306, 153, s.get('unit', 'MPH'), 12.5, '#DAD8DC', bold=0.16)
    lay(c, g, 's41_' + (tag or name), bloom=[(5, 0.015)])
    lay(c, top, 's41t_' + (tag or name))
    logo(c, 398, 96, 194, 56)
    out = os.path.join(OUT, f'v41_slim_{tag or name}.png')
    save(out, down(c.rgb), down(base_a[..., None])[..., 0])
    return out


def axles(g, x, y, axle, k=1.0):
    """The drivetrain seen from above: two axles and a shaft; the driven wheels are filled."""
    g.raw(f'<path d="M{x} {y - 21 * k}V{y + 21 * k}M{x - 27 * k} {y - 21 * k}H{x + 27 * k}M{x - 27 * k} {y + 21 * k}H{x + 27 * k}" fill="none" stroke="#8F8C95" stroke-width="{4 * k}"/>')
    for sy, on in ((-1, axle in ('FWD', 'AWD')), (1, axle in ('RWD', 'AWD'))):
        for sx in (-1, 1):
            g.raw(f'<rect x="{x + sx * 31 * k - 6.5 * k}" y="{y + sy * 21 * k - 13 * k}" width="{13 * k}" height="{26 * k}" rx="{3 * k}" fill="{"#FF8D18" if on else "#0A0A0C"}" stroke="{"#FF8D18" if on else "#8F8C95"}" stroke-width="{3 * k}"/>')


def compact41(name, strobe=True, tag=None):
    """The compact binnacle box, 1200 x 540: the ring, gear, speed, boost and power, every figure 42 px or taller."""
    s = STATES[name]
    W, H = 1200, 540
    c = Canvas(-W // 2, -H // 2, W, H)
    R, cy = 252.0, 2.0
    scale(s)
    g = Svg(-W // 2, -H // 2, W, H)
    st = ring41(c, 0, cy, R, s, strobe, wake_in=0.56)
    tab(c, g, 0, cy, R, '', foot=1.03)
    ring_text(g, 0, cy, R, s, cap=42, rr=0.700)
    axles(g, 0, cy + 0.862 * R, s.get('axle', 'RWD'))
    hairlines41(g, 0, cy, 588, 318, 246, -130, 128, 32, 4.4, cut=392)
    wide(g, 0, cy + 2, s['gear'], 168, '#FFFFFF' if s.get('shift') else '#FF9A33', sx=0.83, bold=0.155)
    wide(g, 226, 148, f"{s['mph']}", 86, INK, sx=0.90, bold=0.15)
    wide(g, 226, 229, s.get('unit', 'MPH'), 42, '#DAD8DC', sx=0.90, bold=0.12)
    lv, lu, lf = left_gauge(s)
    g.t(-436, -26, lv, 'Saira', 600, 74, INK)
    g.t(-436, 62, lu, 'Titillium Web', 600, 42, LBL, ls=1.2)
    g.t(446, -26, f"{s['hp']}", 'Saira', 600, 74, INK)
    g.t(446, 62, 'HP', 'Titillium Web', 600, 42, LBL, ls=1.2)
    lay(c, g, 'k41_' + (tag or name), bloom=[(7, 0.015)])
    needle41(c, 0, cy, R, st['deg'], tip=0.56)
    logo(c, 208, -236, 376, 76)
    out = os.path.join(OUT, f'v41_compact_{tag or name}.png')
    save(out, down(c.rgb))
    return out


def project(sv, h, th):
    D, e = 7 * h, h / 2
    t = np.radians(th)
    k = D / (D + sv * np.sin(t))
    return e + (sv * np.cos(t) - e) * k, k


def fold41(th, name='cruise', over=1.0):
    """One key frame: th 0 = full display, 90 = slim. `over` is the 1.04 settle after an unfold."""
    s = STATES[name]
    W, H = 1480, 412
    c = Canvas(-W // 2, -H // 2, W, H)
    h = O_BOT - O_TOP
    hb = project(h, h, th)[0]
    h90 = project(h, h, 90)[0]
    q = (h - hb) / (h - h90)                    # 0 open .. 1 folded, by projected height
    if over > 1:
        q = -(over - 1) * h / (h - h90)
    L = lambda a, b: a + (b - a) * q
    top_y = lambda x: L(-199.0, 56.0) + brow(x)
    X0 = np.linspace(-600, 600, 61)
    side = [((655, 199), (640, 199)), ((716, 92), (700, 186)), ((728, -6), (716, 168)), ((692, -96), (700, 130))]
    pts = [(L(a[0], b[0]), L(a[1], b[1])) for a, b in side]
    rad = [L(22, 40), L(90, 30), L(110, 50), L(130, 60)]
    out = rounded([(-x, y) for x, y in pts] + [(x, top_y(x)) for x in X0] + pts[::-1], rad + [60] * 61 + rad[::-1])
    X = np.linspace(-572, 572, 61)
    wt, wb = L(W_TOP, 80), L(W_BOT, 166)
    win = rounded([(-604, L(-142, 118))] + [(x, wt + wfall(x)) for x in X] + [(604, L(-142, 118))] + [(576, wb - 3), (0, wb), (-576, wb - 3)], [8] + [30] * 61 + [8, 16, 900, 16])
    lip = wb + L(20, 33)
    wins = [(win, 3.4, 11.0, 0.85, 0.060)]
    room = O_BOT - lip
    if room > 14:
        r = lambda v: min(v, room * 0.32)
        fy = lambda y: O_BOT - (O_BOT - y) * room / h
        opening = rounded([(-606, O_BOT), (-660, fy(86)), (-668, fy(-30)), (-640, lip + r(12)), (0, lip), (640, lip + r(12)), (668, fy(-30)), (660, fy(86)), (606, O_BOT)],
                          [r(12), r(80), r(60), r(40), 1500, r(40), r(60), r(80), r(12)])
        glass0 = rounded([(-602, O_BOT - 3), (-656, 86), (-664, -30), (-636, O_TOP + 14), (0, O_TOP + 3), (636, O_TOP + 14), (664, -30), (656, 86), (602, O_BOT - 3)],
                         [12, 80, 60, 40, 1500, 40, 60, 80, 12])
        wins.append((opening, 3.4, 8.0, 0.75, 0.045))
    shell(c, out, wins, (wb, lip), pads=q < 0.97, ends=float(smooth(0.45, 1.0, np.float32(q))), joint=L(-12, 206))
    # the glass: a dark panel that tips away; only its edge and one moving reflection show
    if 2 < th < 89 and room > 14:
        yt, kt = project(h, h, th)
        warp = lambda x, y_: (x * project(O_BOT - y_, h, th)[1], O_BOT - project(O_BOT - y_, h, th)[0])
        m, d = outline_mask(c, [warp(*p_) for p_ in glass0])
        cv, od = outline_mask(c, opening)
        inside = aa(od + 11)
        v = np.clip((O_BOT - c.Y) / max(yt, 1), 0, 1)
        lam = max(0.0, np.cos(np.radians(th - 40)))
        band = np.exp(-(((v - (0.10 + th / 75.0)) + c.X / 3400.0) / 0.16) ** 2)
        c.over(((0.004 + 0.050 * band * lam)[..., None] * np.array([0.93, 0.97, 1.05], np.float32)), m * inside)
        c.add(((aa(np.abs(d + 1.4) - 1.2) * inside * 0.16 * lam)[..., None]) * np.array([1.0, 0.99, 0.97], np.float32))
    base_a = c.a.copy()
    scale(s)
    g = Svg(-W // 2, -H // 2, W, H)
    y = L(-146, 121)
    top = strip41(c, g, s, True, L(-552, -418), L(520, 196), y, cap=L(15, 17))
    a = float(smooth(0.45, 0.95, np.float32(q)))
    if a > 0.01:   # gear and speed step into the strip as it makes room
        gx, vx = L(-552, -418) - 98, L(520, 196) + 110
        wide(g, gx, y + 4, s['gear'], 56, '#FF9C36', sx=0.90, bold=0.15, op=a)
        wide(g, vx, y - 3, f"{s['mph']}", 42, INK, sx=0.98, bold=0.15, op=a)
        wide(g, vx, y + 32, 'MPH', 12.5, '#DAD8DC', bold=0.16, op=a)
    lay(c, g, f'f41_{int(th)}', bloom=[(5, 0.015)])
    lay(c, top, f'f41t_{int(th)}')
    return c, base_a, q


def fold_frames():
    full = hood41('cruise', tag='cruise')
    img = np.asarray(Image.open(full).convert('RGBA'))
    for i, (th, note) in enumerate(((0, 'full'), (24, 'tips'), (48, 'half'), (70, 'sinks'), (90, 'slim'))):
        o = os.path.join(OUT, f'v41_fold_{i}_{int(th):02d}deg.png')
        if th == 0:
            Image.fromarray(img).save(o); print(o); continue
        c, a, q = fold41(th)
        rgb = down(c.rgb)
        if th == 24:   # the picture is already going dark: 40 % left, squeezed with the glass
            h = O_BOT - O_TOP
            live = decode_img(img)
            yt, kt = project(h, h, th)
            Y, X = np.mgrid[-206:206, -740:740].astype(np.float32)
            table = np.linspace(0, h, 400); yy, kk = zip(*[project(v_, h, th) for v_ in table])
            sv = np.interp(O_BOT - Y, yy, table).astype(np.float32); k = np.interp(O_BOT - Y, yy, kk).astype(np.float32)
            sx, sy = X / k, O_BOT - sv
            from scipy.ndimage import map_coordinates
            hole = (Y > O_BOT - yt + 8) & (Y < O_BOT - 5)
            keep = np.abs(sx) < 652 - 0.24 * np.maximum(sy - 60, 0)
            smp = np.stack([map_coordinates(live[..., j], [sy + 206, sx + 740], order=1, mode='nearest') for j in range(3)], -1)
            rgb = rgb + smp * (0.40 * (hole & keep))[..., None]
        save(o, np.clip(rgb, 0, 1), down(a[..., None])[..., 0]); print(o, f'q {q:.2f}')


def decode_img(im):
    v = im[..., :3].astype(np.float32) / 255
    return np.where(v <= 0.04045, v / 12.92, ((v + 0.055) / 1.055) ** 2.4)


if __name__ == '__main__':
    kinds = dict(hd=hood41, sl=slim41, cp=compact41, ck=cockpit41)
    for a in sys.argv[1:]:
        t0 = time.time()
        if a == 'fold':
            fold_frames(); continue
        what, name = a.split(':')
        off = name == 'limiter_off'
        print(kinds[what]('limiter' if off else name, strobe=not off, tag=name + os.environ.get('SUFFIX', '')), f'{time.time() - t0:.0f} s', flush=True)
