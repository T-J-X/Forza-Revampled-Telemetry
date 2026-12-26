import sys, numpy as np
from PIL import Image
f, k, out = sys.argv[1], float(sys.argv[2]), sys.argv[3]
enc = lambda v: np.where(v <= .0031308, v*12.92, 1.055*np.clip(v, 0, None)**(1/2.4)-.055)
r = np.load(f+'/rest_0.npy').astype(np.float32); y = r[..., :3]@np.array([.2126, .7152, .0722]); a = r[..., 3]
print('rest lum of lit px: p50 %.3f p90 %.3f p95 %.3f p99 %.3f max %.2f' % tuple(np.percentile(y[y > .004], [50, 90, 95, 99, 100])))
g = y*k; kn, tp = .12, .33; g = np.where(g > kn, kn+(tp-kn)*(1-np.exp(-(g-kn)/(tp-kn))), g)
print('graded: p95 %.3f max %.3f' % (np.percentile(g[g > .001], 95), g.max()))
l = sum(np.load(f+'/light_%s.npy' % n).astype(np.float32)[..., :3].sum(-1) for n in 'abc'); m = np.load(f+'/light_d.npy').astype(np.float32)[..., 0]
print('light max %.2f, rim max %.2f' % (l.max(), m.max()))
rows = [enc(np.clip(g, 0, 1)), enc(np.clip(y*.5, 0, 1)), enc(np.clip(l*.6, 0, 1)), enc(np.clip(m, 0, 1))]
im = Image.fromarray((np.vstack(rows)*255).astype(np.uint8)); s = 1440/im.width; im.resize((1440, int(im.height*s)), Image.LANCZOS).save(out)
