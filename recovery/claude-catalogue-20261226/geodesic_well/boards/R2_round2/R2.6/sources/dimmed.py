# the dash with its own ground for Lead - Design's test (reviewers/dimmed): OLED black over the car's whole display, an end that fades out
import sys, numpy as np
from PIL import Image
src, out = sys.argv[1:3]; d = np.asarray(Image.open(src).convert('RGB'), dtype=np.float32); yy, xx = np.mgrid[0:2160, 0:3840].astype(np.float32)
# a rounded field round the sheet: full black inside, gone 95 px further out
cx, cy, hx, hy, r, fade = 1920, 1816, 700, 284, 150, 95
qx, qy = np.abs(xx - cx) - (hx - r), np.abs(yy - cy) - (hy - r); sd = np.hypot(np.maximum(qx, 0), np.maximum(qy, 0)) + np.minimum(np.maximum(qx, qy), 0) - r
t = np.clip(1 - sd / fade, 0, 1); g = t * t * (3 - 2 * t); a = np.maximum(g, d.max(2) / 255); rgb = np.where(a[..., None] > 0, d / np.maximum(a[..., None], 1e-3), 0)
Image.fromarray(np.dstack([np.clip(rgb, 0, 255), a * 255]).round().astype(np.uint8), 'RGBA').save(out, compress_level=1); print('ground', cx - hx, cy - hy, cx + hx, cy + hy, 'fades over', fade)
