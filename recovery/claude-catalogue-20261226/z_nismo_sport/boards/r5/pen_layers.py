"""splits pen/zones/*.svg for Penpot: the lettering becomes texts.json (live text), the rest stays as vector SVG; cuts the lit part of the ring for the cruise."""
import re, json, glob, html
import numpy as np
from PIL import Image
out=[]
for q in sorted(glob.glob('pen/zones/*.svg')):
    zone=q.replace('\\','/').split('/')[-1][:-4]; s=open(q,encoding='utf-8').read()
    def one(m):
        at=dict(re.findall(r'([a-z-]+)="([^"]*)"',m[1]))
        if not zone.startswith('pod_'): out.append(dict(zone=zone,t=html.unescape(m[2]),x=float(at['x']),y=float(at['y']),size=float(at['font-size']),w=int(float(at['font-weight'])),a=at.get('text-anchor','start'),fill=at['fill'],ls=float(at.get('letter-spacing',0))))
        return ''
    s=re.sub(r'<text ([^>]*)>([^<]*)</text>',one,s); s=re.sub(r'<g stroke="#000"[^>]*></g>','',s)
    if zone.startswith('pod_'): s=re.sub(r'(<defs>.*</defs>).*?(<path d="[^"]*" f[^>]*filter="url\(#soft\)")',r'\1\2',s,flags=re.S)       # print is part of the plate: keep the needle only
    open(q,'w',encoding='utf-8',newline='\n').write(s); print(zone,len(s),s.count('<path'),s.count('<line'))
json.dump(out,open('pen/texts.json','w',encoding='utf-8'),ensure_ascii=False); print(len(out),'texts')
a=np.asarray(Image.open('ring.png').convert('RGBA')).astype(float).copy(); yy,xx=np.mgrid[0:400,0:400]; an=np.degrees(np.arctan2(xx-199.5,199.5-yy))%360
A=lambda r:126+27*r/1000 if r<=2000 else 180+36*(r-2000)/1000
m=np.clip((an-126-3)/4,0,1)*np.clip((A(4300)-1.5-an)/3,0,1); a[...,3]*=m*.90; Image.fromarray(a.astype('uint8')).save('pen/ring_lit_4300.png')
