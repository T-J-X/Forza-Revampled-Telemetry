# half.py <plates dir> <out dir>: the plates at half size (averaged in linear light, 16-bit), for the sequences
import sys, os, cv2, numpy as np
from concurrent.futures import ThreadPoolExecutor
S, D = sys.argv[1:3]; os.makedirs(D, exist_ok=True); cv2.setNumThreads(1)
LUT = (lambda v: np.where(v <= .04045, v / 12.92, ((v + .055) / 1.055) ** 2.4))(np.arange(65536, dtype=np.float32) / 65535.).astype(np.float32)
def one(n):
    a = LUT[cv2.imread(f'{S}/{n}', cv2.IMREAD_UNCHANGED)]; big = not n.split('_')[1].startswith(('seg', 'head')) or a.shape[1] > 1600 or n[0] == 'c' and n[1] != 'o'
    if a.shape[1] in (2880, 520): a = cv2.resize(a, (a.shape[1] // 2, a.shape[0] // 2), interpolation=cv2.INTER_AREA)
    v = np.where(a <= .0031308, a * 12.92, 1.055 * np.maximum(a, 1e-9) ** (1 / 2.4) - .055); cv2.imwrite(f'{D}/{n}', (v.clip(0, 1) * 65535 + .5).astype(np.uint16), [cv2.IMWRITE_PNG_COMPRESSION, 1]); return a.shape
with ThreadPoolExecutor(2) as ex: r = list(ex.map(one, sorted(f for f in os.listdir(S) if f.endswith('.png'))))
print(len(r), 'plates', sorted(set(r)))
