# logos.py <frame png> <out png>: the plinth at 1:1 and 2x with brands from tall to wide; prints each logo's size in px and whether anything clips
import sys, json, cv2, numpy as np
A = '%USERPROFILE%/Documents/fh6-worktrees/amg_one_f1/assets/logos/'; LUM = np.array([.0722, .7152, .2126])
lin = lambda v: np.where(v <= .04045, v / 12.92, ((v + .055) / 1.055) ** 2.4); E = lambda v: (np.where(v <= .0031308, v * 12.92, 1.055 * np.maximum(v, 1e-9) ** (1 / 2.4) - .055).clip(0, 1) * 255 + .5).astype(np.uint8)
f = cv2.imread(sys.argv[1], cv2.IMREAD_UNCHANGED).astype(np.float32) / 65535.; x = lin(f[..., :3]) * f[..., 3:] * .78; y = x @ LUM; kn, cap = .04, .232; x = x * (np.where(y > kn, kn + (cap - kn) * (1 - np.exp(-(y - kn) / (cap - kn))), y) / np.maximum(y, 1e-6))[..., None]
B = (-140, 203, 140, 232); k = 2; T = []; al = {}
import os
for n in sorted(os.listdir(A)):
    if n.endswith('_dial.png'):
        l = cv2.imread(A + n, cv2.IMREAD_UNCHANGED); a = l[..., 3] > 12; ys, xs = np.where(a)
        if len(ys): al[n[:-9]] = (xs.max() + 1 - xs.min()) / (ys.max() + 1 - ys.min())
for n in ['pontiac', 'bmw', 'mercedes_amg', 'toyota', 'audi', 'porsche', 'ferrari', 'bac']:
    l = cv2.imread(A + n + '_dial.png', cv2.IMREAD_UNCHANGED).astype(np.float32) / 255.; l = np.dstack([lin(l[..., :3]), l[..., 3]]); a = l[..., 3] > .05; ys, xs = np.where(a); l = l[ys.min():ys.max() + 1, xs.min():xs.max() + 1]; s = min((B[2] - B[0]) * k / l.shape[1], (B[3] - B[1]) * k / l.shape[0]); W, Hh = int(l.shape[1] * s), int(l.shape[0] * s); l[..., :3] *= l[..., 3:]; l = cv2.resize(l, (W, Hh), interpolation=cv2.INTER_AREA)
    c = x[int((186 + 320) * k):int((240 + 320) * k), int((-270 + 720) * k):int((270 + 720) * k)].copy(); px, py = int((270 + 0) * k - W / 2), int(((B[1] + B[3]) / 2 - 186) * k - Hh / 2); r = c[py:py + Hh, px:px + W]; bg = float((r @ LUM).mean()); r[:] = l[..., :3] * .19 + r * (1 - l[..., 3:]); ink = l[..., :3] @ LUM * .19; m = l[..., 3] > .9; L = float(np.percentile(ink[m], 90)) if m.any() else 0
    print('%-13s %5.1f x %4.1f px at 1:1   ink %.3f  contrast %.1f:1' % (n, W / k, Hh / k, L, (L + .05) / (bg + .05))); T.append(cv2.putText(E(c), n.replace('_', ' '), (8, 16), 0, .45, (190, 190, 190), 1, cv2.LINE_AA))
v = sorted(al.items(), key=lambda t: t[1]); print(len(al), 'brands; narrowest', [(n, round(r, 2)) for n, r in v[:4]], 'widest', [(n, round(r, 1)) for n, r in v[-4:]]); g = np.full((8, 1080, 3), 30, np.uint8); L_ = [np.vstack(sum([[t, g] for t in T[i::2]], [])) for i in (0, 1)]; cv2.imwrite(sys.argv[2], np.hstack([L_[0], np.full((L_[0].shape[0], 8, 3), 30, np.uint8), L_[1]]))
