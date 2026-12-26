"""Lightpainter: the road drawn the way the kit can (prototype 3, stand-in textures until the Blender masters pass).

One atlas without mips, one image, Normal blend, a 16-bit float scene. Per piece of road, oldest first:
  far stones, the LIGHT (opaque: the lamp pool on a smooth road, read at exposure along and metres across),
  the shift-tinted light and the stop lamps' red over it, the DETAIL (see-through black: what the surface takes away),
  near stones, lamp lines.
The strong falloff sits in the opaque layer, whose pieces overlap by a pixel, so no joint shows; the detail is weak enough to abut.
Every piece is a polygon in stretched texel space. Python on D: only; the Rust port follows this file.
python r3_kit.py <repo> <out> <view> <pull|flat|drift>[+hot|+limit] ...
"""
import hashlib, math, os, pickle, sys, time
import numpy as np
import cv2
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import r3_scene as sc, r3_road as rr

PERIOD = 80.0                            # metres of road texture before it repeats
ALONG, ACROSS = (24.0, 12.0, 6.0, 3.0, 1.5), (16.0, 8.0, 4.0, 2.0)   # texel densities, px per metre
USED = {(0, 1), (0, 2), (0, 3), (1, 0), (1, 1), (1, 2), (1, 3), (2, 0), (2, 1), (2, 2), (2, 3), (3, 0), (3, 1), (3, 2), (3, 3), (4, 1), (4, 2)}   # the lens never sees both ways large
CLASS = (2.63, 3.77, 5.40); SPLIT_HW = (3.15, 4.50)    # half widths the three road rows are drawn for, and where they change
GAP = 10                                 # clear texels between rows
DM = 0.50                                # mean of the detail: a bright joint may reach 1 / DM of it
WALL_D = (24.0, 12.0, 6.0, 3.0); CAP = 0.14      # stone densities; the lit top of a stone adds this many metres
VERGE_D = (12.0, 6.0, 3.0)
EV_LO, EV_HI, EV_PX = -9.0, 2.0, 8.0     # exposure axis of the light cells, texels per stop: from out to burnt
CELL_M, CELL_V = 6.6, 5.0                # light cells: half width in metres, texels per metre
DRIFT_M, DRIFT_V = 13.0, 3.0             # drift cells reach further to the side
RED_HI, RED_PX = 3.0, 12.0               # stop light cells: level axis, texels per unit
SCREEN = .18                             # cover of the stop light: with it, adding keeps the look of light on light
SPLIT = 6 * 2.7 * math.sin(math.radians(31.0))      # metres between the axle trails the tail light cell is made for
FACE = .43                               # mean of a lit stone face in its picture
BRIGHT = 2.20                             # exposure the pressed picture of the stones is made for
HATCH_V = 16                             # texels per metre of the slip hatch, a sheet of 20 x 9 m
HATCH_LIGHT = np.float32([.300, .150, .022]) / DM      # the surface detail lies over it
KAPS = (np.arange(17) / 16) ** 1.6 / 11.5     # bends; the other side is mirrored
LAMP_R = 2.6; LAMP_H = (48, 24, 12); LEV_LO, LEV_HI, LEV_PX = -9.0, 1.5, 6.0     # lamp line: half width in glow widths, texels across, exposure axis
FAR_NEAR_WALL = 2.6                      # px per metre below which the near stones are left out


def periodic(f, u, v, blend=6.0):
    k = np.clip((u - (PERIOD - blend)) / blend, 0, 1); k = k * k * (3 - 2 * k); return f(u, v) * (1 - k) + f(u - PERIOD, v) * k


def lamp_light(m, kap):
    return .15 + sum(w * np.exp(-((m + kap * d * d / 2) / sg) ** 2) for d, sg, w in rr.BEAM)


class Atlas:
    """Shelves, tallest first; a row's edge colour bleeds into the gap with no cover, so the filter never pulls black in."""

    def __init__(self, w=2048, h=2048):
        self.w, self.h = w, h; self.todo = []; self.at = {}; self.lim = {}

    def put(self, name, tex, gu=0, extend=True, pre=False):
        """gu > 0: the row repeats, its far end stands before it; gu = 0: an axis, its end values run on for two texels. pre: colour without cover adds light."""
        if not gu:
            tex = np.concatenate([tex[:, :1]] * 2 + [tex] + [tex[:, -1:]] * 2, 1)
        if not pre:
            tex = np.concatenate([tex[..., :3] * tex[..., 3:], tex[..., 3:]], -1)
        self.todo.append((name, np.concatenate([tex[:, -gu:], tex, tex[:, :gu]], 1) if gu else tex, gu or 2, GAP if extend else 1))

    def finish(self):
        im = np.zeros((self.h, self.w, 4), np.float32); shelves = []; y = 0
        for name, t, gu, gap in sorted(self.todo, key=lambda q: (-q[3], -q[1].shape[0], -q[1].shape[1], q[0])):
            h, w = t.shape[:2]; sh = next((q for q in shelves if q[3] == gap and q[1] >= h and q[2] + w <= self.w), None)
            if sh is None:
                y += gap if not shelves else max(gap, shelves[-1][3]); sh = [y, h, 0, gap]; shelves.append(sh); y += h
            assert sh[0] + h + gap <= self.h, (name, sh[0] + h)
            x, y0 = sh[2], sh[0]; im[y0:y0 + h, x:x + w] = t; self.at[name] = (x + gu, y0, w - 2 * gu, h); self.lim[name] = (x + .5, x + w - .5); sh[2] += w + 1
            if gap == GAP:
                pass
        self.high = min(self.h, y + GAP); self.todo = []; s = np.clip(im, 0, 1); e = np.where(s[..., :3] <= .0031308, s[..., :3] * 12.92, 1.055 * np.maximum(s[..., :3], 1e-9) ** (1 / 2.4) - .055)
        q = np.round(np.concatenate([e, s[..., 3:]], -1) * 255) / 255; self.png = (q * 255 + .5).astype(np.uint8)
        c = np.where(q[..., :3] <= .04045, q[..., :3] / 12.92, ((q[..., :3] + .055) / 1.055) ** 2.4)
        self.tex = np.concatenate([c, q[..., 3:]], -1).astype(np.float32)


