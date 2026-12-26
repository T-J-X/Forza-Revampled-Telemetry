"""The dash in other driver colours (scratch): python hues.py <plates> <fonts> <out.png>"""
import sys, os, numpy as np
os.environ["PLATE_SCALE"] = "1"
from PIL import Image, ImageDraw, ImageFont
argv = sys.argv; sys.argv = ["x"]; sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import sim7 as s
folder, fonts, out = argv[1:4]; P = s.b7.Plates(folder, os.path.join(s.here, "..", "look3", "cell7.json"), 1); hz = s.tissue(); font = ImageFont.truetype(os.path.join(fonts, "chakra-petch/ChakraPetch-Bold.ttf"), 26); lg = Image.open(os.path.join(fonts, "..", "logos", "porsche_dial.png")).convert("RGBA")
C = [("FACTORY  #00EDCD", 0x00EDCD), ("AMBER  #FFB000", 0xFFB000), ("RED  #FF2020", 0xFF2020), ("DEEP BLUE  #1030FF", 0x1030FF)]
L = [(t, s.light(P, **a), a, v) for t, a, v in (("BUILD-UP", dict(x=3.5), "88"), ("SHIFT", dict(x=5, look="shift"), "112"), ("LIMITER", dict(x=5, look="limiter"), "117"))]
q = (118, 14, 1322, 560); w, h = q[2]-q[0], q[3]-q[1]; sheet = Image.new("RGB", (3*w+40, 4*(h+46)+10)); d = ImageDraw.Draw(sheet)
for r, (name, c) in enumerate(C):
    p = s.c7.dec(np.array([(c >> 16) & 255, (c >> 8) & 255, c & 255])/255.0); s.c7.P_LIN = p
    for k, (t, (hue, hot), a, v) in enumerate(L):
        img = s.picture(P, hue, hot, hz, 1.0 if a.get("look") == "limiter" else 0); y = img@s.LUM if hasattr(s, "LUM") else img@s.c7.LUM
        lit = y[(hue > .35)]; dim = P.p["cell_rest_0"][..., 0]; print("%-20s %-9s lit tree: median %.2f  p90 %.2f" % (name, t, np.median(lit), np.percentile(lit, 90)))
        img = s.labels(P, img, dict(gear="4", speed=v, trace=s.c7.STATES["3_near_shift"]["trace"], live=[1, 0, 1]), fonts, lg)
        x0, y0 = k*(w+20), r*(h+46)+10; sheet.paste(s.c7.to8(img).crop(q), (x0, y0+36)); d.text((x0+10, y0), name+"   "+t, font=font, fill=(225, 225, 225))
sheet.save(out); print(sheet.size)
