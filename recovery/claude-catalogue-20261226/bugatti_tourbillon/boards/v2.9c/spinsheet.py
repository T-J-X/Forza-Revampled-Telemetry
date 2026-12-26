from PIL import Image, ImageDraw, ImageFont
S='C:/Users/Terry/AppData/Local/Temp/claude/s/754234284025/scratchpad/'; ft=ImageFont.truetype('arial.ttf',22)
s=Image.new('RGB',(1520,1290),(10,10,12)); d=ImageDraw.Draw(s)
for i,(n,t) in enumerate([('02_mid_cruise','4,200 rpm: cruising'),('03_build_up','7,750 rpm: two rubies lit, steel going blue'),('04_shift','8,650 rpm: shift, every ruby lit')]):
    x,y=(i%2)*765,(i//2)*650; d.text((x+10,y+6),t,fill=(230,230,230),font=ft); s.paste(Image.open(S+f'pv/{n}.png').convert('RGB').crop((1705,1560,2135,1905)).resize((755,606),Image.LANCZOS),(x,y+36))
d.text((775,656),'Ruby at 6x: real car (left), ours (right)',fill=(230,230,230),font=ft)
raw=Image.open('D:/FH6/dashes/bugatti_tourbillon/references/ref_02_02_sjx_fixed_hub.jpg').convert('RGB')
s.paste(raw.crop((791-30,287-30,791+30,287+30)).resize((372,372),Image.LANCZOS),(765,700)); s.paste(Image.open(S+'pv/02_mid_cruise.png').convert('RGB').crop((1889,1669,1950,1730)).resize((372,372),Image.LANCZOS),(1145,700)); s.save(S+'spin.png')
