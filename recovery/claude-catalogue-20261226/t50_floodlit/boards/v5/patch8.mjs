import fs from 'node:fs';
let t = fs.readFileSync('gen5.mjs', 'utf8');
const rep = (a, b, all) => { if (!t.includes(a)) throw new Error('missing: ' + a.slice(0, 90)); t = all ? t.split(a).join(b) : t.replace(a, () => b); };
// CAPT: printing on the screens that never changes, at the 0.20 static cap; larger and heavier instead of brighter
rep("const J = { font: 'Jost' };", "const J = { font: 'Jost' }, CAPT = '#727C86';");
rep("T('°F', cx - 73, cy + 7, 20, { ...J, w: 600, c: '#A7B0B7' }) + T('°F', cx + 73, cy + 7, 20, { ...J, w: 600, c: '#A7B0B7' })", "T('°F', cx - 73, cy + 8, 23, { ...J, w: 700, c: CAPT }) + T('°F', cx + 73, cy + 8, 23, { ...J, w: 700, c: CAPT })");
rep("T('TYRE STATUS', cx, 236, 19, { ...J, w: 600, c: '#A7B0B7', ls: 0.4 })", "T('TYRE STATUS', cx, 237, 20, { ...J, w: 700, c: CAPT, ls: 0.6 })");
rep("T('MPH', sx, 97, 22, { ...J, w: 600, c: '#C3CBD2', ls: 3 })", "T('MPH', sx, 100, 26, { ...J, w: 700, c: CAPT, ls: 3 })");
rep("const stack = (x, v, redLow) => { let q = '';", "const stack = (x, v, redLow) => { let q = ''; const still = redLow && v >= 0.995;   // free roam never burns fuel: a full stack drops to the static cap\n");
rep("'#FF3A32' : '#E9EEF2') : '#1E2429'}\"/>`; } return q; };", "'#FF3A32' : still ? CAPT : '#E9EEF2') : '#1E2429'}\"/>`; } return q; };");
rep("y=\"${f(204 - k * 11)}\" width=\"14\"", "y=\"${f(205 - k * 10.6)}\" width=\"14\"");
rep('<g stroke="#A7B0B7" stroke-width="1.7" fill="none" transform="translate(${sx - 25},230)">', '<g stroke="${CAPT}" stroke-width="2" fill="none" transform="translate(${sx - 25},230)">');
rep('<g stroke="#A7B0B7" stroke-width="1.7" fill="none" transform="translate(${sx + 25},230)">', '<g stroke="${CAPT}" stroke-width="2" fill="none" transform="translate(${sx + 25},230)">');
rep('stroke="#C9D1D8" stroke-width="2.2" stroke-opacity="0.85"/>', 'stroke="${CAPT}" stroke-width="3"/>');
rep('stroke="#C9D1D8" stroke-width="1" stroke-opacity="0.45"/>', 'stroke="#3A424A" stroke-width="1.2"/>');
rep("T('G', 16, 84, 21, { ...J, w: 600, c: '#C3CBD2', a: 'start' })", "T('G', 16, 84, 24, { ...J, w: 700, c: CAPT, a: 'start' })");
rep("T(String(st.hp), rx - 29, 108, 45,", "T(String(st.hp), rx - 33, 108, 45,");
rep("T('HP', rx, 108, 20, { ...J, w: 600, c: '#C3CBD2', a: 'end' })", "T('HP', rx, 108, 23, { ...J, w: 700, c: CAPT, a: 'end' })");
rep("T('PEAK', rx - 126, 165, 18, { ...J, w: 600, c: '#A7B0B7', a: 'start', ls: 0.2 })", "T('PEAK', rx - 126, 165, 20, { ...J, w: 700, c: CAPT, a: 'start' })");
// knobs, carriers, vanes, bar
rep('stroke="#DCEBFF" stroke-width="1.7" fill="none"/>', 'stroke="#6B7F99" stroke-width="2.2" fill="none"/>');
rep('stroke="#9CC6FF" stroke-width="5" stroke-opacity="0.28"', 'stroke="#4C78B0" stroke-width="5" stroke-opacity="0.28"');
rep('stroke="#8B96A2" stroke-width="1.3" stroke-opacity="0.8" fill="none"/>`;', 'stroke="#727C86" stroke-width="1.3" stroke-opacity="0.8" fill="none"/>`;');
rep("{ font: 'Michroma', c: '#A9B3BD' }", "{ font: 'Michroma', c: CAPT }"); rep('<g stroke="#A9B3BD" stroke-linecap="round">', '<g stroke="${CAPT}" stroke-linecap="round">');
rep('fill="#98A3AE"/><path d="${carrier(0)}"', 'fill="#8792 9D"/><path d="${carrier(0)}"'.replace('8792 9D', '87929D'));
rep('fill="#A9B4C0" fill-opacity="${0.85 - 0.12 * i}"', 'fill="#949FAB" fill-opacity="${0.85 - 0.12 * i}"');
// compact captions
rep("T('MPH', -432, 112, 60, { ...J6, c: '#C3CBD2', ls: 4 })", "T('MPH', -432, 112, 60, { ...J6, w: 700, c: CAPT, ls: 4 })");
rep("T('HP', 432, 112, 60, { ...J6, c: '#C3CBD2', ls: 4 })", "T('HP', 432, 112, 60, { ...J6, w: 700, c: CAPT, ls: 4 })");
rep("const base = { shift: 8460,", "const base = { shift: 8439,");   // the review car's fallback shift point: 0.97 x 8,700
fs.writeFileSync('gen5.mjs', t);
