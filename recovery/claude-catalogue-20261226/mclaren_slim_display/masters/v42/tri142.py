from pathlib import Path
from PIL import Image,ImageDraw,ImageFont
import json,hashlib
q=Path(__file__).resolve().parent
o=q/'full127'
d=o/'film'
refs=q.parents[1]/'research'/'references'
photof=refs/'05_paultan_folding_display_2.jpg'
photou=refs/'09_digitaltrends_720s_dashboard.jpg'
film=Path('D:/SimDash-Tourbillon-v004-Q01/PM/material-pairs/cc15r/arch-r98/al-0900.png')
carbon=q.parents[2]/'bugatti_tourbillon/masters/blender-5k/Tourbillon-5K/previews/forged_carbon.png'
def face(sz,b=False):return ImageFont.truetype('C:/Windows/Fonts/'+('seguisb' if b else 'segoeui')+'.ttf',sz)
def flatten(path):
 a=Image.open(path).convert('RGBA')
 return Image.alpha_composite(Image.new('RGBA',a.size,'black'),a).convert('RGB')
def sample(im,cx,cy,m,w,h):
 hw=w/(2*m);hh=h/(2*m)
 return im.resize((w,h),Image.Resampling.LANCZOS,box=(cx-hw,cy-hh,cx+hw,cy+hh))
# Match the diameter of the turned ring. Midpoint of the 09 reference is (741,500).
# Photo 05 is oblique. Align projected outer widths and retain its original perspective.
def make():
 W=445
 pad=25
 g=14
 state=Image.new('RGB',(W*3+2*pad+2*g,829),(18,20,23))
 pen=ImageDraw.Draw(state)
 def label(x,y,s,sz=17,bright=False):
  pen.text((x,y),s,font=face(sz,bright),fill='#f4f6f8' if bright else '#bdc4cc')
 label(pad,20,'McLaren    /    Folding display',31,True)
 label(pad,67,'The upright dial is matched by diameter. The folded case is matched by projected width.',18)
 for col,txt in enumerate(('Blender film','720S photographs','Runtime hardware   /   1×')):
  label(pad+col*(W+g),109,txt,21,True)
 f=flatten(film).resize((1440,560),Image.Resampling.LANCZOS)
 cf=flatten(carbon).resize((1440,560),Image.Resampling.LANCZOS)
 upright=flatten(photou); folded=flatten(photof)
 dial=flatten(d/'binnacle_k0.png')
 slim=flatten(d/'cowl_k0.png')
 side=flatten(d/'track_k0.png')
 rows=[
  ('Turned rim     /     Photo 09',151,216,[sample(f,720,244-143*210/250,250/210,W,216),sample(upright,741,500-144*192/250,250/192,W,216),dial.crop((498,22,943,238))]),
  ('Folded carbon brow     /     Photo 05',417,148,[cf.crop((270,96,715,244)),sample(folded,1348,1061,1422/1655,W,148),slim.crop((16,0,461,148))]),
  ('Upholstered lower edge     /     Photo 09',616,148,[cf.crop((300,379,745,527)),sample(upright,304,630,1452/1330,W,148),side.crop((15,252,460,400))])]
 for title,y,h,images in rows:
  for j,im in enumerate(images):state.paste(im,(pad+j*(W+g),y))
  label(pad,y+h+8,title)
 state.save(o/'fg1.png')
 details=Image.new('RGB',(1380,706),'#111316')
 dr=ImageDraw.Draw(details)
 dr.text((24,18),'McLaren    /    Machined and upholstered edges',font=face(27,True),fill='white')
 for i,(name,src,x,y) in enumerate([('Brow corner',slim,55,22),('Outer lip',dial,799,50),('Suede return',side,21,269),('Turned channel',dial,473,202),('Car relief',dial,1119,165),('Track hinge',side,163,346)]):
  xp=24+i%3*449;yp=73+i//3*308
  dr.text((xp,yp),name+'    /    3×',font=face(17),fill='#c4cbd1')
  crop=src.crop((x,y,x+141,y+84))
  details.paste(crop.resize((423,252),Image.Resampling.NEAREST),(xp,yp+32))
 details.save(o/'edges.png')
 files=[film,carbon,photof,photou,*[d/(k+'_k0.png') for k in ('binnacle','cowl','track')]]
 (o/'reference-sources.json').write_text(json.dumps({p.name:dict(file=str(p),size=Image.open(p).size,sha256=hashlib.sha256(p.read_bytes()).hexdigest()) for p in files},indent=2)+'\n')
make()
