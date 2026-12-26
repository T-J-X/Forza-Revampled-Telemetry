import fs from 'node:fs';
let t = fs.readFileSync('gen5.mjs', 'utf8');
const rep = (a, b, all) => { if (!t.includes(a)) throw new Error('missing: ' + a.slice(0, 90)); t = all ? t.split(a).join(b) : t.replace(a, () => b); };
// tyre temperatures: larger, heavier, on a darker box
rep('<rect x="${f(bx - 26)}" y="${f(ty - 16)}" width="52" height="32" rx="2" fill="#12171C"/>` + T(String(v), bx, ty + 9, 25, { ...J, w: 500, c: \'#EEF2F5\' });', '<rect x="${f(bx - 29)}" y="${f(ty - 18)}" width="58" height="36" rx="2" fill="#07090B" stroke="#1C2228" stroke-width="1"/>` + T(String(v), bx, ty + 10.5, 30, { ...J, w: 600, c: \'#F4F6F8\' });');
rep("const tx = cx + sx * 31, ty = cy + sy * 48, bx = cx + sx * 74;", "const tx = cx + sx * 31, ty = cy + sy * 48, bx = cx + sx * 73;");
rep("T('°F', cx - 74, cy + 6, 16, { ...J, w: 500, c: '#8E989F' }) + T('°F', cx + 74, cy + 6, 16, { ...J, w: 500, c: '#8E989F' })", "T('°F', cx - 73, cy + 7, 20, { ...J, w: 600, c: '#A7B0B7' }) + T('°F', cx + 73, cy + 7, 20, { ...J, w: 600, c: '#A7B0B7' })");
rep("T('TYRE STATUS', cx, 236, 16, { ...J, w: 500, c: '#A7B0B7', ls: 0.6 })", "T('TYRE STATUS', cx, 236, 19, { ...J, w: 600, c: '#A7B0B7', ls: 0.4 })");
// speed and unit
rep("s += T(sp[i], sx - 33 + i * 33, 72, 58, { ...J, w: 500,", "s += T(sp[i], sx - 34 + i * 34, 72, 60, { ...J, w: 600,");
rep("s += T('MPH', sx, 96, 16, { ...J, w: 500, c: '#A7B0B7', ls: 3 });", "s += T('MPH', sx, 97, 22, { ...J, w: 600, c: '#C3CBD2', ls: 3 });");
// power, unit, peak, G
rep("T(String(st.hp), rx - 24, 112, 44, { ...J, w: 500, c: '#F4F6F8', a: 'end' }) + T('HP', rx, 112, 16, { ...J, w: 500, c: '#A7B0B7', a: 'end' })", "T(String(st.hp), rx - 30, 110, 48, { ...J, w: 600, c: '#F4F6F8', a: 'end' }) + T('HP', rx, 110, 21, { ...J, w: 600, c: '#C3CBD2', a: 'end' })");
rep("T('PEAK', rx - 104, 164, 16, { ...J, w: 500, c: '#A7B0B7', a: 'start', ls: 0.6 }) + T(String(st.peak), rx, 165, 25, { ...J, w: 500, c: '#EEF2F5', a: 'end' })", "T('PEAK', rx - 106, 165, 19, { ...J, w: 600, c: '#A7B0B7', a: 'start', ls: 0.2 }) + T(String(st.peak), rx, 167, 30, { ...J, w: 600, c: '#F4F6F8', a: 'end' })");
rep("T(st.g, -3, 87, 25, { ...J, w: 500, c: '#EEF2F5', a: 'end' }).replace('x=\"-3\"', 'x=\"10\"') + T('G', 14, 87, 16, { ...J, w: 500, c: '#A7B0B7', a: 'start' })", "T(st.g, 11, 90, 30, { ...J, w: 600, c: '#F4F6F8', a: 'end' }) + T('G', 16, 90, 21, { ...J, w: 600, c: '#C3CBD2', a: 'start' })");
rep("arc(82, 206, 514)", "arc(82, 214, 506)"); rep("arc(76, 212, 508)", "arc(76, 218, 502)");
// dial labels
rep("T('TYRE', 0, -110.5, 12.5, { c: '#C6D0DA', sw: 0.5 }) + T('TEMP', 0, -96.5, 12.5, { c: '#C6D0DA', sw: 0.5 })", "T('TYRE', 0, -107.5, 15.5, { c: '#C6D0DA', sw: 1.1 }) + T('TEMP', 0, -90.5, 15.5, { c: '#C6D0DA', sw: 1.1 })");
rep('<circle cy="-133" r="9.4" fill="#05070A"/><circle cy="-133" r="7.4"', '<circle cy="-135" r="9.4" fill="#05070A"/><circle cy="-135" r="7.4"');
rep('<circle cy="-133" r="15" fill="#FF6A2A"', '<circle cy="-135" r="15" fill="#FF6A2A"'); rep('<circle cx="-1.5" cy="-135" r="3.2"', '<circle cx="-1.5" cy="-137" r="3.2"'); rep('<circle cx="-2.2" cy="-135.4" r="1.9"', '<circle cx="-2.2" cy="-137.4" r="1.9"');
rep("T('RPM', 0, 116, 25, { c: '#C6D0DA', sw: 1.6, ls: 3 }) + T('x1000', 0, 134, 14, { c: '#C6D0DA', sw: 0.6 })", "T('RPM', 0, 116, 26, { c: '#C6D0DA', sw: 2.0, ls: 3 }) + T('x1000', 0, 136, 16.5, { c: '#C6D0DA', sw: 1.1 })");
// the red zone reads as a block of the rail, not a hairline
rep("s += `<path d=\"${seg(RAIL_I + 0.8, RAIL_O - 0.8, A(st.shift / 1000), A(st.lim / 1000))}\" fill=\"#FF2A1E\" fill-opacity=\"${L.lim ? 1 : L.sh ? 0.85 : 0.62}\"/>`;", "s += `<path d=\"${seg(190, RAIL_O - 0.4, A(st.shift / 1000), A(st.lim / 1000))}\" fill=\"${L.lim ? '#FF4433' : '#F0362A'}\" fill-opacity=\"${L.lim ? 1 : L.sh ? 0.95 : 0.85}\"/>`;");
fs.writeFileSync('gen5.mjs', t);
