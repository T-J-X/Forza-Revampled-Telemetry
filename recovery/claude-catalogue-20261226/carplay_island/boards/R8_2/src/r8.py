"""CarplayIsland board R8.2: draws the states as SVG and renders them with headless Edge.
Units: 4K px in the cockpit envelope, 1440 x 560 (local (0, 0) = board (720, 320))."""
import base64, math, os, subprocess, sys
HERE = os.path.dirname(os.path.abspath(__file__)); OUT = os.path.normpath(os.path.join(HERE, '..', 'draft'))
REPO = os.path.expandvars(r'%USERPROFILE%\Documents\fh6-worktrees\carplay_island')
FONT = os.path.join(REPO, 'assets', 'fonts')
EDGE = r'C:\Program Files (x86)\Microsoft\Edge\Application\msedge.exe'

# ---------- colour: OKLCH hue and chroma at a given relative luminance ----------
def lin2s(c): return 12.92 * c if c <= 0.0031308 else 1.055 * c ** (1 / 2.4) - 0.055
def oklch_lin(L, C, h):
    a, b = C * math.cos(math.radians(h)), C * math.sin(math.radians(h))
    l, m, s = (L + .3963377774*a + .2158037573*b)**3, (L - .1055613458*a - .0638541728*b)**3, (L - .0894841775*a - 1.2914855480*b)**3
    return (4.0767416621*l - 3.3077115913*m + .2309699292*s, -1.2684380046*l + 2.6097574011*m - .3413193965*s,
            -.0041960863*l - .7034186147*m + 1.7076147010*s)
def luma(rgb): return .2126*rgb[0] + .7152*rgb[1] + .0722*rgb[2]
def tone(Y, C, h):
    """sRGB hex of hue h with relative luminance Y; the chroma shrinks until it fits sRGB."""
    Y = max(Y, 0.0)
    if Y <= 1e-5: return '#000000'
    for k in range(40):
        c = C * (1 - k / 40); lo, hi = 0.0, 1.0
        for _ in range(26):
            mid = (lo + hi) / 2
            if luma(oklch_lin(mid, c, h)) < Y: lo = mid
            else: hi = mid
        rgb = oklch_lin(hi, c, h)
        if all(-0.0008 <= v <= 1.0008 for v in rgb): break
    return '#%02X%02X%02X' % tuple(round(255 * lin2s(min(max(v, 0), 1))) for v in rgb)
BLUE, VIOLET, AMBER = 232.7, 286.0, 70.0
INK = '#F4F7FB'

# ---------- geometry ----------
CX = {'speed': 248.0, 'rev': 1192.0}; CY = 290.0
A0, SW = 139.5, 261.0
BAND = (129.0, 207.0); LENS = 223.0
def pol(cx, cy, r, d): a = math.radians(d); return cx + r*math.cos(a), cy + r*math.sin(a)
def wedge(cx, cy, r0, r1, a0, a1):
    big = 1 if a1 - a0 > 180 else 0
    (x0, y0), (x1, y1) = pol(cx, cy, r1, a0), pol(cx, cy, r1, a1)
    (x2, y2), (x3, y3) = pol(cx, cy, r0, a1), pol(cx, cy, r0, a0)
    return f'M{x0:.2f} {y0:.2f}A{r1} {r1} 0 {big} 1 {x1:.2f} {y1:.2f}L{x2:.2f} {y2:.2f}A{r0} {r0} 0 {big} 0 {x3:.2f} {y3:.2f}Z'
def arc(cx, cy, r, a0, a1):
    big = 1 if a1 - a0 > 180 else 0
    (x0, y0), (x1, y1) = pol(cx, cy, r, a0), pol(cx, cy, r, a1)
    return f'M{x0:.2f} {y0:.2f}A{r} {r} 0 {big} 1 {x1:.2f} {y1:.2f}'
def smooth(x): x = min(max(x, 0), 1); return x*x*(3 - 2*x)

