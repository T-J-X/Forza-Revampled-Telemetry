import glob, sys, numpy as np, cv2
def lum(img):
    c = img.astype(np.float32) / (65535. if img.dtype == np.uint16 else 255.)
    if c.shape[2] == 4: c = c[..., :3] * c[..., 3:4]
    l = np.where(c <= .04045, c / 12.92, ((c + .055) / 1.055) ** 2.4); return l @ np.array([.0722, .7152, .2126], np.float32)
def band(Y, cx, cy, k, r0, r1, deg):
    a = np.radians(deg - 90 + np.linspace(-1.5, 1.5, 7)); r = np.linspace(r0, r1, 12); A, R = np.meshgrid(a, r)
    return cv2.remap(Y, (cx + R * k * np.cos(A)).astype(np.float32), (cy + R * k * np.sin(A)).astype(np.float32), cv2.INTER_LINEAR).mean()
srcs = [('photo', lum(cv2.imread(glob.glob('D:/FH6/dashes/lfa_v10_nurburgring/research/references/ref_13*')[0])), 808, 367.5, 226 / 270)]
for s in sys.argv[1:]: srcs.append((s.split('/')[-1], lum(cv2.imread(s, cv2.IMREAD_UNCHANGED)), 560, 560, 2.0))
degs = list(range(5, 365, 10))
print('clock     ', ' '.join('%4d' % d for d in degs))
for n, Y, cx, cy, k in srcs:
    for b, r0, r1 in (('flank', 256, 267), ('land', 243.5, 248.5), ('tread', 231, 239)):
        print('%-10s' % (n[:4] + ' ' + b), ' '.join('%4.2f' % band(Y, cx, cy, k, r0, r1, d) for d in degs))
