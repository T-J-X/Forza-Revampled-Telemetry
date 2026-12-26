"""ChronoMultiverse r6 board generator (scratch tool, not a repo file).
Writes 3840x2160 SVG boards for states 02 (mid cruise), 03 (shift) and 04 (limiter)."""
import math, sys, os

OUT = sys.argv[1] if len(sys.argv) > 1 else "."

# ---- geometry (frame px) ---------------------------------------------------
CX, APEX_Y, HALF, RISE = 1920.0, 1680.0, 684.0, 50.0
R = (HALF * HALF + RISE * RISE) / (2 * RISE)
CY = APEX_Y + R
X0, X9 = 1236.0, 2604.0          # 0 and 9000 rpm on the rail
PX_PER_K = (X9 - X0) / 9.0
RAIL_L, RAIL_R = 1226.0, 2614.0
RAIL_T = 16.0
LIMITER = 8700.0
SHIFT = 0.97 * LIMITER
STAGE1 = 0.75 * SHIFT
SHIFT_HEX = "#FF5A1F"   # fluidGenerative shift
PRIMARY = "#9AD8FF"     # fluidGenerative primary
WARN_DIM = "#A51E28"    # warning #FF2D3A held under the 0.20 static cap
LABEL = "#797B7F"       # ~0.19 relative luminance (cap 0.20)


def ytop(x):
    return CY - math.sqrt(R * R - (x - CX) ** 2)


def xr(rpm):
    return X0 + rpm / 1000.0 * PX_PER_K


def slope(x):
    return (x - CX) / math.sqrt(R * R - (x - CX) ** 2)


def f(v):
    return f"{v:.2f}"


def cub(p0, p1, p2, p3, t):
    u = 1 - t
    return (u**3 * p0[0] + 3 * u * u * t * p1[0] + 3 * u * t * t * p2[0] + t**3 * p3[0],
            u**3 * p0[1] + 3 * u * u * t * p1[1] + 3 * u * t * t * p2[1] + t**3 * p3[1])


def bez(p0, p1, p2, t):
    a = (1 - t) ** 2
    b = 2 * (1 - t) * t
    c = t * t
    return (a * p0[0] + b * p1[0] + c * p2[0], a * p0[1] + b * p1[1] + c * p2[1])


