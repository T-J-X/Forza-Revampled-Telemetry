from pathlib import Path
import json, math
from PIL import Image
import numpy as np
root=Path(__file__).resolve().parent
src=root.parent.parent/'boards'/'v4_2_codex'
results=[]
for ms in [0,90,200,330,450]:
    f=(src/'penpot'/'b'/'export'/f'v42_unroll_{ms:03}.png') if ms<450 else (src/'review'/'post_r0'/'v42_hood_cruise.png')
    image=Image.open(f)
    W,H=image.size
    rgb=np.asarray(image.convert('RGB'),dtype=float)/255
    if W==3840:
        cx,cy=1920,1740
    else:
        cx,cy=W/2,H/2
    u=min(ms/450,1)
    m=1-(1-u)**2.2
    top=m*35-138
    r=1/((1-m)/150+m*52/(560**2+26**2))
    angle=lambda y: 2*math.asin(math.sqrt(max(0,min(1,(y-top)/(2*r)))))
    left,right=angle(162*(1-m)-77*m),angle(12*(1-m)-77*m)
    def pt(f,o=0):
        t=-left+f*(left+right)
        return (r+o)*math.sin(t),top+r-(r+o)*math.cos(t)
    measurements=[]
    for i in range(90):
        f=(i+.5)/90
        if abs(f-5200/9000)*r*(left+right)<15 or f>.93 or f<.05: continue
        offsets=np.linspace(-5,5,41)
        def sample(z):
            x,y=pt(f,z)
            a,b=int(x+cx),int(y+cy)
            c=rgb[b,a]
            return c.min()
        values=np.array([sample(z) for z in offsets])
        passes=offsets[values>.47]
        if not len(passes): continue
        measurements.append([round(f,4),round(float(passes.mean()+.4),3)])
    assert len(measurements) > 45, (ms,len(measurements),W,H)
    med=float(np.median(np.abs(np.array(measurements)[:,1])))
    result=dict(ms=ms,radius=round(r,4),width=round(pt(1)[0]-pt(0)[0],2),left=pt(0),right=pt(1),count=len(measurements),median=med)
    results.append(result)
    print(ms,W,H,'chord endpoints',*[tuple(round(v,2) for v in pt(j)) for j in (0,1)],len(measurements),'median rail error',med)
(root/'arc-fit.json').write_text(json.dumps(results,indent=2))
assert max(r['median'] for r in results)<1.
