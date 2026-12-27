"""The eight rigs of the look test on black, straight-alpha PNGs, at half size with their numbers."""
import glob, sys, numpy as np; from PIL import Image, ImageDraw
D = "D:/FH6/dashes/faraday_mandala/renders/2026-12-22_look-plate-v24/"; P = sorted(glob.glob(D + "a/beauty_*.png")) + sorted(glob.glob(D + "b/beauty_*.png")); out = []
for p in P:
    a = np.asarray(Image.open(p)).astype(float); a /= 65535. if a.max() > 255 else 255.; rgb = a[..., :3] * a[..., 3:] if a.shape[2] == 4 else a[..., :3]
    lin = np.where(rgb <= .04045, rgb / 12.92, ((rgb + .055) / 1.055) ** 2.4); Y = lin @ [.2126, .7152, .0722]; m = a[..., 3] > .5 if a.shape[2] == 4 else Y > 0; print(p[-16:], a.shape, "mean %.4f p95 %.3f max %.3f" % (Y[m].mean(), np.percentile(Y[m], 95), Y.max()))
    im = Image.fromarray((np.clip(rgb, 0, 1) * 255).astype(np.uint8)).resize((770, 308), Image.LANCZOS); ImageDraw.Draw(im).text((8, 6), p[-18:-4], fill=(230, 230, 230)); out.append(im)
s = Image.new("RGB", (1550, 314 * ((len(out) + 1) // 2)), (25, 25, 25)); [s.paste(i, ((k % 2) * 780, (k // 2) * 314)) for k, i in enumerate(out)]; s.save(sys.argv[1])