# ---- a ferrofluid cone -------------------------------------------------------
def cone(bx, by, b, h, lean_deg, rank, extra=None):
    """One spike: lit body, rims on its own edges, specular down the lit flank,
    tip highlight at the rim's end, base ring. rank 0 = front, 1 = back."""
    th = math.radians(lean_deg)
    cs, sn = math.cos(th), math.sin(th)

    def P(u, v):  # v = height above base (px, up); the spike turns about its base along felt G
        return (bx + u * cs + v * sn, by - (v * cs - u * sn))

    bl, br, tip = P(-b, 0), P(b, 0), P(0, h)
    cl1, cl2 = P(-b * 0.50, h * 0.07), P(-b * 0.24, h * 0.42)
    cr1, cr2 = P(b * 0.50, h * 0.07), P(b * 0.24, h * 0.42)
    s = []
    gid = "cbF" if rank == 0 else "cbB"
    s.append(f'<path d="M{f(bl[0])},{f(bl[1])} C{f(cl1[0])},{f(cl1[1])} {f(cl2[0])},{f(cl2[1])} {f(tip[0])},{f(tip[1])} '
             f'C{f(cr2[0])},{f(cr2[1])} {f(cr1[0])},{f(cr1[1])} {f(br[0])},{f(br[1])} Z" fill="url(#{gid})"/>')
    if extra:
        s.append(f'<path d="M{f(bl[0])},{f(bl[1])} C{f(cl1[0])},{f(cl1[1])} {f(cl2[0])},{f(cl2[1])} {f(tip[0])},{f(tip[1])} '
                 f'C{f(cr2[0])},{f(cr2[1])} {f(cr1[0])},{f(cr1[1])} {f(br[0])},{f(br[1])} Z" fill="url(#{extra})"/>')
    if rank == 0:
        lit, dim, lw, dw = "#C9CDD2", "#9EA2A7", 2.1, 1.6
    else:
        lit, dim, lw, dw = "#7E8288", "#686B70", 1.2, 1.0
    s.append(f'<path d="M{f(bl[0])},{f(bl[1])} C{f(cl1[0])},{f(cl1[1])} {f(cl2[0])},{f(cl2[1])} {f(tip[0])},{f(tip[1])}" '
             f'fill="none" stroke="{lit}" stroke-width="{lw}" stroke-linecap="round"/>')
    s.append(f'<path d="M{f(br[0])},{f(br[1])} C{f(cr1[0])},{f(cr1[1])} {f(cr2[0])},{f(cr2[1])} {f(tip[0])},{f(tip[1])}" '
             f'fill="none" stroke="{dim}" stroke-width="{dw}" stroke-linecap="round"/>')
    if rank == 0:
        # specular sliver inside the lit flank, from 22% height to the tip
        left, right = [], []
        n = 14
        for i in range(n + 1):
            t = 0.22 + (1.0 - 0.22) * i / n
            px, py = cub(bl, cl1, cl2, tip, t)
            inset = b * 0.22 * (1 - t) + 0.9
            w = 3.4 * (1 - t) + 0.3
            left.append((px + inset, py))
            right.append((px + inset + w, py))
        pts = left + right[::-1]
        d = "M" + " L".join(f"{f(x)},{f(y)}" for x, y in pts) + " Z"
        s.append(f'<path d="{d}" fill="#E2E6EA" fill-opacity="0.95"/>')
        # tip highlight at the rim's end
        s.append(f'<circle cx="{f(tip[0])}" cy="{f(tip[1] + 0.6)}" r="2.1" fill="#ECEFF3"/>')
        # base ring where the spike leaves the pool
        s.append(f'<path d="M{f(bx - b * 0.92)},{f(by - 0.5)} Q{f(bx)},{f(by + 5.0)} {f(bx + b * 0.92)},{f(by - 0.5)}" '
                 f'fill="none" stroke="#9EA2A8" stroke-width="1.3" stroke-opacity="0.85"/>')
    return "\n".join(s)


