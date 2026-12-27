# photo ref_13 and the renders at one ring size (RO = 540 px), cropped by clock position
import sys, glob, numpy as np, cv2
idx = int(sys.argv[1]); out = sys.argv[2]; src = sys.argv[3] if len(sys.argv) > 3 else 'ring/out/ring_rigs/beauty_%d.png' % idx
ref = cv2.imread(glob.glob('D:/FH6/dashes/lfa_v10_nurburgring/research/references/ref_13*')[0])
k = 540.0 / 226.0
M = np.float32([[k, 0, 560 - 808 * k], [0, k, 560 - 367.5 * k]])
ph = cv2.warpAffine(ref, M, (1120, 1120), flags=cv2.INTER_CUBIC)
im = cv2.imread(src, cv2.IMREAD_UNCHANGED).astype(np.float32) / 65535.0
rn = ((im[..., :3] * im[..., 3:4]) * 255).clip(0, 255).astype(np.uint8)
def crop(a, deg, s=260):
    t = np.radians(deg - 90); x, y = 560 + 505 * np.cos(t), 560 + 505 * np.sin(t)
    x0, y0 = int(np.clip(x - s / 2, 0, 1120 - s)), int(np.clip(y - s / 2, 0, 1120 - s))
    return cv2.resize(a[y0:y0 + s, x0:x0 + s], (480, 480), interpolation=cv2.INTER_CUBIC)
rows = []
for a in (ph, rn):
    rows.append(np.hstack([crop(a, d) for d in (270, 330, 30, 120)]))
cv2.imwrite(out, np.vstack(rows))
