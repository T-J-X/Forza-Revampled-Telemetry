# the recipe's runtime atlases -> board plates (plates/*.png + jobs.json). usage: unpack.py <assets/clusters/tread_seismograph>
import json,sys,os,re,cv2
D=sys.argv[1]; T=json.load(open(D+'/plates.json')); os.makedirs('plates',exist_ok=True); jobs=[]
for view,a in T.items():
    im=cv2.imread(f'{D}/{view}.png',cv2.IMREAD_UNCHANGED); assert [im.shape[1],im.shape[0]]==a['size'],(im.shape,a['size'])
    for p in a['plates']:
        n=p['name']; k=re.search(r'_k(\d)$',n)
        if k and k.group(1)!='0': name=f"{n[:-3]}_{view}_k{k.group(1)}"
        else: name=(n[:-3] if k else n)+'_'+view
        m=re.match(r'stylus_(\d)$',n)
        if m: name=f'stylus_{view}_{m.group(1)}'
        x,y,w,h=p['px']; cv2.imwrite(f'plates/{name}.png',im[y:y+h,x:x+w]); jobs.append(dict(name=name,rect=p['rect']))
jobs+=[dict(name='grain_cockpit',rect=[-720,-124,1440,340]),dict(name='grain_hood',rect=[-880,-114,1760,290])]
json.dump(jobs,open('plates/jobs.json','w')); print(len(jobs),'plates')
