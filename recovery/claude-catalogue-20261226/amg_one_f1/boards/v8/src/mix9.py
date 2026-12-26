# mix2.py <states.json> [state ...]: each state of the dash from the baked light passes, in linear light; one process per state.
import sys, json, os, math, subprocess
from concurrent.futures import ProcessPoolExecutor
import cv2, numpy as np
HERE = os.path.dirname(os.path.abspath(__file__)).replace('\\', '/')
VPY, LINE, X0, X1, KX = -64.0, -232.0, -590.0, 590.0, 1.3; FX, FY, FW, FH = -720, -320, 1440, 560
LUM = np.array([.2126, .7152, .0722], np.float32)
lin = lambda v: np.where(v <= .04045, v / 12.92, ((v + .055) / 1.055) ** 2.4)
enc = lambda v: np.where(v <= .0031308, v * 12.92, 1.055 * np.maximum(v, 1e-9) ** (1 / 2.4) - .055)
LUT16 = lin(np.arange(65536, dtype=np.float32) / 65535.).astype(np.float32); LUT8 = lin(np.arange(256, dtype=np.float32) / 255.).astype(np.float32)
hexlin = lambda h: lin(np.array([int(h[i:i + 2], 16) / 255. for i in (1, 3, 5)], np.float32))
def load(p, alpha=False):
    a = cv2.imread(p, cv2.IMREAD_UNCHANGED)
    if a is None: raise SystemExit('missing ' + p)
    rgb = (LUT16 if a.dtype == np.uint16 else LUT8)[a[..., 2::-1]]
    return np.dstack([rgb, a[..., 3].astype(np.float32) / (65535. if a.dtype == np.uint16 else 255.)]) if alpha else rgb
def at_lum(hexc, L): c = hexlin(hexc); return c * (L / max(1e-6, float(c @ LUM)))
def fit(a, w, h): return a if a.shape[1] == w else cv2.resize(a, (w, h), interpolation=cv2.INTER_AREA if a.shape[1] > w else cv2.INTER_LINEAR)
HOT = {False: (((-172, -128, .7, 4.6, 14), .45, 1.05, '#FFF4F1', (-130, -146)), ((-168, -134, 3, 6, 10), 1.7, .62, '#FF9A92', (-130, -150)), ((-160, -146, 5, 6, 4), 3.4, .22, '#FF5A55', (-120, -140))),
       True: (((-173.5, -128, 2.5, 12, 16), .7, 1.05, '#FFF4F1', (-130, -146)), ((-169.5, -136, 9, 20, 9), 2.4, .95, '#FF9A92', (-130, -150)), ((-160, -146, 16, 18, 4), 4.0, .40, '#FF5A55', (-120, -140)))}      # the white-hot blade tips: (wedge, blur, level, colour, y where it starts and where it is full), full and compact
def wedge(w, h, k, y0, y1, w0, w1, end, ss=8):      # both tips: a wedge along the blade, w0 wide at the tip, w1 at its foot, closed over the last `end` px
    m = np.zeros((h, w), np.float32)
    for sg in (-1, 1):
        L, R = [], []
        for i in range(41):
            u = i / 40; y = y0 + (y1 - y0) * u; x = 318.3 + (y + 170) * .374; hw = (w0 + (w1 - w0) * u) / 2; d = y1 - y
            if d < end: hw *= (max(d, 0) / end) ** .5
            L.append(((sg * (x - hw) - FX) * k, (y - FY) * k)); R.insert(0, ((sg * (x + hw) - FX) * k, (y - FY) * k))
        p = np.array(L + R); x_, y_ = int(p[:, 0].min()) - 8, int(p[:, 1].min()) - 8; n = int(80 * k); big = np.zeros((n * ss, n * ss), np.uint8); cv2.fillPoly(big, [np.round((p - [x_, y_]) * ss * 16).astype(np.int32)], 255, cv2.LINE_AA, 4); m[y_:y_ + n, x_:x_ + n] += cv2.resize(big, (n, n), interpolation=cv2.INTER_AREA) / 255.
    return m
