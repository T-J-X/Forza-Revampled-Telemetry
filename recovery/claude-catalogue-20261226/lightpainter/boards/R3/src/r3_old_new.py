"""One sheet: board R3.3 above R3.4, the same three states at 1:1 on the black glass (MODERN.md: a passed board keeps its type until Lead Design has said yes to one picture, old above new)."""
import sys
from PIL import Image, ImageDraw, ImageFont
B = "D:/FH6/dashes/lightpainter/boards/R3/"; F = ImageFont.truetype("C:/Windows/Fonts/segoeui.ttf", 34)
view, w, h = {"cockpit": ("cockpit", 1440, 560), "hood": ("hood", 1760, 400), "compact": ("compact", 1200, 540)}[sys.argv[1]]
states = [("B_buildup", "build-up"), ("C_shift", "shift"), ("D_limiter", "limiter, lamp lit")]
g, top = 24, 64; im = Image.new("RGB", (2 * w + 3 * g, top + len(states) * (h + g)), (22, 23, 26)); d = ImageDraw.Draw(im)
d.text((g, 10), "R3.3 (before)", font=F, fill=(200, 200, 205)); d.text((w + 2 * g, 10), "R3.4 (new): the scale is a lens's focus ring, Manrope, mph in lower case, brighter TJX logo", font=F, fill=(200, 200, 205))
for i, (s, n) in enumerate(states):
    y = top + i * (h + g)
    im.paste(Image.open(f"{B}out33/frame/R3_{view}_{s}_env.png").convert("RGB"), (g, y)); im.paste(Image.open(f"{B}out34/frame/R3_{view}_{s}_env.png").convert("RGB"), (w + 2 * g, y))
im.save(f"{B}out34/OLD_NEW_{view}.png"); print(im.size)
