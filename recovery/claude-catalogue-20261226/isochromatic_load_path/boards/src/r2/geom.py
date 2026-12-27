# IsochromaticLoadPath r2 board: car plan geometry (scratch tool, not in the repo).
# Coordinates are 4K px relative to the cockpit anchor (1920, 1835), y down, nose up.
# Envelope: x -720..720, y -320..240.
import json, math

ANCHOR = (1920.0, 1835.0)
ENV = (-720.0, -320.0, 720.0, 240.0)


def catmull(pts, n=10):
    """Closed Catmull-Rom spline through pts, n samples per segment."""
    out = []
    m = len(pts)
    for i in range(m):
        p0, p1, p2, p3 = pts[(i - 1) % m], pts[i], pts[(i + 1) % m], pts[(i + 2) % m]
        for k in range(n):
            t = k / n
            t2, t3 = t * t, t * t * t
            x = 0.5 * ((2 * p1[0]) + (-p0[0] + p2[0]) * t + (2 * p0[0] - 5 * p1[0] + 4 * p2[0] - p3[0]) * t2 + (-p0[0] + 3 * p1[0] - 3 * p2[0] + p3[0]) * t3)
            y = 0.5 * ((2 * p1[1]) + (-p0[1] + p2[1]) * t + (2 * p0[1] - 5 * p1[1] + 4 * p2[1] - p3[1]) * t2 + (-p0[1] + 3 * p1[1] - 3 * p2[1] + p3[1]) * t3)
            out.append((x, y))
    return out


def rrect(x0, y0, x1, y1, r, n=8):
    r = min(r, (x1 - x0) / 2, (y1 - y0) / 2)
    pts = []
    for cx, cy, a0 in ((x1 - r, y0 + r, -90), (x1 - r, y1 - r, 0), (x0 + r, y1 - r, 90), (x0 + r, y0 + r, 180)):
        for k in range(n + 1):
            a = math.radians(a0 + 90 * k / n)
            pts.append((cx + r * math.cos(a), cy + r * math.sin(a)))
    return pts


def bar(p, q, w):
    dx, dy = q[0] - p[0], q[1] - p[1]
    L = math.hypot(dx, dy)
    nx, ny = -dy / L * w / 2, dx / L * w / 2
    return [(p[0] + nx, p[1] + ny), (q[0] + nx, q[1] + ny), (q[0] - nx, q[1] - ny), (p[0] - nx, p[1] - ny)]


def ellipse(cx, cy, rx, ry, n=40):
    return [(cx + rx * math.cos(2 * math.pi * k / n), cy + ry * math.sin(2 * math.pi * k / n)) for k in range(n)]


def mirror(pts):
    return [(-x, y) for x, y in reversed(pts)]


# Front wing: the tach. Leading edge y = -288 (the puck rides it), main plane chord 82 px.
WING_X = 540.0
WING_LE = -288.0
WING_TE = -206.0
FLAP = (-520.0, -198.0, 520.0, -170.0)

TYRE_F = (410.0, -160.0, 528.0, -22.0)
TYRE_R = (400.0, 58.0, 538.0, 228.0)

