from pathlib import Path
from PIL import Image
import numpy as np
import json, subprocess, os, sys
base=Path(__file__).resolve().parent
vr=Path(os.environ["USERPROFILE"])/"Documents"/"Dash_Tools"/"bin"/"visual-review.exe"
root=base/'r4i'
for view,cy,gx,gy,gw,gh in [('cockpit',1795,1200,1515,1440,560),('compact',1795,1320,1525,1200,540)]:
    fname=view+'_cruise'
    with Image.open(root/(fname+'.png')) as img:
        region=np.asarray(img.crop((1152,1390,2688,2125)).convert('RGBA'))
    opaque=(region[:,:,3]==255)
    y,x=np.ogrid[1390:2125,1152:2688]
    r=80 if view=='compact' else 28
    inner=(np.maximum(abs(x+.5-1920)-(gw/2-r),0)**2+np.maximum(abs(y+.5-cy)-(gh/2-r),0)**2)<=(r-2)**2
    assert np.all(opaque[inner])
    wall=opaque & ((abs(x+.5-1920)>gw/2-20) | (abs(y+.5-cy)>gh/2-20))
    rgb=region[wall,:3]/255.
    v=np.where(rgb<=.04045,rgb/12.92,((rgb+.055)/1.055)**2.4)@[.2126,.7152,.0722]
    p95=np.percentile(v,95)
    assert p95<=.2
    print(view,'closed case',opaque.sum(),'pixels, inner holes',(inner&~opaque).sum(),'housing outside 20 px',wall.sum(),'p95 %.6f'%p95,'peak %.6f'%v.max())
    with Image.open(root/(fname+'_dimmed.png')) as pair:
        for row,car in enumerate(['Alpine','Subaru']):
            for col,back in enumerate(['cabinet','extra black']):
                ox,oy=10+1546*col,40+775*row
                sheet=np.asarray(pair.crop((ox,oy,ox+1536,oy+735)).convert("RGB"))
                delta=np.any(sheet[opaque]!=region[opaque,:3],axis=-1).sum()
                assert delta==0,(view,car,back,delta)
                print(view, car,back,'enclosed pixels changed by the original car',delta)
    t=(base/'check4i'/(fname+'.txt')).read_text(encoding='utf-8-sig')
    assert t.count(': yes')==6 and ': no' not in t
    print(t)
    args=[str(vr),'glance',str(root/(fname+'.png')),'--straight','--zone',f'sun:1746,{cy-106},348,114:3','--out',str(root/'glance')]
    print(' '.join(args))
    run=subprocess.run(args,text=True,capture_output=True)
    print(run.stdout,run.stderr)
    if run.returncode!=0 or ': no' in run.stdout:sys.exit(2)
