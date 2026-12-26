import fs from 'node:fs';
let t = fs.readFileSync('gen5.mjs', 'utf8');
const rep = (a, b, all) => { if (!t.includes(a)) throw new Error('missing: ' + a.slice(0, 90)); t = all ? t.split(a).join(b) : t.replace(a, () => b); };
const line = n => new RegExp(`^const ${n} = .*$`, 'm');
const set = (n, v) => { if (!line(n).test(t)) throw new Error('no ' + n); t = t.replace(line(n), () => `const ${n} = '${v}';`); };
// measured on ref_08 (crest 242 above the centre at dx 254, 186 at dx 766; 35 px thick at the pod) and shaped on ref_02 (the bend at the outer end)
set('BROW', 'M186 -208 C212 -234 236 -243 268 -242 C420 -238 580 -222 690 -200 C732 -191 754 -170 755 -134 L754 -78 C753 -54 742 -46 722 -46 L640 -46 C614 -46 603 -58 598 -80 C586 -134 552 -166 498 -177 C420 -191 330 -198 250 -199 L186 -199 Z');
set('CREST', 'M204 -217 C230 -231 250 -231 270 -230 C420 -226 578 -210 686 -188 C722 -180 741 -162 742 -130 L741 -80');
set('UNDER', 'M186 -199 L250 -199 C330 -198 420 -191 498 -177 C552 -166 586 -134 598 -80 C603 -58 614 -46 640 -46 L722 -46');
set('ROOF', 'M190 -200 L250 -200 C330 -199 420 -192 498 -178 C552 -167 586 -135 598 -81 L598 -62 L582 -62 C574 -116 542 -146 490 -157 C414 -171 330 -178 250 -179 L190 -179 Z');
set('VENT', 'M264 -155 C340 -154 420 -148 478 -137 C528 -127 555 -105 563 -75 Q565 -66 555 -66 L262 -66 Q246 -66 248 -80 L252 -145 Q253 -155 264 -155 Z');
rep("const VENT = ", "const FRAME = 'M190 -181 L250 -181 C330 -180 414 -173 490 -159 C542 -148 575 -118 584 -62 L190 -62 Z';\nconst SILL = 'M222 270 L734 270 Q750 270 748 285 L743 306 Q739 319 724 319 L268 319 Q250 319 240 304 Z';\nconst VENT = ");
rep('<clipPath id="browR">', '<clipPath id="sillR"><path d="${SILL}"/></clipPath><clipPath id="browR">');
rep('<linearGradient id="leath"', '<linearGradient id="frm" x1="0" y1="-182" x2="0" y2="-62" gradientUnits="userSpaceOnUse"><stop offset="0" stop-color="#0B0D10"/><stop offset="0.10" stop-color="#2A3036"/><stop offset="0.24" stop-color="#1A1E23"/><stop offset="1" stop-color="#20262B"/></linearGradient><linearGradient id="sil" x1="0" y1="270" x2="0" y2="319" gradientUnits="userSpaceOnUse"><stop offset="0" stop-color="#1D4384"/><stop offset="0.22" stop-color="#143266"/><stop offset="0.65" stop-color="#0A1C3C"/><stop offset="1" stop-color="#040A16"/></linearGradient><linearGradient id="leath"');
// smooth nappa: a finer, much quieter grain
rep('<filter id="grainD" x="0" y="0" width="100%" height="100%" color-interpolation-filters="sRGB"><feTurbulence type="fractalNoise" baseFrequency="0.30"', '<filter id="grainD" x="0" y="0" width="100%" height="100%" color-interpolation-filters="sRGB"><feTurbulence type="fractalNoise" baseFrequency="0.62"');
rep('<filter id="grainL" x="0" y="0" width="100%" height="100%" color-interpolation-filters="sRGB"><feTurbulence type="fractalNoise" baseFrequency="0.30"', '<filter id="grainL" x="0" y="0" width="100%" height="100%" color-interpolation-filters="sRGB"><feTurbulence type="fractalNoise" baseFrequency="0.62"');
const a = t.indexOf('  // vent: a black cavity, a suede roof'), b = t.indexOf('  // satin bar between vent and screen');
t = t.slice(0, a) + `  // vent: a satin frame, a black cavity, three bright vanes
  s += \`<g transform="\${m}"><path d="\${FRAME}" fill="url(#frm)"/><path d="\${VENT}" fill="url(#cavity)" stroke="#000" stroke-width="3"/>\`;
  s += \`<g clip-path="url(#ventR)">\${[319, 420, 516].map((x, i) => \`<rect x="\${x - 5}" y="-156" width="12" height="96" fill="#000"/><rect x="\${x}" y="-156" width="3.4" height="96" fill="#39424B"/><rect x="\${x}" y="-156" width="1.3" height="96" fill="#949FAB" fill-opacity="\${0.85 - 0.12 * i}"/>\`).join('')}<path d="M240 -152 C340 -152 420 -146 478 -134 C528 -124 552 -102 560 -72" stroke="#000" stroke-width="12" stroke-opacity="0.8" fill="none" filter="url(#b5)"/></g>\`;
  s += \`<path d="M258 -64.4 H558 Q566 -65 564.6 -74" stroke="#7B8691" stroke-width="1.3" stroke-opacity="0.7" fill="none"/>\`;
  // the hood's underside, where the lamps sit: black suede in the brow's shadow
  s += \`<path d="\${ROOF}" fill="#0B0D11"/><g clip-path="url(#roofR)"><rect x="180" y="-210" width="440" height="160" fill="#141820"/><rect x="180" y="-210" width="440" height="160" fill="#fff" filter="url(#nap)" opacity="0.12"/><rect x="180" y="-210" width="440" height="160" fill="#fff" filter="url(#suede)" opacity="0.20"/><path d="\${UNDER}" stroke="#000" stroke-width="15" stroke-opacity="0.75" fill="none" filter="url(#b2)"/></g>\`;
` + t.slice(b);
const c = t.indexOf('  // brow: navy leather over a padded roll'), d = t.indexOf('  s += knobs(side);\n  return s;');
t = t.slice(0, c) + `  // brow: smooth navy leather over a padded roll that bends down at its outer end (ref_02)
  s += \`<g transform="\${m}"><path d="\${BROW}" fill="#000" transform="translate(0,6)" fill-opacity="0.7" filter="url(#b5)"/><path d="\${BROW}" fill="url(#leath)"/><g clip-path="url(#browR)">\`;
  const key = side < 0 ? 1 : 0.8;
  s += \`<path d="\${UNDER}" stroke="#02040A" stroke-width="40" stroke-opacity="0.9" fill="none" filter="url(#b9)"/>\`;
  s += \`<path d="\${CREST}" stroke="#4C5F82" stroke-width="26" stroke-opacity="\${f(0.70 * key)}" fill="none" filter="url(#b9)" transform="translate(0,5)"/>\`;
  s += \`<path d="\${CREST}" stroke="#90A6C6" stroke-width="9" stroke-opacity="\${f(0.50 * key)}" fill="none" filter="url(#b5)" transform="translate(0,1)"/>\`;
  s += \`<rect x="160" y="-250" width="610" height="220" fill="#fff" filter="url(#grainD)" opacity="0.16"/><rect x="160" y="-250" width="610" height="220" fill="#fff" filter="url(#grainL)" opacity="0.05"/>\`;
  // the leather gathers on the inside of the bend
  s += \`<g filter="url(#b1)" stroke-linecap="round">\${Array.from({ length: 19 }, (_, i) => { const w = (-86 + i * 4.3) * Math.PI / 180, r0 = 101, r1 = 112 + 16 * (((i * 37) % 11) / 11), p = (r, q) => \`\${f(500 + r * Math.cos(w + q))} \${f(-79 + r * Math.sin(w + q))}\`, e = Math.sin(Math.PI * i / 18); return \`<path d="M\${p(r0, 0)} Q\${p((r0 + r1) / 2, 0.012)} \${p(r1, 0.004)}" stroke="#000" stroke-width="1.8" stroke-opacity="\${f(0.55 * e)}" fill="none"/><path d="M\${p(r0, 0.02)} Q\${p((r0 + r1) / 2, 0.032)} \${p(r1, 0.024)}" stroke="#8CA3C6" stroke-width="1.1" stroke-opacity="\${f(0.26 * e)}" fill="none"/>\`; }).join('')}</g></g></g>\`;
  // the lower dash: the car's blue suede with its row of stitches, the foot the display stands on
  s += \`<g transform="\${m}"><path d="\${SILL}" fill="url(#sil)"/><g clip-path="url(#sillR)"><rect x="210" y="262" width="550" height="64" fill="#fff" filter="url(#nap)" opacity="0.14"/><rect x="210" y="262" width="550" height="64" fill="#fff" filter="url(#suede)" opacity="0.20"/><path d="M214 270 H760" stroke="#000" stroke-width="9" stroke-opacity="0.75" filter="url(#b2)"/><path d="M226 286.5 H752" stroke="#000" stroke-width="2.6" stroke-opacity="0.75"/></g><path d="M236 283.5 H744" stroke="#7FA6DC" stroke-width="1.7" stroke-opacity="0.62" stroke-dasharray="7.5 4.6"/></g>\`;
` + t.slice(d);
fs.writeFileSync('gen5.mjs', t);