# name, z order (higher = on top), outer polygon, holes, role
def parts():
    P = []
    P.append(("wing_main", 1, rrect(-WING_X, WING_LE, WING_X, WING_TE, 8), [], "wing"))
    P.append(("wing_flap", 1, rrect(*FLAP, 10), [], "flap"))
    for s in (-1, 1):
        x0, x1 = sorted((s * 540.0, s * 556.0))
        P.append((f"endplate_f{'l' if s < 0 else 'r'}", 2, rrect(x0, -298.0, x1, -164.0, 4), [], "frame"))
    nose_r = [(0, -268), (22, -262), (32, -238), (40, -206), (52, -186), (64, -176)]
    nose = nose_r + mirror(nose_r)[:-1]
    P.append(("nose", 3, catmull(nose, 8), [], "frame"))
    tub_r = [(0, -182), (70, -178), (104, -160), (128, -120), (134, -40), (130, 50), (120, 96)]
    tub = tub_r + mirror(tub_r)[:-1]
    hole_r = [(0, -152), (66, -144), (100, -110), (108, -30), (102, 50), (74, 80)]
    hole = hole_r + mirror(hole_r)[:-1]
    P.append(("tub", 2, catmull(tub, 8), [catmull(hole, 8)], "frame"))
    P.append(("halo_pylon", 4, bar((0, -184), (0, -150), 9), [], "frame"))
    for s in (-1, 1):
        side = [(132, -62), (196, -72), (262, -68), (290, -52), (298, 0), (292, 50), (272, 96), (222, 128), (166, 146), (134, 140)]
        side = [(s * x, y) for x, y in side]
        if s < 0:
            side = list(reversed(side))
        P.append((f"sidepod_{'l' if s < 0 else 'r'}", 1, catmull(side, 8), [], "frame"))
        # inlet mouth on the sidepod's leading face
        P.append((f"inlet_{'l' if s < 0 else 'r'}", 2, rrect(*sorted((s * 150, s * 278)), -104, -90, 6) if False else rrect(min(s * 150, s * 278), -76, max(s * 150, s * 278), -62, 6), [], "frame"))
    cover_r = [(120, 92), (118, 150), (108, 192), (80, 212), (36, 220)]
    cover = cover_r + mirror(cover_r)
    P.append(("engine_cover", 2, catmull(cover, 8), [], "frame"))
    P.append(("rear_wing", 3, rrect(-236, 208, 236, 238, 6), [], "frame"))
    for s in (-1, 1):
        x0, x1 = sorted((s * 236.0, s * 248.0))
        P.append((f"endplate_r{'l' if s < 0 else 'r'}", 4, rrect(x0, 198, x1, 240, 3), [], "frame"))
    for s, nm in ((-1, "l"), (1, "r")):
        fx0, fx1 = sorted((s * TYRE_F[0], s * TYRE_F[2]))
        rx0, rx1 = sorted((s * TYRE_R[0], s * TYRE_R[2]))
        P.append((f"tyre_f{nm}", 2, rrect(fx0, TYRE_F[1], fx1, TYRE_F[3], 16), [], "tyre"))
        P.append((f"tyre_r{nm}", 2, rrect(rx0, TYRE_R[1], rx1, TYRE_R[3], 18), [], "tyre"))
        # front wishbones (upper and lower legs meet at the upright) and the push rod
        P.append((f"arm_fa{nm}", 1, bar((s * 128, -148), (s * 410, -96), 6), [], "frame"))
        P.append((f"arm_fb{nm}", 1, bar((s * 130, -86), (s * 410, -84), 6), [], "frame"))
        P.append((f"arm_fc{nm}", 1, bar((s * 126, -126), (s * 410, -112), 4), [], "frame"))
        # rear wishbones
        P.append((f"arm_ra{nm}", 1, bar((s * 116, 160), (s * 400, 132), 6), [], "frame"))
        P.append((f"arm_rb{nm}", 1, bar((s * 110, 192), (s * 400, 152), 6), [], "frame"))
    return P


# Contact loads: point on the outline, unit direction into the material (before the tilt psi).
LOADS = {
    "fl": ((-TYRE_F[2], (TYRE_F[1] + TYRE_F[3]) / 2), (1.0, 0.0), "tyre_fl"),
    "fr": ((TYRE_F[2], (TYRE_F[1] + TYRE_F[3]) / 2), (-1.0, 0.0), "tyre_fr"),
    "rl": ((-TYRE_R[2], (TYRE_R[1] + TYRE_R[3]) / 2), (1.0, 0.0), "tyre_rl"),
    "rr": ((TYRE_R[2], (TYRE_R[1] + TYRE_R[3]) / 2), (-1.0, 0.0), "tyre_rr"),
}

CELLS = 13
CELL_W, CELL_H = 54.0, 14.0


def cell_centres():
    x0, y0, x1, y1 = FLAP
    pitch = (x1 - x0 - 24) / CELLS
    return [(x0 + 12 + pitch * (i + 0.5), (y0 + y1) / 2) for i in range(CELLS)]


if __name__ == "__main__":
    out = {"anchor": ANCHOR, "env": ENV, "parts": [
        {"name": n, "z": z, "outer": o, "holes": h, "role": r} for n, z, o, h, r in parts()],
        "cells": [{"c": c, "w": CELL_W, "h": CELL_H} for c in cell_centres()]}
    import sys
    path = sys.argv[1] if len(sys.argv) > 1 else "geom.json"
    with open(path, "w", encoding="utf-8") as f:
        json.dump(out, f)
    print("wrote", path, len(out["parts"]), "parts")