# ---------- the light in the band ----------
Y_EDGE, Y_TAIL, Y_TRACK = 0.46, 0.105, 0.0105
def lit(a, aval):
    """Luminance of the fill at angle a when the value stands at aval: brightest at its leading
    edge, falling back to the scale's start, then out under the foot readout."""
    if a > aval: return Y_TRACK
    span = max(aval - A0, 60.0); amp = smooth((aval - A0) / 12.0)
    y = lambda x: Y_TAIL + (Y_EDGE - Y_TAIL) * max(0.0, 1 - (aval - x) / span) ** 1.55
    if a >= A0: v = y(a)
    else: v = y(A0) * (1 - smooth((A0 - a) / 84.0))
    return Y_TRACK + (v - Y_TRACK) * amp if v > Y_TRACK else Y_TRACK
def pearl(Y, zone=False):
    return tone(Y, .115 if zone else .030 + .055 * (1 - min(Y / Y_EDGE, 1)), VIOLET if zone else BLUE)

def width(s, cap, wght):
    from PIL import ImageFont
    f = ImageFont.truetype(os.path.join(REPO, 'assets', 'fonts', 'inter-tight', 'InterTight[wght].ttf'), 1000); f.set_variation_by_axes([wght]); return f.getlength(s)/1000*cap/.727

def text(x, y, s, cap, wght=500, fill=INK, fam='InterTight', anchor='middle', track=0.0, extra=''):
    size = cap / .727
    return (f'<text x="{x:.1f}" y="{y + cap/2:.1f}" font-family="{fam}" font-size="{size:.2f}" text-anchor="{anchor}" '
            f'style="font-variation-settings:\'wght\' {wght};letter-spacing:{track*size:.2f}px" fill="{fill}" {extra}>{s}</text>')

def layer(which, frac, zone, stage, metal):
    """The dial's raster layer from ring.py, cached by its own inputs."""
    import hashlib, ring2 as R
    from PIL import Image
    src = open(os.path.join(HERE, 'ring2.py'), 'rb').read() + repr([os.path.getmtime(os.path.join(OUT, f'm_{k}.png')) for k in ('rev', 'speed', 'light')]).encode()
    key = hashlib.sha1(src + repr((which, round(frac, 4), zone, stage, metal)).encode()).hexdigest()[:12]
    f = os.path.join(OUT, f'_ring_{which}_{key}.png')
    if not os.path.exists(f):
        Image.fromarray(R.srgb(R.ring(frac, zone, 23 if which == 'speed' else 11, stage if which == 'rev' else 'rest', metal))).save(f)
    return png_uri(f)

