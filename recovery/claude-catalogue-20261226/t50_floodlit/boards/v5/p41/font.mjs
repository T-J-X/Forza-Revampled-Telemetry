// font.mjs: glyph outlines of a TrueType font (glyf), to place numerals by their real ink instead of a guess.
import fs from 'node:fs';
export function outlines(path) {
  const b = fs.readFileSync(path), u16 = o => b.readUInt16BE(o), i16 = o => b.readInt16BE(o), u32 = o => b.readUInt32BE(o), tab = {};
  for (let i = 0, n = u16(4); i < n; i++) { const o = 12 + i * 16; tab[b.toString('latin1', o, o + 4)] = u32(o + 8); }
  const upm = u16(tab.head + 18), long = i16(tab.head + 50) === 1, nh = u16(tab.hhea + 34);
  let sub = 0; for (let i = 0, n = u16(tab.cmap + 2); i < n; i++) { const o = tab.cmap + u32(tab.cmap + 4 + i * 8 + 4); if (u16(o) === 4) sub = o; }
  const gid = c => { const sc = u16(sub + 6) / 2; for (let i = 0; i < sc; i++) { const end = u16(sub + 14 + i * 2); if (c > end) continue; const st = u16(sub + 16 + sc * 2 + i * 2); if (c < st) return 0; const d = i16(sub + 16 + sc * 4 + i * 2), ro = sub + 16 + sc * 6 + i * 2, r = u16(ro); if (!r) return (c + d) & 0xffff; const g = u16(ro + r + (c - st) * 2); return g ? (g + d) & 0xffff : 0; } return 0; };
  const adv = g => u16(tab.hmtx + Math.min(g, nh - 1) * 4), loc = g => tab.glyf + (long ? u32(tab.loca + g * 4) : u16(tab.loca + g * 2) * 2);
  const pts = g => { let o = loc(g); if (o === loc(g + 1)) return []; const nc = i16(o); if (nc < 0) throw new Error('composite glyph'); o += 10; const last = u16(o + (nc - 1) * 2) + 1; o += nc * 2; o += 2 + u16(o); const fl = []; while (fl.length < last) { const v = b[o++]; fl.push(v); if (v & 8) for (let k = b[o++]; k > 0; k--) fl.push(v); }
    const rd = (s, same) => { let v = 0; return fl.map(x => { if (x & s) v += x & same ? b[o++] : -b[o++]; else if (!(x & same)) { v += i16(o); o += 2; } return v; }); }; const X = rd(2, 16), Y = rd(4, 32); return X.map((x, i) => [x, Y[i]]); };
  // the ink of a string at a font size, as points round its own ink centre (y down), with the offsets a centred <text> needs
  return (str, size) => { const k = size / upm; let x = 0; const p = []; for (const ch of str) { const g = gid(ch.charCodeAt(0)); for (const [a, c] of pts(g)) p.push([(x + a) * k, -c * k]); x += adv(g); } const w = x * k; for (const q of p) q[0] -= w / 2;
    const bx = [Math.min(...p.map(q => q[0])), Math.max(...p.map(q => q[0]))], by = [Math.min(...p.map(q => q[1])), Math.max(...p.map(q => q[1]))], cx = (bx[0] + bx[1]) / 2, cy = (by[0] + by[1]) / 2; return { p: p.map(q => [q[0] - cx, q[1] - cy]), dx: -cx, dy: -cy, w: bx[1] - bx[0], h: by[1] - by[0] }; };
}
