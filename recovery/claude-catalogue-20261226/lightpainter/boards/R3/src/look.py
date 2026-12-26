"""First look: composition of the pass in the cockpit envelope (plan, wire, then lit)."""
import sys, math, time
import numpy as np
from PIL import Image, ImageDraw
sys.path.insert(0, __file__.rsplit("/", 1)[0].rsplit("\\", 1)[0])
import r3_scene as sc

F = 1440 * 15.0 / 23.5  # the benchmark's own 15 mm lens on its 23.5 mm sensor: 919.15 px
SEGS = [(62, 0), (12, -10), (40, -158), (95, 6), (38, 156), (120, -8), (42, -152), (135, 10), (44, 150),
        (150, -12), (46, -146), (120, 0), (70, 62), (150, -20), (60, 70), (130, 0), (60, -100), (170, 14),
        (70, 96), (180, -10), (60, -110), (200, 20), (70, 80), (200, 0)]

def scene(head=(40, 74), phi=172, slope=0.20, h0=27.0, pitch=20.0, cx=560, cy=280):
    X, Y, Z = sc.path_from(head, phi, SEGS, slope, h0)
    x, y, z, s = sc.resample(X, Y, Z)
    cam = sc.Cam(F, pitch, cx, cy)
    return x, y, z, s, cam

if __name__ == "__main__":
    x, y, z, s, cam = scene()
    im = Image.new("RGB", (1440, 560), (0, 0, 0)); d = ImageDraw.Draw(im)
    tx = np.gradient(x); tz = np.gradient(z); L = np.hypot(tx, tz) + 1e-9
    nx, nz = -tz / L, tx / L
    dr = sc.drive(x, z, s)
    w = np.clip(0.28 * dr["v"], 4, 13) / 2
    lx, ly, _ = cam.proj(x + nx * w, y, z + nz * w); rx, ry, dep = cam.proj(x - nx * w, y, z - nz * w)
    for i in range(1, len(x)):
        c = (200, 150, 80) if dr["brake"][i] < .1 else (255, 60, 40)
        d.polygon([(lx[i-1], ly[i-1]), (rx[i-1], ry[i-1]), (rx[i], ry[i]), (lx[i], ly[i])], outline=c)
    d.rectangle([1130, 40, 1396, 540], outline=(60, 60, 60)); d.rectangle([70, 30, 1080, 62], outline=(60, 60, 60))
    im.save(sys.argv[1])
    pl = Image.new("RGB", (700, 700)); d = ImageDraw.Draw(pl)
    k = 640 / max(z.max(), 1); d.line([(350 + a * k, 690 - b * k) for a, b in zip(x, z)], fill=(255, 255, 255))
    pl.save(sys.argv[1].replace(".png", "_plan.png"))
    print("len", s[-1], "depth", dep.min().round(1), dep.max().round(1), "v", dr["v"].min().round(1), dr["v"].max().round(1),
          "w px near/far", (w * 2 * F / dep)[[-1, 0]].round(1), "head", ((lx[-1] + rx[-1]) / 2).round(), ((ly[-1] + ry[-1]) / 2).round())
