# Minimal reader for Blender's uncompressed multilayer EXR (single or multi part, half/float scanlines).
import struct, numpy as np
def read(path):
    b=open(path,'rb').read(); assert b[:4]==b'\x76\x2f\x31\x01'; ver=struct.unpack('<I',b[4:8])[0]; multi=bool(ver&0x1000); p=8
    def cstr(p):
        e=b.index(b'\0',p); return b[p:e].decode(),e+1
    parts=[]
    while True:
        h={}
        while b[p]!=0:
            n,p=cstr(p); t,p=cstr(p); sz=struct.unpack('<i',b[p:p+4])[0]; p+=4; h[n]=(t,b[p:p+sz]); p+=sz
        p+=1
        if not h: break
        parts.append(h)
        if not multi: break
    out={}
    metas=[]
    for h in parts:
        assert h['compression'][1][0]==0,'compressed'
        c=h['channels'][1]; q=0; ch=[]
        while c[q]!=0:
            e=c.index(b'\0',q); nm=c[q:e].decode(); q=e+1; ty=struct.unpack('<i',c[q:q+4])[0]; q+=16; ch.append((nm,ty))
        x0,y0,x1,y1=struct.unpack('<4i',h['dataWindow'][1]); H=y1-y0+1; W=x1-x0+1
        n=struct.unpack('<i',h['chunkCount'][1])[0] if 'chunkCount' in h else H
        metas.append((ch,x0,y0,W,H,n,h.get('name',('',b''))[1].decode()))
    offs=[]
    for m in metas:
        offs.append(np.frombuffer(b,'<u8',m[5],p)); p+=8*m[5]
    for m,o in zip(metas,offs):
        ch,x0,y0,W,H,n,nm=m
        arr={c:np.zeros((H,W),np.float32) for c,_ in ch}
        for f in o:
            q=int(f)+(4 if multi else 0); y,sz=struct.unpack('<ii',b[q:q+8]); q+=8
            for c,ty in ch:
                k=2 if ty==1 else 4; arr[c][y-y0]=np.frombuffer(b,{0:'<u4',1:'<f2',2:'<f4'}[ty],W,q); q+=k*W
        for c in arr: out[(nm+'|' if multi else '')+c]=arr[c]
    return out
def groups(path):
    """{'Combined': HxWx4 premultiplied linear, '<light>': HxWx3}"""
    a=read(path); g={}
    for k,v in a.items():
        k=k.split('|')[-1]; parts=k.split('.'); c=parts[-1]; name=parts[-2] if len(parts)>1 else ''
        g.setdefault(name,{})[c]=v
    out={}
    for n,d in g.items():
        if all(c in d for c in 'RGB'):
            out[n.replace('Combined_','')]=np.dstack([d['R'],d['G'],d['B']]+([d['A']] if 'A' in d else []))
    return out
if __name__=='__main__':
    import sys
    a=read(sys.argv[1]); print(list(a)[:8],len(a)); g=groups(sys.argv[1])
    s=sum(v for k,v in g.items() if k!='Combined'); C=g['Combined']
    print({k:(v.shape,float(v.mean())) for k,v in g.items()}); print('sum of groups vs combined', float(np.abs(s-C[...,:3]).mean()), float(C[...,:3].mean()))
