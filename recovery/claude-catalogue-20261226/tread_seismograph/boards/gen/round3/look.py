# Composite the look-dev renders on black (with the knee) and print luminance numbers per job.
import sys, numpy as np
from PIL import Image
def dec(v): return np.where(v<=0.04045, v/12.92, ((v+0.055)/1.055)**2.4)
def enc(v): return np.where(v<=0.0031308, v*12.92, 1.055*np.clip(v,0,None)**(1/2.4)-0.055)
def load(p):
    import cv2
    im=cv2.imread(p, cv2.IMREAD_UNCHANGED).astype(np.float32)/65535.0
    return im[...,[2,1,0,3]]
def knee(lin,k=.12,c=.35):
    y=(lin*[.2126,.7152,.0722]).sum(-1); out=np.where(y>k,k+(c-k)*(1-np.exp(-(y-k)/(c-k))),y)
    return lin*(out/np.maximum(y,1e-6))[...,None]
if __name__=='__main__':
    for n in sys.argv[1:]:
        try: im=load(f'out/{n}.png')
        except ImportError:
            raise
        a=im[...,3:]; lin=knee(dec(im[...,:3])); y=(lin*[.2126,.7152,.0722]).sum(-1)
        m=im[...,3]>0.5; v=y[m]
        print(n, im.shape, 'lum p5 %.4f p50 %.4f p95 %.3f max %.3f' % tuple(np.percentile(v,[5,50,95,100])), 'lit(>.01) %.0f%%' % (100*(v>.01).mean()))
        Image.fromarray((np.clip(enc(lin*a),0,1)*255+.5).astype(np.uint8)).save(f'out/{n}_black.png')
