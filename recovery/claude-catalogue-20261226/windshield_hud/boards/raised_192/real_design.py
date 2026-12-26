# the passed board (R4.3, cruise) with the smoked glass of 11:22 (55 to 84 %) at the raised place, over the covered cockpits my build drew
import sys, numpy as np
from PIL import Image
S = sys.argv[1]; src = open(S + "/car/incar.py", encoding="utf-8").read(); src = src[:src.index("def frame(")]; g = {}; exec(compile(src, "incar", "exec"), g)
_open = Image.open
def smoked(p, *a, **k):
    if "/fit3/png/" in str(p) and str(p).endswith("_hud.png"): p = str(p).replace("/fit3/png/", "/car/smoke/").replace("_hud.png", "_h.png")
    return _open(p, *a, **k)
Image.open = smoked; c, a = g["hud"]("A"); Image.open = _open
X, Y = 1920 - 720 - 960, 1595 - 320 - 1000
for car in ("gtr_r35", "alpine_a110", "porsche_992_gt3rs_game"):
    b = np.asarray(Image.open(f"{S}/pr192/after/plate-study/{car}/fill100lip_plate.png").convert("RGB"), np.float32) / 255; b = b.copy()
    b[Y:Y + 560, X:X + 1440] = c + b[Y:Y + 560, X:X + 1440] * (1 - a)
    Image.fromarray((np.clip(b, 0, 1) * 255 + .5).astype(np.uint8)).crop((160, 40, 1760, 1160)).save(f"{S}/pr192/real_{car}.png"); print(car, "saved")
