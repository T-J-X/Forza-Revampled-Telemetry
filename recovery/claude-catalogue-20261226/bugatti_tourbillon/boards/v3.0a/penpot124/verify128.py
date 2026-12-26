import hashlib,json,sys,cv2
from pathlib import Path
cv2.setNumThreads(1)
folder=Path(__file__).parent
spec=json.loads((folder/'sheet.json').read_text(encoding='utf-8-sig'))
seen=set()
out=[]
for entry in spec:
 key=entry['key']
 path=folder/(key+'.png')
 if not path.exists():continue
 node=json.loads((folder/(key+'-res.json')).read_text(encoding='utf-8-sig'))['result']
 assert node['n']==entry['parts'] and node['name']==entry['title'] and node['x']==entry['x'] and node['y']==entry['y']
 assert node['id'] not in seen
 seen.add(node['id'])
 frame=folder.parent/'live122'/entry['mode']/'BugattiTourbillon'/(entry['state']+'.png')
 a=cv2.imread(str(path),-1)
 b=cv2.imread(str(frame),-1)[1515:2075,1200:2640]
 assert a.shape==(560,1440,3) and b.shape==(560,1440,4) and b[:,:,3].min()==255
 d=cv2.absdiff(a,b[:,:,:3])
 out.append(dict(key=key,board=node['id'],layers=node['n'],mismatch=int((d.max(2)>0).sum()),peak=int(d.max()),sha256=hashlib.sha256(path.read_bytes()).hexdigest(),target=hashlib.sha256(frame.read_bytes()).hexdigest()))
 if d.max()!=0:print(key,out[-1]['mismatch'],out[-1]['peak'],cv2.boundingRect(d.max(2)))
print(len(out),'boards,',sum(x['layers'] for x in out),'layers,',sum(x['mismatch'] for x in out),'changed pixels.')
if '--final' in sys.argv:
 assert len(out)==len(spec)==16 and sum(x['layers'] for x in out)==186 and sum(x['mismatch'] for x in out)==0
 (folder/'approved-exports.json').write_text(json.dumps(out,indent=1)+'\n')
