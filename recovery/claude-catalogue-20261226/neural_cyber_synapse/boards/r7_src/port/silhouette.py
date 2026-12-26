"""Outline picture of a grown cell, two side by side (scratch): python silhouette.py out.png grow_a body_a grow_b body_b"""
import sys, math
import numpy as np
from PIL import Image, ImageDraw
GEAR=(172,98,'N'); Z=2; X0,Y0,W,H=-720,-320,1440,560
def pic(gf, bf):
    g={}; b={}; exec(open(gf).read(), g); exec(open(bf).read(), b); c=g["grow"](370037); S=3
    im=Image.new("L",(W*S,H*S),0); d=ImageDraw.Draw(im)
    def tube(pts, v):
        for a,q in zip(pts,pts[1:]):
            n=max(1,int(math.dist(a[:2],q[:2])*S/2))
            for k in range(n+1):
                t=k/n; x=(a[0]+(q[0]-a[0])*t-X0)*S; y=(a[1]+(q[1]-a[1])*t-Y0)*S; r=(a[3]+(q[3]-a[3])*t)*S; d.ellipse((x-r,y-r,x+r,y+r),fill=v)
    for f in c["lets"]: tube(f["pts"],110)
    for f in c["twigs"]+c["basal"]+c["axon"]: tube(f["pts"],170)
    for f in c["fibres"][1:]: tube(f["pts"],215)
    for e in c["ends"]: tube(e["pts"],255)
    ys=[y/4 for y in range(-112*4,214*4)]; L=[((b["axis"](y)-b["half_width"](y,True)-X0)*S,(y-Y0)*S) for y in ys]; R=[((b["axis"](y)+b["half_width"](y,False)-X0)*S,(y-Y0)*S) for y in ys]
    d.polygon(L+R[::-1],fill=200)
    for (ax,ay,ra),(bx,by,rb) in b["ROOTS"]: tube([(ax,ay,0,ra),(bx,by,0,rb)],200)
    from PIL import ImageFont
    ft=ImageFont.truetype(r"C:/Users/Terry/Documents/FOV and Dash digtal clusters/.claude/worktrees/dash-neural-cyber-synapse-914124/assets/fonts/saira-condensed/SairaCondensed-ExtraBold.ttf", 100)
    cap,cy,ch=GEAR; t=ft.getbbox("H",anchor="ls"); ft=ft.font_variant(size=int(100*cap*S/(t[3]-t[1]))); d.text(((0-X0)*S,(cy+cap/2-Y0)*S),ch,font=ft,fill=20,anchor="ms"); print(ch,[round(v/S) for v in ft.getbbox(ch,anchor="ms")])
    return im.resize((W,H),Image.BOX)
a=[pic(sys.argv[i],sys.argv[i+1]) for i in range(2,len(sys.argv),2)]
s=Image.new("L",(W,len(a)*(H+10)),40)
for i,m in enumerate(a): s.paste(m,(0,i*(H+10)))
s.save(sys.argv[1]); print(s.size)
