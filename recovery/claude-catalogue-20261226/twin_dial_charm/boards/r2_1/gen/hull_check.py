# TwinDialCharm r2.1: CH2 hull check at the global Full clamp (+-28 deg), Lead · Design's R0 condition.
# Scratch tool on the FH6 drive (not a repo file). Reuses the r2.1 board generator's drawing code.
# Writes hull_28.svg (a 3840x2160 review plate over 04_limiter_on, every glance zone lit) and hull_28.txt.
import math, os, sys
import numpy as np

HERE = os.path.dirname(os.path.abspath(__file__))
src = open(os.path.join(HERE, 'twin_board_r2_1.py'), encoding='utf-8').read()
src = src.split('os.makedirs(OUT')[0]
g = {}
sys.argv = [sys.argv[0], '.']
exec(compile(src, 'twin_board_r2_1.py', 'exec'), g)
OUT = sys.argv[1] if len(sys.argv) > 1 else os.path.join(HERE, '..', 'svg')

HX, HY, CORD = 1920.0, 1527.0, 130.0
CLAMP = 28.0
GROW = 1.04          # under acceleration the charm reads 4 % larger (CHARM-SPEC 4)
W2, H = 22.0, 96.0   # C5 fob box with its ring (RESEARCH 6): 44 x 96, conservative over the drawn 88
MARGIN = 24.0

def charm_pts(deg):
    # cord points + the charm box corners/edges at swing deg (generator convention: + swings left)
    a = math.radians(deg)
    d = np.array([-math.sin(a), math.cos(a)])      # cord direction (down at 0)
    n = np.array([math.cos(a), math.sin(a)])       # across the charm
    b = np.array([HX, HY]) + CORD * d
    pts = [np.array([HX, HY]) + t * CORD * d for t in np.linspace(0, 1, 14)]
    for u in np.linspace(-W2, W2, 12):
        for v in np.linspace(0, H, 24):
            pts.append(b + GROW * (u * n + v * d))
    return pts

def convex_hull(P):
    P = sorted(set(map(tuple, np.round(P, 3))))
    def cross(o, a, b): return (a[0]-o[0])*(b[1]-o[1]) - (a[1]-o[1])*(b[0]-o[0])
    lo, up = [], []
    for p in P:
        while len(lo) >= 2 and cross(lo[-2], lo[-1], p) <= 0: lo.pop()
        lo.append(p)
    for p in reversed(P):
        while len(up) >= 2 and cross(up[-2], up[-1], p) <= 0: up.pop()
        up.append(p)
    return np.array(lo[:-1] + up[:-1])

pts = []
for deg in np.arange(-CLAMP, CLAMP + 0.01, 0.5):
    pts += charm_pts(deg)
hull = convex_hull(np.array(pts))

def dist_to_hull(Q):
    # distance from points Q (n,2) to the filled convex polygon hull; 0 inside
    Q = np.asarray(Q, float)
    A, B = hull, np.roll(hull, -1, axis=0)
    AB = B - A
    AQ = Q[:, None, :] - A[None, :, :]
    t = np.clip((AQ * AB[None]).sum(-1) / (AB * AB).sum(-1)[None], 0, 1)
    proj = A[None] + t[..., None] * AB[None]
    d = np.sqrt(((Q[:, None, :] - proj) ** 2).sum(-1)).min(1)
    crs = AB[None, :, 0] * AQ[..., 1] - AB[None, :, 1] * AQ[..., 0]
    inside = (crs >= 0).all(1) | (crs <= 0).all(1)
    d[inside] = 0
    return d

def annulus(cx, cy, r0, r1, a0, a1):
    return [g['pol'](cx, cy, r, a) for r in np.linspace(r0, r1, 6) for a in np.linspace(a0, a1, 240)]

def rect(x, y, w, h):
    return [(xx, yy) for xx in np.linspace(x, x + w, 40) for yy in np.linspace(y, y + h, 40)]

def disc(cx, cy, r):
    return [g['pol'](cx, cy, rr, a) for rr in np.linspace(0, r, 12) for a in np.arange(0, 360, 1.0)]

ta = g['tach_angle']; ST, SH, LIM = g['STAGE'], g['SHIFT'], g['LIMITER']
TX, SX, CY, R = 2360, 1480, 1795, 222
ZONES = [
    # (name, CH2 glance zone?, points, svg outline)
    ('rev device: zone track + strobe glow (tach)', True, annulus(TX, CY, R - 40, R - 6, ta(ST[0]), ta(LIM)),
     ('path', g['arc_band'](TX, CY, R - 40, R - 6, ta(ST[0]), ta(LIM)))),
    ('gear field + upshift arrow', True, rect(TX - 58, CY + 60, 116, 100), ('rect', (TX - 58, CY + 60, 116, 100))),
    ('digital speed window', True, rect(SX - 70, CY + 68, 140, 82), ('rect', (SX - 70, CY + 68, 140, 82))),
    ('tyre warning needle (quarter gauge R)', True, disc(2612, 2048, 112), ('circle', (2612, 2048, 112))),
    ('SI lamp row (unlit ornament, checked as lamps)', True, rect(1820, 2044, 180, 12), ('rect', (1820, 2044, 180, 12))),
    ('speedometer face (lit print)', False, disc(SX, CY, R + 16), ('circle', (SX, CY, R + 16))),
    ('tachometer face (lit print)', False, disc(TX, CY, R + 16), ('circle', (TX, CY, R + 16))),
    ('centre page (LCD, trail / computer)', False, rect(1762, 1800, 316, 220), ('rect', (1762, 1800, 316, 220))),
]

