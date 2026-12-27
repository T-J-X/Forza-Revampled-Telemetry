# each part of the board at 1:1 and at 4 times the size, a detail of TJX's film render at the same enlargement, and a place for the code's picture
from PIL import Image, ImageDraw, ImageFont
E = '%USERPROFILE%/AppData/Local/Temp/claude/s/290414211165/scratchpad/r26b/out/env/R26_'; T = 'D:/FH6/dashes/geodesic_well/boards/R2_round2/R2.6/'
FILM = Image.open('D:/SimDash-Tourbillon-v004-Q01/PM/material-pairs/cc15r/arch-r98/al-0900.png').convert('RGBA'); FILM = Image.alpha_composite(Image.new('RGBA', FILM.size, (0, 0, 0, 255)), FILM).convert('RGB')
W, H, Z = 150, 84, 4
ROWS = [('Steel hoop, lit glass tube, clip', 'C_A_rest_cruise', (610, 330), (1620, 464)), ('Steel hoop, unlit tube, end of the light', 'C_A_rest_cruise', (800, 218), (2060, 650)), ('Ball on the sheet', 'C_A_rest_cruise', (608, 245), (1800, 594)), ('Ball at the shift point', 'C_C_shift_steady', (635, 262), (1800, 439)), ('Lens, dark', 'C_A_rest_cruise', (632, 176), (1615, 577)), ('Lens, lit', 'C_D1_limiter_on', (640, 176), (1797, 241))]
f = ImageFont.truetype('C:/Windows/Fonts/segoeui.ttf', 20); cw = [W, W * Z, W * Z, W * Z]; g = 12
o = Image.new('RGB', (sum(cw) + 5 * g, 34 + len(ROWS) * (H * Z + 40)), (28, 29, 33)); d = ImageDraw.Draw(o); x = g
for t, w in zip(['1:1', 'The board, 4 times the size', "TJX's film render, 4 times the size", 'The code (later)'], cw): d.text((x, 4), t, font=f, fill=(210, 212, 218)); x += w + g
for i, (name, fr, (a, b), (p, q)) in enumerate(ROWS):
    y = 34 + i * (H * Z + 40); d.text((g, y + 2), name, font=f, fill=(150, 152, 160)); y += 30
    c = Image.open(E + fr + '.png').convert('RGB').crop((a, b, a + W, b + H)); m = FILM.crop((p, q, p + W, q + H)); big = lambda im: im.resize((W * Z, H * Z), Image.LANCZOS)
    x = g; o.paste(c, (x, y)); x += W + g; o.paste(big(c), (x, y)); x += W * Z + g; o.paste(big(m), (x, y)); x += W * Z + g; d.rectangle((x, y, x + W * Z - 1, y + H * Z - 1), outline=(80, 82, 90))
o.save(T + 'P2_R26_evidence.png'); print(o.size)
