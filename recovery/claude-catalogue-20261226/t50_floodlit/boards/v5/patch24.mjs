import fs from 'node:fs';
let t = fs.readFileSync('gen5.mjs', 'utf8');
const rep = (a, b, all) => { if (!t.includes(a)) throw new Error('missing: ' + a.slice(0, 90)); t = all ? t.split(a).join(b) : t.replace(a, () => b); };
rep("const T = (str, x, y, size, o = {}) =>", "const glyphs = outlines(ASSETS + '/fonts/michroma/Michroma-Regular.ttf');\nconst T = (str, x, y, size, o = {}) =>");
t = t.replace(/^(import [^\n]+\n)/m, m => m + "import { outlines } from './font.mjs';\n");
// numerals: every one stays inside r 182.5, measured on its own outline, so the gap to the blocks (r 190) is the same all round
const i0 = t.indexOf("  const cap = K.compact ? 42 : top > 10 ? 21.5 : NUM_CAP"), i1 = t.indexOf("  // raised steel blocks at the thousands"); if (i0 < 0 || i1 < 0) throw new Error('numerals');
t = t.slice(0, i0) + `  const cap = K.compact ? 42 : top > 10 ? 20.5 : NUM_CAP, sw = K.compact ? 5.4 : top > 10 ? 3.1 : 1.9;
  for (let q = 0; q <= top; q += K.compact && top > 10 ? 2 : 1) {
    const size = cap / 0.72, ink = glyphs(String(q), size), a = rad(A(q)), c = [Math.cos(a), Math.sin(a)], lim = (K.compact ? 184.5 : 182.5) - sw / 2;
    let lo = 90, hi = 190; for (let i = 0; i < 24; i++) { const m = (lo + hi) / 2; if (ink.p.some(p => Math.hypot(c[0] * m + p[0], c[1] * m + p[1]) > lim)) hi = m; else lo = m; }
    const x = c[0] * lo + ink.dx, y = c[1] * lo + ink.dy;
    s += T(String(q), x, y, size, { c: '#000', op: 0.55, sw: 7 }).replace('<text', '<text filter="url(#b2)"') + T(String(q), x, y, size, { c: '#C6D0DA', sw });
    if (process.env.NUMS) console.log(q, 'centre r', lo.toFixed(1), 'cap', ink.h.toFixed(1), 'width', ink.w.toFixed(1), 'x', f(x), 'y', f(c[1] * lo));
  }
` + t.slice(i1);
// raised blocks as measured: r 190 to 216, 9.6 wide
rep('<rect x="-8" y="-214" width="16" height="32" rx="2"', '<rect x="-7" y="-213" width="14" height="27" rx="2"');
rep('<rect x="-5.6" y="-219" width="11.2" height="33" fill="#05070A"/><rect x="-5.6" y="-219" width="2" height="33" fill="${flank(-1)}"/><rect x="3.6" y="-219" width="2" height="33" fill="${flank(1)}"/>', '<rect x="-4.9" y="-217" width="9.8" height="27" fill="#05070A"/><rect x="-4.9" y="-217" width="1.7" height="27" fill="${flank(-1)}"/><rect x="3.2" y="-217" width="1.7" height="27" fill="${flank(1)}"/>');
rep('<rect x="-3.6" y="-219" width="7.2" height="28.4" fill="#27313B"/><rect x="-3.6" y="-219" width="7.2" height="10" fill="${L.wallAt(a, 0.30)}" fill-opacity="0.55"/><rect x="-3.6" y="-190.8" width="7.2" height="4.4" fill="${L.wallAt(a, 0.9)}"/><path d="M-3.6 -219 V-190.6 M3.6 -219 V-190.6"', '<rect x="-3.2" y="-217" width="6.4" height="23.2" fill="#27313B"/><rect x="-3.2" y="-217" width="6.4" height="8" fill="${L.wallAt(a, 0.30)}" fill-opacity="0.55"/><rect x="-3.2" y="-193.8" width="6.4" height="3.6" fill="${L.wallAt(a, 0.9)}"/><path d="M-3.2 -217 V-193.6 M3.2 -217 V-193.6"');
rep('r="${K.compact ? 158 : 171}" fill="none" stroke="#000"', 'r="${K.compact ? 155 : 165}" fill="none" stroke="#000"');
fs.writeFileSync('gen5.mjs', t);
