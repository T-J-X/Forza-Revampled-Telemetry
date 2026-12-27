# AbyssalShearBloom board r2 generator (scratch board tool, not in the repo).
# One long channel (the tentacle) feeding one oval cell (Noctiluca silhouette).
# Light = k * max(shear - shear0, 0)^p only: Poiseuille wall layers in the channel,
# Coanda wall jets on the cell membrane, Lamb-Oseen shear annuli for slip and limiter eddies.
import math, sys, os
import numpy as np
from PIL import Image, ImageDraw, ImageFont

OUT = r"D:\FH6\dashes\abyssal_shear_bloom\boards\r2"
FONT = r"C:/Users/Terry/Documents/FOV and Dash digtal clusters/assets/fonts/exo-2/Exo2[wght].ttf"
AX, AY = 1920, 1835           # cockpit anchor
X0, X1, Y0, Y1 = -760, 760, -320, 325   # computed region (local coords)
W, H = X1 - X0, Y1 - Y0

# ---- geometry (local px, y down) ----
CH_X0, CH_H = -700, 58        # channel inlet x, inner half-height
CX, CY, CA, CB = 350, 0, 280, 220   # cell centre and semi-axes
MOUTH_X = CX - CA             # 40: channel meets the cell's left pole
GEAR = (330, -72)
SPEED = (318, 102)
DELTA = 0.38 * CH_H           # lit layer: shear > 0.62 * wall shear (Poiseuille, linear in y)
PHI_SHIFT = math.radians(145) # membrane angle (from the left pole) at shift_rpm
LIMITER = 9000.0              # 2021 911 GT3 (992): limiter 9,000
SHIFT = 0.97 * LIMITER        # Signals default shift point 97%
P1 = 0.75 * SHIFT             # channel full: build-up starts as the front enters the cell

ys, xs = np.mgrid[Y0:Y1, X0:X1].astype(np.float32)

def blur(img, s):
    if s <= 0: return img
    h, w = img.shape
    ky = np.fft.fftfreq(h)[:, None]; kx = np.fft.fftfreq(w)[None, :]
    g = np.exp(-2 * (math.pi ** 2) * s * s * (kx * kx + ky * ky))
    return np.real(np.fft.ifft2(np.fft.fft2(img) * g)).astype(np.float32)

def aniso_noise(seed, sx, sy):
    r = np.random.default_rng(seed).standard_normal((H, W)).astype(np.float32)
    ky = np.fft.fftfreq(H)[:, None]; kx = np.fft.fftfreq(W)[None, :]
    g = np.exp(-2 * (math.pi ** 2) * (sx * sx * kx * kx + sy * sy * ky * ky))
    n = np.real(np.fft.ifft2(np.fft.fft2(r) * g)).astype(np.float32)
    return n / (n.std() + 1e-6)

# streaky "torn" modulation along the flow, fine grain, sparks
STREAK = aniso_noise(11, 90, 3)
STREAK2 = aniso_noise(12, 40, 2)
GRAIN = aniso_noise(13, 1.2, 1.2)
SPARK_RNG = np.random.default_rng(14).random((H, W)).astype(np.float32)

# ---- distance fields ----
# cell: radial approximation of the distance inside the ellipse boundary
dx, dy = xs - CX, ys - CY
theta = np.arctan2(dy, dx)                    # 0 at the right pole
rho = np.sqrt((dx / CA) ** 2 + (dy / CB) ** 2)
rb = (CA * CB) / np.sqrt((CB * np.cos(theta)) ** 2 + (CA * np.sin(theta)) ** 2)
d_cell = (1 - rho) * rb                        # >0 inside
phi = math.pi - np.abs(theta)                  # 0 at the left pole, pi at the right pole
in_cell = d_cell > 0
# channel
in_ch = (np.abs(ys) < CH_H) & (xs > CH_X0) & (xs < MOUTH_X + 4)
d_ch = CH_H - np.abs(ys)
# rounded inlet cap
cap = (xs < CH_X0 + CH_H) & (np.hypot(xs - (CH_X0 + CH_H), ys) < CH_H)
in_ch = in_ch & ((xs >= CH_X0 + CH_H) | cap)
d_cap = CH_H - np.hypot(xs - (CH_X0 + CH_H), ys)
d_ch = np.where(xs < CH_X0 + CH_H, d_cap, d_ch)
mouth_open = (np.abs(ys) < CH_H)
water = in_ch | in_cell

