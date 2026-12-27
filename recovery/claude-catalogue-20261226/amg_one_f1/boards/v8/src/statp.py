# statp.py <dir of 1440 mixes>: relative luminance of the parts that never change, by region (frame, ledge, plinth, sill)
import sys,cv2,numpy as np
D=sys.argv[1]; lin=lambda v: np.where(v<=.04045,v/12.92,((v+.055)/1.055)**2.4); S=['01_idle','02_mid_cruise','03_build_up','04_shift']
A=[cv2.imread(f'{D}/{s}.png').astype(np.float32)/255. for s in S]; d=np.max([np.abs(A[0]-a).max(-1) for a in A[1:]],0); L=np.mean([lin(a)@np.array([.0722,.7152,.2126]) for a in A],0); st=(d<=3/255.)&(L>.002)
Y,X=np.mgrid[0:560,0:1440]; x,y=X-720,Y-320; glass=np.zeros((560,1440),np.uint8); cv2.rectangle(glass,(32,17),(1408,532),1,-1)
R={'top edge':(y<-290)&(np.abs(x)<640),'left edge':(x<-690)&(y>-260)&(y<170),'right edge':(x>690)&(y>-260)&(y<170),'corners':((np.abs(x)>640)&((y<-260)|(y>170))),'sill':(y>=207)&(np.abs(x)>235)&(np.abs(x)<=640),'plinth':(y>=196)&(np.abs(x)<=235),'ledge':(y>80)&(y<190)&(np.abs(x)<690),'rest of the room':(y<=80)&(y>=-290)&(np.abs(x)<690)}
print('%-18s %8s %7s %7s %7s %7s'%('region','lit px','median','p95','p99','max'))
for n,m in list(R.items())+[('all static',np.ones_like(st))]:
    q=L[st&m]
    if len(q): print('%-18s %8d %7.3f %7.3f %7.3f %7.3f'%(n,len(q),np.median(q),*np.percentile(q,[95,99]),q.max()))
