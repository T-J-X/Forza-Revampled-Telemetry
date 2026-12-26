"""Board r13's pictures at 1:1: every state of the pre-check, composed from v25's print and digits, the new plate and the new metal."""
import sys, time; from concurrent.futures import ProcessPoolExecutor
E14 = sys.argv[1]; exec(open(E14 + "/compose.py").read()); exec(open(E14 + "/lamp_img.py").read())
import cv2 as _cv; _b = _cv.imread(E14 + "/brim_50.png", _cv.IMREAD_UNCHANGED)[..., [2, 1, 0, 3]].astype(float) / 255.; BRS = (lin(_b[..., :3]) * _b[..., 3:], _b[..., 3:])
def brim(im, d, L=None, az=None):
    """The rendered brim (plate v23's lights) over the metal."""
    o = im.shape[0] // 2 - 110; im = im.copy(); w = im[o:o + 220, o:o + 220]; im[o:o + 220, o:o + 220] = w * (1 - BRS[1]) + BRS[0]; return im
R = W + "mockups/FaradayMandala/"; OR = hexc("#FF5A1F"); SHIFT_LVL = .9; WH = np.array([1.0, .97, .93])
def seq(path): return lin(np.asarray(Image.open(path).convert("RGB").crop((68, 48, 68 + FW, 48 + FH))) / 255.)
# name: (picture, rpm, throttle, plate weights (rest, braking, corner), metal colour, shift?, flat?)
P = dict(rest=("01_idle.png", 900, 0, (1, 0, 0), PAL, 0), build=("sequence/frame_13.png", 3007, 1.0, (1, 0, 0), PAL, 0), cruise=("02_mid_cruise.png", 5200, .42, None, PAL, 0), full=("sequence/frame_18.png", 4926, 1.0, (1, 0, 0), PAL, 0),
         drift=("04_drift_braking.png", 7100, .30, None, PAL, 0), shift=("h1_shift_held.png", 8500, 1.0, (1, 0, 0), OR, 1), lim_on=("sequence/frame_34.png", 8690, 0, (1, 0, 0), WH, 0), lim_off=("sequence/frame_31.png", 8690, 0, (1, 0, 0), WH, 0))
def bestw(F):
    """The plate mix of a frame, read off the hardware (the pods' frames), where no light of the dash falls."""
    m = (OLD[0][..., 3] > .9) & (np.abs(X) > 330) & ~WIN; best = None
    for i, j in ((0, 1), (0, 2), (1, 2)):
        for t in np.linspace(0, 1, 21):
            w = [0, 0, 0]; w[i] = 1 - t; w[j] += t; p = sum(w[k] * OLD[k][..., :3] for k in range(3)); e = np.abs(F - p)[m].mean()
            if best is None or e < best[0]: best = (e, tuple(w))
    return best
def one(a):
    nm, plates = a; f, rpm, thr, w, col, sh = P[nm]; F = (seq if "sequence" in f else frame)(R + f); e, w = bestw(F); pl = sum(w[k] * plates[k] for k in range(3)); d, im = metal_r13(rpm, thr, col=col, shift=bool(sh), lvl=SHIFT_LVL if sh else None); return nm, compose(F, pl, im, wts=w), w, e
if __name__ == "__main__":
    t0 = time.time(); src = sys.argv[2:5]; plates = [rgba(p) for p in src] if len(src) == 3 else OLD; out = {}
    with ProcessPoolExecutor(4) as ex:
        for nm, im, w, e in ex.map(one, [(k, plates) for k in P]): out[nm] = im; print("%-8s plate mix %s (error %.5f)" % (nm, np.round(w, 2), e), flush=True)
    np.savez_compressed(E14 + "/board13.npz", **{k: enc(np.clip(v, 0, 1)).astype(np.float32) for k, v in out.items()})
    s = np.zeros((4 * (FH + 8), 2 * (FW + 8), 3)); [s.__setitem__((slice((i // 2) * (FH + 8), (i // 2) * (FH + 8) + FH), slice((i % 2) * (FW + 8), (i % 2) * (FW + 8) + FW)), out[k]) for i, k in enumerate(P)]; save(s, E14 + "/board13.png", .6); print("%.0f s" % (time.time() - t0))