# ---- one board ---------------------------------------------------------------
def board(state):
    if state == "02_mid_cruise":
        rpm, h, b, lean, gear, speed = 5200.0, 70.0, 22.0, 10.0, "4", "118"
    elif state == "03_shift":
        rpm, h, b, lean, gear, speed = 8500.0, 90.0, 23.0, 0.0, "3", "97"
    else:  # 04_limiter
        rpm, h, b, lean, gear, speed = 8700.0, 92.0, 23.0, 0.0, "3", "99"
    front = xr(rpm)
    on_shift = rpm >= SHIFT
    on_limiter = rpm >= 0.985 * LIMITER
    o = []
    o.append('<svg xmlns="http://www.w3.org/2000/svg" width="3840" height="2160" viewBox="0 0 3840 2160">')
    o.append("<defs>")
    o.append('<linearGradient id="cbF" x1="0" y1="0" x2="1" y2="0">'
             '<stop offset="0" stop-color="#50555D"/><stop offset="0.45" stop-color="#3A3D43"/>'
             '<stop offset="1" stop-color="#232529"/></linearGradient>')
    o.append('<linearGradient id="cbB" x1="0" y1="0" x2="1" y2="0">'
             '<stop offset="0" stop-color="#2A2C31"/><stop offset="1" stop-color="#17181B"/></linearGradient>')
    o.append(f'<linearGradient id="shiftRefl" x1="0" y1="1" x2="0" y2="0">'
             f'<stop offset="0" stop-color="{SHIFT_HEX}" stop-opacity="0.42"/>'
             f'<stop offset="0.45" stop-color="{SHIFT_HEX}" stop-opacity="0"/></linearGradient>')
    o.append('<linearGradient id="rail" x1="0" y1="0" x2="0" y2="1">'
             '<stop offset="0" stop-color="#34373D"/><stop offset="0.35" stop-color="#202226"/>'
             '<stop offset="1" stop-color="#101113"/></linearGradient>')
    o.append('<linearGradient id="iron" x1="0" y1="0" x2="1" y2="0">'
             '<stop offset="0" stop-color="#141517"/><stop offset="0.3" stop-color="#2E3035"/>'
             '<stop offset="1" stop-color="#121315"/></linearGradient>')
    o.append('<linearGradient id="puckTop" x1="0" y1="0" x2="0" y2="1">'
             '<stop offset="0" stop-color="#2E3238"/><stop offset="1" stop-color="#16181B"/></linearGradient>')
    o.append('<linearGradient id="drop" x1="0" y1="0" x2="1" y2="0">'
             '<stop offset="0" stop-color="#6C717A"/><stop offset="1" stop-color="#43474E"/></linearGradient>')
    fade_end = min(front + 420.0, 2450.0)
    o.append(f'<linearGradient id="menFade" gradientUnits="userSpaceOnUse" x1="{f(front)}" y1="0" x2="{f(max(fade_end, front + 1))}" y2="0">'
             '<stop offset="0" stop-color="#9EA2A8" stop-opacity="0.85"/>'
             '<stop offset="1" stop-color="#9EA2A8" stop-opacity="0"/></linearGradient>')
    o.append('<filter id="glow" x="-80%" y="-200%" width="260%" height="500%">'
             '<feGaussianBlur stdDeviation="5"/></filter>')
    o.append('<filter id="glowWide" x="-100%" y="-300%" width="300%" height="700%">'
             '<feGaussianBlur stdDeviation="9"/></filter>')
    o.append("</defs>")
    o.append('<rect width="3840" height="2160" fill="#000000"/>')

    # ---- electromagnet end cores (rail supports) ----
    for cx in (1252.0, 2588.0):
        top, bot = ytop(cx) + RAIL_T - 2, 1996.0
        o.append(f'<rect x="{f(cx - 22)}" y="{f(top)}" width="44" height="{f(bot - top)}" fill="url(#iron)"/>')
        y = top + 14
        sec = 0
        while y < bot - 14:
            # bobbin section of ~34 px windings, 4 px gap
            for j in range(8):
                yy = y + j * 4.2
                if yy > bot - 14:
                    break
                col = "#7A5538" if j % 2 == 0 else "#5E4230"
                o.append(f'<path d="M{f(cx - 31)},{f(yy)} Q{f(cx)},{f(yy + 3.2)} {f(cx + 31)},{f(yy)}" '
                         f'fill="none" stroke="{col}" stroke-width="1.6"/>')
            o.append(f'<rect x="{f(cx - 31)}" y="{f(y - 2)}" width="62" height="34" fill="none"/>')
            o.append(f'<line x1="{f(cx - 22)}" y1="{f(y - 2.5)}" x2="{f(cx + 22)}" y2="{f(y - 2.5)}" stroke="#0B0C0D" stroke-width="2"/>')
            y += 38
            sec += 1
        o.append(f'<rect x="{f(cx - 34)}" y="{f(top)}" width="68" height="7" rx="1.5" fill="#26282C" stroke="#3E4147" stroke-width="1"/>')
        o.append(f'<rect x="{f(cx - 36)}" y="{f(bot)}" width="72" height="8" rx="1.5" fill="#1F2124" stroke="#3A3D42" stroke-width="1"/>')
        # winding highlight streak (studio key from the left)
        o.append(f'<rect x="{f(cx - 20)}" y="{f(top + 12)}" width="5" height="{f(bot - top - 24)}" fill="#A07250" fill-opacity="0.22"/>')

    # ---- upright tick row (zero-G reference) behind the crown ----
    for k in range(1, 18):
        x = xr(k * 500.0)
        yt = ytop(x)
        o.append(f'<line x1="{f(x)}" y1="{f(yt - 1)}" x2="{f(x)}" y2="{f(yt - (11 if k % 2 == 0 else 7))}" '
                 f'stroke="#56595E" stroke-width="1.4"/>')

    # ---- crown: back rank, pool, front rank ----
    pitch = 30.0
    pool_d = 9.0
    refl = "shiftRefl" if on_shift else None

    def h_at(x, base_h):
        # front roll-off over the last two spikes; ferrosoliton dip at the limiter
        d = front - x
        m = 1.0
        if d < 0:
            return 0.0
        if d < pitch * 0.5:
            m = 0.42
        elif d < pitch * 1.5:
            m = 0.74
        if on_limiter:
            sx = SOL_X
            dd = abs(x - sx)
            if dd < 26:
                return 0.0
            if dd < 80:
                m *= 0.35 + 0.65 * (dd - 26) / 54
        return base_h * m

    global SOL_X
    SOL_X = xr(8560.0)

    xs_back = []
    x = 1282.0 + pitch / 2
    while x <= front - 4:
        xs_back.append(x)
        x += pitch
    for x in xs_back:
        hh = h_at(x, h * 0.80)
        if hh > 6:
            o.append(cone(x, ytop(x) - pool_d - 3, b * 0.86, hh, lean, 1))

    # pool body (crown region) + thin film past the front
    pts_top = []
    x = 1278.0
    pool_end = max(front + 60.0, fade_end) if not on_limiter else 2560.0
    while x <= min(2560.0, pool_end):
        if x <= front:
            d = pool_d
        else:
            d = max(2.0, pool_d - (x - front) * 0.12)
        if on_limiter and abs(x - SOL_X) < 60:
            d = pool_d * (0.45 + 0.55 * abs(x - SOL_X) / 60)
        pts_top.append((x, ytop(x) - d))
        x += 4.0
    pts_bot = [(px, ytop(px) + 0.5) for px, _ in pts_top][::-1]
    d = "M" + " L".join(f"{f(a)},{f(c)}" for a, c in pts_top + pts_bot) + " Z"
    o.append(f'<path d="{d}" fill="#0A0B0D"/>')
    # pool surface sheen: crown region solid, past the front fades to nothing
    crown_pts = [(a, c) for a, c in pts_top if a <= front]
    past_pts = [(a, c) for a, c in pts_top if front <= a <= fade_end]
    if len(crown_pts) > 1:
        o.append('<path d="M' + " L".join(f"{f(a)},{f(c)}" for a, c in crown_pts) +
                 '" fill="none" stroke="#7E8288" stroke-width="1.3"/>')
    if len(past_pts) > 1:
        # taper: width shrinks along with the opacity, no vertical end
        o.append('<path d="M' + " L".join(f"{f(a)},{f(c)}" for a, c in past_pts) +
                 '" fill="none" stroke="url(#menFade)" stroke-width="1.3" stroke-linecap="round"/>')

    xs_front = []
    x = 1282.0
    while x <= front:
        xs_front.append(x)
        x += pitch
    for x in xs_front:
        hh = h_at(x, h)
        if hh > 6:
            r = refl if (on_shift and x >= xr(STAGE1)) else None
            o.append(cone(x, ytop(x) - pool_d + 1, b, hh, lean, 0, r))

    if on_limiter:
        # ferrosoliton: one tall spike at the redline end, steady in shift, with its dip
        sx = SOL_X
        sy = ytop(sx) - pool_d * 0.45 + 1
        sh, sb = 170.0, 30.0
        o.append(cone(sx, sy, sb, sh, 0.0, 0, "shiftRefl"))
        # steady shift light on its rims (the spike carries the shift colour, no strobe)
        bl, br, tip = (sx - sb, sy), (sx + sb, sy), (sx, sy - sh)
        cl, cr = (sx - sb * 0.2, sy - sh * 0.3), (sx + sb * 0.2, sy - sh * 0.3)
        o.append(f'<path d="M{f(bl[0])},{f(bl[1])} Q{f(cl[0])},{f(cl[1])} {f(tip[0])},{f(tip[1])} '
                 f'Q{f(cr[0])},{f(cr[1])} {f(br[0])},{f(br[1])}" fill="none" stroke="{SHIFT_HEX}" '
                 f'stroke-width="2.2" stroke-linejoin="round"/>')
        o.append(f'<ellipse cx="{f(sx)}" cy="{f(sy + 1)}" rx="54" ry="5" fill="none" stroke="#B4B8BE" stroke-width="1.3" stroke-opacity="0.8"/>')

    # zero-G plumb mark at the crown front
    if lean != 0.0:
        px = front + 14
        o.append(f'<line x1="{f(px)}" y1="{f(ytop(px) - 4)}" x2="{f(px)}" y2="{f(ytop(px) - h - 30)}" '
                 f'stroke="#5C5F64" stroke-width="1.3" stroke-dasharray="5 5"/>')
        o.append(f'<line x1="{f(px - 6)}" y1="{f(ytop(px) - h - 30)}" x2="{f(px + 6)}" y2="{f(ytop(px) - h - 30)}" '
                 f'stroke="#5C5F64" stroke-width="1.3"/>')

    # ---- rail ----
    top_pts, bot_pts = [], []
    x = RAIL_L
    while x <= RAIL_R + 0.1:
        top_pts.append((x, ytop(x)))
        bot_pts.append((x, ytop(x) + RAIL_T))
        x += 6.0
    d = "M" + " L".join(f"{f(a)},{f(c)}" for a, c in top_pts + bot_pts[::-1]) + " Z"
    o.append(f'<path d="{d}" fill="url(#rail)"/>')
    o.append('<path d="M' + " L".join(f"{f(a)},{f(c)}" for a, c in top_pts) +
             '" fill="none" stroke="#4E5259" stroke-width="1.3"/>')
    # red sector: shift_rpm to limiter_rpm, under the static cap until stage 3
    rs = [(a, c) for a, c in top_pts if xr(SHIFT) <= a <= xr(LIMITER)]
    rs = [(xr(SHIFT), ytop(xr(SHIFT)))] + rs + [(xr(LIMITER), ytop(xr(LIMITER)))]
    red = "#FF2D3A" if on_shift else WARN_DIM
    o.append('<path d="M' + " L".join(f"{f(a)},{f(c + 2)}" for a, c in rs) +
             f'" fill="none" stroke="{red}" stroke-width="3"/>')
    # major ticks through the rail face
    for k in range(1, 9):
        x = xr(k * 1000.0)
        o.append(f'<line x1="{f(x)}" y1="{f(ytop(x) + 3)}" x2="{f(x)}" y2="{f(ytop(x) + RAIL_T - 2)}" '
                 f'stroke="#6C6F74" stroke-width="1.6"/>')
    # limiter mark at limiter_rpm
    xl = xr(LIMITER)
    o.append(f'<line x1="{f(xl)}" y1="{f(ytop(xl) - 2)}" x2="{f(xl)}" y2="{f(ytop(xl) + RAIL_T + 4)}" '
             f'stroke="{red}" stroke-width="2"/>')

    # ---- twelve pole caps set in the rail face (the field source; the shift lights) ----
    xa, xb = xr(STAGE1), xr(LIMITER)
    lit_n = 0
    if rpm >= STAGE1:
        lit_n = 12 if on_shift else int(12 * (rpm - STAGE1) / (SHIFT - STAGE1))
    for i in range(12):
        x = xa + (xb - xa) * i / 11.0
        y = ytop(x) + RAIL_T * 0.5
        ang = math.degrees(math.atan(slope(x)))
        g = f'transform="rotate({f(ang)} {f(x)} {f(y)})"'
        if on_shift:
            col = SHIFT_HEX
        elif i < lit_n:
            col = PRIMARY
        else:
            col = None
        if col:
            o.append(f'<ellipse cx="{f(x)}" cy="{f(y)}" rx="19" ry="10" fill="{col}" fill-opacity="0.75" filter="url(#glowWide)" {g}/>')
            o.append(f'<rect x="{f(x - 12)}" y="{f(y - 5.5)}" width="24" height="11" rx="5.5" fill="{col}" filter="url(#glow)" {g}/>')
            o.append(f'<rect x="{f(x - 11)}" y="{f(y - 4.5)}" width="22" height="9" rx="4.5" fill="{col}" stroke="#3A2618" stroke-width="0.8" {g}/>')
            o.append(f'<rect x="{f(x - 8)}" y="{f(y - 2.4)}" width="16" height="4.8" rx="2.4" fill="#FFEFE6" fill-opacity="0.95" {g}/>')
        else:
            o.append(f'<rect x="{f(x - 9)}" y="{f(y - 3.5)}" width="18" height="7" rx="3.5" fill="#141517" stroke="#26282C" stroke-width="0.9" {g}/>')

    # ---- numerals (Exo 2 bold, +15%) ----
    for k in range(1, 9):
        x = xr(k * 1000.0)
        fill = "#C2303A" if (on_shift and k * 1000 >= SHIFT - 500) else LABEL
        if k == 8 and not on_shift:
            fill = LABEL
        o.append(f'<text x="{f(x)}" y="{f(ytop(x) + RAIL_T + 40)}" font-family="Exo 2" font-weight="800" '
                 f'font-size="48" fill="{fill}" text-anchor="middle">{k}</text>')
    o.append(f'<text x="1300" y="1806" font-family="Exo 2" font-weight="800" font-size="30" fill="{LABEL}" '
             f'letter-spacing="0.5">×1000 r/min</text>')

    # ---- pole piece + gear ----
    pcx, pcy = 1920.0, 1918.0
    o.append(f'<path d="M{f(pcx - 150)},{f(pcy)} L{f(pcx - 150)},{f(pcy + 22)} A150,22 0 0 0 {f(pcx + 150)},{f(pcy + 22)} '
             f'L{f(pcx + 150)},{f(pcy)} Z" fill="#0F1012"/>')
    o.append(f'<ellipse cx="{f(pcx)}" cy="{f(pcy)}" rx="150" ry="22" fill="url(#puckTop)" stroke="#5C6168" stroke-width="1.5"/>')
    # micro-spikes on the pole piece's back rim
    for i in range(18):
        a = math.pi + math.pi * (i + 0.5) / 18.0
        mx = pcx + 146 * math.cos(a)
        my = pcy + 20 * math.sin(a)
        if abs(mx - pcx) < 80:
            continue
        o.append(cone(mx, my + 1, 4.6, 8.0, lean * 0.6, 1))
    if on_shift:
        # steady cue at the gear: the pole piece's front rim takes the shift colour
        o.append(f'<path d="M{f(pcx - 150)},{f(pcy)} A150,22 0 0 0 {f(pcx + 150)},{f(pcy)}" fill="none" '
                 f'stroke="{SHIFT_HEX}" stroke-width="7" stroke-opacity="0.55" filter="url(#glow)"/>')
        o.append(f'<path d="M{f(pcx - 150)},{f(pcy)} A150,22 0 0 0 {f(pcx + 150)},{f(pcy)}" fill="none" '
                 f'stroke="{SHIFT_HEX}" stroke-width="2.2"/>')
    o.append(f'<text x="{f(pcx)}" y="1930" font-family="Exo 2" font-weight="800" font-size="286" fill="#000000" '
             f'stroke="#000000" stroke-width="12" stroke-linejoin="round" text-anchor="middle">{gear}</text>')
    o.append(f'<text x="{f(pcx)}" y="1930" font-family="Exo 2" font-weight="800" font-size="286" fill="#F4F6FA" '
             f'text-anchor="middle">{gear}</text>')

    # ---- speed ----
    o.append(f'<text x="1912" y="2072" font-family="Exo 2" font-weight="300" font-size="143" fill="#F2F4F8" '
             f'text-anchor="middle">{speed}</text>')
    mx_ = 1912 + len(speed) * 43 + 22
    o.append(f'<text x="{mx_}" y="2070" font-family="Exo 2" font-weight="800" font-size="35" fill="{LABEL}" '
             f'letter-spacing="2">MPH</text>')

    # ---- slip: four ferro-drops in the car footprint ----
    spikes = {"02_mid_cruise": (1, 1, 2, 1), "03_shift": (0, 0, 3, 3), "04_limiter": (0, 0, 2, 2)}[state]
    o.append('<path d="M2322,1902 L2330,1893 L2338,1902" fill="none" stroke="#6A6D72" stroke-width="2"/>')
    rims = {"02_mid_cruise": ("#959A9F", "#959A9F", "#AEB2B8", "#A2A6AB"),
            "03_shift": ("#777A7E", "#777A7E", "#BCC0C5", "#BCC0C5"),
            "04_limiter": ("#777A7E", "#777A7E", "#B4B8BD", "#B4B8BD")}[state]
    for ((dx, dy), n), rim in zip(zip(((2296, 1946), (2364, 1946), (2296, 2030), (2364, 2030)), spikes), rims):
        w, hgt = 20.0, 13.0
        o.append(f'<path d="M{dx - w},{dy} C{dx - w},{dy - hgt * 1.25} {dx + w},{dy - hgt * 1.25} {dx + w},{dy} Z" '
                 f'fill="url(#drop)"/>')
        o.append(f'<path d="M{dx - w},{dy} C{dx - w},{dy - hgt * 1.25} {dx + w},{dy - hgt * 1.25} {dx + w},{dy}" '
                 f'fill="none" stroke="{rim}" stroke-width="2.6"/>')
        o.append(f'<line x1="{dx - w - 3}" y1="{dy}" x2="{dx + w + 3}" y2="{dy}" stroke="#55585D" stroke-width="1.4"/>')
        for j in range(n):
            sxj = dx + (j - (n - 1) / 2.0) * 9.0
            o.append(cone(sxj, dy - hgt * 0.86, 3.8, 9.0 + 2.0 * (n > 1), 0.0, 0))
    o.append(f'<text x="2330" y="2076" font-family="Exo 2" font-weight="800" font-size="35" fill="{LABEL}" '
             f'letter-spacing="3" text-anchor="middle">SLIP</text>')

    # ---- logo zone ----
    o.append(f'<text x="1370" y="2062" font-family="Exo 2" font-weight="800" font-size="32" fill="{LABEL}" '
             f'letter-spacing="7" text-anchor="middle">PORSCHE</text>')

    o.append("</svg>")
    return "\n".join(o)


