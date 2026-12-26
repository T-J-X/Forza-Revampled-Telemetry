import os
from PIL import Image, ImageDraw, ImageFont
D = r"D:\FH6\dashes\abyssal_shear_bloom\boards\r2"
FONT = r"C:/Users/Terry/Documents/FOV and Dash digtal clusters/assets/fonts/exo-2/Exo2[wght].ttf"
def f(w, s):
    x = ImageFont.truetype(FONT, s); x.set_variation_by_axes([w]); return x
names = [('s01_idle', '01 idle · 900 rpm, N, 0 mph: tentacle lit to idle, cell black'),
         ('s02_mid_cruise', '02 cruise · 4,300 rpm, 30% throttle: wall layers to the meniscus, cell black'),
         ('s03a_buildup', '03a build-up · 7,950 rpm (0.91 x shift): wall jets climb the membrane toward the shift mark'),
         ('s03b_shift', '03b shift · 8,780 rpm >= shift 8,730: jets wrap the gear to the red zone, steady; gear takes the hot tint'),
         ('s03c_limiter_on', '03c limiter, strobe on · jets collide at the pole, two steady eddies; pole photophore lit (10 Hz)'),
         ('s03d_limiter_off', '03d limiter, strobe off · photophore at 18%, never dark; eddies stay'),
         ('s04_drift_brake', '04 drift + brake · 6,100 rpm: RL, RR, FR slip tear Lamb-Oseen vortex pairs from their membrane ports')]
W, Hh, M = 1440, 560, 40
cols = 2
rows = 4
sheet = Image.new('RGB', (cols * W + (cols + 1) * M, 200 + rows * (Hh + 70) + 40), (6, 8, 12))
d = ImageDraw.Draw(sheet)
d.text((M, 40), "AbyssalShearBloom · board r2 · P1 (R0 request)", font=f(700, 56), fill=(230, 238, 248))
d.text((M, 118), "One tentacle, one cell (Noctiluca scintillans). Light = k·max(shear − shear0, 0)^2 only: Poiseuille wall layers, Coanda wall jets on the membrane, Lamb-Oseen shear annuli. 1:1 crops of the 1440 x 560 envelope at the cockpit anchor (1920, 1835); 2021 911 GT3, limiter 9,000, shift 97%.", font=f(400, 22), fill=(150, 162, 178))
for i, (n, cap) in enumerate(names):
    x = M + (i % cols) * (W + M); y = 200 + (i // cols) * (Hh + 70)
    d.text((x, y), cap, font=f(500, 24), fill=(170, 182, 198))
    im = Image.open(os.path.join(D, n + '_env.png'))
    sheet.paste(im, (x, y + 40))
    d.rectangle((x - 1, y + 39, x + W, y + 40 + Hh), outline=(28, 34, 44))
# bottom-right panel: thumbnails at 240 px and the r1 it replaces
x = M + W + M; y = 200 + 3 * (Hh + 70)
d.text((x, y), "240 px thumbnails (sibling check) and r1 (rejected: Gt7HoodPro wings + lens)", font=f(500, 24), fill=(170, 182, 198))
ty = y + 50
for j, n in enumerate(['s02_mid_cruise', 's03b_shift', 's04_drift_brake']):
    t = Image.open(os.path.join(D, n + '_env.png')).resize((240, 93), Image.LANCZOS)
    sheet.paste(t, (x + j * 270, ty))
r1 = Image.open(r"D:\FH6\dashes\abyssal_shear_bloom\boards\r1_02_mid_cruise.png")
r1t = r1.resize((240, int(240 * r1.height / r1.width)), Image.LANCZOS)
sheet.paste(r1t, (x + 3 * 270 + 40, ty))
d.text((x + 3 * 270 + 40, ty + r1t.height + 6), "r1 (out)", font=f(500, 18), fill=(120, 128, 140))
# notes
notes = [
 "Rev limiter is the form (RL1): rpm front runs the tentacle's walls 0 to 0.75·shift, then the wall jets",
 "  climb the cell membrane round the gear: build-up 0.75 to 1.0 shift, shift mark at 145°, red zone",
 "  shift to limiter on the last 35° to the pole, limiter mark at the pole (RL15). Shift: steady, brightest,",
 "  jets wrap the gear + gear hot tint (RL11, RL20). Limiter: jets collide to two steady eddies (shape, RL19);",
 "  only the 30 px pole photophore strobes 10 Hz, 2 Hz breath in reduced flash (RL13, RL14).",
 "No lens, no bead row, no wings: gear and speed float in the cell's zero-shear core, which is why they read.",
 "Dropped from the brief: 13 lozenges at y −296 (RL1), gull-wing channels, the 900 x 80 lagoon (the cell is it).",
 "Static: glass walls 1 px rims, numerals #6F7D8C (0.20), printed red zone dark until shift (RL18).",
]
for k, line in enumerate(notes):
    d.text((x, ty + 200 + k * 32), line, font=f(400, 21), fill=(150, 162, 178))
out = os.path.join(D, 'AbyssalShearBloom_board_r2_P1.png')
sheet.save(out)
print(out, sheet.size)
