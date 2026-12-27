# Smooth, dense outlines of the gear glyphs (cap = 1, baseline 0, y up, x centred): a 6000 px glyph, its contour cut at the corners, each arc smoothed on its own
import sys, json, numpy as np, cv2
from PIL import Image, ImageDraw, ImageFont
F = '%USERPROFILE%/Documents/fh6-worktrees/amg_one_f1/assets/fonts/saira/Saira[wdth,wght].ttf'; WG, WD, out = float(sys.argv[1]), float(sys.argv[2]), sys.argv[3]
f = ImageFont.truetype(F, 6000); f.set_variation_by_axes([WG, WD]); cap = -f.getbbox('H', anchor='ls')[1]
def sub(a, c):
    "contour points moved to the half-grey line along the gradient"
    g = cv2.GaussianBlur(a.astype(np.float32), (0, 0), 1.5); gx, gy = cv2.Sobel(g, cv2.CV_32F, 1, 0, ksize=3) / 8, cv2.Sobel(g, cv2.CV_32F, 0, 1, ksize=3) / 8; x, y = c[:, 0], c[:, 1]; dx, dy, v = gx[y, x], gy[y, x], g[y, x]; n2 = np.maximum(dx * dx + dy * dy, 1.0); s = np.clip((127.5 - v) / n2, -.2, .2); return np.column_stack([x + s * dx, y + s * dy]).astype(np.float64)
def outline(t):
    x0, y0, x1, y1 = f.getbbox(t, anchor='ls'); pad = 60; im = Image.new('L', (x1 - x0 + 2 * pad, y1 - y0 + 2 * pad), 0); ImageDraw.Draw(im).text((pad - x0, pad - y0), t, font=f, fill=255, anchor='ls'); a = np.asarray(im)
    cs, _ = cv2.findContours((a > 127).astype(np.uint8), cv2.RETR_CCOMP, cv2.CHAIN_APPROX_NONE); L = []
    for c in cs:
        if len(c) < 200: continue
        p = sub(a, c[:, 0, :]); n = len(p); k = 45; d1, d2 = np.roll(p, -k, 0) - p, p - np.roll(p, k, 0); ang = np.abs(np.arctan2(d1[:, 0] * d2[:, 1] - d1[:, 1] * d2[:, 0], (d1 * d2).sum(1)))
        pk = [i for i in range(n) if ang[i] > .42 and ang[i] >= ang[np.arange(i - k, i + k + 1) % n].max() - 1e-9]; cor = []
        for i in pk:
            if not cor or i - cor[-1] > k // 2: cor.append(i)
        if len(cor) > 1 and cor[0] + n - cor[-1] < k // 2: cor.pop()
        w = np.exp(-.5 * (np.arange(-60, 61) / 20.0) ** 2); w /= w.sum()
        if not cor: q = np.column_stack([np.convolve(np.concatenate([p[-60:, j], p[:, j], p[:60, j]]), w, 'valid') for j in (0, 1)]); arcs = [np.vstack([q, q[:1]])]
        else:
            arcs = []; C = []
            for a_, b_ in zip(cor, cor[1:] + [cor[0] + n]):      # the true corner: where the straight ends of the two arcs meet
                C.append((a_, b_))
            segs = [p[np.arange(a_ + 7, b_ - 6) % n] for a_, b_ in C]; ends = []
            for i in range(len(segs)):
                u, v = segs[i - 1], segs[i]; pu, pv = u[-1], v[0]; du, dv = u[-1] - u[-min(40, len(u))], v[min(39, len(v) - 1)] - v[0]; den = du[0] * dv[1] - du[1] * dv[0]
                ends.append(pu + du * (((pv - pu)[0] * dv[1] - (pv - pu)[1] * dv[0]) / den) if abs(den) > 1e-6 else (pu + pv) / 2)
            for i, s in enumerate(segs):
                e0, e1 = ends[i], ends[(i + 1) % len(segs)]; s = np.vstack([e0 + (s[0] - e0) * np.linspace(0, 1, 8)[:-1, None], s, s[-1] + (e1 - s[-1]) * np.linspace(0, 1, 8)[1:, None]]); m = min(60, len(s) - 1); pr = 2 * s[0] - s[m:0:-1]; po = 2 * s[-1] - s[-2:-m - 2:-1]; ww = np.exp(-.5 * (np.arange(-m, m + 1) / min(20.0, m / 3)) ** 2); ww /= ww.sum(); e = np.vstack([pr, s, po]); q = np.column_stack([np.convolve(e[:, j], ww, 'valid') for j in (0, 1)]); q[0], q[-1] = e0, e1; arcs.append(q)
        pts = []
        for q in arcs: r = cv2.approxPolyDP(q.astype(np.float32).reshape(-1, 1, 2), .06, False)[:, 0, :]; pts += r[:-1].tolist()
        P = np.array(pts); L.append([[round(float(x - pad + x0 - (x0 + x1) / 2) / cap, 6), round(-float(y - pad + y0) / cap, 6)] for x, y in P]); print(t, 'corners', len(cor), 'points', len(P))
    return {'loops': L, 'w': (x1 - x0) / cap}
json.dump({'wght': WG, 'wdth': WD, 'glyphs': {t: outline(t) for t in sys.argv[4:]}}, open(out, 'w'))