NUM, LABEL, GREY, FAINT = tone(.58, .006, BLUE), tone(.34, .006, BLUE), tone(.58, .006, BLUE), tone(.12, .010, BLUE)
FOOT = tone(.75, .006, BLUE)                    # the word in the lit foot: 2.5:1 on its brightest ground
FOOT_Y, VALUE_CAP, VALUE_W = 161.0, 29.0, 700   # the live value stands larger than its label: 4.5:1 on the lit foot
BASE = 40.0; SPEED_CAP, GEAR_CAP, WORD_Y = 80.0, 124.0, 66.0   # one baseline for speed and gear, one line for the words under them
def dial(which, frac, majors, labels, minor, zone=None, stage='rest', tell=None, fuel=None, metal=True, legend=''):
    cx, cy = CX[which], CY; o = []; aval = A0 + SW * frac; hot = which == 'rev' and stage in ('shift', 'limiter')
    o.append(f'<image x="{cx-250}" y="{cy-250}" width="500" height="500" style="mix-blend-mode:screen" xlink:href="{layer(which, frac, zone, stage, metal)}"/>')
    o.append(f'<circle cx="{cx}" cy="{cy}" r="124" fill="#000" fill-opacity=".92"/>')
    n = labels[1] * minor; full = labels[1] * labels[0] / majors
    # ticks and numerals change exactly where the light's edge crosses them, as Apple's do
    tk = {True: [], False: []}
    for i in range(n + 1):
        d = A0 + SW * i / n * full; z = zone and d >= zone[0] - .01; maj = i % 5 == 0; r0, w = (188.5, 3.6) if maj else (195.5, 1.9)
        (x0, y0), (x1, y1) = pol(cx, cy, r0, d), pol(cx, cy, 202.5, d); p = f'<line x1="{x0:.1f}" y1="{y0:.1f}" x2="{x1:.1f}" y2="{y1:.1f}" stroke-width="{w}" '
        tk[True].append(p + 'stroke="#04070A"/>'); tk[False].append(p + f'stroke="{tone(.48 if maj else .24, .13, VIOLET) if z else (GREY if maj else FAINT)}"/>')
    m = 110 if which == 'speed' else n
    for i in range(m + 1):
        d = A0 + SW * i / m * full; (x0, y0), (x1, y1) = pol(cx, cy, 134.2, d), pol(cx, cy, 139.8, d); p = f'<line x1="{x0:.1f}" y1="{y0:.1f}" x2="{x1:.1f}" y2="{y1:.1f}" stroke-width="1.6" '
        tk[True].append(p + 'stroke="#04070A" stroke-opacity=".45"/>'); tk[False].append(p + f'stroke="{FAINT}"/>')
    big = wedge(cx, cy, 120, 214, aval if frac > .0005 else A0 - 59, A0 + 300); lit = wedge(cx, cy, 120, 214, A0 - 60, aval) if frac > .0005 else None
    o.append(f'<clipPath id="u_{which}"><path d="{big or "M0 0"}"/></clipPath><clipPath id="l_{which}"><path d="{lit or "M0 0"}"/></clipPath>')
    num = {True: [], False: []}; cap = 18.5 if which == 'speed' else 23
    for i in range(labels[1] + 1):
        v = i * labels[0]; d = A0 + SW * i / labels[1] * full; x, y = pol(cx, cy, 165, d); z = zone and d >= zone[0] - .01
        num[True].append(text(x, y, str(v), cap, 640, '#03060A', track=-.005)); num[False].append(text(x, y, str(v), cap, 600, tone(.48, .12, VIOLET) if z else NUM, track=-.005))
    o.append(f'<g clip-path="url(#l_{which})">{"".join(num[True])}</g><g clip-path="url(#u_{which})">{"".join(num[False])}</g>')
    o.append(f'<g clip-path="url(#l_{which})">{"".join(tk[True])}</g><g clip-path="url(#u_{which})">{"".join(tk[False])}</g>')
    if tell is not None:
        d = A0 + SW * tell; o.append(f'<path d="{wedge(cx, cy, 186, 206.5, d - .8, d + .8)}" fill="{INK}"/>')
    # the accent ring round the figure follows the value; at the shift point it closes round the gear
    if hot:
        o.append(f'<circle cx="{cx}" cy="{cy}" r="115.5" fill="none" stroke="{tone(.50, .15, VIOLET)}" stroke-width="9"/>')
    else:
        o.append(f'<circle cx="{cx}" cy="{cy}" r="117.5" fill="none" stroke="{tone(.030, .07, BLUE)}" stroke-width="5"/>')
        if frac > .0005: o.append(f'<path d="{arc(cx, cy, 117.5, A0, aval)}" fill="none" stroke="{tone(.45, .139, BLUE)}" stroke-width="5"/>')
    if fuel is not None:
        o.append(f'<path d="{arc(cx, cy, 210.9, 49, 131)}" fill="none" stroke="#070B0E" stroke-width="7"/>')
        o.append(f'<path d="{arc(cx, cy, 210.9, 131 - 82 * fuel, 131)}" fill="none" stroke="{INK}" stroke-width="5"/>')
    if metal and legend:      # engraved and ink-filled, set along the ring where the real display curves its own
        rr = 225.4; (x0, y0), (x1, y1) = pol(cx, cy, rr, 178), pol(cx, cy, rr, 104)
        o.append(f'<path id="leg_{which}" d="M{x0:.2f} {y0:.2f}A{rr} {rr} 0 0 0 {x1:.2f} {y1:.2f}" fill="none"/>')
        for dy, col, op in ((-.9, '#000000', .85), (0, tone(.20, .008, BLUE), 1)):
            o.append(f'<text font-family="InterTight" font-size="14.8" fill="{col}" fill-opacity="{op}" transform="translate({dy*.6:.2f} {dy:.2f})" style="font-variation-settings:\'wght\' 700;letter-spacing:1.6px"><textPath xlink:href="#leg_{which}" startOffset="50%" text-anchor="middle" dominant-baseline="hanging">{legend}</textPath></text>')
    return ''.join(o)

