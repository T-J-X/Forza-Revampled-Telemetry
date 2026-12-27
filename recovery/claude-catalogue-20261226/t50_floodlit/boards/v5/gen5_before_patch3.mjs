// T50Floodlit board v5 generator. Round 5, film-grade hardware (PLAN.md, MEASURED.md).
// Usage: node gen5.mjs <out dir> <repo>/assets
// Local coordinates: the dial centre is (0,0); y grows downwards; angles run clockwise from 12 o'clock.
// Changes from v4.1: the real silhouette (leather brows up to the pod's crest, slatted vents, satin bar, rail and struts,
// aluminium carriers with knurled knobs), a lit conical wall, raised steel blocks over a printed rail, a turned face with
// 12 lamp streaks, a smaller gear cap with a long needle, one lamp window at 12 o'clock as the only strobe, a readable brand.
import fs from 'node:fs';
const OUT = process.argv[2], ASSETS = process.argv[3];
const CX = 1920, CY = 1785;                       // dial centre on the 4K board; cockpit anchor (1920,1835) + (0,-50)
const POD = 264, LIP0 = 234, WALL1 = 228, FACE = 207, RAIL_O = 205, RAIL_I = 196.5;
const NUM_R = 166, NUM_CAP = 25, CAP = 80, NEEDLE = 197;
const START = 137, SWEEP = 271;
const SHIFT = '#FF7A2E', REST = '#A6D3FF', RED = '#FF2A1E';
const rad = d => d * Math.PI / 180, f = n => (Math.round(n * 100) / 100).toString();
const P = (r, a) => [r * Math.sin(rad(a)), -r * Math.cos(rad(a))];
const hex = c => [1, 3, 5].map(i => parseInt(c.slice(i, i + 2), 16));
const mix = (a, b, t) => { t = Math.max(0, Math.min(1, t)); return '#' + hex(a).map((v, i) => Math.round(v + (hex(b)[i] - v) * t).toString(16).padStart(2, '0')).join(''); };
const ramp = (stops, t) => { t = Math.max(0, Math.min(1, t)); for (let i = 1; i < stops.length; i++) if (t <= stops[i][0]) { const [t0, c0] = stops[i - 1], [t1, c1] = stops[i]; return mix(c0, c1, (t - t0) / (t1 - t0 || 1)); } return stops.at(-1)[1]; };
const rnd = k => { const x = Math.sin(k * 12.9898 + 4.1414) * 43758.5453; return x - Math.floor(x); };
const dA = (a, b) => { let d = ((a - b) % 360 + 540) % 360 - 180; return Math.abs(d); };
const bell = (a, c, w) => Math.exp(-((dA(a, c) / w) ** 2));
const arc = (r, a0, a1) => { const [x0, y0] = P(r, a0), [x1, y1] = P(r, a1); return `M${f(x0)} ${f(y0)}A${f(r)} ${f(r)} 0 ${a1 - a0 > 180 ? 1 : 0} 1 ${f(x1)} ${f(y1)}`; };
const seg = (r0, r1, a0, a1) => { const [x0, y0] = P(r1, a0), [x1, y1] = P(r1, a1), [x2, y2] = P(r0, a1), [x3, y3] = P(r0, a0), l = a1 - a0 > 180 ? 1 : 0; return `M${f(x0)} ${f(y0)}A${f(r1)} ${f(r1)} 0 ${l} 1 ${f(x1)} ${f(y1)}L${f(x2)} ${f(y2)}A${f(r0)} ${f(r0)} 0 ${l} 0 ${f(x3)} ${f(y3)}Z`; };
const conic = (r0, r1, n, fn) => { let s = ''; for (let k = 0; k < n; k++) { const a = 360 * k / n; s += `<path d="${seg(r0, r1, a - 0.12, a + 360 / n + 0.12)}" fill="${fn(a + 180 / n, k)}"/>`; } return s; };
const T = (str, x, y, size, o = {}) => `<text x="${f(x)}" y="${f(y)}" font-family="${o.font || 'Michroma'}" font-weight="${o.w || 400}" font-size="${f(size)}" fill="${o.c || '#E8ECEF'}" fill-opacity="${o.op ?? 1}" text-anchor="${o.a || 'middle'}" letter-spacing="${o.ls || 0}"${o.sw ? ` stroke="${o.c || '#E8ECEF'}" stroke-width="${o.sw}" stroke-linejoin="round"` : ''}>${str}</text>`;
const file64 = p => fs.readFileSync(p).toString('base64');

// Hidden lamps under the lip. The first two are the device's main lamps; the other four explain the 12 measured streaks.
const LAMPS = [{ a: 326, w: 0.85 }, { a: 62, w: 1 }, { a: 96, w: 0.5 }, { a: 178, w: 0.55 }, { a: 208, w: 0.4 }, { a: 292, w: 0.45 }];
const LR = 222, LH = 16, TILT = Math.sin(rad(9));   // lamp radius and height; the eye stands 9 degrees above the axis
const lampAt = L => { const [x, y] = P(LR, L.a); return [x, y]; };
// Where a turned (circular-grain) face reflects lamp L to the eye at radius r: one streak to the lamp, one opposite.
function streak(L, r, opp) {
  let th = L.a + (opp ? 180 : 0);
  for (let i = 0; i < 30; i++) {
    const [px, py] = P(r, th), [lx, ly] = lampAt(L), d = Math.hypot(lx - px, ly - py, LH);
    const s = Math.max(-1, Math.min(1, d * TILT * Math.sin(rad(th)) / LR)), del = Math.asin(s) * 180 / Math.PI;
    th = opp ? L.a + 180 + del : L.a - del;
  }
  return th;
}
const scaleA = (k, top) => START + SWEEP * k / top;

