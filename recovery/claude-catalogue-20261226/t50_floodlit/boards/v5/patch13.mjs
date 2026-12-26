import fs from 'node:fs';
let t = fs.readFileSync('gen5.mjs', 'utf8');
const rep = (a, b, all) => { if (!t.includes(a)) throw new Error('missing: ' + a.slice(0, 90)); t = all ? t.split(a).join(b) : t.replace(a, () => b); };
const set = (n, v) => { const r = new RegExp(`^const ${n} = .*$`, 'm'); if (!r.test(t)) throw new Error('no ' + n); t = t.replace(r, () => `const ${n} = '${v}';`); };
set('BROW', 'M186 -208 C212 -234 236 -243 268 -242 C420 -238 560 -224 652 -200 C716 -182 752 -146 756 -100 L757 -82 C756 -58 745 -47 727 -47 L682 -47 C660 -47 650 -58 644 -78 C626 -134 578 -166 510 -179 C426 -193 330 -199 250 -200 L186 -200 Z');
set('CREST', 'M204 -217 C230 -231 250 -231 270 -230 C420 -226 558 -212 648 -188 C708 -171 740 -138 744 -98 L744 -76');
set('UNDER', 'M186 -200 L250 -200 C330 -199 426 -193 510 -179 C578 -166 626 -134 644 -78 C650 -58 660 -47 682 -47 L727 -47');
set('ROOF', 'M190 -201 L250 -201 C330 -200 426 -194 510 -180 C578 -167 626 -135 644 -79 L648 -62 L628 -62 C612 -114 566 -146 502 -159 C420 -173 330 -179 250 -180 L190 -180 Z');
set('FRAME', 'M190 -182 L250 -182 C330 -181 420 -175 502 -161 C568 -148 614 -116 630 -62 L190 -62 Z');
set('VENT', 'M264 -155 C340 -154 424 -148 492 -137 C552 -126 592 -104 606 -75 Q610 -66 598 -66 L262 -66 Q246 -66 248 -80 L252 -145 Q253 -155 264 -155 Z');
set('SILL', 'M222 270 L738 270 Q754 270 752 283 L748 298 Q744 311 730 311 L266 311 Q250 311 240 299 Z');
rep('M240 -152 C340 -152 420 -146 478 -134 C528 -124 552 -102 560 -72', 'M240 -152 C340 -152 424 -146 492 -134 C550 -123 588 -102 602 -72');
rep('M258 -64.4 H558 Q566 -65 564.6 -74', 'M258 -64.4 H600 Q609 -65 606 -74');
rep('[319, 420, 516].map', '[319, 420, 521].map');
rep('<path d="M232 -62 L598 -62 Q624 -60 630 -46 L630 -36 L232 -36 Z" fill="url(#bar)"/><path d="M240 -61.4 H598"', '<path d="M232 -62 L640 -62 Q650 -60 650 -48 L650 -44 Q650 -36 640 -36 L232 -36 Z" fill="url(#bar)"/><path d="M240 -61.4 H636"');
// the gathers: fewer, softer, uneven
rep('Array.from({ length: 19 }, (_, i) => { const w = (-86 + i * 4.3) * Math.PI / 180, r0 = 101, r1 = 112 + 16 * (((i * 37) % 11) / 11), p = (r, q) => `${f(500 + r * Math.cos(w + q))} ${f(-79 + r * Math.sin(w + q))}`, e = Math.sin(Math.PI * i / 18);', 'Array.from({ length: 15 }, (_, i) => { const w = (-78 + i * 4.4 + 1.7 * Math.sin(i * 2.7)) * Math.PI / 180, r0 = 123, r1 = 131 + 13 * (((i * 37) % 11) / 11), p = (r, q) => `${f(522 + r * Math.cos(w + q))} ${f(-58 + r * Math.sin(w + q))}`, e = Math.sin(Math.PI * (i + 1) / 16) ** 1.5;');
rep('stroke="#000" stroke-width="1.8" stroke-opacity="${f(0.55 * e)}"', 'stroke="#000" stroke-width="2.2" stroke-opacity="${f(0.36 * e)}"');
rep('stroke="#8CA3C6" stroke-width="1.1" stroke-opacity="${f(0.26 * e)}"', 'stroke="#8CA3C6" stroke-width="1.4" stroke-opacity="${f(0.13 * e)}"');
// suede sill: darker, the nap carries it
rep('<stop offset="0" stop-color="#1D4384"/><stop offset="0.22" stop-color="#143266"/><stop offset="0.65" stop-color="#0A1C3C"/><stop offset="1" stop-color="#040A16"/>', '<stop offset="0" stop-color="#132B55"/><stop offset="0.3" stop-color="#0E2143"/><stop offset="0.7" stop-color="#071226"/><stop offset="1" stop-color="#03060D"/>');
rep('y1="270" x2="0" y2="319"', 'y1="270" x2="0" y2="311"');
rep('filter="url(#nap)" opacity="0.14"/><rect x="210" y="262"', 'filter="url(#nap)" opacity="0.05"/><rect x="210" y="262"');
rep('filter="url(#suede)" opacity="0.20"/><path d="M214 270 H760"', 'filter="url(#suede)" opacity="0.15"/><path d="M214 270 H760"');
rep('stroke="#7FA6DC" stroke-width="1.7" stroke-opacity="0.62" stroke-dasharray="7.5 4.6"', 'stroke="#6F93C6" stroke-width="1.6" stroke-opacity="0.55" stroke-dasharray="7.5 4.6"');
fs.writeFileSync('gen5.mjs', t);
