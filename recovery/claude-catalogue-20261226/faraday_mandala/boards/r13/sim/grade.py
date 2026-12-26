"""Grades the look test: gain in linear light, then the recipe's roll-off (knee .12, ceiling .35). Sheet of the ring's top left and the left pod at 1:1."""
import sys, numpy as np; from PIL import Image, ImageDraw
D = "D:/FH6/dashes/faraday_mandala/renders/2026-12-22_look-plate-v23/"
def lin(a): return np.where(a <= .04045, a / 12.92, ((a + .055) / 1.055) ** 2.4)
def enc(a): a = np.clip(a, 0, 1); return np.where(a <= .0031308, a * 12.92, 1.055 * a ** (1 / 2.4) - .055)
def load(p):
    import cv2; a = cv2.imread(str(p), cv2.IMREAD_UNCHANGED); a = a[..., [2, 1, 0, 3]].astype(np.float32) / (65535. if a.dtype == np.uint16 else 255.); return np.concatenate([lin(a[..., :3]) * a[..., 3:], a[..., 3:]], -1)
def grade(p, g=2.6, knee=.12, cap=.35):
    c = p[..., :3] * g; Y = c @ np.array([.2126, .7152, .0722]); s = cap - knee; r = np.where(Y > knee, knee + s * (1 - np.exp(-(Y - knee) / s)), Y); return np.concatenate([c * (r / np.maximum(Y, 1e-9))[..., None], p[..., 3:]], -1)
if __name__ == "__main__":
    g = float(sys.argv[2]) if len(sys.argv) > 2 else 2.6; names = ["a/beauty_%d" % i for i in range(6)] + ["b/beauty_0", "b/beauty_1"]
    old = load("C:/Users/Terry/Documents/fh6-worktrees/slot-3-faraday/assets/clusters/faraday_mandala/hardware_0.png"); S = Image.new("RGB", (3 * 520, 3 * 340), (25, 25, 25))
    for k, n in enumerate(["old"] + names):
        p = old if n == "old" else grade(load(D + n + ".png"), g); Y = (p[..., :3] @ [.2126, .7152, .0722])[p[..., 3] > .5]; im = Image.fromarray((enc(p[..., :3]) * 255).round().astype(np.uint8)).crop((60, 60, 570, 390)); ImageDraw.Draw(im).text((6, 4), "%s  mean %.3f p95 %.3f max %.2f" % (n, Y.mean(), np.percentile(Y, 95), Y.max()), fill=(230, 230, 230)); S.paste(im, ((k % 3) * 520, (k // 3) * 340))
    S.save(sys.argv[1]); print(S.size)
