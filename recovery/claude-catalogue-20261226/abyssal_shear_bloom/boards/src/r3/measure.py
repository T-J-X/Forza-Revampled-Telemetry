# AbyssalShearBloom board r3: the acceptance numbers, measured on the drawn pictures. usage: python measure.py
import os, numpy as np
from PIL import Image
import water as w, gen_r3 as g
from water import xs, ys, d, qq
L = lambda n: (lambda a: np.where(a <= 0.04045, a / 12.92, ((a + 0.055) / 1.055) ** 2.4))(
    np.asarray(Image.open(os.path.join(g.OUT, n)).convert('RGB')).astype(np.float64) / 255)
pic = {n: L(f'layers/{n}_picture.png') for n in g.STATES if os.path.exists(os.path.join(g.OUT, f'layers/{n}_picture.png'))}
env = {n: L(f'{n}_env.png') for n in pic}
Y = lambda a: a @ [0.2126, 0.7152, 0.0722]
yes = lambda c: 'yes' if c else 'NO '
print('1  closed ring in each limiter eddy, dimmest point of the ring against the eye (3 or more)')
p = Y(pic['s03c_limiter_on'])
for sgn in (-1, 1):
    cx, cy = g.EDDY_X, sgn * g.EDDY_Y
    eye = p[np.hypot(xs - cx, ys - cy) < 4].mean()
    ring = min(max(p[int(cy + r * np.sin(t) - w.Y0), int(cx + r * np.cos(t) - w.X0)] for r in range(12, 44))
               for t in np.radians(range(0, 360, 5)))
    print(f'   {"upper" if sgn < 0 else "lower"}: ring {ring:.3f}, eye {eye:.4f}, {ring / eye:.1f} times  {yes(ring > 3 * eye)}')
print('2  the open mouth is dark at (75, 0): largest channel, under 0.10')
for n in ('s03a_buildup', 's03b_shift', 's03c_limiter_on'):
    v = pic[n][int(0 - w.Y0), int(75 - w.X0)].max(); print(f'   {n}: {v:.3f}  {yes(v < 0.10)}')
print('3  end of the light at the glass against the tick of the same rpm, 4 px or less')
for rpm in (7000, 8000, 8600, 8730):
    E, _, _ = g.water_light(dict(rpm=rpm, thr=1.0, gear='3', speed='90'))
    for side in (-1, 1):
        m = (np.sign(ys) == side) & (d > 0.5) & (d < 4.5)
        b = np.arange(w.q_of(rpm) - 60, w.q_of(rpm) + 16)
        prof = np.array([E[m & (np.abs(qq - x) < 0.8)].mean() for x in b])
        end = b[np.nonzero(prof > 0.25 * np.median(prof[:35]))[0].max()]
        print(f'   {rpm} {"top" if side < 0 else "bottom"}: light ends {end - w.q_of(rpm):+.1f} px from the tick  {yes(abs(end - w.q_of(rpm)) <= 4)}')
print('4  the lamp before the limiter, mean light of its 24 x 30 px (as dark as in 01)')
lm = ((xs - 634) / 12) ** 2 + (ys / 15) ** 2 < 1
v = {n: Y(pic[n])[lm].mean() for n in ('s01_idle', 's02_mid_cruise', 's03a_buildup', 's03b_shift', 's04_drift_brake', 's03d_limiter_off', 's03c_limiter_on')}
print('   ' + ', '.join(f'{k[:4].strip("_")} {x:.4f}' for k, x in v.items()), yes(max(v['s03a_buildup'], v['s03b_shift'], v['s04_drift_brake']) <= 1.05 * v['s01_idle']))
print('5  slow patches along the lit wall, 10th against 90th percentile in 8 px steps (2 or more, aim 3)')
for n, q1 in (('s03b_shift', w.Q_SHIFT - 40), ('s02_mid_cruise', w.q_of(4300) - 40)):
    vals = [pic[n][(np.sign(ys) == s) & (d > 0) & (d < 22) & (np.abs(qq - x) < 4)][:, 2].mean() for s in (-1, 1) for x in np.arange(60, q1, 8)]
    a, b = np.percentile(vals, [10, 90]); print(f'   {n}: {a:.3f} to {b:.3f}, {b / a:.1f} times  {yes(b / a >= 2)}')
print('6  tip and sparks at 0.50 or less where nothing warns (largest channel in the water)')
for n in ('s01_idle', 's02_mid_cruise', 's04_drift_brake'):
    v = pic[n][w.water & (d > 1)].max(); print(f'   {n}: {v:.3f}  {yes(v <= 0.50)}')
