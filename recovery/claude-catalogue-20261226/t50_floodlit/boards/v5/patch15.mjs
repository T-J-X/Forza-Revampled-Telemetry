import fs from 'node:fs';
let t = fs.readFileSync('gen5.mjs', 'utf8');
const rep = (a, b, all) => { if (!t.includes(a)) throw new Error('missing: ' + a.slice(0, 90)); t = all ? t.split(a).join(b) : t.replace(a, () => b); };
const cut = (a, b, s) => { const i = t.indexOf(a), j = t.indexOf(b, i + 1); if (i < 0 || j < 0) throw new Error('cut: ' + a.slice(0, 60)); t = t.slice(0, i) + s + t.slice(j); };
// ---- switches as the driver sees them (ref_08, 2x): black plate with three lobes, long ribbed knobs leaning in to the vanishing point, middle one furthest out
rep('const KX = 672, KNOBS = [10, 104, 198];', "const CAPS = [[698, 25], [723, 115], [706, 205]], LEAN = [-33, -21], LOBES = CAPS.map(([x, y]) => [x + LEAN[0], y + LEAN[1]]);");
cut('const carrier = o => {', 'function wing(side, st) {', `const carrier = (o, mid = o) => {                    // right edge: a lobe round each knob's foot with soft valleys; left edge straight
  const R = [41 + o, 41 + mid, 41 + o], pts = [], y0 = LOBES[0][1] - R[0], y1 = LOBES[2][1] + R[2], xl = 632 - Math.min(o, 1);
  for (let y = y0; y <= y1 + 0.01; y += 1) { let x = y < LOBES[0][1] || y > LOBES[2][1] ? 636 : 664 + Math.min(o, mid); LOBES.forEach(([bx, by], i) => { const d = R[i] ** 2 - (y - by) ** 2; if (d > 0) x = smax(x, bx + Math.sqrt(d), 13); }); pts.push([x, Math.min(y, y1)]); }
  return \`M\${f(xl)} \${f(y0 + 13)} Q\${f(xl)} \${f(y0)} \${f(xl + 13)} \${f(y0)} \` + pts.map(p => \`L\${f(p[0])} \${f(p[1])}\`).join(' ') + \` L\${f(xl + 13)} \${f(y1)} Q\${f(xl)} \${f(y1)} \${f(xl)} \${f(y1 - 13)} Z\`;
};
`);
cut('  // carrier: bead-blasted aluminium', '  // rail under the screen', `  // switch plate: a satin aluminium nacelle behind a black anodised plate with a thin polished edge on its upper and lower lobes
  s += \`<path d="\${carrier(9, 1)}" fill="#000" fill-opacity="0.7" transform="translate(2,7)" filter="url(#b5)"/><path d="\${carrier(9, 1)}" fill="url(#alu)"/><g clip-path="url(#carrR)"><rect x="620" y="-60" width="140" height="310" fill="#fff" filter="url(#blast)" opacity="0.09"/><path d="\${carrier(5, 0)}" fill="none" stroke="#C2CBD4" stroke-width="5" stroke-opacity="0.22" filter="url(#b2)"/></g>\`;
  s += \`<path d="\${carrier(1.5)}" fill="url(#edge)"/><path d="\${carrier(0)}" fill="url(#plate)"/></g>\`;
`);
rep('<clipPath id="carrR"><path d="${carrier(0)}"/>', '<clipPath id="carrR"><path d="${carrier(9, 1)}"/>');
rep('<linearGradient id="alu" x1="0" y1="-30" x2="0" y2="244" gradientUnits="userSpaceOnUse"><stop offset="0" stop-color="#727C86"/><stop offset="0.35" stop-color="#525B64"/><stop offset="0.75" stop-color="#3A4149"/><stop offset="1" stop-color="#22272D"/></linearGradient>',
 '<linearGradient id="alu" x1="0" y1="-46" x2="0" y2="236" gradientUnits="userSpaceOnUse"><stop offset="0" stop-color="#7C8792"/><stop offset="0.12" stop-color="#626D78"/><stop offset="0.35" stop-color="#454E57"/><stop offset="0.8" stop-color="#4A545E"/><stop offset="1" stop-color="#262C33"/></linearGradient>' +
 '<linearGradient id="edge" x1="0" y1="-38" x2="0" y2="226" gradientUnits="userSpaceOnUse"><stop offset="0" stop-color="#97A1AC"/><stop offset="0.24" stop-color="#7A858F"/><stop offset="0.34" stop-color="#2A3036"/><stop offset="0.62" stop-color="#22272C"/><stop offset="0.74" stop-color="#7A858F"/><stop offset="1" stop-color="#59626C"/></linearGradient>' +
 '<linearGradient id="plate" x1="0" y1="-38" x2="0" y2="226" gradientUnits="userSpaceOnUse"><stop offset="0" stop-color="#23282E"/><stop offset="0.3" stop-color="#181C20"/><stop offset="1" stop-color="#0E1114"/></linearGradient>');
