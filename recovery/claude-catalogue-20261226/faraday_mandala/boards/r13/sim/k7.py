"""The chosen mix K7: writes the plate (RGBA, sRGB, straight alpha) and the brim, and measures both."""
import sys; sys.argv = [sys.argv[0], "."]; exec(open("mix.py").read()); import cv2
W7 = dict(key_l=.130, key_s=.030, top_box=.036, sky=.006, side_t=.020, side_l=.022, side_r=.020, side_b=.022, rim_s=.006, hdri=.012, win_l=.0012, win_r=.0012); L = cache("b"); c = grade(mix(L, W7), 1.0); a = L["a"]; report(c, a, "K7")
def rgba(c, a, f): s = np.where(a[..., None] > 1e-4, c / np.maximum(a[..., None], 1e-4), 0); o = np.concatenate([enc(np.clip(s, 0, 1)), a[..., None]], -1); cv2.imwrite(f, (o[..., [2, 1, 0, 3]] * 255).round().astype(np.uint8))
rgba(c, a, "pb0.png"); B = [load(D + "d_brim/beauty_%d.png" % i) for i in range(len(N))]; ba = B[0][..., 3]; bc = sum(W7.get(n, 0) * 32 * B[i][..., :3] for i, n in enumerate(N)); print("brim", bc.shape, "peak %.3f" % (bc @ np.array([.2126, .7152, .0722])).max())
for k in (.5, .75, 1.0):
    g = grade(bc, k); Y = g @ np.array([.2126, .7152, .0722]); h, w = Y.shape; n = 720; t = np.arange(n) * 2 * np.pi / n; r = np.linspace(94.6, 96.4, 8); v = map_coordinates(Y, [h / 2 + r[:, None] * np.sin(t) - .5, w / 2 + r[:, None] * np.cos(t) - .5], order=1).mean(0); print("brim x%.2f: %.3f at %d deg, median %.4f, darkest %.4f, over half its peak on %d deg" % (k, v.max(), np.degrees(t[v.argmax()]), np.median(v), v.min(), (v > v.max() / 2).mean() * 360))
    rgba(g, ba, "brim_%d.png" % (k * 100))
