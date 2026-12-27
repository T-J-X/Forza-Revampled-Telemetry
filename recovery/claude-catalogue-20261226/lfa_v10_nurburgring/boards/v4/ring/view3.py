import sys, numpy as np, cv2
out = sys.argv[1]; d = 'ring/out/ring_rigs/beauty_%d.png'
ims = []
for i in range(3):
    im = cv2.imread(d % i, cv2.IMREAD_UNCHANGED)
    print(i, im.shape, im.dtype)
    im = im.astype(np.float32) / (65535.0 if im.dtype == np.uint16 else 255.0)
    a = im[..., 3:4] if im.shape[2] == 4 else 1.0
    rgb = im[..., :3] * a
    # luminance stats on the metal
    lin = np.where(rgb <= .04045, rgb / 12.92, ((rgb + .055) / 1.055) ** 2.4)
    Y = lin @ np.array([.0722, .7152, .2126], np.float32)
    h, w = Y.shape; yy, xx = np.mgrid[0:h, 0:w]; r = np.hypot(xx - (w - 1) / 2, yy - (h - 1) / 2) / (w / 560.0)
    for n, a0, a1 in [('lip', 227, 228.4), ('barrel', 229.6, 241.2), ('land', 241.2, 249), ('flank', 250, 269)]:
        m = (r > a0) & (r < a1); q = np.percentile(Y[m], [5, 50, 95, 99.5]); print('  %-7s p5 %.3f p50 %.3f p95 %.3f p99.5 %.3f' % (n, *q))
    ims.append((rgb * 255).clip(0, 255).astype(np.uint8))
row = np.hstack([cv2.resize(i, (660, 660), interpolation=cv2.INTER_AREA) for i in ims])
cv2.imwrite(out, row)
