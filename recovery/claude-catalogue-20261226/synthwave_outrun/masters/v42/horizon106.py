"""Measure the six fixed horizon ends against the former grid on the original 16-bit planes."""
from pathlib import Path
from PIL import Image
import numpy as np,json
base=Path(__file__).parent
report={}
for v,(w,h,y0) in {'cabinet':(1440,560,280),'visor':(1760,400,184),'small':(1200,540,270)}.items():
    for suffix in ['', '_rim']:
        name=v+suffix
        for study in [78,103]:
            with Image.open(base/f'build{study}'/name/'cheeks.png') as im:
                assert im.mode=='I;16' and im.size==(w,h)
                e=np.asarray(im,dtype=np.float64)/65535
                light=np.where(e<=.04045,e/12.92,((e+.055)/1.055)**2.4)
            out={}
            for side,column in [('L',light[:,:w//2]), ('R',light[:,w//2:])]:
                rows=column.max(axis=1)
                y=int(rows.argmax())
                horizon=rows[y0-8:y0+12]
                road=rows[y0+22:min(h,y0+190)]
                lit=road>.002
                out[side]={'peak_y':y-y0,'peak':float(horizon.max()),'lower_peak':float(road.max()),
                  'lit_road_rows':int(lit.sum()),'lower_hits':int((lit[1:]&~lit[:-1]).sum())+int(lit[0]),
                  'lower_energy':float(column[y0+22:min(h,y0+190)].sum())}
            report[f'{study}-{name}']=out
            print(study,name,' '.join(f"{k} y{r['peak_y']} {r['peak']:.6f} lower {r['lower_peak']:.6f} rows {r['lit_road_rows']} hits {r['lower_hits']}" for k,r in out.items()))
(base/'build103/horizon.json').write_text(json.dumps(report,indent=2)+'\n')
