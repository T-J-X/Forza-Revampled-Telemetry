import sys; sys.path.insert(0, sys.argv[1]); import opt2, opt3; from opt3 import *
def sm(x): x = np.clip(x, 0, 1); return x * x * (3 - 2 * x)
def panel2(d, az, c=16.0, rh=8.0, half=52.0, L=.3, core=(17.0, 6.0, 34.0), floor=.12, er=4.0, ea=16.0):
    """The large soft panel: a window rh either side of c degrees off the axis and `half` either side of the key's azimuth, soft at its edges, its light gathered round a core."""
    th = np.degrees(np.arccos(np.clip(d.R[..., 2], -1, 1))); a = np.degrees((np.arctan2(d.R[..., 1], d.R[..., 0]) - az + np.pi) % (2 * np.pi) - np.pi)
    win = sm((rh - np.abs(th - c)) / er) * sm((half - np.abs(a)) / ea); g = floor + (1 - floor) * np.exp(-((th - core[0]) / core[1]) ** 2 - (a / core[2]) ** 2); return (L * win * g)[..., None] * np.array([.97, 1.0, 1.04])
opt2.softbox = lambda d, az, **k: panel2(d, az, **k)
if __name__ == "__main__":
    R2, R4 = base("02_mid_cruise.png"), base("04_drift_braking.png"); ring = dict(al=5, wd=4, so=1.5); rows = []
    boxes = [("8..24, L .3", dict()), ("6..26 core 18, L .45", dict(c=16, rh=10, half=60, L=.45, core=(18, 7, 32), floor=.06)), ("6..30 core 21, L .6", dict(c=18, rh=12, half=65, L=.6, core=(21, 7, 30), floor=.04))]
    for nm, bx in boxes:
        row = []
        for t, R, a, kw in [("squares 3,000 WOT", R2, (3000, 1.0, 5200 / 8700), {}), ("hexagons 5,200, 42%", R2, (5200, .42, 5200 / 8700), {}), ("hexagons 5,200 WOT", R2, (5200, 1.0, 5200 / 8700), {}), ("twelve 7,100 WOT", R4, (7100, 1.0, 7100 / 8700), dict(level=.7))]:
            d, im = dish(R, *a, ring=ring, box=bx, **kw); print("%-24s %-22s %s" % (nm, t, st(im))); row.append((t + "; " + nm, im))
        rows.append(row)
    show(rows, sys.argv[1] + "/opt4.png", 2)
    im = Image.open(sys.argv[1] + "/opt4.png"); im.resize((im.width * 2 // 3, im.height * 2 // 3), Image.LANCZOS).save(sys.argv[1] + "/opt4_s.png")
