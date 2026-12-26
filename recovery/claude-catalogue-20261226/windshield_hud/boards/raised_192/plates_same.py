# the plate must be the same with either build; the dash's own pixels must be the same, 240 px higher
import sys, numpy as np
from PIL import Image
S = sys.argv[1]
def im(side, car, name): return np.asarray(Image.open(f"{S}/{side}/plate-study/{car}/{name}.png").convert("RGB"), np.int16)
for car in ("gtr_r35", "alpine_a110", "subaru_legacy", "nissan_skyline_2000_turbo_rs_1983", "porsche_992_gt3rs_game"):
    p0, p1 = im("before", car, "fill100lip_plate"), im("after", car, "fill100lip_plate")
    b, a = im("before", car, "fill100lip_WindshieldHud"), im("after", car, "fill100lip_WindshieldHud")
    db, da = np.abs(b - p0).max(2) > 24, np.abs(a - p1).max(2) > 24
    rows = lambda m: (np.nonzero(m.sum(1) > 3)[0][[0, -1]] + 1000).tolist()
    print(f"{car:36s} plate alone: {np.abs(p0 - p1).max()} of 255 | dash rows before {rows(db)}, after {rows(da)} (screen px) | below the raised dash (y 1880 on) after = plate alone: {np.abs(a[880:] - p1[880:]).max()} of 255")