def front_of(rpm):
    """('ch', apex x) or ('cell', phi)."""
    if rpm <= P1:
        return ('ch', CH_X0 + (MOUTH_X - CH_X0) * rpm / P1)
    if rpm <= SHIFT:
        return ('cell', PHI_SHIFT * (rpm - P1) / (SHIFT - P1))
    t = min((rpm - SHIFT) / (LIMITER - SHIFT), 1.0)
    return ('cell', PHI_SHIFT + (math.pi - PHI_SHIFT) * t)

def layer(d, delta, p=2.0):
    s = np.clip(1 - d / delta, 0, 1)         # shear above threshold, normalised (Poiseuille: linear)
    return s ** p

def lamb_oseen(cx, cy, rc, gamma, rot=1.0):
    """normalised shear magnitude |dv/dr - v/r| of a Lamb-Oseen vortex; peak at 1.339 rc"""
    r = np.hypot(xs - cx, ys - cy) + 1e-3
    q = (r / rc) ** 2
    v = (1 - np.exp(-q)) / r
    dvdr = (-(1 - np.exp(-q)) / r ** 2) + (2 * r / rc ** 2) * np.exp(-q) / r
    s = np.abs(dvdr - v / r)
    s = s / s.max()
    s = np.clip(s - 0.42, 0, None) / 0.58   # emission only above the threshold shear0
    return gamma * s ** 2

def spiral_tail(cx, cy, rc, sign, length, phase):
    r = np.hypot(xs - cx, ys - cy) + 1e-3
    a = np.arctan2(ys - cy, xs - cx)
    # log spiral r = rc * exp(k * (a + 2 pi n))
    k = 0.22
    t = (np.log(r / rc) / k - sign * a - phase) / (2 * math.pi)
    frac = np.abs(t - np.round(t))
    arm = np.exp(-(frac / 0.035) ** 2) * np.exp(-((r - rc * 2.2) / length) ** 2)
    return arm * (r > rc * 1.1)

