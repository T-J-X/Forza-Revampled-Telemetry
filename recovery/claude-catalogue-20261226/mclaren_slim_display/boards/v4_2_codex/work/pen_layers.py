"""Runs the v4.1 drafts and records them as named layers (plates, vector art, live text) for the Penpot page."""
import json, os, re, sys, time
import numpy as np
from PIL import Image
import hw, parts, compose, v41, v41h
from hw import *
from scipy.ndimage import gaussian_filter
from ttf import Font

PEN = 'D:/FH6/dashes/mclaren_slim_display/boards/v4_2_codex/penpot/'
os.makedirs(PEN + 'img', exist_ok=True)
F = compose.REPO + '/assets/fonts/'
MICH = Font(F + 'michroma/Michroma-Regular.ttf')
FACE = {'Saira': Font(F + 'saira/Saira[wdth,wght].ttf'), 'Titillium Web': Font(F + 'titillium-web/TitilliumWeb-SemiBold.ttf')}
NAMES = {'c41': 'Scale, figures, gauges', 't41': 'Tyre temperatures', 'h41': 'Strip, figures, gauges', 'h41t': 'Shift lamp', 'h41w': 'Tyre temperatures', 's41': 'Strip, figures',
         's41t': 'Shift lamp', 'k41': 'Scale, figures', 'f41': 'Strip', 'f41t': 'Shift lamp'}
R = dict(on=False, layers=[], tracked=False, base='Plates')
_shade = hw.Canvas.shade


def shade(self, cov, amount):
    _shade(self, cov, amount)
    if R['tracked']:
        k = np.clip(cov, 0, 1) * amount
        self.a += (1 - self.a) * k


hw.Canvas.shade = shade


def put_image(name, rgba, x, y):
    im = Image.fromarray((np.clip(rgba, 0, 1) * 255 + 0.5).astype(np.uint8))
    f = f"{R['id']}_{len(R['layers']):02d}.png"
    im.save(PEN + 'img/' + f)
    R['layers'].append(dict(kind='image', name=name, file='img/' + f, x=float(x), y=float(y), w=im.width, h=im.height))


def flush(c, name):
    E, a = encode(down(c.rgb)), down(c.a[..., None])[..., 0]
    al = np.maximum(a, E.max(-1))
    al = np.where(al < 0.6 / 255, 0, al)
    R['tracked'] = True
    if al.max() <= 0:
        return
    ys, xs = np.where(al > 0)
    y0, y1, x0, x1 = ys.min(), ys.max() + 1, xs.min(), xs.max() + 1
    st = E / np.maximum(al, 1e-6)[..., None]
    put_image(name, np.dstack([st, al])[y0:y1, x0:x1], c.x0 + x0, c.y0 + y0)
    c.rgb[:] = 0; c.a[:] = 0


# ---------------------------------------------------------------- vector art

_t, _fade = compose.Svg.t, compose.Svg.fade_path


def t(self, x, y, s, font, wt, cap, fill, anchor='middle', sx=1.0, ls=0.0, op=1.0, bold=0.0):
    self.txt = getattr(self, 'txt', [])
    self.txt.append(dict(x=float(x), y=float(y), s=str(s), font=font, wt=wt, cap=float(cap), fill=fill, anchor=anchor, sx=sx, ls=ls, op=op, bold=float(bold)))
    n = len(self.body)
    _t(self, x, y, s, font, wt, cap, fill, anchor, sx, ls, op, bold)
    self.body[n] = f'<!--t:{len(self.txt) - 1}-->' + self.body[n]


def flat(d, n=26):
    """Points of a path made of M, L, H, C and A-free commands."""
    tok = re.findall(r'[MLHVC]|-?\d+\.?\d*(?:e-?\d+)?', d)
    pts, i, cmd = [], 0, None
    while i < len(tok):
        if tok[i].isalpha():
            cmd = tok[i]; i += 1
        if cmd in 'ML':
            pts.append((float(tok[i]), float(tok[i + 1]))); i += 2
        elif cmd == 'H':
            pts.append((float(tok[i]), pts[-1][1])); i += 1
        elif cmd == 'V':
            pts.append((pts[-1][0], float(tok[i]))); i += 1
        else:
            p0 = np.array(pts[-1]); p1, p2, p3 = (np.array([float(tok[i + 2 * k]), float(tok[i + 2 * k + 1])]) for k in range(3)); i += 6
            for u in np.linspace(0, 1, n)[1:]:
                pts.append(tuple((1 - u) ** 3 * p0 + 3 * (1 - u) ** 2 * u * p1 + 3 * (1 - u) * u * u * p2 + u ** 3 * p3))
    return np.array(pts)


