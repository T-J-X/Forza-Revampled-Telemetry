import glob,os,sys
import numpy as np
from PIL import Image,ImageDraw
C='D:/FH6/orchestrators/scrim/compact/'
gtr=Image.open(C+'gtr_box_1to1.png').convert('RGB')
sub=Image.open(C+'COMPACT_BOX_sheet.png').convert('RGB').crop((0,480,800,960)).resize((1600,960),Image.LANCZOS)
cars={'gtr':(gtr,(801,480),0.438),'subaru':(sub,(800,571),0.674)}
def small(p):
    a=np.asarray(Image.open(p).convert('RGB'),np.float32)/255; a=np.where(a<=.04045,a/12.92,((a+.055)/1.055)**2.4)
    h,w=a.shape[0]//4*4,a.shape[1]//4*4; a=a[:h,:w].reshape(h//4,4,w//4,4,3).mean((1,3))
    a=np.where(a<=.0031308,a*12.92,1.055*a**(1/2.4)-.055); return Image.fromarray((a*255+.5).clip(0,255).astype(np.uint8))
def mask(w,h,r):
    m=Image.new('L',(w*4,h*4),0); ImageDraw.Draw(m).rounded_rectangle((0,0,w*4-1,h*4-1),r*4,fill=255); return m.resize((w,h),Image.LANCZOS)
out=[]
for car,(fr,(cx,cy),k) in cars.items():
    for p in sorted(q for q in glob.glob(f'box/{car}/*.png') if '_1to1' not in q):
        n=os.path.basename(p)[8:-4]; b=small(p); w,h=b.size; b.save(p.replace('.png','_1to1.png')) if '_1to1' not in p else None; pad=5; f=fr.copy(); x,y=cx-w//2,cy-h//2
        f.paste((9,10,11),(x-pad,y-pad),mask(w+2*pad,h+2*pad,80*k+pad)); f.paste(b,(x,y),mask(w,h,80*k)); ImageDraw.Draw(f).rectangle((0,0,1040,80),fill=(12,13,15))
        q=f'box/in_{car}_{n}.png'; f.save(q); out.append(q)
print(len(out),'cars drawn:',out)
