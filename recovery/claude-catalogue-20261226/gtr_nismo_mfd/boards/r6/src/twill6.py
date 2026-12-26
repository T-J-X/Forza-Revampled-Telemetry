"""Face v6 prototype: v5 with the car's diagonal, no resin lines, flecks and dark tows tuned to ref_01."""
import sys, numpy as np
from PIL import Image
src=open('twill5.py').read().split('n = 512;')[0]
exec(src)
def twill(n=512,tows=64,S=3302,JIT=0.09,DARK=0.52,GL=0.55,LO=0.30,DV=0.75,SOFT=0.7,PATCH=0.35,SH=0.05):
    cell=n/tows
    y,x=np.mgrid[0:n,0:n].astype(np.float64); x+=.5; y+=.5
    uu=x/n; vv=y/n
    u=x/cell+2*JIT*fbm(uu,vv,16,S+1); v=y/cell+2*JIT*fbm(uu,vv,16,S+2)
    i=np.floor(u).astype(np.int64); j=np.floor(v).astype(np.int64); fu=u-i; fv=v-j
    m=np.mod(i+j,4); warp=m<2
    tow=np.where(warp,i,j)
    al=np.where(warp,vv,uu); ac=np.where(warp,uu,vv)
    ga=n*2//3; gl=n//2
    s1=vnoise(ac*ga,al*gl,ga,gl,S+11); s2=vnoise(ac*ga,al*gl,ga,gl,S+12)
    glint=np.clip((s1*s2-0.36)/0.4,0,1)**1.2
    shade=(1-SH)+2*SH*h32(((tow.astype(np.int64)&M)*2654435761^np.where(warp,0x5157,0xa3e1))&M)
    # lit area: 2 cells along x per row; soften toward the dark neighbours over SOFT px
    # distance to the lit float's two long edges (its left and right ends in x) and to its row ends in y
    left=np.where(m==0,fu,np.where(m==1,fu+1,9)); right=np.where(m==0,2-fu,np.where(m==1,1-fu,9))
    # the pair (m==0,m==1) sits side by side in x: i+j=0,1
    dx=np.minimum(left,right)*cell
    soft=np.clip(0.45+0.55*dx/SOFT,0,1)
    lit=shade*soft*(0.62*(LO+(1-LO)*s1*1.15)+GL*glint)
    patch=1+PATCH*2*fbm(uu,vv,32,S+21,2)
    dark=DARK**2.2*0.62*shade*patch*((1-DV)+DV*2*s1*(0.5+0.5*s2)*1.25)
    val=np.where(warp,lit,dark)
    val=val/np.percentile(val,99.9); val=np.clip(val,0,1)
    return np.where(val<=0.0031308,val*12.92,1.055*val**(1/2.4)-0.055)
if __name__=='__main__':
    kw=dict(a.split('=') for a in sys.argv[2:]); kw={k:float(v) for k,v in kw.items()}
    f=twill(**kw); Image.fromarray((f*255+.5).astype(np.uint8)).save(sys.argv[1])
    lin=np.where(f<=0.04045,f/12.92,((f+0.055)/1.055)**2.4)
    r=[]
    for (py,px) in [(40,40),(200,300),(400,120),(100,420),(300,200)]:
        p=lin[py:py+63,px:px+52]; a=np.percentile(p,[95,5,75,25]); r.append((a[0]/max(a[1],1e-4),a[2]/max(a[3],1e-4)))
    r=np.array(r); sd=lambda a,b:np.abs(a-b).mean()
    print('patch p95/p5 %.1f-%.1f p75/p25 %.1f-%.1f | 32px shift %.3f random %.3f | edge %.3f'%(r[:,0].min(),r[:,0].max(),r[:,1].min(),r[:,1].max(),sd(f,np.roll(f,32,1)),sd(f,np.roll(np.roll(f,37,0),211,1)),np.abs(f[:,0]-f[:,-1]).mean()))
