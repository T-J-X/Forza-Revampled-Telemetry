# before and after of WindshieldHud's four stills: what differs, and by how much
import sys, os, numpy as np
from PIL import Image
old, new = sys.argv[1:3]
for n in ("01_idle", "02_mid_cruise", "03_redline_strobe", "04_drift_braking"):
    a, b = (np.asarray(Image.open(os.path.join(d, f"WindshieldHud_{n}.png")).convert("RGB"), np.int16) for d in (old, new))
    if a.shape != b.shape: print(n, "size", a.shape, b.shape); continue
    d = np.abs(a - b).max(2); print(f"{n}: {(d > 0).mean() * 100:.2f} % of the pixels differ, at most {d.max()} of 255; more than 2 levels: {(d > 2).mean() * 100:.2f} %, more than 8: {(d > 8).mean() * 100:.2f} %")
