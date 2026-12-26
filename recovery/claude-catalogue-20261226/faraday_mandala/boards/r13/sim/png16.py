"""A 16-bit RGBA PNG as float 0..1 (PIL cuts such files to 8 bits)."""
import zlib, struct, numpy as np
def read(path):
    b = open(path, "rb").read(); p = 8; idat = b""; w = h = bd = ct = 0
    while p < len(b):
        n, t = struct.unpack(">I4s", b[p:p + 8]); d = b[p + 8:p + 8 + n]; p += 12 + n
        if t == b"IHDR": w, h, bd, ct, _, _, il = struct.unpack(">IIBBBBB", d); assert il == 0
        elif t == b"IDAT": idat += d
    ch = {0: 1, 2: 3, 4: 2, 6: 4}[ct]; bpp = ch * bd // 8; st = w * bpp; raw = np.frombuffer(zlib.decompress(idat), np.uint8).reshape(h, st + 1); out = np.zeros((h, st), np.uint8); prev = np.zeros(st, np.uint8)
    for y in range(h):
        f = raw[y, 0]; r = raw[y, 1:].copy()
        if f == 1: r = np.add.accumulate(r.reshape(w, bpp), axis=0, dtype=np.uint8).reshape(-1)
        elif f == 2: r = r + prev
        elif f == 3:
            r = r.reshape(w, bpp).astype(int); q = prev.reshape(w, bpp).astype(int); a = np.zeros(bpp, int)
            for x in range(w): a = (r[x] + ((a + q[x]) >> 1)) & 255; r[x] = a
            r = r.reshape(-1).astype(np.uint8)
        elif f == 4:
            R = r.reshape(w, bpp).astype(int).tolist(); Q = prev.reshape(w, bpp).astype(int).tolist(); a = [0] * bpp; c = [0] * bpp
            for x in range(w):
                q = Q[x]; o = R[x]
                for k in range(bpp):
                    pa, pb, pc = abs(q[k] - c[k]), abs(a[k] - c[k]), abs(a[k] + q[k] - 2 * c[k]); o[k] = (o[k] + (a[k] if pa <= pb and pa <= pc else q[k] if pb <= pc else c[k])) & 255
                a = o; c = q
            r = np.array(R, np.uint8).reshape(-1)
        out[y] = prev = r
    a = out.reshape(h, w, ch, bd // 8); return (a[..., 0].astype(np.float32) * 256 + a[..., 1]) / 65535 if bd == 16 else a[..., 0].astype(np.float32) / 255
