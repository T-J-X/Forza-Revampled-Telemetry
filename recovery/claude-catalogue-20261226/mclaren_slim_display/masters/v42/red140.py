"""Check the red centre bed against the local glass on the 24 static runtime keys, all views.
Measure, do not composite into the board. The dark zone is the black rail
above the same horizontal span. Do not include the green and blue beds.
"""
from pathlib import Path
from PIL import Image
import numpy as np,json,sys,csv
root=Path(__file__).resolve().parent
out=root/'full127'
ink=root.parents[1]/'boards/v4_2_codex/adjacent58'
def luma(p):
    x=p[...,:3].astype(float)/255
    y=np.where(x>.04045,((x+.055)/1.055)**2.4,x/12.92)
    return y@np.array([.2126,.7152,.0722])
rows=[]
for tag,board,origin,frame,left,y0,width,h in [
    ('cowl','Folded',1792,(1480,148),-430,90,608,18),
    ('track','Track',1540,(1480,400),-282,-153,564,22)]:
    a=int(np.ceil(740+left+width/3+.75))+1
    b=int(np.floor(740+left+width*2/3-.75))-1
    y=1740+y0-origin
    for stage,drive in [('before',.55),('shift',1.),('limiter',.6),('limiter_off',.6)]:
        with Image.open(ink/stage/(board+'-ink.png')) as img:
            assert img.size==(3840,2160)
            red=np.array(img.crop((1180+a,origin+y+1,1180+b,origin+y+h-1)).convert('RGB'))
        fg=float(np.quantile(luma(red),.05))
        for key in [tag+r+'_k'+str(n) for r in ('','_rim') for n in range(3)]:
            assert (out/'film'/(key+'-film.png')).is_file()
            with Image.open(out/'film'/(key+'.png')) as plate:
                assert plate.size==frame
                px=np.asarray(plate.convert('RGBA'))
            assert np.min(px[y-4:y+h,a:b,3])==255
            above=luma(px[y-4:y,a:b])
            bed=luma(px[y:y+h,a:b])
            bg=float(np.quantile(above,.95))
            worst=float(above.max())
            rows.append(dict(face=key,stage=stage,drive=drive,rect=[a,y,b-a,h],red_p05=fg,bg_p95=bg,
                      local_ratio=(fg+.05)/(bg+.05),min_ratio=(fg+.05)/(worst+.05),bed_p95=float(np.quantile(bed,.95))))
            print(key,stage,a,y,'red %.4f bg %.4f peak %.4f local %.2f min %.2f'%(fg,bg,worst,(fg+.05)/(bg+.05),(fg+.05)/(worst+.05)))
(out/'red.json').write_text(json.dumps(rows,indent=1)+'\n')
