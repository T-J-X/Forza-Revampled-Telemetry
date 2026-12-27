"""Saves a graded look render as a straight-alpha 8-bit plate with half-step dither: save_plate.py <dir> <a/beauty_1> <gain> <out.png>"""
import sys; sys.path.insert(0, sys.argv[1]); from grade24 import *
p = grade(load(D + sys.argv[2] + ".png"), float(sys.argv[3])); a = np.clip(p[..., 3:], 0, 1); c = enc(np.where(a > 1e-4, p[..., :3] / np.maximum(a, 1e-4), 0)); n = np.random.default_rng(3).random(c.shape[:2] + (1,)) - .5
Image.fromarray(np.concatenate([np.clip(c * 255 + n, 0, 255), a * 255], -1).round().astype(np.uint8), "RGBA").save(sys.argv[4])
