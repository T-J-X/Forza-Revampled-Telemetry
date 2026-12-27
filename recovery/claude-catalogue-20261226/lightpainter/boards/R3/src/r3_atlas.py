"""Lightpainter board R3: can the kit draw the road as baked strips? Bakes a stand-in atlas and draws it the kit's way.

bake():  one 2048 x 2048 atlas, straight alpha, linear light here (sRGB 8 bit in the real file).
draw():  affine textured quads, painter's order oldest to newest, Normal blend, one image, a tint and an opacity per quad.
python r3_atlas.py <repo> <out> <view> <tail|time s>   writes board road against kit-style road.
"""
import math, os, sys, time
import numpy as np
import cv2
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import r3_scene as sc, r3_road as rr

A = 2048
U0, UPX = 12, 25.0                      # gutter, px per metre along; 40 m = 1000 px, a column is 1024
PERIOD = 40.0
VPX = 12.5                              # px per metre across
HALF = 6.6                              # metres from the centre line a road row holds
ROW = int(2 * HALF * VPX) + 8           # 165 + gutters
KAPS = np.array([-1 / 12, -1 / 20, -1 / 40, -1 / 90, 0, 1 / 90, 1 / 40, 1 / 20, 1 / 12])
EV0, PK0 = 0.35, rr.FRESH               # exposure and peak the rows are baked at
SS = 4
WALL_PX, SPILL_PX, LAMP_PX = 26, 64, 64
LAMP_R = 2.6                            # half width of a lamp row in units of its wide glow


def periodic(f, u, v, blend=4.0):
    """A function of metres made to repeat every 40 m: its last metres fade into what came before its start."""
    k = np.clip((u - (PERIOD - blend)) / blend, 0, 1); k = k * k * (3 - 2 * k)
    return f(u, v) * (1 - k) + f(u - PERIOD, v) * k


class Atlas:
    def __init__(self):
        self.im = np.zeros((A, A, 4), np.float32); self.rows = {}; self.col = [0, 0]

    def put(self, name, tex, v_centre, vpx):
        """tex: h x 1000 x 4 straight alpha linear; adds the U gutters and 4 px of edge gutter."""
        h = tex.shape[0]; t = np.concatenate([tex[:, -U0:], tex, tex[:, :U0]], 1); t = np.concatenate([t[:4][::-1], t, t[-4:][::-1]], 0)
        c = 0 if self.col[0] + h + 8 <= A else 1; y = self.col[c]
        assert y + h + 8 <= A, name
        self.im[y:y + h + 8, c * 1024:c * 1024 + 1024] = t; self.col[c] += h + 8
        self.rows[name] = (c * 1024 + U0, y + 4, h, v_centre, vpx)

    def finish(self):
        # sRGB 8 bit round trip, premultiply, mips in linear light
        s = np.clip(self.im, 0, 1); rgb = np.where(s[..., :3] <= .0031308, s[..., :3] * 12.92, 1.055 * np.maximum(s[..., :3], 1e-9) ** (1 / 2.4) - .055)
        q = np.round(np.concatenate([rgb, s[..., 3:]], -1) * 255) / 255; self.png = (q * 255).astype(np.uint8)
        c = np.where(q[..., :3] <= .04045, q[..., :3] / 12.92, ((q[..., :3] + .055) / 1.055) ** 2.4)
        m = np.concatenate([c * q[..., 3:], q[..., 3:]], -1).astype(np.float32); self.mips = [m]
        while self.mips[-1].shape[0] > 8:
            p = self.mips[-1]; self.mips.append((p[0::2, 0::2] + p[1::2, 0::2] + p[0::2, 1::2] + p[1::2, 1::2]) / 4)


def grid(h, vpx, v0):
    u = (np.arange(1000 * SS) + .5) / (UPX * SS); v = v0 + (np.arange(h * SS) + .5) / (vpx * SS)
    U, V = np.meshgrid(u, v); return U.astype(np.float32), V.astype(np.float32)


