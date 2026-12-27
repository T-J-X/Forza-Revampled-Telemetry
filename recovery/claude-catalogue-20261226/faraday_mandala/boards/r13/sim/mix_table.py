"""Every light alone, measured and on one sheet: mix_table.py <E14> <a|b>"""
exec(open(__import__("sys").argv[1] + "/mix.py").read()); s = sys.argv[2]; L = cache(s); a = L["a"]; W = np.array([.2126, .7152, .0722])
print("set", s, "| light: lip inner, land, outer (ratio, dark..bright, where the bright spot is), pods p5/p50/p95, window p95, neck p50")
tiles = []
from PIL import ImageDraw, ImageFont; f = ImageFont.truetype("C:/Windows/Fonts/segoeui.ttf", 22)
for n in N:
    c = L[n]; Y = c @ W; g = .30 / max(np.percentile(Y[a > .5], 99.5), 1e-9); r = lambda q: "%5.1fx @%4d (%.3f)" % (ring(Y, *q)[0], ring(Y, *q)[3], ring(Y, *q)[2]); q = lambda m: "/".join("%.4f" % v for v in np.percentile(Y[m], [5, 50, 95]))
    print("%-9s in %s land %s out %s band %s | pod L %s R %s | win %.4f %.4f neck %.4f %.4f" % (n, r((203.5, 206)), r((208.3, 212)), r((212.5, 215.8)), r((223, 237)), q(FR["L"]), q(FR["R"]), np.percentile(Y[WN["L"]], 95), np.percentile(Y[WN["R"]], 95), np.median(Y[NK["L"]]), np.median(Y[NK["R"]])))
    im = Image.fromarray((enc(np.clip(c * g, 0, 1)) * 255).round().astype(np.uint8)).resize((700, 280), Image.LANCZOS); d = ImageDraw.Draw(im); d.text((8, 4), "%s  x%.1f" % (n, g), font=f, fill=(255, 210, 120)); tiles.append(im)
cols = 3; rows = -(-len(tiles) // cols); S = Image.new("RGB", (cols * 704, rows * 284), (25, 25, 25))
for i, t in enumerate(tiles): S.paste(t, (i % cols * 704, i // cols * 284))
S.save(sys.argv[1] + "/lights_%s.png" % s); print(S.size)
