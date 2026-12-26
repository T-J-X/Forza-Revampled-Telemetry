"""Stones, board against kit, by side, face or top, and distance: python r3_walls.py <out> <view> <tail>"""
import os, sys
import numpy as np
from PIL import Image
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import r3_board as bd, r3_road as rr
lin = lambda a: np.where(a <= .04045, a / 12.92, ((a + .055) / 1.055) ** 2.4)
out, view, tail = sys.argv[1:4]; V = bd.VIEWS[view]; W, H = V["env"][2:]
road = bd.make_road(V, tail.partition("+")[0]); road.render(W, H, ss=1, lamps=False); g = road.last; n = len(road.s); at = lambda a: np.interp(g.t, np.arange(n), a)
im = lin(np.asarray(Image.open(os.path.join(out, f"kit3_{view}_{tail}.png")).convert("RGB"), np.float32) / 255); A, B = im[:H], im[-H:]; ya, yb = A @ rr.Y709, B @ rr.Y709
on, back = at(road.fade * road.near) > .8, road.s[-1] - at(road.s)
for lid, nm in ((rr.WALL_L, "left"), (rr.WALL_R, "right")):
    for lo, hi in ((0, 60), (60, 120), (120, 240), (240, 480), (480, 1000), (1000, 2000)):
        m = (g.id == lid) & on & (back >= lo) & (back < hi)
        if m.sum() < 60: continue
        pa, pb = (np.percentile(x[m], (10, 50, 90)) for x in (ya, yb)); ca, cb = A[m].mean(0), B[m].mean(0)
        print(f"{nm:5s} {lo:4d}-{hi:4d} m {m.sum():6d} px  board p10/50/90 {pa[0]:.3f} {pa[1]:.3f} {pa[2]:.3f}  kit {pb[0]:.3f} {pb[1]:.3f} {pb[2]:.3f}  mean {np.round(ca,3)} / {np.round(cb,3)}")
