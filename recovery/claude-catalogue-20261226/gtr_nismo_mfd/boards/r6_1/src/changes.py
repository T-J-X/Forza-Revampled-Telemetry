"""One picture of the R0 changes: board r6, board r6.1 and the car, crop beside crop at one scale per row."""
import numpy as np
from PIL import Image, ImageDraw, ImageFont
from scipy import ndimage as ndi
S='C:/Users/Terry/AppData/Local/Temp/claude/s/826947765117/scratchpad/'; R='D:/FH6/dashes/gtr_nismo_mfd/references/'
F=lambda z: ImageFont.truetype('C:/Windows/Fonts/segoeui.ttf',z); CW,CH,LW=430,270,250
op=lambda p: Image.open(p).convert('RGB'); old=lambda s: op(S+'r6/out/'+s+'.png'); new=lambda s: op(S+'r61/out/'+s+'.png')
def cut(im,cx,cy,hw,hh): # any part of an image, scaled to a cell, sampled on the exact box
    return im.transform((CW,CH),Image.EXTENT,(cx-hw,cy-hh,cx+hw,cy+hh),Image.BICUBIC)
r1=np.asarray(op(R+'ref_01_01_us2024_cluster_lit.jpg')).astype(float); k=219/230.
def car(X,Y,hw,hh): # ref_01 in the tach's own pixels
    xs,ys=np.meshgrid(X-hw+(np.arange(CW)+.5)*2*hw/CW,Y-hh+(np.arange(CH)+.5)*2*hh/CH); return Image.fromarray(np.clip(np.stack([ndi.map_coordinates(r1[...,i],[281.04+ys*k,590.29+xs*k],order=3) for i in range(3)],-1),0,255).astype(np.uint8))
T=(730,290); at=lambda im,X,Y,hw,hh: cut(im,T[0]+X,T[1]+Y,hw,hh)
def two(im,a,b): # plate beside the bar under the 8
    c=Image.new('RGB',(CW,CH)); p=im.crop(a); q=im.crop(b); p=p.resize((CW-8,int(p.height*(CW-8)/p.width)),Image.LANCZOS); q=q.resize((int(q.width*1.5),int(q.height*1.5)),Image.LANCZOS); c.paste(p,(4,4)); c.paste(q,((CW-q.width)//2,p.height+14)); return c
c0,c1,cs='02_mid_cruise','03_redline_strobe','03a_shift_held'
def compact(p): return op(S+p+'/compact_gtr_sheet.png') if 0 else None
ref3=op(R+'ref_03_03_mfm_preset1_boost.jpg')
g=lambda p,s: op(S+p+'/out/cg_'+s+'.png')
def fit(im):
    c=Image.new('RGB',(CW,CH)); q=im.resize((CW,int(im.height*CW/im.width)),Image.LANCZOS); c.paste(q,(0,(CH-q.height)//2)); return c
rows=[
 ('1  Boost scale','Spacing of the car: 0 at the top,\n0.5 every 60° below it and every\n40° above. Bar inside the ticks.',[('r6',cut(old(c0),173,254,115,72.2)),('r6.1',cut(new(c0),173,254,115,72.2)),('car (ref_03)',cut(ref3,330,318,205,128.7))]),
 ('2  LCD figures','Solid; the stepped edges stay.',[('r6',at(old(c0),62,116,78,49)),('r6.1',at(new(c0),62,116,78,49)),('car (ref_01)',car(72,128,78,49))]),
 ('3  Rings, lower left','Satin at least 0.15 all round,\nhighlight up to 0.75.',[('r6',at(old(c0),-168,132,72,45.2)),('r6.1',at(new(c0),-168,132,72,45.2)),('car (ref_01)',car(-168,132,72,45.2))]),
 ('4  Rings, right','The second highlight, and one\npolished inner edge about 5 px\nwide, the brightest part.',[('r6',at(old(c0),196,66,40,25.1)),('r6.1',at(new(c0),196,66,40,25.1)),('car (ref_01)',car(196,66,40,25.1))]),
 ('5  Pod ring on the limiter','60 % of the light it has at the\nshift, so the shift stays the\nbrightest moment. It holds still.',[('r6, limiter',cut(old(c1),1058,187,190,119.3)),('r6.1, limiter',cut(new(c1),1058,187,190,119.3)),('r6.1, shift',cut(new(cs),1058,187,190,119.3))]),
 ('6  Compact display','The figure larger, 4.5:1 with 12 px\nof ground round it (7.3 to 9.2).\nPedal bars gone. GT-R size x2.',[('r6',cut(g('r6',c0),88,92,86,54)),('r6.1',cut(g('r61',c0),88,92,86,54)),('car (ref_03)',cut(ref3,330,318,205,128.7))]),
 ('7  Compact MPH','42 px high in the layout, as the\nother live words.',[('r6',cut(g('r6',c0),322,152,60,37.7)),('r6.1',cut(g('r61',c0),322,152,60,37.7)),('r6.1, whole layout',fit(g('r61',c0)))]),
 ('8  The name, once','Name on the plate: the bar under\nthe 8 stays blank.',[('r6',two(old('05_gear_10'),(130,400,358,496),(820,275,925,325))),('r6.1',two(new('05_gear_10'),(130,400,358,496),(820,275,925,325))),('r6.1, brand on the plate',two(new(c0),(130,400,358,496),(820,275,925,325)))]),
 ('9  Carbon face (option)','Not asked for; found beside the\nphoto. The light now falls where\nthe car has it, and the red zone\nis red ticks only, as printed.',[('r6',at(old('02_mid_cruise_std_face'),62,-42,150,94.2)),('r6.1',at(new('02_mid_cruise_std_face'),62,-42,150,94.2)),('car (ref_01)',car(62,-42,150,94.2))]),
]
W=Image.new('RGB',(LW+3*(CW+10)+6,52+len(rows)*(CH+38)+26),(26,26,28)); d=ImageDraw.Draw(W); d.text((14,10),'GT-R NISMO MFD, board r6.1: the changes after R0',font=F(26),fill=(245,245,245))
for i,(t,n,cs_) in enumerate(rows):
    y=52+i*(CH+38); d.text((14,y+26),t,font=F(19),fill=(255,205,120)); d.multiline_text((14,y+58),n,font=F(15),fill=(200,200,205),spacing=5)
    for j,(l,im) in enumerate(cs_): x=LW+j*(CW+10); d.text((x+2,y+2),l,font=F(16),fill=(225,225,225)); W.paste(im,(x,y+26))
d.text((LW+2,0) if 0 else (14,W.height-28),'Metal in r6.1: CPU preview of the new plates; the Blender render follows.',font=F(14),fill=(170,170,175))
W.save(S+'r61/changes.png'); print(W.size)
