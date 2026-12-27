# The board beside the car's photos, at one size: photo_tach, photo_speedo, photo_mfd, photo_nismo, and the metal's light.
from PIL import Image
import numpy as np
V="D:/FH6/dashes/skyline_r34_mfd/"; R=V+"research/references/"; P=V+"boards/v4.2/png/"; K=V+"boards/v4.2/check/"
o=lambda p:Image.open(p).convert("RGB"); fit=lambda im,h:im.resize((int(im.width*h/im.height),h),Image.LANCZOS)
def row(ims,h):
    v=[fit(i,h) for i in ims]; S=Image.new("RGB",(sum(i.width for i in v)+12*(len(v)-1),h),(70,70,70)); x=0
    for i in v: S.paste(i,(x,0)); x+=i.width+12
    return S
row([o(R+"more/stock_cluster_tach_closeup_qest.jpg").crop((720,220,1960,1330)),o(P+"02_mid_cruise.png").crop((1640,1550,2184,2037))],760).save(K+"photo_tach.png")
row([o(R+"more/stock_cluster_speedo_closeup_qest.jpg"),o(P+"02_mid_cruise.png").crop((2130,1550,2660,2060))],760).save(K+"photo_speedo.png")
row([o(R+"more/mfd_bezel_buttons_s30shiro.jpg"),o(R+"gtrusa_R34_Vspec_screen.jpg").crop((330,215,1240,640)),o(P+"rev_c_shift_8000.png").crop((1185,1640,1660,1935))],520).save(K+"photo_mfd.png")
n=[row([o(R+"more/night_nismo_white_meters_%s_manaboon.jpg"%a),o(P+"preset_%s.png"%b).crop((1650,1530,2650,2030))],480) for a,b in (("bulbs","NismoWhite"),("LED","NismoBlack"))]
S=Image.new("RGB",(max(i.width for i in n),972),(70,70,70)); S.paste(n[0],(0,0)); S.paste(n[1],(0,492)); S.save(K+"photo_nismo.png")
lin=lambda p:(lambda a:np.where(a<=.04045,a/12.92,((a+.055)/1.055)**2.4)@np.array([.2126,.7152,.0722]))(np.asarray(o(p)).astype(np.float32)/255)
Y,X=np.mgrid[0:2160,0:3840]; r=207; cy=1795; off=(np.hypot(X-1906.67,Y-cy)>r+4)&(np.hypot(X-2399.33,Y-cy)>r+4); out=[]
for st in ("02_mid_cruise","rev_c_shift_8000","rev_d_limiter_on"):
    l=lin(P+st+".png"); bay=(X>2000)&(X<2306)&(Y<1622)
    for nm,m in (("aluminium panel",off&(X>1690)&(X<2620)&(Y>1560)&(Y<2020)&(l>.004)&~bay),("lamp bay with the brand",bay&off&(l>.0005)),("display housing",(X>1200)&(X<1652)&(Y>1655)&(Y<1922)&~((X>1230)&(X<1542)&(Y>1693)&(Y<1877))&(l>.0005))):
        v=l[m]; out.append("%-17s %-24s median %.3f  p95 %.3f  max %.3f"%(st,nm,np.median(v),np.percentile(v,95),v.max()))
open(K+"metal.txt","w").write("\n".join(out)+"\n")
