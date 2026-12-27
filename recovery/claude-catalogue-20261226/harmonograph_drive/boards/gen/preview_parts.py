"""CPU check of the meshes: painter's algorithm to a normal map, then the board's own studio. Not a render for anyone else."""
import sys, math, numpy as np, cv2; from PIL import Image
OUT = sys.argv[1]; LAY = sys.argv[2]; sys.argv = ['hd_r3.py', OUT, 'none']; sys.path.insert(0, 'D:/FH6/dashes/harmonograph_drive/boards/gen'); import hd_r3 as H, hd_parts as P
L = H.FULL if LAY == 'full' else H.COMPACT; import json; parts = json.load(open(f'{OUT}/mesh_{LAY}.json')); W_ = json.load(open(f'{OUT}/mesh_weight.json')); x0, y0, x1, y1 = L['frame']; S = 2; W, Hh = (x1 - x0) * S, (y1 - y0) * S
for w_, sd, y in (('l', -1, 113 / 2.992), ('r', 1, 113)) if LAY == 'full' else ():
    for q in W_: parts.append(dict(q, name=q['name'] + w_, at=(sd * L['bobs'] + q['at'][0], L['rail']['y'] + y + q['at'][1])))
COL = dict(brass=H.BRASS, brass_satin=H.BRASS * .8, steel=H.STEEL * .45, steel_dark=H.STEEL * .2, black=H.BRASS * 0, enamel=H.LACQ * .3, lacquer=H.LACQ * .3, opal=np.array((.25, .23, .2)), pipe=H.LACQ * .6, glass_edge=np.array((.12, .14, .15)), iron=H.IRON * 2)
polys = []; nv = nf = 0
for p in parts:
    m = p['mesh']; V = np.asarray(m['verts'], np.float64); a = math.radians(p['rot']); c, s = math.cos(a), math.sin(a); X = np.stack([V[:, 0] * c - V[:, 1] * s + p['at'][0], V[:, 0] * s + V[:, 1] * c + p['at'][1], V[:, 2] + p['z']], 1); nv += len(V); nf += len(m['faces'])
    for f, mt in zip(m['faces'], m['mats']):
        q = X[f]; n = np.zeros(3)
        for i in range(len(f)): u, v = q[i], q[(i + 1) % len(f)]; n += np.cross(u, v)
        ln = np.linalg.norm(n)
        if ln < 1e-9: continue
        n /= ln; n = -n if n[2] < 0 else n; polys.append((q[:, 2].mean(), q[:, :2], n, p['mats'][mt], p['name']))
polys.sort(key=lambda t: t[0]); N = np.zeros((Hh, W, 3), np.float32); C = np.zeros((Hh, W, 3), np.float32); Z = np.full((Hh, W), -99, np.float32)
for z, q, n, mt, nm in polys:
    if n[2] < 0.02: continue
    k = np.round((q - (x0, y0)) * S * 16).astype(np.int32); cv2.fillConvexPoly(N, k, tuple(float(v) for v in n), cv2.LINE_8, 4); cv2.fillConvexPoly(C, k, tuple(float(v) for v in COL[mt]), cv2.LINE_8, 4); cv2.fillConvexPoly(Z, k, float(z), cv2.LINE_8, 4)
N = cv2.GaussianBlur(N, (0, 0), .6); rgb = H.env(N[..., 0], N[..., 1], 5) * C * (Z > -90)[..., None]; Image.fromarray((H.enc(rgb) * 255 + .5).astype('uint8')).save(f'{OUT}/preview_{LAY}.png'); np.save(f'{OUT}/preview_{LAY}_z.npy', Z)
print(LAY, len(parts), 'parts', nv, 'verts', nf, 'faces; heights', round(float(Z[Z > -90].min()), 1), round(float(Z.max()), 1))
