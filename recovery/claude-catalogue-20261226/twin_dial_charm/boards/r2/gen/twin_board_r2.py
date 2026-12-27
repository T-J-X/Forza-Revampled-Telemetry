# TwinDialCharm board r2 generator (scratch tool on the FH6 drive, not a repo file).
# BMW E34 M5 "high" cluster (1989-95) after TJX's twin-gauge reference: one shallow hood, two black
# film faces lit BMW 605 nm orange-red, red M5 needles, the 928's gear field + upshift arrow in the
# tach, fuel and tyre-temp quarter gauges outboard-low, an orange-red dot-matrix check-control LCD
# between the dials, the charm in the centre notch. Writes one 3840x2160 SVG per state.
import math, sys, os

OUT = sys.argv[1] if len(sys.argv) > 1 else '.'
F = 'Barlow Semi Condensed'

# ---- colours (relative luminance noted; static print <= 0.20) ----
PRINT = '#C8581C'       # lit print, L 0.194 (static cap 0.20)
PRINT_MINOR = '#8E3E14' # minor ticks, L ~0.08
LIVE = '#FFC07A'        # LCD live digits (gear, speed), L ~0.40 -> 7:1+ on the LCD field
LCD_OFF = '#2A1206'     # LCD unlit dot-matrix pixel (drawn at 0.25)
SEG_GHOST = '#120803'   # 7-segment ghost, L ~0.003: shape must not read as an 8 at the glance
LCD_BG = '#070403'
NEEDLE = '#FF3C28'      # M5 red needle, L ~0.25
RED_UNLIT = '#4A120C'   # printed red band, unlit, L ~0.012
RED_LIT = '#FF2A1C'
CAUTION_UNLIT = '#3A1C08'
CAUTION = ['#D8661E', '#F07A24', '#FF8E2C']  # build-up steps 1-3 (step 3 is the first live red-orange)
ARROW_LIT = '#FFA826'
ARROW_UNLIT = '#24140A'

def pol(cx, cy, r, deg):
    a = math.radians(deg)
    return cx + r * math.sin(a), cy - r * math.cos(a)

def f(v):
    return f'{v:.1f}'

def arc_band(cx, cy, r0, r1, a0, a1):
    large = 1 if (a1 - a0) > 180 else 0
    x0, y0 = pol(cx, cy, r1, a0); x1, y1 = pol(cx, cy, r1, a1)
    x2, y2 = pol(cx, cy, r0, a1); x3, y3 = pol(cx, cy, r0, a0)
    return (f'M{f(x0)},{f(y0)} A{r1},{r1} 0 {large} 1 {f(x1)},{f(y1)} '
            f'L{f(x2)},{f(y2)} A{r0},{r0} 0 {large} 0 {f(x3)},{f(y3)} Z')

def text(x, y, size, s, fill=PRINT, anchor='middle', weight=600, ls=0, op=None, font=F):
    o = f' fill-opacity="{op}"' if op is not None else ''
    l = f' letter-spacing="{ls}"' if ls else ''
    return (f'<text x="{f(x)}" y="{f(y)}" font-family="{font}" font-weight="{weight}" font-size="{f(size)}" '
            f'fill="{fill}" text-anchor="{anchor}"{l}{o}>{s}</text>')

# ---- 7-segment LCD (flat, sharp, ghosted off-segments) ----
SEG = {'0': 'abcdef', '1': 'bc', '2': 'abged', '3': 'abgcd', '4': 'fgbc', '5': 'afgcd', '6': 'afgedc',
       '7': 'abc', '8': 'abcdefg', '9': 'abcdfg', 'N': 'cegab', 'R': 'eg', '-': 'g', ' ': ''}
def seg(ch, x, y, h, fill, ghost=SEG_GHOST):
    w = h * 0.58; t = h * 0.175; g = t * 0.16; m = h / 2
    def hz(yy):
        return [(x + t/2 + g, yy), (x + t + g, yy - t/2), (x + w - t - g, yy - t/2), (x + w - t/2 - g, yy),
                (x + w - t - g, yy + t/2), (x + t + g, yy + t/2)]
    def vt(xx, y0, y1):
        return [(xx, y0 + g), (xx + t/2, y0 + t/2 + g), (xx + t/2, y1 - t/2 - g), (xx, y1 - g),
                (xx - t/2, y1 - t/2 - g), (xx - t/2, y0 + t/2 + g)]
    S = {'a': hz(y + t/2), 'g': hz(y + m), 'd': hz(y + h - t/2), 'f': vt(x + t/2, y + t/2, y + m),
         'b': vt(x + w - t/2, y + t/2, y + m), 'e': vt(x + t/2, y + m, y + h - t/2), 'c': vt(x + w - t/2, y + m, y + h - t/2)}
    on = SEG.get(ch, '')
    s = ''
    for k in 'abcdefg':
        pts = ' '.join(f'{f(px)},{f(py)}' for px, py in S[k])
        s += f'<polygon points="{pts}" fill="{fill if k in on else ghost}"/>'
    return s

