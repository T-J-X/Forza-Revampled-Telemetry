"""read_out.py: the film scene's layers as linear arrays times 2^-3; first test: does my run of the film's scene give al-0900?"""
import os; os.environ['OPENCV_IO_ENABLE_OPENEXR']='1'
import numpy as np, cv2, sys, glob
S='C:/Users/Terry/AppData/Local/Temp/claude/s/754234284025/scratchpad/film/'
def exr(n):
    im=np.load(S+OUT+'/'+n+'.npy').astype(np.float32); return im[...,:3]/8., im[...,3]
OUT=os.environ.get('LAYERS','out2')
enc=lambda l:np.where(l<=.0031308,l*12.92,1.055*np.clip(l,0,1)**(1/2.4)-.055)
def save(n,lin): cv2.imwrite(S+n,(enc(np.clip(lin,0,1))[...,::-1]*255+.5).astype(np.uint8))
lum=lambda c:c@np.array([.2126,.7152,.0722],np.float32)
if __name__=='__main__':
    m,a=exr('a_like_al0900' if OUT=='out' else 'a_ortho'); f=np.load(S+'al0900_lin.npy'); print('mine',m.shape,'film',f.shape); save('repro.png',m)
    for name,(x,y,w,h) in dict(housing=(2700,520,100,60),movement=(1650,500,480,460),pod_l=(600,1000,60,60),ring=(1870,215,1,1),housing2=(1000,700,80,60),rim_r=(3100,900,60,60)).items():
        p,q=lum(m[y:y+h,x:x+w]),lum(f[y:y+h,x:x+w]); print(f'{name:9s} mine p5 {np.percentile(p,5):.4f} med {np.median(p):.4f} p95 {np.percentile(p,95):.4f} | film p5 {np.percentile(q,5):.4f} med {np.median(q):.4f} p95 {np.percentile(q,95):.4f}')
    d=np.abs(enc(np.clip(m,0,1))-enc(np.clip(f,0,1))).max(-1)*255; print('difference of 255: mean %.2f, median %.2f, p90 %.2f; share under 6: %.3f'%(d.mean(),np.median(d),np.percentile(d,90),(d<6).mean()))
    g=[cv2.cvtColor((enc(np.clip(x,0,1))*255).astype(np.float32),cv2.COLOR_RGB2GRAY) for x in(m,f)]
    for n,(x,y,w,h) in dict(left=(560,900,500,500),right=(2700,900,500,500),top=(1500,60,700,300)).items():
        s,r=cv2.phaseCorrelate(g[0][y:y+h,x:x+w],g[1][y:y+h,x:x+w],cv2.createHanningWindow((w,h),cv2.CV_32F)); print('shift',n,[round(v,2) for v in s],round(r,3))
    cv2.imwrite(S+'repro_diff.png',np.clip(d*4,0,255).astype(np.uint8))