function defs(L) {
  return `<defs>
<filter id="b1" x="-20%" y="-20%" width="140%" height="140%"><feGaussianBlur stdDeviation="0.9"/></filter>
<filter id="b2" x="-20%" y="-20%" width="140%" height="140%"><feGaussianBlur stdDeviation="2.4"/></filter>
<filter id="b5" x="-30%" y="-30%" width="160%" height="160%"><feGaussianBlur stdDeviation="5"/></filter>
<filter id="b9" x="-30%" y="-30%" width="160%" height="160%"><feGaussianBlur stdDeviation="9"/></filter>
<filter id="b16" x="-30%" y="-30%" width="160%" height="160%"><feGaussianBlur stdDeviation="16"/></filter>
<filter id="grainD" x="0" y="0" width="100%" height="100%" color-interpolation-filters="sRGB"><feTurbulence type="fractalNoise" baseFrequency="0.30" numOctaves="3" seed="7" result="n"/><feDiffuseLighting in="n" surfaceScale="2.2" diffuseConstant="1" lighting-color="#ffffff"><feDistantLight azimuth="235" elevation="50"/></feDiffuseLighting><feColorMatrix type="matrix" values="0 0 0 0 0  0 0 0 0 0  0 0 0 0 0  -3.2 0 0 0 2.35"/></filter>
<filter id="grainL" x="0" y="0" width="100%" height="100%" color-interpolation-filters="sRGB"><feTurbulence type="fractalNoise" baseFrequency="0.30" numOctaves="3" seed="7" result="n"/><feDiffuseLighting in="n" surfaceScale="2.2" diffuseConstant="1" lighting-color="#ffffff"><feDistantLight azimuth="235" elevation="50"/></feDiffuseLighting><feColorMatrix type="matrix" values="0 0 0 0 0.62  0 0 0 0 0.73  0 0 0 0 0.90  3.4 0 0 0 -2.75"/></filter>
<filter id="suede" x="0" y="0" width="100%" height="100%" color-interpolation-filters="sRGB"><feTurbulence type="fractalNoise" baseFrequency="0.62 0.40" numOctaves="4" seed="21" result="n"/><feDiffuseLighting in="n" surfaceScale="1.9" diffuseConstant="1" lighting-color="#ffffff"><feDistantLight azimuth="250" elevation="48"/></feDiffuseLighting><feColorMatrix type="matrix" values="0 0 0 0 0.55  0 0 0 0 0.62  0 0 0 0 0.72  2.6 0 0 0 -1.7"/></filter>
<filter id="blast" x="0" y="0" width="100%" height="100%" color-interpolation-filters="sRGB"><feTurbulence type="fractalNoise" baseFrequency="0.9" numOctaves="2" seed="3" result="n"/><feDiffuseLighting in="n" surfaceScale="0.9" diffuseConstant="1.1" lighting-color="#ffffff"><feDistantLight azimuth="235" elevation="58"/></feDiffuseLighting></filter>
<linearGradient id="leath" x1="0" y1="-232" x2="0" y2="0" gradientUnits="userSpaceOnUse"><stop offset="0" stop-color="#1E2737"/><stop offset="0.3" stop-color="#151C28"/><stop offset="0.7" stop-color="#0C1119"/><stop offset="1" stop-color="#070A0F"/></linearGradient>
<linearGradient id="bar" x1="0" y1="-62" x2="0" y2="-36" gradientUnits="userSpaceOnUse"><stop offset="0" stop-color="#7C8895"/><stop offset="0.10" stop-color="#4A535D"/><stop offset="0.55" stop-color="#272D34"/><stop offset="1" stop-color="#101317"/></linearGradient>
<linearGradient id="rail" x1="0" y1="250" x2="0" y2="266" gradientUnits="userSpaceOnUse"><stop offset="0" stop-color="#8D98A4"/><stop offset="0.18" stop-color="#59626C"/><stop offset="0.6" stop-color="#2A3037"/><stop offset="1" stop-color="#0D1013"/></linearGradient>
<linearGradient id="alu" x1="0" y1="-30" x2="0" y2="244" gradientUnits="userSpaceOnUse"><stop offset="0" stop-color="#7E8892"/><stop offset="0.35" stop-color="#59626B"/><stop offset="0.75" stop-color="#3A4149"/><stop offset="1" stop-color="#22272D"/></linearGradient>
<linearGradient id="glassV" x1="0" y1="-36" x2="0" y2="250" gradientUnits="userSpaceOnUse"><stop offset="0" stop-color="#0B0E12"/><stop offset="0.25" stop-color="#050608"/><stop offset="1" stop-color="#020203"/></linearGradient>
<radialGradient id="cavity" cx="430" cy="-110" r="230" gradientUnits="userSpaceOnUse"><stop offset="0" stop-color="#05070A"/><stop offset="1" stop-color="#010102"/></radialGradient>
<radialGradient id="faceBase" cx="0" cy="0" r="${FACE}" gradientUnits="userSpaceOnUse"><stop offset="0" stop-color="${L.base0}"/><stop offset="0.72" stop-color="${L.base1}"/><stop offset="1" stop-color="${L.base2}"/></radialGradient>
${LAMPS.slice(0, 2).map((l, i) => { const [x, y] = lampAt(l); return `<radialGradient id="fl${i}" cx="${f(x)}" cy="${f(y)}" r="300" gradientUnits="userSpaceOnUse"><stop offset="0" stop-color="${L.face}" stop-opacity="${f(0.55 * l.w * L.glow)}"/><stop offset="0.25" stop-color="${L.deep}" stop-opacity="${f(0.42 * l.w * L.glow)}"/><stop offset="1" stop-color="${L.deep}" stop-opacity="0"/></radialGradient>`; }).join('')}
<linearGradient id="car" x1="0" y1="-78" x2="0" y2="78" gradientUnits="userSpaceOnUse"><stop offset="0" stop-color="#4C555E"/><stop offset="0.5" stop-color="#2B3138"/><stop offset="1" stop-color="#3E464E"/></linearGradient>
<radialGradient id="capg" cx="-22" cy="-30" r="118" gradientUnits="userSpaceOnUse"><stop offset="0" stop-color="#2C333B"/><stop offset="0.55" stop-color="#171B20"/><stop offset="1" stop-color="#0A0C0F"/></radialGradient>
<clipPath id="faceC"><circle r="${FACE}"/></clipPath><clipPath id="capC"><circle r="${CAP - 6}"/></clipPath>
<clipPath id="browR"><path d="${BROW}"/></clipPath><clipPath id="ventR"><path d="${VENT}"/></clipPath><clipPath id="roofR"><path d="${ROOF}"/></clipPath><clipPath id="carrR">${KNOBS.map(y => `<circle cx="${KX}" cy="${y}" r="42"/>`).join('')}<rect x="632" y="-24" width="${KX - 632}" height="262" rx="10"/></clipPath>
<clipPath id="scrR"><path d="${SCREEN}"/></clipPath>
</defs>`;
}
// ---- the wings, drawn for the right side (x > 0) and mirrored in shape only
const BROW = 'M190 -170 C206 -206 246 -226 300 -225 C392 -222 524 -186 628 -134 C676 -110 712 -82 711 -58 C710 -38 690 -32 668 -40 C636 -58 600 -74 556 -92 C470 -126 372 -149 236 -152 L196 -152 Z';
const CREST = 'M200 -184 C218 -206 256 -214 304 -212 C396 -208 520 -174 620 -124 C666 -100 694 -80 698 -62';
const UNDER = 'M196 -152 L236 -152 C372 -149 470 -126 556 -92 C600 -74 636 -58 668 -40';
const ROOF = 'M196 -153 L236 -153 C372 -150 470 -127 556 -93 C590 -79 620 -65 640 -54 L612 -58 C586 -68 562 -74 536 -80 C456 -108 366 -124 226 -126 Z';
const VENT = 'M226 -128 C366 -126 456 -110 536 -82 C560 -74 584 -68 600 -63 L238 -63 Z';
const KX = 672, KNOBS = [10, 104, 198];
// the screen: its inner edge follows the pod, its inner foot is cut by the strut
const strutA = [176, 200], strutB = [231.6, 266];
const sdx = strutB[0] - strutA[0], sdy = strutB[1] - strutA[1], sl = Math.hypot(sdx, sdy), snx = sdy / sl, sny = -sdx / sl;
const SCREEN = (() => {
  const r = POD + 7, pts = [];
  for (let y = -34; y <= 172; y += 6) pts.push([Math.sqrt(r * r - y * y), y]);
  const off = 21, e = t => [strutA[0] + sdx * t + snx * off, strutA[1] + sdy * t + sny * off];
  const t1 = (248 - (strutA[1] + sny * off)) / sdy, [ex, ey] = e(t1);
  const t0 = 0.02, [ax, ay] = e(t0);
  return `M${f(pts[0][0])} -34 L608 -34 Q622 -34 622 -20 L622 234 Q622 248 608 248 L${f(ex)} ${f(ey)} L${f(ax + 6)} ${f(ay + 4)} ` + pts.reverse().filter(p => p[1] < ay - 4).map(p => `L${f(p[0])} ${f(p[1])}`).join(' ') + ' Z';
})();