def down(x):
    h, w = x.shape[:2]; return x.reshape(h // SS, SS, w // SS, SS, -1).mean((1, 3))


def straight(rgb, a):
    return np.concatenate([down(rgb * a[..., None]) / np.maximum(down(a), 1e-4), down(a)], -1)


def bake():
    at = Atlas(); h = int(2 * HALF * VPX); U, M = grid(h, VPX, -HALF); ppm = UPX * SS * .6
    al = periodic(lambda u, v: rr.albedo(u, v, ppm), U, M) * .70; one = np.ones_like(U); g = 2.0 ** EV0
    def light(kap):
        head = .15 + sum(w * np.exp(-((M + kap * d * d / 2) / sg) ** 2) for d, sg, w in rr.BEAM)
        return head * g * al
    pk = np.full(U.shape, PK0, np.float32)
    for i, k in enumerate(KAPS):
        at.put(f"warm{i}", straight(rr.grade(light(k)[..., None] * rr.WARM, pk), one), HALF, VPX)
    for i in (0, 2, 4, 6, 8):
        Y = (light(KAPS[i])[..., None] * rr.WARM) @ rr.Y709; yd = pk * (1 - np.exp(-(Y * 1.7) ** 1.3))
        at.put(f"grey{i}", straight(np.repeat(yd[..., None], 3, -1), one), HALF, VPX)
    red = (1.9 * np.exp(-(M / 1.25) ** 2) + .50 * np.exp(-(M / 2.9) ** 2)) * al; cr = 1 - np.exp(-1.15 * red)
    at.put("stop", straight(np.broadcast_to(rr.RED * .92 / .72, (*cr.shape, 3)), .72 * cr), HALF, VPX)
    # walls: V runs from the foot (0) to the top edge (0.95 m)
    vp = WALL_PX / rr.STONE_H; U, V = grid(WALL_PX, vp, 0.0); hh = V / rr.STONE_H; ph = np.mod(U, rr.STONE_M)
    a = np.clip((np.minimum(ph, rr.STONE_M - ph) - rr.STONE_GAP / 2) * UPX * SS + .5, 0, 1)
    top = np.clip((hh - .80) * 6, 0, 1)
    for side, face in (("in", 1.0), ("out", 0.0)):
        tex = periodic(lambda u, v: .86 + sc.bandlimited(u, v + 9 * face, UPX * SS, [((1.4, .5), .26), (.5, .34), (.18, .44), (.09, .34)], 130), U, V)
        e = g * ((1.05 * (4.0 / 3.2) ** .7 * (.72 + .28 * hh)) * face + .034 * (1 - face) + .62 * top) * np.clip(tex, .12, 2.4)
        pk = np.full(U.shape, PK0, np.float32); L = e[..., None] * rr.GRANITE
        at.put(f"wall_{side}", straight(rr.grade(L, pk), a), 0, vp); yd = pk * (1 - np.exp(-((L @ rr.Y709) * 1.7) ** 1.3))
        at.put(f"wall_{side}_grey", straight(np.repeat(yd[..., None], 3, -1), a), 0, vp)
    vp = SPILL_PX / 5.0; U, V = grid(SPILL_PX, vp, 0.0)
    rock = periodic(lambda u, v: .80 + sc.bandlimited(u, v + 50, UPX * SS, [(6.5, .12), (1.7, .20), (.55, .34), (.22, .34)], 90), U, V)
    e = g * .105 * np.exp(-V / 1.25) * np.clip(rock, 0, 2) * np.clip((5 - V) / 1.5, 0, 1); a = np.clip(np.exp(-V / 1.6) * .9, 0, 1) * np.clip((5 - V) / 1.5, 0, 1)
    L = e[..., None] * rr.WARM * np.array([1.0, .92, .80], np.float32); at.put("spill", straight(rr.grade(L, np.full(U.shape, rr.PEAK, np.float32)) / np.maximum(a, 1e-3)[..., None], a), 0, vp)
    # lamp lines: colour and coverage across, at two widths of the core against its glow
    v = np.abs((np.arange(LAMP_PX * 8) + .5) / (LAMP_PX * 4) - 1) * LAMP_R
    for near, ratio in (("near", .227), ("far", .365)):
        pc, pw = np.exp(-(v / ratio) ** 2), np.exp(-v ** 2); pe, pwe = np.exp(-(v / (ratio * .72)) ** 2), np.exp(-(v / .7) ** 2)
        for nm, E in (("white", (13 * pc + .55 * pw)[:, None] * rr.WARM), ("ember", (5 * pe + .16 * pwe)[:, None] * rr.EMBER), ("stop", (16 * pc + .85 * pw)[:, None] * rr.STOP),
                      ("violet", (13 * pc + .55 * pw)[:, None] * VIOLET * 1.1)):
            c = sc.film(E * (g if nm != "stop" else 1.0)); a = .85 * c.max(-1); col = c * rr.LAMP_NEW
            t = np.concatenate([col, a[:, None]], -1).reshape(LAMP_PX, 8, 4).mean(1); t[:, :3] /= np.maximum(t[:, 3:], 1e-3)
            t[:, 3] = np.maximum(t[:, 3], t[:, :3].max(-1) * t[:, 3])
            k = np.maximum(1.0, t[:, :3].max(-1)); t[:, :3] /= k[:, None]; t[:, 3] = np.clip(t[:, 3] * k, 0, 1)
            at.put(f"{nm}_{near}", np.repeat(t[:, None], 1000, 1), LAMP_PX / 2, 1.0)
    at.finish(); return at


VIOLET = np.array([0.31, 0.266, 0.973], np.float32) / .973       # shift token #978DFC in linear light, blue at 1


class Film:
    """The kit's painter for one batch: quads with an affine texture map, Normal blend, linear light."""

    def __init__(self, w, h, at):
        self.L = np.zeros((h, w, 3), np.float32); self.a = np.zeros((h, w), np.float32); self.at = at; self.n = 0; self.paints = 0; self.last = None; self.w, self.h = w, h; self.skipped = 0

    def quad(self, P, src, tint, op=1.0, grow=.6):
        """P: four corners a-near-edge, a-far-edge, b-far-edge, b-near-edge; src (u0, v0, u1, v1) atlas px: a at u0, near edge at v0."""
        if op < .004:
            self.skipped += 1; return
        P = np.asarray(P, np.float64); al = ((P[3] + P[2]) - (P[0] + P[1])) / 2; ac = ((P[1] + P[2]) - (P[0] + P[3])) / 2; c = P.mean(0)
        det = al[0] * ac[1] - al[1] * ac[0]
        if abs(det) < 1e-3:
            return
        L = np.hypot(*al) + 1e-9; Q = P.copy(); e = al / L * grow; Q[0] -= e; Q[1] -= e; Q[2] += e * .5; Q[3] += e * .5
        x0, y0 = np.floor(Q.min(0) - 1).astype(int); x1, y1 = np.ceil(Q.max(0) + 1).astype(int); x0, y0 = max(x0, 0), max(y0, 0); x1, y1 = min(x1, self.w), min(y1, self.h)
        if x1 <= x0 or y1 <= y0:
            self.skipped += 1; return
        gx, gy = np.meshgrid(np.arange(x0, x1) + .5, np.arange(y0, y1) + .5); d = np.full(gx.shape, -1e9); s = np.sign(det)
        order = Q if s < 0 else Q[::-1]
        for i in range(4):
            a, b = order[i], order[(i + 1) % 4]; t = b - a; ln = np.hypot(*t)
            if ln < 1e-6:
                continue
            d = np.maximum(d, ((gx - a[0]) * t[1] - (gy - a[1]) * t[0]) / ln)
        cov = np.clip(.5 - d, 0, 1) * op
        if cov.max() <= 0:
            return
        r = np.stack([gx - c[0], gy - c[1]], -1); fu = (r[..., 0] * ac[1] - r[..., 1] * ac[0]) / det; fv = (al[0] * r[..., 1] - al[1] * r[..., 0]) / det
        u0, v0, u1, v1 = src; tu = (u0 + u1) / 2 + fu * (u1 - u0); tv = (v0 + v1) / 2 + fv * (v1 - v0)
        scale = math.sqrt(abs(det) / max(abs((u1 - u0) * (v1 - v0)), 1e-6)); lod = min(max(math.log2(1 / max(scale, 1e-6)), 0), 7)
        l0 = int(lod); f = lod - l0; px = 0
        for l, w in ((l0, 1 - f), (l0 + 1, f)):
            if w > 0:
                k = 2.0 ** l; px = px + w * cv2.remap(self.at.mips[l], (tu / k - .5).astype(np.float32), (tv / k - .5).astype(np.float32), cv2.INTER_LINEAR, borderMode=cv2.BORDER_REPLICATE)
        S = (slice(y0, y1), slice(x0, x1)); a = px[..., 3] * cov
        self.L[S] = self.L[S] * (1 - a[..., None]) + px[..., :3] * np.asarray(tint, np.float32) * cov[..., None]; self.a[S] = self.a[S] * (1 - a) + a
        self.n += 1; t = tuple(np.round(tint, 6))
        if t != self.last:
            self.paints += 1; self.last = t


def expo(ev, pk, lo=.55):
    """Tint that turns a row baked at EV0 / PK0 into exposure ev, peak pk: one shoulder, and the photo's hue at that light."""
    F = lambda e: 1 - np.exp(-(1.7 * lo * 2.0 ** e) ** 1.3)
    r = F(ev) * pk / (F(EV0) * PK0); a, b = rr.chroma(np.array([F(ev) * pk])), rr.chroma(np.array([F(EV0) * PK0]))
    t = (a / b)[0] * r; return np.minimum(t, 1.15), r


def draw(road, at, w, h, tint=None, tint_m=90.0, min_px=7.0):
    f = Film(w, h, at); n = len(road.s); s = road.s; cam = road.cam; S0 = s[-1]
    edge = {k: road.edge(*k) if len(k) == 1 else road.edge(k[0], k[1], k[2]) for k in ((-1,), (1,), (-1, rr.STONE_H, -.05), (1, rr.STONE_H, .05), (-1, -2.4, -5.0), (1, -2.4, 5.0))}
    mid = road.edge(0); ex, _, ez = cam.eye
    def inner(side):
        px = ex - (road.x + road.nx * road.hw * side); pz = ez - (road.z + road.nz * road.hw * side); return (-(road.nx * px + road.nz * pz) * side) > 0
    inL, inR = inner(-1), inner(1)
    # nodes every 2 m from the car back; far ones merge on multiples that divide the 40 m period
    phase = lambda i: (s[i] - s[0]) % PERIOD
    idx = [0]; i = 0; vis = road.hide if road.hide is not None else np.zeros(n, bool)
    while i < n - 1:
        best = 2
        for m in (20, 10, 8, 4, 2):
            j = i + m
            if j > n - 1 or (int(round(s[i] - s[0])) % m):
                continue
            c = mid[i:j + 1]; chord = np.hypot(*(c[-1] - c[0])); e = (c[-1] - c[0]) / max(chord, 1e-6); dev = np.abs((c[:, 0] - c[0, 0]) * e[1] - (c[:, 1] - c[0, 1]) * e[0]).max(); ln = np.hypot(*np.diff(c, axis=0).T).sum()
            if m == 2 or (ln < min_px * 2 and dev < .5):
                best = m; break
        j = min(i + best, n - 1); idx.append(j); i = j
    seg = [(a, b) for a, b in zip(idx[:-1], idx[1:]) if not (vis[a] and vis[b])]
    mean = lambda arr, a, b: float(arr[a:b + 1].mean())
    kt = np.clip((s - (S0 - tint_m)) / tint_m, 0, 1) ** .7 if tint is not None else np.zeros(n)
    def src(row, a, b, v0, v1):
        x, y, hh, vc, vp = at.rows[row]; u = phase(a); du = s[b] - s[a]
        return (x + u * UPX, y + vc * vp + v0 * vp, x + (u + du) * UPX, y + vc * vp + v1 * vp)
    fd = road.fade * road.near; fs = road.fade * road.near ** 2
    for a, b in seg:                                                     # light on the hillside, under everything
        op = mean(fs, a, b); t, _ = expo(mean(road.ev, a, b), rr.PEAK * PK0 / rr.PEAK, .12)
        for k in (-1, 1):
            e0, e1 = edge[(k,)], edge[(k, -2.4, 5.0 * k)]; f.quad((e0[a], e1[a], e1[b], e0[b]), src("spill", a, b, 0, 5.0), t * (.45 + .55 * mean(road.toward, a, b)), op)
    def road_quad(a, b):
        op = mean(fd, a, b); hw = mean(road.hw, a, b); vm = min(hw, HALF); gl = mean(road.glow, a, b); tw = mean(road.toward, a, b); ev = mean(road.ev, a, b); pk = mean(road.peak, a, b)
        t, r = expo(ev + math.log2((.62 + .38 * tw) * (1 - .55 * gl)), pk); P = (edge[(-1,)][a], edge[(1,)][a], edge[(1,)][b], edge[(-1,)][b])
        kap = mean(road.kap, a, b); q = np.interp(kap, KAPS, np.arange(9)); i0 = min(int(q), 7); fr = q - i0; k = mean(kt, a, b)
        if fr > .97:
            i0, fr = i0 + 1, 0
        f.quad(P, src(f"warm{i0}", a, b, -vm, vm), t, op)
        if fr > .03:
            f.quad(P, src(f"warm{i0 + 1}", a, b, -vm, vm), t, op * fr)
        if k > .01:
            gq = 2 * int(round(q / 2)); f.quad(P, src(f"grey{gq}", a, b, -vm, vm), tint / (tint @ rr.Y709) * r, op * k)
        if gl > .02:
            f.quad(P, src("stop", a, b, -vm, vm), (1, 1, 1), op * gl)
    def wall(a, b, near):
        for lid, inn, sg in ((-1, inL, -1), (1, inR, 1)):
            if bool(inn[(a + b) // 2]) == near:
                continue
            row = "wall_in" if inn[(a + b) // 2] else "wall_out"; gl = mean(road.glow, a, b); tw = mean(road.toward, a, b); hw = mean(road.hw, a, b)
            out = min(max(-mean(road.kap, a, b) * sg * 26.0, 0), 1.6); gain = (.45 + .55 * tw) * (3.2 / max(hw, 2.2)) ** .7 * (1 + 1.5 * out) * (1 - .5 * gl) if row == "wall_in" else (.4 + .6 * tw)
            t, r = expo(mean(road.ev, a, b) + math.log2(max(gain, .05)), mean(road.peak, a, b), .6); k = mean(kt, a, b)
            t = t * (1 - .75 * gl) + np.array([.9, .10, .16]) * gl * .75 * r; e0, e1 = edge[(lid,)], edge[(lid, rr.STONE_H, .05 * lid)]
            f.quad((e0[a], e1[a], e1[b], e0[b]), src(row, a, b, 0, rr.STONE_H), t, mean(fd, a, b))
            if k > .01:
                f.quad((e0[a], e1[a], e1[b], e0[b]), src(row + "_grey", a, b, 0, rr.STONE_H), tint / (tint @ rr.Y709) * r, mean(fd, a, b) * k)
    lampP = []
    for sd in (-1, 1):
        P = road.edge(0, rr.LAMP_Y, off=sd * rr.LAMP_X); d = np.gradient(P, axis=0); d /= np.hypot(d[:, 0], d[:, 1])[:, None] + 1e-9; nrm = np.stack([-d[:, 1], d[:, 0]], 1)
        R = (LAMP_R * np.maximum(.55 * road.ppm, 1.7))[:, None]; lampP.append((P - nrm * R, P + nrm * R))
    def lamps(a, b):
        op = mean(road.fade, a, b); tw = mean(road.toward, a, b); br = mean(road.brake, a, b); ev = mean(road.ev, a, b); lv = mean(road.lpk, a, b) / rr.LAMP_NEW; k = mean(kt, a, b)
        rg = "near" if mean(road.ppm, a, b) > 4.5 else "far"; dim = 2.0 ** (min(ev - EV0, 0) * .35) * lv
        for p, q in lampP:
            P = (p[a], q[a], q[b], p[b])
            for nm, o in (("ember", (1 - tw) * (1 - br)), ("white", tw * (1 - k)), ("violet", tw * k), ("stop", br)):
                if o > .02:
                    f.quad(P, src(f"{nm}_{rg}", a, b, -LAMP_PX / 2, LAMP_PX / 2), np.full(3, dim if nm != "stop" else lv), op * min(o * 1.15, 1), grow=0)
    lag_w, lag_l = 9, 9
    for q in range(len(seg) + max(lag_w, lag_l)):
        if q < len(seg):
            wall(*seg[q], False); road_quad(*seg[q])
        if 0 <= q - lag_w < len(seg):
            wall(*seg[q - lag_w], True)
        if 0 <= q - lag_l < len(seg):
            lamps(*seg[q - lag_l])
    return f, len(seg)


if __name__ == "__main__":
    import r3_board as bd
    from PIL import Image
    out, view, tail = sys.argv[2], sys.argv[3], sys.argv[4]; t0 = time.time(); import hashlib, pickle
    key = hashlib.md5((open(__file__, encoding="utf-8").read().split("def bake")[1].split("class Film")[0] + open(rr.__file__, encoding="utf-8").read()).encode()).hexdigest()[:10]; pk = os.path.join(out, f"atlas_{key}.pkl")
    at = pickle.load(open(pk, "rb")) if os.path.exists(pk) else bake()
    if not os.path.exists(pk):
        pickle.dump(at, open(pk, "wb"))
    print("bake", round(time.time() - t0, 1), "s, columns", at.col)
    Image.fromarray(at.png).save(os.path.join(out, "atlas_standin.png")); print("atlas png", os.path.getsize(os.path.join(out, "atlas_standin.png")) // 1024, "KB")
    V = bd.VIEWS[view]; W, H = V["env"][2:]; tl, _, hot = tail.partition("+"); road = bd.make_road(V, tl); tint = bd.SHIFT / bd.SHIFT.max() if hot else None
    t0 = time.time(); img, cov = road.render(W, H, ss=2, tint=tint); t1 = time.time(); f, ns = draw(road, at, W, H, tint)
    print(f"{view} {tail}: board {t1 - t0:.1f} s; kit style {time.time() - t1:.1f} s, {ns} segments, {f.n} quads, {f.paints} paints, {f.skipped} skipped")
    e = lambda x: (np.clip(bd.enc(x), 0, 1) * 255 + .5).astype(np.uint8); s = np.concatenate([e(img), np.full((8, W, 3), 60, np.uint8), e(f.L)], 0); Image.fromarray(s).save(os.path.join(out, f"kit_{view}_{tail}.png"))
