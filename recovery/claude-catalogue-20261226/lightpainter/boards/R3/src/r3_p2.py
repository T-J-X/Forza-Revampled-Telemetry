"""P2 sheet: the photo, the board before and after this round. python r3_p2.py"""
from PIL import Image, ImageDraw, ImageFont
D = "D:/FH6/dashes/lightpainter/"; B = D + "boards/R3/"; G = (150, 153, 160)
f = lambda n: ImageFont.truetype("C:/Windows/Fonts/segoeui.ttf", n)
ph = Image.open(D + "references/R01_stelvio_night_trail_imaggeo16977.webp").convert("RGB"); w, h = ph.size
W = 2 * 1440 + 3 * 40; im = Image.new("RGB", (W, 60 + 3 * (560 + 60) + 700), (16, 17, 19)); d = ImageDraw.Draw(im)
def put(p, x, y, cap, size=None):
    q = p if isinstance(p, Image.Image) else Image.open(p).convert("RGB")
    if size: q = q.resize(size, Image.LANCZOS)
    im.paste(q, (x, y)); d.text((x, y - 40), cap, font=f(26), fill=G)
y = 60
c = ph.crop((0, int(h * .22), w, int(h * .22) + int(w * 560 / 1440))); put(c, 40, y, "Photo: Stelvio pass at night, one car, long exposure (imaggeo 16977)", (1440, 560))
put(B + "out/R3_cockpit_C_shift_env.png", 1520, y, "New: shift held"); y += 620
put(B + "out_R31/R3_cockpit_A_rest_env.png", 40, y, "Before: every leg the same light"); put(B + "out/R3_cockpit_A_rest_env.png", 1520, y, "New: bright towards the lens, dark away from it, braking adds red light"); y += 620
put(B + "out_R31/R3_cockpit_E_drift_env.png", 40, y, "Before: slide"); put(B + "out/R3_cockpit_E_drift_env.png", 1520, y, "New: slide, tail lines dim amber, label SLIP 31° · ×6"); y += 620
put(B + "out/R3_hood_E_drift_env.png", 40, y, "New: hood view, slide", (1440, 327)); put(B + "out/R3_compact_E_drift_env.png", 1520, y, "New: compact layout, slide", (1200, 540))
im.crop((0, 0, W, y + 560)).save(B + "R3_2_P2_sheet.png"); print(im.size, y)
