from PIL import Image
from pathlib import Path
p=Path(__file__).resolve().parents[1]/'revision60'
a,b,c=[Image.open(p/('v42_slim_'+s+'.png')).convert('RGB') for s in ('shift','limiter','limiter_off')]
def Y(v):
    return sum((u/255/12.92 if u<=10 else ((u/255+.055)/1.055)**2.4)*w for u,w in zip(v,(.2126,.7152,.0722)))
for x in [411,614,817]:
    one,two,three=[im.getpixel((x,305)) for im in (a,b,c)]
    print(x,one,two,round(Y(two)/Y(one),3),flush=True)
    assert two==three and abs(Y(two)/Y(one)-.60)<.015
