"""R8.2 beside Apple's photo (reference 01) at one dial size, and the light measured round both."""
from PIL import Image, ImageDraw, ImageFont
import numpy as np
def dec(a): a=np.asarray(a)/255.; return np.where(a<=.04045,a/12.92,((a+.055)/1.055)**2.4)
B='D:/FH6/dashes/carplay_island/boards/R8_2/draft/'
A=Image.open('D:/FH6/dashes/carplay_island/references/Apple-CarPlay-Ultra-cluster-ADAS_big_2x.jpg').convert('RGB')
O=Image.open(B+'R8_2_X_apple.png').convert('RGB')
ra=np.asarray(A); ro=np.asarray(O); W=np.array([.2126,.7152,.0722])
def med(img,c,k,a,r0,r1):
    px=[img[int(round(c[1]+r*k*np.sin(np.radians(a+d)))),int(round(c[0]+r*k*np.cos(np.radians(a+d))))] for r in np.linspace(r0,r1,14) for d in np.linspace(-1.2,1.2,7)]
    return np.median(np.array(px),axis=0)
# numerals and ticks lie outside 143..153 px of ours and of Apple's same share of R
print('angle | Apple sRGB, lum | ours sRGB, lum (rev dial, head at 287 deg)')
for a in range(45,300,15):
    x=med(ra,(1335.8,552.1),168/223.,a,142,150); y=med(ro,(1192*2,290*2),2,a,142,150)
    print('%3d  %-16s %.3f   %-16s %.3f'%(a,x.astype(int).tolist(),dec(x)@W,y.astype(int).tolist(),dec(y)@W))
def edge(img,c,k,a0,a1):
    # half-height radii of the band between a0 and a1, in px of a 223 px dial
    rs=np.arange(110,235,.25); p=[]
    for r in rs:
        px=[img[int(round(c[1]+r*k*np.sin(np.radians(a)))),int(round(c[0]+r*k*np.cos(np.radians(a))))] for a in np.linspace(a0,a1,60)]
        p.append(np.median(dec(np.array(px))@W))
    p=np.array(p); top=np.median(p[(rs>142)&(rs<152)]); m=p>top/2; i=np.where(m)[0]; return rs[i[0]],rs[i[-1]],top
for n,im,c,k in (('Apple',ra,(1335.8,552.1),168/223.),('ours',ro,(2384,580),2)): print(n,'band half-height radii at 236..239 deg: %.1f to %.1f px, level %.3f'%edge(im,c,k,236,239), '| foot 76..79: %.1f to %.1f, level %.3f'%edge(im,c,k,76,79))
# one size: Apple's 168 px dial and our 223 px one
s=223/168.; w=1480; h=520
P=A.resize((int(A.width*s),int(A.height*s)),Image.LANCZOS); mx=(623.7+1335.8)/2*s; my=552*s
top=P.crop((int(mx-w/2),int(my-250),int(mx-w/2)+w,int(my-250)+h))
q=O.resize((1440,560),Image.LANCZOS); bot=Image.new('RGB',(w,h+20)); bot.paste(q,(20,-30))
S=Image.new('RGB',(w,2*h+20+8),(30,30,30)); S.paste(top,(0,0)); S.paste(bot,(0,h+8)); S.save(B+'v_vs_apple.png'); print(S.size)
