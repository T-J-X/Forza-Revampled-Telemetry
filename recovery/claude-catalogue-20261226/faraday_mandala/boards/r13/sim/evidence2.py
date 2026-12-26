import sys; sys.path.insert(0, sys.argv[1]); from design import *
ph = Image.open("D:/FH6/dashes/faraday_mandala/research/references/kudrolli_gollub_1996_p06.png").convert("RGB").crop((289, 157, 829, 691)).resize((840, 831), Image.LANCZOS)
R2, R4, R3 = base("02_mid_cruise.png"), base("04_drift_braking.png"), base("h1_shift_held.png"); W = 840; f = ImageFont.truetype("C:/Windows/Fonts/segoeui.ttf", 25)
_, c = scene(R2, 5200, .42); _, w = scene(R2, 5200, 1.0); _, s = scene(R2, 3000, .42, frac=5200 / 8700); _, t = scene(R4, 7100, .42); _, o = scene(R3, 8500, 1.0, col=hexc("#FF5A1F"), shift=True)
n = lambda im: count(lum(im), 209.5, 209.5, 125, 196); cells = [(ph, "Laboratory photo (Kudrolli, Gollub 1996): 60% in one net"), (R2, "Our cruise render today, v25: %d%%, %d loose pieces" % (100 * n(R2)["big"], n(R2)["pieces"])), (c, "Computed, cruise 5,200 rpm, 42%% throttle: %d%%" % round(100 * n(c)["big"])), (w, "Computed, 5,200 rpm, full throttle"), (s, "Computed, squares at 3,000 rpm, 42% throttle"), (t, "Computed, twelve-fold at 7,100 rpm, 42% throttle"), ]
img = Image.new("RGB", (3 * W, 2 * (W + 44)), (20, 20, 24)); dr = ImageDraw.Draw(img)
for i, (im, tx) in enumerate(cells):
    p = im if isinstance(im, Image.Image) else Image.fromarray((enc(im) * 255).round().astype(np.uint8)).resize((W, W), Image.LANCZOS); x, y = i % 3 * W, i // 3 * (W + 44); img.paste(p, (x, y + 44)); dr.text((x + 10, y + 6), tx, font=f, fill=(235, 235, 235)); print(tx)
img.save(sys.argv[2])
