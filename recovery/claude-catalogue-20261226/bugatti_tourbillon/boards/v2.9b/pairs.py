from PIL import Image
S='C:/Users/Terry/AppData/Local/Temp/claude/s/754234284025/scratchpad/'; o=Image.open('D:/FH6/dashes/bugatti_tourbillon/boards/v2.9b/02_mid_cruise.png').convert('RGB')
raw=Image.open('D:/FH6/dashes/bugatti_tourbillon/references/ref_02_02_sjx_fixed_hub.jpg').convert('RGB')
def pair(n,b,k):
    r=[792+(b[0]-1920)/1.0244,345+(b[1]-1759)/1.0244,792+(b[2]-1920)/1.0244,345+(b[3]-1759)/1.0244]; w,h=(b[2]-b[0])*k,(b[3]-b[1])*k
    s=Image.new('RGB',(2*w+8,h)); s.paste(raw.crop([round(v) for v in r]).resize((w,h),Image.LANCZOS),(0,0)); s.paste(o.crop(b).resize((w,h),Image.LANCZOS),(w+8,0)); s.save(S+n)
pair('c1.png',(1405,1600,1745,2075),2); pair('c2.png',(1780,1620,2060,1900),3); pair('c3.png',(1700,1900,1850,2030),5)
