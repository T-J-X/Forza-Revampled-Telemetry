# polar unroll of the photo and a render: radius up, clock angle across; same scale, 8 px per RO-270 px
import sys, glob, numpy as np, cv2
src = sys.argv[1]; out = sys.argv[2]; degs = [float(a) for a in sys.argv[3].split(',')]
ref = cv2.imread(glob.glob('D:/FH6/dashes/lfa_v10_nurburgring/research/references/ref_13*')[0])
im = cv2.imread(src, cv2.IMREAD_UNCHANGED).astype(np.float32) / 65535.0
rn = ((im[..., :3] * im[..., 3:4]) * 255).clip(0, 255).astype(np.uint8)
S = 8; R0, R1 = 222, 280; HALF = 9.0
def strip(img, cx, cy, k, deg):
    n = int(2 * np.radians(HALF) * 255 * S)
    a = np.radians(deg - 90 + np.linspace(-HALF, HALF, n)); r = np.linspace(R1, R0, (R1 - R0) * S)
    A, R = np.meshgrid(a, r)
    return cv2.remap(img, (cx + R * k * np.cos(A)).astype(np.float32), (cy + R * k * np.sin(A)).astype(np.float32), cv2.INTER_CUBIC)
rows = []
for d in degs:
    p = strip(ref, 808, 367.5, 226 / 270, d); q = strip(rn, 560, 560, 2.0, d)
    rows.append(np.hstack([p, np.full((p.shape[0], 12, 3), 90, np.uint8), q]))
    rows.append(np.full((10, rows[0].shape[1], 3), 90, np.uint8))
cv2.imwrite(out, np.vstack(rows))
def Y(img):
    c = img.astype(np.float32) / 255; l = np.where(c <= .04045, c / 12.92, ((c + .055) / 1.055) ** 2.4); return l @ np.array([.0722, .7152, .2126], np.float32)
for d in degs:
    p = Y(strip(ref, 808, 367.5, 226 / 270, d))[:, 100:600].mean(1); q = Y(strip(rn, 560, 560, 2.0, d))[:, 100:600].mean(1)
    print('clock deg', d, '\n  r     ', ' '.join('%5d' % r for r in range(R1 - 2, R0, -3)))
    print('  photo ', ' '.join('%5.2f' % p[(R1 - r) * S - 1] for r in range(R1 - 2, R0, -3)))
    print('  render', ' '.join('%5.2f' % q[(R1 - r) * S - 1] for r in range(R1 - 2, R0, -3)))
