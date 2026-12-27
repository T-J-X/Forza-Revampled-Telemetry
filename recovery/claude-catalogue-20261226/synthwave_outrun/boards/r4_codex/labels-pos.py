from pathlib import Path
import numpy as np
from PIL import Image
root=Path(__file__).resolve().parent
for vv in ['cockpit','hood','compact','gtr']:
    for st in ['cruise','shift']:
        key=f'{vv}_{st}.png'
        folder='ref4k' if vv=='gtr' else 'r4k'
        def frame(at):
            with Image.open(root/at/key) as img:
                return np.asarray(img.crop((1050,1680,2780,2060))).astype('int16')[:,:,:3]
        a,b=frame(folder),frame('letters195')
        mask=np.abs(a-b).max(axis=2)>3
        yy,xx=np.nonzero(mask)
        def runs(arr,step):
            u=np.unique(arr)
            return np.split(u,np.where(np.diff(u)>step)[0]+1) if u.size else []
        print(key)
        for row in runs(yy,6):
            use=mask[row,:]
            result=[]
            for group in runs(np.where(use)[1],7):
                result.append([int(group[0]+1050),int(row[0]+1680),int(group[-1]-group[0]+1),int(row[-1]-row[0]+1)])
            print(result)