GROW_FROM = .75                                 # of the shift rpm (tokens revStages.stage1): from here to the shift point the pill grows
def grown(s): return min(max((s['rpm'] - GROW_FROM*s['shift_rpm'])/((1 - GROW_FROM)*s['shift_rpm']), 0), 1)
def island_half(stage, g): return 92.0 if stage == 'rest' else (92.0 + 308.0*g if stage == 'build' else 400.0)
def bar(cx, y, half, h, stage, strobe_on, lens=(36, 14), gap=8.0):
    """One continuous light in the pill, brightest at its two fronts like the light in the scales."""
    x0, w = cx - half, 2*half; core = h*.5; o = []
    def rr(x, y0, ww, hh, f): return f'<rect x="{x:.1f}" y="{y0:.1f}" width="{ww:.1f}" height="{hh:.1f}" rx="{hh/2:.1f}" fill="{f}"/>'
    if stage == 'rest': return rr(x0, y - h/2, w, h, tone(.036, .05, BLUE)) + rr(x0 + h*.5, y - h*.30, w - h, h*.22, tone(.085, .03, BLUE))
    if stage == 'build':
        k = f'bg{round(half)}'
        o.append(f'<linearGradient id="{k}" gradientUnits="userSpaceOnUse" x1="{x0}" y1="0" x2="{x0+w}" y2="0"><stop offset="0" stop-color="{tone(.52, .13, BLUE)}"/><stop offset=".5" stop-color="{tone(.10, .09, BLUE)}"/><stop offset="1" stop-color="{tone(.52, .13, BLUE)}"/></linearGradient>'
                 f'<linearGradient id="{k}c" gradientUnits="userSpaceOnUse" x1="{x0}" y1="0" x2="{x0+w}" y2="0"><stop offset="0" stop-color="{tone(.90, .03, BLUE)}"/><stop offset=".5" stop-color="{tone(.20, .10, BLUE)}"/><stop offset="1" stop-color="{tone(.90, .03, BLUE)}"/></linearGradient>')
        for dx in (-1, 1): o.append(f'<ellipse cx="{cx+dx*(half-26)}" cy="{y}" rx="40" ry="{h*1.25}" fill="url(#haloP)"/>')
        return ''.join(o) + rr(x0, y - h/2, w, h, f'url(#{k})') + rr(x0 + h*.4, y - core/2, w - h*.8, core, f'url(#{k}c)')
    if stage == 'shift':
        return f'<rect x="{x0-4}" y="{y-h*1.25}" width="{w+8}" height="{h*2.5}" rx="{h*1.25}" fill="url(#barglow)"/>' + rr(x0, y - h/2, w, h, tone(.62, .12, VIOLET)) + rr(x0 + h*.35, y - h*.31, w - h*.7, h*.62, '#FFFFFF')
    lw, lh = lens                               # the limiter: the bar at half its shift light, the centre piece alone white-hot at 10 Hz
    for xa, xb in ((x0, cx - lw/2 - gap), (cx + lw/2 + gap, x0 + w)): o.append(rr(xa, y - h/2, xb - xa, h, tone(.25, .14, VIOLET)) + rr(xa + h*.35, y - h*.31, xb - xa - h*.7, h*.62, tone(.40, .11, VIOLET)))
    return ''.join(o) + rr(cx - lw/2, y - lh/2, lw, lh, '#FFFFFF' if strobe_on else tone(.015, .05, VIOLET))
def island(stage, g=0.0, strobe_on=True): return bar(720, 30.0, island_half(stage, g) - 16, 12.0, stage, strobe_on)

CARD = (720, 302, 426, 396, 58, 15, 13.0)
def glass_layer(stage, g):
    import glass as G
    f = os.path.join(OUT, f'_glass_{stage}_{round(g*1000)}.png'); t = f[:-4] + f'_{os.getpid()}.png'; G.save(t, [CARD, (720, 30, 2 * island_half(stage, g), 40, 20, 10, 8.6)]); u = png_uri(t); os.replace(t, f); return u

