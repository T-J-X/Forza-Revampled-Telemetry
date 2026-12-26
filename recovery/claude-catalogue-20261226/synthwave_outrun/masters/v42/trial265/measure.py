from pathlib import Path
import numpy as np, cv2
cv2.setNumThreads(1)
root=Path(__file__).parent
for part in ['cabinet','visor','small']:
    for folder in sorted((root/part/'corners').iterdir()):
        if not (folder/'beauty_0.png').exists():continue
        f=folder/'beauty_0.png'
        a=cv2.imread(str(f),-1)
        assert a.dtype==np.uint16
        H,W=a.shape[:2]
        rgb=a[:,:,2::-1].astype(np.float32)/65535.
        alpha=a[:,:,3].astype(np.float32)/65535. if a.shape[2]==4 else 1.
        lum=np.where(rgb<=.04045,rgb/12.92,((rgb+.055)/1.055)**2.4) @ np.array([.2126,.7152,.0722],np.float32)
        yy=(lum*alpha).reshape(H//2,2,W//2,2).mean((1,3))
        ylin=np.where(yy>.12,.12+.076*(1-np.exp(-np.maximum(yy-.12,0)/.076)),yy)
        top=ylin.max()
        print(part[:3],folder.name,round(float(yy.max()),3),round(float(top),4),(ylin>top-.005).sum(),((ylin>top-.01)&(ylin<=top-.005)).sum())
