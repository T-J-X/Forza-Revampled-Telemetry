from pathlib import Path
from PIL import Image
import numpy as np
import sys,json
def measure(filename):
    p=Path(filename)
    im=Image.open(p)
    assert im.size==(4096,4096)
    d=np.array(im,dtype=np.float32)/65535 if im.mode in ("I","I;16") else np.array(im.convert("L"),dtype=np.float32)/255
    q=(d+.055)/1.055
    y=np.where(d<=.04045,d/12.92,q**2.4)
    blocks=y.reshape(32,128,32,128).mean((1,3)).ravel()
    a,b,c=np.quantile(blocks,[.05,.5,.95])
    rows=y.reshape(512,8,512,8)
    g=rows.std((1,3))
    details=dict(file=p.name,mean=float(y.mean()),p05=float(a),median=float(b),p95=float(c),ratio95to05=float(c/a),stdev8_median=float(np.median(g)),stdev8_mean=float(g.mean()),width=im.width)
    print(json.dumps(details))
    return details
results=[measure(x) for x in sys.argv[2:]]
Path(sys.argv[1]).write_text(json.dumps(results,indent=2))
