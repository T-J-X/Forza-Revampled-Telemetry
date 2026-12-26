"""The ComfyUI lamp head as the picture the metal mirrors: within `half` degrees of straight up, softened like frosted glass, black outside."""
from scipy.ndimage import gaussian_filter, map_coordinates as _mc
def _load(path, half=8.5, soft=.35, mid=.35):
    a = lin(np.asarray(Image.open(path).convert("L")).astype(float) / 255.); n = a.shape[0]; yy_, xx_ = np.mgrid[:n, :n]; th = np.hypot(xx_ - n / 2 + .5, yy_ - n / 2 + .5) / (n / 2) * half
    a = np.minimum(a, np.percentile(a, 99)); a = a / a[th < half].mean(); a = mid + (1 - mid) * a; a = a * np.clip((half - th) / .8, 0, 1); px = n / 2 / half
    return [gaussian_filter(a, s * px) for s in (soft, .8, 1.6, 3.0)], (soft, .8, 1.6, 3.0), px, n
LAMP = _load("D:/FH6/dashes/faraday_mandala/renders/2026-12-22_look-plate-v23/lamp_ring_81202.png")
def lamp_head(d, L=.10, tint=(.93, .98, 1.05), **_):
    im, sg, px, n = LAMP; th = np.degrees(np.arccos(np.clip(d.R[..., 2], -1, 1))); az = np.arctan2(d.R[..., 1], d.R[..., 0]); x = n / 2 - .5 + th * px * np.cos(az); y = n / 2 - .5 + th * px * np.sin(az)
    s = np.degrees(np.broadcast_to(d.spread, th.shape)) * .5; v = np.stack([_mc(i, [y, x], order=1, mode="constant") for i in im]); k = np.clip(np.interp(s, sg, range(4)), 0, 3 - 1e-6); i0 = k.astype(int); f = k - i0
    return (L * ((1 - f) * np.take_along_axis(v, i0[None], 0)[0] + f * np.take_along_axis(v, i0[None] + 1, 0)[0]))[..., None] * np.array(tint)