def fade(self, d, x0, x1, stops, w, color):
    n = len(self.body)
    _fade(self, d, x0, x1, stops, w, color)
    p = flat(d)
    tan = np.gradient(p, axis=0); tan /= np.maximum(np.linalg.norm(tan, axis=1, keepdims=True), 1e-6)
    o = np.stack([-tan[:, 1], tan[:, 0]], 1) * w / 2
    q = np.concatenate([p + o, (p - o)[::-1]])
    self.body[n] = f'<!--f:M' + 'L'.join(f'{a:.2f} {b:.2f}' for a, b in q) + f'Z|url(#g{self.n})-->' + self.body[n]


compose.Svg.t, compose.Svg.fade_path = t, fade


def vector(svg, name):
    body, texts, names = [], [], []
    for b in svg.body:
        m = re.match(r'<!--t:(\d+)-->', b)
        f = re.match(r'<!--f:(.*?)\|(.*?)-->', b)
        if f:
            body.append(f'<path d="{f.group(1)}" fill="{f.group(2)}"/>'); names.append('hairline')
        elif m:
            q = svg.txt[int(m.group(1))]
            size = q['cap'] / compose.CAP[q['font']]
            if q['font'] == 'Michroma':
                d = MICH.path(q['s'], q['x'], q['y'] + q['cap'] / 2, size, q['anchor'], q['sx'], q['ls'])
                st = f' stroke="{q["fill"]}" stroke-width="{q["bold"] * (1 + q["sx"]) / 2:.2f}" stroke-linejoin="round"' if q['bold'] else ''
                o = f' opacity="{q["op"]}"' if q['op'] < 1 else ''
                body.append(f'<path d="{d}" fill="{q["fill"]}"{st}{o}/>'); names.append('figure ' + q['s'])
            else:
                texts.append(dict(q, size=size))
        else:
            b = re.sub(r'<!--.*?-->', '', b)
            body.append(b); names += ['mark'] * len(re.findall(r'<(?!/)', b))
    x0, y0, w, h = svg.box
    if body:
        s = (f'<svg xmlns="http://www.w3.org/2000/svg" width="{w}" height="{h}" viewBox="{x0} {y0} {w} {h}"><defs>{"".join(svg.defs)}</defs>'
             f'<rect x="{x0}" y="{y0}" width="{w}" height="{h}" fill="none"/>{"".join(body)}</svg>')
        R['layers'].append(dict(kind='svg', name=name, svg=s, names=names))
    if texts:
        R['layers'].append(dict(kind='text', name=name + ' · text', items=texts))


def lay(c, svg, name, bloom=None):
    if not R['tracked']:
        flush(c, R['base'])
    else:
        flush(c, R['base'] if not any(l['kind'] != 'image' for l in R['layers']) else 'Plate')
    if bloom:   # the soft light around the lit figures, under the art itself
        rgb, a = svg.render('pen_' + name)
        for sigma, gain in bloom:
            c.add(np.stack([gaussian_filter(rgb[..., i] * a, sigma * SS) for i in range(3)], -1) * gain)
        flush(c, 'Glow')
    vector(svg, NAMES.get(name.split('_')[0], name))


def needle(c, *a, **k):
    flush(c, 'Plate'); _needle(c, *a, **k); flush(c, 'Needle')


def paste(c, k, cx, cy, gain=1.0):
    flush(c, 'Plate'); _paste(c, k, cx, cy, gain)
    h, w = k.a.shape
    x, y = int(round((cx - c.x0) * SS - w / 2)), int(round((cy - c.y0) * SS - h / 2))
    c.a[y:y + h, x:x + w] = k.a
    flush(c, 'Car')


def logo(c, x, y, w, h, name='porsche', level=0.75, align='center'):
    flush(c, 'Plate')
    im = Image.open(f'{compose.REPO}/assets/logos/{name}_dial.png').convert('RGBA'); im = im.crop(im.getbbox())
    pad = min(w, h) * 0.12
    k = min((w - 2 * pad) / im.width, (h - 2 * pad) / im.height)
    tw, th = im.width * k, im.height * k
    im = im.resize((round(tw * 2), round(th * 2)), Image.LANCZOS)
    a = np.asarray(im, np.float32) / 255
    rgb = encode(decode(a[..., :3]) * level)
    cx = x + w / 2 if align == 'center' else (x + pad + tw / 2 if align == 'left' else x + w - pad - tw / 2)
    cy = y + h / 2 - h * 0.02
    put_image('LogoZone · current car (Porsche)', np.dstack([rgb, a[..., 3]]), cx - tw / 2, cy - th / 2)
    R['layers'][-1].update(w=tw, h=th, zone=[x, y, w, h])
    return tw, th


