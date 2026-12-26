# strobebox.py <dir> [shift name]: RL13's box: pixels whose code value differs by more than 12 between the limiter's lit and dark phase, per piece; and what the shift and the limiter differ by
import cv2, sys, numpy as np
D = sys.argv[1]; A, B = [cv2.imread(f'{D}/{n}.png').astype(int) for n in ('05_limiter', '05b_limiter_off')]; k = A.shape[1] / (1200 if A.shape[0] / A.shape[1] > .42 else 1440); ox, oy = (600, 308) if A.shape[0] / A.shape[1] > .42 else (720, 320)
d = np.abs(A - B).max(2); m = (d > 12).astype(np.uint8); n, l, s, c = cv2.connectedComponentsWithStats(cv2.dilate(m, np.ones((int(9 * k) | 1,) * 2, np.uint8)))
for i in range(1, n):
    ys, xs = np.where((l == i) & (m > 0)); print('piece at x %.0f y %.0f: box %.1f x %.1f local, %.0f px2' % (xs.mean() / k - ox, ys.mean() / k - oy, (xs.max() - xs.min() + 1) / k, (ys.max() - ys.min() + 1) / k, len(xs) / k / k))
p = m > 0; r, g, b = [A[..., i][p] / 255. for i in (2, 1, 0)]; print('red pixels in the lit phase (R-G-B > 0.25):', int(((r - g - b) > .25).sum()))
