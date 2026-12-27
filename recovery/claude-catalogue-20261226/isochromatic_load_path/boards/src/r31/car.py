# IsochromaticLoadPath r3.1 board, two layouts (ISO_LAYOUT=full|compact): one closed silhouette, the two wing plates and the inner lines.
# Coordinates: 4K px relative to the cockpit anchor (1920, 1835), y down, nose up.
# Every mark sits inside the compact box: 1200 x 540, x -600..600, y -310..230, corners r 80.
import math, os
import cv2
import numpy as np

HERE = os.path.dirname(os.path.abspath(__file__))
EX0, EY0, EX1, EY1 = -720, -320, 720, 240
W, H = EX1 - EX0, EY1 - EY0
SS = 2            # composite grid
MS = 6            # mask grid (3 mask px per composite px)
PAD = 40          # px round the envelope, so that fillets never meet the picture's border

COMPACT = os.environ.get("ISO_LAYOUT", "full") == "compact"      # its own drawing: everything read is 42 px or more
LE, TE = (-248.0, -168.0) if COMPACT else (-256.0, -174.0)          # wing: leading edge (the rpm scale), trailing edge
WALL = (7.5, 2.0)                # the sheet's cut wall in px: edges turned away from the driver, and what is added toward him
FACE_T, FACE_B = LE + WALL[0], TE - sum(WALL)   # the wing's face between its walls: the beam the fringes live in
SIDE = 8.3                       # wall of an edge that runs fore and aft
WX = 524.0                       # half span of the wing plate; its face runs from -516 to 516
RPM_X0, RPM_X1 = -516.0, 516.0   # 0 rpm and the limiter: the two ends of the wing's face
SUPPORT = 31.0                   # trailing-edge support, px inside the puck
TYRE_F = (398.0, -142.0, 540.0, -2.0)
TYRE_R = (374.0, 37.0, 540.0, 199.0)
REAR_WING = (-340.0, 153.0, 340.0, 230.0) if COMPACT else (-305.0, 156.0, 305.0, 230.0)


def catmull_open(pts, n=14):
    P = [pts[0]] + list(pts) + [pts[-1]]
    out = []
    for i in range(1, len(P) - 2):
        p0, p1, p2, p3 = map(np.asarray, P[i - 1:i + 3])
        for t in np.linspace(0, 1, n, endpoint=False):
            out.append(tuple(0.5 * (2 * p1 + (p2 - p0) * t + (2 * p0 - 5 * p1 + 4 * p2 - p3) * t * t + (3 * p1 - p0 - 3 * p2 + p3) * t ** 3)))
    out.append(tuple(pts[-1]))
    return out


def rrect(x0, y0, x1, y1, r, n=14):
    pts = []
    for cx, cy, a0 in ((x1 - r, y0 + r, -90), (x1 - r, y1 - r, 0), (x0 + r, y1 - r, 90), (x0 + r, y0 + r, 180)):
        for k in range(n + 1):
            a = math.radians(a0 + 90 * k / n)
            pts.append((cx + r * math.cos(a), cy + r * math.sin(a)))
    return pts


def both(right):
    return [right, [(-x, y) for x, y in right]]


def sym(right):
    """closed outline from its right half (top to bottom)."""
    return list(right) + [(-x, y) for x, y in reversed(right)]


NOSE_R = [(0, -210), (33, -210), (33, -178), (38, -164), (54, -152), (70, -140)]
TUB_R = catmull_open([(0, -157), (92, -155), (160, -142), (206, -112), (225, -74), (231, -30), (239, 40), (247, 100), (248, 168)] if COMPACT else
                     [(0, -157), (84, -155), (146, -142), (188, -112), (207, -74), (213, -30), (221, 40), (229, 100), (230, 168)])
TUB_END = 250.0 if COMPACT else 232.0        # the tub's half width where it runs under the rear wing
WIDE = 205.0 / 187.0 if COMPACT else 1.0     # the compact's hoop: 42 px MPH and three digits need 18 px more on each side
FLOOR = catmull_open([(140, -27), (200, -29), (262, -30), (308, -26), (331, -14), (339, 9), (340, 40), (344, 74), (352, 104)]) + [(352, 112), (140, 112)]
POD_R = catmull_open([(291, -24), (300, -8), (300, 14), (287, 42), (258, 66), (232, 88), (231, 112), (229, 136)])     # coke-bottle: it runs into the body's own edge
HOOP = catmull_open([(x * WIDE, y) for x, y in [(187, 170), (187, 60), (186, -30), (175, -88), (141, -126), (84, -143), (0, -148), (-84, -143), (-141, -126), (-175, -88), (-186, -30), (-187, 60), (-187, 170)]])
BLADE_F = catmull_open([(92, -155), (128, -150), (167, -138.5), (214, -121.5), (272, -109.5), (402, -95)] if COMPACT else
                       [(84, -155), (118, -150), (154, -138), (200, -121), (264, -109), (402, -95)]) + [(402, -54), (150, -61)]
BLADE_R = [(150, 78), (380, 91), (380, 133), (150, 131)]
WING = [rrect(-WX, LE, WX, TE, 5)] + both(rrect(516, LE - (4 if COMPACT else 8), 540, TE + (6 if COMPACT else 12), 6))
REAR = [rrect(*REAR_WING, 5)] + ([] if COMPACT else both(rrect(REAR_WING[2] - 13, REAR_WING[1] - 5, REAR_WING[2], REAR_WING[3], 5)))


