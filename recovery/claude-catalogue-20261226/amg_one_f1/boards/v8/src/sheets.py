# sheets.py <board dir with crop_*.png (1440x560 or 2x) and c_crop_*.png> : the sheets for P1
import sys, cv2, numpy as np, os
B = sys.argv[1]; H = os.path.dirname(os.path.abspath(__file__)); FT = cv2.FONT_HERSHEY_SIMPLEX
def lab(a, t, x=14, y=26, s=.62): cv2.putText(a, t, (x, y), FT, s, (0, 0, 0), 4, cv2.LINE_AA); cv2.putText(a, t, (x, y), FT, s, (235, 235, 235), 1, cv2.LINE_AA); return a
def full(n, w=1440): a = cv2.imread(f'{B}/crop_{n}.png'); return a if a.shape[1] == w else cv2.resize(a, (w, round(a.shape[0] * w / a.shape[1])), interpolation=cv2.INTER_AREA)
def comp(n, w=1200): a = cv2.imread(f'{B}/c_crop_{n}.png'); return a if a.shape[1] == w else cv2.resize(a, (w, round(a.shape[0] * w / a.shape[1])), interpolation=cv2.INTER_AREA)
ST = [('01_idle', 'rest, 900 rpm'), ('02_mid_cruise', 'cruise, 5,200'), ('03_build_up', 'build-up, 8,000'), ('04_shift', 'shift, 8,500, steady'), ('05_limiter', 'limiter, 8,680, tips lit'), ('05b_limiter_off', 'limiter, tips dark'), ('06_drift_braking', 'drift and braking, 7,100'), ('07_low_rpm_car', 'another car: limiter at 4,500'), ('08_high_rpm_car', 'another car: limiter at 18,000')]
ST = [t for t in ST if os.path.exists(f'{B}/crop_{t[0]}.png')]; SC = [t for t in ST if os.path.exists(f'{B}/c_crop_{t[0]}.png')]
gap = lambda h, w: np.full((h, w, 3), 24, np.uint8)
def grid(items, cols, pad=10):
    h, w = items[0].shape[:2]; rows = []
    for i in range(0, len(items), cols):
        r = items[i:i + cols] + [np.zeros_like(items[0])] * (cols - len(items[i:i + cols])); rows.append(np.hstack(sum([[a, gap(h, pad)] for a in r], [])[:-1]))
    return np.vstack(sum([[r, gap(pad, rows[0].shape[1])] for r in rows], [])[:-1])
