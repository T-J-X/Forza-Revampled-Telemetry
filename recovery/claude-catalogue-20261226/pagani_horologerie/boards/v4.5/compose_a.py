"""Composites a board state with its transparency, with or without the outside frame.
  python -I compose_a.py STATE PLATE.png OUT.png            PLATE.png: 1440 x 560, straight alpha (hw_k0.png or bare_k0.png)
Mixes like compose.ps1 (encoded colours), so both pictures of one state stay comparable."""
import json, os, sys
import cv2, numpy as np
HERE = os.path.dirname(os.path.abspath(__file__))
def load(f):
    im = cv2.imread(f, -1); im = im.astype(np.float32) / (65535. if im.dtype == np.uint16 else 255.)
    if im.shape[2] == 3: im = np.dstack([im, np.ones(im.shape[:2], np.float32)])
    im[..., :3] *= im[..., 3:]; return im                     # premultiplied
def over(out, im, x, y, w, h, deg):
    H, W = im.shape[:2]; s = 4; r = int(np.ceil(np.hypot(w, h) / 2)) + 3; cx, cy = x + w / 2, y + h / 2; X, Y = int(cx) - r, int(cy) - r
    if deg == 0 and (w, h) == (W, H): X, Y, box = int(x), int(y), im
    else:
        a = np.radians(deg); c, d = np.cos(a), np.sin(a); k = w / W * s; l = h / H * s
        M = np.float32([[c * k, -d * l, 0], [d * k, c * l, 0]]); ctr = M[:, :2] @ [W / 2 - .5, H / 2 - .5]; M[:, 2] = [(cx - X) * s - .5 - ctr[0], (cy - Y) * s - .5 - ctr[1]]
        box = cv2.resize(cv2.warpAffine(im, M, (2 * r * s, 2 * r * s), flags=cv2.INTER_CUBIC), (2 * r, 2 * r), interpolation=cv2.INTER_AREA); box = np.clip(box, 0, 1)
    p = out[Y:Y + box.shape[0], X:X + box.shape[1]]; p[:] = box + p * (1 - box[..., 3:])
def main():
    state, plate, dst = sys.argv[1:4]; out = np.zeros((2160, 3840, 4), np.float32)
    layers = json.load(open(f"{HERE}/{state}.layers.json", encoding="utf-8-sig"))
    for top in (False, True):
        for l in layers:
            if l["top"] != top: continue
            f = plate if l["file"].startswith("hw_") else os.path.join(HERE, "assets", l["file"]); over(out, load(f), l["x"], l["y"], l["w"], l["h"], l["deg"])
        if not top: over(out, load(f"{HERE}/live_{state}.png"), 0, 0, 3840, 2160, 0)
    a = out[..., 3:]; out[..., :3] /= np.maximum(a, 1e-4); cv2.imwrite(dst, (np.clip(out, 0, 1) * 255 + .5).astype(np.uint8)); print("composed", dst)
main()
