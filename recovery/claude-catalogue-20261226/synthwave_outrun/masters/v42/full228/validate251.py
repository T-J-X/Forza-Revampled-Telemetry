from pathlib import Path
import json,re,cv2,hashlib,numpy as np
cv2.setNumThreads(1)
q=Path(__file__).parent;master=q.parents[1]
def sha(f):return hashlib.sha256(f.read_bytes()).hexdigest()
def rows(f):return json.loads(f.read_text(encoding='utf-8-sig'))
def read(f):return f.read_text(encoding='utf-8-sig')
for base,table,count in [(master,'masters',30),(q/'ready','set',39)]:
    lines=read(q/(table+'.sha256')).splitlines()
    for line in lines:
        h,name=line.split('  ',1)
        assert sha(base/name)==h.lower(),name
    assert len(lines)==count
    print('Verified',len(lines),table)
for n in ('abs_stipple','p22_powder'):
    for suffix,edge in [('',4096),('_base',1024)]:
        p=master/'r4f'/(n+suffix+'.png');im=cv2.imread(str(p),-1)
        assert im.shape[:2]==(edge,edge)
        print(p.name,im.shape,im.dtype,sha(p)[:12])
for branch,count in [('wall',24),('motion246',24),('sweep247',42)]:
    info=rows(q/branch/'signals.json')
    assert len(info)==count and all(not r['newClip'] and not r['spill'] for r in info)
    print(branch,len(info),'no additional clipped channel and no output on zero coverage')
for n in ['cabinet','visor','small']:
    for suffix in ('','_rim'):
        stem=n+suffix
        keys=[cv2.imread(str(q/'ready'/(stem+'_k'+str(i)+'.png')),-1) for i in range(3)]
        for i,a in enumerate(keys):
            assert a.shape[2]==4 and a.dtype==np.uint8
            assert (q/'film'/(stem+'_k'+str(i)+'-film.png')).is_file()
            assert sha(q/'film'/(stem+'_k'+str(i)+'.png'))==sha(q/'ready'/(stem+'_k'+str(i)+'.png'))
        z=keys[0][:,:,3]
        delta=max(int(cv2.absdiff(z,a[:,:,3]).max()) for a in keys)
        count=int(((z>0)&(z<255)).sum())
        print(stem, 'partial edge samples',count,'maximum key-to-key alpha change',delta)
        assert 'yes board' in read(q/'wall/checks'/(stem+'-warning.txt'))
        s=read(q/'sweep247'/(stem+'-static.txt'))
        assert 'static over 15 pictures' in s and 'static structure stays at or below 0.2 (p95): yes' in s
for f in ('slot_bright.png','slot_dim.png'):
 a=cv2.imread(str(q/'ready'/f),-1)
 assert a.shape[:2]==(12,12)
 print(f,'shape',a.shape,'colour codes',len(np.unique(a[:,:,:3].reshape(-1,3),axis=0)))
print('Verified 18 film comparisons, all six warning transitions and all six 15-frame static checks.')
