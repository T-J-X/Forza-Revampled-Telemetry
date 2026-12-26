# glance3.py <dir of pictures> <out> [compact]: blur gate at 960x540, sigma 1.5, every box round its glyph with background on all sides. Compact is measured at the GT-R's 0.438x.
import sys, os, json, subprocess, cv2, numpy as np
from concurrent.futures import ThreadPoolExecutor
CP = 'compact' in sys.argv[3:]
F = dict(gear=(-104, -182, 208, 226, 7), speed=(-84, 108, 168, 84, 4.5), mph=(76, 152, 96, 46, 2.5), boost=(-562, -166, 114, 54, 4.5), psi=(-532, -113, 54, 41, 2.5), peak=(-560, -74, 110, 45, 4.5), PEAK=(-556, -34, 102, 36, 2.5), g=(445, -128, 120, 62, 4.5), G=(484, -74, 42, 42, 2.5),
         s1=(-543, -220, 48, 46, 2.5), s4=(-253, -220, 48, 46, 2.5), s6=(29, -220, 48, 46, 2.5), s8=(407, -220, 48, 46, 2.5), prev=(-219, -103, 52, 60, 2.5), next=(167, -103, 52, 60, 4.5), tipL=(-352, -182, 48, 52, 4.5), tipR=(304, -182, 48, 52, 4.5), BRAKE=(-666, 168, 112, 42, 2.5), POWER=(554, 168, 112, 42, 2.5))
C = dict(gear=(-110, -186, 220, 232, 7), speed=(-130, 108, 260, 116, 4.5), prev=(-222, -108, 64, 72, 2.5), next=(158, -108, 64, 72, 2.5), tipL=(-356, -188, 56, 64, 4.5), tipR=(300, -188, 56, 64, 4.5))
ONLY5 = ('tipL', 'tipR')      # the strobe is dark until the limiter
def need(n, v, nm): return 2.5 if n == 'next' and nm[:2] not in ('04', '05') else v
def run(nm):
    out = sys.argv[2] + '/' + nm; os.makedirs(out, exist_ok=True); a = cv2.imread(f'{sys.argv[1]}/{nm}.png'); f = np.zeros((2160, 3840, 3), np.uint8); zz = []
    if CP:
        k = .438; w, h = round(1200 * k), round(540 * k); a = cv2.resize(a, (w, h), interpolation=cv2.INTER_AREA); x0, y0 = 1920 - w // 2, 1835 - h // 2; f[y0:y0 + h, x0:x0 + w] = a
        for n, v in C.items():
            if n in ONLY5 and nm != '05_limiter': continue
            zz += ['--zone', '%s:%d,%d,%d,%d:%s' % (n, x0 + (v[0] + 600) * k, y0 + (v[1] + 308) * k, round(v[2] * k), round(v[3] * k), need(n, v[4], nm))]
    else:
        a = a if a.shape[1] == 1440 else cv2.resize(a, (1440, 560), interpolation=cv2.INTER_AREA); f[1515:2075, 1200:2640] = a
        Z = dict(F); tj = f'{sys.argv[1]}/{nm}_texts.json'      # another car has its scale numbers at other places
        if nm[:2] in ('07', '08') and os.path.exists(tj):
            q = sorted((t for t in json.load(open(tj)) if t.get('slant')), key=lambda t: t['x']); pick = [q[0], q[len(q) // 3], q[2 * len(q) // 3], q[-1]]
            for n, t in zip(('s1', 's4', 's6', 's8'), pick): wd = 48 + 18 * (len(t['s']) - 1); Z[n] = (t['x'] - wd / 2 + 2, t['y'] - 37, wd, 46, 2.5)
        for n, v in Z.items():
            if n in ONLY5 and nm != '05_limiter': continue
            zz += ['--zone', f'{n}:{round(1920 + v[0])},{round(1835 + v[1])},{v[2]},{v[3]}:{need(n, v[4], nm)}']
    p = out + '/frame.png'; cv2.imwrite(p, f, [cv2.IMWRITE_PNG_COMPRESSION, 1]); r = subprocess.run([os.environ['VR'], 'glance', p, *zz, '--out', out], capture_output=True, text=True).stdout
    return nm, {l.split()[1]: (float(l.split('contrast ')[1].split(':')[0]), 'yes' in l.rsplit(':', 1)[1], 'check the box' in l) for l in r.splitlines() if l.startswith('zone ')}
N = sorted(f[:-4] for f in os.listdir(sys.argv[1]) if f[:2] in ('01', '02', '03', '04', '05', '06', '07', '08') and f.endswith('.png') and not f.endswith(('_norm.png', '_glow.png')))
with ThreadPoolExecutor(2) as ex: R = list(ex.map(run, N))
print('%-7s' % '' + ''.join('%10s' % n[:9] for n, _ in R)); bad = 0
for k in (C if CP else F):
    print('%-7s' % k + ''.join(('%8.1f%s' % (r[k][0], '  ' if r[k][1] else ' X')) if k in r else '%10s' % '-' for _, r in R)); bad += sum(k in r and not r[k][1] for n, r in R)
print('misses', bad)
