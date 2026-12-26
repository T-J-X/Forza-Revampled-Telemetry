"""The frame at 5x: ref_03 (1.74 photo px per board px) above ours, at the same places."""
import sys, numpy as np
from PIL import Image, ImageDraw, ImageFont
f=ImageFont.truetype('C:/Windows/Fonts/segoeui.ttf',18); a=Image.open('r6/p3/ref03.png'); ours=sys.argv[1] if len(sys.argv)>1 else 'r6/p3/mfm_trim.png'; Z=5; k=1.74
o=Image.open(ours).convert('RGBA'); A=np.asarray(o).astype(float)/255; h,w=A.shape[0]//2*2,A.shape[1]//2*2; rgb=np.dstack([A[...,:3]*A[...,3:],A[...,3:]])[:h,:w].reshape(h//2,2,w//2,2,4).mean((1,3)); o=Image.fromarray((rgb[...,:3]*255+.5).clip(0,255).astype(np.uint8)); ow,oh=o.size
#   name, photo centre, ours centre (from the plate's corner)
B=[('top left',(95,120),(6+30,6+30)),('left',(75,330),(6+22,oh/2)),('bottom left',(75,510),(6+26,oh-6-26)),('bottom',(420,528),(ow*.45,oh-6-14)),('bottom right',(820,505),(ow-6-26,oh-6-26)),('right',(818,300),(ow-6-22,oh/2)),('top right',(780,95),(ow-6-28,6+28)),('top',(420,82),(ow*.45,6+14))]
s=44; W=Image.new('RGB',(4*(s*Z+8)+8,4*(s*Z+8)+60),(34,34,36)); d=ImageDraw.Draw(W)
for i,(n,p,q) in enumerate(B):
    x=8+(i%4)*(s*Z+8); y=26+(i//4)*(2*(s*Z+8)+26); r=s*k/2; W.paste(a.crop((int(p[0]-r),int(p[1]-r),int(p[0]+r),int(p[1]+r))).resize((s*Z,s*Z),Image.LANCZOS),(x,y)); W.paste(o.crop((int(q[0]-s/2),int(q[1]-s/2),int(q[0]+s/2),int(q[1]+s/2))).resize((s*Z,s*Z),Image.LANCZOS),(x,y+s*Z+4)); d.text((x+2,y-24),n,font=f,fill=(235,235,235)); d.text((x+4,y+2),'Real',font=f,fill=(255,210,120)); d.text((x+4,y+s*Z+6),'Ours',font=f,fill=(255,210,120))
W.save('r6/p3_frame.png'); print(W.size)
