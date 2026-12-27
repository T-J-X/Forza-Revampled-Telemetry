import numpy as np, cv2, os, sys, json
from PIL import Image, ImageDraw, ImageFont
R = 'C:/Users/Terry/Documents/FOV and Dash digtal clusters/.claude/worktrees/affectionate-feynman-8494b3/assets/'
d = sys.argv[1]; P = json.load(open(sys.argv[2])); tag = sys.argv[3]
SRC = P['scale']; SC = float(os.environ.get('OUTSC', 1)); W, H = int(P['w'] * SC), int(P['h'] * SC)
F, VP, Y0, EYE, X0, ZN, ZF = P['f'], P['vp'], P['y0'], 1.1, P['x0'], P['zn'], P['zf']; SEG = 10
def rd(n):
    a = np.load(os.path.join(d, n + '.npy'))
    return a if a.shape[:2] == (H, W) else cv2.resize(a, (W, H), interpolation=cv2.INTER_CUBIC if a.shape[1] < W else cv2.INTER_AREA)
def enc(x):
    x = np.clip(x, 0, 1); return np.where(x <= 0.0031308, x * 12.92, 1.055 * np.power(np.maximum(x, 1e-9), 1 / 2.4) - 0.055)
dec = lambda s: np.where(s <= 0.04045, s / 12.92, ((s + 0.055) / 1.055) ** 2.4)
hw, face, ms, lens, gd, gs, beam, mk = [np.clip(rd(n), 0, None) for n in ('hw', 'face', 'mspill', 'lens', 'guide', 'gspill', 'beam', 'mask')]
rs = [np.clip(rd('rspill_%02d' % i), 0, None)[..., :3] for i in range(SEG)]
fm = np.clip(mk[..., :1], 0, 1); gm = np.clip(mk[..., 1:2], 0, 1); lm = np.clip(mk[..., 2:3], 0, 1)
yy, xx = np.mgrid[0:H, 0:W]; ly = (yy + .5) / SC + Y0; lx = (xx + .5) / SC - P['w'] / 2
z = np.where(ly > VP + 4, F * EYE / np.maximum(ly - VP, 1e-3), 1e9); gx = lx * z / F
fade = np.clip((Y0 + P['h'] - 4 - ly) / 58, 0, 1); fade = fade * fade * (3 - 2 * fade)
road = (z < 1e8).astype(np.float32)[..., None] * fade[..., None]
ground = (z < 1e8).astype(np.float32)[..., None]
ph = cv2.imread(os.environ.get('GROUND', 'D:/FH6/dashes/ar_nav_wayfinder/masters/ar_nav_wayfinder_ground_e_photo.png')).astype(np.float32)[..., 1] / 255
ph = dec(ph); N = ph.shape[0]; ph = ph / cv2.GaussianBlur(np.tile(ph, (3, 3)), (0, 0), 120)[N:2 * N, N:2 * N]
# feather the seams of the raw photo (the recipe's tile is seamless already)
w = np.clip(np.minimum(np.arange(N), N - 1 - np.arange(N)) / 90.0, 0, 1); w = w[:, None] * w[None]; ph = ph * w + np.roll(ph, (N // 2, N // 2), (0, 1)) * (1 - w)
TILE = float(os.environ.get('TILE', 2.2)); GAIN = float(os.environ.get('GAIN', 2.6))
def detail(scroll=0.0, blur=0.0, n=24):
    out = np.zeros((H, W), np.float32); dz = z * z / (F * EYE) / SC + blur
    for i in range(n):
        o = (i + .5) / n - .5
        v = ((z + scroll + o * dz) / TILE * N) % N; u = ((gx + (((i * 7) % n + .5) / n - .5) * z / F / SC) / TILE * N) % N
        out += cv2.remap(np.pad(ph, ((0, 1), (0, 1)), 'wrap'), u.astype(np.float32), v.astype(np.float32), cv2.INTER_LINEAR)
    return out / n
det = np.clip(1 + (detail(n=int(os.environ.get('N', 12))) - 1) * GAIN, 0.2, 2.8)[..., None] * ground + (1 - ground)
BLUE = np.array([0.055, 0.30, 1.0]); VIO = np.array([0.36, 0.17, 1.0]); AMB = np.array([1.0, 0.36, 0.035]); CYN = np.array([0.03, 0.46, 0.95]); INK = np.array([.905, .93, .965])
def rail(frac, soft):
    ya, yb = VP + F * EYE / ZN, VP + F * EYE / ZF
    return np.clip((ly - (ya + (yb - ya) * frac)) / soft + .5, 0, 1)[..., None] if frac < 1 else np.ones((H, W, 1))
FD = R + 'fonts/'
FONT = {'cond8': (FD + 'saira-condensed/SairaCondensed-ExtraBold.ttf', None), 'cond6': (FD + 'saira-condensed/SairaCondensed-SemiBold.ttf', None), 'saira3': (FD + 'saira/Saira[wdth,wght].ttf', [100, 300]), 'tit': (FD + 'titillium-web/TitilliumWeb-SemiBold.ttf', None)}
def text(x, y, s, fam, size, anchor='ls', track=0):
    p, ax = FONT[fam]; f = ImageFont.truetype(p, int(size * SC))
    if ax:
        try: f.set_variation_by_axes([300, 100] if f.get_variation_axes()[0]['name'] in (b'Weight', 'Weight') else [100, 300])
        except Exception as e: print('axes', e, f.get_variation_axes())
    im = Image.new('L', (W, H)); dr = ImageDraw.Draw(im); X, Y = (x + P['w'] / 2) * SC, (y - Y0) * SC
    if track:
        tot = sum(f.getlength(c) + track * SC for c in s) - track * SC; X = X - tot if anchor[0] == 'r' else X
        for c in s: dr.text((X, Y), c, 255, f, 'ls'); X += f.getlength(c) + track * SC
    else: dr.text((X, Y), s, 255, f, anchor)
    return (np.asarray(im, np.float32) / 255)[..., None]
def over(img, a, c, k=1.0): return img * (1 - a) + a * np.asarray(c, np.float32) * k
def shade(img, a, s=9, k=.85):
    b = cv2.GaussianBlur(a[..., 0], (0, 0), s * SC / 2)[..., None]; return img * (1 - np.clip(b * 1.3, 0, 1) * k)
def ribbon(k, half=.8, zn=ZN, zf=180.):
    # the way ahead as light thrown on the road: soft body, brighter edges
    lat = gx - k * z * z / 2; px = z / F
    e = np.exp(-((np.abs(lat) - half) / np.maximum(1.6 * px, .028)) ** 2); body = np.clip((half - np.abs(lat)) / (px * 1.5) + .5, 0, 1)
    far = np.clip((ly - VP - 13) / 46, 0, 1) ** 1.3; near = np.clip((z - 5.9) / 1.4, 0, 1) if zn else 1
    return ((e * .95 + body * .05) * far * near)[..., None]
def logo(cx, cy, w, name='porsche_dial.png'):
    im = Image.open(R + 'logos/' + name).convert('RGBA'); bb = im.getchannel('A').getbbox(); im = im.crop(bb); h = w * im.height / im.width
    im = im.resize((int(w * SC), int(h * SC)), Image.LANCZOS); can = Image.new('RGBA', (W, H)); can.paste(im, (int((cx + P['w'] / 2 - w / 2) * SC), int((cy - Y0 - h / 2) * SC)))
    a = np.asarray(can, np.float32) / 255; return a[..., 3:4]
def frame(st):
    shift = st['rpm'] >= st.get('sh', .9); col = VIO if shift else BLUE; fr = 1.0 if shift else st['rpm']
    lum = 1.5 if shift else .62 + .5 * st['rpm']; sk = 1.35 if shift else .9
    light = beam[..., :3] * st.get('beam', .5)
    for i in range(SEG):
        light = light + rs[i] * np.clip(fr * SEG - i, 0, 1) * col * sk
    if st['gate']: light = light + gs[..., :3] * AMB * .9
    light = light + ribbon(st['k']) * st['tint'] * st.get('rib', .42)
    if st.get('logo', True):
        lg = logo(0, 206, 300); light = light + cv2.GaussianBlur(lg, (0, 0), .7 * SC)[..., None] * INK * .26 + cv2.GaussianBlur(lg, (0, 0), 7 * SC)[..., None] * INK * .012
    img = light * det * road
    ha = hw[..., 3:4]; m = hw[..., :3] * st.get('metal', .55) + ms[..., :3] * (1 - fm) * rail(fr, 5) * col * sk * .55
    img = img * (1 - ha) + m
    pl = face[..., :3] * fm * rail(fr, 3); core = np.clip(pl * lum - .62, 0, None)
    img = img + pl * lum * col + core * (.55 + .45 * col) * 1.2
    if not shift:
        zone = (1 - rail(st.get('sh', .9), 2)) * fm * face[..., :3]; img = img + zone * VIO * .10
    ya, yb = VP + F * EYE / ZN, VP + F * EYE / ZF; ys_ = ya + (yb - ya) * st.get('sh', .9)
    mark = np.exp(-((ly - ys_) / 1.15) ** 2)[..., None] * fm; img = img * (1 - mark * .9) + mark * ((VIO * .55 + .18) if not shift else np.array([.95, .93, 1.0]))
    if st['gate']:
        g = gd[..., :3] * gm; img = img + g * AMB * 1.25 + np.clip(g - .7, 0, None) * .5
    if st.get('bead'):
        q = np.clip(lens[..., :1] / 1.30, 0, 1); q = np.where(q > .55, .55 + (q - .55) * 1.0, q * 1.0) ** 2.1
        img = img * (1 - lm) + lm * (q * 1.28 * np.array([.96, .97, 1.0]) + q * .05 * VIO)
    bar = lambda hw_, hh: np.clip(hh - np.hypot(np.maximum(np.abs(lx) - (hw_ - hh), 0), ly + 97) + .5 / SC, 0, 1)[..., None]
    b6 = np.clip(bar(54, 7) * SC, 0, 1); img = over(img, b6, [.012, .012, .014])
    if shift: img = img + np.exp(-((ly + 97) / 3.6) ** 2)[..., None] * np.clip(bar(50, 5) * SC, 0, 1) * (VIO * 1.5 + .35)
    if st.get('text', True):
        g = text(0, -112, st['gear'], 'cond8', 214, 'ms'); img = over(shade(img, g), g, INK)
        s = text(-200, -112, str(st['speed']), 'saira3', 160, 'rs'); img = over(shade(img, s), s, INK)
        L = dec(np.array([0x70, 0x7C, 0x88]) / 255)
        img = over(img, text(-200, -74, 'mph', 'tit', 28, 'rs'), L); img = over(img, text(680, -258, 'CHARTED' if st['gate'] else 'UNCHARTED', 'tit', 22, 'rs', 3), L)
        dc = dec(np.array([0xFF, 0x5A, 0x63] if st['delta'][0] == '+' else [0x2B, 0xE3, 0x7A]) / 255)
        t = text(230, -150, st['delta'], 'cond8', 100); img = over(shade(img, t), t, dc); img = over(img, text(230, -120, 's vs best lap', 'tit', 28), L)
        if st['gate']:
            img = over(img, text(230, -66, 'GATE', 'tit', 28), L); t = text(314, -62, f"{st['dist']} m", 'cond6', 50); img = over(shade(img, t), t, INK)
        if st.get('ghost'):
            t = text(70, -128, st['ghost'], 'cond8', 84); img = over(shade(img, t), t, AMB * 1.0 + .02); img = over(img, text(70, -193, 'TARGET', 'tit', 24), L)
            for i in range(st.get('down', 0)):
                x = 70 + 84 * .55 + i * 14; b = (np.clip((3.5 - np.abs(lx - x - 3.5)) * SC + .5, 0, 1) * np.clip((13 - np.abs(ly + 141)) * SC + .5, 0, 1))[..., None]; img = over(shade(img, b, 5), b, AMB * 1.0 + .02)
    return img
def out(n, img):
    im = (enc(img) * 255 + .5).astype(np.uint8)[..., ::-1]; cv2.imwrite(os.path.join(d, n + '.png'), im); return im
if __name__ == '__main__':
    A0 = dict(gear='5', speed=112, rpm=.55, k=.00167, tint=CYN, gate=True, dist=30, delta='−0.42')
    A = dict(gear='5', speed=131, rpm=.48, k=.00167, tint=AMB, gate=True, dist=30, delta='+0.18', ghost='3', down=2, rib=.34)
    B = dict(gear='4', speed=128, rpm=.93, k=.00167, tint=CYN, gate=True, dist=30, delta='−0.61')
    C = dict(B, rpm=1.0, speed=131, bead=True)
    ims = [out(tag + n, frame(s)) for n, s in (('_a_cruise', A0), ('_b_brake', A), ('_c_shift', B), ('_d_limiter', C))]
    cv2.imwrite(os.path.join(d, tag + '_sheet.png'), np.vstack([np.hstack(ims[:2]), np.hstack(ims[2:])]))
