from pathlib import Path
import re, hashlib
from PIL import Image
import numpy as np
root=Path(__file__).resolve().parent
out=root/'check4L'
stat=[]
frames=[]
for face,src,target,review in [('cockpit','r4k','rim4L','check4L'),('hood','r4k','rim4L','check4L'),('compact','r4k','rim4L','check4L'),('gtr','ref4k','ref4L','ref4L'),('white','ref4k','ref4L','ref4L')]:
    total=unchanged=samples=0
    white=face=='white'
    for pos,state in enumerate(['idle','cruise','build','early','shift','limiter','limiter_off','brake']):
        stem='hood_'+state+'_white' if white else face+'_'+state
        files=[root/s/(stem+'.png') for s in [src,target]]
        raw=[(p.with_suffix('.svg')).read_text(encoding='utf8') for p in files]
        assert all('<g id="Tube"' in svg for svg in raw)
        assert raw[0].split('<g id="Tube"',1)[1]==raw[1].split('<g id="Tube"',1)[1],stem
        assert 'id="Shroud"' in raw[0] and 'id="Shroud"' not in raw[1] and 'id="Seat"' in raw[1]
        zones=(root/review/('bright.txt' if white else stem+'.txt')).read_text(encoding='utf8')
        assert ': no' not in zones,stem
        matches=re.findall(r'^zone (\w+) at (\d+),(\d+) (\d+)x(\d+)',zones,re.M)
        if white: 
            assert len(matches)==48
            matches=matches[pos*6:pos*6+6]
        assert len(matches)==6,(stem,len(matches))
        with Image.open(files[0]) as a,Image.open(files[1]) as b:
            assert a.size==b.size==(3840,2160)
            for tag,x,y,w,h in matches:
                x,y,w,h=map(int,(x,y,w,h))
                rect=(x,y,x+w,y+h)
                au=np.array(a.crop(rect).convert('RGBA'))
                bu=np.array(b.crop(rect).convert('RGBA'))
                changed=int(np.any(au!=bu,axis=2).sum())
                if changed:
                    print(stem,tag,'changed',changed,flush=True)
                total+=1
                unchanged+=int(changed==0)
                samples+=w*h
        frames.append(hashlib.sha256(files[1].read_bytes()).hexdigest()+'  '+files[1].relative_to(root).as_posix())
    if src=='r4k':
        assert 'yes board' in (out/(face+'_preflight.txt')).read_text(encoding='utf8')
    print(face,unchanged,total,samples,flush=True)
    stat.append((face,total,unchanged,samples))
(out/'frames.sha256').write_text('\n'.join(frames)+'\n')
(out/'seating.md').write_text('''# Outer housing on and off · 23 December

The 40 comparisons use the same views and telemetry as R4K. The display keeps its four-pixel seat. Only the outer moulding and its reflection are removed. Each central SVG group from the tube through the end must be byte-identical before checking any raster. The six glance rectangles come from the same gate as the approved drawing, including the pearl at the recorded drive.

| View | Passing glance rectangles | Identical pixel rectangles | Pixels compared |
|---|---:|---:|---:|
'''+''.join('| '+' | '.join(map(str,row))+' |\n' for row in stat)+'''
These are design comparisons in response to the frame rule in #361. Recheck with the physical glass in all light settings after the assets pass.
''',encoding='utf8')
assert sum(t[1] for t in stat)==sum(t[2] for t in stat)==240
