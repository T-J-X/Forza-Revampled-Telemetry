import numpy as np
from PIL import Image, ImageDraw, ImageFont
S='C:/Users/Terry/AppData/Local/Temp/claude/s/826947765117/scratchpad/r6/'; f=ImageFont.truetype('C:/Windows/Fonts/segoeui.ttf',20)
r=Image.open('D:/FH6/dashes/gtr_nismo_mfd/references/ref_03_03_mfm_preset1_boost.jpg').convert('RGB')
# square the photo on the frame's outer corners (top left, top right, bottom right, bottom left), at the board's 466 x 300 x 1.5
src=[(72,100),(806,54),(853,533),(43,540)]; W,H=699,450; m=18; dst=[(m,m),(m+W,m),(m+W,m+H),(m,m+H)]
A=[];B=[]
for (x,y),(u,v) in zip(src,dst): A+=[[u,v,1,0,0,0,-x*u,-x*v],[0,0,0,u,v,1,-y*u,-y*v]]; B+=[x,y]
c=np.linalg.solve(np.array(A,float),np.array(B,float)); q=r.transform((W+2*m,H+2*m),Image.PERSPECTIVE,c,Image.BICUBIC)
o=Image.open(S+'out/02_mid_cruise.png').convert('RGB').crop((11-12,96-12,11+466+12,96+300+12)).resize((int(490*1.5),int(324*1.5)),Image.LANCZOS)
X=Image.new('RGB',(735*2+30,530),(24,24,26)); d=ImageDraw.Draw(X); d.text((8,6),'Real car: GT-R multi-function display, PRESET 1 (daylight)',font=f,fill=(235,235,235)); d.text((760,6),'Board r6: same page; live boost, torque, pedals, lap clock',font=f,fill=(235,235,235)); X.paste(q,(0,36)); X.paste(o,(760,36)); X.save(S+'car_mfm.png'); print(X.size)