def render_state(st):
    rpm, thr = st['rpm'], st['thr']
    E = np.zeros((H, W), np.float32)
    U = 0.35 + 0.65 * thr                       # forcing velocity from throttle (MODEL scale)
    torn = np.clip(1 + 0.35 * STREAK + 0.2 * STREAK2, 0.25, 1.9)
    delta = DELTA * np.clip(1 + 0.3 * STREAK2, 0.6, 1.5)
    kind, f = front_of(rpm)
    at_shift = rpm >= SHIFT
    on_lim = st.get('limiter', False)
    stage = 0.0 if rpm < P1 else min((rpm - P1) / (SHIFT - P1), 1.0)
    gain = 1.0 + 0.6 * stage + (0.5 if at_shift else 0.0)

    # --- channel: Poiseuille wall layers behind a parabolic front (centre leads) ---
    apex = f if kind == 'ch' else MOUTH_X + 400
    lag = 34.0
    xw = apex - lag                              # wall front lags the apex
    behind = np.clip((xw - xs) / 10 + 1, 0, 1)
    ch_light = layer(d_ch, delta) * behind * in_ch
    # stage brightening in the last quarter of the channel
    E += ch_light * U * torn * gain * 1.15
    # meniscus: the parabolic front x = apex - lag * (y/h)^2 is a thin shear layer
    if kind == 'ch':
        xm = apex - lag * (ys / CH_H) ** 2
        men = np.exp(-((xs - xm) / 3.2) ** 2) * in_ch * np.clip(1 - np.abs(ys) / CH_H * 0.4, 0, 1)
        E += men * U * 1.1 * gain
        # tip bead: the exact reading, rank 3
        tip = np.exp(-(((xs - apex) / 5) ** 2 + (ys / 7) ** 2))
        E += tip * 2.2
    # --- cell membrane: Coanda wall jets, split at the mouth, running both ways round ---
    if kind == 'cell':
        jet_front = f
        behind_c = np.clip((jet_front - phi) * 120 + 1, 0, 1)
        mem = layer(d_cell, delta * 0.85) * behind_c * in_cell * ~(in_ch & (xs < MOUTH_X + 2))
        # wall jet decays slowly round the membrane
        mem *= np.clip(1.15 - 0.25 * phi / math.pi, 0, 2)
        E += mem * U * torn * gain * 1.1
        # front bead on each arm (top and bottom)
        for sgn in (-1, 1):
            fx = CX - CA * math.cos(jet_front) * 0.985
            fy = sgn * CB * math.sin(jet_front) * 0.985
            E += np.exp(-(((xs - fx) / 7) ** 2 + ((ys - fy) / 7) ** 2)) * 2.2
        # the mouth lips shed a short shear layer into the cell (the jet splitting)
        for sgn in (-1, 1):
            r = np.hypot(xs - (MOUTH_X + 6), ys - sgn * CH_H)
            E += np.exp(-((r - 16) / 4) ** 2) * (np.sign(xs - MOUTH_X) > 0) * 0.5 * U * gain
    # limiter: wall jets collide at the right pole and roll into two steady eddies
    if on_lim:
        for sgn in (-1, 1):
            E += lamb_oseen(CX + CA - 70, sgn * 64, 26, 1.25)
            E += spiral_tail(CX + CA - 70, sgn * 64, 26, -sgn, 40, 0.3) * 0.55
    # slip vortex pairs torn from the membrane ports (FL, FR, RL, RR)
    for (wheel, amt) in st.get('slip', {}).items():
        ang = {'FL': 135, 'FR': 45, 'RL': -135, 'RR': -45}[wheel]
        a = math.radians(ang)
        px = CX + CA * math.cos(a) * 0.80; py = -CB * math.sin(a) * 0.80
        nx, ny = -math.cos(a), math.sin(a)          # inward
        tx, ty = -ny, nx
        for s in (-1, 1):
            vx = px + nx * 40 + tx * s * 30; vy = py + ny * 40 + ty * s * 30
            E += lamb_oseen(vx, vy, 15 + 6 * amt, 1.1 * amt)
            E += spiral_tail(vx, vy, 15 + 6 * amt, s, 34 + 20 * amt, 1.0 + s) * 0.45 * amt
    # keep the gear and speed glyph boxes free of fluid light (family rule)
    keep = np.ones_like(E)
    gx, gy = GEAR
    keep *= 1 - np.exp(-(((xs - gx) / 95) ** 8 + ((ys - gy) / 118) ** 8))
    sx_, sy_ = SPEED
    keep *= 1 - np.exp(-(((xs - sx_ - 20) / 190) ** 8 + ((ys - sy_) / 64) ** 8))
    E *= keep
    E *= water
    # plankton grain (MODEL): cells flash individually inside the lit layer
    E *= np.clip(0.72 + 0.32 * GRAIN, 0.3, 1.4)
    spark = (SPARK_RNG < E * 0.035) * (1.6 + 1.2 * SPARK_RNG / 0.035)
    E += blur(spark.astype(np.float32), 0.7) * 1.4
    # pole photophore (the limiter strobe, on the membrane at the right pole)
    ph_on = 0.0
    if on_lim:
        ph_on = 1.0 if st.get('strobe_on') else 0.18
    elif at_shift:
        ph_on = 0.85
    elif stage > 0:
        ph_on = 0.15 + 0.45 * stage
    else:
        ph_on = 0.0
    return E, ph_on, at_shift, on_lim, stage

