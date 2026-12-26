"""Calibrate on the sheet the gatekeeper measured (squares 2.7 px, the others 1.8 to 2.0), then the new metal."""
import sys; from edge import edge; import numpy as np; from PIL import Image
a = np.asarray(Image.open("D:/FH6/dashes/faraday_mandala/boards/r13/metal_before_after.png").convert("RGB")); H = 420
def cell(c, r):
    x, y = c * 840, 44 + r * 884; s = Image.fromarray(a[y:y + 840, x:x + 840]).resize((H, H), Image.BOX); return np.asarray(s) / 255.
yy, xx = np.mgrid[:H, :H] - (H - 1) / 2; rr = np.hypot(xx, yy); m = (rr > 104) & (rr < 192)
for nm, c, r in (("v25 cruise", 1, 0), ("earlier cruise", 2, 0), ("earlier full", 0, 1), ("earlier squares", 1, 1), ("earlier twelve", 2, 1)): print("%-16s edge p25/50/75 %s n %d" % ((nm,) + edge(cell(c, r), m)))
b = np.load("board13.npz") if len(sys.argv) < 2 else None
if b is not None:
    for k in ("cruise", "full", "build", "drift", "shift"): v = b[k][320 - 210:320 + 210, 700 - 210:700 + 210]; print("%-16s edge p25/50/75 %s n %d" % (("new " + k,) + edge(v, m)))
