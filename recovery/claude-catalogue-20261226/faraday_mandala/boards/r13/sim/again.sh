python board13.py . pb0.png pb0.png pb0.png > again.log 2>&1; python brand13.py . pb0.png pb0.png pb0.png >> again.log 2>&1; python panels13.py . pan pb0.png > pan/log.txt 2>&1
python -c "
import numpy as np; from PIL import Image
for f, t in (('board13.npz', 'st_'), ('brand13.npz', 'br_')):
    Z = np.load(f)
    for k in Z.files: Image.fromarray((np.clip(Z[k], 0, 1) * 255).round().astype(np.uint8)).save(t + k + '.png')
"
rm -rf frames pre; python frames13.py . frames >> again.log; bash pre13.sh "$PWD/frames" "$PWD/pre" > pre13.log 2>&1; date -u +"done %T"
