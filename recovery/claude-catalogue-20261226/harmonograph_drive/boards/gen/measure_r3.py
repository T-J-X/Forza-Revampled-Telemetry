"""python -I measure_r3.py <dir> [prefix]: strobe box, light sums, static levels, light outside the envelope, and the tool's glance contrasts. Prints one table; writes measures.json"""
import sys, os, json, subprocess, re, numpy as np
from concurrent.futures import ThreadPoolExecutor
from PIL import Image, ImageDraw
d = sys.argv[1]; pre = sys.argv[2] if len(sys.argv) > 2 else ''; full = not pre
S = ['s01_idle', 's02_cruise', 's05_buildup', 's03a_shift', 's03b_limiter_on', 's03c_limiter_off', 's04_drift']
im = {s: np.asarray(Image.open(f'{d}/{pre}{s}_crop.png').convert('RGB')) for s in S}
L = lambda a: (lambda v: np.where(v <= .04045, v / 12.92, ((v + .055) / 1.055) ** 2.4))(a.astype(np.float32) / 255) @ np.array([.2126, .7152, .0722], np.float32)
Y = {s: L(im[s]) for s in S}; out = {}; x0, y0 = (-760, -355) if full else (-600, -270)
df = np.abs(im['s03b_limiter_on'].astype(int) - im['s03c_limiter_off'].astype(int)).max(-1) > 12; h, w = df.shape
for name, m, off in (('left', df[:, :w // 2], 0), ('right', df[:, w // 2:], w // 2)):
    ys, xs = np.nonzero(m); out[f'strobe_{name}'] = [int(xs.max() - xs.min() + 1), int(ys.max() - ys.min() + 1)]
out['light_sum_k'] = {s: round(float(Y[s].sum()) / 1000, 1) for s in S}
st = np.stack([Y[s] for s in S]); still = (np.stack([im[s] for s in S]).max(0).astype(int) - np.stack([im[s] for s in S]).min(0)).max(-1) <= 2; lit = still & (st.min(0) > .002)
for cx in ((-478, 478) if full else (-384, 384)): X_, Y_ = np.meshgrid(np.arange(w) + .5 + x0, np.arange(h) + .5 + y0); lit &= np.hypot(X_ - cx, Y_ - (2 if full else 20)) > (100 if full else 120)
out['static_p95'] = round(float(np.percentile(st.min(0)[lit], 95)), 3); out['static_max'] = round(float(st.min(0)[lit].max()), 3)
if full:
    g = np.zeros((h, w), bool); g[-320 - y0:240 - y0, -720 - x0:720 - x0] = True
else:
    X, Yy = np.meshgrid(np.arange(w) + .5 + x0, np.arange(h) + .5 + y0); qx, qy = np.abs(X) - 520, np.abs(Yy) - 190; g = np.hypot(np.maximum(qx, 0), np.maximum(qy, 0)) + np.minimum(np.maximum(qx, qy), 0) <= 80
out['lit_outside'] = {s: int((im[s].max(-1)[~g] > 1).sum()) for s in S}
VR = os.path.expandvars('$USERPROFILE/Documents/Dash_Tools/bin/visual-review.exe')
if full:
    q = 1.0; Z = dict(gear=(-565, -76, 174, 156, 7), speed=(372, -58, 212, 92, 4.5), mph=(422, 42, 112, 34, 2.5), n0=(-550, 194, 40, 40, 2.5), n4=(-702, 28, 38, 40, 2.5), n8=(-630, -184, 38, 40, 2.5), unit=(-102, 188, 204, 36, 2.5), ratio=(-298, 112, 112, 36, 4.5), word=(150, 112, 150, 36, 4.5), logo=(-180, -304, 360, 34, 1.0))
else:   # read at the smallest car, the GT-R: 0.438 of the box
    q = 0.438; P = 9 / q; pad = lambda x, y, ww, hh, t: (x - P, y - P, ww + 2 * P, hh + 2 * P, t); Z = dict(gear=pad(-466, -66, 164, 172, 7), speed=pad(298, -58, 172, 88, 4.5), mph=(299, 46, 170, 68, 2.5), mph_blanked=pad(313, 50, 142, 58, 2.5), logo=pad(-292, -247, 584, 42, 2.5))   # ink boxes with 9 px of ground at 4K; mph is read in place on the untouched frame, its box clear of the digits and the ring; mph_blanked on a copy with the speed figures painted out
def one(s):
    f = f'{d}/{s}.png'
    if not full:
        c = Image.open(f'{d}/{pre}{s}_crop.png').convert('RGB'); c = c.resize((round(w * q), round(h * q)), Image.LANCZOS); b = Image.new('RGB', (3840, 2160)); b.paste(c, (1920 - c.width // 2, 1835 - c.height // 2)); f = f'{d}/{pre}{s}_gtr4k.png'; b.save(f, compress_level=1)
    a = [VR, 'glance', f, '--anchor', 'cockpit', '--out', f'{d}/glance/{pre}{s}']; alone = ''
    if not full:
        c = Image.open(f'{d}/{pre}{s}_crop.png').convert('RGB'); ImageDraw.Draw(c).rectangle((894, 208, 1074, 306), fill=(0, 0, 0)); c = c.resize((round(w * q), round(h * q)), Image.LANCZOS); b = Image.new('RGB', (3840, 2160)); b.paste(c, (1920 - c.width // 2, 1835 - c.height // 2)); g = f'{d}/{pre}{s}_mph4k.png'; b.save(g, compress_level=1)
        x, y, ww, hh, t = Z['mph_blanked']; r = subprocess.run([VR, 'glance', g, '--anchor', 'cockpit', '--out', f'{d}/glance/{pre}{s}_mph', '--zone', f'mph_blanked:{round(x * q)},{round(y * q)},{round(ww * q)},{round(hh * q)}:{t}'], capture_output=True, text=True); alone = r.stdout
    for n, (x, y, ww, hh, t) in Z.items():
        if (s == 's01_idle' and n == 'ratio') or n == 'mph_blanked': continue
        if n == 'word' and s != 's04_drift' and s != 's01_idle' and 'limiter' not in s: x, ww = x + 40, ww - 40
        a += ['--zone', f'{n}:{round(x * q)},{round(y * q)},{round(ww * q)},{round(hh * q)}:{t}']
    r = subprocess.run(a, capture_output=True, text=True); return s, r.stdout + r.stderr + alone
with ThreadPoolExecutor(4) as ex: res = list(ex.map(one, S))
out['glance'] = {}
for s, t in res:
    open(f'{d}/{pre}glance_{s}.txt', 'w', encoding='utf-8').write(t)
    out['glance'][s] = {n: m.group(1) for n in Z for m in [re.search(rf'zone {n} at .*?contrast ([\d.]+):1', t)] if m}
json.dump(out, open(f'{d}/{pre}measures.json', 'w'), indent=1); print(json.dumps(out, indent=None).replace('}, ', '},\n '))