def seg_str(st, x, y, h, fill, gap):
    s = ''
    for ch in st:
        s += seg(ch, x, y, h, fill); x += h * 0.58 + gap
    return s

# ---- 5x7 dot-matrix font for the check-control LCD ----
FONT = {
 'A': ['01110','10001','10001','11111','10001','10001','10001'], 'B': ['11110','10001','11110','10001','10001','10001','11110'],
 'C': ['01111','10000','10000','10000','10000','10000','01111'], 'D': ['11110','10001','10001','10001','10001','10001','11110'],
 'E': ['11111','10000','11110','10000','10000','10000','11111'], 'G': ['01111','10000','10000','10011','10001','10001','01111'],
 'H': ['10001','10001','11111','10001','10001','10001','10001'], 'I': ['11111','00100','00100','00100','00100','00100','11111'],
 'K': ['10001','10010','11100','10010','10001','10001','10001'], 'L': ['10000','10000','10000','10000','10000','10000','11111'],
 'M': ['10001','11011','10101','10001','10001','10001','10001'], 'N': ['10001','11001','10101','10011','10001','10001','10001'],
 'O': ['01110','10001','10001','10001','10001','10001','01110'], 'P': ['11110','10001','10001','11110','10000','10000','10000'],
 'R': ['11110','10001','10001','11110','10100','10010','10001'], 'S': ['01111','10000','01110','00001','00001','00001','11110'],
 'T': ['11111','00100','00100','00100','00100','00100','00100'], 'U': ['10001','10001','10001','10001','10001','10001','01110'],
 'V': ['10001','10001','10001','10001','01010','01010','00100'], 'W': ['10001','10001','10001','10101','10101','11011','10001'],
 'Y': ['10001','01010','00100','00100','00100','00100','00100'], 'Z': ['11111','00010','00100','01000','10000','10000','11111'],
 '0': ['01110','10011','10101','10101','11001','10001','01110'], '1': ['00100','01100','00100','00100','00100','00100','01110'],
 '2': ['01110','10001','00001','00110','01000','10000','11111'], '3': ['11110','00001','00110','00001','00001','10001','01110'],
 '4': ['00010','00110','01010','10010','11111','00010','00010'], '5': ['11111','10000','11110','00001','00001','10001','01110'],
 '6': ['00110','01000','10000','11110','10001','10001','01110'], '7': ['11111','00001','00010','00100','01000','01000','01000'],
 '8': ['01110','10001','01110','10001','10001','10001','01110'], '9': ['01110','10001','10001','01111','00001','00010','01100'],
 '.': ['00000','00000','00000','00000','00000','01100','01100'], ':': ['00000','01100','01100','00000','01100','01100','00000'],
 '/': ['00001','00010','00010','00100','01000','01000','10000'], ' ': ['00000']*7, '>': ['10000','01000','00100','00010','00100','01000','10000'],
 '-': ['00000','00000','00000','11111','00000','00000','00000'],
}

