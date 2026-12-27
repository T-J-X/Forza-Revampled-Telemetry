"""RackFocus board r7: composites the recipe's own runtime pictures in linear light, as the kit will.
usage: python comp.py VIEW STATE OUT.png [--rack E] [--off] [--name TJX|PORSCHE] [--day] [--crop]"""
import sys, os, subprocess, math
import numpy as np
from PIL import Image
from scipy.ndimage import gaussian_filter
import cv2
HERE = os.path.dirname(os.path.abspath(__file__))
RUN = os.environ.get('RUNTIME', os.path.join(HERE, '..', 'rs', 'recipe', 'work', 'runtime'))
REPO = 'C:/Users/Terry/Documents/fh6-worktrees/rack_focus'
FONTS = os.path.join(HERE, 'fonts')
VR = 'C:/Users/Terry/Documents/Dash_Tools/bin/visual-review.exe'
INK, GO, AMBER, WARN = '#F4F7FB', '#2BE37A', '#FFB020', '#FF2D3A'
LABEL, MUTED, TICK, REDBASE = '#787878', '#9E9E9E', '#5C5C5C', '#3A0A0D'
NAME = '#7B7B7B'  # the brand zone stands all day: 0.20 relative luminance and no more
SAIRA, TIT = 'Saira Condensed', 'Titillium Web'
def dec(v): v = np.asarray(v, np.float32); return np.where(v <= .04045, v / 12.92, ((v + .055) / 1.055) ** 2.4).astype(np.float32)
def enc(v): v = np.clip(v, 0, 1); return np.where(v <= .0031308, v * 12.92, 1.055 * np.power(v, 1 / 2.4) - .055)
def lin(h): return dec([int(h[i:i + 2], 16) / 255 for i in (1, 3, 5)])
LUM = np.array([.2126, .7152, .0722], np.float32)
def premul(a):
    a = np.asarray(a, np.float32) / 255; rgb = dec(a[..., :3]) * a[..., 3:]; return np.dstack([rgb, a[..., 3:]])
def load(name):
    p = os.path.join(RUN, name)
    return premul(Image.open(p).convert('RGBA')) if os.path.isfile(p) else None
class Layer:
    """Premultiplied linear light over a w x h field whose left top is (x0, y0)."""
    def __init__(s, box): s.x0, s.y0, s.w, s.h = box; s.a = np.zeros((s.h, s.w, 4), np.float32)
    def spot(s, img, x, y):
        x, y = int(round(x - s.x0)), int(round(y - s.y0)); h, w = img.shape[:2]
        x0, y0, x1, y1 = max(x, 0), max(y, 0), min(x + w, s.w), min(y + h, s.h)
        return (slice(y0, y1), slice(x0, x1)), img[y0 - y:y1 - y, x0 - x:x1 - x]
    def over(s, img, x, y, k=1.0):
        if img is None or COLLECT is not None: return
        at, i = s.spot(img, x, y); i = i * k if k != 1 else i; s.a[at] = i + s.a[at] * (1 - i[..., 3:])
    def add(s, img, x, y, tint=(1, 1, 1), k=1.0):
        if img is None or COLLECT is not None: return
        at, i = s.spot(img, x, y); s.a[at][..., :3] += i[..., :3] * np.asarray(tint, np.float32) * k
    def merge(s, o, dx=0.0, light=1.0, sigma=0.0):
        if COLLECT is not None: return
        a = o.a
        if sigma > 0: a = np.dstack([gaussian_filter(a[..., k], sigma, mode='constant') for k in range(4)])
        if dx: a = cv2.warpAffine(a, np.float32([[1, 0, dx], [0, 1, 0]]), (o.w, o.h), flags=cv2.INTER_LINEAR)
        rgb = a[..., :3] * light; s.a[...] = np.dstack([rgb + s.a[..., :3] * (1 - a[..., 3:]), a[..., 3:] + s.a[..., 3:] * (1 - a[..., 3:])])
