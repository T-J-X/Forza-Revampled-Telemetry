# chisel.py <glyph json> <out dir> <glyphs...>: each gear as a chiselled solid (px units, cap 196, x centred, baseline y 0, y up)
# exact distance to the outline -> polished chamfer, narrow land, a step down to the opal face. Mitres come out by themselves.
import sys, json, math, os
import numpy as np, cv2
GL = json.load(open(sys.argv[1], encoding='utf-8'))['glyphs']; out = sys.argv[2]; os.makedirs(out, exist_ok=True)
CAP, STEP, BV, LAND, DEEP = 196.0, 0.30, 3.9, 0.8, 0.5
def dist(P, segs):
    "distance and nearest point of each P to the outline"
    best = np.full(len(P), 1e9, np.float32); near = np.zeros((len(P), 2), np.float32)
    A, B = segs[:, 0], segs[:, 1]; D = B - A; L2 = np.maximum((D * D).sum(1), 1e-9)
    for s in range(0, len(P), 60000):
        p = P[s:s + 60000]; bd = np.full(len(p), 1e9, np.float32); bn = np.zeros((len(p), 2), np.float32)
        for a, d, l in zip(A, D, L2):
            t = np.clip(((p - a) @ d) / l, 0, 1)[:, None]; q = a + t * d; e = ((p - q) ** 2).sum(1); m = e < bd; bd[m] = e[m]; bn[m] = q[m]
        best[s:s + 60000] = np.sqrt(bd); near[s:s + 60000] = bn
    return best, near
def prof(d):
    "height over the outline's rim, px: a 40 degree chamfer with eased ends, a land, a step down to the face"
    H = BV * math.tan(math.radians(40)); u = np.clip(d / BV, 0, 1); e = .09; v = np.maximum(u - (1 - e), 0); h = np.where(u <= 1 - e, u, 1 - e + v - v * v / (2 * e)) / (1 - e / 2) * H      # straight to the rim, eased at the land only
    k = np.clip((d - BV - LAND) / .8, 0, 1); return h - DEEP * k * k * (3 - 2 * k)
for g in sys.argv[3:]:
    loops = [np.array(l, np.float32) * CAP for l in GL[g]['loops']]; segs = np.concatenate([np.stack([l, np.roll(l, -1, 0)], 1) for l in loops]).astype(np.float32)
    lo, hi = np.concatenate(loops).min(0) - 2, np.concatenate(loops).max(0) + 2; nx, ny = int((hi[0] - lo[0]) / STEP) + 2, int((hi[1] - lo[1]) / STEP) + 2
    X, Y = np.meshgrid(lo[0] + np.arange(nx) * STEP, lo[1] + np.arange(ny) * STEP); P = np.stack([X.ravel(), Y.ravel()], 1).astype(np.float32)
    K = 16; mask = np.zeros((ny, nx), np.uint8); cv2.fillPoly(mask, [np.round((l - lo) / STEP * K).astype(np.int32) for l in loops], 1, cv2.LINE_8, int(math.log2(K))); ins = mask.ravel() > 0
    # grid points beside the outline only matter if they touch an inside cell
    M = mask.astype(bool); use = cv2.dilate(mask, np.ones((3, 3), np.uint8)).ravel() > 0; d = np.zeros(len(P), np.float32); near = P.copy(); idx = np.where(use)[0]
    dd, nn = dist(P[idx], segs); d[idx] = dd; near[idx] = nn; Q = P.copy(); o = use & ~ins; Q[o] = near[o]; d[o] = 0.0
    c = np.arange((ny - 1) * nx).reshape(ny - 1, nx)[:, :-1].ravel(); quads = np.stack([c, c + 1, c + nx + 1, c + nx], 1); keep = ins[quads].sum(1) >= 1; keep &= use[quads].all(1); quads = quads[keep]
    used = np.unique(quads); rem = np.full(len(P), -1); rem[used] = np.arange(len(used)); V = np.column_stack([Q[used], prof(d[used])]).astype(np.float32); F = rem[quads].astype(np.int32)
    dc = d[quads].mean(1); mat = np.where(dc > BV + LAND + .4, 1, 0).astype(np.int32)      # 0 polished metal, 1 opal face
    np.savez_compressed(f'{out}/g_{g}.npz', V=V, F=F, M=mat, loops=np.array(len(loops)), **{f'l{i}': l for i, l in enumerate(loops)}); print(g, len(V), len(F), 'width %.1f' % (hi[0] - lo[0] - 4))