function wing(side, st) {
  const m = side < 0 ? 'scale(-1,1)' : 'scale(1,1)';
  let s = `<g transform="${m}">`;
  // carrier: bead-blasted aluminium, scalloped round three knobs
  s += `<g>${KNOBS.map(y => `<circle cx="${KX + 3}" cy="${y + 6}" r="45" fill="#000" fill-opacity="0.55" filter="url(#b5)"/>`).join('')}`;
  s += `${KNOBS.map(y => `<circle cx="${KX}" cy="${y}" r="43.6" fill="#8C96A1"/>`).join('')}<rect x="631" y="-25" width="${KX - 631}" height="264" rx="11" fill="#6E7883"/>`;
  s += `${KNOBS.map(y => `<circle cx="${KX}" cy="${y}" r="42" fill="url(#alu)"/>`).join('')}<rect x="632" y="-24" width="${KX - 632}" height="262" rx="10" fill="url(#alu)"/>`;
  s += `<g clip-path="url(#carrR)"><rect x="620" y="-40" width="110" height="300" fill="#fff" filter="url(#blast)" opacity="0.16"/><path d="M640 -30 C652 60 652 150 640 240" stroke="#C2CBD4" stroke-width="7" stroke-opacity="0.30" fill="none" filter="url(#b2)"/></g></g>`;
  // rail under the screen and the strut up to the pod
  s += `<path d="M224 266 L238 251 L640 251 L640 262 Q640 266 634 266 Z" fill="url(#rail)"/>`;
  s += `<path d="M246 251.6 H640" stroke="#B7C1CB" stroke-width="1.3" stroke-opacity="0.75" fill="none"/>`;
  s += `</g>`;
  // the strut's light depends on the side it faces, so it is drawn per side and not mirrored
  const q = side, A = [strutA[0] * q, strutA[1]], B = [strutB[0] * q, strutB[1]], nx = snx * q, ny = sny;
  const foot = o => { const x = A[0] + nx * o, y = A[1] + ny * o, k = (266 - y) / (B[1] - A[1]); return `${f(x + (B[0] - A[0]) * k)} 266`; };
  const strip = (o0, o1, c, op = 1) => `<path d="M${f(A[0] + nx * o0)} ${f(A[1] + ny * o0)} L${foot(o0)} L${foot(o1)} L${f(A[0] + nx * o1)} ${f(A[1] + ny * o1)} Z" fill="${c}" fill-opacity="${op}"/>`;
  const lit = q < 0 ? 1 : 0.62;                      // the key stands at 10:30: the left strut's upper face looks at it
  s += strip(-15, 15, '#101317') + strip(-14, -4, '#1B2026') + strip(-4, 13, mix('#20262C', '#5A646E', lit)) + strip(9.5, 13, mix('#39424B', '#A3AEB9', lit)) + strip(-5.2, -3.8, '#050607');
  // vent: a black cavity, a suede roof under the brow, three bright vanes
  s += `<g transform="${m}"><path d="${VENT}" fill="url(#cavity)"/>`;
  s += `<g clip-path="url(#ventR)">${[319, 420, 516].map((x, i) => `<rect x="${x - 5}" y="-150" width="12" height="96" fill="#000"/><rect x="${x}" y="-150" width="3.4" height="96" fill="#39424B"/><rect x="${x}" y="-150" width="1.3" height="96" fill="#A9B4C0" fill-opacity="${0.85 - 0.12 * i}"/>`).join('')}`;
  s += `<path d="M244 -66 H596" stroke="#2B323A" stroke-width="4" fill="none"/></g>`;
  s += `<path d="${ROOF}" fill="#0B0D11"/><g clip-path="url(#roofR)"><rect x="180" y="-160" width="490" height="130" fill="#141922"/><rect x="180" y="-160" width="490" height="130" fill="#fff" filter="url(#suede)" opacity="0.34"/><path d="M236 -127 C372 -127 462 -109 540 -77 C566 -67 590 -56 620 -41" stroke="#000" stroke-width="9" stroke-opacity="0.6" fill="none" filter="url(#b2)"/></g>`;
  // satin bar between vent and screen
  s += `<path d="M232 -62 L598 -62 Q624 -60 630 -46 L630 -36 L232 -36 Z" fill="url(#bar)"/><path d="M240 -61.4 H598" stroke="#AEB8C3" stroke-width="1.2" stroke-opacity="0.7"/></g>`;
  // screen glass
  s += `<g transform="${m}"><path d="${SCREEN}" fill="url(#glassV)" stroke="#2E353D" stroke-width="1.6"/></g>`;
  // brow: navy leather over a padded roll
  s += `<g transform="${m}"><path d="${BROW}" fill="#000" transform="translate(0,7)" fill-opacity="0.7" filter="url(#b5)"/><path d="${BROW}" fill="url(#leath)"/><g clip-path="url(#browR)">`;
  const key = side < 0 ? 1 : 0.8;
  s += `<path d="${UNDER}" stroke="#02040A" stroke-width="44" stroke-opacity="0.85" fill="none" filter="url(#b9)"/>`;
  s += `<path d="${CREST}" stroke="#55688A" stroke-width="30" stroke-opacity="${f(0.62 * key)}" fill="none" filter="url(#b9)" transform="translate(0,11)"/>`;
  s += `<path d="${CREST}" stroke="#93A8C6" stroke-width="11" stroke-opacity="${f(0.55 * key)}" fill="none" filter="url(#b5)" transform="translate(0,7)"/>`;
  s += `<rect x="160" y="-240" width="570" height="240" fill="#fff" filter="url(#grainD)" opacity="0.42"/><rect x="160" y="-240" width="570" height="240" fill="#fff" filter="url(#grainL)" opacity="0.13"/></g>`;
  // the seam where leather meets suede: a groove and a line of stitches
  s += `<path d="${UNDER}" stroke="#000" stroke-width="2.4" stroke-opacity="0.9" fill="none" transform="translate(0,-9)"/><path d="${UNDER}" stroke="#7E93B4" stroke-width="1.7" stroke-opacity="0.8" stroke-dasharray="7 4.4" fill="none" transform="translate(0,-13)"/></g>`;
  s += knobs(side);
  return s;
}
const ICON = {
  fan: `<circle r="3" fill="none" stroke-width="1.6"/><circle r="12.5" fill="none" stroke-width="1.6"/>${[0, 45, 90, 135, 180, 225, 270, 315].map(a => `<path d="M0 -4 Q4 -8 1 -11.5" transform="rotate(${a})" fill="none" stroke-width="1.5"/>`).join('')}`,
  lamp: `<path d="M-1 -8 A9 8 0 0 0 -1 8 Z" fill="none" stroke-width="1.7"/><path d="M3 -6 h8 M3 -2 h8 M3 2 h8 M3 6 h8 M7 -10 q3 5 0 10 q-3 5 0 10" fill="none" stroke-width="1.5"/>`,
  wipe: `<path d="M-12 3 Q0 -10 12 3 L8 8 Q0 1 -8 8 Z" fill="none" stroke-width="1.6"/><path d="M0 5 L6 -6 M-6 -10 v2 M0 -13 v2 M6 -11 v2" fill="none" stroke-width="1.5"/>`,
  car: `<path d="M-12 4 Q-11 -1 -5 -2 L-1 -6 H5 L9 -2 Q12 -1 12 4 Z" fill="none" stroke-width="1.6"/><circle cx="-6" cy="5" r="2.4" fill="none" stroke-width="1.5"/><circle cx="7" cy="5" r="2.4" fill="none" stroke-width="1.5"/>`,
  auto: null,
  sun: `<circle r="4.5" fill="none" stroke-width="1.6"/>${[0, 45, 90, 135, 180, 225, 270, 315].map(a => `<path d="M0 -8 v-4" transform="rotate(${a})" stroke-width="1.6"/>`).join('')}`,
};
function knobs(side) {
  const icons = side < 0 ? ['fan', 'lamp', 'wipe'] : ['car', 'auto', 'sun'];
  return KNOBS.map((y, i) => {
    let s = `<g transform="translate(${KX * side},${y})">`;
    s += `<circle cx="3" cy="5" r="33" fill="#000" fill-opacity="0.75" filter="url(#b2)"/><circle r="32.5" fill="#050607"/>`;
    s += `<path d="${arc(31.6, 96, 236)}" stroke="#DCEBFF" stroke-width="1.7" fill="none"/><path d="${arc(31.6, 96, 236)}" stroke="#9CC6FF" stroke-width="5" stroke-opacity="0.28" fill="none" filter="url(#b1)"/>`;
    for (let k = 0; k < 44; k++) { const a = k * 360 / 44, b = 0.16 + 0.84 * bell(a, -42, 62) + 0.22 * bell(a, 150, 40); s += `<path d="${seg(22.5, 30, a, a + 4.3)}" fill="${ramp([[0, '#08090B'], [1, '#76818D']], b)}"/>`; }
    s += `<circle r="22.6" fill="#0A0C0E"/><circle r="21.6" fill="#15191D"/><path d="${arc(21.6, -95, 25)}" stroke="#8B96A2" stroke-width="1.3" stroke-opacity="0.8" fill="none"/>`;
    s += icons[i] === 'auto' ? T('AUTO', 0, 3.8, 9.5, { font: 'Michroma', c: '#A9B3BD' }) : `<g stroke="#A9B3BD" stroke-linecap="round">${ICON[icons[i]]}</g>`;
    return s + '</g>';
  }).join('');
}
// ---- screens
const J = { font: 'Jost' };
function leftScreen(st) {
  let s = `<g transform="translate(0,0)">`;
  // tell-tales are drawn only while they are lit, as on a real TFT
  const tell = (x, on, body, c) => on ? `<g transform="translate(${x},-6)" stroke="${c}" fill="none" stroke-width="2.6" stroke-linecap="round">${body}</g>` : '';
  s += tell(-572, st.brake, `<circle r="10"/><path d="M-14.5 -8.5 A17 17 0 0 0 -14.5 8.5 M14.5 -8.5 A17 17 0 0 1 14.5 8.5 M0 -5.5 v6.5 M0 5 v0.4"/>`, '#FF3A32');
  s += tell(-514, st.slip, `<path d="M-12 -1 Q-11 -6 -6 -6 L-3 -11 H4 L7 -6 Q12 -6 12 -1 Z M-8 4 q-4 3 0 6 q4 3 0 6 M8 4 q-4 3 0 6 q4 3 0 6"/>`, '#FFB02E');
  s += tell(-456, st.hand, `<circle r="10"/><path d="M-14.5 -8.5 A17 17 0 0 0 -14.5 8.5 M14.5 -8.5 A17 17 0 0 1 14.5 8.5"/><path d="M-3 5.5 V-5.5 H1 a3.2 3.2 0 0 1 0 6.6 H-3"/>`, '#FF3A32');
  // the car from above: a shaded body, white tyres that take the temperature colour, one value box per tyre
  const cx = -502, cy = 118;
  s += `<g transform="translate(${cx},${cy})">`;
  s += `<path d="M0 -80 C17 -80 26 -73 28 -58 C30 -44 26 -32 26 -16 C26 2 30 18 31 40 C32 62 28 76 18 79 C8 81 -8 81 -18 79 C-28 76 -32 62 -31 40 C-30 18 -26 2 -26 -16 C-26 -32 -30 -44 -28 -58 C-26 -73 -17 -80 0 -80 Z" fill="url(#car)" stroke="#69737D" stroke-width="1.2"/>`;
  s += `<path d="M0 -36 C11 -36 17 -31 19 -20 C21 -6 20 10 16 22 C10 27 -10 27 -16 22 C-20 10 -21 -6 -19 -20 C-17 -31 -11 -36 0 -36 Z" fill="#07090B" stroke="#4A535C" stroke-width="1"/><path d="M-13 -24 Q0 -32 13 -24 L11 -14 Q0 -19 -11 -14 Z" fill="#2E363E"/><path d="M0 26 V72 M-12 34 L-15 66 M12 34 L15 66" stroke="#0C0F12" stroke-width="2.4"/><path d="M-20 -64 Q0 -74 20 -64" stroke="#8C97A2" stroke-width="1.4" fill="none" stroke-opacity="0.7"/><circle cx="0" cy="62" r="7.5" fill="#0A0C0E" stroke="#5A646E" stroke-width="1.2"/></g>`;
  const tyreC = v => v < 120 ? '#8FB9DC' : v > 230 ? '#FF9A3C' : '#E9EEF2';
  const box = (sx, sy, v) => {
    const tx = cx + sx * 31, ty = cy + sy * 48, bx = cx + sx * 74;
    return `<rect x="${f(tx - 6.5)}" y="${f(ty - 15)}" width="13" height="30" rx="3.2" fill="${tyreC(v)}"/><rect x="${f(bx - 26)}" y="${f(ty - 16)}" width="52" height="32" rx="2" fill="#12171C"/>` + T(String(v), bx, ty + 9, 25, { ...J, w: 500, c: '#EEF2F5' });
  };
  s += box(-1, -1, st.t[0]) + box(1, -1, st.t[1]) + box(-1, 1, st.t[2]) + box(1, 1, st.t[3]);
  s += T('°F', cx - 74, cy + 6, 16, { ...J, w: 500, c: '#8E989F' }) + T('°F', cx + 74, cy + 6, 16, { ...J, w: 500, c: '#8E989F' });
  s += T('TYRE STATUS', cx, 236, 16, { ...J, w: 500, c: '#A7B0B7', ls: 0.6 });
  // speed, the unit, fuel and tyre heat
  const sp = String(Math.round(st.mph)).padStart(3, '0'), lead = sp === '000' ? 2 : sp.match(/^0*/)[0].length, sx = -336;
  for (let i = 0; i < 3; i++) s += T(sp[i], sx - 33 + i * 33, 72, 58, { ...J, w: 500, c: i < lead ? '#2A3036' : '#F4F6F8' });
  s += T('MPH', sx, 96, 16, { ...J, w: 500, c: '#A7B0B7', ls: 3 });
  const stack = (x, v, redLow) => { let q = ''; for (let k = 0; k < 9; k++) { const on = k < Math.round(v * 9), low = redLow ? k === 0 : k === 8; q += `<rect x="${x}" y="${f(204 - k * 11)}" width="14" height="8" rx="1" fill="${low ? (on ? '#FF3A32' : '#4A1512') : on ? '#E9EEF2' : '#1E2429'}"/>`; } return q; };
  s += stack(sx - 32, st.fuel, true) + stack(sx + 18, st.heat, false);
  s += `<g stroke="#A7B0B7" stroke-width="1.7" fill="none" transform="translate(${sx - 25},230)"><path d="M-8 8 V-8 H2 V8 M-10 8 H4 M-5 -5 H-1 V-1 H-5 Z M2 -2 H5 V5 a2 2 0 0 0 4 0 V-4 L6 -7"/></g>`;
  s += `<g stroke="#A7B0B7" stroke-width="1.7" fill="none" transform="translate(${sx + 25},230)"><path d="M-6 7 C-11 2 -9 -8 -5 -9 M6 7 C11 2 9 -8 5 -9 M-7 7 H7 M-4 7 v3 M0 7 v3 M4 7 v3 M0 -7 v7 M0 3 v0.6"/></g>`;
  // brake travel on the outer edge
  s += `<rect x="-613" y="44" width="5" height="150" rx="2.5" fill="#1B2025"/><rect x="-613" y="${f(44 + 150 * (1 - st.brk))}" width="5" height="${f(150 * st.brk)}" rx="2.5" fill="${st.brk > 0 ? '#FF3A32' : '#1B2025'}"/>`;
  return s + '</g>';
}
function rightScreen(st, logo) {
  const cx = 402, cy = 124;
  let s = '';
  s += logo;
  // the ring of the real right screen carries the G meter: a double rim open at the foot for its value
  s += `<path d="${arc(82, 206, 514)}" transform="translate(${cx},${cy})" fill="none" stroke="#C9D1D8" stroke-width="2.2" stroke-opacity="0.85"/><path d="${arc(76, 212, 508)}" transform="translate(${cx},${cy})" fill="none" stroke="#C9D1D8" stroke-width="1" stroke-opacity="0.45"/>`;
  s += `<g transform="translate(${cx},${cy})"><circle r="38" fill="none" stroke="#4A535B" stroke-width="1.2"/><path d="M-70 0 H70 M0 -70 V56" stroke="#343B42" stroke-width="1.2"/>`;
  const gx = 50 * Math.max(-1.5, Math.min(1.5, st.glat)), gy = -50 * Math.max(-1.5, Math.min(1.5, st.glong));
  s += `<circle cx="${f(gx)}" cy="${f(gy)}" r="9.5" fill="#F4F6F8"/>` + T(st.g, -3, 87, 25, { ...J, w: 500, c: '#EEF2F5', a: 'end' }).replace('x="-3"', 'x="10"') + T('G', 14, 87, 16, { ...J, w: 500, c: '#A7B0B7', a: 'start' }) + `</g>`;
  // power and its peak, where the clock and the outside temperature stand
  const rx = 602;
  s += T(String(st.hp), rx - 24, 112, 44, { ...J, w: 500, c: '#F4F6F8', a: 'end' }) + T('HP', rx, 112, 16, { ...J, w: 500, c: '#A7B0B7', a: 'end' });
  s += `<rect x="${rx - 104}" y="128" width="104" height="5" rx="2.5" fill="#1B2025"/><rect x="${rx - 104}" y="128" width="${f(104 * Math.min(1, st.hp / st.hpMax))}" height="5" rx="2.5" fill="#E9EEF2"/><rect x="${f(rx - 104 + 104 * Math.min(1, st.peak / st.hpMax) - 1.2)}" y="123" width="2.4" height="15" fill="#E9EEF2"/>`;
  s += T('PEAK', rx - 104, 164, 16, { ...J, w: 500, c: '#A7B0B7', a: 'start', ls: 0.6 }) + T(String(st.peak), rx, 165, 25, { ...J, w: 500, c: '#EEF2F5', a: 'end' });
  // throttle travel on the outer edge, the twin of the brake
  s += `<rect x="610" y="44" width="5" height="150" rx="2.5" fill="#1B2025"/><rect x="610" y="${f(44 + 150 * (1 - st.thr))}" width="5" height="${f(150 * st.thr)}" rx="2.5" fill="#E9EEF2"/>`;
  return s;
}
// ---- the light of each stage
function light(st) {
  const lim = !!st.limiter, sh = !lim && st.rpm >= st.shift;
  const t = lim || sh ? 1 : Math.max(0, Math.min(1, (st.rpm - 0.9 * st.shift) / (0.1 * st.shift)));
  const face = mix(REST, SHIFT, t);
  return { lim, sh, t, on: !lim || st.on !== false, face, wall: lim ? RED : face, glow: lim ? 0.85 : sh ? 1.15 : 0.8 + 0.25 * t,
    deep: mix('#0F5C9C', '#9E3412', t), base0: mix('#07152A', '#1E0D07', t), base1: mix('#040D1C', '#130805', t), base2: mix('#030A16', '#0D0503', t),
    wallDeep: lim ? '#5E0B06' : mix('#0A4A80', '#7A2A0C', t), wallMid: lim ? '#E0251A' : mix('#3A9AD6', '#E8641E', t), wallHi: lim ? '#FF6A58' : mix('#CDEBFF', '#FFC79A', t) };
}
function pod(st, L, top) {
  const A = k => scaleA(k, top);
  let s = `<circle cy="9" r="${POD + 9}" fill="#000" fill-opacity="0.85" filter="url(#b9)"/><circle r="${POD}" fill="#07080A"/>`;
  // toothed outer edge: reads on the top arc, where the key grazes it
  for (let k = 0; k < 400; k++) { const a = k * 360 / 400, b = 0.06 + 0.95 * bell(a, -34, 40) + 0.55 * bell(a, 30, 30) + 0.12 * bell(a, 180, 60); s += `<path d="${seg(257.6, 263.4, a, a + 0.5)}" fill="${ramp([[0, '#0A0C0E'], [0.5, '#414A53'], [1, '#97A2AE']], b)}"/>`; }
  const lip = a => 0.10 + 0.62 * bell(a, -38, 30) + 0.34 * bell(a, 34, 24) + 0.16 * bell(a, 172, 46) + 0.14 * bell(a, 96, 22);
  const satin = [[0, '#0A0C0E'], [0.35, '#20262C'], [0.7, '#48515B'], [1, '#8E99A5']];
  s += conic(253, 257.4, 240, a => ramp(satin, Math.min(1, lip(a) * 1.55 + 0.05)));
  s += conic(240, 253.2, 240, a => ramp(satin, lip(a) * 0.80));
  s += conic(LIP0, 240.2, 240, a => ramp(satin, 0.06 + 0.55 * bell(a, 142, 48) + 0.30 * bell(a, 214, 40) + 0.10 * lip(a)));
  s += `<circle r="${LIP0}" fill="none" stroke="#000" stroke-width="2.4"/>`;
  // the conical wall: the brightest large area, pale at the lip, saturated at the face
  const wI = a => LAMPS.reduce((q, l) => q + l.w * bell(a, l.a, 27), 0);
  const wallC = (k, add) => a => { const i = Math.min(1, (0.16 + 0.86 * wI(a)) * L.glow * k + add); return ramp([[0, mix(L.wallDeep, '#000000', 0.55)], [0.35, L.wallDeep], [0.72, L.wallMid], [1, L.wallHi]], i); };
  s += conic(FACE, 213.2, 240, wallC(0.52, 0)) + conic(213, 219.2, 240, wallC(0.72, 0.02)) + conic(219, 225, 240, wallC(0.88, 0.04)) + conic(224.8, 231.4, 240, wallC(1.02, 0.07));
  s += `<circle r="${FACE + 0.6}" fill="none" stroke="#000" stroke-width="2.6" stroke-opacity="0.75"/>`;
  s += `<circle r="231.8" fill="none" stroke="${mix(L.wallHi, '#FFFFFF', 0.25)}" stroke-width="1.1" stroke-opacity="0.85"/><circle r="229.3" fill="none" stroke="#04070C" stroke-width="1.5" stroke-opacity="0.85"/>`;
  // ---- face
  s += `<g clip-path="url(#faceC)"><circle r="${FACE}" fill="url(#faceBase)"/><circle r="${FACE}" fill="url(#fl0)"/><circle r="${FACE}" fill="url(#fl1)"/>`;
  let wide = '', midd = '', core = '';
  for (const l of LAMPS) for (const opp of [false, true]) {
    const pts = []; for (let r = CAP - 4; r <= FACE; r += 6) { const th = streak(l, r, opp); pts.push([r, ...P(r, th)]); }
    for (let i = 1; i < pts.length; i++) {
      const r = (pts[i][0] + pts[i - 1][0]) / 2, u = r / FACE;
      const env = opp ? 0.50 * (0.55 + 0.45 * (1 - u)) : (0.35 + 0.65 * Math.exp(-(((u - 0.80) / 0.26) ** 2)));
      const w = l.w * env * L.glow, d = `M${f(pts[i - 1][1])} ${f(pts[i - 1][2])} L${f(pts[i][1])} ${f(pts[i][2])}`;
      wide += `<path d="${d}" stroke-opacity="${f(0.34 * w)}"/>`; midd += `<path d="${d}" stroke-opacity="${f(Math.min(1, 0.95 * w))}"/>`; core += `<path d="${d}" stroke-opacity="${f(Math.min(1, 1.05 * w))}"/>`;
    }
  }
  s += `<g stroke="${L.deep}" stroke-width="34" fill="none" filter="url(#b9)">${wide}</g><g stroke="${mix(L.deep, L.face, 0.45)}" stroke-width="11" fill="none" filter="url(#b5)">${midd}</g><g stroke="${L.face}" stroke-width="3.2" fill="none" filter="url(#b2)">${core}</g>`;
  let g = ''; for (let r = CAP + 1, k = 0; r < FACE; r += 1.25, k++) { const v = rnd(k); g += `<circle r="${f(r)}" stroke="${v > 0.5 ? '#FFFFFF' : '#000000'}" stroke-opacity="${f(v > 0.5 ? 0.015 + 0.08 * (v - 0.5) : 0.05 + 0.15 * (0.5 - v))}"/>`; }
  s += `<g fill="none" stroke-width="0.8">${g}</g>`;
  s += `<circle r="${FACE - 3}" fill="none" stroke="#000" stroke-width="16" stroke-opacity="0.45" filter="url(#b5)"/></g>`;
  // ---- the printed rail: two rings, rungs every 100 rpm in the first two and the last two thousands, a half mark elsewhere
  const ink = mix('#B9D4EC', '#FFD9BE', L.t), end = A(top) + 0.0;
  s += `<path d="${arc(RAIL_O, START, end)}" fill="none" stroke="${ink}" stroke-width="1.3" stroke-opacity="0.85"/><path d="${arc(RAIL_I, START, end)}" fill="none" stroke="${ink}" stroke-width="1.1" stroke-opacity="0.75"/>`;
  for (let k = 0; k <= top * 10; k++) {
    const q = k / 10, dense = q <= 2.0001 || q >= top - 2.0001, half = k % 5 === 0;
    if (!half && !dense) continue;
    const [x0, y0] = P(half ? 188 : RAIL_I, A(q)), [x1, y1] = P(RAIL_O, A(q));
    s += `<path d="M${f(x0)} ${f(y0)} L${f(x1)} ${f(y1)}" stroke="${ink}" stroke-width="${half ? 1.5 : 1}" stroke-opacity="${half ? 0.9 : 0.7}"/>`;
  }
  // red zone: the rail's own squares filled from the live shift point to the limiter
  s += `<path d="${seg(RAIL_I + 0.8, RAIL_O - 0.8, A(st.shift / 1000), A(st.lim / 1000))}" fill="#FF2A1E" fill-opacity="${L.lim ? 1 : L.sh ? 0.85 : 0.62}"/>`;
  { const [x0, y0] = P(186, A(st.lim / 1000)), [x1, y1] = P(RAIL_O + 1, A(st.lim / 1000)); s += `<path d="M${f(x0)} ${f(y0)} L${f(x1)} ${f(y1)}" stroke="#FF3A2E" stroke-width="2.6"/>`; }
  // numerals: upright, wide and square, one constant level
  for (let q = 0; q <= top; q++) { const [x, y] = P(NUM_R, A(q)); s += T(String(q), x, y + NUM_CAP / 2 + 1, NUM_CAP / 0.72, { c: '#000', op: 0.55, sw: 7 }).replace('<text', '<text filter="url(#b2)"') + T(String(q), x, y + NUM_CAP / 2 + 1, NUM_CAP / 0.72, { c: '#C6D0DA', sw: 1.9 }); }
  // raised steel blocks at the thousands: standing from the wall over the rail, each lit by its nearest lamps
  for (let q = 0; q <= top; q++) {
    const a = A(q), side = sgn => LAMPS.reduce((z, l) => { const d = ((l.a - a) % 360 + 540) % 360 - 180; return z + (Math.sign(d) === sgn ? l.w * Math.exp(-((d / 70) ** 2)) : 0); }, 0) * L.glow;
    const iR = Math.min(1, 0.22 + 0.62 * side(1)), iL = Math.min(1, 0.22 + 0.62 * side(-1)), hot = i => ramp([[0, '#0F151C'], [0.5, L.wallDeep], [0.8, L.wallMid], [1, L.wallHi]], i);
    s += `<g transform="rotate(${f(a)})"><rect x="-8" y="-214" width="16" height="32" rx="2" fill="#000" fill-opacity="0.75" filter="url(#b2)"/>`;
    s += `<rect x="-5.6" y="-219" width="11.2" height="33" fill="#06090D"/><rect x="-5.6" y="-219" width="2" height="33" fill="${hot(iL)}"/><rect x="3.6" y="-219" width="2" height="33" fill="${hot(iR)}"/>`;
    s += `<rect x="-3.6" y="-219" width="7.2" height="28.4" fill="${mix('#2C3845', L.wallDeep, 0.35)}"/><rect x="-3.6" y="-219" width="7.2" height="9" fill="${mix('#4A5866', L.wallMid, 0.35)}" fill-opacity="0.8"/><rect x="-3.6" y="-190.8" width="7.2" height="4.4" fill="${mix(L.wallMid, L.wallHi, 0.35)}"/><path d="M-3.6 -219 V-190.6 M3.6 -219 V-190.6" stroke="${mix(L.wallHi, '#6B7681', 0.35)}" stroke-width="0.9" stroke-opacity="0.8"/></g>`;
  }
  // tyre-cold lens where the real car keeps its oil lamp
  s += `<circle cy="-133" r="9.4" fill="#05070A"/><circle cy="-133" r="7.4" fill="${st.cold ? '#FF5A1E' : '#33231C'}"/>` + (st.cold ? `<circle cy="-133" r="15" fill="#FF6A2A" fill-opacity="0.35" filter="url(#b5)"/><circle cx="-1.5" cy="-135" r="3.2" fill="#FFE2C4"/>` : `<circle cx="-2.2" cy="-135.4" r="1.9" fill="#A98F80" fill-opacity="0.7"/>`);
  s += T('TYRE', 0, -110.5, 12.5, { c: '#C6D0DA', sw: 0.5 }) + T('TEMP', 0, -96.5, 12.5, { c: '#C6D0DA', sw: 0.5 });
  s += T('RPM', 0, 116, 25, { c: '#C6D0DA', sw: 1.6, ls: 3 }) + T('x1000', 0, 134, 14, { c: '#C6D0DA', sw: 0.6 });
  // ---- needle: two soft shadows thrown by the main lamps, a milled blade with a ridge, a small red tip
  const na = A(Math.min(st.rpm / 1000, top + 0.12)), n = [Math.cos(rad(na)), Math.sin(rad(na))];
  const quad = (r0, r1, w0, w1) => { const b = P(r0, na), e = P(r1, na); return [[b[0] + n[0] * w0, b[1] + n[1] * w0], [e[0] + n[0] * w1, e[1] + n[1] * w1], [e[0] - n[0] * w1, e[1] - n[1] * w1], [b[0] - n[0] * w0, b[1] - n[1] * w0]]; };
  const poly = p => `M${p.map(q => q.map(f).join(' ')).join('L')}Z`;
  s += `<g clip-path="url(#faceC)">`;
  for (const l of LAMPS.slice(0, 2)) { const [lx, ly] = lampAt(l), H = 46, h = 8, pr = q => [lx + (q[0] - lx) * H / (H - h), ly + (q[1] - ly) * H / (H - h)]; s += `<path d="${poly(quad(CAP - 6, NEEDLE - 4, 5, 2.6).map(pr))}" fill="#000" fill-opacity="${f(0.62 * l.w)}" filter="url(#b2)"/>`; }
  s += `</g>`;
  const half = (r0, r1, w0, w1, sg) => { const b = P(r0, na), e = P(r1, na); return [b, e, [e[0] + sg * n[0] * w1, e[1] + sg * n[1] * w1], [b[0] + sg * n[0] * w0, b[1] + sg * n[1] * w0]]; };
  const bright = Math.cos(rad(na + 90 - 20)) > 0 ? 1 : -1;
  s += `<path d="${poly(quad(CAP - 8, NEEDLE, 5.0, 2.5))}" fill="#10161D"/><path d="${poly(half(CAP - 8, NEEDLE - 9, 4.4, 2.1, bright))}" fill="${mix('#FFFFFF', L.face, 0.10)}"/><path d="${poly(half(CAP - 8, NEEDLE - 9, 4.4, 2.1, -bright))}" fill="${mix('#A9B6C3', L.face, 0.18)}"/><path d="${poly(quad(NEEDLE - 9, NEEDLE, 2.1, 1.7))}" fill="#F0281C"/>`;
  // ---- gear cap: turned steel, a thick lit chamfer, the gear standing on it
  s += `<circle cx="3" cy="7" r="${CAP + 3}" fill="#000" fill-opacity="0.8" filter="url(#b5)"/>`;
  s += conic(CAP - 7, CAP, 200, a => ramp([[0, '#0D1116'], [0.45, mix('#2F3A46', L.wallDeep, 0.5)], [0.8, L.wallMid], [1, L.wallHi]], 0.14 + 0.78 * bell(a, 62, 44) * L.glow + 0.60 * bell(a, 326, 34) * L.glow + 0.20 * bell(a, 190, 50)));
  s += `<circle r="${CAP - 6.6}" fill="url(#capg)"/><g clip-path="url(#capC)">`;
  s += conic(0.5, CAP - 6.6, 180, a => '#FFFFFF').replace(/fill="#FFFFFF"/g, () => 'fill="#C9DDF2"').split('<path ').map((q, i) => { if (!i) return q; const a = (i - 0.5) * 2, v = 0.20 * bell(a, 62, 17) + 0.16 * bell(a, 242, 17) + 0.13 * bell(a, 326, 13) + 0.11 * bell(a, 146, 13); return `<path fill-opacity="${f(v)}" ` + q; }).join('');
  for (let r = 3, k = 0; r < CAP - 7; r += 1.2, k++) { const v = rnd(k + 500); s += `<circle r="${f(r)}" fill="none" stroke="${v > 0.5 ? '#FFFFFF' : '#000000'}" stroke-width="0.7" stroke-opacity="${f(v > 0.5 ? 0.03 + 0.07 * (v - 0.5) : 0.22 * (0.5 - v) + 0.06)}"/>`; }
  s += `</g><circle r="${CAP - 7}" fill="none" stroke="#000" stroke-width="1.6" stroke-opacity="0.8"/>`;
  // the fill ring closes on the gear through the build-up (kept from v4.1)
  if (L.t > 0) { const c = L.wall, w = L.t >= 1 ? 6 : 4.5; s += L.t >= 1 ? `<circle r="${CAP + 5}" fill="none" stroke="${c}" stroke-width="13" stroke-opacity="0.35" filter="url(#b5)"/><circle r="${CAP + 5}" fill="none" stroke="${c}" stroke-width="${w}"/>` : `<path d="${arc(CAP + 5, 0, Math.max(2, 359.5 * L.t))}" fill="none" stroke="${c}" stroke-width="${w}" stroke-linecap="round"/>`; }
  s += T(st.gear, 0, 56, 160, { font: 'Saira Condensed', w: 800, c: '#000', op: 0.6 }).replace('<text', '<text filter="url(#b2)" transform="translate(2,4)"') + T(st.gear, 0, 56, 160, { font: 'Saira Condensed', w: 800, c: L.sh ? mix('#FFFFFF', SHIFT, 0.18) : '#FFFFFF' });
  // ---- the shift lamp: the flat at 12 o'clock on the real lip becomes a lamp window; the only part that strobes
  const lit = L.lim ? L.on : L.sh, warm = !L.lim && !L.sh ? L.t : 0;
  s += `<path d="${seg(239.5, 253.5, -4.9, 4.9)}" fill="#020303"/><path d="${seg(239.5, 253.5, -4.9, 4.9)}" fill="none" stroke="#6B7580" stroke-width="1"/>`;
  s += `<path d="${seg(242, 251, -4.0, 4.0)}" fill="${lit ? (L.lim ? '#FFF6E8' : '#FF9A4A') : mix('#15181C', '#8A3A12', warm)}"/>`;
  if (lit) s += `<path d="${seg(243.5, 249.5, -3.0, 3.0)}" fill="${L.lim ? '#FFFFFF' : '#FFE0BC'}" filter="url(#b1)"/>`;
  else s += `<path d="${arc(250, -3.4, 1.2)}" fill="none" stroke="#9AA5B0" stroke-width="1" stroke-opacity="0.6"/>`;
  return s;
}
const porsche = 'data:image/svg+xml;base64,' + Buffer.from(fs.readFileSync(ASSETS + '/logos/svg/porsche.svg', 'utf8').replace(/fill="#000000"/g, 'fill="#DCE2E8"')).toString('base64');
const LOGO = { x: 442, y: -20, w: 164, h: 40 };      // right screen, top strip: 966 x 70 px mark -> 164 x 12
const logoMark = (guide) => `<image href="${porsche}" x="${LOGO.x}" y="${LOGO.y}" width="${LOGO.w}" height="${LOGO.h}" preserveAspectRatio="xMaxYMid meet"/>` + (guide ? `<rect x="${LOGO.x}" y="${LOGO.y}" width="${LOGO.w}" height="${LOGO.h}" fill="none" stroke="#2C9EC0" stroke-width="1.5" stroke-dasharray="5 4"/>` : '');

