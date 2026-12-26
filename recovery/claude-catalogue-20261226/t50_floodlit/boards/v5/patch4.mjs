import fs from 'node:fs';
let t = fs.readFileSync('gen5.mjs', 'utf8');
const rep = (a, b, all) => { if (!t.includes(a)) throw new Error('missing: ' + a.slice(0, 90)); t = all ? t.split(a).join(b) : t.replace(a, () => b); };
// the wall: separate pools under each lamp, dark between them, and a dimmer rest level (static cap)
rep("const glow = lim ? 0.80 : sh ? 1.25 : 0.92;", "const glow = lim ? 0.80 : sh ? 1.25 : 0.62 + 0.4 * t;");
rep("l.w * (bell(a, l.a, 24) * 1.7 + bell(a, l.a, 62) * 0.34)", "l.w * (bell(a, l.a, 19) * 1.75 + bell(a, l.a, 50) * 0.26)");
// suede: soft nap, a broad sheen, no pores
rep(/<filter id="suede"[\s\S]*?<\/filter>/.exec(t)[0], `<filter id="suede" x="0" y="0" width="100%" height="100%" color-interpolation-filters="sRGB"><feTurbulence type="fractalNoise" baseFrequency="0.85 0.70" numOctaves="2" seed="21"/><feColorMatrix type="matrix" values="0 0 0 0 0.60  0 0 0 0 0.68  0 0 0 0 0.80  1.6 0 0 0 -0.62"/></filter><filter id="nap" x="0" y="0" width="100%" height="100%" color-interpolation-filters="sRGB"><feTurbulence type="fractalNoise" baseFrequency="0.035 0.05" numOctaves="2" seed="5"/><feColorMatrix type="matrix" values="0 0 0 0 0.60  0 0 0 0 0.68  0 0 0 0 0.80  2.2 0 0 0 -0.95"/></filter>`);
rep('<rect x="180" y="-160" width="490" height="130" fill="#141922"/><rect x="180" y="-160" width="490" height="130" fill="#fff" filter="url(#suede)" opacity="0.34"/>', '<rect x="180" y="-160" width="490" height="130" fill="#12161D"/><rect x="180" y="-160" width="490" height="130" fill="#fff" filter="url(#nap)" opacity="0.16"/><rect x="180" y="-160" width="490" height="130" fill="#fff" filter="url(#suede)" opacity="0.13"/>');
// carrier: one scalloped outline
rep("function wing(side, st) {", `const smax = (a, b, k) => { const h = Math.max(0, k - Math.abs(a - b)) / k; return Math.max(a, b) + h * h * k / 4; };
const carrier = o => {                               // right edge: three lobes round the knobs with soft valleys; left edge straight
  const pts = [], y0 = KNOBS[0] - 42 - o, y1 = KNOBS[2] + 42 + o, R = 42 + o;
  for (let y = y0; y <= y1 + 0.01; y += 1) { let x = KX + 12 + o; const yy = Math.min(y, y1);
    if (yy < KNOBS[0]) x = KX - 40; if (yy > KNOBS[2]) x = KX - 40;
    for (const k of KNOBS) { const d = R * R - (yy - k) ** 2; if (d > 0) x = smax(x, KX + Math.sqrt(d), 14); } pts.push([x, yy]); }
  const xl = 632 - o;
  return \`M\${f(xl)} \${f(y0 + 14)} Q\${f(xl)} \${f(y0)} \${f(xl + 14)} \${f(y0)} \` + pts.map(p => \`L\${f(p[0])} \${f(p[1])}\`).join(' ') + \` L\${f(xl + 14)} \${f(y1)} Q\${f(xl)} \${f(y1)} \${f(xl)} \${f(y1 - 14)} Z\`;
};
function wing(side, st) {`);
const a0 = t.indexOf("  s += `${KNOBS.map(y => `<circle cx=\"${KX}\" cy=\"${y}\" r=\"43.6\""), a1 = t.indexOf("  s += `<g clip-path=\"url(#carrR)\">");
t = t.slice(0, a0) + "  s += `<path d=\"${carrier(1.4)}\" fill=\"#98A3AE\"/><path d=\"${carrier(0)}\" fill=\"url(#alu)\"/>`;\n" + t.slice(a1);
rep("<clipPath id=\"carrR\">${KNOBS.map(y => `<circle cx=\"${KX}\" cy=\"${y}\" r=\"42\"/>`).join('')}<rect x=\"632\" y=\"-24\" width=\"${KX - 632}\" height=\"262\" rx=\"10\"/></clipPath>", "<clipPath id=\"carrR\"><path d=\"${carrier(0)}\"/></clipPath>");
rep('<rect x="620" y="-40" width="110" height="300" fill="#fff" filter="url(#blast)" opacity="0.16"/>', '<rect x="620" y="-40" width="110" height="300" fill="#fff" filter="url(#blast)" opacity="0.10"/>');
fs.writeFileSync('gen5.mjs', t);