lines = ['TwinDialCharm r2.1 CH2 hull check at the Full clamp +-28 deg (Computed, hull_check.py)',
         f'hook ({HX:.0f},{HY:.0f}), cord {CORD:.0f}, C5 box 44x96 x {GROW} (accel), swept -28..+28 step 0.5 deg',
         f'hull bbox x {hull[:,0].min():.1f}..{hull[:,0].max():.1f}, y {hull[:,1].min():.1f}..{hull[:,1].max():.1f}; margin {MARGIN:.0f} px',
         '', 'zone | CH2 glance zone | min distance from hull (px) | clear of hull + 24 px']
results = []
for name, glance, P, _ in ZONES:
    d = float(dist_to_hull(P).min())
    ok = d > MARGIN
    results.append((name, glance, d, ok))
    lines.append(f'{name} | {"yes" if glance else "no (lit face, reported)"} | {d:.1f} | {"yes" if ok else "NO"}')
all_ok = all(ok for _, gl, _, ok in results if gl)
lines += ['', f'CH2 at +-28 deg: {"yes" if all_ok else "NO"} (every glance zone clear of the hull plus 24 px)',
          f'dash clamp needed (18 deg): {"no" if all_ok else "yes"}']
txt = '\n'.join(lines)
print(txt)

# ---- review plate ----
st = dict(g['STATES']['04_limiter_on'])
svg = g['cockpit'](dict(st, charm_deg=0))   # rest pose drawn by the board code
body = svg[:-len('</svg>')]
ann = '#7FD4FF'
ov = ''
ov += g['charm'](HX, HY, CORD, 28, scale=GROW, ghost=True) + g['charm'](HX, HY, CORD, -28, scale=GROW, ghost=True)
poly = ' '.join(f'{x:.1f},{y:.1f}' for x, y in hull)
ov += f'<polygon points="{poly}" fill="{ann}" fill-opacity="0.07" stroke="{ann}" stroke-width="2"/>'
x0, x1, y0, y1 = hull[:,0].min() - MARGIN, hull[:,0].max() + MARGIN, hull[:,1].min() - MARGIN, hull[:,1].max() + MARGIN
ov += f'<rect x="{x0:.1f}" y="{y0:.1f}" width="{x1-x0:.1f}" height="{y1-y0:.1f}" fill="none" stroke="{ann}" stroke-width="2" stroke-dasharray="10 6"/>'
for (name, glance, d, ok), (_, _, _, (kind, geo)) in zip(results, ZONES):
    col = '#FFFFFF' if glance else '#8A8A8A'
    dash = '' if glance else ' stroke-dasharray="6 6"'
    if kind == 'path':
        ov += f'<path d="{geo}" fill="none" stroke="{col}" stroke-width="2"{dash}/>'
    elif kind == 'rect':
        ov += f'<rect x="{geo[0]}" y="{geo[1]}" width="{geo[2]}" height="{geo[3]}" fill="none" stroke="{col}" stroke-width="2"{dash}/>'
    else:
        ov += f'<circle cx="{geo[0]}" cy="{geo[1]}" r="{geo[2]}" fill="none" stroke="{col}" stroke-width="2"{dash}/>'
for deg in (-28, 28):
    a = math.radians(deg)
    ex, ey = HX - (CORD + H * GROW) * math.sin(a), HY + (CORD + H * GROW) * math.cos(a)
    ov += f'<line x1="{HX}" y1="{HY}" x2="{ex:.1f}" y2="{ey:.1f}" stroke="{ann}" stroke-width="1.5" stroke-dasharray="4 4"/>'
ov += f'<path d="M{HX},{HY+60} A60,60 0 0 1 {HX-60*math.sin(math.radians(28)):.1f},{HY+60*math.cos(math.radians(28)):.1f}" fill="none" stroke="{ann}" stroke-width="1.5"/>'
ov += g['text'](HX - 40, HY + 44, 16, '28°', fill=ann, weight=600)
svg = body + ov + '</svg>'
os.makedirs(OUT, exist_ok=True)
open(os.path.join(OUT, 'hull_28.svg'), 'w', encoding='utf-8').write(svg)
open(os.path.join(OUT, 'hull_28.txt'), 'w', encoding='utf-8').write(txt + '\n')
