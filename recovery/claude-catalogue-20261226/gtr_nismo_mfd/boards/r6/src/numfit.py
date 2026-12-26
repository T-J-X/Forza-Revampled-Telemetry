import sys,glob,os
import numpy as np
from PIL import Image, ImageDraw, ImageFont
from scipy import ndimage as ndi
R='assets/fonts/'
im=np.asarray(Image.open('D:/FH6/dashes/gtr_nismo_mfd/references/ref_01_01_us2024_cluster_lit.jpg').convert('L')).astype(float)/255
k=219/230.; cx,cy=590.29,281.04
A=lambda n: np.radians(-134.4+26.14*n)
pos={1:(-143.5,51.5),2:(-148.5,-20),3:(-118.5,-82.5),4:(-74,-127),5:(-9,-144.5),6:(58.5,-131.5),7:(111,-91),8:(143.5,-39.5)}
Z=8     # samples per our px
tgt={}
for n,(dx,dy) in pos.items():
    g=np.arange(-24*Z,24*Z)/Z
    X,Y=np.meshgrid(g,g); p=ndi.map_coordinates(im,[cy+(dy+Y)*k,cx+(dx+X)*k],order=3)
    m=p>0.5
    lab,c=ndi.label(m); sz=ndi.sum(m,lab,range(1,c+1)); m=lab==(1+int(np.argmax(sz)))
    ys,xs=np.where(m); tgt[n]=m[ys.min():ys.max()+1,xs.min():xs.max()+1]
    print(n,'height %.1f width %.1f ink %.0f centre (%.1f, %.1f)'%((ys.max()-ys.min()+1)/Z,(xs.max()-xs.min()+1)/Z,m.sum()/Z/Z,dx-24+(xs.min()+xs.max()+1)/2/Z,dy-24+(ys.min()+ys.max()+1)/2/Z))
np.save('C:/Users/Terry/AppData/Local/Temp/claude/s/826947765117/scratchpad/tgt.npy',tgt,allow_pickle=True)
res=[]
def glyph(f,ch):
    I=Image.new('L',(700,700)); ImageDraw.Draw(I).text((150,100),ch,font=f,fill=255); a=np.asarray(I)>127
    ys,xs=np.where(a); return a[ys.min():ys.max()+1,xs.min():xs.max()+1]
for fp in sorted(glob.glob(R+'*/*.ttf')+glob.glob(R+'*/*.otf')):
    try: base=ImageFont.truetype(fp,300)
    except Exception: continue
    vs=[None]
    try:
        ax=base.get_variation_axes(); 
        w=[i for i,a in enumerate(ax) if b'eight' in (a['name'] if isinstance(a['name'],bytes) else str(a['name']).encode())]
        wd=[i for i,a in enumerate(ax) if b'idth' in (a['name'] if isinstance(a['name'],bytes) else str(a['name']).encode())]
        vs=[]
        for wt in (400,500,600,700,800):
            for wi in ((75,87.5,100,112.5,125) if wd else (0,)):
                v=[a['default'] for a in ax]
                if w: v[w[0]]=min(max(wt,ax[w[0]]['minimum']),ax[w[0]]['maximum'])
                if wd: v[wd[0]]=min(max(wi,ax[wd[0]]['minimum']),ax[wd[0]]['maximum'])
                if v not in vs: vs.append(v)
    except Exception: pass
    for v in vs:
        f=ImageFont.truetype(fp,300)
        if v is not None:
            try: f.set_variation_by_axes(v)
            except Exception: continue
        io=[];st=[]
        for n in range(1,9):
            t=tgt[n]; g=glyph(f,str(n)); s=t.shape[0]/g.shape[0]
            w=max(1,round(g.shape[1]*s)); G=np.asarray(Image.fromarray(g.astype(np.uint8)*255).resize((w,t.shape[0]),Image.BILINEAR))>127
            W=max(w,t.shape[1]); a=np.zeros((t.shape[0],W),bool); b=a.copy(); o=(W-w)//2; a[:,o:o+w]=G; o=(W-t.shape[1])//2; b[:,o:o+t.shape[1]]=t
            io.append((a&b).sum()/(a|b).sum()); st.append(w/t.shape[1])
        res.append((np.mean(io),os.path.basename(fp),v,np.mean(st)))
res.sort(key=lambda r:-r[0])
for r in res[:14]: print('%.3f %s %s width ratio %.2f'%r)
