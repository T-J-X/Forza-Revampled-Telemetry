import fs from 'node:fs';
let t = fs.readFileSync('gen5.mjs', 'utf8');
const rep = (a, b) => { if (!t.includes(a)) throw new Error('missing: ' + a.slice(0, 80)); t = t.replace(a, () => b); };
rep("for (let k = 0; k < 216; k++) { const a = k * 360 / 216,", "for (let k = 0; k < 400; k++) { const a = k * 360 / 400,");
rep("s += `<path d=\"${seg(257, 263.4, a, a + 0.98)}\" fill=\"${ramp([[0, '#0A0C0E'], [0.5, '#4B545E'], [1, '#A3AEBA']], b)}\"/>`; }", "s += `<path d=\"${seg(257.6, 263.4, a, a + 0.5)}\" fill=\"${ramp([[0, '#0A0C0E'], [0.5, '#414A53'], [1, '#97A2AE']], b)}\"/>`; }");
rep("midd += `<path d=\"${d}\" stroke-opacity=\"${f(0.62 * w)}\"/>`; core += `<path d=\"${d}\" stroke-opacity=\"${f(0.70 * w)}\"/>`;", "midd += `<path d=\"${d}\" stroke-opacity=\"${f(Math.min(1, 0.95 * w))}\"/>`; core += `<path d=\"${d}\" stroke-opacity=\"${f(Math.min(1, 1.05 * w))}\"/>`;");
rep("stroke-opacity=\"${f(v > 0.5 ? 0.02 + 0.09 * (v - 0.5) : 0.10 + 0.20 * (0.5 - v))}\"/>`; }\n  s += `<g fill=\"none\" stroke-width=\"0.8\">${g}</g>`;", "stroke-opacity=\"${f(v > 0.5 ? 0.015 + 0.08 * (v - 0.5) : 0.05 + 0.15 * (0.5 - v))}\"/>`; }\n  s += `<g fill=\"none\" stroke-width=\"0.8\">${g}</g>`;");
// suede: a finer, softer nap than the leather, with a brushed direction
rep('<rect x="220" y="-150" width="450" height="130" fill="#fff" filter="url(#suede)" opacity="0.20"/>', '<rect x="180" y="-160" width="490" height="130" fill="#141922"/><rect x="180" y="-160" width="490" height="130" fill="#fff" filter="url(#suede)" opacity="0.34"/>');
fs.writeFileSync('gen5.mjs', t);
