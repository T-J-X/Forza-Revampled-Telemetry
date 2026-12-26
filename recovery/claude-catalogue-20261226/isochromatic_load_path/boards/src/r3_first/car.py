# IsochromaticLoadPath r3 board: one closed silhouette, its signed distance and the four inner lines.
# Coordinates: 4K px relative to the cockpit anchor (1920, 1835), y down, nose up.
# Every mark sits inside the compact box: 1200 x 540, x -600..600, y -310..230, corners r 80.
import math, os
import cv2
import numpy as np

HERE = os.path.dirname(os.path.abspath(__file__))
EX0, EY0, EX1, EY1 = -720, -320, 720, 240
W, H = EX1 - EX0, EY1 - EY0
SS = 2            # composite grid
MS = 8            # mask grid (4 mask px per composite px)
PAD = 40          # px round the envelope, so that fillets never meet the picture's border

LE, TE = -256.0, -174.0          # wing: leading edge (the rpm scale), trailing edge
WALL = (7.5, 3.5)                # the sheet's cut wall in px: edges turned away from the driver, and what is added toward him
FACE_T, FACE_B = LE + 7.5, TE - 11.0   # the wing's face between its walls: the beam the fringes live in
SIDE = 8.3                       # wall of an edge that runs fore and aft
WX = 540.0                       # half span of the wing plate
RPM_X0, RPM_X1 = -478.0, 478.0   # 0 rpm and the limiter on the leading edge
SUPPORT = 31.0                   # trailing-edge support, px inside the puck
TYRE_F = (398.0, -142.0, 540.0, -2.0)
TYRE_R = (374.0, 42.0, 540.0, 204.0)
REAR_WING = (-305.0, 162.0, 305.0, 230.0)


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


NOSE_R = catmull_open([(0, -240), (8, -237), (13, -226), (18, -206), (24, -183), (31, -170), (47, -160), (78, -154)])
BODY_R = catmull_open([(0, -156), (78, -154), (136, -141), (174, -110), (189, -70), (193, -50)]) + \
    catmull_open([(198, -41), (246, -40), (290, -38)]) + catmull_open([(301, -36), (314, -25), (316, 4), (306, 36), (280, 62), (244, 80), (212, 94), (196, 116), (192, 166)])
HOOP = catmull_open([(170, 163), (170, 60), (169, -30), (159, -87), (128, -125), (76, -142), (0, -147), (-76, -142), (-128, -125), (-159, -87), (-169, -30), (-170, 60), (-170, 163)])


def blades():
    f = [(162, -112), (402, -84), (402, -64), (174, -68)]
    r = [(190, 98), (380, 107), (380, 126), (186, 133)]
    return both(f) + both(r)


def polys():
    wing = [rrect(-WX, LE, WX, TE, 7)] + both(rrect(540, -270, 556, -162, 6))
    nose = [sym(NOSE_R)]
    body = [sym(BODY_R)]
    tyres = both(rrect(*TYRE_F, 26)) + both(rrect(*TYRE_R, 28))
    rear = [rrect(*REAR_WING, 5)] + both(rrect(292, 153, 305, 230, 5))
    return wing, nose, body, tyres, rear


def _mask(ps):
    m = np.zeros(((H + 2 * PAD) * MS, (W + 2 * PAD) * MS), np.uint8)
    sh = 4
    for p in ps:
        q = np.array([[(x - EX0 + PAD) * MS - 0.5, (y - EY0 + PAD) * MS - 0.5] for x, y in p]) * (1 << sh)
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
    d = cv2.GaussianBlur(d, (0, 0), 1.4)
    p = PAD * MS
    d = d[p:-p, p:-p]
    return cv2.resize(d, (W * SS, H * SS), interpolation=cv2.INTER_AREA) / MS


def line_dist(pts):
    """distance in px to an open polyline, on the composite grid."""
    s = 4
    m = np.full((H * s, W * s), 255, np.uint8)
    q = np.array([[(x - EX0) * s - 0.5, (y - EY0) * s - 0.5] for x, y in pts]) * 16
    cv2.polylines(m, [np.round(q).astype(np.int32)], False, 0, 1, cv2.LINE_8, 4)
    d = cv2.GaussianBlur(_dt(m), (0, 0), 0.8)
    return cv2.resize(d, (W * SS, H * SS), interpolation=cv2.INTER_AREA) / s


def build(cache=os.path.join(os.environ.get("ISO_CACHE", HERE), "car.npz")):
    if os.path.exists(cache) and os.path.getmtime(cache) > os.path.getmtime(os.path.abspath(__file__)):
        z = np.load(cache)
        return {k: z[k] for k in z.files}
    wing, nose, body, tyres, rear = polys()
    a = _close(_mask(body + blades() + tyres + rear), 9.0)
    b = _close(_mask(wing + nose + body), 11.0)
    sil = cv2.bitwise_or(a, b)
    n_sil, _ = cv2.connectedComponents(sil)
    out = {"sil": sdf(sil).astype(np.float32)}
    out["wing"] = sdf(_mask([rrect(-WX, LE, WX, TE, 7)])).astype(np.float32)
    # inner lines: the nose where it lies over the wing, the tub, the rear wing's leading edge over the body
    nr = catmull_open([(0, -240), (8, -237), (13, -226), (18, -206), (24, -183), (30, -165), (37, -147)])
    out["nose"] = line_dist([(-x, y) for x, y in reversed(nr)] + nr).astype(np.float32)
    out["tub"] = line_dist(HOOP).astype(np.float32)
    out["rear"] = line_dist([(-300, 162), (300, 162)]).astype(np.float32)
    cnts, _ = cv2.findContours(sil, cv2.RETR_CCOMP, cv2.CHAIN_APPROX_NONE)
    out["meta"] = np.array([n_sil - 1, len(cnts)], np.float32)  # pieces, closed outlines
    c = max(cnts, key=len)[:, 0, :].astype(np.float32)[::16]
    out["outline"] = np.stack([(c[:, 0] + 0.5) / MS + EX0 - PAD, (c[:, 1] + 0.5) / MS + EY0 - PAD], -1)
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