print('7  hue of the lit water, green against blue (photo 0.53 to 0.56)')
for n in ('s02_mid_cruise', 's03b_shift', 's03c_limiter_on'):
    m = w.water & (d > 1) & (pic[n][..., 2] > 0.25) & (np.hypot(xs - 634, ys) > 40); c = pic[n][m].mean(0); print(f'   {n}: R {c[0] / c[2]:.2f}  G {c[1] / c[2]:.2f}  {yes(abs(c[1] / c[2] - 0.55) < 0.05)}')
print('8  strobe: what changes between lit and dark, box 42 px or less')
df = np.abs(env['s03c_limiter_on'] - env['s03d_limiter_off']).max(-1) > 0.002; yy, xx = np.nonzero(df)
bw, bh = xx.max() - xx.min() + 1, yy.max() - yy.min() + 1; print(f'   box {bw} x {bh} px at x {xx.min() + w.X0}, y {yy.min() + w.Y0}  {yes(max(bw, bh) <= 42)}')
print('9  sum of light over the picture (linear luminance): the held shift is the brightest')
s = {n: Y(env[n]).sum() for n in ('s01_idle', 's02_mid_cruise', 's04_drift_brake', 's03a_buildup', 's03b_shift', 's03c_limiter_on', 's03d_limiter_off')}
print('   ' + ', '.join(f'{k} {x / 1000:.1f}k' for k, x in s.items())); print('  ', yes(s['s03b_shift'] == max(s.values())), f'shift over limiter lit {s["s03b_shift"] / s["s03c_limiter_on"]:.2f}, dark {s["s03b_shift"] / s["s03d_limiter_off"]:.2f}')
wt = {n: Y(pic[n])[w.water].sum() for n in ('s03b_shift', 's03c_limiter_on')}; print(f'   water alone: shift {wt["s03b_shift"] / 1000:.1f}k, limiter {wt["s03c_limiter_on"] / 1000:.1f}k')
print('10 four frames after the drop, light left on the glass ahead (under a tenth)')
m = (d > 0) & (d < 14) & (qq > w.q_of(6430) + 40) & (qq < w.q_of(8600) - 60)
a, b = Y(pic['g1_frame0'])[m].sum(), Y(pic['g4_frame4'])[m].sum(); print(f'   {b / a:.3f}  {yes(b / a < 0.10)}')
print('11 static parts, all states: p95 at 0.20 or less, brightest 0.35 or less (glass, ports, logo, print; blue channel of lit glass left out in 01)')
m = (np.abs(d + 6.5) < 6.5) & (qq > 200); v = Y(pic['s01_idle'])[m]; print(f'   glass and ports: p95 {np.percentile(v, 95):.3f}, max {v.max():.3f}  {yes(np.percentile(v, 95) <= 0.20 and v.max() <= 0.35)}')
lo = np.asarray(Image.open(os.path.join(g.OUT, 'layers/logo_tjx.png'))); m = lo[..., 3] > 200; v = Y(env['s01_idle'])[m]; print(f'   logo: p50 {np.percentile(v, 50):.3f}, p95 {np.percentile(v, 95):.3f}, max {v.max():.3f}')
print('13 nearest lit water of any kind (blue over 0.10) to the ink of a figure or MPH, 10 px or more')
from scipy.ndimage import distance_transform_edt
for n in g.STATES:
    if n not in pic: continue
    ink = np.asarray(Image.open(os.path.join(g.OUT, f'layers/{n}_text.png')))[..., 3] > 127
    v = distance_transform_edt(~(ink & (d > 0)))[w.water & (pic[n][..., 2] > 0.10)].min(); print(f'   {n}: {v:.1f} px  {yes(v >= 10)}')
print('12 whirls clear of the figures: nearest lit water (blue over 0.05) to the glyph boxes, 10 px or more')
for n in ('s04_drift_brake', 'x1_gear10', 'x2_drift_on_limiter', 's03c_limiter_on'):
    lit = w.water & (pic[n][..., 2] > 0.10) & (d > 24); best = 999
    for x0, y0, x1, y1 in g.glyph_boxes(g.STATES[n]):
        k = np.hypot(np.maximum(np.maximum(x0 - xs, xs - x1), 0), np.maximum(np.maximum(y0 - ys, ys - y1), 0)); best = min(best, k[lit].min())
    print(f'   {n}: {best:.1f} px  {yes(best >= 10)}')
print('14 light along the outer edge of the glass (brightest pixel across the wall, every 10 px): a real edge is not even')
p = Y(pic['s01_idle']); vals = np.array([p[(np.sign(ys) == s) & (d < -7) & (d > -13) & (np.abs(qq - x) < 5) & (g.COLLAR < 0.1)].max(initial=0) for s in (-1, 1) for x in np.arange(130, w.Q_POLE - 30, 10)])
vals = vals[vals > 0]; a, b = np.percentile(vals, [10, 90]); print(f'   10th percentile {a:.3f}, 90th {b:.3f}: {b / a:.1f} times (film: brightest 10 degrees 7 times the darkest)  {yes(b / a >= 5)}')
