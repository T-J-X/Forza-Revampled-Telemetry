"""Board r7 in real cockpits: the same layout at each car's scale, set on black glass that fills the
binnacle's opening. Frames: orch-scrim's sheets (D:/FH6/orchestrators/scrim/compact).
    python fit7.py <state png 1440x560> <out png> <car> [<state png> <out png> <car> ...]
"""
import sys
import numpy as np
from PIL import Image, ImageDraw, ImageFont
CUT, BAR = 92, 64      # rows of the sheet that hold its own caption, and our caption bar's height
NAMES = {"gtr": "GT-R R35", "subaru": "Subaru Legacy"}
def caption(im, car, s, note):
    """Cuts the sheet's caption rows away and puts our own numbers in a bar above the picture."""
    out = Image.new("RGB", (im.width, im.height-CUT+BAR), (0, 0, 0)); out.paste(im.crop((0, CUT, im.width, im.height)), (0, BAR))
    f = ImageFont.truetype("C:/Windows/Fonts/segoeui.ttf", 26); d = ImageDraw.Draw(out)
    d.text((24, BAR/2), "%s   scale %.3f   gear %.0f px   speed %.0f px   %s" % (NAMES[car], s, 184*s, 100*s, note), font=f, fill=(214, 214, 214), anchor="lm")
    return out
S = "D:/FH6/orchestrators/scrim/compact/"
# name: (sheet, crop box, upscale to 1:1, opening w, h, corner radius, centre in the 1600 x 960 crop)
CARS = {
 "gtr": (S+"gtr_box_1to1.png", (0, 0, 1600, 960), 1, 526, 237, 35, (800.5, 480)),
 "subaru": (S+"COMPACT_BOX_sheet.png", (0, 480, 800, 960), 2, 1265, 388, 70, (800.5, 571)),
}
dec = lambda v: np.where(v <= .04045, v/12.92, ((v+.055)/1.055)**2.4)
enc = lambda v: np.where(v <= .0031308, v*12.92, 1.055*np.clip(v, 0, None)**(1/2.4)-.055)
def place(state, car):
    sheet, crop, up, w, h, r, (cx, cy) = CARS[car]; mg = 0 if car == "gtr" else 24
    bg = Image.open(sheet).convert("RGB").crop(crop)
    if up != 1: bg = bg.resize((bg.width*up, bg.height*up), Image.BICUBIC)
    # the sheet's own caption and blue outline go under a clean strip and the glass
    d = ImageDraw.Draw(bg); s = min((w-mg)/1200, (h-mg)/540, .90)
    m = Image.new("L", (bg.width*4, bg.height*4), 0)
    g = 3 if car == "gtr" else 0
    dm = ImageDraw.Draw(m); dm.rounded_rectangle([4*(cx-w/2-g), 4*(cy-h/2-g), 4*(cx+w/2+g), 4*(cy+h/2+g)], 4*r, fill=255)
    if car == "subaru": dm.rounded_rectangle([4*(cx-w*.33), 4*(cy-h/2-16), 4*(cx+w*.33), 4*cy], 4*16, fill=255)   # the scrim over the factory dials' last rows
    m = m.resize(bg.size, Image.LANCZOS)
    a = np.asarray(m, np.float32)[..., None]/255; img = dec(np.asarray(bg, np.float32)/255); img = img*(1-a)
    src = dec(np.asarray(Image.open(state).convert("RGB"), np.float32)/255); W, H = int(round(1440*s)), int(round(560*s))
    small = np.stack([np.asarray(Image.fromarray(src[..., c].astype(np.float32)).resize((W, H), Image.LANCZOS)) for c in range(3)], -1)
    x0, y0 = int(round(cx-720*s)), int(round(cy-320*s))   # local (0, 0) sits on the opening's centre
    ys, xs = slice(max(0, y0), y0+H), slice(max(0, x0), x0+W)
    img[ys, xs] = img[ys, xs]+np.clip(small, 0, 1)*a[ys, xs]
    out = Image.fromarray((np.clip(enc(np.clip(img, 0, 1)), 0, 1)*255+.5).astype(np.uint8))
    return out, s
if __name__ == "__main__":
    q = sys.argv[1:]
    for i in range(0, len(q), 3):
        im, s = place(q[i], q[i+2]); caption(im, q[i+2], s, "floors 72 / 36   shown 1:1 at 4K").save(q[i+1]); print(q[i+2], "scale %.3f gear %.0f px speed %.0f px" % (s, 184*s, 100*s))
