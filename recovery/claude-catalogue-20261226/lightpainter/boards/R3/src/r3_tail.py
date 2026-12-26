"""Tail lines against head lines in a slide: on the finished pictures, and the lines alone on black (rendered here): python r3_tail.py <out>"""
import os, sys
import numpy as np
from PIL import Image
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import r3_board as bd, r3_road as rr
lin = lambda a: np.where(a <= .04045, a / 12.92, ((a + .055) / 1.055) ** 2.4)
def alone(road, W, H):
    keep = rr.grade, rr.stop_light, rr.AMBER; rr.grade = lambda L, pk, tint=None, K=None: np.zeros_like(L); rr.stop_light = lambda r: np.zeros((*r.shape, 3), np.float32); rr.AMBER = rr.AMBER * 0
    try: return road.render(W, H, ss=2)[0]
    finally: rr.grade, rr.stop_light, rr.AMBER = keep
def table(view, im, road, W, H, what):
    n = len(road.s); back = road.s[-1] - road.s
    def line(sd, ax):
        P = road.edge(0, rr.LAMP_Y, off=sd * rr.LAMP_X + ax * road.split / 2); out = np.full((n, 3), np.nan)
        for i in range(n):
            x, y = P[i]; 
            if 3 <= x < W - 3 and 3 <= y < H - 3:
                c = im[int(y) - 2:int(y) + 3, int(x) - 2:int(x) + 3].reshape(-1, 3); out[i] = c[(c @ rr.Y709).argmax()]
        return out
    head = np.nanmax(np.stack([line(-1, 1), line(1, 1)]), 0); tail = np.nanmax(np.stack([line(-1, -1), line(1, -1)]), 0); mid = None
    for lo, hi in ((6, 30), (30, 60), (60, 100), (110, 150), (150, 190)):
        m = (back >= lo) & (back < hi) & np.isfinite(head[:, 0]) & np.isfinite(tail[:, 0])
        if m.any():
            h, t = np.median(head[m], 0), np.median(tail[m], 0); print(f"{what:9s} {view:8s} {lo:3d}-{hi:3d} m brake {road.brake[m].mean():.2f} split {road.split[m].mean():.1f}  head {np.round(h, 2)} Y {h @ rr.Y709:.2f}  tail {np.round(t, 2)} Y {t @ rr.Y709:.2f}  ratio {t @ rr.Y709 / (h @ rr.Y709):.2f}")
for view in ("cockpit", "hood", "compact"):
    V = bd.VIEWS[view]; W, H = V["env"][2:]; road = bd.make_road(V, "drift")
    table(view, lin(np.asarray(Image.open(os.path.join(sys.argv[1], f"R3_{view}_E_drift_env.png")).convert("RGB"), np.float32) / 255), road, W, H, "picture"); table(view, alone(road, W, H), road, W, H, "alone")
