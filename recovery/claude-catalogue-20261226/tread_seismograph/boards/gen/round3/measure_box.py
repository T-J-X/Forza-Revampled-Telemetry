import glob,numpy as np
from PIL import Image
A={'cockpit':(1920,1835),'hood':(1920,1760),'compact':(1920,1835)}
for p in sorted(glob.glob('frames/*.png')):
    if 'crop' in p: continue
    v=p.replace('\\','/').split('/')[-1].split('_')[0]
    a=np.asarray(Image.open(p).convert('RGB')).max(2); ys,xs=np.where(a>10)
    print(p,int(xs.min()-A[v][0]),int(ys.min()-A[v][1]),int(xs.max()+1-A[v][0]),int(ys.max()+1-A[v][1]),end=' ')
    if v=='compact':
        worst=1e9
        for y in range(-270,270):
            q=np.where(a[1835+y]>10)[0]
            if len(q)==0: continue
            dy=max(0,abs(y+.5)-190); inset=80-(max(0,6400-dy*dy))**.5
            worst=min(worst,600-inset-(q.max()+1-1920),600-inset+(q.min()-1920))
        print('least room to the box edge %.1f px'%worst,end='')
    print()
