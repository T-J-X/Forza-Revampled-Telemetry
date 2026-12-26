import numpy as np
from PIL import Image
O="D:/FH6/dashes/lightpainter/boards/R3/out34/frame"
def lin(a): a=np.asarray(a,np.float32)/255; return np.where(a<=.04045,a/12.92,((a+.055)/1.055)**2.4)
def enc(a): return (np.clip(np.where(a<=.0031308,a*12.92,1.055*np.maximum(a,1e-9)**(1/2.4)-.055),0,1)*255+.5).astype(np.uint8)
for k in ["A_rest","B_buildup","B_last","C_shift","D_limiter","D_limiter_off","E_drift","G_straight"]:
    L=lin(Image.open(f"{O}/R3_compact_{k}_env.png").convert("RGB"))
    s=Image.fromarray(enc(np.stack([np.asarray(Image.fromarray(L[...,c]).resize((526,237),Image.LANCZOS)) for c in range(3)],-1)))
    f=Image.new("RGB",(3840,2160)); f.paste(s,(1667,1383)); f.save(f"{O}/R3_compact_gtr_{k}.png")
