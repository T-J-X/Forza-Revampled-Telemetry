"""Measure native pixels of an already compared light study. Writes JSON only."""
import os,sys,math,json
from pathlib import Path
from PIL import Image
import numpy as np

# Read straight sRGB in the shipping-size files only, after the FG1 check.
# Each run follows a small face of one part and omits the bevel on its sides.
def runs(shape):
    w,h=shape
    if shape==(1440,560):
        return {
        'flat ABS crown':(110,5,1330,16,0),'rolled top':(110,20,1330,24,0),
        'flat ABS left':(5,106,16,454,1),'flat ABS right':(1424,106,1435,454,1),
        'inner wall left':(26,122,47,438,1),'inner wall right':(1393,122,1414,438,1),
        'sill ABS':(110,544,1330,555,0),'left glass':(96,120,318,412,0),
        'centre glass':(530,104,910,429,0),'right glass':(1122,120,1344,412,0)}
    if shape in ((1200,540),(1760,400)):
        a=78 if w==1200 else 95
        return {'flat ABS crown':(110,5,w-110,13,0),'flat ABS left':(5,a,16,h-a,1),
        'flat ABS right':(w-16,a,w-5,h-a,1),'inner wall left':(30,a+30,43,h-a-30,1),
        'inner wall right':(w-43,a+30,w-30,h-a-30,1),'sill ABS':(110,h-13,w-110,h-5,0),
        'left glass':(86,74,w//4,h-74,0),'centre glass':(w//2-190,74,w//2+190,h-74,0),
        'right glass':(w*3//4,74,w-86,h-74,0)}
    if shape==(254,180):
        return {'ABS':(60,5,240,16,0),'rolled':(60,20,240,24,0),'wall':(26,100,47,174,1),
          'glass':(96,84,238,170,0)}
    raise ValueError(shape)

def mc(shape):
    w,h=shape
    if shape==(1440,560):
        return {'edge left':(4,182,8,290,1),'edge right':(1432,182,1436,290,1),
        'sill':(214,546,1226,553,0),'polariser':(820,205,1170,355,0),
        'metal rim sample':(648,42,792,47,0)}
    if shape==(1480,400):
        return {'crown':(527,9,953,20,0),'sill':(215,390,1265,397,0),
        'left cheek':(29,186,56,210,1),'right cheek':(1424,186,1451,210,1),
        'polariser':(375,72,1105,342,0)}
    if shape==(1480,148):
        return {'crown':(527,10,953,19,0),'sill':(209,133,1271,141,0),
        'fold glass':(316,36,1164,61,0)}
    raise ValueError(shape)

def stats(im,coords):
    x,y,r,b,orient=coords
    values=np.asarray(im.crop((x,y,r,b)).convert('RGBA'),dtype=np.float32)/255.
    valid=values[:,:,3]>.96
    rgb=values[:,:,:3]
    rgb=np.where(rgb<=.04045,rgb/12.92,((rgb+.055)/1.055)**2.4)
    luma=rgb@np.array([.2126,.7152,.0722],dtype=np.float32)
    v=luma[valid]
    if len(v)<12: return {'empty':True}
    p5,p50,p95=np.percentile(v,[5,50,95]).tolist()
    line=luma.T if orient else luma
    good=valid.T if orient else valid
    # Distinguish a smooth falloff from changes over short distances by
    # comparing real intervals. Only use pairs on the same opaque face.
    delta={}
    for step in [1,2,4,8,16]:
        use=good[:,step:] & good[:,:-step]
        val=np.abs(line[:,step:]-line[:,:-step])[use]
        if len(val):delta[step]=round(float(np.median(val)),6)
    lineMedians=[round(float(np.median(t[u])),6) if u.any() else None for t,u in zip(np.array_split(line,12,axis=1),np.array_split(good,12,axis=1))]
    return dict(samples=len(v),bounds=coords,coverage=round(float(valid.mean()),4),
        low=round(p5,6),median=round(p50,6),high=round(p95,6),
        span=round(p95/max(p5,1e-6),3),max=round(float(v.max()),6),
        black=round(float((v<.002).mean()),3),increments=delta,sections=lineMedians)

for name in sys.argv[2:]:
    p=Path(name)
    film=p.with_name(p.stem+'-film.png')
    if not film.is_file(): raise RuntimeError(str(film))
    with Image.open(p) as im:
        indices=(mc if sys.argv[1]=='mc' else runs)(im.size)
        result={key:stats(im,coords) for key,coords in indices.items()}
    p.with_suffix('.sections.json').write_text(json.dumps(result,indent=2)+'\n')
    print(p.stem,'|',' '.join(f"{k} {t['median']:.4f}/{t['high']:.4f}" for k,t in result.items() if not t.get('empty')))
