import sys, os, numpy as np, cv2
sys.argv = ['comp5.py', 'r3', 'look3.json', 'x']
exec(open('comp5.py').read().split("if __name__")[0])
OUT = 'D:/FH6/dashes/ar_nav_wayfinder/boards/R3.2/look/'
Y = lambda i: i @ np.array([.2126, .7152, .0722])
A0 = dict(gear='5', speed=112, rpm=.55, k=.00167, tint=CYN, gate=True, dist=30, delta='−0.42')
A = dict(gear='5', speed=131, rpm=.48, k=.00167, tint=AMB, gate=True, dist=30, delta='+0.18', ghost='3', down=2, rib=.34)
B = dict(gear='4', speed=128, rpm=.93, k=.00167, tint=CYN, gate=True, dist=30, delta='−0.61')
C = dict(B, rpm=1.0, speed=131, bead=True)
base = dict(text=False, logo=False, rib=0.0, gate=False, gear='4', speed=0, k=.00167, tint=CYN, dist=0, delta='−0')
ha = hw[..., 3] > .95
off = Y(np.clip(frame(dict(base, rpm=0.0)), 0, 1)); print('metal unlit: p50 %.3f p95 %.3f max %.3f' % tuple(np.percentile(off[ha], (50, 95, 100))))
f1 = ha & (fm[..., 0] > .5); print('unlit lamp face p50 %.3f p95 %.3f' % tuple(np.percentile(off[f1], (50, 95))))
rd_ = (hw[..., 3] < .02) & (z < 60)
for n, s in (('off', dict(base, rpm=0.0)), ('cruise', A0), ('brake', A), ('shift', dict(B, text=False)), ('limiter', dict(C, text=False))):
    y = Y(np.clip(frame(dict(s, text=False)), 0, 1)); print('road light', n, 'p50 %.4f p95 %.4f p99 %.4f max %.3f' % tuple(np.percentile(y[rd_], (50, 95, 99, 100))))
sf = Y(np.clip(frame(dict(B, text=False)), 0, 1)); print('lit face at shift p50 %.3f p95 %.3f' % tuple(np.percentile(sf[f1], (50, 95))))
bo = np.abs(frame(C) - frame(dict(C, bead=False))).max(-1) > .01; ys, xs = np.where(bo); h = W // 2
for nm, sel in (('L', xs < h), ('R', xs >= h)): print('bead box', nm, xs[sel].max() - xs[sel].min() + 1, 'x', ys[sel].max() - ys[sel].min() + 1)
ims = [out('v6_' + n, frame(s)) for n, s in (('a', A0), ('b', A), ('c', B), ('d', C))]
def cap(im, t, w=None):
    pil = Image.fromarray(im[..., ::-1]); bar = Image.new('RGB', (pil.width, 34), (16, 18, 22)); ImageDraw.Draw(bar).text((12, 5), t, (200, 206, 214), ImageFont.truetype(FD + 'titillium-web/TitilliumWeb-SemiBold.ttf', 19))
    return np.vstack([np.asarray(bar)[..., ::-1], np.asarray(pil)[..., ::-1]])
T = ('Cruise: blue fill grows with revs, dim violet zone from shift_rpm', 'Brake gate: way ahead turns amber, target gear and downshifts to go', 'Shift: whole length steady violet, sill under the gear lights', 'Limiter: only the two beads strobe, kerbs and road stay steady')
c = [cap(i, t) for i, t in zip(ims, T)]
cv2.imwrite(OUT + 'ARNAV_R32_look_sheet.png', np.vstack([np.hstack([c[0], c[1]]), np.hstack([c[2], c[3]])]))
b0 = cv2.imread('D:/FH6/dashes/ar_nav_wayfinder/boards/R3.1/R31_C2_limiter.png'); b1 = cv2.imread('D:/FH6/dashes/ar_nav_wayfinder/boards/R3.1/R31_B_brake_gate.png')
film = cv2.imread('D:/FH6/shared/references/film-bar_2026-12-21/03-black-titanium-G04621.png'); print('film', film.shape)
top = np.hstack([cap(b1, 'Board R3.1 (approved): brake gate'), cap(b0, 'Board R3.1 (approved): limiter')])
mid = np.hstack([cap(ims[1], 'This look test: brake gate'), cap(ims[3], 'This look test: limiter')])
cv2.imwrite(OUT + '_tmp_top.png', np.vstack([top, mid]))
