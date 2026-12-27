import fs from 'node:fs';
let t = fs.readFileSync('gen5.mjs', 'utf8');
const rep = (a, b, all) => { if (!t.includes(a)) throw new Error('missing: ' + a.slice(0, 90)); t = all ? t.split(a).join(b) : t.replace(a, () => b); };
// ---- light adds in linear light, one colour per lamp
rep("const file64 = p =>", `const BLUE = [0.085, 0.40, 1.0], AMBER = [1.0, 0.27, 0.03], REDL = [1.0, 0.035, 0.015];
const enc = v => { v = Math.max(0, Math.min(1, v)); return v <= 0.0031308 ? 12.92 * v : 1.055 * v ** (1 / 2.4) - 0.055; };
const tone = c => '#' + c.map(v => Math.round(255 * enc(1 - Math.exp(-Math.max(0, v)))).toString(16).padStart(2, '0')).join('');   // soft shoulder: strong light pales, as in ref_01
const add = (...cs) => [0, 1, 2].map(i => cs.reduce((z, c) => z + c[i], 0)), mul = (c, k) => c.map(v => v * k), lerp3 = (a, b, u) => a.map((v, i) => v + (b[i] - v) * u);
const smooth = u => { u = Math.max(0, Math.min(1, u)); return u * u * (3 - 2 * u); };
const file64 = p =>`);
rep("const LAMPS = [{ a: 326, w: 0.85 }, { a: 62, w: 1 }, { a: 96, w: 0.5 }, { a: 178, w: 0.55 }, { a: 208, w: 0.4 }, { a: 292, w: 0.45 }];",
"const LAMPS = [{ a: 326, w: 0.85, o: 0 }, { a: 62, w: 1, o: 0.12 }, { a: 96, w: 0.5, o: 0.34 }, { a: 178, w: 0.55, o: 0.72 }, { a: 208, w: 0.4, o: 0.6 }, { a: 292, w: 0.45, o: 0.28 }];   // o: when the lamp turns amber in the build-up, from the top down");
// stage light
const i0 = t.indexOf('// ---- the light of each stage'), i1 = t.indexOf('function pod(st, L, top) {');
t = t.slice(0, i0) + `// ---- the light of each stage: rest blue, amber runs down from 12 o'clock through the build-up, steady amber at the shift, red wall on the limiter
function light(st) {
  const lim = !!st.limiter, sh = !lim && st.rpm >= st.shift;
  const t = lim || sh ? 1 : Math.max(0, Math.min(1, (st.rpm - 0.9 * st.shift) / (0.1 * st.shift)));
  const glow = lim ? 0.80 : sh ? 1.25 : 0.92;
  const col = LAMPS.map(l => lerp3(BLUE, AMBER, smooth((t - l.o) / 0.28))), wcol = lim ? LAMPS.map(() => REDL) : col;
  const wallAt = (a, k) => { let c = [0, 0, 0]; LAMPS.forEach((l, i) => { c = add(c, mul(wcol[i], l.w * (bell(a, l.a, 24) * 1.7 + bell(a, l.a, 62) * 0.34))); }); return tone(add(mul(c, k * glow), [0.004, 0.006, 0.009])); };
  return { lim, sh, t, on: !lim || st.on !== false, glow, col, wcol, wallAt, ring: lim ? tone(mul(REDL, 2.4)) : tone(mul(AMBER, 2.0)), warm: t };
}
` + t.slice(i1);
rep("function defs(L) {", "function defs(L) {\n  const faceAmb = LAMPS.reduce((c, l, i) => add(c, mul(L.col[i], l.w * L.glow)), [0, 0, 0]);");
rep('<stop offset="0" stop-color="${L.base0}"/><stop offset="0.72" stop-color="${L.base1}"/><stop offset="1" stop-color="${L.base2}"/>', '<stop offset="0" stop-color="${tone(add(mul(faceAmb, 0.0075), [0.002, 0.003, 0.005]))}"/><stop offset="0.72" stop-color="${tone(add(mul(faceAmb, 0.0032), [0.0015, 0.002, 0.004]))}"/><stop offset="1" stop-color="${tone(add(mul(faceAmb, 0.0016), [0.001, 0.0015, 0.003]))}"/>');
rep('<stop offset="0" stop-color="${L.face}" stop-opacity="${f(0.55 * l.w * L.glow)}"/><stop offset="0.25" stop-color="${L.deep}" stop-opacity="${f(0.42 * l.w * L.glow)}"/><stop offset="1" stop-color="${L.deep}" stop-opacity="0"/>', '<stop offset="0" stop-color="${tone(mul(L.col[i], 0.9))}" stop-opacity="${f(Math.min(1, 0.50 * l.w * L.glow))}"/><stop offset="0.25" stop-color="${tone(mul(L.col[i], 0.32))}" stop-opacity="${f(0.40 * l.w * L.glow)}"/><stop offset="1" stop-color="${tone(mul(L.col[i], 0.2))}" stop-opacity="0"/>');
// wall
const w0 = t.indexOf('  const wI = a =>'), w1 = t.indexOf("  s += `<circle r=\"${FACE + 0.6}\"");
t = t.slice(0, w0) + "  s += conic(FACE, 213.2, 240, a => L.wallAt(a, 0.20)) + conic(213, 219.2, 240, a => L.wallAt(a, 0.42)) + conic(219, 225, 240, a => L.wallAt(a, 0.72)) + conic(224.8, 231.4, 240, a => L.wallAt(a, 1.15));\n" + t.slice(w1);
rep("stroke=\"${mix(L.wallHi, '#FFFFFF', 0.25)}\" stroke-width=\"1.1\"", "stroke=\"${tone(add(mul(L.wcol[1], 1.6), [0.5, 0.5, 0.5]))}\" stroke-width=\"1.1\"");
// streaks
rep("  let wide = '', midd = '', core = '';\n  for (const l of LAMPS) for (const opp of [false, true]) {", "  let wide = '', midd = '', core = '';\n  for (const [li, l] of LAMPS.entries()) for (const opp of [false, true]) {\n    const cw = tone(mul(L.col[li], 0.16)), cm = tone(mul(L.col[li], 0.55)), cc = tone(add(mul(L.col[li], 1.35), [0.04, 0.05, 0.05]));");
rep("wide += `<path d=\"${d}\" stroke-opacity", "wide += `<path d=\"${d}\" stroke=\"${cw}\" stroke-opacity");
rep("midd += `<path d=\"${d}\" stroke-opacity", "midd += `<path d=\"${d}\" stroke=\"${cm}\" stroke-opacity");
rep("core += `<path d=\"${d}\" stroke-opacity", "core += `<path d=\"${d}\" stroke=\"${cc}\" stroke-opacity");
rep('<g stroke="${L.deep}" stroke-width="34" fill="none" filter="url(#b9)">${wide}</g><g stroke="${mix(L.deep, L.face, 0.45)}" stroke-width="11" fill="none" filter="url(#b5)">${midd}</g><g stroke="${L.face}" stroke-width="3.2" fill="none" filter="url(#b2)">${core}</g>', '<g stroke-width="34" fill="none" filter="url(#b9)">${wide}</g><g stroke-width="11" fill="none" filter="url(#b5)">${midd}</g><g stroke-width="3.2" fill="none" filter="url(#b2)">${core}</g>');
// printing: neutral ink that takes a little of the light
rep("const ink = mix('#B9D4EC', '#FFD9BE', L.t)", "const ink = mix('#BCD3E8', '#F2D8C6', L.t)");
// blocks
const b0 = t.indexOf('    const a = A(q), side = sgn =>'), b1 = t.indexOf("  // tyre-cold lens");
t = t.slice(0, b0) + `    const a = A(q), flank = sgn => { let c = [0, 0, 0]; LAMPS.forEach((l, i) => { const d = ((l.a - a) % 360 + 540) % 360 - 180; if (Math.sign(d) === sgn) c = add(c, mul(L.wcol[i], l.w * Math.exp(-((d / 60) ** 2)))); }); return tone(add(mul(c, 0.85 * L.glow), [0.012, 0.015, 0.018])); };
    s += \`<g transform="rotate(\${f(a)})"><rect x="-8" y="-214" width="16" height="32" rx="2" fill="#000" fill-opacity="0.75" filter="url(#b2)"/>\`;
    s += \`<rect x="-5.6" y="-219" width="11.2" height="33" fill="#05070A"/><rect x="-5.6" y="-219" width="2" height="33" fill="\${flank(-1)}"/><rect x="3.6" y="-219" width="2" height="33" fill="\${flank(1)}"/>\`;
    s += \`<rect x="-3.6" y="-219" width="7.2" height="28.4" fill="#27313B"/><rect x="-3.6" y="-219" width="7.2" height="10" fill="\${L.wallAt(a, 0.30)}" fill-opacity="0.55"/><rect x="-3.6" y="-190.8" width="7.2" height="4.4" fill="\${L.wallAt(a, 0.9)}"/><path d="M-3.6 -219 V-190.6 M3.6 -219 V-190.6" stroke="#8A96A2" stroke-width="0.8" stroke-opacity="0.7"/></g>\`;
  }
` + t.slice(b1);
// needle
rep("fill=\"${mix('#FFFFFF', L.face, 0.10)}\"", "fill=\"${mix('#FFFFFF', tone(mul(L.col[1], 2)), 0.10)}\"");
rep("fill=\"${mix('#A9B6C3', L.face, 0.18)}\"", "fill=\"${mix('#A9B6C3', tone(mul(L.col[0], 2)), 0.16)}\"");
// cap chamfer
const c0 = t.indexOf("  s += conic(CAP - 7, CAP, 200,"), c1 = t.indexOf("  s += `<circle r=\"${CAP - 6.6}\" fill=\"url(#capg)\"/>");
t = t.slice(0, c0) + "  s += conic(CAP - 7, CAP, 200, a => tone(add(mul(L.col[1], 1.15 * bell(a, 62, 42) * L.glow), mul(L.col[0], 0.75 * bell(a, 326, 32) * L.glow), mul(L.col[3], 0.30 * bell(a, 190, 50) * L.glow), [0.016, 0.019, 0.023])));\n" + t.slice(c1);
rep("const c = L.wall, w = L.t >= 1 ? 6 : 4.5;", "const c = L.ring, w = L.t >= 1 ? 6 : 4.5;");
// numerals: smaller on scales past 10, as the real 0 to 13 needs
rep("  for (let q = 0; q <= top; q++) { const [x, y] = P(NUM_R, A(q)); s += T(String(q), x, y + NUM_CAP / 2 + 1, NUM_CAP / 0.72, { c: '#000', op: 0.55, sw: 7 })", "  const cap = top > 10 ? 18.5 : NUM_CAP, nr = top > 10 ? 171 : NUM_R;\n  for (let q = 0; q <= top; q++) { const [x, y] = P(nr, A(q)); s += T(String(q), x, y + cap / 2 + 1, cap / 0.72, { c: '#000', op: 0.55, sw: 7 })");
rep("+ T(String(q), x, y + NUM_CAP / 2 + 1, NUM_CAP / 0.72, { c: '#C6D0DA', sw: 1.9 }); }", "+ T(String(q), x, y + cap / 2 + 1, cap / 0.72, { c: '#C6D0DA', sw: top > 10 ? 1.4 : 1.9 }); }");
// fuel and tyre stacks: white until the state needs a colour
rep("const on = k < Math.round(v * 9), low = redLow ? k === 0 : k === 8;", "const on = k < Math.round(v * 9), low = redLow ? v < 0.15 : k === 8 && v > 0.95;");
rep("fill=\"${low ? (on ? '#FF3A32' : '#4A1512') : on ? '#E9EEF2' : '#1E2429'}\"", "fill=\"${on ? (low ? '#FF3A32' : '#E9EEF2') : '#1E2429'}\"");
fs.writeFileSync('gen5.mjs', t);
