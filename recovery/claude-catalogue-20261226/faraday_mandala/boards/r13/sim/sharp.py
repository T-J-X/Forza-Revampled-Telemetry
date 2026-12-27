"""The squares' edge width against the ring's softness and the lamp picture's: 3,007 rpm at 42 and 100 %, and what it does to the hexagons."""
import sys; from concurrent.futures import ProcessPoolExecutor
E14 = "."; sys.argv = ["x", "."]; exec(open("compose.py").read()); exec(open("lamp_img.py").read()); from edge import edge; from scipy.ndimage import label, gaussian_filter; exec("def count" + open("count.py").read().split("def count")[1].split("if __name__")[0])
V = [(1.5, 1.0), (1.0, 1.0), (.7, .6), (.5, .4)]
def one(a):
    (so, ks), rpm, thr = a; global LAMP; RING["so"] = so; im0, sg, px, n = LAMP; LAMP = (im0, tuple(s * ks for s in sg), px, n) if ks != 1 else LAMP
    d, im = metal_r13(rpm, thr, brim_=False, wall_L=0.0); v = enc(np.clip(im, 0, 1)); s = v.shape[0]; yy, xx = np.mgrid[:s, :s] - (s - 1) / 2; r = np.hypot(xx, yy); m = (r > 104) & (r < 192)
    c = count(im @ np.array([.2126, .7152, .0722]), s / 2 - .5, s / 2 - .5, 125, 190); return a, edge(v, m)[0], c, v
if __name__ == "__main__":
    J = [(v, r, t) for r, t in ((3007, .42), (3007, 1.0), (5200, .42)) for v in V]; T = []
    with ProcessPoolExecutor(4) as ex:
        for a, e, c, v in ex.map(one, J): print("%4d rpm %3.0f%% ring soft %.1f lamp %.1f: edge %s net %.2f in %d, lit %.2f" % (a[1], a[2] * 100, a[0][0], a[0][1], e, c["big"], c["pieces"], c["lit"]), flush=True); T.append(v[:260, :260] if v.shape[0] >= 260 else v)
    s = np.concatenate([np.concatenate(T[i * 4:i * 4 + 4], 1) for i in range(3)], 0); Image.fromarray((np.clip(s, 0, 1) * 255).astype("uint8")).save("sharp.png"); print(s.shape)
