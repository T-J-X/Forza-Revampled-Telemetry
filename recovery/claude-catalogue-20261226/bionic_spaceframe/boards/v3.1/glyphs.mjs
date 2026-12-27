// Static TrueType metrics: advance and outline points of each character, in caps (cap height = 1).
import fs from 'node:fs';
export function font(file) {
  const b = fs.readFileSync(file), T = {}; const n = b.readUInt16BE(4);
  for (let i = 0; i < n; i++) { const o = 12 + 16 * i; T[b.toString('ascii', o, o + 4)] = b.readUInt32BE(o + 8); }
  const upm = b.readUInt16BE(T.head + 18), locFmt = b.readInt16BE(T.head + 50), nH = b.readUInt16BE(T.hhea + 34), capH = b.readInt16BE(T['OS/2'] + 88);
  const cm = T.cmap, m = b.readUInt16BE(cm + 2); let sub = 0; for (let i = 0; i < m; i++) { const p = b.readUInt16BE(cm + 4 + 8 * i), e = b.readUInt16BE(cm + 6 + 8 * i); if ((p === 3 && e === 1) || (p === 0 && !sub)) sub = cm + b.readUInt32BE(cm + 8 + 8 * i); }
  const seg = b.readUInt16BE(sub + 6) / 2;
  const gid = (c) => { for (let i = 0; i < seg; i++) { const end = b.readUInt16BE(sub + 14 + 2 * i); if (c <= end) { const st = b.readUInt16BE(sub + 16 + 2 * seg + 2 * i); if (c < st) return 0; const d = b.readInt16BE(sub + 16 + 4 * seg + 2 * i), ro = sub + 16 + 6 * seg + 2 * i, r = b.readUInt16BE(ro); if (!r) return (c + d) & 65535; const g = b.readUInt16BE(ro + r + 2 * (c - st)); return g ? (g + d) & 65535 : 0; } } return 0; };
  const loc = (g) => (locFmt ? b.readUInt32BE(T.loca + 4 * g) : 2 * b.readUInt16BE(T.loca + 2 * g));
  const adv = (g) => b.readUInt16BE(T.hmtx + 4 * Math.min(g, nH - 1));
  const outline = (g) => { const s = T.glyf + loc(g); if (loc(g) === loc(g + 1)) return []; let nc = b.readInt16BE(s), p = s + 10; const pts = [];
    if (nc >= 0) { let np = 0; const ends = []; for (let i = 0; i < nc; i++, p += 2) { ends.push(b.readUInt16BE(p)); np = ends[i] + 1; } p += 2 + b.readUInt16BE(p); const fl = []; while (fl.length < np) { const f = b[p++]; fl.push(f); if (f & 8) { let r = b[p++]; while (r--) fl.push(f); } }
      const co = (sh, same) => { let v = 0; return fl.map((f) => { if (f & sh) { const d = b[p++]; v += f & same ? d : -d; } else if (!(f & same)) { v += b.readInt16BE(p); p += 2; } return v; }); };
      const x = co(2, 16), y = co(4, 32); let st = 0; for (const e of ends) { pts.push(x.slice(st, e + 1).map((q, i) => ({ x: q, y: y[st + i], on: fl[st + i] & 1 }))); st = e + 1; } return pts; }
    for (;;) { const f = b.readUInt16BE(p), g2 = b.readUInt16BE(p + 2); p += 4; let dx, dy; if (f & 1) { dx = b.readInt16BE(p); dy = b.readInt16BE(p + 2); p += 4; } else { dx = b.readInt8(p); dy = b.readInt8(p + 1); p += 2; } if (f & 8) p += 2; else if (f & 64) p += 4; else if (f & 128) p += 8; for (const c of outline(g2)) pts.push(c.map((q) => ({ x: q.x + dx, y: q.y + dy, on: q.on }))); if (!(f & 32)) return pts; } };
  // Points along the real curves (quadratic), in cap heights.
  const curve = (ch) => { const g = gid(ch.codePointAt(0)), out = []; for (const c of outline(g)) { const q = []; c.forEach((a, i) => { const z = c[(i + 1) % c.length]; q.push(a); if (!a.on && !z.on) q.push({ x: (a.x + z.x) / 2, y: (a.y + z.y) / 2, on: 1 }); }); const k = q.findIndex((a) => a.on); const r = [...q.slice(k), ...q.slice(0, k)]; for (let i = 0; i < r.length;) { const a = r[i], z = r[(i + 1) % r.length]; if (z.on) { out.push([a.x, a.y]); i++; } else { const e = r[(i + 2) % r.length]; for (let t = 0; t < 1; t += .1) out.push([(1 - t) ** 2 * a.x + 2 * t * (1 - t) * z.x + t * t * e.x, (1 - t) ** 2 * a.y + 2 * t * (1 - t) * z.y + t * t * e.y]); i += 2; } } } return { adv: adv(g) / capH, pts: out.map(([x, y]) => [x / capH, y / capH]) }; };
  return { upm, capH, curve };
}
