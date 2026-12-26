"""The dash on its ground: a pane of black glass (docs/design/SCRIM_FIT.md 2c), 12 px past the outermost mark, corners 48 px, a 3 px chamfer.

python r3_ground.py <view> <env picture> <out 4K png with transparency>
"""
import math, sys
import numpy as np
from PIL import Image

MARKS = {"cockpit": (1200, 1515, 1440, 560, 8), "hood": (1040, 1540, 1760, 400, 8), "compact": (1320, 1565, 1200, 540, 8)}      # envelope and the inset of the outermost mark
PAST, ROUND, EDGE = 12, 48.0, 3.0


def pane(w, h):
    """Colour (linear) and cover of a pane w x h: off pixels, and an edge that catches the key from the upper left."""
    k = 4; X, Y = np.meshgrid((np.arange(w * k) + .5) / k, (np.arange(h * k) + .5) / k); qx, qy = np.abs(X - w / 2) - w / 2 + ROUND, np.abs(Y - h / 2) - h / 2 + ROUND
    out = np.hypot(np.maximum(qx, 0), np.maximum(qy, 0)); d = out + np.minimum(np.maximum(qx, qy), 0) - ROUND
    nx = np.where((qx > 0) & (qy > 0), qx / np.maximum(out, 1e-6), (qx > qy) * 1.0) * np.sign(X - w / 2); ny = np.where((qx > 0) & (qy > 0), qy / np.maximum(out, 1e-6), (qy >= qx) * 1.0) * np.sign(Y - h / 2)
    lit = np.clip(-(nx + ny) / math.sqrt(2), -1, 1); L = .006 + .184 * np.clip((lit + .35) / 1.35, 0, 1) ** 1.6 + .14 * np.clip((lit - .94) / .06, 0, 1) ** 2      # bright where it faces the key, a short glint on the corner
    run = .55 + .45 * np.exp(-((X / w) / .55) ** 2 - ((Y / h) / .9) ** 2); L = L * run                                                                              # the light falls off along the edge
    L = L * np.clip(d + EDGE + .5, 0, 1); a = np.clip(.5 - d, 0, 1)
    f = lambda q: q.reshape(h, k, w, k).mean((1, 3)); return f(L * a), f(a)


def lay(view, env, out):
    x, y, w, h, inset = MARKS[view]; enc = lambda c: np.where(c <= .0031308, c * 12.92, 1.055 * np.maximum(c, 1e-9) ** (1 / 2.4) - .055); lin = lambda c: np.where(c <= .04045, c / 12.92, ((c + .055) / 1.055) ** 2.4)
    im = np.zeros((2160, 3840, 4), np.float32); g = inset - PAST; x0, y0, pw, ph = x + g, y + g, w - 2 * g, h - 2 * g; L, a = pane(pw, ph)
    im[y0:y0 + ph, x0:x0 + pw, :3] = L[..., None] * np.float32([.97, .985, 1.06]); im[y0:y0 + ph, x0:x0 + pw, 3] = a
    e = lin(np.asarray(Image.open(env).convert("RGB"), np.float32) / 255); s = (slice(y, y + h), slice(x, x + w)); im[s][..., :3] += e; im[s][..., 3] = np.maximum(im[s][..., 3], e.max(-1) > .002)
    c = im[..., :3] / np.maximum(im[..., 3:], 1e-3); Image.fromarray((np.dstack([np.clip(enc(c), 0, 1), im[..., 3]]) * 255 + .5).astype(np.uint8)).save(out); print(out, "pane", (x0, y0, pw, ph))


if __name__ == "__main__":
    lay(*sys.argv[1:4])