function full(st, guide) {
  const L = light(st);
  let s = defs(L) + `<rect width="3840" height="2160" fill="#000"/><g transform="translate(${CX},${CY})">`;
  s += wing(-1, st) + wing(1, st) + leftScreen(st) + rightScreen(st, logoMark(guide)) + pod(st, L, st.top) + '</g>';
  if (guide) s += `<rect x="1200" y="1515" width="1440" height="560" fill="none" stroke="#2C9EC0" stroke-width="2" stroke-dasharray="12 8"/>`;
  return s;
}
const base = { shift: 8460, lim: 8700, top: 9, brake: false, slip: false, hand: false, cold: false, fuel: 0.78, heat: 0.55, glat: 0, glong: 0, g: '0.0', brk: 0, thr: 0, hpMax: 503 };
const states = [
  { ...base, id: '01_idle', rpm: 900, mph: 0, gear: 'N', t: [84, 84, 86, 86], hp: 0, peak: 0, cold: true, heat: 0.12 },
  { ...base, id: '02_mid_cruise', rpm: 5200, mph: 118, gear: '4', t: [172, 174, 181, 183], hp: 104, peak: 246, glat: 0.2, glong: 0.05, g: '0.2', thr: 0.35 },
  { ...base, id: '03_build_up', rpm: 8150, mph: 143, gear: '4', t: [184, 186, 197, 199], hp: 462, peak: 462, glong: 0.42, g: '0.4', thr: 1, heat: 0.66 },
  { ...base, id: '04_shift', rpm: 8500, mph: 149, gear: '4', t: [186, 188, 199, 201], hp: 488, peak: 488, glong: 0.40, g: '0.4', thr: 1, heat: 0.66 },
  { ...base, id: '05_limiter', rpm: 8680, mph: 152, gear: '5', t: [187, 189, 201, 203], hp: 490, peak: 496, limiter: true, on: true, glong: 0.36, g: '0.4', thr: 1, heat: 0.7 },
  { ...base, id: '05b_limiter_off', rpm: 8680, mph: 152, gear: '5', t: [187, 189, 201, 203], hp: 490, peak: 496, limiter: true, on: false, glong: 0.36, g: '0.4', thr: 1, heat: 0.7 },
  { ...base, id: '06_drift_braking', rpm: 7100, mph: 74, gear: '3', t: [206, 199, 238, 244], hp: 61, peak: 412, brake: true, slip: true, glat: 1.1, glong: -0.6, g: '1.3', brk: 0.8, heat: 1 },
  { ...base, id: '07_t50_scale', rpm: 9400, mph: 131, gear: '3', t: [178, 180, 190, 192], hp: 521, peak: 540, hpMax: 654, top: 13, shift: 11800, lim: 12100, glong: 0.5, g: '0.5', thr: 1, heat: 0.6 },
];
const css = `<style>@font-face{font-family:'Michroma';src:url(data:font/ttf;base64,${file64(ASSETS + '/fonts/michroma/Michroma-Regular.ttf')})}@font-face{font-family:'Jost';src:url(data:font/ttf;base64,${file64(ASSETS + '/fonts/jost/Jost[wght].ttf')})}@font-face{font-family:'Saira Condensed';font-weight:800;src:url(data:font/ttf;base64,${file64(ASSETS + '/fonts/saira-condensed/SairaCondensed-ExtraBold.ttf')})}</style>`;
const svg = body => `<svg xmlns="http://www.w3.org/2000/svg" xmlns:xlink="http://www.w3.org/1999/xlink" width="3840" height="2160" viewBox="0 0 3840 2160">${css}${body}</svg>`;
fs.mkdirSync(OUT, { recursive: true });
const only = process.argv[4] ? process.argv[4].split(',') : null;
for (const st of states) { if (only && !only.includes(st.id)) continue; fs.writeFileSync(`${OUT}/${st.id}.svg`, svg(full(st, false))); fs.writeFileSync(`${OUT}/${st.id}_guide.svg`, svg(full(st, true))); }
console.log('ok');
