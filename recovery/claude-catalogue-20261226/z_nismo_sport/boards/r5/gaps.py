"""gaps between neighbours on the drawn board, in 4K px (rule: at least 10). usage: gaps.py CRUISE.png SHIFT.png"""
import sys; import numpy as np
from PIL import Image
L=lambda p:(lambda a:(np.where(a<=.04045,a/12.92,((a+.055)/1.055)**2.4)@[.2126,.7152,.0722]))(np.asarray(Image.open(p).convert('RGB'))/255.)
c,s=L(sys.argv[1]),L(sys.argv[2]); bad=0
def box(a,x0,y0,x1,y1,t): m=a[y0:y1,x0:x1]>t; ys,xs=np.where(m); return xs.min()+x0,ys.min()+y0,xs.max()+x0,ys.max()+y0
def gap(n,p,q):
    global bad; dx=max(q[0]-p[2],p[0]-q[2],0)-1; dy=max(q[1]-p[3],p[1]-q[3],0)-1; g=(max(dx,0)**2+max(dy,0)**2)**.5; bad+=g<10; print(f'{n:46} {g:5.1f} px  {"yes" if g>=10 else "NO"}')
six=box(c,1842,1786,1861,1812,.2); eight=box(c,1979,1786,1998,1812,.2); seven=box(c,1908,1764,1932,1788,.2); mark=box(c,1885,1796,1956,1822,.2) if (c[1796:1822,1885:1956]>.2).any() else None; five=box(c,1800,1844,1822,1872,.2); four=box(c,1798,1918,1822,1944,.2)
logo=(1845,1887,1995,1899) if mark else (1867,1871,1973,1915)      # with TJX's own logo no name stands above it
if mark: gap('name and 6',mark,six); gap('name and 8',mark,eight); gap('name and 7',mark,seven); gap('logo and name',logo,mark)
gap('logo and 7',logo,seven); gap('logo and x1000r/min',logo,box(c,1885,1955,1955,1972,.1)); gap('logo and 5',logo,five); gap('logo and 4',logo,four)
for n,x in (('ACCEL / BRAKE',1603),('TYRE F / TYRE R',2237)):
    up=box(c,x-45,1830,x+45,1860,.2); lo=box(c,x-45,2022,x+45,2046,.2); ci=(x-76,1864,x+76,2016)
    ring=c[1856:1872,x-6:x+7].max(1); top=1856+int(np.argmax(ring>.10)); r2=c[2008:2024,x-20:x-8].max(1); bot=2008+15-int(np.argmax(r2[::-1]>.10))
    gap(n+': label over its gauge',up,(x-76,top,x+76,bot)); gap(n+': label under its gauge',lo,(x-76,top,x+76,bot))
    fr=c[lo[3]+3:2075,x-30:x+30].mean(1); k=lo[3]+3+int(np.argmax(fr>.02)); gap(n+': lower label and the frame',lo,(x-90,k,x+90,k+3))
pill=box(s,1640,1712,1770,1832,.05); gap('gear box and the frame',pill,(1560,1704,1900,1708)); gap('gear box and ACCEL',pill,box(s,1558,1830,1648,1860,.2)); row=box(s,1778,1716,2062,1732,.1); gap('row and the frame',row,(1560,1704,2280,1708)); gap('gear box and row',pill,row)
sp=box(c,2080,1725,2288,1822,.3); km=box(c,2292,1755,2360,1790,.2); gap('speed and km/h',sp,km); gap('speed and TYRE F',sp,box(c,2192,1830,2282,1860,.2)); gap('speed and ring line',sp,(1772,1745,2068,2041))
print('under 10 px:',bad)
