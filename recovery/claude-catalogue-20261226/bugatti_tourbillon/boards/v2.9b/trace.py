"""v2.9b: the real cluster traced on ref 02 (cyan), and our v2.9a plate geometry (red), same scale."""
import math
from PIL import Image, ImageDraw, ImageFont
D='D:/FH6/dashes/bugatti_tourbillon/'
S=3; X0,Y0,X1,Y1=290,110,1300,645
ref=Image.open(D+'references/ref_02_02_sjx_fixed_hub.jpg').convert('RGB').crop((X0,Y0,X1,Y1))
base=ref.resize((ref.width*S,ref.height*S),Image.LANCZOS)
C=(792,345); R=205.0           # real centre dial, ref px
L=(452,487,137); RT=(1139,478,133)
def mk(): 
    im=base.copy(); return im,ImageDraw.Draw(im)
def p(x,y): return ((x-X0)*S,(y-Y0)*S)
def circ(d,c,r,col,w=3): a=p(c[0]-r,c[1]-r); b=p(c[0]+r,c[1]+r); d.ellipse([a,b],outline=col,width=w)
def poly(d,pts,col,w=3): q=[p(*t) for t in pts]; d.line(q+[q[0]],fill=col,width=w)
CY=(0,255,255)
im,d=mk()
for f in (1.0,0.72,0.60,0.42): circ(d,C,R*f,CY)
circ(d,(L[0],L[1]),L[2],CY); circ(d,(RT[0],RT[1]),RT[2],CY)
for s in ((390,443),(513,450),(456,548)): circ(d,s,49,CY)
TRI=[[(583,232),(485,290),(571,342)],[(630,508),(600,586),(697,572)],[(1003,232),(1102,292),(1012,342)],[(962,506),(985,582),(895,568)]]
for t in TRI: poly(d,t,CY)
im.save(D+'boards/v2.9b/trace_real.png')
im,d=mk(); k=R/210.0; RED=(255,60,60)
def o(x,y): return (C[0]+x*k,C[1]+y*k)
for f in (1.0,0.68,0.48): circ(d,C,R*f,RED)
for t in ([(-240,-206.2),(-318,-113.8),(-236,-80.2)],[(-200,138),(-126,62.6),(-88.2,150)]):
    for sx in (1,-1): poly(d,[o(x*sx,y) for x,y in t],RED)
for x,y in ((-406,16.4),(-291.2,22),(-343,131.2)): pass
for (x,y,r) in ((210,-150,120),(-210,-150,120)): circ(d,o(x,y),r*k,RED,2)
im.save(D+'boards/v2.9b/trace_ours_v2.9a.png')