def save(path, rgb, alpha=None):
    R['last'] = path


_needle, _paste = v41.needle41, parts.paste
_hood_unit, _ring = v41h.unit41, v41h.quiet_ring


def quiet_ring(c, *a, **k):
    flush(R['canvas'], 'Housing: carbon cowl, Alcantara cheeks'); R['tracked'] = False
    _ring(c, *a, **k)
    R['tracked'] = True


def export(kind, name, strobe=True, tag=None):
    fn = dict(cockpit=v41h.cockpit41, hood=v41h.hood41, slim=v41h.slim41, compact=v41h.compact41)[kind]
    R.update(id=f'{kind}_{tag or name}', layers=[], tracked=False, base={'cockpit': 'Ring: band, rim, markers', 'compact': 'Ring: band, rim, markers', 'hood': 'Ring: band, rim, markers', 'slim': 'Housing: carbon cowl'}[kind])
    for m in (v41, v41h):
        for k, v in dict(lay=lay, logo=logo, paste=paste, needle41=needle, save=save).items():
            if hasattr(m, k):
                setattr(m, k, v)
    v41h.quiet_ring = quiet_ring
    C = hw.Canvas
    class Watch(C):
        def __init__(self, *a):
            super().__init__(*a)
            if a[2] >= 1000:
                R['canvas'] = self
    v41.Canvas = v41h.Canvas = Watch
    fn(name, strobe=strobe, tag=tag)
    flush(R['canvas'], 'Plate')
    w, h = dict(cockpit=(1440, 560), hood=(1480, 412), slim=(1480, 412), compact=(1200, 540))[kind]
    out = dict(id=R['id'], w=w, h=h, x0=-w // 2, y0=-h // 2, layers=R['layers'])
    json.dump(out, open(PEN + R['id'] + '.json', 'w', encoding='utf-8'), ensure_ascii=False)
    return R['id'], [(l['kind'][0], l['name'][:18]) for l in R['layers']]


def export_fold(th):
    """One key frame of the fold: housing and glass as a plate, the picture, the strip as vectors."""
    R.update(id=f'fold_{int(th):02d}', layers=[], tracked=False, base='Housing and glass')
    v41h.lay = lay
    c, a, q = v41h.fold41(th)
    if th == 24:
        h = v41h.O_BOT - v41h.O_TOP
        live = v41h.decode_img(np.asarray(Image.open(os.path.join(v41h.OUT, 'v41_hood_cruise.png')).convert('RGBA')))
        yt, kt = v41h.project(h, h, th)
        Y, X = np.mgrid[-206:206, -740:740].astype(np.float32)
        table = np.linspace(0, h, 400); yy, kk = zip(*[v41h.project(v_, h, th) for v_ in table])
        sv = np.interp(v41h.O_BOT - Y, yy, table).astype(np.float32); k = np.interp(v41h.O_BOT - Y, yy, kk).astype(np.float32)
        sx, sy = X / k, v41h.O_BOT - sv
        from scipy.ndimage import map_coordinates
        hole = (Y > v41h.O_BOT - yt + 8) & (Y < v41h.O_BOT - 5)
        keep = np.abs(sx) < 652 - 0.24 * np.maximum(sy - 60, 0)
        smp = np.stack([map_coordinates(live[..., j], [sy + 206, sx + 740], order=1, mode='nearest') for j in range(3)], -1) * (0.40 * (hole & keep))[..., None]
        E = encode(smp); al = E.max(-1); al = np.where(al < 1.5 / 255, 0, al)
        put_image('Picture on the glass, 40 percent, tipping with it', np.dstack([E / np.maximum(al, 1e-6)[..., None], al]), -740, -206)
        R['layers'].insert(1, R['layers'].pop())
    json.dump(dict(id=R['id'], w=1480, h=412, x0=-740, y0=-206, layers=R['layers']), open(PEN + R['id'] + '.json', 'w', encoding='utf-8'), ensure_ascii=False)
    return R['id'], [(l['kind'][0], l['name'][:18]) for l in R['layers']], f'q {q:.2f}'


if __name__ == '__main__':
    for a in sys.argv[1:]:
        if a.startswith('fold:'):
            print(*export_fold(float(a[5:])), flush=True); continue
        kind, name = a.split(':')
        off = name == 'limiter_off'
        t0 = time.time()
        print(*export(kind, 'limiter' if off else name, strobe=not off, tag=name), f'{time.time() - t0:.0f} s', flush=True)