class Matrix:
    """A pixel grid; set() lights cells; draw() emits every cell (lit or ghost)."""
    def __init__(self, x, y, cols, rows, pitch):
        self.x, self.y, self.cols, self.rows, self.p = x, y, cols, rows, pitch
        self.lit = {}
    def set(self, c, r, a=1.0):
        if 0 <= c < self.cols and 0 <= r < self.rows:
            self.lit[(c, r)] = max(a, self.lit.get((c, r), 0))
    def text(self, c, r, s, k=1, a=1.0):
        for ch in s[: max(0, (self.cols - c) // (6 * k))]:
            g = FONT.get(ch, FONT[' '])
            for rr, row in enumerate(g):
                for cc, b in enumerate(row):
                    if b == '1':
                        for i in range(k):
                            for j in range(k):
                                self.set(c + cc * k + i, r + rr * k + j, a)
            c += 6 * k
    def draw(self):
        d = self.p * 0.92
        s = ''
        for r in range(self.rows):
            for c in range(self.cols):
                a = self.lit.get((c, r), 0)
                px, py = self.x + c * self.p, self.y + r * self.p
                if a > 0:
                    s += f'<rect x="{f(px)}" y="{f(py)}" width="{f(d)}" height="{f(d)}" fill="{LIVE}" fill-opacity="{a:.2f}"/>'
                else:
                    s += f'<rect x="{f(px)}" y="{f(py)}" width="{f(d)}" height="{f(d)}" fill="{LCD_OFF}" fill-opacity="0.25"/>'
        return s

# ---- parts ----
LIMITER, SHIFT = 8700, 8440
STAGE = [0.75 * SHIFT, 0.85 * SHIFT, 0.93 * SHIFT]
TACH_END = 9000
def tach_angle(rpm):
    return -135 + rpm / TACH_END * 270

def needle(cx, cy, deg, length, tail, w):
    x1, y1 = pol(cx, cy, length, deg); x0, y0 = pol(cx, cy, -tail, deg)
    xa, ya = pol(cx, cy, length * 0.55, deg)
    nx, ny = math.cos(math.radians(deg)) * w / 2, math.sin(math.radians(deg)) * w / 2
    body = (f'<polygon points="{f(x0 - nx)},{f(y0 - ny)} {f(x1 - nx*0.35)},{f(y1 - ny*0.35)} '
            f'{f(x1 + nx*0.35)},{f(y1 + ny*0.35)} {f(x0 + nx)},{f(y0 + ny)}" fill="{NEEDLE}"/>')
    core = f'<line x1="{f(xa)}" y1="{f(ya)}" x2="{f(x1)}" y2="{f(y1)}" stroke="#FFC0A0" stroke-opacity="0.55" stroke-width="{f(w*0.22)}"/>'
    shadow = f'<line x1="{f(x0+6)}" y1="{f(y0+8)}" x2="{f(x1+6)}" y2="{f(y1+8)}" stroke="#000" stroke-opacity="0.6" stroke-width="{f(w)}" stroke-linecap="round" filter="url(#blur6)"/>'
    return shadow + body + core

def hub(cx, cy, r):
    return (f'<circle cx="{f(cx)}" cy="{f(cy)}" r="{f(r)}" fill="url(#hubcap)"/>'
            f'<circle cx="{f(cx)}" cy="{f(cy)}" r="{f(r)}" fill="none" stroke="#000" stroke-width="2"/>'
            f'<ellipse cx="{f(cx - r*0.25)}" cy="{f(cy - r*0.35)}" rx="{f(r*0.45)}" ry="{f(r*0.22)}" fill="#fff" fill-opacity="0.12"/>')

def bezel(cx, cy, r, w):
    # satin black bezel ring with a soft top highlight (static, <= 0.20)
    return (f'<circle cx="{f(cx)}" cy="{f(cy)}" r="{f(r + w)}" fill="url(#bezelRing)"/>'
            f'<circle cx="{f(cx)}" cy="{f(cy)}" r="{f(r + 2)}" fill="#020202"/>'
            f'<circle cx="{f(cx)}" cy="{f(cy)}" r="{f(r)}" fill="url(#film)"/>')

def crystal(cx, cy, r):
    # flat anti-glare glass over the face: one soft key-light sheen top-left (static, faint)
    return (f'<circle cx="{f(cx)}" cy="{f(cy)}" r="{f(r)}" fill="url(#crystalSheen)"/>'
            f'<path d="M{f(cx - r*0.92)},{f(cy - r*0.2)} A{f(r*0.95)},{f(r*0.95)} 0 0 1 {f(cx + r*0.2)},{f(cy - r*0.92)}" fill="none" stroke="#fff" stroke-opacity="0.07" stroke-width="3"/>')

def lcd_window(x, y, w, h, rx=6):
    return (f'<rect x="{f(x-5)}" y="{f(y-5)}" width="{f(w+10)}" height="{f(h+10)}" rx="{rx+3}" fill="#151210"/>'
            f'<rect x="{f(x)}" y="{f(y)}" width="{f(w)}" height="{f(h)}" rx="{rx}" fill="{LCD_BG}"/>')

def speedo(cx, cy, R, st, k=1.0, logo=True):
    s = bezel(cx, cy, R, 16 * k)
    end = 200
    A = lambda v: -135 + v / end * 270
    for v in range(0, end + 1, 5):
        major, mid = v % 20 == 0, v % 10 == 0
        a = A(v)
        x0, y0 = pol(cx, cy, R - 10*k, a); x1, y1 = pol(cx, cy, R - (34 if major else 24 if mid else 18)*k, a)
        s += f'<line x1="{f(x0)}" y1="{f(y0)}" x2="{f(x1)}" y2="{f(y1)}" stroke="{PRINT if mid else PRINT_MINOR}" stroke-width="{f((5 if major else 3)*k)}"/>'
    for v in range(0, end + 1, 20):
        x, y = pol(cx, cy, R - 62*k, A(v))
        s += f'<g filter="url(#blur3)" opacity="0.35">' + text(x, y + 14*k, 42*k, str(v), weight=800) + '</g>'
        s += text(x, y + 14*k, 42*k, str(v), weight=800)
    s += text(cx, cy - 64*k, 20*k, 'MPH', weight=600, ls=2)
    if logo:
        s += f'<rect x="{f(cx-46*k)}" y="{f(cy-122*k)}" width="{f(92*k)}" height="{f(30*k)}" rx="4" fill="none" stroke="{PRINT_MINOR}" stroke-dasharray="4 4" stroke-width="1.5"/>'
        s += text(cx, cy - 101*k, 13*k, 'BRAND / NAME', fill=PRINT_MINOR, weight=500)
    # speed LCD window under the hub
    w, h = 140*k, 82*k
    x, y = cx - w/2, cy + 68*k
    s += lcd_window(x, y, w, h)
    sp = f"{st['speed']:>3d}"
    s += seg_str(sp, x + 10*k, y + 10*k, 62*k, LIVE, 6*k)
    s += text(cx, y + h + 26*k, 15*k, f"TRIP {st['trip']}", fill=PRINT_MINOR, weight=500, ls=1)
    a = A(min(st['speed'], end + 4))
    s += needle(cx, cy, a, R - 16*k, 44*k, 9*k) + hub(cx, cy, 26*k) + crystal(cx, cy, R)
    return s

def tacho(cx, cy, R, st, k=1.0):
    rpm = st['rpm']
    s = bezel(cx, cy, R, 16 * k)
    # outer track: caution zone (stage 1 -> shift) and red zone (shift -> limiter)
    r0, r1 = R - 34*k, R - 8*k   # 26 px band at 4K (<= 42 px, RL13)
    stage = 0 if rpm < STAGE[0] else 1 if rpm < STAGE[1] else 2 if rpm < STAGE[2] else 3
    shift = rpm >= SHIFT
    lim = st.get('limiter', False)
    lim_on = lim and st.get('strobe_on', True)
    bounds = [STAGE[0], STAGE[1], STAGE[2], SHIFT]
    for i in range(3):
        lit = stage >= i + 1
        col = CAUTION[i] if lit else CAUTION_UNLIT
        if lim:
            col = '#FFE8D0' if lim_on else CAUTION_UNLIT
        seg_d = arc_band(cx, cy, r0, r1, tach_angle(bounds[i]) + 0.4, tach_angle(bounds[i+1]) - 0.4)
        s += f'<path d="{seg_d}" fill="{col}"/>'
        if lit and not lim:
            s += f'<path d="{seg_d}" fill="{col}" fill-opacity="0.45" filter="url(#blur6)"/>'
            s += f'<path d="{arc_band(cx, cy, (r0+r1)/2 - 3*k, (r0+r1)/2 + 3*k, tach_angle(bounds[i]) + 1.2, tach_angle(bounds[i+1]) - 1.2)}" fill="#FFD0A0" fill-opacity="0.45"/>'
    red = RED_LIT if (shift and not lim) else ('#FFE8D0' if lim_on else RED_UNLIT)
    s += f'<path d="{arc_band(cx, cy, r0, r1, tach_angle(SHIFT) + 0.4, tach_angle(LIMITER))}" fill="{red}"/>'
    if shift and (not lim or lim_on):
        a0 = tach_angle(STAGE[0]) if lim else tach_angle(SHIFT)
        s += f'<path d="{arc_band(cx, cy, r0 - 6*k, r1 + 2*k, a0, tach_angle(LIMITER))}" fill="{red}" fill-opacity="0.30" filter="url(#blur3)"/>'
    # limiter mark at limiter_rpm
    x0, y0 = pol(cx, cy, R - 4*k, tach_angle(LIMITER)); x1, y1 = pol(cx, cy, R - 40*k, tach_angle(LIMITER))
    s += f'<line x1="{f(x0)}" y1="{f(y0)}" x2="{f(x1)}" y2="{f(y1)}" stroke="{PRINT}" stroke-width="{f(4*k)}"/>'
    for v in range(0, TACH_END + 1, 250):
        major, mid = v % 1000 == 0, v % 500 == 0
        a = tach_angle(v)
        x0, y0 = pol(cx, cy, R - 38*k, a); x1, y1 = pol(cx, cy, R - (64 if major else 54 if mid else 48)*k, a)
        s += f'<line x1="{f(x0)}" y1="{f(y0)}" x2="{f(x1)}" y2="{f(y1)}" stroke="{PRINT if mid else PRINT_MINOR}" stroke-width="{f((5 if major else 3)*k)}"/>'
    for v in range(0, 10):
        x, y = pol(cx, cy, R - 94*k, tach_angle(v * 1000))
        s += f'<g filter="url(#blur3)" opacity="0.35">' + text(x, y + 18*k, 52*k, str(v), weight=800) + '</g>'
        s += text(x, y + 18*k, 52*k, str(v), weight=800)
    s += text(cx, cy - 66*k, 18*k, '1/min x 1000', weight=600, ls=1)
    # gear field: LCD window under the hub with the upshift arrow at the gear (928, RL20)
    kg = max(k, 0.9)  # the hood gear keeps 7:1 at the glance (hood k=0.78 gave 6.7:1)
    w, h = 116*kg, 100*kg
    x, y = cx - w/2, cy + 60*k
    s += lcd_window(x, y, w, h)
    gh = 84*kg
    gear = st['gear']
    pulse_dim = st.get('gear_pulse_dim', False)
    s += seg(gear, x + w - 12*kg - gh*0.58, y + 8*kg, gh, LIVE if not pulse_dim else '#B0602A')
    ax, ay = x + 28*kg, y + 50*kg
    ak = 1.05*kg
    arrow = (f'M{f(ax)},{f(ay-26*ak)} L{f(ax+20*ak)},{f(ay-4*ak)} L{f(ax+8*ak)},{f(ay-4*ak)} L{f(ax+8*ak)},{f(ay+22*ak)} '
             f'L{f(ax-8*ak)},{f(ay+22*ak)} L{f(ax-8*ak)},{f(ay-4*ak)} L{f(ax-20*ak)},{f(ay-4*ak)} Z')
    if shift:
        s += f'<path d="{arrow}" fill="{ARROW_LIT}"/><path d="{arrow}" fill="{ARROW_LIT}" fill-opacity="0.5" filter="url(#blur3)"/>'
    else:
        s += f'<path d="{arrow}" fill="{ARROW_UNLIT}"/>'
    s += needle(cx, cy, tach_angle(min(rpm, TACH_END)), R - 16*k, 44*k, 9*k) + hub(cx, cy, 26*k) + crystal(cx, cy, R)
    return s

def quarter_gauge(px, py, r, side, value, label_lo, label_hi, title, icon, k=1.0, warn=False):
    # outboard-low quarter gauge; pivot at the outer lower corner; sweeps 90 deg towards the big dial
    a0, a1 = (0, 90) if side == 'L' else (-90, 0)
    if side == 'L':
        A = lambda v: 90 - v * 90
    else:
        A = lambda v: -90 + v * 90
    s = f'<path d="{arc_band(px, py, r - 14*k, r, min(a0, a1), max(a0, a1))}" fill="#0C0907"/>'
    for i in range(0, 9):
        v = i / 8
        a = A(v)
        long = i % 4 == 0
        x0, y0 = pol(px, py, r - 2*k, a); x1, y1 = pol(px, py, r - (22 if long else 14)*k, a)
        s += f'<line x1="{f(x0)}" y1="{f(y0)}" x2="{f(x1)}" y2="{f(y1)}" stroke="{PRINT if long else PRINT_MINOR}" stroke-width="{f((4 if long else 2.5)*k)}"/>'
    lx, ly = pol(px, py, r + 20*k, A(0)); hx, hy = pol(px, py, r + 20*k, A(1))
    s += text(lx + (8 if side == 'L' else -8)*k, ly + 8*k, 22*k, label_lo, weight=700) + text(hx, hy + 6*k, 22*k, label_hi, weight=700, fill=('#C83A1C' if label_hi == 'H' else PRINT))
    tx, ty = pol(px, py, r * 0.60, A(0.5))
    s += icon(tx, ty)
    ox = 44*k if side == 'L' else -44*k
    s += text(px + ox, py + 22*k, 13*k, title, fill=PRINT_MINOR, weight=600, ls=1, anchor='start' if side == 'L' else 'end')
    a = A(max(0.0, min(1.0, value)))
    x1, y1 = pol(px, py, r - 8*k, a)
    s += f'<line x1="{f(px)}" y1="{f(py)}" x2="{f(x1)}" y2="{f(y1)}" stroke="{NEEDLE if not warn else RED_LIT}" stroke-width="{f(6*k)}" stroke-linecap="round"/>'
    s += f'<circle cx="{f(px)}" cy="{f(py)}" r="{f(13*k)}" fill="url(#hubcap)"/>'
    return s

def icon_pump(x, y, k=1.0):
    return (f'<rect x="{f(x-9*k)}" y="{f(y-14*k)}" width="{f(14*k)}" height="{f(20*k)}" rx="2" fill="{PRINT}"/>'
            f'<rect x="{f(x-6*k)}" y="{f(y-11*k)}" width="{f(8*k)}" height="{f(6*k)}" fill="#0C0907"/>'
            f'<path d="M{f(x+5*k)},{f(y-8*k)} l{f(6*k)},{f(4*k)} l0,{f(10*k)}" stroke="{PRINT}" stroke-width="{f(2.5*k)}" fill="none"/>')

def icon_tyre(x, y, k=1.0):
    return (f'<circle cx="{f(x)}" cy="{f(y-4*k)}" r="{f(11*k)}" fill="none" stroke="{PRINT}" stroke-width="{f(5*k)}"/>'
            f'<circle cx="{f(x)}" cy="{f(y-4*k)}" r="{f(3*k)}" fill="{PRINT}"/>')

def centre_lcd(x, y, w, h, st, pitch, k=1.0, short=False):
    s = (f'<rect x="{f(x-10*k)}" y="{f(y-10*k)}" width="{f(w+20*k)}" height="{f(h+20*k)}" rx="{f(12*k)}" fill="url(#bezelRing)"/>'
         f'<rect x="{f(x)}" y="{f(y)}" width="{f(w)}" height="{f(h)}" rx="{f(6*k)}" fill="{LCD_BG}"/>')
    cols, rows = int((w - 16*k) // pitch), int((h - 16*k) // pitch)
    m = Matrix(x + 8*k + ((w - 16*k) - cols * pitch) / 2, y + 8*k + ((h - 16*k) - rows * pitch) / 2, cols, rows, pitch)
    if st['page'] == 'trail':
        km = f"{st['trail_km'] * 0.6214:.1f} MI"
        if short:
            m.text(0, 1, 'TRAIL ' + km)
        else:
            m.text(0, 0, 'TRAIL')
            km2 = f"{st['trail_km'] * 0.6214:.1f}MI"
            m.text(cols - 12 * len(km2), rows - 14, km2, k=2)
            for c in range(cols):
                m.set(c, 8, 0.3)
            pts = st['trail']
            top, bot = 11, rows - 17
            n = len(pts)
            prev = None
            for i, (u, v) in enumerate(pts):
                c = cols / 2 + u * (cols * 0.42)
                r = top + (1 - v) * (bot - top)
                a = 0.55 + 0.45 * i / max(1, n - 1)
                steps = 1 if prev is None else max(1, int(max(abs(c - prev[0]), abs(r - prev[1])) * 2))
                for t in range(steps):
                    cc = c if prev is None else prev[0] + (c - prev[0]) * (t + 1) / steps
                    rr = r if prev is None else prev[1] + (r - prev[1]) * (t + 1) / steps
                    for dc in (0, 1):
                        for dr in (0, 1):
                            m.set(int(cc) + dc, int(rr) + dr, a)
                prev = (c, r)
            c = int(round(cols / 2 + pts[-1][0] * (cols * 0.42))); r = int(round(top + (1 - pts[-1][1]) * (bot - top)))
            for dc, dr in [(0, -2), (-1, -1), (0, -1), (1, -1), (-1, 0), (0, 0), (1, 0), (-2, 1), (2, 1)]:
                m.set(c + dc, r + dr, 1.0)
    else:
        if short:
            m.text(0, 1, 'AVG 96 MPH')
        else:
            # one on-board-computer function at a time, as the period OBC shows it (OSD picks it)
            m.text(0, 0, 'AVG SPEED')
            for c in range(cols):
                m.set(c, 8, 0.3)
            m.text(cols - 12 * 6, 16, '96 MPH', k=2)
            m.text(0, rows - 7, 'OBC 2/5')
    s += m.draw()
    # polariser sheen (static, faint)
    s += f'<rect x="{f(x)}" y="{f(y)}" width="{f(w)}" height="{f(h*0.4)}" rx="{f(6*k)}" fill="url(#lcdSheen)"/>'
    return s

def si_row(cx, y, k=1.0):
    s = text(cx - 118*k, y + 5*k, 11*k, 'OILSERVICE', fill=PRINT_MINOR, anchor='end', weight=600, ls=1)
    s += text(cx + 118*k, y + 5*k, 11*k, 'INSPECTION', fill=PRINT_MINOR, anchor='start', weight=600, ls=1)
    cols = ['#0E2A10'] * 5 + ['#2A220A', '#2A0C0A']
    for i, c in enumerate(cols):
        s += f'<rect x="{f(cx - 100*k + i * 29*k)}" y="{f(y - 4*k)}" width="{f(20*k)}" height="{f(8*k)}" rx="2" fill="{c}"/>'
    return s

def cowl(sx, tx, cy, R):
    # one shallow hood: two circular lobes joined by a bridge, grained black ABS, a lip highlight
    s = (f'<path d="M{f(sx)},{f(cy - R)} L{f(tx)},{f(cy - R)} A{R},{R} 0 0 1 {f(tx)},{f(cy + R)} '
         f'L{f(sx)},{f(cy + R)} A{R},{R} 0 0 1 {f(sx)},{f(cy - R)} Z" fill="url(#grain)"/>')
    s += (f'<path d="M{f(sx)},{f(cy - R)} L{f(tx)},{f(cy - R)} A{R},{R} 0 0 1 {f(tx)},{f(cy + R)} '
          f'L{f(sx)},{f(cy + R)} A{R},{R} 0 0 1 {f(sx)},{f(cy - R)} Z" fill="url(#cowlShade)"/>')
    s += f'<path d="M{f(sx - R*0.55)},{f(cy - R*0.83)} A{R},{R} 0 0 1 {f(sx)},{f(cy - R + 1)} L{f(tx)},{f(cy - R + 1)} A{R},{R} 0 0 1 {f(tx + R*0.55)},{f(cy - R*0.83)}" fill="none" stroke="#3A3530" stroke-width="3"/>'
    return s

def charm(hx, hy, cord, deg, scale=1.0, ghost=False):
    a = 180 + deg
    bx, by = pol(hx, hy, cord, a)
    op = ' opacity="0.28"' if ghost else ''
    s = f'<g{op}>'
    s += f'<rect x="{f(hx-12)}" y="{f(hy-4)}" width="24" height="9" rx="3" fill="#4A4744"/>'
    s += f'<line x1="{f(hx)}" y1="{f(hy)}" x2="{f(bx)}" y2="{f(by)}" stroke="#8A8A90" stroke-width="2.5"/>'
    # C5 brand fob: steel split ring, stitched leather tab, metal roundel (3D sprite stand-in)
    s += f'<g transform="translate({f(bx)},{f(by)}) rotate({f(-deg)}) scale({scale:.3f})">'
    s += '<circle cx="0" cy="9" r="9" fill="none" stroke="#9A9AA0" stroke-width="3"/>'
    s += '<path d="M-22,18 L22,18 L22,78 Q0,96 -22,78 Z" fill="url(#leather)"/>'
    s += '<path d="M-17,23 L17,23 L17,75 Q0,90 -17,75 Z" fill="none" stroke="#C8A878" stroke-opacity="0.35" stroke-width="1.5" stroke-dasharray="3 3"/>'
    s += '<circle cx="0" cy="52" r="15" fill="url(#roundel)"/><circle cx="0" cy="52" r="15" fill="none" stroke="#1A1A1A" stroke-width="1.5"/>'
    s += '</g></g>'
    return s

DEFS = '''<defs>
<pattern id="grain" width="6" height="6" patternUnits="userSpaceOnUse"><rect width="6" height="6" fill="#0C0B0A"/><circle cx="1.5" cy="1.5" r="1.1" fill="#121110"/><circle cx="4.5" cy="4" r="0.9" fill="#090808"/></pattern>
<linearGradient id="cowlShade" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#fff" stop-opacity="0.05"/><stop offset="0.3" stop-color="#000" stop-opacity="0"/><stop offset="1" stop-color="#000" stop-opacity="0.6"/></linearGradient>
<linearGradient id="bezelRing" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#3C3833"/><stop offset="0.45" stop-color="#1C1A18"/><stop offset="1" stop-color="#0B0A09"/></linearGradient>
<radialGradient id="film" cx="0.5" cy="0.45" r="0.6"><stop offset="0" stop-color="#0B0705"/><stop offset="0.8" stop-color="#050303"/><stop offset="1" stop-color="#020202"/></radialGradient>
<radialGradient id="hubcap" cx="0.4" cy="0.35" r="0.75"><stop offset="0" stop-color="#3E3A36"/><stop offset="1" stop-color="#0E0D0C"/></radialGradient>
<linearGradient id="lcdSheen" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#9AB0A0" stop-opacity="0.05"/><stop offset="1" stop-color="#9AB0A0" stop-opacity="0"/></linearGradient>
<linearGradient id="leather" x1="0" y1="0" x2="1" y2="1"><stop offset="0" stop-color="#5A3A26"/><stop offset="1" stop-color="#2A1A10"/></linearGradient>
<radialGradient id="roundel" cx="0.4" cy="0.35" r="0.8"><stop offset="0" stop-color="#8C8C90"/><stop offset="1" stop-color="#3A3A3E"/></radialGradient>
<linearGradient id="crystalSheen" x1="0.15" y1="0.05" x2="0.6" y2="0.6"><stop offset="0" stop-color="#fff" stop-opacity="0.06"/><stop offset="0.45" stop-color="#fff" stop-opacity="0.015"/><stop offset="1" stop-color="#fff" stop-opacity="0"/></linearGradient>
<filter id="blur3" x="-0.3" y="-0.3" width="1.6" height="1.6"><feGaussianBlur stdDeviation="3"/></filter>
<filter id="blur6" x="-0.3" y="-0.3" width="1.6" height="1.6"><feGaussianBlur stdDeviation="6"/></filter>
</defs>'''

TRAIL = [(math.sin(i / 59 * 3.4) * 0.85 - 0.12 * (i / 59), i / 59) for i in range(60)]
STATES = {
    '01_cruise_trail':  dict(rpm=5200, gear='4', speed=118, fuel=0.64, tyre=0.48, page='trail', trail=TRAIL, trail_km=12.4, trip='012.4', glat=0.18, charm_deg=-4),
    '02_buildup_computer': dict(rpm=7900, gear='4', speed=146, fuel=0.63, tyre=0.55, page='computer', trail=TRAIL, trail_km=12.9, trip='012.9', glat=0.05, charm_deg=-1),
    '03_shift_held':    dict(rpm=8500, gear='5', speed=152, fuel=0.62, tyre=0.58, page='trail', trail=TRAIL, trail_km=13.1, trip='013.1', glat=0.05, charm_deg=-1),
    '04_limiter_on':    dict(rpm=8680, gear='5', speed=158, fuel=0.61, tyre=0.86, page='trail', trail=TRAIL, trail_km=13.3, trip='013.3', glat=-0.96, charm_deg=17, limiter=True, strobe_on=True),
}

def cockpit(st):
    s = f'<svg xmlns="http://www.w3.org/2000/svg" width="3840" height="2160" viewBox="0 0 3840 2160">{DEFS}<rect width="3840" height="2160" fill="#000"/>'
    SX, TX, CY, R = 1480, 2360, 1795, 222
    s += cowl(SX, TX, CY, 268)
    s += quarter_gauge(1228, 2048, 112, 'L', st['fuel'], 'E', 'F', 'FUEL', lambda x, y: icon_pump(x, y))
    s += quarter_gauge(2612, 2048, 112, 'R', st['tyre'], 'C', 'H', 'TYRE °C', lambda x, y: icon_tyre(x, y), warn=st['tyre'] > 0.85)
    s += speedo(SX, CY, R, st) + tacho(TX, CY, R, st)
    s += centre_lcd(1762, 1800, 316, 220, st, 4.0)
    s += si_row(1920, 2052)
    s += charm(1920, 1527, 130, max(-18, min(18, st['charm_deg'])))
    s += '</svg>'
    return s

def hood(st):
    s = f'<svg xmlns="http://www.w3.org/2000/svg" width="3840" height="2160" viewBox="0 0 3840 2160">{DEFS}<rect width="3840" height="2160" fill="#000"/>'
    k = 0.78
    SX, TX, CY, R = 1480, 2360, 1740, 222 * k
    s += quarter_gauge(1196, 1905, 100, 'L', st['fuel'], 'E', 'F', 'FUEL', lambda x, y: icon_pump(x, y, k), k=k)
    s += quarter_gauge(2644, 1905, 100, 'R', st['tyre'], 'C', 'H', 'TYRE °C', lambda x, y: icon_tyre(x, y, k), k=k, warn=st['tyre'] > 0.85)
    s += speedo(SX, CY, R, st, k=k, logo=False) + tacho(TX, CY, R, st, k=k)
    s += centre_lcd(1740, 1709, 360, 62, dict(st, page='trail'), 4.4, k=k, short=True)
    s += '</svg>'
    return s

os.makedirs(OUT, exist_ok=True)
for name, st in STATES.items():
    with open(os.path.join(OUT, f'{name}_cockpit.svg'), 'w', encoding='utf-8') as fh:
        fh.write(cockpit(st))
    with open(os.path.join(OUT, f'{name}_hood.svg'), 'w', encoding='utf-8') as fh:
        fh.write(hood(st))
print('ok')
