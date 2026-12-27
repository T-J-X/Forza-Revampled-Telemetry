# IsochromaticLoadPath r2 board: the computed Flamant fringe plate and the state composites.
# Scratch tool for the board (not in the repo). Every fringe pixel is the exact dark-field
# polariscope intensity of Flamant point loads:
#   N = d1 * |cos(phi)| / r          (circles of diameter d1/N tangent at the load)
#   I = sin^2(pi N) * [1 - sin^2(2 eps) * sin^2(2(alpha - eps))]   (both quarter-wave plates turned by eps)
# with fringes thinner than 3 px faded to their mean and N capped at 8 (brief Risk line).
import json, math, os, sys
import numpy as np
from PIL import Image, ImageDraw, ImageFont, ImageFilter

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import geom  # noqa: E402

REPO = os.environ.get("FH6_REPO", r"C:\Users\Terry\Documents\FOV and Dash digtal clusters\.claude\worktrees\dash-isochromatic-load-path-43781f")
OUT = os.path.join(HERE, "..", "..")  # boards\
SS = 2  # supersample for the composite
EX0, EY0, EX1, EY1 = geom.ENV
W, H = int(EX1 - EX0), int(EY1 - EY0)  # 1440 x 560
AX, AY = geom.ANCHOR

PRIMARY = "#9AD8FF"
SECONDARY = "#B8C2CF"
ACCENT = "#FFFFFF"
SHIFT = "#FF5A1F"
INK = "#EAF4FF"
LABEL = "#6F7D8C"  # relative luminance 0.199: 4.98:1 on black, under the 0.20 static cap

LIMITER_RPM = 8700.0
SHIFT_RPM = 0.97 * LIMITER_RPM  # shared default shift point (97 %)
ON_LIMITER_IN = 0.985 * LIMITER_RPM
CELL_STAGES = [0.70, 0.75, 0.80, 0.85, 0.90, 0.95]  # x shift_rpm, outside-in pairs; the centre cell is the shift
WING_D1_AT_SHIFT = 6.0 * (geom.WING_TE - geom.WING_LE)  # order 6 at the trailing edge under the puck
TYRE_D1_STATIC = 90.0  # RESEARCH 4.5: d1 = 90 px x F_i
PLATE_FLOOR = 0.06
PLATE_GAMMA = 0.55  # lifts the weaker glints; the peak stays at PLATE_CAP
PLATE_CAP = 0.19  # brightest rim glint, relative luminance (static cap 0.20)
TYRE_LAMP = 0.55  # rank 4: the patches sit under the gear and speed in the hierarchy
WING_LAMP = 0.75  # rank 3: the tach fan
WING_LAMP_SHIFT = 0.85


def srgb_to_lin(c):
    c = np.asarray(c, dtype=np.float64)
    return np.where(c <= 0.04045, c / 12.92, ((c + 0.055) / 1.055) ** 2.4)


def lin_to_srgb(c):
    c = np.clip(c, 0.0, 1.0)
    return np.where(c <= 0.0031308, c * 12.92, 1.055 * np.power(c, 1 / 2.4) - 0.055)


def hexlin(h):
    h = h.lstrip("#")
    return srgb_to_lin([int(h[i:i + 2], 16) / 255.0 for i in (0, 2, 4)])


def smoothstep(a, b, x):
    t = np.clip((x - a) / (b - a), 0.0, 1.0)
    return t * t * (3 - 2 * t)


def to_px(x, y, ss=SS):
    return ((x - EX0) * ss, (y - EY0) * ss)


def mask(polys, holes=(), ss=SS, aa=4):
    """Coverage of polygons (relative coords) on the ss grid, antialiased."""
    s = ss * aa
    im = Image.new("L", (W * s, H * s), 0)
    d = ImageDraw.Draw(im)
    for p in polys:
        d.polygon([((x - EX0) * s, (y - EY0) * s) for x, y in p], fill=255)
    for p in holes:
        d.polygon([((x - EX0) * s, (y - EY0) * s) for x, y in p], fill=0)
    im = im.resize((W * ss, H * ss), Image.BOX)
    return np.asarray(im, dtype=np.float64) / 255.0


# ---------------------------------------------------------------- telemetry -> loads (RESEARCH 4.4, MODEL)
H_L = 0.5 / 2.6  # CG height / wheelbase
H_T = 0.5 / 1.6  # CG height / track
FRONT_STATIC, REAR_STATIC = 1.04, 0.96
MU = 1.2