HX0 = -60           # the car is symmetric: masks hold its right half and a little more, sdf() mirrors it


def _mask(ps):
    m = np.zeros(((H + 2 * PAD) * MS, (EX1 + PAD - HX0) * MS), np.uint8)
    sh = 4
    for p in ps:
        q = np.array([[(x - HX0) * MS - 0.5, (y - EY0 + PAD) * MS - 0.5] for x, y in p]) * (1 << sh)
        cv2.fillPoly(m, [np.round(q).astype(np.int32)], 255, lineType=cv2.LINE_8, shift=sh)
    return m


def _dt(m):
    return cv2.distanceTransform(m, cv2.DIST_L2, cv2.DIST_MASK_PRECISE)


def _close(m, r):
    """fillet every concave corner with radius r (what a cutter of that radius leaves)."""
    grown = (_dt(255 - m) <= r * MS).astype(np.uint8) * 255
    return (_dt(grown) > r * MS).astype(np.uint8) * 255


def sdf(m):
    """signed distance in px on the composite grid, positive inside."""
    d = _dt(m) - _dt(255 - m)
    d = cv2.GaussianBlur(d, (0, 0), 3.0)      # half a px: takes the raster's steps out of shallow edges
    p = PAD * MS
    d = d[p:-p, -HX0 * MS:-p]
    d = cv2.resize(d, (EX1 * SS, H * SS), interpolation=cv2.INTER_AREA) / MS
    return np.concatenate([d[:, ::-1], d], 1)


def line_dist(pts):
    """distance in px to an open polyline, on the composite grid."""
    s = 4
    m = np.full((H * s, W * s), 255, np.uint8)
    q = np.array([[(x - EX0) * s - 0.5, (y - EY0) * s - 0.5] for x, y in pts]) * 16
    cv2.polylines(m, [np.round(q).astype(np.int32)], False, 0, 1, cv2.LINE_8, 4)
    d = cv2.GaussianBlur(_dt(m), (0, 0), 0.8)
    return cv2.resize(d, (W * SS, H * SS), interpolation=cv2.INTER_AREA) / s


def build(cache=os.path.join(os.environ.get("ISO_CACHE", HERE), "car_compact.npz" if COMPACT else "car.npz")):
    if os.path.exists(cache) and os.path.getmtime(cache) > os.path.getmtime(os.path.abspath(__file__)):
        z = np.load(cache)
        return {k: z[k] for k in z.files}
    tub, tf, tr = [sym(TUB_R)], both(rrect(*TYRE_F, 26)), both(rrect(*TYRE_R, 28))
    # every joint gets the fillet a cutter of that radius leaves; one after the other, so that no gap closes
    sil = np.zeros(((H + 2 * PAD) * MS, (EX1 + PAD - HX0) * MS), np.uint8)
    for ps, r in ((tub + both(BLADE_F) + tf, 16.0), (tub + both(BLADE_R) + tr, 13.0), (tub + both(FLOOR), 14.0), (WING + [sym(NOSE_R)] + tub, 14.0), (tub + REAR, 9.0)):
        sil = cv2.bitwise_or(sil, _close(_mask(ps), r))
    sil = _close(sil, 8.0)
    n_sil, _ = cv2.connectedComponents(sil)
    out = {"sil": sdf(sil).astype(np.float32)}
    # the two wings are plates of their own: their edges also run where the body passes under them
    out["wing"] = sdf(_mask([rrect(-WX, LE, WX, TE, 5)])).astype(np.float32)
    out["rear"] = sdf(_close(_mask(REAR), 6.0)).astype(np.float32)
    out["tub"] = line_dist(HOOP).astype(np.float32)
    m = np.zeros((H * SS, W * SS), np.uint8)
    cv2.fillPoly(m, [np.round(np.array([[(px - EX0) * SS - .5, (py - EY0) * SS - .5] for px, py in HOOP]) * 16).astype(np.int32)], 1, cv2.LINE_8, 4)
    out["hoop_in"] = m.astype(np.float32)          # inside the hoop: the held part, behind the gear and the speed
    out["pod"] = np.minimum(line_dist(POD_R), line_dist([(-x, y) for x, y in POD_R])).astype(np.float32)
    h = sil[:, -HX0 * MS:]
    cnts, _ = cv2.findContours(np.concatenate([h[:, ::-1], h], 1), cv2.RETR_CCOMP, cv2.CHAIN_APPROX_NONE)
    out["meta"] = np.array([n_sil - 1, len(cnts)], np.float32)  # pieces, closed outlines
    k = max(cnts, key=len)[:, 0, :].astype(np.float32)[::16]
    out["outline"] = np.stack([(k[:, 0] + 0.5) / MS - EX1 - PAD, (k[:, 1] + 0.5) / MS + EY0 - PAD], -1)
    np.savez(cache, **out)
    return out


def rpm_x(rpm, limiter):
    return RPM_X0 + (RPM_X1 - RPM_X0) * max(0.0, min(1.0, rpm / limiter))


if __name__ == "__main__":
    import time
    t = time.time()
    c = build()
    print("pieces, closed outlines:", c["meta"], "outline points", len(c["outline"]), f"{time.time() - t:.1f}s")
    x, y = c["outline"].T
    print("extent x", x.min(), x.max(), "y", y.min(), y.max())
