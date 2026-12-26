"""Native measurements for the 270 degree McLaren channel. Only after the unaltered film pairing."""
from pathlib import Path
import csv,sys,json,math
import numpy as np
from PIL import Image
for name in sys.argv[1:]:
    path=Path(name)
    assert path.with_name(path.stem+'-film.png').is_file()
    im=Image.open(path).convert('RGBA')
    assert im.size==(1200,540),im.size
    X=np.asarray(im,dtype=np.float64)/255
    srgb=X[...,:3]
    light=np.where(srgb<=.04045,srgb/12.92,((srgb+.055)/1.055)**2.4)
    y=(light@np.array([.2126,.7152,.0722]))*X[...,3]
    yy,xx=np.mgrid[:540,:1200]
    dy,dx=yy+.5-272,xx+.5-600
    a=np.degrees(np.arctan2(dy,dx))%360
    r=np.hypot(dx,dy)/1.008
    results={}
    # Exclude the open quadrant and the two sectors hidden by the axle panel.
    # Compare the remaining 25 equal sectors, using p95 in each as in gate::rim.
    for key,d0,d1 in [('inner',211,214),('land',244.3,247.6),('outer',247.6,251.1),('all_lips',242.3,251.1),('channel',215,240)]:
        mask=(r>=d0)&(r<d1)&(a>=110)
        values=y[mask]
        sec=(a[mask]//10).astype(np.int16)
        profile=[round(float(np.quantile(values[sec==i],.95,method='nearest')),7) for i in range(11,36)]
        assert min(profile)>0
        results[key]={'r':[d0,d1], 'sector_from_deg':110, 'sector_p95':profile,
             'min_at_deg':110+10*int(np.argmin(profile)), 'max_at_deg':110+10*int(np.argmax(profile)),
             'ratio':round(max(profile)/min(profile),4), 'p05_p50_p95_max':np.percentile(values,[5,50,95,100]).round(7).tolist()}
    out=path.with_suffix('.dial.json')
    out.write_text(json.dumps(results,indent=2)+'\n')
    print(path.stem,'p95 ratios inner/land/outer',*[results[t]['ratio'] for t in ('inner','land','outer')])