def wheel_loads(g_lat, g_long, throttle, brake, drivetrain="rwd"):
    """Normalised loads F_i / (m g / 4) and contact-force tilt psi (deg, + = rearward)."""
    g_lat = max(-2.5, min(2.5, g_lat))
    g_long = max(-2.5, min(2.5, g_long))
    dl = 2.0 * H_L * g_long  # + accelerating: rear gains
    # + g_lat = right turn: the left wheels gain (RESEARCH 4.4 table)
    df = 1.1 * H_T * g_lat
    dr = 0.9 * H_T * g_lat
    F = {"fl": FRONT_STATIC - dl + df, "fr": FRONT_STATIC - dl - df,
         "rl": REAR_STATIC + dl + dr, "rr": REAR_STATIC + dl - dr}
    F = {k: max(0.0, v) for k, v in F.items()}
    psi = {}
    for k, f in F.items():
        front = k[0] == "f"
        if g_long < 0:  # braking, 60/40 bias, force on the tyre points rearward
            ft = 2.0 * (0.6 if front else 0.4) * (-g_long)
            sgn = 1.0
        else:  # traction on the driven axle points forward
            driven = (not front) if drivetrain == "rwd" else front if drivetrain == "fwd" else True
            share = 1.0 if drivetrain != "awd" else 0.5
            ft = (2.0 * share * g_long) if driven else 0.0
            sgn = -1.0
        p = math.degrees(math.atan2(ft, max(f, 1e-6))) if f > 1e-6 else 0.0
        psi[k] = sgn * min(p, math.degrees(math.atan(MU)))
    return F, psi


# ---------------------------------------------------------------- the field
_grid = None


def grid():
    global _grid
    if _grid is None:
        ys, xs = np.mgrid[0:H * SS, 0:W * SS].astype(np.float64)
        _grid = (xs + 0.5) / SS + EX0, (ys + 0.5) / SS + EY0
    return _grid


def flamant(p, u, d1):
    """Fringe order N and principal (radial) direction alpha for a line load at p along u."""
    X, Y = grid()
    rx, ry = X - p[0], Y - p[1]
    r = np.hypot(rx, ry) + 1e-6
    cphi = (rx * u[0] + ry * u[1]) / r
    N = d1 * np.abs(cphi) / r
    alpha = np.arctan2(ry, rx)
    return N, alpha


def fringe_intensity(N, alpha, eps_deg, cap=8.0):
    # fringe period in final px from the gradient on the ss grid
    gy, gx = np.gradient(N)
    gpx = np.hypot(gx, gy) * SS
    period = 1.0 / np.maximum(gpx, 1e-6)
    m = smoothstep(3.0, 5.0, period) * (1.0 - smoothstep(cap - 1.0, cap, N))
    I = 0.5 * (1.0 - m * np.cos(2.0 * math.pi * N))
    e = math.radians(eps_deg)
    iso = 1.0 - (math.sin(2 * e) ** 2) * np.sin(2.0 * (alpha - e)) ** 2
    return I * iso


def rot(u, deg):
    a = math.radians(deg)
    c, s = math.cos(a), math.sin(a)
    return (u[0] * c - u[1] * s, u[0] * s + u[1] * c)


# ---------------------------------------------------------------- text
FONT = os.path.join(REPO, "assets", "fonts", "exo-2", "Exo2[wght].ttf")


def font_for_cap(cap_px, weight):
    f = ImageFont.truetype(FONT, 100)
    try:
        f.set_variation_by_axes([weight])
    except Exception:
        pass
    b = f.getbbox("H")
    ratio = (b[3] - b[1]) / 100.0
    size = int(round(cap_px / ratio))
    f = ImageFont.truetype(FONT, size)
    try:
        f.set_variation_by_axes([weight])
    except Exception:
        pass
    return f


def draw_text_centered(layer, text, cx, base_y, cap, weight, colour_lin, alpha=1.0, tabular=True, anchor="ms"):
    """Draw text into a float RGB layer (premultiplied add) at relative coords; baseline at base_y."""
    f = font_for_cap(cap * SS, weight)
    im = Image.new("L", (W * SS, H * SS), 0)
    d = ImageDraw.Draw(im)
    px, py = to_px(cx, base_y)
    if tabular and text.isdigit():
        adv = max(f.getlength(ch) for ch in "0123456789")
        total = adv * len(text)
        x = px - total / 2
        for ch in text:
            d.text((x + adv / 2, py), ch, font=f, fill=255, anchor="ms")
            x += adv
    else:
        d.text((px, py), text, font=f, fill=255, anchor=anchor)
    a = np.asarray(im, dtype=np.float64) / 255.0 * alpha
    return a, colour_lin