CAR_L, CAR_Y = 292.0, 274.0                    # the car's length and centre; its picture is 4.90 m tall
def card(car_png, temps=None, g='0.34', load=(.4,)*4, hot=(0,)*4):
    k = CAR_L / 4.62; H = 4.90 * k; W = 2.30 * k; top = CAR_Y - CAR_L / 2; yf, yr = top + .98 * k, top + 3.60 * k; o = []
    for (dx, cy, l, h) in ((-1, yf, load[0], hot[0]), (1, yf, load[1], hot[1]), (-1, yr, load[2], hot[2]), (1, yr, load[3], hot[3])):
        rr = 26 + 30 * l; o.append(f'<ellipse cx="{720 + dx * .86 * k:.1f}" cy="{cy:.1f}" rx="{rr:.1f}" ry="{rr*1.3:.1f}" fill="url(#{"poolH" if h else "poolP"})" opacity="{.22 + .78*l:.2f}"/>')
    if car_png: o.append(f'<image x="{720 - W/2:.2f}" y="{CAR_Y - H/2:.2f}" width="{W:.2f}" height="{H:.2f}" preserveAspectRatio="xMidYMid meet" xlink:href="{car_png}"/>')
    if temps:
        for (dx, cy, t, h) in ((-138, yf, temps[0], hot[0]), (138, yf, temps[1], hot[1]), (-138, yr, temps[2], hot[2]), (138, yr, temps[3], hot[3])):
            c = tone(.52, .15, AMBER) if h else INK
            o.append(text(720 + dx, cy - 13, f'{t}°', 27, 600, c)); o.append(text(720 + dx, cy + 21, 'C', 22, 560, c if h else LABEL))
    o.append(text(730, 460, g, 24, 700, INK, anchor='end')); o.append(text(739, 460, 'G', 24, 560, LABEL, anchor='start'))
    return ''.join(o)

DEFS = f'''
<linearGradient id="rim" x1="0" y1="0" x2="1" y2="1"><stop offset="0" stop-color="#fff" stop-opacity=".62"/><stop offset=".2" stop-color="#fff" stop-opacity=".16"/><stop offset=".55" stop-color="#fff" stop-opacity=".05"/><stop offset=".86" stop-color="#C7E9FF" stop-opacity=".12"/><stop offset="1" stop-color="#C7E9FF" stop-opacity=".40"/></linearGradient>
<linearGradient id="lip" x1="0" y1="0" x2="1" y2="1"><stop offset="0" stop-color="#fff" stop-opacity=".07"/><stop offset=".6" stop-color="#fff" stop-opacity=".10"/><stop offset="1" stop-color="#fff" stop-opacity=".30"/></linearGradient>
<linearGradient id="cardrim" x1="0" y1="0" x2="1" y2="1"><stop offset="0" stop-color="#fff" stop-opacity=".58"/><stop offset=".22" stop-color="#fff" stop-opacity=".12"/><stop offset=".6" stop-color="#fff" stop-opacity=".05"/><stop offset="1" stop-color="#C7E9FF" stop-opacity=".40"/></linearGradient>
<linearGradient id="capsule" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#fff" stop-opacity=".40"/><stop offset=".45" stop-color="#fff" stop-opacity=".09"/><stop offset="1" stop-color="#C7E9FF" stop-opacity=".22"/></linearGradient>
<linearGradient id="capkey" x1="0" y1="0" x2="1" y2="0"><stop offset="0" stop-color="#fff" stop-opacity="0"/><stop offset=".18" stop-color="#fff" stop-opacity=".62"/><stop offset=".6" stop-color="#fff" stop-opacity=".28"/><stop offset="1" stop-color="#fff" stop-opacity="0"/></linearGradient>
<radialGradient id="well" cx=".5" cy=".5" r=".5"><stop offset="0" stop-color="#000"/><stop offset=".80" stop-color="#000"/><stop offset="1" stop-color="#0A0F13"/></radialGradient>
<radialGradient id="haloP" cx=".5" cy=".5" r=".5"><stop offset="0" stop-color="#38BDF8" stop-opacity=".55"/><stop offset=".6" stop-color="#38BDF8" stop-opacity=".16"/><stop offset="1" stop-color="#38BDF8" stop-opacity="0"/></radialGradient>
<radialGradient id="haloS" cx=".5" cy=".5" r=".5"><stop offset="0" stop-color="#978DFC" stop-opacity=".75"/><stop offset=".6" stop-color="#978DFC" stop-opacity=".22"/><stop offset="1" stop-color="#978DFC" stop-opacity="0"/></radialGradient>
<linearGradient id="barglow" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#978DFC" stop-opacity="0"/><stop offset=".5" stop-color="#978DFC" stop-opacity=".62"/><stop offset="1" stop-color="#978DFC" stop-opacity="0"/></linearGradient>
<radialGradient id="poolP" cx=".5" cy=".5" r=".5"><stop offset="0" stop-color="#38BDF8" stop-opacity=".62"/><stop offset=".45" stop-color="#38BDF8" stop-opacity=".20"/><stop offset="1" stop-color="#38BDF8" stop-opacity="0"/></radialGradient>
<radialGradient id="poolH" cx=".5" cy=".5" r=".5"><stop offset="0" stop-color="#FFB020" stop-opacity=".80"/><stop offset=".45" stop-color="#FFB020" stop-opacity=".26"/><stop offset="1" stop-color="#FFB020" stop-opacity="0"/></radialGradient>
''' + ''.join(f'''<radialGradient id="wall_{k}" gradientUnits="userSpaceOnUse" cx="{x}" cy="{CY}" r="208"><stop offset="{128/208:.4f}" stop-color="#000" stop-opacity=".62"/><stop offset="{137/208:.4f}" stop-color="#000" stop-opacity=".12"/><stop offset="{158/208:.4f}" stop-color="#000" stop-opacity="0"/><stop offset="{186/208:.4f}" stop-color="#000" stop-opacity="0"/><stop offset="{203/208:.4f}" stop-color="#000" stop-opacity=".20"/><stop offset="1" stop-color="#000" stop-opacity=".55"/></radialGradient>''' for k, x in CX.items())

