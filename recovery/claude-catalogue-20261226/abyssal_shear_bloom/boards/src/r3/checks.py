# AbyssalShearBloom board r3: PRE-CHECK lines with the visual-review tool; zones come from the generator. usage: python checks.py
import os, subprocess, numpy as np
from PIL import Image, ImageDraw
from scipy.ndimage import gaussian_filter
import water as w, gen_r3 as g
VR = os.path.expandvars(r"%USERPROFILE%\Documents\Dash_Tools\bin\visual-review.exe")
OUT = g.OUT
REV = os.path.join(OUT, 'review')
os.makedirs(REV, exist_ok=True)
S7 = ('s01_idle', 's02_mid_cruise', 's03a_buildup', 's03b_shift', 's03c_limiter_on', 's03d_limiter_off', 's04_drift_brake')


def vr(*a):
    r = subprocess.run([VR, *a], capture_output=True, text=True, encoding='utf-8', errors='replace')
    return (r.stdout + r.stderr).strip()


def z(name, box, least, m=6):
    x0, y0, x1, y1 = box
    return ['--zone', f'{name}:{round(x0 - m)},{round(y0 - m)},{round(x1 - x0 + 2 * m)},{round(y1 - y0 + 2 * m)}:{least}']


def zones(n):
    st = g.STATES[n]
    b = g.glyph_boxes(st)
    sp = b[1:-1]
    out = z('gear', b[0], 7) + z('speed', (min(q[0] for q in sp), min(q[1] for q in sp), max(q[2] for q in sp), max(q[3] for q in sp)), 4.5)
    out += z('mph', b[-1], 2.5, 10)                       # print boxes: 10 px of ground on every side
    dr = ImageDraw.Draw(Image.new('L', (4, 4)))
    for name, s, wt, cap, x, y, al, _ in g.texts(st):
        if name.startswith('rpm') or name == 'model':
            tw = dr.textlength(s, font=g.cap_font(wt, cap)); x0 = x - (tw / 2 if al == 'c' else tw if al == 'r' else 0)
            out += z(name.replace('_', ''), (x0, y - cap / 2, x0 + tw, y + cap / 2), 2.5, 10)
    out += z('logo', (g.LOGO_AT[0], g.LOGO_AT[1], g.LOGO_AT[0] + 98, g.LOGO_AT[1] + 40), 2.5)
    q = w.q_of(st['rpm'])
    if q < w.LIP_Q:
        x = w.CH_X0 + q
        out += z('front', (x - 22, -40, x + 26, 40), 3, 0)
    elif not st.get('limiter'):
        for side, nm in ((-1, 'tip_top'), (1, 'tip_bottom')):
            x, y, _, _ = w.at(q - 14, -8, side)
            out += z(nm, (x - 26, y - 26, x + 26, y + 26), 3, 0)
    else:
        for side, nm in ((-1, 'whirl_top'), (1, 'whirl_bottom')):
            out += z(nm, (g.EDDY_X - 48, side * g.EDDY_Y - 48, g.EDDY_X + 48, side * g.EDDY_Y + 48), 3, 0)
    if n == 's03c_limiter_on':
        out += z('lamp_lit', (622, -16, 646, 16), 4.5, 10)
    if n == 's04_drift_brake':
        for nm, x, y in (('slip_FL', g.POCKET_L, -g.POCKET_Y), ('slip_FR', g.POCKET_R, -g.POCKET_Y), ('slip_RL', g.POCKET_L, g.POCKET_Y), ('slip_RR', g.POCKET_R, g.POCKET_Y)):
            y = y + (-34 if y < 0 else 34) * (nm[-2] == 'F') * 0.8
            out += z(nm, (x - 44, y - 34, x + 44, y + 34), 3, 0)
    return out


print('== line 6: vr glance (960 x 540, sigma 1.5) ==')
for n in S7 + ('x1_gear10',):
    t = vr('glance', os.path.join(OUT, n + '.png'), '--anchor', 'cockpit', *zones(n), '--out', os.path.join(REV, 'glance_' + n))
    print('--', n); print('\n'.join(l for l in t.splitlines() if ':1' in l or 'no' in l.lower().split()))
print('== line 7: vr static over 01, 02, 03a and gear 10 (no figure is the same in all four) ==')
print(vr('static', *[os.path.join(OUT, n + '.png') for n in ('s01_idle', 's02_mid_cruise', 's03a_buildup', 'x1_gear10')], '--view', 'cockpit', '--out', os.path.join(REV, 'static')))
print('== line 2: vr diff lit against dark, delta 12 ==')
print(vr('diff', os.path.join(OUT, 's03c_limiter_on.png'), os.path.join(OUT, 's03d_limiter_off.png'), '--view', 'cockpit', '--delta', '12', '--out', os.path.join(REV, 'strobe')))
print('== line 4: colour vision ==')
for n in ('s03a_buildup', 's03b_shift', 's03c_limiter_on'):
    print(n, vr('cvd', os.path.join(OUT, n + '.png'), '--view', 'cockpit', '--out', os.path.join(REV, 'cvd_' + n)).splitlines()[-1])
print('== RL20: the place of the whirls at the glance, against the last build-up picture and the shift ==')
lin = lambda a: np.where(a <= 0.04045, a / 12.92, ((a + 0.055) / 1.055) ** 2.4)
L = {}
for n in ('s03a_buildup', 's03b_shift', 's03c_limiter_on', 's03d_limiter_off'):
    a = lin(np.asarray(Image.open(os.path.join(OUT, n + '.png')).convert('RGB')).astype(np.float32) / 255) @ np.array([0.2126, 0.7152, 0.0722], np.float32)
    a = a.reshape(540, 4, 960, 4).mean((1, 3)); L[n] = gaussian_filter(a, 1.5)
x0, x1 = int((1920 + g.EDDY_X - 46) / 4), int((1920 + g.EDDY_X + 46) / 4)
for side, nm in ((-1, 'top'), (1, 'bottom')):
    c = 1835 + side * g.EDDY_Y
    v = {n: a[int((c - 46) / 4):int((c + 46) / 4), x0:x1] for n, a in L.items()}
    m = v['s03c_limiter_on'] > np.percentile(v['s03c_limiter_on'], 60)
    r = {n: q[m].mean() + 0.05 for n, q in v.items()}
    print(f"   {nm}: limiter against shift {r['s03c_limiter_on'] / r['s03b_shift']:.2f}:1, against build-up {r['s03c_limiter_on'] / r['s03a_buildup']:.2f}:1, lit against dark phase {r['s03c_limiter_on'] / r['s03d_limiter_off']:.2f}:1")
print('== line 9: outside the envelope ==')
for n in S7:
    a = np.asarray(Image.open(os.path.join(OUT, n + '.png')).convert('RGB')).max(-1); a = a.copy(); a[1515:2115, 1200:2640] = 0
    yy, xx = np.nonzero(a > 0); print(f'   {n}: {len(yy)} lit px outside x 1200..2640, y 1515..2115')
