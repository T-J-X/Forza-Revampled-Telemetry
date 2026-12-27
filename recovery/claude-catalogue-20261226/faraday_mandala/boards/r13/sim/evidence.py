import sys; sys.path.insert(0, sys.argv[1]); from opt3 import *
ph = Image.open("D:/FH6/dashes/faraday_mandala/research/references/kudrolli_gollub_1996_p06.png").convert("RGB").crop((289, 157, 829, 691)).resize((840, 831), Image.LANCZOS)
R2, R4, R3 = base("02_mid_cruise.png"), base("04_drift_braking.png"), base("h1_shift_held.png"); ring = dict(al=5, wd=4, so=1.5); box = dict(lo=5, pk=22, hi=40, L=.25); OR = hexc("#FF5A1F")
_, c = dish(R2, 5200, .42, 5200 / 8700, ring=ring, box=box); _, s = dish(R2, 3000, 1.0, 5200 / 8700, ring=ring, box=box); _, t = dish(R4, 7100, .30, 7100 / 8700, ring=ring, box=box, level=.7); _, o = dish(R3, 8500, 1.0, 8500 / 8700, col=OR, ring=ring, box=box, level=.4)
f = ImageFont.truetype("C:/Windows/Fonts/segoeui.ttf", 26); W = 840; img = Image.new("RGB", (3 * W, 2 * (W + 44)), (20, 20, 24)); dr = ImageDraw.Draw(img)
def put(i, j, im, txt):
    p = im if isinstance(im, Image.Image) else Image.fromarray((enc(im) * 255).round().astype(np.uint8)).resize((W, W), Image.LANCZOS); img.paste(p, (i * W, j * (W + 44) + 44)); dr.text((i * W + 10, j * (W + 44) + 5), txt, font=f, fill=(235, 235, 235))
put(0, 0, ph, "Laboratory photograph (Kudrolli and Gollub 1996, Fig. 1a): 60% of the light in one net"); put(1, 0, R2, "Our cruise render today (v25): 2%, in 109 loose pieces"); put(2, 0, c, "Computed: lamps at 5 degrees, a soft panel, line at the wall, brim: %d%%" % round(100 * count(lum(c), 209.5, 209.5, 125, 196)["big"]))
put(0, 1, s, "Computed: squares, 3,000 rpm, full throttle"); put(1, 1, t, "Computed: twelve-fold weave, 7,100 rpm, 30% throttle"); put(2, 1, o, "Computed: shift held (family orange)"); img.save(sys.argv[2])
