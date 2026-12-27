"""Our cell beside the two real ones at one body width (scratch): python cells.py <out.png> grow body [grow body ...]"""
import sys, math, numpy as np
from PIL import Image, ImageDraw, ImageFont
import importlib.util as u
R="D:/FH6/dashes/neural_cyber_synapse/references/"; W=267
def ref(path, c, body, turn, box):
    im=Image.open(R+path).convert("RGB"); r=int(max(box)*1.6*body/W); im=im.crop((c[0]-r,c[1]-r,c[0]+r,c[1]+r)); im=im.resize((int(im.width*W/body),)*2,Image.LANCZOS).rotate(turn,Image.BICUBIC); m=im.width//2; return im.crop((m-box[0],m-box[1],m+box[0],m+box[2]))
def ours(gf,bf,box):
    g={}; b={}; exec(open(gf).read(),g); exec(open(bf).read(),b); c=g["grow"](370037); S=3; X0,Y0=-box[0],100-box[1]; w,h=2*box[0],box[1]+box[2]
    im=Image.new("RGB",(w*S,h*S),(6,6,8)); d=ImageDraw.Draw(im)
    def tube(pts,v):
        for a,q in zip(pts,pts[1:]):
            n=max(1,int(math.dist(a[:2],q[:2])*S/2))
            for k in range(n+1):
                t=k/n; x=(a[0]+(q[0]-a[0])*t-X0)*S; y=(a[1]+(q[1]-a[1])*t-Y0)*S; r=(a[3]+(q[3]-a[3])*t)*S; d.ellipse((x-r,y-r,x+r,y+r),fill=v)
    G=(170,200,210)
    for f in c["lets"]: tube(f["pts"],(80,95,100))
    for f in c["twigs"]+c["basal"]+c["axon"]: tube(f["pts"],G)
    for f in c["fibres"][1:]: tube(f["pts"],G)
    for e in c["ends"]: tube(e["pts"],G)
    ys=[y/4 for y in range(-112*4,214*4)]
    d.polygon([((b["axis"](y)-b["half_width"](y,True)-X0)*S,(y-Y0)*S) for y in ys]+[((b["axis"](y)+b["half_width"](y,False)-X0)*S,(y-Y0)*S) for y in ys[::-1]],fill=G)
    for (ax,ay,ra),(bx,by,rb) in b["ROOTS"]: tube([(ax,ay,0,ra),(bx,by,0,rb)],G)
    f1=[f for f in c["fibres"] if f["level"]==1][0]; r=f1["pts"][-1][3]; bw=max(b["half_width"](y,True)+b["half_width"](y,False) for y in ys); print(gf,"trunk %.1f of %.0f = %.3f"%(2*r,bw,2*r/bw),"tips %.1f"%(2*[f for f in c["fibres"] if f["level"]==5][0]["pts"][-1][3]))
    return im.resize((w,h),Image.BOX)
box=(330,430,210)
pics=[("real: GFP, mouse cortex",ref("ref_gfp_pyramidal_mouse_cortex.png",(233,203),24,-28,box)),("real: Golgi stain, hippocampus",ref("ref_golgi_pyramidal_hippocampal_40x.jpg",(int((872-479)*1344/1100),int(352*1344/1100)),66,127,box))]
for i in range(2,len(sys.argv),2): pics.append(("ours: "+sys.argv[i][:-3],ours(sys.argv[i],sys.argv[i+1],box)))
w,h=pics[0][1].size; s=Image.new("RGB",(len(pics)*(w+8),h+34),(40,40,44)); d=ImageDraw.Draw(s); F=ImageFont.truetype("C:/Windows/Fonts/segoeui.ttf",20)
for i,(t,im) in enumerate(pics): s.paste(im,(i*(w+8),34)); d.text((i*(w+8)+8,4),t,font=F,fill=(230,230,230))
s.save(sys.argv[1]); print(s.size)
