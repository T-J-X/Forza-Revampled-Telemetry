"""Measures the five "send it back" lines of the dash's AGENTS.md on the board's own road (linear light, white at 1).
python r3_legs.py <repo> <view> <pull|drift|flat> [ss]"""
import sys, os
import numpy as np
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import r3_board as bd, r3_road as rr
Y = rr.Y709


def runs(m):
    d = np.flatnonzero(np.diff(np.concatenate([[0], m.astype(int), [0]]))); return d.reshape(-1, 2)


def measure(road, w, h, ss=1, say=print):
    img, cov = road.render(w, h, ss=ss, lamps=False); g = road.last; n = len(road.s); back = road.s[-1] - road.s
    if ss > 1:
        k = lambda a: a[ss // 2::ss, ss // 2::ss]; gid, gt, gv = k(g.id), k(g.t), k(g.v)
    else:
        gid, gt, gv = g.id, g.t, g.v
    lum = img @ Y; m = (gid == rr.ROAD) & (np.abs(gv) < .9); t = gt[m]; q = gv[m]; L = lum[m]; C = img[m]
    out = []
    for name, sel in (("towards", road.toward > .8), ("away", road.toward < .2)):
        for a, b in runs(sel & (road.fade > .5)):
            p = (t >= a) & (t < b)
            if b - a < 15 or p.sum() < 120:
                continue
            free = p & (np.interp(t, np.arange(n), road.glow) < .05)
            out.append((back[a], back[b - 1], name, float(np.median(L[p])), float(np.median(L[free])) if free.sum() > 60 else float("nan"), int(p.sum())))
    out.sort()
    for q0 in out:
        say(f"  {q0[2]:8s} {q0[1]:6.0f} to {q0[0]:6.0f} m behind: median {q0[3]:.3f}, unbraked {q0[4]:.3f}  ({q0[5]} px)")
    bk = np.interp(t, np.arange(n), back); quiet = np.interp(t, np.arange(n), road.glow) < .05
    for a, b in zip(out[:-1], out[1:]):      # two legs side by side: the 200 m of each that lie next to the bend between them
        if a[2] != b[2]:
            x = (bk <= a[0]) & (bk > a[0] - 200) & (bk >= a[1]) & (np.interp(t, np.arange(n), road.toward) > .8 if a[2] == "towards" else np.interp(t, np.arange(n), road.toward) < .2)
            y = (bk >= b[1]) & (bk < b[1] + 200) & (bk <= b[0]) & (np.interp(t, np.arange(n), road.toward) > .8 if b[2] == "towards" else np.interp(t, np.arange(n), road.toward) < .2)
            m1, m2, u1, u2 = (float(np.median(L[k])) if k.sum() > 40 else float("nan") for k in (x, y, x & quiet, y & quiet)); r = lambda p, q: max(p, q) / max(min(p, q), 1e-4)
            say(f"  neighbours {a[2]} {a[1]:.0f}-{a[0]:.0f} / {b[2]} {b[1]:.0f}-{b[0]:.0f}, 200 m at the bend: {m1:.3f} / {m2:.3f} = {r(m1, m2):.1f} times; unbraked {u1:.3f} / {u2:.3f} = {r(u1, u2):.1f}")
    # the level along the trail, middle of the lane, by distance behind the car
    lane = np.abs(q * np.interp(t, np.arange(n), road.hw)) < 1.6
    say("  lane by 50 m behind the car: " + " ".join(f"{np.median(L[lane & (bk >= d) & (bk < d + 50)]):.2f}" for d in range(0, 600, 50) if (lane & (bk >= d) & (bk < d + 50)).sum() > 30))
    # the outside of the tight bends against the inside
    kap = road.kap
    for a, b in runs((np.abs(kap) > 1 / 24) & (road.fade > .5)):
        p = (t >= a) & (t < b); sg = np.sign(np.interp(t, np.arange(n), kap))
        inn, ot = p & (q * sg > .62), p & (q * sg < -.62)
        if inn.sum() > 40 and ot.sum() > 40:
            say(f"  bend {back[b - 1]:.0f} to {back[a]:.0f} m, radius {1 / np.abs(kap[a:b]).max():.0f} m: outer edge {np.median(L[ot]):.3f}, inner {np.median(L[inn]):.3f} = {np.median(L[ot]) / max(np.median(L[inn]), 1e-4):.1f} times")
    # braked against unbraked on the same leg and side of the road
    gl = np.interp(t, np.arange(n), road.glow)
    for a, b in runs((road.glow > .5) & (road.fade > .5)):
        p = (t >= a) & (t < b) & (gl > .5); near = (((t >= a - 45) & (t < a - 12)) | ((t >= b + 12) & (t < b + 45))) & (gl < .05)
        if p.sum() > 60:
            c = np.median(C[p], 0); say(f"  braked {back[b - 1]:.0f} to {back[a]:.0f} m: {np.median(L[p]):.3f}, beside it {np.median(L[near]) if near.sum() > 40 else float('nan'):.3f}; colour {np.round(c, 3)}, green/red {c[1] / c[0]:.2f}, blue/green {c[2] / c[1]:.2f}")
    on = m & (cov > .5); say(f"  lit road without the lamp lines: median {np.median(lum[on]):.3f}, burnt out (over .90) {100 * (lum[on] > .90).mean():.1f} %")
    return img


if __name__ == "__main__":
    V = bd.VIEWS[sys.argv[2]]
    for tail in sys.argv[3].split(","):
        print(sys.argv[2], tail, flush=True); measure(bd.make_road(V, tail), V["env"][2], V["env"][3], int(sys.argv[4]) if len(sys.argv) > 4 else 1)