SOL_X = 0.0
import re, json
TEXT_RE = re.compile(r'<text ([^>]*)>([^<]*)</text>')
ATTR_RE = re.compile(r'([a-z-]+)="([^"]*)"')
for st in ("02_mid_cruise", "03_shift", "04_limiter"):
    svg = board(st)
    p = os.path.join(OUT, f"r6_{st}.svg")
    with open(p, "w", encoding="utf-8") as fh:
        fh.write(svg)
    texts = []
    for m in TEXT_RE.finditer(svg):
        a = dict(ATTR_RE.findall(m.group(1)))
        if a.get("fill") == "#000000":
            continue  # keyline copy; Penpot draws the stroke on the text itself
        texts.append({"text": m.group(2), "x": float(a["x"]), "y": float(a["y"]),
                      "size": float(a["font-size"]), "weight": a.get("font-weight", "400"),
                      "fill": a.get("fill"), "anchor": a.get("text-anchor", "start"),
                      "ls": float(a.get("letter-spacing", "0"))})
    with open(os.path.join(OUT, f"r6_{st}_text.json"), "w", encoding="utf-8") as fh:
        json.dump(texts, fh)
    art = TEXT_RE.sub("", svg)
    with open(os.path.join(OUT, f"r6_{st}_art.svg"), "w", encoding="utf-8") as fh:
        fh.write(art)
    print("wrote", p, len(texts), "texts")