# ---------------------------------------------------------------- states
STATES = [
    dict(name="01_idle", rpm=900.0, gear="N", mph=0, throttle=0.0, brake=0.0, g_lat=0.0, g_long=0.0),
    dict(name="02_mid_cruise", rpm=5200.0, gear="4", mph=118, throttle=0.42, brake=0.0, g_lat=0.18, g_long=0.08),
    dict(name="03_redline_strobe", rpm=8680.0, gear="5", mph=152, throttle=1.0, brake=0.0, g_lat=0.05, g_long=0.42),
    dict(name="04_drift_braking", rpm=7100.0, gear="3", mph=74, throttle=0.30, brake=0.62, g_lat=-0.96, g_long=-0.58),
]


def rpm_x(rpm):
    return -geom.WING_X + 2 * geom.WING_X * max(0.0, min(1.0, rpm / LIMITER_RPM))


def composite(st, plate=None, field_only=False):
    parts = geom.parts()
    pm = {n: (o, h, r) for n, z, o, h, r in parts}
    rgb = np.zeros((H * SS, W * SS, 3))

    def add(a, col, k=1.0):
        rgb[...] += (a * k)[..., None] * col[None, None, :]

    def over(a, col):
        rgb[...] = rgb * (1 - a[..., None]) + a[..., None] * col[None, None, :]

    # 1. the polycarbonate plate (Blender), or 1 px rims if no plate yet
    if plate is not None and not field_only:
        rgb += plate
    elif not field_only:
        rim = np.zeros((H * SS, W * SS))
        im = Image.new("L", (W * SS * 2, H * SS * 2), 0)
        d = ImageDraw.Draw(im)
        for n, z, o, h, r in parts:
            for poly in [o] + list(h):
                pts = [((x - EX0) * SS * 2, (y - EY0) * SS * 2) for x, y in poly]
                d.line(pts + [pts[0]], fill=255, width=SS * 2)
        rim = np.asarray(im.resize((W * SS, H * SS), Image.BOX), dtype=np.float64) / 255.0
        add(rim, hexlin(SECONDARY), 0.25)

    # 2. the field
    eps = 45.0 * max(-1.0, min(1.0, st["g_lat"] / 1.2))
    F, psi = wheel_loads(st["g_lat"], st["g_long"], st["throttle"], st["brake"])
    lamp = hexlin(PRIMARY)
    field_total = np.zeros((H * SS, W * SS))
    for k, (p, u, part) in geom.LOADS.items():
        o, h, r = pm[part]
        mk = mask([o], h)
        # tilt: rearward = +y. For a left tyre u=(1,0); rotating toward +y is +psi; right tyre u=(-1,0) -> -psi
        uu = rot(u, psi[k] if u[0] > 0 else -psi[k])
        N, al = flamant(p, uu, TYRE_D1_STATIC * F[k])
        I = fringe_intensity(N, al, eps) * mk
        field_total += I
        add(I, lamp, TYRE_LAMP)
    # the wing: the puck's point load
    rpm = st["rpm"]
    on_lim = rpm >= ON_LIMITER_IN
    at_shift = rpm >= SHIFT_RPM
    load = min(rpm / SHIFT_RPM, 1.0)
    px = rpm_x(rpm)
    o, h, r = pm["wing_main"]
    mk = mask([o], h)
    N, al = flamant((px, geom.WING_LE), (0.0, 1.0), WING_D1_AT_SHIFT * load)
    Iw = fringe_intensity(N, al, eps) * mk
    wing_col = hexlin(SHIFT) if at_shift else lamp
    add(Iw, wing_col, WING_LAMP_SHIFT if at_shift else WING_LAMP)
    if field_only:
        return rgb

    # 3. lens cells in the flap (unlit lenses come from the plate; lit ones are light inside the lens)
    cells = geom.cell_centres()
    order = []
    n = len(cells)
    for i in range(n // 2):
        order.append((i, n - 1 - i))
    lit = [None] * n
    frac = rpm / SHIFT_RPM
    for stage, (a, b) in enumerate(order):
        if frac >= CELL_STAGES[stage]:
            c = PRIMARY if stage < 4 else ACCENT
            lit[a] = lit[b] = c
    if at_shift:
        lit = [SHIFT] * n
    flap_o, _, _ = pm["wing_flap"]
    flapm = mask([flap_o])
    glow_acc = np.zeros_like(rgb)
    core_acc = np.zeros_like(rgb)
    for (cx, cy), c in zip(cells, lit):
        cm = mask([geom.rrect(cx - geom.CELL_W / 2, cy - geom.CELL_H / 2, cx + geom.CELL_W / 2, cy + geom.CELL_H / 2, geom.CELL_H / 2)])
        if c is None:
            if plate is None:
                add(cm, hexlin(SECONDARY), 0.04)
            continue
        col = hexlin(c)
        # emission core: brightest along the lens axis, falling off to the rim
        X, Y = grid()
        dx = np.clip(np.abs(X - cx) / (geom.CELL_W / 2), 0, 1)
        dy = np.clip(np.abs(Y - cy) / (geom.CELL_H / 2), 0, 1)
        core = (1.0 - 0.55 * dx ** 2) * (1.0 - 0.6 * dy ** 2)
        core_acc += (cm * core)[..., None] * col[None, None, :]
        glow_acc += cm[..., None] * col[None, None, :]
    if np.any(glow_acc):
        g = np.stack([np.asarray(Image.fromarray((glow_acc[..., i] * 255).astype(np.uint8)).filter(ImageFilter.GaussianBlur(7 * SS)), dtype=np.float64) / 255.0 for i in range(3)], -1)
        spill = 0.55 * flapm[..., None] + 0.12 * (1 - flapm[..., None])
        rgb += g * spill * 1.4
        rgb[...] = rgb * (1 - np.clip(core_acc.max(-1, keepdims=True), 0, 1) * 0.9) + core_acc * 1.15

    # 4. the leading-edge scale: ticks, numerals, the red zone and the limiter mark
    lab = hexlin(LABEL)
    tick = Image.new("L", (W * SS, H * SS), 0)
    d = ImageDraw.Draw(tick)
    for k in range(0, 18):
        rr = k * 500.0
        if rr > LIMITER_RPM:
            break
        x = rpm_x(rr)
        major = k % 2 == 0
        y0 = geom.WING_LE - (9 if major else 5)
        X0, Y0 = to_px(x, y0)
        X1, Y1 = to_px(x, geom.WING_LE - 1)
        d.line([(X0, Y0), (X1, Y1)], fill=255, width=int(1.5 * SS))
    add(np.asarray(tick, dtype=np.float64) / 255.0, lab, 1.0)
    for k in range(1, 9):
        a, col = draw_text_centered(None, str(k), rpm_x(k * 1000.0), geom.WING_LE - 12, 21, 600, lab)
        add(a, col, 1.0)
    # red zone shift_rpm .. limiter_rpm on the leading edge (dim at rest, full from the shift)
    rz = Image.new("L", (W * SS, H * SS), 0)
    d = ImageDraw.Draw(rz)
    X0, Y0 = to_px(rpm_x(SHIFT_RPM), geom.WING_LE - 3)
    X1, Y1 = to_px(rpm_x(LIMITER_RPM), geom.WING_LE)
    d.rectangle([X0, Y0, X1, Y1], fill=255)
    X0, Y0 = to_px(rpm_x(LIMITER_RPM) - 1.5, geom.WING_LE - 14)
    X1, Y1 = to_px(rpm_x(LIMITER_RPM) + 1.5, geom.WING_LE)
    d.rectangle([X0, Y0, X1, Y1], fill=255)
    add(np.asarray(rz, dtype=np.float64) / 255.0, hexlin(SHIFT), 1.0 if at_shift else 0.6)

    # 5. the puck: the point load, an emissive indenter on the leading edge
    X, Y = grid()
    rr = np.hypot(X - px, Y - geom.WING_LE)
    core = 1.0 - smoothstep(6.0, 7.5, rr)
    halo = np.exp(-(rr / 16.0) ** 2) * 0.55
    pc = hexlin(SHIFT) if at_shift else hexlin(PRIMARY)
    add(halo, pc, 1.0)
    over(core, hexlin(ACCENT) * 0.95)

    # 6. halo cue at the shift point: the cockpit opening rim lights steady in the shift tint
    tub_o, tub_h, _ = pm["tub"]
    if at_shift:
        hr = Image.new("L", (W * SS * 2, H * SS * 2), 0)
        d = ImageDraw.Draw(hr)
        pts = [((x - EX0) * SS * 2, (y - EY0) * SS * 2) for x, y in tub_h[0]]
        d.line(pts + [pts[0]], fill=255, width=3 * SS * 2)
        hra = np.asarray(hr.resize((W * SS, H * SS), Image.BOX), dtype=np.float64) / 255.0
        add(hra, hexlin(SHIFT), 0.9)
        hrg = np.asarray(Image.fromarray((hra * 255).astype(np.uint8)).filter(ImageFilter.GaussianBlur(6 * SS)), dtype=np.float64) / 255.0
        add(hrg, hexlin(SHIFT), 0.5)

    # 7. gear on its dimming pad in the tub; speed on the engine cover
    pad = np.exp(-(((X - 0) / 118.0) ** 2 + ((Y + 30) / 118.0) ** 2) ** 1.6)
    rgb[...] *= (1 - 0.85 * pad)[..., None]
    gcol = hexlin(SECONDARY) * 0.62 if st["gear"] == "N" else hexlin(INK)
    a, _ = draw_text_centered(None, st["gear"], 0, 70, 200, 800, gcol, tabular=False)
    over(a, gcol)
    spad = np.exp(-(((X - 0) / 130.0) ** 2 + ((Y - 146) / 52.0) ** 2) ** 1.6)
    rgb[...] *= (1 - 0.8 * spad)[..., None]
    scol = hexlin(INK) * 0.92
    a, _ = draw_text_centered(None, str(st["mph"]), 0, 184, 78, 300, scol)
    over(a, scol)
    a, _ = draw_text_centered(None, "MPH", 0, 202, 12, 600, lab, tabular=False)
    add(a, lab)

    # 8. logo zone: the brand on the rear wing, as a livery (wordmark or square emblem)
    brand = st.get("brand", "porsche_mono.png")
    try:
        logo = Image.open(os.path.join(REPO, "assets", "logos", brand)).convert("RGBA")
        box_w, box_h = (300, 20) if logo.width > 2 * logo.height else (26, 26)
        logo.thumbnail((int(box_w * SS), int(box_h * SS)), Image.LANCZOS)
        la = np.zeros((H * SS, W * SS))
        lx, ly = to_px(0, 223)
        arr = np.asarray(logo, dtype=np.float64)[..., 3] / 255.0
        lh, lw = arr.shape
        x0, y0 = int(lx - lw / 2), int(ly - lh / 2)
        la[y0:y0 + lh, x0:x0 + lw] = arr
        add(la, lab, 1.0)
    except FileNotFoundError:
        pass
    return rgb


def finish(rgb, path_full, path_crop=None):
    rgb = rgb.reshape(H, SS, W, SS, 3).mean(axis=(1, 3))
    s = (lin_to_srgb(rgb) * 255.0 + 0.5).astype(np.uint8)
    crop = Image.fromarray(s, "RGB")
    full = Image.new("RGB", (3840, 2160), (0, 0, 0))
    full.paste(crop, (int(AX + EX0), int(AY + EY0)))
    full.save(path_full)
    if path_crop:
        crop.save(path_crop)
    return full, crop


def load_plate(path):
    if not path or not os.path.exists(path):
        return None
    im = Image.open(path)
    a = np.asarray(im, dtype=np.float64)
    a = a / (65535.0 if a.max() > 255 else 255.0)
    a = a[..., :3]
    lin = srgb_to_lin(a)
    lum = lin @ np.array([0.2126, 0.7152, 0.0722])
    p = np.percentile(lum, 99.95)
    # tone: keep the peak glint at PLATE_CAP, lift the weaker bevel glints so the whole plate reads
    t = np.clip(lin / max(p, 1e-6), 0.0, 1.0)
    t = np.clip((t - PLATE_FLOOR) / (1.0 - PLATE_FLOOR), 0.0, 1.0)  # drop the denoiser's low mottle on the flat faces
    lin = PLATE_CAP * np.power(t, PLATE_GAMMA)
    out = np.stack([np.asarray(Image.fromarray(lin[..., i].astype(np.float32), "F").resize((W * SS, H * SS), Image.BICUBIC)) for i in range(3)], -1)
    return np.clip(out, 0, None)


if __name__ == "__main__":
    tag = sys.argv[1] if len(sys.argv) > 1 else "r2"
    pdir = sys.argv[2] if len(sys.argv) > 2 else None
    plates = {t: load_plate(os.path.join(pdir, f"plate_{t}.png")) for t in ("neutral", "gswing")} if pdir else {"neutral": None, "gswing": None}
    os.makedirs(os.path.join(OUT, "r2"), exist_ok=True)
    for st in STATES:
        plate = plates["gswing"] if abs(st["g_lat"]) > 0.5 else plates["neutral"]
        rgb = composite(st, plate)
        finish(rgb, os.path.join(OUT, "r2", f"{tag}_{st['name']}.png"), os.path.join(OUT, "r2", f"{tag}_{st['name']}_env.png"))
        fo = composite(st, None, field_only=True)
        finish(fo, os.path.join(OUT, "r2", f"{tag}_{st['name']}_field_plate.png"))
        F, psi = wheel_loads(st["g_lat"], st["g_long"], st["throttle"], st["brake"])
        print(st["name"], {k: round(v, 3) for k, v in F.items()}, "sum", round(sum(F.values()), 6), {k: round(v, 1) for k, v in psi.items()})
