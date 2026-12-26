# lightsum.py <dir> <name...>: light sum (relative luminance x px) of each picture at 960x540, dash only; and how many px differ by 2:1 or more between shift and limiter
import sys, cv2, numpy as np
lin = lambda v: np.where(v <= .04045, v / 12.92, ((v + .055) / 1.055) ** 2.4); d = sys.argv[1]; Y = {}
for n in sys.argv[2:]:
    a = cv2.imread(f'{d}/{n}.png'); s = 1440 if a.shape[1] in (1440, 2880) else 1200; y = lin(a[..., ::-1].astype(np.float32) / 255.) @ np.array([.2126, .7152, .0722], np.float32); w = s // 4; Y[n] = cv2.resize(y, (w, round(a.shape[0] * w / a.shape[1])), interpolation=cv2.INTER_AREA); f = cv2.resize(y, (s, round(a.shape[0] * s / a.shape[1])), interpolation=cv2.INTER_AREA); print('%-18s light sum %8.0f   mean %.4f  max %.2f' % (n, f.sum(), f.mean(), f.max()))
K = list(Y)
for a, b in zip(K, K[1:]): p, q = Y[a], Y[b]; r = (np.maximum(p, q) + .05) / (np.minimum(p, q) + .05); print(f'{a} -> {b}: {(r >= 2).sum()} px of the 960x540 frame change by 2:1 or more; sum {100 * (q.sum() / p.sum() - 1):+.1f} %')
