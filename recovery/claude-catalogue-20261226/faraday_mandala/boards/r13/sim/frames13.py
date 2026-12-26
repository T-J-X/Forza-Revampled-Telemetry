"""The composed pictures as full 3840 x 2160 frames for the pre-check tools."""
import sys, os, numpy as np; from PIL import Image
E14, out = sys.argv[1:3]; os.makedirs(out, exist_ok=True); Z = np.load(E14 + "/board13.npz")
for k in Z.files:
    c = np.zeros((2160, 3840, 3), np.uint8); c[1515:1515 + 560, 1220:1220 + 1400] = (Z[k] * 255).round(); Image.fromarray(c).save(out + "/%s.png" % k, compress_level=1); print(k, end=" ")
