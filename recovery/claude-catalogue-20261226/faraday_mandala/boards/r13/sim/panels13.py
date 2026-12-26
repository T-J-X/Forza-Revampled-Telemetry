"""The board's evidence panels: photograph beside our metal at equal cell size, the middle's edge A and B, the glance view, the lamp head, counts."""
import sys; from concurrent.futures import ProcessPoolExecutor
E14, OUT, PL = sys.argv[1], sys.argv[2], sys.argv[3]; exec(open(E14 + "/board13.py").read().split('if __name__')[0]); exec("def count" + open(E14 + "/count.py").read().split("def count")[1].split("if __name__")[0]); from scipy.ndimage import label, gaussian_filter
PG = "D:/FH6/dashes/faraday_mandala/research/references/kudrolli_gollub_1996_p06.png"
def fig(cx, cy, s, h=215):
    P = Image.open(PG).convert("L"); k = P.resize((int(P.width * s), int(P.height * s)), Image.LANCZOS); a = np.asarray(k).astype(float) / 255; x, y = int(cx * s), int(cy * s); return lin(a[y - h:y + h, x - h:x + h])[..., None] * np.ones(3) * .6
def pitch(a):
    """The pattern's cell size in px: the strongest ring of the spectrum."""
    v = a[..., :3].mean(-1); v = (v - gaussian_filter(v, 12)) * np.outer(np.hanning(v.shape[0]), np.hanning(v.shape[1])); f = np.abs(np.fft.fftshift(np.fft.fft2(v, (1024, 1024)))) ** 2; y, x = np.mgrid[:1024, :1024] - 512; r = np.hypot(x, y).astype(int); m = np.bincount(r.ravel(), f.ravel())[:400]; k = 14 + np.argmax(m[14:200]); return 1024 / k
def edge(kind):
    global PL
    plate = rgba(PL); F = frame(R + "02_mid_cruise.png"); d, im = metal_r13(5200, .42, brim_=kind == "B")
    if kind == "A": t = np.clip((d.r - 92) / 12, 0, 1); im = im * (t * t * (3 - 2 * t))[..., None]
    return compose(F, plate, im)
def job(k):
    if k in "AB": return k, edge(k)
    rpm, thr = {"sq": (3007, 1.0), "hx": (5200, .42), "hf": (5200, 1.0), "tw": (7100, .3)}[k]; return k, metal_r13(rpm, thr, brim_=False, wall_L=0.0)[1]
if __name__ == "__main__":
    import os; os.makedirs(OUT, exist_ok=True)
    with ProcessPoolExecutor(3) as ex: J = dict(ex.map(job, ["A", "B", "sq", "hx", "hf", "tw"]))
    pa, pb = pitch(fig(557, 430, 1.0, 180)), pitch(fig(400, 960, 1.0, 110)); h, q = 36.1, pitch(J["sq"]); print("cell size: photo 1a %.1f px, ours 5,200 %.1f; photo 1b %.1f px, ours 3,000 %.1f" % (pa, h, pb, q))
    A1, B1 = fig(557, 430, h / pa), fig(393, 950, q / pb); cr = lambda a: a[:430, :430] if a.shape[0] >= 430 else np.pad(a, ((5, 5), (5, 5), (0, 0)))[:430, :430]
    ring = lambda a: cr(a) ; save(np.concatenate([A1, np.zeros((430, 10, 3)), cr(J["hx"]), np.zeros((430, 10, 3)), cr(J["hf"])], 1), OUT + "/photo_hex.png"); save(np.concatenate([B1, np.zeros((430, 10, 3)), cr(J["sq"])], 1), OUT + "/photo_sq.png")
    c = lambda a: a[320 - 130:320 + 130, 700 - 215:700 + 215]; save(c(J["A"]), OUT + "/edge_A.png"); save(c(J["B"]), OUT + "/edge_B.png")
    for k in ("hx", "hf", "sq", "tw"): a = np.clip(J[k], 0, 1); s = a.shape[0]; print(k, count(a @ np.array([.2126, .7152, .0722]), s / 2 - .5, s / 2 - .5, 125, 190))