COL_DEEP = np.array([0.00, 0.10, 0.60], np.float32)   # far scatter, 460 nm side
COL_MID = np.array([0.00, 0.55, 1.00], np.float32)    # 475 nm dinoflagellate emission
COL_HOT = np.array([0.72, 0.90, 1.00], np.float32)    # saturated core

def tonemap(E):
    near = blur(E, 2.0)
    mid = blur(E, 9.0)
    far = blur(E, 34.0)
    vfar = blur(E, 90.0)
    rgb = (E[..., None] * 0.55 + near[..., None] * 0.55) * COL_MID
    rgb += mid[..., None] * 0.45 * COL_MID
    rgb += far[..., None] * 0.55 * COL_DEEP
    rgb += vfar[..., None] * 0.22 * COL_DEEP
    hot = np.clip(near - 0.95, 0, None)[..., None] * 0.6 * COL_HOT
    rgb += hot
    rgb = 1 - np.exp(-rgb * 1.25)                 # soft shoulder
    return rgb, far

def srgb(c):
    c = np.clip(c, 0, 1)
    return np.where(c <= 0.0031308, 12.92 * c, 1.055 * np.power(c, 1 / 2.4) - 0.055)

def walls_layer(spill):
    """dark glass walls (static parts, <= 0.20 luminance) lit from the water side."""
    out = np.zeros((H, W, 3), np.float32)
    wt = 13.0
    # channel walls: band outside |y| = h
    ch_wall = (np.abs(ys) >= CH_H) & (np.abs(ys) < CH_H + wt) & (xs > CH_X0 + CH_H) & (xs < MOUTH_X + 2)
    rcap = np.hypot(xs - (CH_X0 + CH_H), ys)
    cap_wall = (xs <= CH_X0 + CH_H) & (rcap >= CH_H) & (rcap < CH_H + wt)
    cell_wall = (d_cell <= 0) & (d_cell > -wt) & ~(mouth_open & (xs < CX))
    wall = (ch_wall | cap_wall | cell_wall).astype(np.float32)
    # rims: 1 px inner (alpha ~28/255 glass rim) and outer
    inner_ch = (np.abs(np.abs(ys) - CH_H) < 0.75) & (xs > CH_X0 + CH_H) & (xs < MOUTH_X + 2)
    inner_cap = (xs <= CH_X0 + CH_H) & (np.abs(rcap - CH_H) < 0.75)
    inner_cell = (np.abs(d_cell) < 0.8) & ~(mouth_open & (xs < CX))
    outer = ((np.abs(np.abs(ys) - (CH_H + wt)) < 0.75) & (xs > CH_X0 + CH_H) & (xs < MOUTH_X - wt)) | \
            ((xs <= CH_X0 + CH_H) & (np.abs(rcap - CH_H - wt) < 0.75)) | \
            ((np.abs(d_cell + wt) < 0.8) & ~((np.abs(ys) < CH_H + wt) & (xs < CX)))
    body = np.array([0.006, 0.008, 0.013], np.float32)
    out += wall[..., None] * body
    # glass body picks up the water light (spill), refracted: RL3-like fall-off onto the housing
    out += (wall * np.clip(spill, 0, 1) * 0.55)[..., None] * np.array([0.05, 0.35, 0.75], np.float32)
    rim = np.array([0.045, 0.058, 0.078], np.float32)
    out += ((inner_ch | inner_cap | inner_cell).astype(np.float32) * 0.85)[..., None] * rim
    out += (outer.astype(np.float32) * 0.55)[..., None] * rim
    return out, wall

def font(w, size):
    f = ImageFont.truetype(FONT, size)
    f.set_variation_by_axes([w])
    return f

def cap_font(w, cap):
    f = font(w, 100); b = f.getbbox('H'); c = b[3] - b[1]
    return font(w, int(round(100 * cap / c)))