def box(x, fy, fx):
    h, w = x.shape[:2]; return x[:h // fy * fy, :w // fx * fx].reshape(h // fy, fy, w // fx, fx, -1).mean((1, 3))


def front_pool(m):
    return 1.5 * (.80 * np.exp(-(m / .95) ** 2) + .48 * np.exp(-(m / 2.6) ** 2) + .42 * np.exp(-(m / 7.0) ** 2) + .04)


def rear_pool(m):
    return .75 * np.exp(-(m / .95) ** 2) + .35 * np.exp(-(m / 2.2) ** 2)


def road_master(cls):
    """What the surface leaves of the light, 0 to 1, mean DM: 48 x 32 px per metre. Later the Blender slab."""
    hw = CLASS[cls]; na, nc = 48, 32; H = int(round(2 * hw * nc / 16)) * 16
    U, Q = np.meshgrid((np.arange(int(PERIOD * na)) + .5) / na, ((np.arange(H) + .5) / H * 2 - 1)); M = Q * hw; U, M = U.astype(np.float32), M.astype(np.float32)
    al = periodic(lambda u, v: rr.albedo(u, v, 30.0), U, M); off = hw - .3125 - np.abs(M)
    line = np.clip((.085 - np.abs(off)) * 32 + .5, 0, 1) * np.clip(.55 + .8 * periodic(lambda u, v: sc.vnoise(u / 1.3, v, 77), U, M), 0, 1)
    dirt = np.clip((hw - np.abs(M)) / .30, 0, 1); al = al * (.6 + .4 * dirt); mean = al.mean()
    al = al * (1 - line) + 2.3 * line; return np.clip((np.clip(al, 0, None) / mean) ** 1.12 * DM, 0, 1)


def grey(t, a=None):
    a = np.ones((*t.shape[:2], 1), np.float32) if a is None else a; return np.concatenate([np.repeat(t.reshape(*t.shape[:2], 1), 3, -1), a], -1).astype(np.float32)


def solid(rgb):
    return np.concatenate([np.clip(rgb, 0, 1), np.ones((*rgb.shape[:2], 1))], -1).astype(np.float32)


def bake():
    at = Atlas(); ms = [road_master(c) for c in range(3)]
    for a, da in enumerate(ALONG):
        for c in range(3):
            for v, dv in enumerate(ACROSS):
                if (a, v) in USED:
                    d = box(ms[c][..., None], int(32 / dv), int(48 / da)); at.put(f"road{c}{a}{v}", np.concatenate([np.zeros((*d.shape[:2], 3), np.float32), 1 - d], -1).astype(np.float32), gu=6 if a < 2 else 24)
    U, V = np.meshgrid((np.arange(int(PERIOD * 48)) + .5) / 48, (np.arange(int((rr.STONE_H + CAP) * 48 / 16 + .999) * 16) + .5) / 48); U, V = U.astype(np.float32), V.astype(np.float32); V = V * (rr.STONE_H + CAP) / V.max()
    ph = np.mod(U, rr.STONE_M); a = np.clip((np.minimum(ph, rr.STONE_M - ph) - rr.STONE_GAP / 2) * 48 + .5, 0, 1); top = np.clip((V - rr.STONE_H) * 40 + .5, 0, 1)
    for side in ("in", "out"):
        g = periodic(lambda u, v: .86 + sc.bandlimited(u, v + (9 if side == "in" else 0), 48, [((1.4, .5), .26), (.5, .34), (.18, .44), (.09, .34)], 130), U, V)
        e = np.clip(np.clip(g, .1, 2) * (.50 * (1.2 - .4 * V / rr.STONE_H) * (1 - top) + .175 * top if side == "in" else .017 * (1 - top) + .36 * top), 0, 1)
        for l, d in enumerate(WALL_D):
            f = int(48 / d); al = box(a[..., None], f, f); w = grey(box((e * a)[..., None], f, f) / np.maximum(al, 1e-3), al)
            if side == "out":                                     # the dark face is warmer than the lit top beside it: the strip has one tint for both
                w[..., 1:3] *= np.stack([.72 + .28 * box((top * 1.0)[..., None], f, f)[..., 0], .45 + .55 * box((top * 1.0)[..., None], f, f)[..., 0]], -1)
            at.put(f"wall_{side}{l}", w, gu=6 if l < 2 else 12)
            if side == "in":                                      # the same stones where the light is strong: the film presses their grain together
                x = (e / FACE * BRIGHT) ** 1.3; e2 = np.clip((1 - np.exp(-x)) / (1 - math.exp(-BRIGHT ** 1.3)) * FACE, 0, 1); at.put(f"wall_hot{l}", grey(box((e2 * a)[..., None], f, f) / np.maximum(al, 1e-3), al), gu=6 if l < 2 else 12)
    U, V = np.meshgrid((np.arange(int(PERIOD * 24)) + .5) / 24, (np.arange(5 * 24) + .5) / 24); U, V = U.astype(np.float32), V.astype(np.float32); end = np.clip((5 - V) / 1.5, 0, 1)
    rock = np.clip(periodic(lambda u, v: .80 + sc.bandlimited(u, v + 50, 24, [(6.5, .12), (1.7, .20), (.55, .34), (.22, .34)], 90), U, V), 0, 2) ** 1.3 * np.exp(-V / .96) * end; al = np.clip(np.exp(-V / 1.6) * .9, 0, 1) * end
    for l, d in enumerate(VERGE_D):
        f = int(24 / d); A2 = box(al[..., None], f, f); at.put(f"verge{l}", grey(np.clip(box((rock * .5)[..., None], f, f) / np.maximum(A2, .02), 0, 1), A2), gu=6)
    # light cells: across = metres from the centre line, along = exposure
    ev = EV_LO + (np.arange(int((EV_HI - EV_LO) * EV_PX)) + .5) / EV_PX
    def shade(light, warm):
        Y = light[:, None] * 2.0 ** ev[None, :] * .70 * (rr.WARM @ rr.Y709); yd = rr.FRESH * (1 - np.exp(-(Y * 1.7) ** 1.3)); c = np.clip(yd[..., None] * rr.chroma(yd) if warm else np.repeat(yd[..., None] / rr.FRESH, 3, -1), 0, 1); x = np.clip((ev + 8.5) / 3.0, 0, 1); al = (x * x * (3 - 2 * x))[None, :, None]        # where the light has gone the cover goes too
        return np.concatenate([c, np.broadcast_to(al, (*c.shape[:2], 1))], -1).astype(np.float32)
    def burn(light, warm):
        x = (light[:, None] * 2.0 ** ev[None, :] * .70 * (rr.WARM @ rr.Y709) * 1.7) ** 1.3; left = 1.3 * x * np.exp(-x) / np.maximum(1 - np.exp(-x), 1e-9); a = 1 - np.clip(left / 1.12, 0, 1); c = shade(light, warm); a = (a * c[..., 3])[..., None]
        return np.concatenate([c[..., :3] * a, a], -1).astype(np.float32)
    m = (np.arange(int(2 * CELL_M * CELL_V)) + .5) / CELL_V - CELL_M; gl = (np.arange(int(RED_HI * RED_PX)) + .5) / RED_PX
    red = lambda r: np.concatenate([rr.stop_light(r), SCREEN * (1 - np.exp(-1.7 * r))[..., None]], -1).astype(np.float32)
    for i, k in enumerate(KAPS):
        for w in (0, 1):
            at.put(f"light{w}{i}", shade(lamp_light(m, k), w), extend=False)
            at.put(f"burn{w}{i}", burn(lamp_light(m, k), w), extend=False, pre=True)
    at.put("red", red((1.9 * np.exp(-(m / 1.25) ** 2) + .5 * np.exp(-(m / 2.9) ** 2))[:, None] * gl[None] * .70), extend=False, pre=True)
    m = (np.arange(int(2 * DRIFT_M * DRIFT_V)) + .5) / DRIFT_V - DRIFT_M; f = front_pool(m)
    for w in (0, 1):
        at.put(f"front{w}", shade(f, w), extend=False)
        at.put(f"burnf{w}", burn(f, w), extend=False, pre=True)
    at.put("rear", red(1.6 * rear_pool(m)[:, None] * gl[None] * .70), extend=False, pre=True)
    base = front_pool(m - SPLIT); own = .40 * rear_pool(m) * (rr.EMBER @ rr.Y709) / (rr.WARM @ rr.Y709); more = shade(base + own, 1)[..., :3] - shade(base, 1)[..., :3]      # tail lamps alone: what they add to the road beside the front pool
    at.put("tail", np.concatenate([np.clip(more, 0, 1), np.zeros((*more.shape[:2], 1))], -1).astype(np.float32), extend=False, pre=True)
    u, v = np.meshgrid((np.arange(HATCH_V * 20 * 4) + .5) / (HATCH_V * 4), (np.arange(HATCH_V * 9 * 4) + .5) / (HATCH_V * 4) - 4.5); hp = np.mod(u - .9 * v, 3.2); st = np.clip(np.minimum(hp, 1.15 - hp) * 24 + .5, 0, 1)
    a = box(st[..., None], 4, 4); at.put("hatch", np.concatenate([a * HATCH_LIGHT, .15 * a], -1).astype(np.float32), extend=False, pre=True)
    x = (np.arange(24) + .5) / 12 - 1; at.put("mark", np.concatenate([np.ones((24, 8, 3)), np.repeat(np.exp(-(x / .42) ** 4)[:, None, None], 8, 1) * .95], -1).astype(np.float32), extend=False)
    # lamp lines: along = exposure, across = the line; thin cores widened at the small sizes; clear texels each side
    le = LEV_LO + (np.arange(int((LEV_HI - LEV_LO) * LEV_PX)) + .5) / LEV_PX
    for l, n in enumerate(LAMP_H):
        r = np.abs((np.arange(n * 8) + .5) / (n * 4) - 1) * LAMP_R; k = (.227, .30, .42)[l]; gl0 = lambda q: np.exp(-(r / q) ** 2) - np.exp(-(LAMP_R / q) ** 2); pc, pw, pe, pq = np.exp(-(r / k) ** 2), gl0(1.0), np.exp(-(r / (k * .72)) ** 2), gl0(.7)
        for nm, E in (("white", (13 * pc + .55 * pw)[:, None] * rr.WARM), ("hot", (13 * np.exp(-(r / (k * 1.25)) ** 2))[:, None] * np.ones(3)), ("ember", (.95 * pe + .10 * pq)[:, None] * rr.EMBER), ("stop", (16 * pc + .85 * pw)[:, None] * rr.STOP), ("glow", (1.5 * gl0(1.15))[:, None] * np.ones(3))):
            c = sc.film(E[:, None] * 2.0 ** le[None, :, None]); pre = np.concatenate([c, c.max(-1, keepdims=True)], -1).reshape(n, 8, len(le), 4).mean(1); t = .85 * pre * np.float32([1, 1, 1, 0])
            at.put(f"{nm}{l}", t.astype(np.float32), extend=False, pre=True)
    at.finish(); return at


class Film:
    # LIGHT=screen in the environment draws every light that falls on light with the kit's Screen blending
    """fh6-kit's painter for one image: polygons in stretched texel space, isotropic coverage ramp, no mips, Normal blend, linear light."""

    def __init__(self, w, h, at):
        self.L = np.zeros((h, w, 3), np.float32); self.a = np.zeros((h, w), np.float32); self.tex = at.tex; self.n = self.paints = self.cost = self.pts = 0; self.last = None; self.w, self.h = w, h; self.by = {}; self.pby = {}; self.held = None

    def hold(self):
        """The layers whose pieces may change places (pure light adds, clear black multiplies) are sorted by paint."""
        self.held = []

    def flush(self):
        held, self.held = self.held, None
        for _, _, draw in sorted(held, key=lambda q: q[:2]):
            draw()

    def strip(self, A, B, src, rho, tint=(1, 1, 1), op=1.0, grow=0.0, over=0.0, slide=0.0, pad=0.0, tag="", lim=None, stay=None):
        """A, B: the two long sides on screen, older end first; src (u0, v0, u1, v1) texels: older end u0, side A v0.
        rho: px a joint's ramp is wide (a side's is 1 / rho). grow: px both ends reach into the neighbours, so that two half covers add up to one.
        over: px the newer end reaches under the next, opaque piece. slide: texels v moves on from the older to the newer end. pad: px the sides move out.
        stay: texels a leaning piece may read past its own two ends."""
        if op < .004 or (self.only and tag not in self.only):
            return
        A, B = np.asarray(A, np.float64), np.asarray(B, np.float64); al = ((A[-1] + B[-1]) - (A[0] + B[0])) / 2; ac = ((B[0] + B[-1]) - (A[0] + A[-1])) / 2; c = (A[0] + A[-1] + B[0] + B[-1]) / 4
        u0, v0, u1, v1 = src; dv = v1 - v0; al = al - ac * slide / dv; Ln = np.hypot(*al)
        if Ln < 1e-3:
            return
        par = ac @ al / Ln; per = ac - al * par / Ln; An = np.hypot(*per)
        if An < .05:
            return
        lean = max(abs(par) - 2 * An, 0) / Ln                     # what the limit on the lean below leaves out, in lengths of the piece
        if lim:                                                   # a piece far shorter than a pixel would read past its cell: it reads less of it
            um, hu = (u0 + u1) / 2, (u1 - u0) / 2; k = 1.0
            if stay is not None and lean > 0:
                k = min(1.0, (abs(hu) + stay) / max(abs(hu) * (1 + lean), 1e-6))
            room = min(um - lim[0], lim[1] - um); k = min(k, max(room, 0) / max(abs(hu) * (1 + 2 * (over + grow + .5) / Ln + lean), 1e-6)); u0, u1 = um - hu * k, um + hu * k
            if u0 == u1:
                u1 += 1e-3
        ac = per + al / Ln * min(max(par, -2 * An), 2 * An); det = al[0] * ac[1] - al[1] * ac[0]      # texture may lean 63 degrees, no more: the ramp stays local
        sy = An / abs(dv); S = Ln / (rho * rho * sy * abs(u1 - u0)); S = 2.0 ** round(math.log2(S)); du = (u1 - u0) * S; px = math.sqrt(abs(det / (du * dv)))
        inv = np.array([[ac[1], -ac[0]], [-al[1], al[0]]]) / det; k = np.array([du, dv]); QA, QB = (A - c) @ inv.T * k, (B - c) @ inv.T * k
        if pad:
            D = QB - QA; D = D * (np.sign(dv) * pad / An * dv / np.where(np.abs(D[:, 1]) < 1e-6, 1e-6, D[:, 1]))[:, None]; QA, QB = QA - D, QB + D
        g = du / Ln; QA[-1, 0] += g * (over + grow); QB[-1, 0] += g * (over + grow); QA[0, 0] -= g * grow; QB[0, 0] -= g * grow
        Q = np.concatenate([QA, QB[::-1]]); lo, hi = Q.min(0) - 1.5 / px, Q.max(0) + 1.5 / px; C = np.array([[lo[0], lo[1]], [hi[0], lo[1]], [hi[0], hi[1]], [lo[0], hi[1]]]) / k; W = c + C[:, :1] * al + C[:, 1:] * ac
        if self.held is not None:
            self.held.append((S, tuple(np.round(tint, 5)), lambda: self.paint(Q, C, W, c, inv, du, dv, px, S, tint, op, u0, u1, v0, v1, tag))); return
        self.paint(Q, C, W, c, inv, du, dv, px, S, tint, op, u0, u1, v0, v1, tag)

    def paint(self, Q, C, W, c, inv, du, dv, px, S, tint, op, u0, u1, v0, v1, tag):
        lo, hi = Q.min(0) - 1.5 / px, Q.max(0) + 1.5 / px
        self.cost += (hi[0] - lo[0]) * (hi[1] - lo[1]) * px * px; self.n += 1; self.pts += len(Q); self.by[tag] = self.by.get(tag, 0) + 1
        x0, y0 = np.floor(W.min(0)).astype(int); x1, y1 = np.ceil(W.max(0)).astype(int) + 1; x0, y0, x1, y1 = max(x0, 0), max(y0, 0), min(x1, self.w), min(y1, self.h)
        key = (S, tuple(np.round(tint, 5)))
        if key != self.last:
            self.paints += 1; self.last = key; self.pby[tag] = self.pby.get(tag, 0) + 1
        if x1 <= x0 or y1 <= y0:
            return
        gx, gy = np.meshgrid(np.arange(x0, x1) + .5 - c[0], np.arange(y0, y1) + .5 - c[1]); lu = (gx * inv[0, 0] + gy * inv[0, 1]) * du; lv = (gx * inv[1, 0] + gy * inv[1, 1]) * dv
        d2 = np.full(gx.shape, 1e30); ins = np.zeros(gx.shape, bool); m = len(Q)                    # sd_polygon of shape.wgsl
        for i in range(m):
            vi, vj = Q[i], Q[i - 1]; e = vj - vi; wx, wy = lu - vi[0], lv - vi[1]; h = np.clip((wx * e[0] + wy * e[1]) / max(e @ e, 1e-12), 0, 1); d2 = np.minimum(d2, (wx - e[0] * h) ** 2 + (wy - e[1] * h) ** 2)
            c1, c2, c3 = lv >= vi[1], lv < vj[1], e[0] * wy > e[1] * wx; ins ^= (c1 & c2 & c3) | (~c1 & ~c2 & ~c3)
        cov = np.clip(.5 + np.where(ins, 1, -1) * np.sqrt(d2) * px, 0, 1) * op
        if cov.max() <= 0:
            return
        tu = (u0 + u1) / 2 + lu / S; tv = (v0 + v1) / 2 + lv; tx = cv2.remap(self.tex, (tu - .5).astype(np.float32), (tv - .5).astype(np.float32), cv2.INTER_LINEAR, borderMode=cv2.BORDER_REPLICATE)
        sl = (slice(y0, y1), slice(x0, x1))
        if FILMED and tag == "lamp":            # the kit's Screen: light on light, as the film adds it
            c = np.minimum(tx[..., :3] * np.asarray(tint, np.float32) * cov[..., None], 1); self.L[sl] = c + self.L[sl] * (1 - c); return
        a = tx[..., 3] * cov; self.L[sl] = self.L[sl] * (1 - a[..., None]) + tx[..., :3] * np.asarray(tint, np.float32) * cov[..., None]; self.a[sl] = self.a[sl] * (1 - a) + a


FILMED = os.environ.get("LIGHT") == "screen"


def meet(alpha):
    return .125 * alpha / (1 - .75 * min(alpha, 1.0))


def pick(levels, want, ok=lambda i: True):
    """The coarsest scale that still has three quarters of the texels the screen shows."""
    best = None
    for i in range(len(levels)):
        if ok(i) and (best is None or levels[i] >= .75 * want):
            best = i
    return best


def cut(road, mid, dev, skew, long, follow=(), flat=(), biggest=16):
    """Splits the road at world-fixed nodes (2 m, doubling), so nothing crawls; each layer says what it can bear."""
    n, out, i, W = len(road.s), [], 0, road.wpx
    while i < n - 1:
        if road.hide is not None and road.hide[i:min(i + 2, n - 1) + 1].all():
            i += 1 if i % 2 else 2; continue
        j = i + 1
        if i % 2 == 0:
            m = 2
            while m <= biggest and i % m == 0 and i + m <= n - 1:
                q = i + m; c = mid[i:q + 1]; ch = c[-1] - c[0]; L = max(np.hypot(*ch), 1e-6)
                if np.abs((c[:, 0] - c[0, 0]) * ch[1] - (c[:, 1] - c[0, 1]) * ch[0]).max() / L > dev or L > long or abs(road.ppm[i] - road.ppm[q]) / road.ppm[i:q + 1].mean() * W[i] / 4 > skew or any(np.abs(f[i:q + 1] - np.linspace(f[i], f[q], m + 1)).max() > st for f, st in follow) or any(np.ptp(f[i:q + 1]) > st for f, st in flat):
                    break
                j = q; m *= 2
        out.append((i, j)); i = j
    return out


def cut_stones(road, mid, dev, skew, long, follow=(), flat=(), stone=10):
    """Pieces that begin and end in the gaps between stones: 40, 20 or 10 m, and inside a stone only where it bends."""
    n, W, out = len(road.s), road.wpx, []
    def fits(i, q):
        c = mid[i:q + 1]; ch = c[-1] - c[0]; L = max(np.hypot(*ch), 1e-6); m = q - i
        return not (np.abs((c[:, 0] - c[0, 0]) * ch[1] - (c[:, 1] - c[0, 1]) * ch[0]).max() / L > dev or L > long or abs(road.ppm[i] - road.ppm[q]) / road.ppm[i:q + 1].mean() * W[i] / 4 > skew or any(np.abs(f[i:q + 1] - np.linspace(f[i], f[q], m + 1)).max() > st for f, st in follow) or any(np.ptp(f[i:q + 1]) > st for f, st in flat))
    def split(i, q):
        if q - i <= 2 or fits(i, q):
            return [(i, q)]
        m = i + max(((q - i) // 4) * 2, 2); return split(i, m) + split(m, q)
    i = 0
    while i < n - 1:
        q = min(i + stone, n - 1)
        if road.hide is not None and road.hide[i:q + 1].all():
            i = q; continue
        for k in (4, 2):
            if i % (stone * k) == 0 and i + stone * k <= n - 1 and fits(i, i + stone * k):
                out.append((i, i + stone * k)); q = i + stone * k; break
        else:
            out += [p for p in split(i, q) if road.hide is None or not road.hide[p[0]:p[1] + 1].all()]
        i = q
    return out


def draw(road, at, w, h, tint=None, tint_m=120.0, limiter=False, only=None):
    f = Film(w, h, at); f.only = only; s = road.s; n = len(s); S0 = s[-1]; cam = road.cam; hw = road.hw; mid = road.edge(0); el, er = road.edge(-1), road.edge(1); ex, _, ez = cam.eye; road.wpx = np.hypot(*(er - el).T); at_lim, at = at.lim, at.at
    tl, tr = road.edge(-1, rr.STONE_H + CAP, -.05), road.edge(1, rr.STONE_H + CAP, .05); far_foot_l, far_foot_r, far_head_l, far_head_r = road.edge(-1, 0, -rr.STONE_W), road.edge(1, 0, rr.STONE_W), road.edge(-1, rr.STONE_H + CAP, -rr.STONE_W), road.edge(1, rr.STONE_H + CAP, rr.STONE_W); vl, vr = road.edge(-1, -2.4, -5.0), road.edge(1, -2.4, 5.0); dim = math.log2(.60) if limiter else 0.0
    inner = lambda side: (-(road.nx * (ex - (road.x + road.nx * hw * side)) + road.nz * (ez - (road.z + road.nz * hw * side))) * side) > 0
    away = lambda side: ((road.nx * (ex - (road.x + road.nx * hw * side)) + road.nz * (ez - (road.z + road.nz * hw * side))) * side) / (np.hypot(ex - road.x, ez - road.z) + 1e-6)      # + this side looks at the lens
    awy = {q: away(q) for q in (-1, 1)}; inL, inR = inner(-1), inner(1); awL, awR = (np.clip((away(q) + .45) / .45, 0, 1) ** 2 for q in (-1, 1)); drift = np.abs(road.split).max() > .05; kt = np.clip((s - (S0 - tint_m)) / tint_m, 0, 1) ** .7 if tint is not None else np.zeros(n)
    mean = lambda x, a, b: float(x[a:b + 1].mean()); ends = lambda x, a, b: (float(x[a]), float(x[b])); near_wall = lambda a, b: mean(road.ppm, a, b) > FAR_NEAR_WALL
    dark = np.log2(np.maximum(road.fade * road.near, 2.0 ** -9)); fd = np.clip(road.fade * road.near / .06, 0, 1); tone = road.ev + dim + np.log2(road.dir) + rr.FLASH_EV * kt + dark
    lampev = road.ev + dim + np.log2(np.maximum(road.fade, 2.0 ** -6)); lampop = np.clip(road.fade / .06, 0, 1); kd = np.minimum(np.abs(road.split) / 2, 1); flow = [(tone, .10), (road.split, .15), (road.glow, .12), (kt, .06)]
    seg = cut(road, mid, .8, 1.1, 64, flow); detseg = cut(road, mid, .8, 1.1, 64); plain = tone - dark; seen = road.fade * road.near; gone = seen ** 1.2; faint = gone ** .45; wallseg = cut_stones(road, mid, .8, 5.0, 90, [(faint, .06)], [(plain, .35), (faint, .10)]); vseg = cut(road, mid, 2.0, 14.0, 160, [(faint, .06)], [(plain, .35), (faint, .10)])
    hot = tint / (tint @ rr.Y709) * rr.FLASH if tint is not None else None
    LEV = {}
    for ax in ((0,) if not drift else (1, -1)):                   # sideways, both ends of the car face the lens: white on one trail, red on the other
        slide = kd if drift else np.zeros(n); tw = road.toward * (1 - slide) + (slide if ax > 0 else 0); br = road.brake * (1 - slide) + (road.brake * slide if ax < 0 else 0); apart = np.log2((1 + kd) / 2) * (kd >= .02) if drift else 0.0; lv = lambda w: np.maximum(lampev + apart + np.log2(np.maximum(w, 1e-4)), LEV_LO)
        LEV[ax] = {"white": lv(tw * (1 - kt)), "stop": lv(br), "ember": lv((1 - tw) * (1 - br) * (1 - kt) * (1 - (1 - rr.TAIL) * kd * (ax < 0))), "hot": lv(kt * (1 - br)), "glow": lv(kt * (1 - br))}
    LUM = rr.WARM @ rr.Y709 * .70; ga = np.clip(road.glow, 0, 1); gx, gz = road.x - ex, road.z - ez; far = np.maximum(np.hypot(gx, gz), 1e-3); back = np.minimum(rr.LAMP_Y / np.maximum(cam.eye[1] - road.y - rr.LAMP_Y, .3) * far, 60.0); lat = (gx * road.nx + gz * road.nz) / far * back
    def under(off):                                               # colour of the road behind a line at this offset, node by node
        m = off + lat; seen_y = lambda q: road.peak * (1 - np.exp(-(LUM * 2.0 ** tone * q * 1.7) ** 1.3)); y = seen_y(lamp_light(m, road.kap)); on = np.clip((hw - np.abs(m)) / .8 + .5, 0, 1)[:, None]
        lit = np.maximum(2.0 ** (road.ev + dim + dark), .45 * 2.0 ** dark); cr = .70 * ga * lit * (1.9 * np.exp(-(m / 1.25) ** 2) + .5 * np.exp(-(m / 2.9) ** 2))
        if drift:                                                 # a sliding car leaves two pools: white under its nose, red under its tail
            f0, r0 = m - road.split / 2, m + road.split / 2; y = y * (1 - kd) + kd * seen_y(front_pool(f0) + .40 * rear_pool(r0) * (1 - road.brake) * (rr.EMBER @ rr.Y709) / (rr.WARM @ rr.Y709))
            cr = cr * (1 - kd) + kd * .70 * 1.6 * 2.0 ** (road.ev + dim + dark) * road.brake * rear_pool(r0)
        c = y[:, None] * rr.chroma(np.clip(y, 0, 1)); cr = rr.stop_light(cr)
        if tint is not None:
            c = c * (1 - kt[:, None]) + hot * (y / np.maximum(road.peak, .05) * kt)[:, None]
        return (c + cr * (1 - np.minimum(c, 1))) * on
    for ax, d in LEV.items():
        lane = 0.0 if FILMED else np.minimum(under(ax * road.split / 2 if drift else 0) @ rr.Y709, .8); d["white"] = np.maximum(d["white"] - 1.0 * lane / .8, LEV_LO)
    UNSEEN = {"white": -8.6, "hot": -8.6, "stop": -8.9, "ember": -5.0, "glow": -5.6}       # under this a lamp lifts the picture by less than 3 %
    lampseg = cut(road, mid, .40, 1e9, 110, [(road.split, .15)] + [(np.maximum(v, UNSEEN[k]), .35) for d in LEV.values() for k, v in d.items()])
    def rng(a, b):                                                # the ends, and the middle where the road bends enough to show
        return [a, (a + b) // 2, b] if b - a >= 4 and np.hypot(*(mid[(a + b) // 2] - (mid[a] + mid[b]) / 2)) > .25 else [a, b]
    def window(name, e0, e1, lo=0.0, hi=1.0, px=24.0, least=.2):  # window on the along axis of a cell: from this end's value to that end's
        x0 = at[name][0]; a, b = ((min(max(e, lo + .6 / px), hi - .6 / px) - lo) * px for e in (e0, e1))
        if abs(b - a) < least:
            m = (a + b) / 2; a, b = m - least / 2, m + least / 2
        return x0 + a, x0 + b
    step = lambda x, q: round(x * q) / q                          # a tint in steps, so that neighbours share a paint
    for a, b in vseg:                                             # the hillside this side of the road catches a little, under everything
        for e, v, aw in ((el, vl, awL), (er, vr, awR)):
            g = 2.0 ** step(mean(road.ev, a, b) + dim, 6) * step(mean(road.dir, a, b), 12); y = .0328 * g ** 1.3 * step(mean(aw, a, b), 8)
            if y < .0009 or road.ppm[a] < 1.5:
                continue
            t = y * rr.chroma(np.array([y * .6]))[0] / .5 * np.array([1, .92, .80]); l = pick(VERGE_D, np.hypot(*(e[b] - e[a])) / max(s[b] - s[a], .1)); x0, y0, _, hh = at[f"verge{l}"]; d = VERGE_D[l]; u = (s[a] - s[0]) % PERIOD
            f.strip(e[[a, b]], v[[a, b]], (x0 + u * d, y0 + .5, x0 + (u + s[b] - s[a]) * d, y0 + hh), 1.0, t, mean(gone, a, b), grow=.08, tag="verge", lim=at_lim[f"verge{l}"])
    def light(a, b):
        op, q, hm, k, tn = 1.0, rng(a, b), mean(hw, a, b), mean(kt, a, b), step(mean(road.peak, a, b) / rr.FRESH, 24); e0, e1 = ends(tone, a, b); kap = mean(road.kap, a, b); d0, d1 = ends(road.split, a, b); kk = mean(kd, a, b); i = int(np.abs(KAPS - abs(kap)).argmin())
        rd = 1 / DM; t = tn * rd
        def lay(name, scale, reach, px, slip, tt, oo, lohi, sgn=1):
            y0 = at[name][1]; c0, c1 = (y0 + (reach + sgn * x) * px for x in (slip[0], slip[1])); f.strip(el[q], er[q], (lohi[0], (c0 + c1) / 2 - sgn * hm * px, lohi[1], (c0 + c1) / 2 + sgn * hm * px), 1.0, tt, oo * op, over=1.0 if oo * op > .99 and scale == "light" else 0, grow=0 if oo * op > .99 and scale == "light" else .08, slide=c1 - c0, tag=scale, lim=at_lim[name], stay=2.4)
        ew = lambda name: window(name, e0, e1, EV_LO, EV_HI, EV_PX); sg = 1 if kap >= 0 else -1
        if kk < .99:
            lay(f"light1{i}", "light", CELL_M, CELL_V, (0, 0), (t, t, t), 1.0, ew(f"light1{i}"), sg)
        if kk > .01:
            lay("front1", "light", DRIFT_M, DRIFT_V, (-d0 / 2, -d1 / 2), (t, t, t), kk, ew("front1"))
        if k > .02:
            nm = f"light0{i}" if kk < .5 else "front0"; tt = hot / DM; lay(nm, "violet", *((CELL_M, CELL_V, (0, 0)) if kk < .5 else (DRIFT_M, DRIFT_V, (-d0 / 2, -d1 / 2))), tt, step(k, 16), ew(nm), sg if kk < .5 else 1)
        g0, g1 = ends(road.glow * np.maximum(2.0 ** (road.ev + dim + dark), .45 * 2.0 ** dark), a, b)
        if max(g0, g1) * (1 - kk) > .02:
            lay("red", "red", CELL_M, CELL_V, (0, 0), (1, 1, 1), 1 - kk, window("red", g0, g1, 0, RED_HI, RED_PX))
        if kk > .01:
            r0, r1 = ends(2.0 ** (road.ev + dim + dark) * road.brake, a, b); bk = mean(road.brake, a, b); flip = -1 if d0 + d1 < 0 else 1
            if bk < .98:
                lay("tail", "tail", DRIFT_M, DRIFT_V, (d0 / 2, d1 / 2), (t, t, t), kk * (1 - bk), ew("tail"), flip)
            if max(r0, r1) > .02:
                lay("rear", "red", DRIFT_M, DRIFT_V, (d0 / 2, d1 / 2), (1, 1, 1), kk, window("rear", r0, r1, 0, RED_HI, RED_PX))
            x0, y0, _, _ = at["hatch"]; idx = np.array(q); half = road.split[idx] / 2; lo, hi = side(idx, -half), side(idx, half); u = (s[a] - s[0]) % 3.2; w2 = mean(np.abs(road.split), a, b) / 2; yc = y0 + 4.5 * HATCH_V
            f.strip(lo, hi, (x0 + u * HATCH_V, yc - w2 * HATCH_V, x0 + (u + s[b] - s[a]) * HATCH_V, yc + w2 * HATCH_V), 1.0, (1, 1, 1), mean(seen, a, b) * kk * min(1.044 * max(2.0 ** (mean(road.ev, a, b) + dim), .55), 1.0), grow=.08, tag="hatch", lim=at_lim["hatch"])
    def burn(a, b):
        kk, op, hk = mean(kd, a, b), 1 - mean(road.glow, a, b), mean(kt, a, b); e0, e1 = ends(tone, a, b)
        if max(e0, e1) < -1.8 or mean(road.ppm, a, b) < 4 or op < .05:
            return
        q, hm, kap, tn = rng(a, b), mean(hw, a, b), mean(road.kap, a, b), step(mean(road.peak, a, b) / rr.FRESH, 24); i = int(np.abs(KAPS - abs(kap)).argmin()); sgn = 1 if kap >= 0 else -1
        for w, name, reach, px, slip, sg, oo in ((q2, f"burn{q2}{i}" if kk < .5 else f"burnf{q2}", *((CELL_M, CELL_V, (0, 0), sgn) if kk < .5 else (DRIFT_M, DRIFT_V, tuple(-x / 2 for x in ends(road.split, a, b)), 1)), op * (1 - hk if q2 else hk)) for q2 in (1, 0)):
            if oo > .02:
                tn = np.ones(3) * step(mean(road.peak, a, b) / rr.FRESH, 24) if w else hot
                y0 = at[name][1]; c0, c1 = (y0 + (reach + sg * x) * px for x in slip); u0, u1 = window(name, e0, e1, EV_LO, EV_HI, EV_PX); f.strip(el[q], er[q], (u0, (c0 + c1) / 2 - sg * hm * px, u1, (c0 + c1) / 2 + sg * hm * px), 1.0, tn, oo, grow=.08, slide=c1 - c0, tag="burn", lim=at_lim[name], stay=2.4)
    def detail(a, b):
        op = mean(fd, a, b); hm = mean(hw, a, b); c = 0 if hm < SPLIT_HW[0] else 1 if hm < SPLIT_HW[1] else 2; q = rng(a, b); al = (el[b] + er[b] - el[a] - er[a]) / 2; ac = (er[a] + er[b] - el[a] - el[b]) / 2; L = max(np.hypot(*al), 1e-6); An = abs(al[0] * ac[1] - al[1] * ac[0]) / L
        ia = pick(ALONG, L / (s[b] - s[a])); iv = pick(ACROSS, max(An, np.hypot(*ac) * .5) / (2 * CLASS[c]), lambda v: (ia, v) in USED); x0, y0, _, hh = at[f"road{c}{ia}{iv}"]; d = ALONG[ia]; u = (s[a] - s[0]) % PERIOD
        f.strip(el[q], er[q], (x0 + u * d, y0, x0 + (u + s[b] - s[a]) * d, y0 + hh), 1.0, op=op, grow=.08, tag="detail", lim=at_lim[f"road{c}{ia}{iv}"])
    def side(i, off):
        X, Y, _ = cam.proj(road.x[i] + road.nx[i] * off, road.y[i], road.z[i] + road.nz[i] * off); return np.stack([X, Y], 1)
    def mark(j):                                                  # an upshift paints one line across the road
        if gone[j] < .05 or (road.hide is not None and road.hide[j]):
            return
        t = (mid[min(j + 1, n - 1)] - mid[max(j - 1, 0)]); per = np.hypot(*t) / (s[min(j + 1, n - 1)] - s[max(j - 1, 0)]); thin = min(.34 * per * 1.6 / 1.5, 1) ** 1.5; t = t / max(np.hypot(*t), 1e-6) * max(.34 * per * 1.6, 1.5); p, q = mid[j] + (el[j] - mid[j]) * .92, mid[j] + (er[j] - mid[j]) * .92
        x0, y0, _, _ = at["mark"]; f.strip(np.stack([p - t, q - t]), np.stack([p + t, q + t]), (x0 + 1, y0, x0 + 7, y0 + 24), 1.0, 1.10 * rr.FRESH * rr.chroma(np.array([.86]))[0] * (1 - kt[j]) + (hot * kt[j] if tint is not None else 0), gone[j] * thin * min(2.0 ** (road.ev[j] + dim), 1), tag="mark")
    def wall(a, b, near):
        for foot, tp, inn, sg in ((far_foot_l, far_head_l, inL, -1), (far_foot_r, far_head_r, inR, 1)) if near else ((el, tl, inL, -1), (er, tr, inR, 1)):
            face = bool(inn[(a + b) // 2])
            if face == near or (near and not near_wall(a, b)) or abs(mean(awy[sg], a, b)) < .05:
                continue
            go = mean(fd, a, b); go = 1.0 if go > .97 or near and go > .02 else go      # a near stone goes dark, never clear: the lit road would shine through it
            i0, i1 = (a // 10 * 10, min(a // 10 * 10 + 10, n - 1)) if b - a < 10 else (a, b)      # a stone has one light
            q = rng(a, b); l = pick(WALL_D, max(mean(road.ppm, a, b) * .8, np.hypot(*(foot[b] - foot[a])) / (s[b] - s[a]) * .7)); k = step(mean(kt, i0, i1), 12); gl = step(mean(road.glow, i0, i1), 12); turn = -mean(road.kap, i0, i1) * sg * 26.0
            ev2 = 2.0 ** (mean(road.ev, i0, i1) + dim + rr.FLASH_EV * k); g = ev2 * mean(road.dir, i0, i1) * (.60 * (4.0 / max(mean(hw, i0, i1), 2.2)) ** .7 * (1 + 3.6 * min(max(turn, 0), 1.6)) * (1 - .55 * min(max(-turn, 0), 1)) if face else .494); g = 2.0 ** step(math.log2(max(g, 2.0 ** -8)), 6)
            y = step(mean(road.peak, i0, i1), 24) * (1 - math.exp(-g ** 1.3)); nm = "wall_hot" if face and y > .56 else "wall_in" if face else "wall_out"; t = y * rr.chroma(np.array([y]))[0]
            if face and gl > 0:                                   # stop light on top of it
                r = rr.stop_light(np.array([.55 * gl * 2.0 ** step(math.log2(max(ev2, 2.0 ** -8)), 4)]))[0]; t = t + r * (1 - np.minimum(t, 1))
            if k > .02:
                t = t * (1 - k) + hot * .75 * k * 2.0 ** dim
            t = t * step(mean(gone, a, b), 24) / (FACE if face else .36)
            x0, y0, _, hh = at[f"{nm}{l}"]; d = WALL_D[l]; u = (s[a] - s[0]) % PERIOD; f.strip(foot[q], tp[q], (x0 + u * d, y0, x0 + (u + s[b] - s[a]) * d, y0 + hh), 1.0, t, go, over=.6 if go > .99 else 0.0, grow=0.0 if go > .99 else .7 * meet(go), tag="wall", lim=at_lim[f"{nm}{l}"])
    def end(q, near):
        for sg, inn in ((-1, inL), (1, inR)):
            e = road.stone_end(q, sg, inn, near)
            if e is None:
                continue
            i = min(int(round(e[0])), n - 1); go = float(np.clip(fd[i], 0, 1)); go = 1.0 if go > .97 or near and go > .02 else go; k = step(kt[i], 12); gl = step(road.glow[i], 12); ev2 = 2.0 ** (road.ev[i] + dim + rr.FLASH_EV * k)
            g = ev2 * road.dir[i] * .60 * rr.END_LIGHT * (4.0 / max(hw[i], 2.2)) ** .7; y = step(road.peak[i], 24) * (1 - math.exp(-g ** 1.3)); t = y * rr.chroma(np.array([y]))[0]
            if gl > 0:
                r = rr.stop_light(np.array([1.2 * gl * ev2]))[0]; t = t + r * (1 - np.minimum(t, 1))
            if k > .02:
                t = t * (1 - k) + hot * .9 * k * 2.0 ** dim
            t = t * step(gone[i], 24) / FACE; P = e[1]; wide = np.hypot(*(P[1] - P[0])); high = np.hypot(*(P[3] - P[0])); l = pick(WALL_D, max(high / rr.STONE_H * .8, wide / rr.END_W * .7)); x0, y0, _, hh = at[f"wall_hot{l}"]; d = WALL_D[l]; u = (q - s[0] + 1.0 + 3.7 * (sg > 0)) % PERIOD
            f.strip(P[:2], P[:1:-1], (x0 + u * d, y0, x0 + (u + rr.END_W) * d, y0 + hh * rr.STONE_H / (rr.STONE_H + CAP)), 1.0, t, go, tag="end", lim=at_lim[f"wall_hot{l}"])
    lampP = []; pair = np.hypot(*(road.edge(0, rr.LAMP_Y, off=rr.LAMP_X) - road.edge(0, rr.LAMP_Y, off=-rr.LAMP_X)).T); meets = np.exp(-(pair / 2 / (.6325 * np.maximum(road.ppm, 3.1))) ** 2)      # how much of a glow reaches half way to the other line
    both = {ax: (1 + np.exp(-1.5 * 2.0 ** d["glow"] * meets)) / 2 for ax, d in LEV.items()}      # two glows on one film add up to less than their sum
    for sd, ax in (((-1, 0), (1, 0)) if not drift else ((-1, 1), (1, 1), (-1, -1), (1, -1))):
        p = road.edge(0, rr.LAMP_Y, off=sd * rr.LAMP_X + ax * road.split / 2); d = np.gradient(p, axis=0); d /= np.hypot(d[:, 0], d[:, 1])[:, None] + 1e-9; nr = np.stack([-d[:, 1], d[:, 0]], 1); R = (LAMP_R * np.maximum(.55 * road.ppm, 1.7))[:, None]; lampP.append((p - nr * R, p + nr * R, R[:, 0], ax, np.clip(under(sd * rr.LAMP_X + ax * road.split / 2), 0, 1)))
    def room(c):
        top = c.max(1, keepdims=True); mix = .35 * (1 - np.clip((top - .65) / .30, 0, 1)); t = 1 - .85 * ((1 - mix) * c + mix * top); return np.maximum(t, np.maximum(np.clip((c - .65) / .30, 0, 1), np.clip((top - .65) / .30, 0, 1) * np.array([1.0, .80, .0])) * t.max(1, keepdims=True) * np.array([1.1, 1.0, 1.0]))
    lampP = [(A, B, R, ax, room(c), 1 - .85 * c) for A, B, R, ax, c in lampP]
    def lamps(a, b, only=None):
        op = mean(lampop, a, b); lp = step(mean(road.lpk, a, b) / .85, 32); kk = mean(kd, a, b)
        for z, (A, B, R, ax, room, bare) in enumerate(lampP):
            if mean(road.ppm, a, b) < 1.6:
                if z % 2:
                    continue
                A, B, R = (A + lampP[z + 1][0]) / 2, (B + lampP[z + 1][1]) / 2, R * 1.1
            if drift and ax < 0 and kk < .02:
                continue                                          # one trail until the car slides
            free, free0 = (lp * (1.0 if FILMED else np.round(q[a:b + 1].mean(0) * 20) / 20) * np.ones(3) for q in (room, bare)); Rm = mean(R, a, b); l = 0 if Rm > 15 else 1 if Rm > 7 else 2
            for nm in (("glow",) if only == "glow" else ("stop", "ember", "white", "hot")):
                le = ends(LEV[ax][nm], a, b)
                if max(le) > UNSEEN[nm]:
                    x0, y0, _, _ = at[f"{nm}{l}"]; u0, u1 = window(f"{nm}{l}", *le, LEV_LO, LEV_HI, LEV_PX); f.strip(A[[a, b]], B[[a, b]], (u0, y0, u1, y0 + LAMP_H[l]), 1.0, tint * free0 * (1.0 if FILMED else step(mean(both[ax], a, b), 12)) if nm == "glow" else free0 if nm == "hot" else free, op, tag="lamp", lim=at_lim[f"{nm}{l}"], stay=2.1)
    ends_in = lambda a, b: np.arange(math.ceil((s[a] - rr.STONE_GAP / 2) / rr.STONE_M), (s[b] - rr.STONE_GAP / 2) / rr.STONE_M) * rr.STONE_M + rr.STONE_GAP / 2
    # painter's order, oldest first, eight pieces at a time so that the layers alternate seldom; the near stones follow 18 m later, the lamps 42 m
    iw = il = ifar = idet = k0 = 0; marks = [j for j in np.nonzero(road.tel["upshift"])[0]]
    while k0 < len(seg):
        new = seg[k0:k0 + 8]; k0 += 8; last = k0 >= len(seg); edge = 1e9 if last else s[new[-1][1]] - 18; behind = edge if last else edge - 24
        while ifar < len(wallseg) and (last or s[wallseg[ifar][0]] < s[new[-1][1]] - .1):
            for q in ends_in(*wallseg[ifar]):
                end(q, False)
            wall(*wallseg[ifar], False); ifar += 1
        for q in new:
            light(*q)
        f.hold()
        while idet < len(detseg) and (last or detseg[idet][1] <= new[-1][1]):
            detail(*detseg[idet]); idet += 1
        f.flush()
        for q in new:
            burn(*q)
        for j in marks:
            if new[0][0] <= j < new[-1][1]:
                mark(j)
        while iw < len(wallseg) and s[wallseg[iw][1]] <= edge:
            for q in ends_in(*wallseg[iw]):
                end(q, True)
            wall(*wallseg[iw], True); iw += 1
        l0 = il
        while il < len(lampseg) and s[lampseg[il][1]] <= behind:
            il += 1
        f.hold()
        if tint is not None:
            for q in lampseg[l0:il]:
                lamps(*q, only="glow")
        for q in lampseg[l0:il]:
            lamps(*q)
        f.flush()
    return f, (len(seg), len(detseg), len(wallseg), len(lampseg), len(vseg))


if __name__ == "__main__":
    import r3_board as bd
    from PIL import Image
    out, view = sys.argv[2], sys.argv[3]
    src = open(__file__, encoding="utf-8").read(); key = hashlib.md5((src.split("class Film")[0] + open(rr.__file__, encoding="utf-8").read()).encode()).hexdigest()[:10]; pk = os.path.join(out, f"kit3_{key}.pkl"); t0 = time.time()
    at = pickle.load(open(pk, "rb")) if os.path.exists(pk) else bake()
    if not os.path.exists(pk):
        pickle.dump(at, open(pk, "wb")); Image.fromarray(at.png[:at.high]).save(os.path.join(out, "atlas3.png")); print("bake", round(time.time() - t0, 1), "s, atlas high", at.high, os.path.getsize(os.path.join(out, "atlas3.png")) // 1024, "KB", flush=True)
    V = bd.VIEWS[view]; W, H = V["env"][2:]; e = lambda x: (np.clip(bd.enc(x), 0, 1) * 255 + .5).astype(np.uint8)
    for tail in sys.argv[4:]:
        tl, _, more = tail.partition("+"); road = bd.make_road(V, tl); tint = bd.SHIFT / bd.SHIFT.max() if more else None; ref = os.path.join(out, f"board_{view}_{tail}.png")
        if not os.path.exists(ref):
            img, cov = road.render(W, H, ss=2, tint=tint, **({"tint_m": 120.0} if more else {})); Image.fromarray(e(img * (.60 if more == "limit" else 1))).save(ref)
        t1 = time.time(); f, ns = draw(road, at, W, H, tint, limiter=more == "limit", only=os.environ.get("ONLY", "").split(",") if os.environ.get("ONLY") else None)
        print(f"{view} {tail}: {time.time() - t1:.1f} s, pieces light/detail/wall/lamp/verge {ns}, {f.n} quads {f.by}, {f.pts} points, {f.paints} paints {f.pby}, {f.cost / 1e6:.2f} Mpx", flush=True)
        Image.fromarray(np.concatenate([np.asarray(Image.open(ref)), np.full((8, W, 3), 60, np.uint8), e(f.L)], 0)).save(os.path.join(out, f"kit3_{view}_{tail}.png"))