which = sys.argv[2:] or ['real', 'states', 'compact', 'sl', 'mat']
if 'real' in which:      # the real tablet (photo) and v8 at one scale: tablet width 1480 photo px = 1412 local px
    p = cv2.imread(H + '/../ref13.png'); k = 1412 / 1480; q = cv2.resize(p[430:1140, 200:1720], None, fx=k, fy=k, interpolation=cv2.INTER_AREA); q = cv2.copyMakeBorder(q, 0, 0, (1440 - q.shape[1]) // 2, 1440 - q.shape[1] - (1440 - q.shape[1]) // 2, cv2.BORDER_CONSTANT) if q.shape[1] <= 1440 else q[:, (q.shape[1] - 1440) // 2:][:, :1440]
    cv2.imwrite(B + '/sheet_real_v8.png', np.vstack([lab(q, 'the real AMG ONE (press photo)'), gap(12, 1440), lab(full('02_mid_cruise'), 'v8 board, 02 cruise')]))
if 'states' in which: cv2.imwrite(B + '/sheet_states.png', grid([lab(full(n), t) for n, t in ST], 2))
if 'sl' in which:        # shift and limiter at glance size, in colour and in grey
    r = []
    for n, t in (('04_shift', 'shift'), ('05_limiter', 'limiter'), ('05b_limiter_off', 'limiter, off phase'), ('03_build_up', 'build-up')):
        a = np.zeros((2160, 3840, 3), np.uint8); a[1515:2075, 1200:2640] = full(n); s = cv2.GaussianBlur(cv2.resize(a, (960, 540), interpolation=cv2.INTER_AREA), (0, 0), 1.5)[360:540, 260:700]
        gl = cv2.cvtColor(s, cv2.COLOR_BGR2GRAY); r.append(np.vstack([lab(s.copy(), t, 8, 18, .45), cv2.cvtColor(gl, cv2.COLOR_GRAY2BGR)]))
    s = np.vstack([np.hstack([r[0], gap(360, 8), r[1]]), gap(8, 888), np.hstack([r[2], gap(360, 8), r[3]])]); cv2.imwrite(B + '/sheet_shift_limiter_960.png', cv2.resize(s, None, fx=2, fy=2, interpolation=cv2.INTER_NEAREST))
if 'compact' in which:   # over the GT-R at 1:1 and the Subaru
    C = 'D:/FH6/orchestrators/scrim/compact/'; g = cv2.imread(C + 'gtr_box_1to1.png'); sh = cv2.imread(C + 'COMPACT_BOX_sheet.png'); sub = sh[480:960, 0:800].copy(); out = []
    def cy(a): b, gg, r = [a[..., i].astype(int) for i in range(3)]; m = (b > 170) & (gg > 170) & (r < 90); ys, xs = np.where(m); c = np.bincount(xs, minlength=a.shape[1]), np.bincount(ys, minlength=a.shape[0]); X = np.where(c[0] > .25 * c[0].max())[0]; Y = np.where(c[1] > .25 * c[1].max())[0]; return X.min(), Y.min(), X.max() + 1, Y.max() + 1
    for car, nm in ((g, 'GT-R'), (sub, 'Subaru')):
        x0, y0, x1, y1 = cy(car); print(nm, x0, y0, x1, y1, (x1 - x0) / 1200); b_, g_, r_ = [car[..., i].astype(int) for i in range(3)]; cm = ((b_ > g_ - 40) & (b_ - r_ > 45) & (g_ - r_ > 45)).astype(np.uint8); reg = np.zeros_like(cm); reg[y0 - 8:y1 + 8, x0 - 8:x1 + 8] = 1; car = cv2.inpaint(car, cv2.dilate(cm * reg, np.ones((5, 5), np.uint8)), 5, cv2.INPAINT_TELEA)
        if nm == 'Subaru':      # the factory dials are covered in the game: a black cover under the hood stands in for the scrim here
            cv_ = np.zeros(car.shape[:2], np.float32); cx_ = (x0 + x1) // 2; cv2.ellipse(cv_, (cx_, y1 - 4), (292, 214), 0, 180, 360, 1.0, -1, cv2.LINE_AA); cv2.rectangle(cv_, (cx_ - 292, y1 - 4), (cx_ + 292, y1 + 26), 1.0, -1); cv_ = cv2.GaussianBlur(cv_, (0, 0), 4); car = (car * (1 - cv_[..., None] * .985)).astype(np.uint8)
        for n in ('02_mid_cruise', '04_shift', '05_limiter'):
            a = car.copy(); w, h = x1 - x0, y1 - y0; c = cv2.resize(cv2.imread(f'{B}/c_crop_{n}.png'), (w, h), interpolation=cv2.INTER_AREA); r = round(80 * w / 1200); m = np.zeros((h, w), np.uint8); cv2.rectangle(m, (r, 0), (w - r, h), 255, -1); cv2.rectangle(m, (0, r), (w, h - r), 255, -1); [cv2.circle(m, q, r, 255, -1, cv2.LINE_AA) for q in ((r, r), (w - r - 1, r), (r, h - r - 1), (w - r - 1, h - r - 1))]
            mm = m[..., None] / 255.; a[y0:y1, x0:x1] = (c * mm + a[y0:y1, x0:x1] * (1 - mm)).astype(np.uint8); out.append((nm, n, a))
    G = [a[170:830, 60:1540] for nm, n, a in out if nm == 'GT-R']; S_ = [cv2.resize(a, (1480, 888), interpolation=cv2.INTER_CUBIC) for nm, n, a in out if nm == 'Subaru']; cv2.imwrite(B + '/sheet_compact_cars.png', np.vstack([G[0], gap(8, 1480), G[1], gap(8, 1480), G[2]])); cv2.imwrite(B + '/sheet_compact_subaru.png', S_[0][96:]); cv2.imwrite(B + '/sheet_compact.png', grid([lab(comp(n), t) for n, t in SC], 2))
if 'mat' in which:       # 3x looks at the real materials
    a = cv2.imread(f'{B}/crop_02_mid_cruise.png'); k = a.shape[1] / 1440; z = []
    for t, (x, y) in {'polished edge and carbon sill': (-716, 150), 'plinth, pocket and logo': (-240, 176), 'gear bevel': (-90, -176), 'crescent': (110, -170), 'ceiling fins and scale line': (-420, -312), 'red blade': (-420, -130), 'glass blocks': (400, -186), 'floor and ledge': (-300, 30)}.items():
        c = a[int((y + 320) * k):int((y + 320 + 90) * k), int((x + 720) * k):int((x + 720 + 240) * k)]; z.append(lab(cv2.resize(c, (720, 270), interpolation=cv2.INTER_CUBIC), t))
    cv2.imwrite(B + '/sheet_materials_3x.png', grid(z, 2))
print('sheets', which)
if 'fg1' in which:       # FG1: a film crop, the real car and our crop, for the metal and for the carbon
    F = 'D:/FH6/shared/references/film-bar_2026-12-21/'; p = cv2.imread(H + '/../ref13.png'); a = cv2.imread(f'{B}/crop_02_mid_cruise.png'); k = a.shape[1] / 1440; f3, f1 = cv2.imread(F + '03-black-titanium-G04621.png'), cv2.imread(F + '01-forged-carbon-G04083.png')
    cut = lambda im, x, y, w, t: lab(cv2.resize(im[int(y):int(y + w * 9 / 16), int(x):int(x + w)], (720, 405), interpolation=cv2.INTER_CUBIC if w < 720 else cv2.INTER_AREA), t)
    o = lambda x, y, w, t: cut(a, (x + 720) * k, (y + 320) * k, w * k, t)
    cv2.imwrite(B + '/sheet_fg1.png', grid([cut(f3, 380, 480, 420, 'film still: black titanium'), cut(p, 520, 960, 420, 'the real car: satin arch under the screen'), o(-250, 158, 144, 'v8, 5x: brushed titanium plinth'), cut(f1, 700, 480, 420, 'film still: forged carbon'), cut(p, 130, 960, 420, 'the real car: carbon under the screen'), o(-716, 172, 120, 'v8, 6x: carbon sill and polished edge')], 3))
if 'p1' in which:        # what TJX sees first
    W = 1440; p = cv2.imread(H + '/../ref13.png'); q = cv2.resize(p[352:972, 195:1715], (1450, round(620 * 1450 / 1520)), interpolation=cv2.INTER_AREA)[:, 5:1445]; hf = lambda n, t: lab(full(n, 715), t, 12, 20, .48); pair = lambda l, r: np.hstack([l, gap(l.shape[0], 10), r])
    c1, c2 = cv2.imread(B + '/sheet_compact_cars.png')[668:1328], cv2.imread(B + '/sheet_compact_subaru.png')
    cars = pair(lab(cv2.resize(c1[40:640, 380:1100], (715, 596), interpolation=cv2.INTER_AREA), 'compact, GT-R, at the shift', 12, 20, .48), lab(cv2.resize(c2[130:760, 360:1116], (715, 596), interpolation=cv2.INTER_AREA), 'compact, Subaru, cruise', 12, 20, .48)); g = gap(10, W)
    s = [lab(q, 'the real AMG ONE'), lab(full('02_mid_cruise'), 'v8, cruise', 60, 26), lab(full('04_shift'), 'shift now', 60, 26), pair(hf('01_idle', 'idle'), hf('03_build_up', 'build-up')), pair(hf('05_limiter', 'on the limiter'), hf('06_drift_braking', 'drift and braking')), cars]; cv2.imwrite(B + '/P1_sheet.png', np.vstack(sum([[x, g] for x in s], [])[:-1]), [cv2.IMWRITE_PNG_COMPRESSION, 9])
