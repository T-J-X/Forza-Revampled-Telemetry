"""Draft hardware shading for board v4 (CPU, numpy). A stand-in for the Blender plates, not an asset.

Local px, y down. Everything is linear light; `encode` turns it into sRGB at the end.
"""
import numpy as np
from PIL import Image
from scipy.ndimage import gaussian_filter, distance_transform_edt

import os
SS = int(os.environ.get('SS', '2'))  # supersampling


class Canvas:
    def __init__(self, x0, y0, w, h):
        self.x0, self.y0, self.w, self.h = x0, y0, w, h
        self.X, self.Y = np.meshgrid(
            x0 + (np.arange(w * SS, dtype=np.float32) + 0.5) / SS,
            y0 + (np.arange(h * SS, dtype=np.float32) + 0.5) / SS,
        )
        self.rgb = np.zeros((h * SS, w * SS, 3), np.float32)
        self.a = np.zeros((h * SS, w * SS), np.float32)

    def crop(self, x0, y0, x1, y1):
        """A view of a rectangle: drawing on it draws on the canvas."""
        nj, ni = self.a.shape
        i0, i1 = max(0, int(np.floor((x0 - self.x0) * SS))), min(ni, int(np.ceil((x1 - self.x0) * SS)))
        j0, j1 = max(0, int(np.floor((y0 - self.y0) * SS))), min(nj, int(np.ceil((y1 - self.y0) * SS)))
        v = object.__new__(Canvas)
        v.x0, v.y0 = self.x0 + i0 / SS, self.y0 + j0 / SS
        v.w, v.h = (i1 - i0) / SS, (j1 - j0) / SS
        v.X, v.Y = self.X[j0:j1, i0:i1], self.Y[j0:j1, i0:i1]
        v.rgb, v.a = self.rgb[j0:j1, i0:i1], self.a[j0:j1, i0:i1]
        return v

    def around(self, pts, pad):
        xs, ys = [p[0] for p in pts], [p[1] for p in pts]
        return self.crop(min(xs) - pad, min(ys) - pad, max(xs) + pad, max(ys) + pad)

    def over(self, rgb, cov):
        """Lays an opaque layer over the canvas with a coverage mask."""
        c = np.clip(cov, 0, 1)
        self.rgb *= (1 - c)[..., None]
        self.rgb += np.asarray(rgb, np.float32) * c[..., None]
        self.a *= 1 - c
        self.a += c

    def add(self, rgb):
        """Adds light."""
        self.rgb += rgb

    def shade(self, cov, amount):
        """Darkens what is below (a contact shadow)."""
        self.rgb *= (1 - np.clip(cov, 0, 1) * amount)[..., None]


def aa(d):
    """Coverage from a signed distance in px (negative inside)."""
    return np.clip(0.5 - d * SS, 0, 1)


def smooth(a, b, x):
    w = np.asarray(b - a, np.float32)
    t = np.clip((x - a) / np.where(np.abs(w) < 1e-6, 1e-6, w), 0, 1)
    return t * t * (3 - 2 * t)


def norm(v):
    return v / np.maximum(np.linalg.norm(v, axis=-1, keepdims=True), 1e-6)


def direction(az, el):
    """az in degrees, 0 = right, 90 = up on the screen; el above the plate."""
    a, e = np.radians(az), np.radians(el)
    return np.array([np.cos(e) * np.cos(a), -np.cos(e) * np.sin(a), np.sin(e)], np.float32)


# azimuth, elevation, angular half size, radiance: a key, two strips, a dim surround
LIGHTS = [
    (122, 40, 0.26, 6.0),
    (58, 26, 0.16, 3.4),
    (188, 30, 0.34, 0.55),
    (352, 30, 0.34, 0.42),
    (268, 28, 0.34, 0.50),
    (300, 40, 0.18, 1.2),
]


