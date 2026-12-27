// 30: the unit HP as heavy as MAX (2.5:1 at the glance), four-figure power set smaller so it clears the G ring; compact: numerals 2 px further from the lit rim
import fs from 'node:fs';
let s = fs.readFileSync('gen5.mjs', 'utf8'); const rep = (a, b) => { if (s.split(a).length !== 2) throw new Error('not once: ' + a.slice(0, 60)); s = s.replace(a, b); };
rep("T(String(st.hp), rx - 42, 108, 45, { ...J, w: 600, c: '#F4F6F8', a: 'end' }) + T('HP', rx, 108, 23, { ...J, w: 700, c: CAPT, a: 'end' })", "T(String(st.hp), rx - 50, 108, st.hp > 999 ? 36 : 45, { ...J, w: 600, c: '#F4F6F8', a: 'end' }) + T('HP', rx, 108, 26, { ...J, w: 900, c: CAPT, a: 'end', ls: -0.3 })");
rep("(sh ? 1.35 : 1)", "(sh ? (K.compact ? 1.12 : 1.35) : 1)");
rep("lim = (K.compact ? 184.5 : 182.5) - sw / 2;", "lim = (K.compact ? 182.5 : 182.5) - sw / 2;");
fs.writeFileSync('gen5.mjs', s);
