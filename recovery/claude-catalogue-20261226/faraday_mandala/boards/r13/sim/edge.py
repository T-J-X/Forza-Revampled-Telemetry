"""Edge width of a pattern's marks: 10-90 % width in px of every edge (contrast over the steepest slope), median. edge(img HxWx3 encoded, mask)."""
import numpy as np; from scipy.ndimage import maximum_filter, minimum_filter
def edge(a, m=None):
    v = a[..., :3].astype(float) @ np.array([.2126, .7152, .0722]); gy, gx = np.gradient(v); g = np.hypot(gx, gy); c = maximum_filter(v, 9) - minimum_filter(v, 9)
    ok = (g > .02) & (g >= maximum_filter(g, 3) - 1e-9) & (c > .35 * np.percentile(c if m is None else c[m], 95))
    if m is not None: ok &= m
    w = c[ok] / np.maximum(g[ok], 1e-6); return np.percentile(w, [25, 50, 75]).round(2), int(ok.sum())
if __name__ == "__main__":
    from PIL import Image; a = np.asarray(Image.open("D:/FH6/dashes/faraday_mandala/boards/r13/metal_before_after.png").convert("RGB")) / 255.; print(a.shape)
    Image.fromarray((a[::2, ::2] * 255).astype("uint8")).save("ba_half.png")
