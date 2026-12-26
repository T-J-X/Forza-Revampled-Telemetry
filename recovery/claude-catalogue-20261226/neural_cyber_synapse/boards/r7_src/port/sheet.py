import sys, os
from PIL import Image, ImageDraw, ImageFont
pre, fonts, out, title = sys.argv[1:5]
f = ImageFont.truetype(fonts+"/saira/Saira[wdth,wght].ttf", 26); g = ImageFont.truetype(fonts+"/saira/Saira[wdth,wght].ttf", 20)
names = [("1_rest", "rest"), ("2_build_up", "build-up"), ("3_near_shift", "near the shift"), ("4_shift", "shift, steady"), ("5_limiter_on", "limiter, lit half"), ("6_limiter_off", "limiter, dark half")]
W, H = 960, 373; s = Image.new("RGB", (2*W+20, 70+3*(H+44)), 0); d = ImageDraw.Draw(s); d.text((20, 18), title, font=f, fill=(235, 235, 235))
for i, (n, t) in enumerate(names):
    im = Image.open("%s_%s.png" % (pre, n)).resize((W, H), Image.LANCZOS); x, y = (W+20)*(i % 2), 70+(H+44)*(i//2); s.paste(im, (x, y+34)); d.text((x+20, y+4), t, font=g, fill=(150, 150, 150))
s.save(out)
