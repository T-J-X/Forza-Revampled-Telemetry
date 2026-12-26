// Board R2.5c from R2.5b: RL18's note of 2026-12-22 (the live scale is at most 0.50 bright at idle and in cruise, full only from the shift on), and a neutral dark half of the strobe.
const fs = require('fs');
let s = fs.readFileSync(__dirname + '/gen_r25b.js', 'utf8');
const r = (a, b, n = 1) => { const c = s.split(a).length - 1; if (c !== n) throw new Error(`expected ${n}, found ${c}: ${a.slice(0, 90)}`); s = s.split(a).join(b); };
// the core: #8ABAFF is 0.48 bright; it warms toward white through the build-up and is white at the shift
r('fill="none" stroke="#FFFFFF" stroke-opacity="${lit ? 0.72 : 0.6 + 0.3 * gather}"', 'fill="none" stroke="${lit ? \'#FFFFFF\' : live}" stroke-opacity="${lit ? 0.72 : 1}"');
r("  push(`<g filter=\"url(#g16)\" mask=\"url(#part)\">`);\n  for (const a of arms) push(`<polyline", "  const live = mix('#8ABAFF', '#FFFFFF', 0.75 * gather);\n  push(`<g filter=\"url(#g16)\" mask=\"url(#part)\">`);\n  for (const a of arms) push(`<polyline");
// the heads take the same colour
const bead = s.match(/<radialGradient id="beadP".*?<\/radialGradient>/); if (!bead) throw new Error('bead'); console.log(bead[0]);
r(bead[0], '');
r('r="${(r * 1.45).toFixed(1)}" fill="url(#beadP)"/>`);', 'r="${(r * 1.45).toFixed(1)}" fill="url(#beadL)"/>`);');
r("  if (!lit && fr > 0.02) {\n", "  if (!lit && fr > 0.02) {\n    push(`<radialGradient id=\"beadL\"><stop offset=\"0\" stop-color=\"${live}\"/><stop offset=\"0.52\" stop-color=\"${live}\"/><stop offset=\"0.7\" stop-color=\"${mix(PRIMARY, '#9FD0FF', gather)}\" stop-opacity=\"0.9\"/><stop offset=\"1\" stop-color=\"${PRIMARY}\" stop-opacity=\"0\"/></radialGradient>`);\n");
// the strobe's dark half: a dim lamp, no hue
r("      if (lit) {\n        const hc = stage === 'limiter' ? WARN : PRIMARY;", "      if (stage === 'limiter') {\n        push(`<radialGradient id=\"jewelDim\"><stop offset=\"0\" stop-color=\"#8E8E8E\"/><stop offset=\"0.6\" stop-color=\"#666\"/><stop offset=\"1\" stop-color=\"#3A3A3A\"/></radialGradient><ellipse cx=\"${f2(j[0])}\" cy=\"${f2(j[1])}\" rx=\"${jw / 2}\" ry=\"${jh / 2}\" fill=\"url(#jewelDim)\" stroke=\"#D8D8D8\" stroke-width=\"2\"/>`);\n      } else if (lit) {\n        const hc = PRIMARY;");
fs.writeFileSync(__dirname + '/gen_r25c.js', s);
