from PIL import Image
S='C:/Users/Terry/AppData/Local/Temp/claude/s/754234284025/scratchpad/'; o=Image.open('D:/FH6/dashes/bugatti_tourbillon/boards/v2.9b/02_mid_cruise.png').convert('RGB')
raw=Image.open('D:/FH6/dashes/bugatti_tourbillon/references/ref_02_02_sjx_fixed_hub.jpg').convert('RGB'); K=5; R=1.0244
out=Image.new('RGB',(1560,1440))
for i,box in enumerate([(460,215,615,355),(580,490,735,630)]):
    w,h=(box[2]-box[0])*K,(box[3]-box[1])*K; b=[1920+(box[0]-792)*R,1759+(box[1]-345)*R,1920+(box[2]-792)*R,1759+(box[3]-345)*R]
    out.paste(raw.crop(box).resize((w,h),Image.LANCZOS),(0,i*720)); out.paste(o.crop([round(v) for v in b]).resize((w,h),Image.LANCZOS),(785,i*720))
out.save(S+'cutr.png')