def state(CFG, nm, s):
    N = CFG.get('channels', 60); stops = CFG.get('stops', {}); pre = s['plates']; have = lambda n: os.path.exists(f'{pre}_{n}.png'); g_ = lambda key, d: s.get(key, d)
    w, h = CFG.get('size', [2880, 1120]); k = w / FW; cell, cbox = s.get('cell'), CFG.get('cellbox', [-130, -196, 260, 330])
    def P(n):
        a = fit(load(f'{pre}_{n}.png'), w, h).copy() if os.path.exists(f'{pre}_{n}.png') else np.zeros((h, w, 3), np.float32)
        if cell and os.path.exists(f'{cell}_{n}.png'): x0, y0, cw, chh = [int(round(v * k)) for v in (cbox[0] - FX, cbox[1] - FY, cbox[2], cbox[3])]; a[y0:y0 + chh, x0:x0 + cw] = fit(load(f'{cell}_{n}.png'), cw, chh)
        return a
    def knee(a, kn, cap): y = np.maximum(a @ LUM, 1e-6); y2 = np.where(y > kn, kn + (cap - kn) * (1 - np.exp(-(y - kn) / (cap - kn))), y); return a * (y2 / y)[..., None]
    base = P('amb')
    sm0 = lambda a, b, v: (lambda t_: t_ * t_ * (3 - 2 * t_))(min(1.0, max(0.0, (v - a) / (b - a))))
    r = s['rpm'] / s['limiter']; q = s['rpm'] / s['shift']; shift, lim = g_('is_shift', q >= 1), g_('is_limiter', False)
    ice, head, red, shc = g_('ice', '#C9E2FF'), g_('head', '#FFB020'), '#FF2D3A', g_('shift_col', '#FFFFFF'); SL = g_('shift_l', .97); climb = sm0(.55, .98, q)      # RL11: the shift stays the brightest picture
    ROOM = at_lum(red, g_('lim_room', .40)) if lim else at_lum(g_('shift_room', '#DCEAFF'), SL)
    FLOOR = at_lum(red, g_('lim_floor', .085)) if lim else at_lum(g_('shift_fl_col', '#8FBCFF'), g_('shift_floor', .085)) if shift else hexlin(g_('navy', '#1E5BD8')) * (1 - g_('climb', .60) * climb)
    MIST = at_lum(red, g_('lim_mist', .026)) if lim else at_lum(g_('shift_fl_col', '#8FBCFF'), g_('shift_mist', .022)) if shift else at_lum(g_('navy', '#1E5BD8'), g_('mist', .017)) * (1 - g_('climb', .60) * climb)
    GLASS = at_lum(red, g_('cres_lim', .075)) if lim else at_lum(ice, g_('cres_l', .10)) if shift else at_lum('#4C8DFF', g_('cres_l', .10))
    TS = g_('t_stage', [.138, .180, .235, .30]); T = TS[0] if q < .75 else TS[1] if q < .85 else TS[2] if q < .93 else TS[3]; Hd = T + g_('head_step', .035); CP = bool(g_('compact', False))
    T *= g_('t_gain', 1.0)
    RX, RY, RO, RI = g_('ring_geo', [505, -84, 96, 77]); RA, RL = g_('rods_geo', [34.5, 107]); RH = g_('rod_h', 8.0)
    yy0, xx0 = np.mgrid[0:h, 0:w].astype(np.float32); X_, Y_ = (xx0 + .5) / k + FX, (yy0 + .5) / k + FY; ax_ = np.abs(X_); sm = lambda a, b, v: (lambda t_: t_ * t_ * (3 - 2 * t_))(np.clip((v - a) / (b - a), 0, 1))
    by = np.interp(ax_, [318, 352, 390, 448, 570, 716], [-172, -84, -20, 9, 29, 47]); keep = (0 if CP else 1) * np.maximum(sm(RO + 24, RO + 16, np.hypot(X_ - RX, Y_ - RY)), np.exp(-((Y_ + g_('rod', 94)) / (RH + 1)) ** 4) * (np.abs(X_ + 505) < RL + 5) * sm(RA - 2.5, RA + 2.5, np.abs(X_ + 505)))     # ring and boost rods stay as they are
    wall = sm(300, 380, ax_) * sm(LINE + 5, LINE + 14, Y_) * (1 - sm(-22, -9, Y_ - by)) * (1 - keep); base = base * (1 - g_('wall_dim', .62) * wall)[..., None]
    redm = np.clip((base[..., 0] - 2.2 * np.maximum(base[..., 1], base[..., 2])) / np.maximum(base[..., 0], 1e-4), 0, 1); base = base * (1 + (g_('rail', 2.4) - 1) * redm)[..., None]
    up = sm(LINE - 1, LINE - 6, Y_)[..., None]; base = base * (1 - up) + knee(base * g_('ceil_amb', .6), .015, g_('ceil_amb_cap', .035)) * up
    shd = np.exp(-(X_ / 74.0) ** 4 - ((Y_ - 42) / 5.5) ** 2) * .72 + (0 if CP else 1) * np.exp(-((ax_ - 152) / 34.0) ** 4 - ((Y_ - 22) / 4.0) ** 2) * .55; FL_ = (1 - g_('contact', 1.0) * shd)[..., None]
    out = knee(base * g_('amb', 1.0), g_('knee', .12), g_('cap', .30)) + P('pool') * FL_ * FLOOR * g_('pool', 1.0) + P('face') * hexlin(g_('face', '#F4F9FF')) * g_('face_l', 1.0) * (g_('lim_face_l', 1.28) if lim else 1.0) * (1 - g_('face_floor', .85) * sm(29, 36, Y_))[..., None]
    # the ceiling: whole channels, each 1/N of the limiter
    yy, xx = np.mgrid[0:h, 0:w].astype(np.float32); X, Y = (xx + .5) / k + FX, (yy + .5) / k + FY; t = (VPY - Y) / (VPY - LINE); xl = X / np.maximum(t, 1e-3); u = (xl - X0) / (X1 - X0)
    ch = np.floor(np.log(np.maximum(1 + u * (math.exp(KX) - 1), 1e-6)) / KX * N); inn = (t >= .995); pos = r * N; zone = int(round(s['shift'] / s['limiter'] * N)); st3 = int(round(.93 * s['shift'] / s['limiter'] * N)); tab = np.zeros((N, 3), np.float32)
    for i in range(N):
        on = min(1.0, max(0.0, pos - i))
        if lim: c = at_lum(red, g_('lim_l', .234))
        elif shift: c = at_lum(red, .2126) if i >= zone else at_lum(shc, SL)
        else:
            d = max(0.0, pos - 1 - i); gg = math.exp(-d / g_('head_ch', 3.0)); L = T + (Hd - T) * gg; un = lambda hx: hexlin(hx) / float(hexlin(hx) @ LUM)
            c = (un(red) * min(L, .20) if i >= zone else (un(ice) * (1 - gg) + un(head) * gg) * L) * on + (at_lum(red, .018) if i >= zone else at_lum(ice, .0045)) * (1 - on)
        tab[i] = c
    lev = tab[np.clip(ch, 0, N - 1).astype(np.int32)] * inn[..., None]; out += knee(P('ceil'), g_('ceil_knee', .42), 1.0) * cv2.GaussianBlur(lev, (0, 0), .35 * k)
    ss = lambda a, b, v: (lambda t_: t_ * t_ * (3 - 2 * t_))(np.clip((v - a) / (b - a), 0, 1)); fog = (1 - ss(18, 74, Y - 54 * ss(300, 700, np.abs(X)))) * ss(LINE - 3, LINE + 8, Y)       # the haze hangs over the stage only
    fmask = np.clip((P('face') @ LUM) * 14, 0, 1) * (Y < 30); fkeep = (1 - g_('lim_face', .88) * fmask)[..., None] if lim else 1.0
    KR, KH = g_('room', 1.0), g_('headlight', 1.0); hcol = g_('beam_col', '#EDF1FF'); hl = Hd
    for i in range(12):
        c = min(1.0, max(0.0, r * 12 - i)); wgt = ROOM * KR if shift or lim else at_lum(ice, T) * c * KR
        if wgt.max() > 0: sg = P('seg%02d' % (i + 1)); sg = sg * (1 - up); out += sg * wgt * fkeep      # the light on the fins keeps under the lit channels (baked into each step)
    if not (shift or lim):
        hs = sorted(int(f[len(os.path.basename(pre)) + 5:-4]) for f in os.listdir(os.path.dirname(pre)) if f.startswith(os.path.basename(pre) + '_head')); rk = r * 1000
        hroom = np.zeros((h, w, 3), np.float32)
        if hs:
            j = int(np.searchsorted(hs, rk)); lo, hi = hs[max(0, j - 1)], hs[min(len(hs) - 1, j)]; f = 0 if hi == lo else (rk - lo) / (hi - lo)
            for hv, wv in ((lo, 1 - f), (hi, f)):
                if wv > .002 and not (hi == lo and hv is hi and wv == 0): hroom = hroom + P('head%04d' % hv) * np.minimum(1, g_('hcut', .04) + ss(LINE - 2, LINE + 4, Y))[..., None] * at_lum(hcol, g_('head_room', .19)) * wv * g_('headgain', 3.0) * KH
        out += knee(hroom, g_('hr_knee', .05), g_('hr_cap', .095))
    # haze: wisps from the ComfyUI plate, a beam from the head to the numeral, a curtain under the whole ceiling at the shift
    wisp = np.ones((h, w), np.float32)
    if CFG.get('haze'): hz = np.load(CFG['haze']); wy = int(330 * k); hz = cv2.resize(hz, (w, wy), interpolation=cv2.INTER_CUBIC); hz = np.roll(hz, int(g_('drift', 0.0) * k), 1); wisp[int(84 * k):int(84 * k) + wy] = np.clip(1 + g_('wisp', 1.6) * (hz - 1), .25, 2.2)[:h - int(84 * k)]
    # each lit channel lets a thin sheet of light fall into the haze; the sheets melt into each other with depth
    ur = np.log(np.maximum(1 + (X - X0) / (X1 - X0) * (math.exp(KX) - 1), 1e-6)) / KX * N; ci = np.clip(np.floor(np.nan_to_num(ur, neginf=0, posinf=N - 1)), 0, N - 1).astype(np.int32); fr = np.nan_to_num(ur - np.floor(ur), nan=.5); bar = np.exp(-((fr - .5) / .22) ** 2); dep = np.maximum(Y - LINE, 0)
    pat = .39 + (bar - .39) * np.exp(-dep / g_('sheet_d', 46.0)); ctab = cv2.GaussianBlur(tab.reshape(1, N, 3), (0, 0), .8).reshape(N, 3); pw = 10 + .55 * dep; inr = ss(-pw, pw, X - X0) * ss(-pw, pw, X1 - X); 
    uc = np.clip(np.nan_to_num(ur, neginf=0, posinf=N) - .5, 0, N - 1.001); i0 = uc.astype(np.int32); fc = (uc - i0)[..., None].astype(np.float32); cwall = ctab[i0] * (1 - fc) + ctab[i0 + 1] * fc      # the wall's light runs from one channel's colour into the next, no steps
    air = (fog * wisp * pat * inr * np.exp(-dep / g_('curtain_d', 42.0)))[..., None] * cwall * g_('curtain', .16)
    if not (shift or lim):
        hx = X0 + (X1 - X0) * (math.exp(KX * r) - 1) / (math.exp(KX) - 1); tx, ty = hx * .10, 6.0; ax, ay = tx - hx, ty - LINE; al = math.hypot(ax, ay); ax, ay = ax / al, ay / al; dx, dy = X - hx, Y - (LINE - 6)
        a_ = dx * ax + dy * ay; b_ = np.abs(-dx * ay + dy * ax); half = g_('beam_w0', 6.0) + np.maximum(a_, 0) * math.tan(math.radians(g_('beam_deg', 13.0))); e = b_ / half; prof = np.exp(-(e / .60) ** 2) * .62 + np.exp(-(e / 1.05) ** 2) * .38
        fallr = 1.0 / (1.0 + np.maximum(a_, 0) / g_('beam_r', 110.0)) ** 1.35 * (1 - ss(al * .85, al * 1.35, a_)); halo = np.exp(-np.hypot(dx * .8, dy - 6) / 26.0) * .55; air += (fog * (wisp * prof * fallr * (a_ > 0) + halo))[..., None] * at_lum(hcol, hl) * g_('beam', 1.25) * (g_('beam_rest', .62) + (1 - g_('beam_rest', .62)) * float(ss(.10, .50, np.float32(r))))      # calmer at rest
    mist = np.exp(-(X / g_('mist_w', 330.0)) ** 2) * np.exp(-(np.minimum(Y - 34, 0) / g_('mist_h', 74.0)) ** 2) * (1 - ss(40, 86, Y)) * (1 - ss(LINE + 130, LINE + 20, Y) * 0); far = np.exp(-(X / 210.0) ** 2 - ((Y + 30) / 46.0) ** 2) * .55
    air += ((mist + far) * (1 + .75 * (wisp - 1)))[..., None] * MIST
    out += knee(air, g_('air_knee', .045), g_('air_cap', .09))
    nx_ = P('next'); ln_ = nx_ @ LUM; pk_ = max(1e-4, float(np.percentile(ln_[ln_ > 1e-3], 97)) if (ln_ > 1e-3).any() else 1.0)
    if shift or lim: nx_ = nx_ * (np.clip(ln_ / pk_, 0, 1) ** g_('next_c', .7))[..., None]      # the middle of the lit glass stays clear
    out += nx_ * (at_lum(shc, g_('next_l', .8)) if shift or lim else GLASS) + P('prev') * GLASS
    out += P('blade') * at_lum(red, g_('blade_l', .30) if lim else g_('blade_rest', .085))
    if lim and not g_('strobe_off', False):          # the one strobing piece, twice: the blades' tips go white-hot
        for wd, sig, L_, col_, (yf, yt) in HOT[CP]: ck = (cv2.GaussianBlur(wedge(w, h, k, *wd) * (1 - ss(yt, yf, Y)), (0, 0), sig * k) * L_)[..., None]; hot = at_lum(col_, 1.0); out = (out * (1 - np.clip(ck, 0, 1)) + ck * hot) if sig < 1 else out + ck * hot
    def pool(cx, cy, rx, ry, f, st): d = np.hypot((X - cx) / rx, (Y - cy) / ry); return st * (1 - ss(1 - f, 1 + f, d))
    pl = np.zeros((h, w), np.float32) if CP else np.maximum(pool(-505, g_('boost_y', -70), g_('boost_rx', 96), g_('boost_ry', 92), .42, g_('pool_a', .92)) * (1 - np.exp(-((Y + g_('rod', 94)) / RH) ** 4) * ss(RA - 2.5, RA + 2.5, np.abs(X + 505))), pool(RX, RY, RI - 6, RI - 6, .06, g_('pool_a', .92))); out *= (1 - pl)[..., None]
    if not CP and have('ring'):          # each of the nine blocks lights on its own: a wedge mask round the ring's centre; all nine keep a faint level
        ang = np.degrees(np.arctan2(-(Y - RY), X - RX)) % 360; sp = (360 - 62 - 5 * 8) / 9; m = np.zeros((h, w), np.float32)
        for i, lv in s.get('ring') or []: a0 = 270 - 31 - i * (sp + 5); mid = (a0 - sp / 2) % 360; dd = np.abs((ang - mid + 180) % 360 - 180); m = np.maximum(m, lv * np.clip((sp / 2 + 2.5 - dd) / 1.5, 0, 1))
        near = np.hypot(X - RX, Y - RY) < RO + 34; pr_ = P('ring') * near[..., None]; out += pr_ * m[..., None] * at_lum(g_('ring_hex', ice), g_('ring_l', .55)) + pr_ * (1 - m)[..., None] * GLASS / max(1e-6, float(GLASS @ LUM)) * g_('ring_rest', .045)
    o = CFG['out'] + '/' + nm; json.dump({**s, 'T': T, 'Hd': Hd, 'q': q, 'shift_on': bool(shift or lim), 'lim_on': bool(lim), 'N': N, 'ringplate': have('ring'), 'ring_geo': [RX, RY, RO - 1.5, RI + 4.5], 'ring_line': g_('ring_line', 0), 'rods': CFG.get('rods', True)}, open(o + '.json', 'w'))
    if g_('live', True):
        subprocess.run(['node', HERE + '/' + CFG.get('gen', 'gen10.mjs'), o + '.json', o], check=True); lay = {}
        for part, bg in (('_norm', 'none'), ('_glow', '#000000')):
            rr_ = subprocess.run([os.environ['VR'], 'render-svg', o + part + '.svg', '--size', f'{w}x{h}', '--background', bg, '--out', o + part + '.png'], capture_output=True, text=True)
            if rr_.returncode: print(rr_.stdout, rr_.stderr)
        if g_('live', True) == 'board': out = out + load(o + '_glow.png')            # the board draws digits and lines itself
        else: n = load(o + '_norm.png', True); out = n[..., :3] * n[..., 3:] + (out + load(o + '_glow.png')) * (1 - n[..., 3:])
    if CP:                                        # the compact box: 1200 x 540, corners r 80, the room fades out before its edge
        bx0, by0, bw, bh = g_('box', [-600, -308, 1200, 540]); qx, qy = np.abs(X - (bx0 + bw / 2)) - (bw / 2 - 80), np.abs(Y - (by0 + bh / 2)) - (bh / 2 - 80); sd = np.hypot(np.maximum(qx, 0), np.maximum(qy, 0)) + np.minimum(np.maximum(qx, qy), 0) - 80
        out = out * (1 - ss(-g_('edge', 40.0), -1.5, sd))[..., None]; x0_, y0_ = int(round((bx0 - FX) * k)), int(round((by0 - FY) * k)); out = out[y0_:y0_ + int(bh * k), x0_:x0_ + int(bw * k)]
    if not CP and g_('border', True):
        bl, bt, br, bb = g_('glass', [-688.4, -301.4, 688.4, 239.0]); rr0 = 48.0; qx, qy = np.abs(X - (bl + br) / 2) - ((br - bl) / 2 - rr0), np.abs(Y - (bt + bb) / 2) - ((bb - bt) / 2 - rr0); sd = np.hypot(np.maximum(qx, 0), np.maximum(qy, 0)) + np.minimum(np.maximum(qx, qy), 0) - rr0
        b0, b1 = g_('border_px', [9.0, 27.0]); out = out * ss(b0, b1, -sd)[..., None]
    if CFG.get('house') and not CP:
        hp_ = load(CFG['house'], True); hp_[..., :3] *= hp_[..., 3:]; hp_ = fit(hp_, w, h); hp_[..., :3] = knee(hp_[..., :3] * g_('hx', .65), g_('hk', .10), g_('hcap', .35))
        if CFG.get('mask'): out = out * fit(cv2.imread(CFG['mask'], 0).astype(np.float32) / 255., w, h)[..., None]
        out = hp_[..., :3] + out * (1 - hp_[..., 3:])
        if CFG.get('logo'):                       # the car's logo in the plinth's pocket
            lg = load(CFG['logo'], True); x0, y0, x1, y1 = CFG['logo_box']; a = lg[..., 3] > .05; ys, xs = np.where(a); lg = lg[ys.min():ys.max() + 1, xs.min():xs.max() + 1]; sc_ = min((x1 - x0) * k / lg.shape[1], (y1 - y0) * k / lg.shape[0]); W_, H_ = int(lg.shape[1] * sc_), int(lg.shape[0] * sc_)
            lg[..., :3] *= lg[..., 3:]; lg = cv2.resize(lg, (W_, H_), interpolation=cv2.INTER_AREA); px, py = int(((x0 + x1) / 2 - FX) * k - W_ / 2), int(((y0 + y1) / 2 - FY) * k - H_ / 2); reg = out[py:py + H_, px:px + W_]; reg[:] = lg[..., :3] * CFG.get('logo_l', .45) + reg * (1 - lg[..., 3:])
    cv2.imwrite(o + '.png', (enc(out).clip(0, 1)[..., ::-1] * 255 + .5).astype(np.uint8)); y = out @ LUM; c0, c1 = int(20 * k), int(86 * k); y = y if CP else y[:, int(40 * k):int(1400 * k)]
    return '%-10s max %.2f  p95 %.3f  ceiling max %.3f mean %.3f' % (nm, y.max(), np.percentile(y, 95), y[c0:c1].max(), y[c0:c1].mean())
if __name__ == '__main__':
    CFG = json.load(open(sys.argv[1], encoding='utf-8')); only = sys.argv[2:]; os.makedirs(CFG['out'], exist_ok=True)
    jobs = [(nm, {**CFG.get('common', {}), **s}) for nm, s in CFG['states'].items() if not only or nm in only]
    with ProcessPoolExecutor(int(os.environ.get('PROCS', 3))) as ex:
        for f in [ex.submit(state, CFG, nm, s) for nm, s in jobs]: print(f.result())