def reflect_env(n, rough):
    """Radiance a mirror-like surface with normal n picks up from the lights, blurred by rough."""
    r = np.stack([2 * n[..., 2] * n[..., 0], 2 * n[..., 2] * n[..., 1], 2 * n[..., 2] ** 2 - 1], -1)
    out = np.full(r.shape[:2], 0.010, np.float32)
    for az, el, size, rad in LIGHTS:
        d = direction(az, el)
        c = np.clip((r * d).sum(-1), -1, 1)
        ang = np.arccos(c)
        s = np.hypot(size, rough * 1.15)
        out += rad * (size / s) ** 2 * np.exp(-((ang / s) ** 4 if rough < 0.12 else (ang / s) ** 2))
    # a floor below the plate stays dark, the room above is a faint grey
    out += 0.02 * np.clip(r[..., 2], 0, 1)
    return out


def spun(n, tx, ty, at=0.055, ab=0.42):
    """Turned metal: grooves run along the tangent (tx, ty), so lights smear across them."""
    t = np.stack([tx, ty, np.zeros_like(tx)], -1)
    b = np.cross(n, t)
    out = np.full(tx.shape, 0.010, np.float32)
    for az, el, size, rad in LIGHTS:
        h = norm(direction(az, el) + np.array([0, 0, 1], np.float32))
        hn = np.maximum((n * h).sum(-1), 1e-3)
        ht = (t * h).sum(-1) / hn
        hb = (b * h).sum(-1) / hn
        a = np.hypot(at, size * 0.35)
        bb = np.hypot(ab, size * 0.35)
        out += rad * 0.34 * np.exp(-((ht / a) ** 2 + (hb / bb) ** 2))
    return out


def knee(x, lo=0.12, hi=0.35):
    """Rolls highlights off from lo to a ceiling of hi (film-grade-hardware step 1)."""
    m = np.max(x, axis=-1, keepdims=True) if x.ndim == 3 else x
    y = np.where(m > lo, lo + (hi - lo) * (1 - np.exp(-(m - lo) / (hi - lo))), m)
    return x * (y / np.maximum(m, 1e-6))


def encode(rgb):
    x = np.clip(rgb, 0, 1)
    return np.where(x <= 0.0031308, 12.92 * x, 1.055 * np.power(x, 1 / 2.4) - 0.055)


def decode(s):
    s = np.asarray(s, np.float32)
    return np.where(s <= 0.04045, s / 12.92, ((s + 0.055) / 1.055) ** 2.4)


def hexlin(h):
    h = h.lstrip('#')
    return decode(np.array([int(h[i:i + 2], 16) / 255 for i in (0, 2, 4)], np.float32))


def down(img):
    h, w = img.shape[:2]
    return img.reshape(h // SS, SS, w // SS, SS, -1).mean((1, 3))


def profile_normal(r, ux, uy, knots):
    """Normal of a turned part whose height is given at radii `knots` = [(r, h), ...]."""
    rr = np.array([k[0] for k in knots], np.float32)
    hh = np.array([k[1] for k in knots], np.float32)
    e = 0.35
    dh = (np.interp(r + e, rr, hh) - np.interp(r - e, rr, hh)) / (2 * e)
    n = np.stack([-dh * ux, -dh * uy, np.ones_like(r)], -1)
    return norm(n.astype(np.float32))


def twill(x, y, tow=9.0):
    """2x2 twill: returns (fibre direction angle, crown 0..1, tow gap mask)."""
    i, j = np.floor(x / tow), np.floor(y / tow)
    warp = np.mod(i + j, 4) < 2
    fx, fy = x / tow - i - 0.5, y / tow - j - 0.5
    crown = np.where(warp, 1 - (2 * fx) ** 2, 1 - (2 * fy) ** 2)
    ang = np.where(warp, np.pi / 2, 0.0)
    gap = np.where(warp, np.abs(fx), np.abs(fy)) > 0.46
    return ang, np.clip(crown, 0, 1), gap


def save(path, rgb_lin, alpha=None):
    out = (encode(rgb_lin) * 255 + 0.5).astype(np.uint8)
    if alpha is not None:
        out = np.dstack([out, (np.clip(alpha, 0, 1) * 255 + 0.5).astype(np.uint8)])
    Image.fromarray(out).save(path)