COLLECT = None
class Svg:
    def __init__(s, box): s.box = box; s.out = []
    def text(s, x, y, t, cap, fam=TIT, w=600, fill=LABEL, anchor='start', track=0.0, op=1.0):
        fs = cap / .7
        s.out.append(f'<text x="{x:.2f}" y="{y:.2f}" font-family="{fam}" font-weight="{w}" font-size="{fs:.2f}" fill="{fill}" fill-opacity="{op}" text-anchor="{anchor}" letter-spacing="{track * fs:.2f}" font-variant-numeric="tabular-nums">{t}</text>')
    def rect(s, x, y, w, h, fill, rx=0, op=1.0): s.out.append(f'<rect x="{x:.2f}" y="{y:.2f}" width="{w:.2f}" height="{h:.2f}" rx="{rx}" fill="{fill}" fill-opacity="{op}"/>')
    def raw(s, t): s.out.append(t)
    def ticks(s, x0, y0, x1, y1, a=14, w=1.5):
        c = f'stroke="{TICK}" stroke-width="{w}" fill="none"'
        s.raw(f'<path d="M{x0} {y0 + a}V{y0}H{x0 + a}M{x1 - a} {y0}H{x1}V{y0 + a}M{x0} {y1 - a}V{y1}H{x0 + a}M{x1 - a} {y1}H{x1}V{y1 - a}" {c}/>')
    def path(s):
        import hashlib
        x, y, w, h = s.box; t = f'<svg xmlns="http://www.w3.org/2000/svg" width="{w}" height="{h}" viewBox="{x} {y} {w} {h}">' + ''.join(s.out) + '</svg>'
        f = os.path.join(HERE, 'svgcache', hashlib.md5(t.encode()).hexdigest()); os.makedirs(os.path.dirname(f), exist_ok=True)
        if not os.path.isfile(f + '.png') and not os.path.isfile(f + '.svg'): open(f + '.svg', 'w', encoding='utf8').write(t)
        return f
    def layer(s, tag=''):
        l = Layer(s.box)
        if not s.out: return l
        if COLLECT is not None: COLLECT.append(s); return l
        render([s]); l.a = premul(Image.open(s.path() + '.png').convert('RGBA')); return l
def render(svgs):
    """Draws the ones not on disk yet, all of one size in one call: loading the fonts is what takes the time."""
    todo = {}
    for s in svgs:
        if s.out and not os.path.isfile(s.path() + '.png'): todo.setdefault(f'{s.box[2]}x{s.box[3]}', set()).add(s.path())
    for size, fs in todo.items():
        d = os.path.join(HERE, 'svgcache'); r = subprocess.run([VR, 'render-svg', *[f + '.svg' for f in fs], '--size', size, '--background', 'none', '--fonts', FONTS, '--out', d], capture_output=True, text=True, cwd=REPO)
        for f in fs:
            if not os.path.isfile(f + '.png'): raise SystemExit(r.stdout + r.stderr)
def arc_text(marks, r, deg, width, cap, light, fill, turn):
    """A scale printed round a ring of radius r whose axis is horizontal: marks = [(degrees, text)]."""
    k = 4; H = int(2 * math.pi * r * k); s = Svg([0, 0, width * k, H])
    for a, t in marks:
        y = H / 2 - math.radians(a) * r * k
        s.text(width * k * .44, y + cap * k / 2, t, cap * k, SAIRA, 700, '#FFFFFF', 'middle'); s.rect(width * k * (.8 if t else .87), y - .9 * k, width * k * (.2 if t else .13), 1.8 * k, '#FFFFFF')
    u = s.layer('arc').a; n = int(r)
    if COLLECT is not None: return np.zeros((2 * n, width, 4), np.float32), n
    out = np.zeros((2 * n, width, 4), np.float32); ss = 4
    for j in range(2 * n):
        acc = np.zeros((width * k, 4), np.float32); lit = 0
        for q in range(ss):
            v = (n - (j + (q + .5) / ss)) / r
            if abs(v) >= .995: continue
            phi = math.asin(v); row = H / 2 - (phi + math.radians(turn)) * r * k
            if 0 <= row < H - 1:
                f = row - int(row); acc += (u[int(row)] * (1 - f) + u[int(row) + 1] * f) / ss
            lit += light(phi) / ss
        out[j] = cv2.resize(acc[None], (width, 1), interpolation=cv2.INTER_AREA)[0]; out[j, :, :3] *= lin(fill) * lit
    return out, n
