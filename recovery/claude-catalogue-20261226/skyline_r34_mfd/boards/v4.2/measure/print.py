# Every printed figure on both faces of the straight-on photo: box centre, height, width in R,
# relative to the dial's centre, with the camera's roll (0.55 degrees) taken out.
import cv2, numpy as np
P="D:/FH6/dashes/skyline_r34_mfd/research/references/more/stock_cluster_straight_on_lit_qest.jpg"
im=cv2.imread(P); g=im.min(axis=2)               # white print only: the smallest channel is high
D={"tach":(776.6,766.7,301.8),"speedo":(1499.1,773.7,305.7)}
roll=np.deg2rad(0.55)
for k,(cx,cy,R) in D.items():
    m=(g>135).astype(np.uint8); m=cv2.morphologyEx(m,cv2.MORPH_CLOSE,np.ones((3,3),np.uint8))
    n,lab,st,ce=cv2.connectedComponentsWithStats(m,8); rows=[]
    for i in range(1,n):
        x,y,w,h,a=st[i]; c=(x+w/2-cx,y+h/2-cy); r=np.hypot(*c)/R
        if a<60 or r>0.86 or h>90 or w>200: continue
        X=(c[0]*np.cos(roll)+c[1]*np.sin(roll))/R; Y=(-c[0]*np.sin(roll)+c[1]*np.cos(roll))/R
        rows.append((np.degrees(np.arctan2(Y,X))%360,r,X,Y,w/R,h/R,a))
    print(k,len(rows))
    for q in sorted(rows,key=lambda q:(round(q[3],1),q[2])): print("  x %+.3f y %+.3f  w %.3f h %.3f   ang %5.1f r %.3f"%(q[2],q[3],q[4],q[5],q[0],q[1]))
