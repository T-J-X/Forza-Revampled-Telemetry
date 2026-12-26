import re,sys
import numpy as np
from PIL import Image, ImageDraw
S='C:/Users/Terry/AppData/Local/Temp/claude/s/754234284025/scratchpad/'
src=open('C:/Users/Terry/Documents/FOV and Dash digtal clusters/.claude/worktrees/admiring-cray-fd889f/tools/asset-forge/src/recipes/bugatti_tourbillon.rs',encoding='utf-8').read()
def arr(n): 
    b=src[src.index('pub const %s:'%n):]; m=re.search(r'=\s*\[',b); b=b[m.start():b.index('];',m.start())]; return [(float(a),float(c)) for a,c in re.findall(r'\[\s*(-?[\d.]+),\s*(-?[\d.]+)\s*,?\s*\]',b)]
def rnd(P,r):
    o=[];n=len(P)
    for i in range(n):
        a,b,c=P[i-1],P[i],P[(i+1)%n]
        def to(q):
            d=(q[0]-b[0],q[1]-b[1]); l=max((d[0]**2+d[1]**2)**.5,1e-3); t=min(r*1.4,l*.45)/l; return (b[0]+d[0]*t,b[1]+d[1]*t)
        p,q=to(a),to(c)
        for k in range(9):
            t=k/8;u=1-t; o.append((u*u*p[0]+2*u*t*b[0]+t*t*q[0],u*u*p[1]+2*u*t*b[1]+t*t*q[1]))
    return o
raw=Image.open('D:/FH6/dashes/bugatti_tourbillon/references/ref_02_02_sjx_fixed_hub.jpg').convert('RGB'); K=5
def tile(box,names):
    im=raw.crop(box).resize(((box[2]-box[0])*K,(box[3]-box[1])*K),Image.LANCZOS); d=ImageDraw.Draw(im)
    for n,r,c in names:
        for sx in (1,-1):
            P=[((792+sx*x-box[0])*K,(345+y-box[1])*K) for x,y in rnd(arr(n),r)]; d.line(P+P[:1],fill=c,width=2)
    H=[((792+sx*x-box[0])*K,(345+y-box[1])*K) for sx in (1,-1) for x,y in arr('HULL')]
    d.line(H[:len(H)//2],fill=(255,220,0),width=2); d.line(H[len(H)//2:],fill=(255,220,0),width=2)
    for gx in range(box[0]//10*10+10,box[2],10): d.text(((gx-box[0])*K,1),str(gx) if gx%20==0 else '',fill=(0,255,0))
    for gy in range(box[1]//10*10+10,box[3],10): d.text((1,(gy-box[1])*K),str(gy) if gy%20==0 else '',fill=(0,255,0))
    return im
A=tile((460,215,615,365),[('UPPER_OUT',4,(255,40,40)),('UPPER_IN',4,(0,230,255))]); B=tile((975,215,1130,365),[('UPPER_OUT',4,(255,40,40)),('UPPER_IN',4,(0,230,255))])
C=tile((580,490,735,625),[('LOWER_OUT',3,(255,40,40)),('LOWER_IN',3,(0,230,255))]); D=tile((855,490,1010,625),[('LOWER_OUT',3,(255,40,40)),('LOWER_IN',3,(0,230,255))])
o=Image.new('RGB',(1560,1435)); o.paste(A,(0,0)); o.paste(B,(785,0)); o.paste(C,(0,755)); o.paste(D,(785,755)); o.save(S+'cut.png')
