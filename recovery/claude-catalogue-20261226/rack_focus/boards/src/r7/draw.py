from views import *
STOP = 13.44  # degrees of the iris ring per stop: 93 degrees from T2 to T22, as the 50 mm has
STOPS = [(2, '2'), (2.83, ''), (4, '4'), (5.66, ''), (8, '8'), (11.3, ''), (16, ''), (22, '22')]
def stops(t): return 2 * math.log2(max(t, 2) / 2)
def pair_from(i): return [.90, .92, .94, .96, .98][min(i, 9 - i)]
def paint_light():
    """White paint round the iris ring as the studio lights it, by angle; from the render when there is one."""
    p = os.path.join(RUN, '..', 'turning_0', 'beauty_0.png')
    return lambda phi: .30 * max(math.cos(phi - .35), 0) ** 1.4 + .012
def board(view, state, e=0.0, jewel=True, name='TJX', bare=False):
    import comp
    V, S = VIEWS[view], STATES[state]; box = V['box']; key = 0; mark = None
    rpm, lim, shift = S['rpm'], CAR['limiter'], CAR['shift']; on_lim = rpm >= .985 * lim; at_shift = rpm >= shift
    lit = 60 if on_lim else round(rpm / lim * 60); red0 = int(shift / lim * 60); zone = rpm >= .94 * shift
    thr = max(-1, min(1, -S['g'][0] / .85)); slide = 4 * e * thr
    # Plane 1: the stone and the rev bar.
    p1 = Layer(box); p1.over(load(f'{view}_stone_{key}.png'), *V['cuts']['stone'])
    b = V['bar']; spr = load(f'{view}_lit_bar.png'); (cx, cy), (bw, bh) = b['c'], b['size']
    if spr is not None and not bare:
        left = round(cx - (int(bw * .5) + 4)) if view != 'hood' else round(cx) - (int(bw * .5) + 4); top = round(cy) - (int(bh * .5) + 4)
        gap = (b['pitch'] - b['w']) * .5; edge = lambda i: int(round(b['x0'] + b['pitch'] * i - gap)) - left
        def run(i, j, tint, k):
            if j > i:
                a = 0 if i == 0 else edge(i); z = spr.shape[1] if j == 60 else edge(j); p1.add(spr[:, a:z], left + a, top, tint, k)
        run(0, min(lit, red0), lin(INK), .72); run(red0, max(lit, red0), lin(WARN), 1.0)
        if zone: run(max(lit, red0), 60, lin(REDBASE), 1.0)
    s = Svg(box)
    if not bare:
        if zone: my, mh = V['mark']; s.rect(b['x0'] + b['pitch'] * red0 - 3.4, my, 2.4, mh, WARN)
        if V['nums']:
            ny, nc = V['nums']; span = b['pitch'] * 60
            for i in range(int(lim // 1000) + 1): s.text(b['x0'] + i * 1000 / lim * span + (0 if i else 5), ny, str(i), nc, SAIRA, 600, LABEL, 'middle')
    p1.merge(s.layer('p1')); out = Layer(box); out.merge(p1, .5 * e * thr, 1.0, 2.2 * e)
    # Plane 2: the sunk instruments and the labels.
    p2 = Layer(box); p2.over(load(f'{view}_wells_{key}.png'), *V['cuts']['wells']); s = Svg(box); coin = Svg(box); vals = Svg(box)
    if not bare:
        for t in V['tiles']: s.ticks(*t)
        gx, gy = V['dish'][0] - V['dg'] * S['g'][0], V['dish'][1] + V['dg'] * S['g'][1]; r = V['ball'] * (1 + 2 * e)
        if e < .05: coin.raw(f'<circle cx="{gx}" cy="{gy}" r="{r}" fill="{INK}"/>')
        else: coin.raw(f'<circle cx="{gx}" cy="{gy}" r="{r}" fill="{INK}" fill-opacity="{.34 - .06 * e:.2f}" stroke="{INK}" stroke-width="1.6" stroke-opacity="{.62 - .2 * e:.2f}"/>')
        for (px, py), v, c in zip(V['pedals'], (S['thr'], S['brk']), (GO, WARN)):
            w, h = V['pw'], V['ph']; f = h * v; i = f'c{int(px)}'
            if v > 0: s.raw(f'<defs><clipPath id="{i}"><rect x="{px - w / 2}" y="{py - h / 2}" width="{w}" height="{h}" rx="{w / 2}"/></clipPath><linearGradient id="g{i}"><stop offset="0" stop-color="{c}" stop-opacity=".35"/><stop offset=".3" stop-color="{c}"/><stop offset=".62" stop-color="{c}"/><stop offset="1" stop-color="{c}" stop-opacity=".3"/></linearGradient></defs><rect x="{px - w / 2}" y="{py + h / 2 - f:.1f}" width="{w}" height="{f:.1f}" fill="url(#g{i})" clip-path="url(#{i})"/>')
        for (x, y), (t, step) in zip(V['seats'], S['tyres']):
            if step: s.rect(x - 32, y - 15, 64, 30, STEP[step], 6.6, .22 if step < 3 else .5)
            s.text(x, y + 10, str(t), 20, SAIRA, 600, INK if step == 3 else STEP[step], 'middle')
        if V['tyres']: x, y = V['tyres']; s.text(x, y, 'TYRES °F', 16, track=.08); rx, rc = V['rows']; ys = sorted({y for _, y in V['seats']}); s.text(rx, ys[0] + 8, 'F', rc); s.text(rx, ys[1] + 8, 'R', rc)
        for k, t in (('g', 'G'), ('inp', 'INPUT')):
            if k in V['labels']: s.text(*V['labels'][k], t, 16, track=.08)
        x, y, c = V['gval']; vals.text(x, y, f"{math.hypot(*S['g']):.2f}", c, SAIRA, 600, INK, 'end'); s.text(x + 5, y, 'G', max(16, 42 if view == 'compact' else 0)) if view != 'compact' else s.text(x, y + 58, 'G', 42, anchor='end')
        if V['pvals']:
            for (x, y, c), v, t in zip(V['pvals'], (S['thr'], S['brk']), ('THR', 'BRK')): vals.text(x, y, str(round(v * 100)), c, SAIRA, 600, INK); s.text(x + 86, y, t, 16, track=.08)
        if V['first']:
            x, y = V['first']; x1, f = V['firstr'], S['first']
            if f[0] == 'power': s.text(x, y, 'POWER', 16, track=.08); vals.text(x - 2, y + 60, f'{f[1]:,}', 44, SAIRA, 600, INK); s.text(x + (92 if f[1] > 99 else 64), y + 60, 'HP', 16); gx, gy = V['gap']; s.text(gx, gy, f'PEAK {f[2]:,}', 20, SAIRA, 600, MUTED, 'start' if gx == x else 'end')
            else:
                s.text(x, y, f'LAP {f[3]}', 16, track=.08); s.text(x1, y, f'P{f[4]}', 16, anchor='end', fill=MUTED); vals.text(x - 2, y + 60, f[1], 44, SAIRA, 600, INK)
                gx, gy = V['gap']; s.text(gx, gy, f[2].replace('-', '\u2212'), 30, SAIRA, 600, GO if f[2][0] == '-' else AMBER, 'start' if gx == x else 'end')
                if gx == x: s.text(x + 92, gy, 'BEST', 16, track=.08)
        lampset = [('SPIN', 'S'), ('LOCK', 'L'), ('FUEL', 'F'), ('TYRE', 'T')]
        for (x, y), (t, k) in zip(V['lamps'], lampset): s.text(x + 26, y + 8, t, 16, fill=AMBER if k in S['lamps'] else LABEL, track=.08)
        if 'words' in V:
            x, y = V['words']
            for i, (t, k) in enumerate(lampset): s.text(x + 128 * i, y, t, 42, SAIRA, 600, AMBER if k in S['lamps'] else '#1C1C1C')
            mark = brand(s, V, name)
    p2.merge(s.layer('p2'))
    out.merge(p2, slide, 1 - .3 * e, 8 * e)
    if not bare: out.merge(coin.layer('coin'), slide, 1 - .3 * e)
    lamp = load('lit_lamp.png')  # A lit warning stays sharp.
    if not bare:
        for (x, y), k in zip(V['lamps'], 'SLFT'):
            if k in S['lamps']: out.add(lamp, x - 19, y - 19, lin(AMBER), 1.0)
        out.merge(vals.layer('vals'), .5 * e * thr, 1.0, 2.2 * e)
    # Plane 0: the barrel, its lamps, the gear and the speed. Always sharp.
    out.over(load(f'{view}_rail_{key}.png'), *V['cuts']['rail'])
    if bare: return out
    k, ry = V['k'], V['rail']; size = lambda i: i if k == 1 else cv2.resize(i, None, fx=k, fy=k, interpolation=cv2.INTER_CUBIC)
    pod, jew = load('lit_pod.png'), load('lit_jewel.png'); glow = Layer(box)
    if pod is not None and comp.COLLECT is None:
        pod = size(pod)
        for i in range(10):
            on = at_shift or rpm >= pair_from(i) * shift
            if not on: continue
            c = WARN if on_lim else INK if at_shift else [GO, GO, AMBER, AMBER, WARN][min(i, 9 - i)]
            x = (72 * (i - 4.5) + math.copysign(22, i - 4.5)) * k; at = (x - pod.shape[1] / 2, ry - pod.shape[0] / 2)
            out.add(pod, *at, lin(c)); out.add(pod ** 5, *at, (1, 1, 1), .06 if c == WARN else .22); glow.add(pod, *at, lin(c))
        g = glow.a[..., :3]; out.a[..., :3] += .16 * gaussian_filter(g, (9, 9, 0)) + .10 * gaussian_filter(g, (26, 26, 0))
    if comp.COLLECT is None and on_lim and jewel and jew is not None: jew = size(jew); at = (-jew.shape[1] / 2, ry - jew.shape[0] / 2); out.add(jew, *at, lin('#FFE8EC')); out.add(jew ** 3, *at, (1, 1, 1), .35)
    t = min(22, 2 / max(e, 2 / 22)); ring, n = arc_text([(STOP * stops(v), m) for v, m in STOPS], 43 * k, 0, round(62 * k), 15 * k, paint_light(), '#FFFFFF', STOP * stops(t))
    out.over(ring, V['iris'] + 2 * k, ry - n)
    s = Svg(box); x, y, c = V['gear']; s.text(x, y, S['gear'], c, SAIRA, 800, INK, 'middle'); x, y, c = V['speed']; s.text(x, y, S['mph'], c, SAIRA, 600, INK, 'end')
    x, y, c = V['unit']; s.text(x, y, 'MPH', c, anchor='end' if view != 'hood' else 'start')
    if at_shift and not on_lim: x, y, w, h = V['cue']; s.rect(x, y, w, h, INK)
    if 'words' not in V: mark = brand(s, V, name)
    out.merge(s.layer('p0'))
    if mark is not None: out.over(*mark)
    return out
def brand(s, V, name):
    x, c, w = V['brand']; y = V['rail'] if 'words' not in V else V['words'][1] - c / 2; an = 'middle' if 'words' not in V else 'end'
    if name == 'TJX': s.text(x, y + c / 2, 'TJX', c, SAIRA, 700, NAME, an, .06); return None
    import comp
    if comp.COLLECT is not None: return None
    h = w * 70 / 966; x0 = x - w / 2 if an == 'middle' else x - w; a = premul(Image.open(REPO + '/assets/logos/porsche_dial.png').convert('RGBA'))
    a = cv2.resize(a, (round(w), round(h)), interpolation=cv2.INTER_AREA); a = np.dstack([a[..., 3:] * lin(NAME), a[..., 3:]]); return a, x0, y - h / 2
DAY = '#B9BDC2'  # a white bonnet in full sun, the worst ground the hood view meets
def frame(view, layer, back=None):
    """The 4K frame as the desktop shows it: coverage blends encoded colour."""
    V = VIEWS[view]; f = np.zeros((2160, 3840, 3), np.float32) if back is None else back.copy(); ax, ay = V['anchor']; x, y = ax + layer.x0, ay + layer.y0 + V['dy']
    a = layer.a[..., 3:]; rgb = np.where(a > 1e-4, layer.a[..., :3] / np.maximum(a, 1e-4), 0); extra = np.maximum(layer.a[..., :3] - rgb * a, 0)
    f[y:y + layer.h, x:x + layer.w] = enc(rgb) * a + f[y:y + layer.h, x:x + layer.w] * (1 - a) + extra; return np.clip(f, 0, 1)
def save(f, p): Image.fromarray((np.clip(f, 0, 1) * 255 + .5).astype(np.uint8)).save(p)
def collect(jobs):
    """Lays out every job once without drawing, then renders all their text in one go."""
    import comp
    comp.COLLECT = []
    for j in jobs: board(*j[0], **j[1])
    todo, comp.COLLECT = comp.COLLECT, None; comp.render(todo)
def cut(f, l):
    V = VIEWS[l.view]; x, y = V['anchor'][0] + l.x0, V['anchor'][1] + l.y0 + V['dy']; return f[y:y + l.h, x:x + l.w]
BOX = 'D:/FH6/orchestrators/scrim/compact/'
def in_car(l, car):
    """The compact view in a real frame: the GT-R at 1:1, the Subaru on the half-size sheet."""
    if car == 'gtr': im = Image.open(BOX + 'gtr_box_1to1.png').convert('RGB'); c, k = (800.5, 480), .438
    else: im = Image.open(BOX + 'COMPACT_BOX_sheet.png').convert('RGB').crop((0, 480, 800, 960)).resize((1600, 960), Image.LANCZOS); c, k = (801, 571), .674
    f = np.asarray(im, np.float32) / 255; f = f.copy(); w, h = round(l.w * k), round(l.h * k); x, y = round(c[0] - w / 2), round(c[1] - h / 2)
    a = cv2.resize(l.a, (w, h), interpolation=cv2.INTER_AREA); al = a[..., 3:]; yy, xx = np.mgrid[0:h, 0:w]; r = 80 * k; q = np.hypot(np.maximum(np.abs(xx - w / 2 + .5) - (w / 2 - r), 0), np.maximum(np.abs(yy - h / 2 + .5) - (h / 2 - r), 0)); m = np.clip(r - q + .5, 0, 1)[..., None]
    f[y:y + h, x:x + w] *= 1 - m; rgb = np.where(al > 1e-4, a[..., :3] / np.maximum(al, 1e-4), 0); f[y:y + h, x:x + w] = enc(rgb) * al + f[y:y + h, x:x + w] * (1 - al) + np.maximum(a[..., :3] - rgb * al, 0); return np.clip(f, 0, 1)
if __name__ == '__main__':
    # python draw.py OUTDIR view:state[:e][:off][:PORSCHE][:bare] ...
    import re; jobs = []
    for a in sys.argv[2:]:
        p = a.split(':'); jobs.append(((p[0], p[1]), dict(e=next((float(v) for v in p[2:] if re.fullmatch(r'[0-9.]+', v)), 0.0), jewel='off' not in p, name='PORSCHE' if 'PORSCHE' in p else 'TJX', bare='bare' in p)))
    collect(jobs); os.makedirs(sys.argv[1], exist_ok=True)
    for a, j in zip(sys.argv[2:], jobs):
        l = board(*j[0], **j[1]); l.view = j[0][0]; p = a.split(':'); back = None; out = os.path.join(sys.argv[1], a.replace(':', '_') + '.png')
        if 'day' in p: back = np.ones((2160, 3840, 3), np.float32) * np.float32([int(DAY[i:i + 2], 16) / 255 for i in (1, 3, 5)])
        if 'gtr' in p or 'subaru' in p: save(in_car(l, 'gtr' if 'gtr' in p else 'subaru'), out); continue
        f = frame(l.view, l, back); save(f if 'full' in p else cut(f, l), out)
    print('ok', len(jobs))
