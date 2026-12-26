"""Glyph outlines of a static TrueType font as SVG path data (board export only)."""
import struct


class Font:
    def __init__(self, path):
        d = self.d = open(path, 'rb').read()
        n = struct.unpack('>H', d[4:6])[0]
        self.t = {d[12 + i * 16:16 + i * 16].decode(): struct.unpack('>II', d[20 + i * 16:28 + i * 16]) for i in range(n)}
        h = self.t['head'][0]
        self.upm = struct.unpack('>H', d[h + 18:h + 20])[0]
        self.long = struct.unpack('>h', d[h + 50:h + 52])[0]
        a = self.t['hhea'][0]
        self.asc, self.desc, self.gap = struct.unpack('>hhh', d[a + 4:a + 10])
        self.nh = struct.unpack('>H', d[a + 34:a + 36])[0]
        c = self.t['cmap'][0]
        self.cmap = {}
        for i in range(struct.unpack('>H', d[c + 2:c + 4])[0]):
            o = c + struct.unpack('>I', d[c + 8 + i * 8:c + 12 + i * 8])[0]
            if struct.unpack('>H', d[o:o + 2])[0] == 4:
                s = struct.unpack('>H', d[o + 6:o + 8])[0] // 2
                U = lambda p, f='H': struct.unpack(f'>{s}{f}', d[p:p + 2 * s])
                end, start, delta, ro = U(o + 14), U(o + 16 + 2 * s), U(o + 16 + 4 * s, 'h'), U(o + 16 + 6 * s)
                for k in range(s):
                    for ch in range(start[k], min(end[k], 0x3000) + 1):
                        if ro[k] == 0:
                            g = (ch + delta[k]) & 0xFFFF
                        else:
                            p = o + 16 + 6 * s + 2 * k + ro[k] + 2 * (ch - start[k])
                            g = struct.unpack('>H', d[p:p + 2])[0]
                            g = (g + delta[k]) & 0xFFFF if g else 0
                        if g:
                            self.cmap[ch] = g
                break

    def adv(self, g):
        o = self.t['hmtx'][0] + 4 * min(g, self.nh - 1)
        return struct.unpack('>H', self.d[o:o + 2])[0]

    def _loc(self, g):
        l, b = self.t['loca'][0], self.t['glyf'][0]
        a, e = struct.unpack('>II', self.d[l + 4 * g:l + 4 * g + 8]) if self.long else [2 * v for v in struct.unpack('>HH', self.d[l + 2 * g:l + 2 * g + 4])]
        return b + a, e - a

    def contours(self, g):
        o, n = self._loc(g)
        if n == 0:
            return []
        d = self.d
        nc = struct.unpack('>h', d[o:o + 2])[0]
        p = o + 10
        if nc < 0:
            out = []
            while True:
                fl, gi = struct.unpack('>HH', d[p:p + 4]); p += 4
                if fl & 1:
                    dx, dy = struct.unpack('>hh', d[p:p + 4]); p += 4
                else:
                    dx, dy = struct.unpack('>bb', d[p:p + 2]); p += 2
                m = [1, 0, 0, 1]
                F = lambda q: struct.unpack('>h', d[q:q + 2])[0] / 16384
                if fl & 8:
                    m[0] = m[3] = F(p); p += 2
                elif fl & 0x40:
                    m[0], m[3] = F(p), F(p + 2); p += 4
                elif fl & 0x80:
                    m = [F(p + 2 * i) for i in range(4)]; p += 8
                out += [[(x * m[0] + y * m[2] + dx, x * m[1] + y * m[3] + dy, on) for x, y, on in c] for c in self.contours(gi)]
                if not fl & 0x20:
                    return out
        ends = struct.unpack(f'>{nc}H', d[p:p + 2 * nc]); p += 2 * nc
        p += 2 + struct.unpack('>H', d[p:p + 2])[0]
        np_ = ends[-1] + 1
        fl = []
        while len(fl) < np_:
            f = d[p]; p += 1
            fl.append(f)
            if f & 8:
                fl += [f] * d[p]; p += 1
        def axis(short, same):
            nonlocal p
            v, out = 0, []
            for f in fl:
                if f & short:
                    v += d[p] if f & same else -d[p]; p += 1
                elif not f & same:
                    v += struct.unpack('>h', d[p:p + 2])[0]; p += 2
                out.append(v)
            return out
        xs = axis(2, 16); ys = axis(4, 32)
        out, a = [], 0
        for e in ends:
            out.append([(xs[i], ys[i], bool(fl[i] & 1)) for i in range(a, e + 1)]); a = e + 1
        return out

    def path(self, text, x, y, size, anchor='middle', sx=1.0, ls=0.0):
        """Path data with the baseline at y."""
        k = size / self.upm
        gs = [self.cmap.get(ord(ch), 0) for ch in text]
        w = sum(self.adv(g) * k for g in gs) + ls * len(gs)
        pen = {'middle': -w / 2, 'start': 0.0, 'end': -w}[anchor]
        P = lambda q: f'{x + (pen + q[0] * k) * sx:.2f} {y - q[1] * k:.2f}'
        out = []
        for g in gs:
            for c in self.contours(g):
                pts = []
                for i, q in enumerate(c):
                    r = c[(i + 1) % len(c)]
                    pts.append(q)
                    if not q[2] and not r[2]:
                        pts.append(((q[0] + r[0]) / 2, (q[1] + r[1]) / 2, True))
                s = next(i for i, q in enumerate(pts) if q[2])
                pts = pts[s:] + pts[:s] + [pts[s]]
                d, i = f'M{P(pts[0])}', 1
                while i < len(pts):
                    if pts[i][2]:
                        d += f'L{P(pts[i])}'; i += 1
                    else:
                        d += f'Q{P(pts[i])} {P(pts[i + 1])}'; i += 2
                out.append(d + 'Z')
            pen += self.adv(g) * k + ls
        return ''.join(out)
