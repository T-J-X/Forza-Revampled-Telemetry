from pathlib import Path
import json,sys
p=Path(__file__).parent
def load(f):return json.loads((p/f).read_text(encoding='utf-8-sig'))
reports=load('meta139.json')['result']
spec=load('sheet.json')
assert len(reports)==len(spec)==16
media={}
total=0
for entry in spec:
 key=entry['key']
 r=load(key+'-res.json')['result']
 matches=[i for i in reports if i['id']==r['id']]
 assert len(matches)==1
 board=matches[0]
 assert entry['title']==board['name'] and board['clip']
 assert all(entry[k]==board[k] for k in ('x','y','w','h'))
 pics=json.loads((p/(key+'.js')).read_text(encoding='utf-8').splitlines()[2][11:-1])
 refs=[[s[k] for k in ['name','x','y','w','h']] for s in pics]
 parts=[a[:5] for a in board['parts']]
 assert (parts==refs or parts[::-1]==refs),(key,refs[:1],parts[:1])
 for detail in board['parts']:
  name,x,y,w,h,img=detail
  hash=next(s['hash'] for s in pics if s['name']==name)
  assert img and (hash not in media or media[hash]==img),(key,detail)
  media[hash]=img
  total+=1
 assert len(parts)==entry['parts']
assert total==186 and len(set(media.values()))==len(media)
print('Confirmed',len(reports),'saved boards,',total,'named image layers,',len(media),'unique images')
(p/'media139.json').write_text(json.dumps(media,indent=2)+'\n')
