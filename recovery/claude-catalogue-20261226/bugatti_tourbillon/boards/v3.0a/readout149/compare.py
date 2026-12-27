from pathlib import Path
import json,sys
from PIL import Image, ImageChops
p=Path(sys.argv[1])
info={}
for m in sys.argv[2]:
 out={}
 for x in sorted((p/m/'BugattiTourbillon').glob('*_premul.png')):
  with Image.open(p/'A'/'BugattiTourbillon'/x.name) as a,Image.open(x) as b:
   d=ImageChops.difference(a,b)
   assert not d.getchannel('A').getbbox(),x.name
   loc=[]
   for box in [(1826,1877,1871,1918),(1894,1915,1945,1940)]:
    part=d.crop(box).convert('RGB').getbbox()
    assert part
    loc.append([part[i]+box[i%2] for i in range(4)])
    d.paste((0,0,0,0),box)
   assert not d.convert('RGB').getbbox(),(x.name,d.convert('RGB').getbbox())
   out[x.name]=loc
 assert len(out)==8, m
 print(m,'changes only in the two text regions',list(out.values())[1])
 info[m]=out
(p/('changed-'+sys.argv[2]+'.json')).write_text(json.dumps(info,indent=2)+'\n')
