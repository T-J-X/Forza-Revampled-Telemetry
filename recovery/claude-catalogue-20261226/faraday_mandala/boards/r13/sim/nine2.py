"""The nine cases of the gate (three patterns x 10/42/100% throttle) with board r13's final constants: picture, net count, light."""
import sys, time; exec(open(sys.argv[1] + "/compose.py").read()); exec(open(sys.argv[1] + "/count.py").read().split('if __name__')[0].split("def lum(")[0]); 
src = open(sys.argv[1] + "/count.py").read(); exec("def count" + src.split("def count")[1].split("if __name__")[0]); from scipy.ndimage import label, gaussian_filter
def Yof(im): return im @ np.array([.2126, .7152, .0722])
exec(open(sys.argv[1] + "/lamp_img.py").read()); t0 = time.time(); rows = []; tiles = []
for rpm, nm in ((3000, "squares"), (5200, "hexagons"), (7100, "twelve")):
    for thr in (.10, .42, 1.0):
        d, im = metal_r13(rpm, thr); s = im.shape[0]; c = count(Yof(np.clip(im, 0, 1)), s / 2 - .5, s / 2 - .5, 125, 190); Yq = Yof(np.clip(im, 0, 1))[(d.r > 98) & (d.r < 196)]
        print("%-9s %5d %4.0f%%  net %.2f in %3d  lit %.2f  p5 %.4f p50 %.4f p95 %.3f p99 %.3f mean %.4f" % (nm, rpm, thr * 100, c["big"], c["pieces"], c["lit"], c["p5"], c["p50"], c["p95"], c["p99"], Yq.mean()), flush=True)
        tiles.append(np.clip(im, 0, 1))
S = tiles[0].shape[0]; sheet = np.zeros((3 * S + 20, 3 * S + 20, 3))
for k, t in enumerate(tiles): r, c = divmod(k, 3); sheet[r * (S + 10):r * (S + 10) + S, c * (S + 10):c * (S + 10) + S] = t
save(sheet, sys.argv[1] + "/nine2.png"); print("%.0f s" % (time.time() - t0), S)
