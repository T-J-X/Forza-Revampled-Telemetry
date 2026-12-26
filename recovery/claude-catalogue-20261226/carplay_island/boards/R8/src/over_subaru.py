"""The compact board over the Subaru's opening at 1:1 (scale 0.674), on a plain black panel: the housing itself is Orchestrator · Scrim's."""
import os; from PIL import Image, ImageDraw, ImageChops
F='D:/FH6/osd/plate-study/renders_game/plate-study/subaru_legacy/'; O='D:/FH6/dashes/carplay_island/boards/R8_1/'; K=.674; w,h=round(1200*K),round(540*K); cx,cy=961,742
base=Image.open(F+'stock_plate.png').convert('RGB'); m=Image.open(F+'ov_fill100.png').getchannel('A').point(lambda v:255 if v>127 else 0)
rows=[]
for k in ('B_cruise','D_shift'):
    f=base.copy(); f.paste((0,0,0),(0,0),m); im=Image.open(O+f'png/R8_1_compact_{k}.png').convert('RGB').resize((w,h),Image.LANCZOS)
    lay=Image.new('RGB',f.size); lay.paste(im,(cx-w//2,cy-h//2)); f=ImageChops.lighter(f,lay) if False else Image.composite(lay,f,Image.new('L',f.size,0).copy()) if False else f
    f.paste(im,(cx-w//2,cy-h//2)); rows.append(f.crop((180,330,1740,1120)))
S=Image.new('RGB',(1560,790*2+16),(22,23,26)); [S.paste(r,(0,i*806)) for i,r in enumerate(rows)]; S.save(O+'png/R8_1_compact_over_Subaru.png'); print(S.size)
