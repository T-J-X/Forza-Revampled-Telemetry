# The Digital skin's frames of the shared drive (gearcurve.py), at the board's own size (1440x560), cached as PNGs:
# the proxy and the 4K encode both read this cache (the 4K scales it up). python digital_frames.py [workers]
import os,sys
S='C:/Users/Terry/AppData/Local/Temp/claude/s/754234284025/scratchpad/'; CACHE=None
def _init(cache):
    global D,CACHE
    CACHE=cache
    sys.argv=['digi6']; sys.path.insert(0,S); import digi6 as D
def _one(a):
    i,st=a; p=CACHE+f'd{i:04d}.png'
    if not os.path.exists(p):
        D.frame(dict(oil=96,fuel=58,gear=st['gear'],mph=st['mph'],rpm=st['rpm'],hp=st['power'],nm=st['torque'],boost=st['boost'],thr=st['thr'])).save(p+'.tmp.png'); os.replace(p+'.tmp.png',p)
    return i
if __name__=='__main__':
    sys.path.insert(0,S); import gearcurve as G
    CACHE=S+f'g5_digital_cache{G.FPS}_v4/'; os.makedirs(CACHE,exist_ok=True); allfr=list(G.build().values()); RG=G.RANGES['digital']; fr=[(i,f) for i,f in enumerate(allfr) if any(a*G.FPS<=i<=b*G.FPS for a,b in RG)]; n=int(sys.argv[1]) if len(sys.argv)>1 else 4
    import multiprocessing as mp
    with mp.Pool(n,initializer=_init,initargs=(CACHE,)) as pool:
        for k,i in enumerate(pool.imap_unordered(_one,fr,chunksize=4)):
            if k%100==0: print(k,len(fr),flush=True)
    print('digital frames',len(os.listdir(CACHE)))