def draw_text_centered(d, txt, cx, cy_cap_mid, f, fill):
    b = f.getbbox('H'); cap_top, cap_bot = b[1], b[3]
    tw = d.textlength(txt, font=f)
    d.text((cx - tw / 2, cy_cap_mid - (cap_top + cap_bot) / 2), txt, font=f, fill=fill)

def rpm_to_xy(rpm, side=-1, off=34):
    kind, f = front_of(rpm)
    if kind == 'ch':
        return f, side * (CH_H + off)
    return CX - (CA + off) * math.cos(f), side * (CB + off) * math.sin(f)

def frame(st, name):
    E, ph_on, at_shift, on_lim, stage = render_state(st)
    rgb, far = tonemap(E)
    walls, wallmask = walls_layer(blur(E, 6.0) * 1.2)
    rgb = rgb + walls
    # faint deep-blue in-medium scatter inside the tentacle (Lead · Design R0 nit)
    rgb += (blur(E, 22.0) * in_ch * 0.30)[..., None] * COL_DEEP
    # pole photophore: a 24 x 30 px lens body on the membrane at the right pole.
    # Only the body blinks (RL13: <= 30 px, <= 42 with AA); its glow is steady per state.
    pxp, pyp = CX + CA + 4, 0
    q = np.hypot((xs - pxp) / 12.0, (ys - pyp) / 15.0)
    body = np.clip((1.0 - q) * 12.0 + 0.5, 0, 1)            # 1 px AA edge
    unlit = np.array([0.020, 0.030, 0.045], np.float32)
    rgb += body[..., None] * unlit
    rgb += ((np.abs(q - 1.0) < 0.06).astype(np.float32) * 0.9)[..., None] * np.array([0.12, 0.15, 0.19], np.float32)
    if on_lim:
        glow_lvl = 0.55                                       # steady through on and off
    elif at_shift:
        glow_lvl = 0.85
    else:
        glow_lvl = ph_on
    col = np.array([0.55, 0.85, 1.0], np.float32) if (at_shift or on_lim) else COL_MID
    if glow_lvl > 0:
        rr = np.hypot(xs - pxp, ys - pyp)
        glow = np.exp(-(rr / 16) ** 2) * glow_lvl * 0.9 + np.exp(-(rr / 26) ** 2) * glow_lvl * 0.35
        glow *= (1 - body)                                    # the glow lives outside the body
        rgb += glow[..., None] * col
    core_lvl = ph_on if on_lim else glow_lvl
    if core_lvl > 0:
        core = body * (0.6 + 1.6 * np.exp(-(q / 0.6) ** 2)) * core_lvl
        rgb += core[..., None] * col
    rgb = np.clip(rgb, 0, 1)
    img = (srgb(rgb) * 255 + 0.5).astype(np.uint8)
    full = Image.new('RGB', (3840, 2160), (0, 0, 0))
    full.paste(Image.fromarray(img, 'RGB'), (AX + X0, AY + Y0))
    d = ImageDraw.Draw(full)
    A = lambda x, y: (AX + x, AY + y)
    # printed red zone: thin dark line outside the membrane from shift_rpm to limiter_rpm (static, < 0.20)
    pts = []
    for i in range(41):
        rr = SHIFT + (LIMITER - SHIFT) * i / 40
        x, y = rpm_to_xy(rr, -1, 20)
        pts.append(A(x, y))
    live_red = at_shift or on_lim
    d.line(pts, fill=(150, 22, 30) if live_red else (88, 14, 18), width=4)
    pts2 = [(p[0], 2 * AY - p[1]) for p in pts]
    d.line(pts2, fill=(150, 22, 30) if live_red else (88, 14, 18), width=4)
    # limiter mark at limiter_rpm (right pole, outside)
    d.line([A(CX + CA + 26, -26), A(CX + CA + 26, 26)], fill=(120, 130, 142), width=3)
    # rpm numerals x1000 (cap 22, #6F7D8C), on the outside of the top wall and membrane
    fn = cap_font(600, 22)
    for k in range(1, 10):
        rr = k * 1000.0
        if rr > LIMITER: break
        x, y = rpm_to_xy(rr, -1, 44)
        if k == 9:
            x, y = CX + CA + 58, -2
        elif front_of(rr)[0] == 'cell':
            x, y = rpm_to_xy(rr, -1, 36)
        draw_text_centered(d, str(k), AX + x, AY + y, fn, (0x6F, 0x7D, 0x8C))
        tx0, ty0 = rpm_to_xy(rr, -1, 16)
        tx1, ty1 = rpm_to_xy(rr, -1, 26)
        if k < 9:
            d.line([A(tx0, ty0), A(tx1, ty1)], fill=(0x55, 0x60, 0x6C), width=2)
    fl = cap_font(500, 14)
    d.text(A(CH_X0 + 8, -CH_H - 78), "RPM x1000", font=fl, fill=(0x55, 0x60, 0x6C))
    # gear: Exo 2 800 cap 200, white; a steady cue at the shift point (RL20): the gear takes the hot tint
    fg = cap_font(800, 200)
    gcol = (238, 244, 255)
    if at_shift and not on_lim:
        gcol = (200, 236, 255)
    draw_text_centered(d, st['gear'], AX + GEAR[0], AY + GEAR[1], fg, gcol)
    # speed: Exo 2 300 cap 112, tabular (digits drawn on a fixed advance)
    fs = cap_font(300, 112)
    txt = st['speed']
    adv = fs.getbbox('0')[2] + 1
    total = adv * len(txt)
    sx0 = AX + SPEED[0] - total / 2
    b = fs.getbbox('H')
    for i, ch in enumerate(txt):
        cw = d.textlength(ch, font=fs)
        d.text((sx0 + i * adv + (adv - cw) / 2, AY + SPEED[1] - (b[1] + b[3]) / 2), ch, font=fs, fill=(214, 226, 240))
    fu = cap_font(600, 15)
    bu = fu.getbbox("H"); d.text((sx0 + total + 8, AY + SPEED[1] + 56 - bu[3]), "MPH", font=fu, fill=(0x6F, 0x7D, 0x8C)); print("mph right edge local", sx0 + total + 8 + d.textlength("MPH", font=fu) - AX)
    # brand zone (follows the car): dim, under the tentacle's inlet
    fb = cap_font(600, 16)
    d.text(A(CH_X0 + 8, CH_H + 30), "PORSCHE", font=fb, fill=(0x4E, 0x58, 0x64))
    full.save(os.path.join(OUT, name + '.png'))
    env = full.crop((1200, 1555, 2640, 2115))
    env.save(os.path.join(OUT, name + '_env.png'))
    return full, env

STATES = [
    ('s01_idle',          dict(rpm=900,  thr=0.0, gear='N', speed='0')),
    ('s02_mid_cruise',    dict(rpm=4300, thr=0.3, gear='4', speed='72')),
    ('s03a_buildup',      dict(rpm=7950, thr=1.0, gear='3', speed='96')),
    ('s03b_shift',        dict(rpm=8780, thr=1.0, gear='3', speed='104')),
    ('s03c_limiter_on',   dict(rpm=9000, thr=1.0, gear='3', speed='107', limiter=True, strobe_on=True)),
    ('s03d_limiter_off',  dict(rpm=9000, thr=1.0, gear='3', speed='107', limiter=True, strobe_on=False)),
    ('s04_drift_brake',   dict(rpm=6100, thr=0.45, gear='3', speed='58', slip={'RL': 1.0, 'RR': 0.8, 'FR': 0.45})),
]

if __name__ == '__main__':
    only = sys.argv[1:]
    for name, st in STATES:
        if only and name not in only: continue
        frame(st, name)
        print('wrote', name)