def css():
    f = lambda p: 'file:///' + os.path.join(FONT, p).replace('\\', '/').replace('[', '%5B').replace(']', '%5D').replace(' ', '%20')
    return (f"@font-face{{font-family:InterTight;src:url('{f('inter-tight/InterTight[wght].ttf')}');font-weight:100 900}}"
            f"@font-face{{font-family:Inter;src:url('{f('inter/Inter[opsz,wght].ttf')}');font-weight:100 900}}")

def png_uri(path):
    return 'data:image/png;base64,' + base64.b64encode(open(path, 'rb').read()).decode() if path and os.path.exists(path) else None

def board(name, s, seat=True, car=None):
    sys.path.insert(0, HERE)
    logo = png_uri(os.path.join(REPO, 'assets', 'logos', 'porsche_mono.png'))
    sp, rv = s['speed'], s['rpm']; zone = (A0 + SW * s['shift_rpm'] / s['tach'], A0 + SW)
    o = ['<rect width="1440" height="560" fill="#000"/>']
    st = s['stage']
    o.append(dial('speed', sp / 220, 220, (20, 11), 10, tell=s.get('top', 0) / 220 if s.get('top') else None, fuel=s.get('fuel'), metal=seat))
    n = int(s['tach'] / 1000)
    o.append(dial('rev', rv / s['tach'], s['tach'] / 1000, (1, n), 10, zone=zone, stage=st, metal=seat, legend=''))
    o.append(text(CX['speed'], CY + BASE - SPEED_CAP/2, str(sp), SPEED_CAP, 600, track=-.012)); o.append(text(CX['speed'], CY + WORD_Y, 'MPH', 22, 600, LABEL, track=.03))
    o.append(text(CX['rev'], CY + BASE - GEAR_CAP/2, s['gear'], GEAR_CAP, 700, track=-.02)); o.append(text(CX['rev'], CY + WORD_Y, s.get('drive', 'RWD'), 22, 600, LABEL, track=.03))
    def foot(cx, split, lab, val, unit=''):
        # label right of the split, value left of it: the value's first digit never moves
        o.append(text(cx + split - 5, CY + FOOT_Y + (VALUE_CAP - 22)/2, lab, 22, 600, FOOT, anchor='end', track=.02))
        o.append(text(cx + split + 5, CY + FOOT_Y, val, VALUE_CAP, VALUE_W, INK, anchor='start'))
        if unit: o.append(text(cx + split + 11 + width(val, VALUE_CAP, VALUE_W), CY + FOOT_Y + (VALUE_CAP - 22)/2, unit, 22, 600, FOOT, anchor='start'))
    foot(CX['speed'], -4, 'FUEL', f"{round(100*s['fuel'])}%") if s.get('fuel') is not None else foot(CX['speed'], -23, 'TRIP', s['trip'], 'mi')
    foot(CX['rev'], -23, 'RPM', f'{rv:,}')
    o.append(card(car, s.get('temps'), s['g'], load=s['load'], hot=s.get('hot', (0, 0, 0, 0))))
    o.append(island(st, grown(s), s.get('strobe', True)))
    o.append(f'<image x="0" y="0" width="1440" height="560" style="mix-blend-mode:screen" xlink:href="{glass_layer(st, grown(s))}"/>')
    if logo: o.append(f'<image x="610" y="{542-8}" width="220" height="16" xlink:href="{logo}" opacity=".585"/>')
    svg = (f'<svg xmlns="http://www.w3.org/2000/svg" xmlns:xlink="http://www.w3.org/1999/xlink" width="1440" height="560" viewBox="0 0 1440 560" style="display:block"><defs>{DEFS}</defs>{"".join(o)}</svg>')
    html = os.path.join(OUT, name + '.html'); png = os.path.join(OUT, name + '.png')
    open(html, 'w', encoding='utf-8').write(f'<!doctype html><html><head><meta charset="utf-8"><style>{css()}body{{margin:0;background:#000}}</style></head><body>{svg}</body></html>')
    open(os.path.join(OUT, name + '.svg'), 'w', encoding='utf-8').write(svg)
    if os.path.exists(png): os.remove(png)
    subprocess.run([EDGE, '--headless=new', '--disable-gpu', '--hide-scrollbars', '--force-device-scale-factor=2', '--window-size=1440,560',
                    '--allow-file-access-from-files', '--virtual-time-budget=4000', '--user-data-dir=' + os.path.join(os.environ['TEMP'], 'r82_edge_' + name),
                    '--screenshot=' + png, 'file:///' + html.replace('\\', '/').replace(' ', '%20')], stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL, timeout=60)
    import time
    last = -1
    for _ in range(80):            # Edge hands the job to a child process: wait for the finished file
        size = os.path.getsize(png) if os.path.exists(png) else -1
        if size > 0 and size == last: break
        last = size; time.sleep(.25)
    print(name, os.path.getsize(png) if os.path.exists(png) else 'FAILED')

