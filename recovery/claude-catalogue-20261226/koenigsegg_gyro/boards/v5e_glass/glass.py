"""Board v5e: lays the glass over a drawn board, in linear light and with the kit's own soft edge (exp(-d2 / 2s2) of the distance to a shape).
Usage: python glass.py IN.png OUT.png [tilt in degrees, clockwise] [light's swing -1..1]
The same numbers stand in crates/fh6-clusters/src/clusters/koenigsegg_gyro/glass.rs."""
import sys
import cv2
import numpy as np
WINDOW, LEAN, END, SOFT, LIGHT, SLIDE = (128.0, 246.0), -0.6, 80.0, 14.0, 0.024, -14.0       # x on the glass's upper edge; x per y; y; sigma; light; px
FADE = [(0, 0.0), (8, 0.5), (20, 0.88), (36, 1.0), (82, 0.72), (142, 0.34), (202, 0.1), (262, 0.0)]   # px under the glass's upper edge
SHADE = [(0.65, 18.0), (0.60, 16.0)]                                                              # the frame's shadow: upper edge, left edge
RUN = [(0.0, 1.0), (0.25, 0.56), (0.5, 0.25), (0.75, 0.06), (1.0, 0.0)]
TINT = (0.97, 0.98, 1.0)                                                                           # blue, green, red
X, Y, W, H, EDGE = 1920, 1790, 320.0, 192.0, 36.0
lin = lambda v: np.where(v <= .04045, v / 12.92, ((v + .055) / 1.055) ** 2.4)
enc = lambda v: np.where(v <= .0031308, v * 12.92, 1.055 * np.clip(v, 0, 1) ** (1 / 2.4) - .055)

def window(lean, swing):
    s, c = np.sin(lean), np.cos(lean)
    def at(x, y):
        q, d = (x * c - H * s, -H * c - x * s), (LEAN * c + s, c - LEAN * s)
        return q[0] + (y - q[1]) * d[0] / d[1], y
    a, b = (x + swing * SLIDE for x in WINDOW)
    far = at(b, -H - SOFT)                                       # its outer corner keeps off the glass's edge, or its light would lie on the metal
    return [at(a, -H - SOFT), (min(far[0], W - EDGE), far[1]), at(b, END), at(a, END)]

def distance(points, x, y):
    best, inside = np.full(x.shape, 1e9), np.ones(x.shape, bool)
    for (ax, ay), (bx, by) in zip(points, points[1:] + points[:1]):
        ex, ey = bx - ax, by - ay
        t = np.clip(((x - ax) * ex + (y - ay) * ey) / (ex * ex + ey * ey), 0, 1)
        best = np.minimum(best, np.hypot(x - ax - t * ex, y - ay - t * ey))
        inside &= ex * (y - ay) - ey * (x - ax) >= 0
    return np.where(inside, -best, best)

def light(x, y, lean, swing):
    d = np.maximum(distance(window(lean, swing), x, y), 0) / SOFT
    return LIGHT * np.exp(-.5 * d * d) * np.interp(y + H, *zip(*FADE))

def shade(x, y):
    ramp = lambda at, k, wide: 1 - k * np.interp(at / wide, *zip(*RUN))
    return ramp(y + H, *SHADE[0]) * ramp(x + W, *SHADE[1])

if __name__ == "__main__":
    img = cv2.imread(sys.argv[1], cv2.IMREAD_UNCHANGED)[..., :3]
    lean, swing = np.radians(float(sys.argv[3]) if len(sys.argv) > 3 else 0), float(sys.argv[4]) if len(sys.argv) > 4 else 0
    r = 400
    x, y = np.meshgrid(np.arange(-r, r) + .5, np.arange(-r, r) + .5)
    x, y = x * np.cos(lean) + y * np.sin(lean), y * np.cos(lean) - x * np.sin(lean)
    part = img[Y - r:Y + r, X - r:X + r]                          # cut at the frame's lower edge
    x, y = x[:part.shape[0]], y[:part.shape[0]]
    cover = np.clip(W - np.abs(x) + .5, 0, 1) * np.clip(H - np.abs(y) + .5, 0, 1)
    now = lin(part / 255.0)
    out = now * shade(x, y)[..., None] + light(x, y, lean, swing)[..., None] * np.array(TINT)
    img[Y - r:Y + r, X - r:X + r] = np.round(enc(now + (out - now) * cover[..., None]) * 255)
    cv2.imwrite(sys.argv[2], img)
