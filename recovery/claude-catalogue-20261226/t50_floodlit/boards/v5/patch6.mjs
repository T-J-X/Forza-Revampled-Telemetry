import fs from 'node:fs';
let t = fs.readFileSync('gen5.mjs', 'utf8');
const rep = (a, b, all) => { if (!t.includes(a)) throw new Error('missing: ' + a.slice(0, 90)); t = all ? t.split(a).join(b) : t.replace(a, () => b); };
// right screen: the ring gives way so four-digit power fits
rep("const cx = 402, cy = 124;", "const cx = 378, cy = 122, q = 76;");
rep("arc(82, 214, 506)", "arc(q, 214, 506)"); rep("arc(76, 218, 502)", "arc(q - 5.5, 218, 502)");
rep('<circle r="38" fill="none" stroke="#4A535B" stroke-width="1.2"/><path d="M-70 0 H70 M0 -70 V56"', '<circle r="35" fill="none" stroke="#4A535B" stroke-width="1.2"/><path d="M-64 0 H64 M0 -64 V52"');
rep("const gx = 50 * Math.max", "const gx = 46 * Math.max"); rep("gy = -50 * Math.max", "gy = -46 * Math.max");
rep("T(st.g, 11, 90, 30,", "T(st.g, 11, 84, 30,"); rep("T('G', 16, 90, 21,", "T('G', 16, 84, 21,");
rep("T(String(st.hp), rx - 30, 110, 48,", "T(String(st.hp), rx - 29, 108, 45,"); rep("T('HP', rx, 110, 21,", "T('HP', rx, 108, 20,");
rep(`<rect x="\${rx - 104}" y="128" width="104" height="5" rx="2.5" fill="#1B2025"/><rect x="\${rx - 104}" y="128" width="\${f(104 * Math.min(1, st.hp / st.hpMax))}" height="5" rx="2.5" fill="#E9EEF2"/><rect x="\${f(rx - 104 + 104 * Math.min(1, st.peak / st.hpMax) - 1.2)}" y="123" width="2.4" height="15" fill="#E9EEF2"/>`,
`<rect x="\${rx - 126}" y="126" width="126" height="5" rx="2.5" fill="#1B2025"/><rect x="\${rx - 126}" y="126" width="\${f(126 * Math.min(1, st.hp / st.hpMax))}" height="5" rx="2.5" fill="#E9EEF2"/><rect x="\${f(rx - 126 + 126 * Math.min(1, st.peak / st.hpMax) - 1.2)}" y="121" width="2.4" height="15" fill="#E9EEF2"/>`);
rep("T('PEAK', rx - 106, 165, 19,", "T('PEAK', rx - 126, 165, 18,");
// red zone: a lighter red with a white stop at the limiter
rep("fill=\"${L.lim ? '#FF4433' : '#F0362A'}\" fill-opacity=\"${L.lim ? 1 : L.sh ? 0.95 : 0.85}\"/>`;", "fill=\"${L.lim ? '#FF6350' : L.sh ? '#FF5A48' : '#F84C3C'}\"/>`;");
rep('stroke="#FF3A2E" stroke-width="2.6"/>`; }', 'stroke="#F2F5F8" stroke-width="2.4"/>`; }');
fs.writeFileSync('gen5.mjs', t);
