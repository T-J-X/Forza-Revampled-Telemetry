# how the held shift and the limiter differ without colour: light of the bowl, the rim, the gear's halo and the lamp
import numpy as np
from PIL import Image
lin = lambda v: np.where(v <= .04045, v/12.92, ((v+.055)/1.055)**2.4); W = np.array([.2126, .7152, .0722])
Y = lambda n: lin(np.asarray(Image.open(f'out/env/{n}.png').convert('RGB')).astype(np.float32)/255)@W
for k in 'CHK':
    a, b, c = Y(f'R26_{k}_C_shift_steady'), Y(f'R26_{k}_D1_limiter_on'), Y(f'R26_{k}_D2_limiter_off'); d = np.abs(b-c) > .1
    ys, xs = np.nonzero(d); cy, cx = int(ys.mean()), int(xs.mean()); h, w = a.shape
    r = (slice(cy+60, cy+100), slice(cx-90, cx-50)) if k != 'H' else (slice(cy+28, cy+50), slice(cx-90, cx-50))
    print(k, 'bowl light, middle value: shift %.3f limiter %.3f' % (np.median(a[r]), np.median(b[r])), '| lamp: shift %.2f limiter lit %.2f dark %.2f' % tuple(np.percentile(v[ys.min():ys.max()+1, xs.min():xs.max()+1], 90) for v in (a, b, c)), '| all light: shift %.0f limiter %.0f' % (a.sum(), b.sum()))
