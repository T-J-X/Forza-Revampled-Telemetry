"""All eight parts on black at 1:1 in their places, plus 3x corners of the frame beside ref_03 and the brand plate beside the console plate."""
import sys, numpy as np
from PIL import Image, ImageDraw, ImageFont
import twin as T
src=sys.argv[1] if len(sys.argv)>1 else 'r6/p3/'; out=sys.argv[2] if len(sys.argv)>2 else 'r6/p3_all.png'; suf=sys.argv[3] if len(sys.argv)>3 else ''
f=ImageFont.truetype('C:/Windows/Fonts/segoeui.ttf',18); W=Image.new('RGBA',(1440,560),(0,0,0,255)); cx,cy=720,280
order=['mfm_trim','brand_plate','pod_heat','pod_fuel','gear_ring','tach_ring','dish','hub']
import os
for n in order:
    p=[q for q in T.plates() if q['name']==n][0]; g=src+n+suf+'.png'
    if not os.path.exists(g): g=src+('pod_fuel' if n=='pod_heat' else n)+suf+'.png'
    if not os.path.exists(g): continue
    im=Image.open(g).convert('RGBA'); a=np.asarray(im).astype(float)/255; rgb=a[...,:3]*a[...,3:]; s=2; h,w=rgb.shape[0]//s*s,rgb.shape[1]//s*s
    b=np.dstack([rgb,a[...,3:]])[:h,:w].reshape(h//s,s,w//s,s,4).mean((1,3)); al=b[...,3:]; im=Image.fromarray((np.dstack([b[...,:3]/np.maximum(al,1e-4),al])*255+.5).clip(0,255).astype(np.uint8),'RGBA')
    W.alpha_composite(im,(int(cx+p['at'][0]-im.size[0]/2),int(cy+p['at'][1]-im.size[1]/2)))
W.convert('RGB').save(out)
