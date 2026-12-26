"""Board against the kit's drawing, part by part (linear light): python r3_cmp.py <out> <view> <tail[+hot|+limit]>[,..]"""
import os, sys
import numpy as np
from PIL import Image
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import r3_board as bd, r3_road as rr
lin = lambda a: np.where(a <= .04045, a / 12.92, ((a + .055) / 1.055) ** 2.4)
out, view = sys.argv[1], sys.argv[2]; V = bd.VIEWS[view]; W, H = V["env"][2:]
for tail in sys.argv[3].split(","):
    road = bd.make_road(V, tail.partition("+")[0]); road.render(W, H, ss=1, lamps=False); g = road.last; n = len(road.s); at = lambda a: np.interp(g.t, np.arange(n), a)
    im = lin(np.asarray(Image.open(os.path.join(out, f"kit3_{view}_{tail}.png")).convert("RGB"), np.float32) / 255); A, B = im[:H], im[-H:]; ya, yb = A @ rr.Y709, B @ rr.Y709
    tw, gl, on, back = at(road.toward), at(road.glow), at(road.fade * road.near) > .8, road.s[-1] - at(road.s); q = np.abs(g.v); mm = q * at(road.hw); rd = (g.id == rr.ROAD) & on; wl = ((g.id == rr.WALL_L) | (g.id == rr.WALL_R)) & on
    parts = {"road towards, lane": rd & (tw > .8) & (mm < 1.8) & (gl < .05), "road towards, side": rd & (tw > .8) & (mm > 2.6) & (gl < .05), "road away, lane": rd & (tw < .2) & (mm < 1.8) & (gl < .05), "road away, side": rd & (tw < .2) & (mm > 2.6) & (gl < .05),
             "road braked, lane": rd & (gl > .6) & (mm < 1.8), "road braked, side": rd & (gl > .6) & (mm > 2.6), "stones": wl, "stones braked": wl & (gl > .6), "round the road": (g.id == 0) & (np.maximum(ya, yb) > .004)}
    print(f"{view} {tail}: mean difference {np.abs(A - B).mean():.4f}, light {ya.sum():.0f} / {yb.sum():.0f}")
    for k, m in parts.items():
        if m.sum() > 60:
            a, b = np.median(A[m], 0), np.median(B[m], 0); print(f"  {k:20s} {m.sum():6d} px  board {np.round(a, 3)}  kit {np.round(b, 3)}  Y {np.median(ya[m]):.3f} / {np.median(yb[m]):.3f}")
