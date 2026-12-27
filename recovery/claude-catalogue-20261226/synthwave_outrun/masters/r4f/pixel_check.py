from pathlib import Path
from PIL import Image
import numpy as np
root=Path(__file__).resolve().parent
for name,target in [('bright',.96),('dim',.45)]:
    image=np.asarray(Image.open(root/('field_'+name+'.png')).convert('RGB'))
    tile=np.asarray(Image.open(root/('slot_'+name+'.png')).convert('RGB'))
    assert image.shape==(96,144,3) and tile.shape==(12,12,3)
    assert np.array_equal(np.tile(tile,(8,12,1)),image)
    c=image.astype('float64')/255
    linear=np.where(c>.04045,((c+.055)/1.055)**2.4,c/12.92)
    avg=linear.mean((0,1))
    assert avg.max()-avg.min()<.0001
    v=linear.mean((1,2)).reshape(-1,4)
    inter=v[:,2:].mean()/v[:,:2].mean()
    assert abs(inter-target)<.006
    print(name,'linear RGB mean',avg.round(5),'dark to peak',round(inter,5),'all 96 repeats agree')
