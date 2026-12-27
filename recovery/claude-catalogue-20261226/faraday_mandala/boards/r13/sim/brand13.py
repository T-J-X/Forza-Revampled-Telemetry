"""Board r13, colours: the cruise picture for three brands whose colour is free, and the guard's rule. The metal has the same light on every car."""
import sys, time; from concurrent.futures import ProcessPoolExecutor
E14 = sys.argv[1]; exec(open(E14 + "/board13.py").read().split('if __name__')[0])
WHT = np.array([1., 1., 1.])
def at_light(c, Y):
    """The brand's colour at light `Y`: brighter in its own hue as far as the screen goes, then lifted towards white."""
    k = min(Y / lum(c), 1 / c.max()); c = c * k; y = lum(c); return c if y >= Y - 1e-6 else c + (WHT - c) * (Y - y) / (1 - y)
BR = dict(BMW_M=("#0066B1", .42), LAMBORGHINI=("#76FF03", .62), MERCEDES_AMG=("#00A19B", .42), MERCEDES_BENZ=("#002B49", .42))
def bone(a):
    nm, plates = a; h, Y = BR[nm]; col = at_light(hexc(h), Y); F = frame(R + "02_mid_cruise.png"); d, im = metal_r13(5200, .42, col=col); return nm, compose(F, plates[0], im, recolor=at_light(hexc(h), .62)), col
if __name__ == "__main__":
    src = sys.argv[2:5]; plates = [rgba(p) for p in src] if len(src) == 3 else OLD; out = {}
    with ProcessPoolExecutor(4) as ex:
        for nm, im, col in ex.map(bone, [(k, plates) for k in BR]): out[nm] = im; print(nm, "light %.2f" % lum(col), np.round(enc(col) * 255).astype(int))
    np.savez_compressed(E14 + "/brand13.npz", **{k: enc(np.clip(v, 0, 1)).astype(np.float32) for k, v in out.items()})
    s = np.zeros((2 * (FH + 8), 2 * (FW + 8), 3)); [s.__setitem__((slice((i // 2) * (FH + 8), (i // 2) * (FH + 8) + FH), slice((i % 2) * (FW + 8), (i % 2) * (FW + 8) + FW)), out[k]) for i, k in enumerate(BR)]; save(s, E14 + "/brand13.png", .5)
