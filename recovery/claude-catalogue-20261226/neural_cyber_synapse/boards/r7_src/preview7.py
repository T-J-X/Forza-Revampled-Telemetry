"""Quick 2D look at cell7.json: silhouette only, for composition (scratch)."""
import json, sys, math
from PIL import Image, ImageDraw, ImageFont, ImageFilter
c = json.load(open(sys.argv[1])); S = 3
X0, Y0, W, H = -720, -320, 1440, 560
im = Image.new("L", (W*S, H*S), 0); d = ImageDraw.Draw(im)
T = lambda x, y: ((x-X0)*S, (y-Y0)*S)
def tube(f, v):
    P = f["pts"]
    for a, b in zip(P, P[1:]):
        n = max(2, int(math.dist(a[:2], b[:2])*S/2))
        for i in range(n+1):
            t = i/n; x, y = T(a[0]+(b[0]-a[0])*t, a[1]+(b[1]-a[1])*t); r = (a[3]+(b[3]-a[3])*t)*S
            d.ellipse((x-r, y-r, x+r, y+r), fill=v)
for s in c["spines"]:
    a, b = s["a"], s["b"]; d.line((*T(*a[:2]), *T(*b[:2])), fill=70, width=int(s["r"]*2*S)); x, y = T(*b[:2]); r = s["head"]*S; d.ellipse((x-r, y-r, x+r, y+r), fill=70)
for f in c["basal"]+c["axon"]+c["twigs"]: tube(f, 60)
for f in c["lets"]: tube(f, 80)
for f in c["fibres"]: tube(f, 150)
for e in c["ends"]: tube(e, 210)
# body outline
import grow7body as gb
poly = [T(*p) for p in gb.outline()]
d.polygon(poly, fill=38, outline=120)
f1 = ImageFont.truetype(sys.argv[3]+"/saira-condensed/SairaCondensed-ExtraBold.ttf", 10)
def text(s, path, cap, x, base, anchor, fill):
    f = ImageFont.truetype(path, 1000); b = f.getbbox("H", anchor="ls"); f = ImageFont.truetype(path, int(1000*cap*S/(-b[1])))
    d.text(T(x, base), s, font=f, anchor=anchor, fill=fill)
text("4", sys.argv[3]+"/saira-condensed/SairaCondensed-ExtraBold.ttf", 184, 0, 184, "ms", 255)
import glob
sf = glob.glob(sys.argv[3]+"/saira/*.ttf")[0]
text("147", sf, 100, 226, 100, "ls", 255)
im.resize((W, H), Image.LANCZOS).save(sys.argv[2])