CAR = dict(tach=8000, shift_rpm=7250, limit_rpm=7950)
STATES = {
    'A_idle': dict(CAR, speed=0, rpm=900, gear='N', stage='rest', g='0.00', trip='12.4', load=(.25,)*4),
    'B_cruise': dict(CAR, speed=118, rpm=4300, gear='4', stage='rest', g='0.34', trip='12.4', temps=(84, 86, 80, 81), load=(.35, .5, .3, .45), top=141),
    'X_apple': dict(CAR, speed=60, rpm=4520, gear='3', stage='rest', g='0.12', trip='12.4', load=(.3, .35, .3, .35), fuel=.5),
    'C_build': dict(CAR, speed=133, rpm=6600, gear='4', stage='build', g='0.39', trip='12.9', temps=(90, 91, 86, 87), load=(.3, .4, .5, .6)),
    'D_shift': dict(CAR, speed=141, rpm=7250, gear='4', stage='shift', g='0.41', trip='13.1', temps=(92, 94, 88, 89), load=(.3, .4, .5, .6)),
    'E_limiter': dict(CAR, speed=143, rpm=7950, gear='4', stage='limiter', g='1.22', fuel=.62, temps=(104, 108, 96, 98), hot=(1, 1, 0, 0), load=(.5, 1., .2, .7)),
}
STATES['E_off'] = dict(STATES['E_limiter'], strobe=False)
if __name__ == '__main__':
    pick = sys.argv[1].split(',') if len(sys.argv) > 1 else list(STATES)
    seat = not (len(sys.argv) > 2 and sys.argv[2] == 'noseat')
    for f in os.listdir(OUT):
        if len(sys.argv) > 4 and f.startswith(('_ring_', '_glass_')): os.remove(os.path.join(OUT, f))
    car = png_uri(sys.argv[3]) if len(sys.argv) > 3 else png_uri(os.path.join(HERE, 'car.png'))
    from concurrent.futures import ProcessPoolExecutor
    with ProcessPoolExecutor(min(3, len(pick))) as ex:
        list(ex.map(board, ['R8_2_' + k + ('' if seat else '_noseat') for k in pick], [STATES[k] for k in pick], [seat] * len(pick), [car] * len(pick)))
