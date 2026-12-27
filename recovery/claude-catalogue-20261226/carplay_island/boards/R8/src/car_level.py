"""Brings the car study to the rule for parts that never move: highlights at most 0.35, p95 at most 0.20."""
import sys, numpy as np
from PIL import Image
src, dst = sys.argv[1:3]; g = float(sys.argv[3]) if len(sys.argv) > 3 else .58
a = np.asarray(Image.open(src).convert('RGBA'), np.float32)/255; rgb, al = a[..., :3], a[..., 3:]
l = np.where(rgb <= .04045, rgb/12.92, ((rgb + .055)/1.055)**2.4); y = l @ np.array([.2126, .7152, .0722], np.float32)
k = np.where(y > 1e-5, .35*(1 - np.exp(-y*g/.35))/np.maximum(y, 1e-5), g)[..., None]; o = np.clip(l*k, 0, 1)
s = np.where(o <= .0031308, 12.92*o, 1.055*o**(1/2.4) - .055); yo = (o @ np.array([.2126, .7152, .0722], np.float32))[al[..., 0] > .5]
Image.fromarray(np.round(np.concatenate([s, al], -1)*255).astype(np.uint8)).save(dst); print('p95 %.3f max %.3f' % (np.percentile(yo, 95), yo.max()))