cut('function knobs(side) {', '// ---- screens', `function knobs(side) {
  const icons = side < 0 ? ['fan', 'lamp', 'wipe'] : ['car', 'auto', 'sun'], R = 26, B = 22.5;
  return CAPS.map(([x, y], i) => {
    const bx = LEAN[0] * side, by = LEAN[1], dir = Math.atan2(by, bx), pt = (r, a, o = [0, 0]) => \`\${f(o[0] + r * Math.cos(a))} \${f(o[1] + r * Math.sin(a))}\`;
    let s = \`<g transform="translate(\${x * side},\${y})">\`;
    s += \`<circle cx="\${f(bx + 4 * side)}" cy="\${f(by + 8)}" r="\${B + 5}" fill="#000" fill-opacity="0.85" filter="url(#b5)"/><circle cx="\${bx}" cy="\${by}" r="\${B}" fill="#07080A"/>\`;
    // the visible flank of the barrel: 26 ribs that run back to its foot, brightest where it faces the key
    for (let k = 0; k < 26; k++) { const a = dir + (k - 12.5) * 7.4 * Math.PI / 180, h = 2.5 * Math.PI / 180, up = 0.07 + 0.93 * bell(a * 180 / Math.PI + 90, 90 + (-86) + 0, 30) + 0.18 * bell(a * 180 / Math.PI + 90, 90 + (side < 0 ? -20 : 200), 40);
      s += \`<path d="M\${pt(B, a - h, [bx, by])} L\${pt(R, a - h)} L\${pt(R, a + h)} L\${pt(B, a + h, [bx, by])} Z" fill="\${ramp([[0, '#0B0D0F'], [0.5, '#2C333A'], [1, '#707B86']], up)}"/>\`; }
    // cap: a rolled rim, a recessed face, the icon and an unlit index dot
    s += \`<circle r="\${R}" fill="#0A0C0E"/><path d="\${arc(R - 1.2, -80, 60)}" stroke="#6A747E" stroke-width="1.6" stroke-opacity="0.9" fill="none"/><path d="\${arc(R - 1.2, 60, 280)}" stroke="#252A30" stroke-width="1.6" fill="none"/><circle r="21.6" fill="#050607"/><circle r="20.8" fill="url(#capf)"/><path d="\${arc(20.6, 110, 250)}" stroke="#39414A" stroke-width="1" fill="none"/>\`;
    s += \`<circle cy="-15" r="1.7" fill="#5A636C"/>\`;
    s += icons[i] === 'auto' ? T('AUTO', 0, 3.6, 8.8, { font: 'Michroma', c: CAPT }) : \`<g stroke="\${CAPT}" stroke-linecap="round" transform="translate(0,1.5) scale(0.86)">\${ICON[icons[i]]}</g>\`;
    return s + '</g>' + (side < 0 || i === 0 ? T(side < 0 ? 'AUTO' : 'MODE', (x + LEAN[0] + 2) * side, y + LEAN[1] - 28.5, 8.2, { font: 'Michroma', c: '#646E78' }) : '');
  }).join('');
}
`);
rep('<linearGradient id="edge"', '<linearGradient id="capf" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#101317"/><stop offset="1" stop-color="#22272D"/></linearGradient><linearGradient id="edge"');
// two rows of stitches, as on the car
rep('<path d="M226 286.5 H752" stroke="#000" stroke-width="2.6" stroke-opacity="0.75"/></g><path d="M236 283.5 H744" stroke="#6F93C6" stroke-width="1.6" stroke-opacity="0.55" stroke-dasharray="7.5 4.6"/></g>', '<path d="M226 283.4 H752 M226 293.4 H752" stroke="#000" stroke-width="3.4" stroke-opacity="0.42"/></g><path d="M236 282.4 H744" stroke="#6F93C6" stroke-width="1.6" stroke-opacity="0.60" stroke-dasharray="7.5 4.6"/><path d="M241 292.4 H741" stroke="#5F82B4" stroke-width="1.6" stroke-opacity="0.50" stroke-dasharray="7.5 4.6"/></g>');
// static metal under 0.35
rep("mix('#39424B', '#A3AEB9', lit)", "mix('#39424B', '#8C96A1', lit)"); rep('stroke="#AEB8C3" stroke-width="1.2" stroke-opacity="0.7"', 'stroke="#9AA5B0" stroke-width="1.2" stroke-opacity="0.6"'); rep('stroke="#B7C1CB" stroke-width="1.3" stroke-opacity="0.75"', 'stroke="#9AA5B0" stroke-width="1.3" stroke-opacity="0.7"');
// captions that failed the glance line: larger and heavier, never brighter
rep("T('MPH', sx, 100, 26, { ...J, w: 700, c: CAPT, ls: 3 })", "T('MPH', sx, 104, 30, { ...J, w: 800, c: CAPT, ls: 3 })");
// red zone: a wider block in a wider black slot
rep('seg(184, 208, A(st.shift / 1000) - 2.4, A(st.lim / 1000) + 2.8)', 'seg(180.5, 209.5, A(st.shift / 1000) - 3.6, A(st.lim / 1000) + 3.8)');
rep('seg(K.compact ? 184 : 189, RAIL_O, A(st.shift / 1000), A(st.lim / 1000))', 'seg(K.compact ? 184 : 185.5, 206, A(st.shift / 1000) - 0.3, A(st.lim / 1000))');
rep('P(186, A(st.lim / 1000)), [x1, y1] = P(RAIL_O + 1, A(st.lim / 1000))', 'P(183.5, A(st.lim / 1000)), [x1, y1] = P(207, A(st.lim / 1000))');
// compact: a matt track under the numerals, heavier figures
rep('  // ---- the printed rail: two rings', "  if (K.compact) s += '<g clip-path=\"url(#faceC)\"><circle r=\"158\" fill=\"none\" stroke=\"#000\" stroke-width=\"50\" stroke-opacity=\"0.46\" filter=\"url(#b5)\"/></g>';\n  // ---- the printed rail: two rings");
rep('sw: K.compact ? 3 : top > 10 ? 1.4 : 1.9', 'sw: K.compact ? 4 : top > 10 ? 1.4 : 1.9');
// materials board: what each metal is on the redrawn switches
rep("the car\\'s blue on the lower dash with one stitched seam", "the car\\'s blue on the lower dash with two rows of stitches");
rep("'Knob carriers left and right'", "'The nacelles behind the switch plates'"); rep("'Pod lip and its fine teeth, polished edge'", "'Pod lip and its fine teeth, polished edge; the plates and knobs in black anodised'");
rep('<path d="M0 154 H400" stroke="#6F93C6" stroke-width="2.4" stroke-dasharray="11 7"/>', '<path d="M0 154 H400 M6 172 H400" stroke="#6F93C6" stroke-width="2.4" stroke-dasharray="11 7"/>');
rep('tag(3, 1236, 1840, 1010, 1850)', 'tag(3, 1247, 1756, 1010, 1800)');
fs.writeFileSync('gen5.mjs', t);
