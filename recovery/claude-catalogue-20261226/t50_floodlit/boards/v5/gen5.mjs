// T50Floodlit board v5 generator. Round 5, film-grade hardware (PLAN.md, MEASURED.md).
// Usage: node gen5.mjs <out dir> <repo>/assets
// Local coordinates: the dial centre is (0,0); y grows downwards; angles run clockwise from 12 o'clock.
// Changes from v4.1: the real silhouette (leather brows up to the pod's crest, slatted vents, satin bar, rail and struts,
// aluminium carriers with knurled knobs), a lit conical wall, raised steel blocks over a printed rail, a turned face with
// 12 lamp streaks, a smaller gear cap with a long needle, one lamp window at 12 o'clock as the only strobe, a readable brand.
import fs from 'node:fs';
import { outlines } from './font.mjs';
const OUT = process.argv[2], ASSETS = process.argv[3];
const CX = 1920, CY = 1785;                       // dial centre on the 4K board; cockpit anchor (1920,1835) + (0,-50)
const POD = 264, LIP0 = 234, WALL1 = 228, FACE = 207, RAIL_O = 205, RAIL_I = 196.5;
const NUM_R = 166, NUM_CAP = 25, CAP = 80, NEEDLE = (process.env.Q ?? 'needle').includes('needle') ? 179 : 197;
const START = 137, SWEEP = 271;
const Q = (process.env.Q ?? 'needle,straight,four,landred,shadow,azure,ladder').split(',');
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
const ZONES = {};   // where each numeral's ink stands: the glance checks read it
const glyphs = outlines(ASSETS + '/fonts/michroma/Michroma-Regular.ttf');
const T = (str, x, y, size, o = {}) => `<text x="${f(x)}" y="${f(y)}" font-family="${o.font || 'Michroma'}" font-weight="${o.w || 400}" font-size="${f(size)}" fill="${o.c || '#E8ECEF'}" fill-opacity="${o.op ?? 1}" text-anchor="${o.a || 'middle'}" letter-spacing="${o.ls || 0}"${o.sw ? ` stroke="${o.c || '#E8ECEF'}" stroke-width="${o.sw}" stroke-linejoin="round"` : ''}>${str}</text>`;
const four = (x0, w, yb, cap, o = {}) => { const g = o.g ?? 0, X = v => f(x0 + v * w), Y = v => f(yb - cap + v * cap), G = f(g);   // ink left edge, ink width, baseline; g: extra stroke for a shadow
  return `<path d="M${X(0)} ${Y(0)}H${X(0.205)}V${Y(0.490)}H${X(0.380)}V${Y(0.190)}H${X(0.610)}V${Y(0.490)}H${X(1)}V${Y(0.735)}H${X(0.610)}V${Y(1)}H${X(0.380)}V${Y(0.735)}H${X(0)}Z" fill="${o.c || '#E8ECEF'}" fill-opacity="${o.op ?? 1}"${g ? ` stroke="${o.c}" stroke-opacity="${o.op ?? 1}" stroke-width="${G}" stroke-linejoin="round"` : ''}/>`; };
const BLUE = Q.includes('azure') ? [0.012, 0.42, 1.0] : [0.085, 0.40, 1.0], AMBER = [1.0, 0.27, 0.03], REDL = [1.0, 0.035, 0.015];
const enc = v => { v = Math.max(0, Math.min(1, v)); return v <= 0.0031308 ? 12.92 * v : 1.055 * v ** (1 / 2.4) - 0.055; };
const tone = c => '#' + c.map(v => Math.round(255 * enc(1 - Math.exp(-Math.max(0, v)))).toString(16).padStart(2, '0')).join('');   // soft shoulder: strong light pales, as in ref_01
const lin = c => '#' + c.map(v => Math.round(255 * enc(v)).toString(16).padStart(2, '0')).join('');
const deepG = b => 0.43 + 0.57 * Math.max(0, Math.min(1, (b - 0.12) / 0.63));   // the light's green by its strength, as in the recipe
const add = (...cs) => [0, 1, 2].map(i => cs.reduce((z, c) => z + c[i], 0)), mul = (c, k) => c.map(v => v * k), lerp3 = (a, b, u) => a.map((v, i) => v + (b[i] - v) * u);
const deep = (c, k) => c[2] > c[0] ? [c[0] * k, c[1] * k, c[2]] : c;   // k: how much of its green and red a weak blue keeps
const smooth = u => { u = Math.max(0, Math.min(1, u)); return u * u * (3 - 2 * u); };
const file64 = p => fs.readFileSync(p).toString('base64');

// Hidden lamps under the lip. The first two are the device's main lamps; the other four explain the 12 measured streaks.
const LAMPS = [{ a: 326, w: 0.85, o: 0, ray: [0.61, 0.48], rim: [1.2, 1] }, { a: 62, w: 1, o: 0.12, ray: [0.42, 0.10], rim: [2, 1.4] }, { a: 96, w: 0.5, o: 0.34, ray: [0.76, 0.14], rim: [1.5, 1.6] }, { a: 178, w: 0.55, o: 0.72, ray: [0.30, 0.40], rim: [1, 1] }, { a: 208, w: 0.4, o: 0.6, ray: [0.21, 0.06], rim: [1, 1] }, { a: 292, w: 0.45, o: 0.28, ray: [0.26, 1], rim: [1.2, 1] }];   // o: when the lamp turns amber in the build-up, from the top down
const LR = 222, LH = 16, TILT = Q.includes('straight') ? 0 : Math.sin(rad(9));   // lamp radius and height; the eye stands 9 degrees above the axis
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

let K = { cap: CAP, gear: 160, gy: 56, compact: false };
function defs(L) {
  // amber lies in the rays only: a lamp that has turned lights no ground, which stays black metal (Lead Design, 12-22 07:58)
  const faceAmb = LAMPS.reduce((c, l, i) => add(c, mul(deep(L.col[i], 0.62), l.w * L.glow * (1 - 0.98 * L.turned[i]))), [0, 0, 0]);
  return `<defs>
<filter id="b1" x="-20%" y="-20%" width="140%" height="140%"><feGaussianBlur stdDeviation="0.9"/></filter>
<filter id="b2" x="-20%" y="-20%" width="140%" height="140%"><feGaussianBlur stdDeviation="2.4"/></filter>
<filter id="b5" x="-30%" y="-30%" width="160%" height="160%"><feGaussianBlur stdDeviation="5"/></filter>
<filter id="b9" x="-30%" y="-30%" width="160%" height="160%"><feGaussianBlur stdDeviation="9"/></filter>
<filter id="b16" x="-30%" y="-30%" width="160%" height="160%"><feGaussianBlur stdDeviation="16"/></filter>
<filter id="grainD" x="0" y="0" width="100%" height="100%" color-interpolation-filters="sRGB"><feTurbulence type="fractalNoise" baseFrequency="0.62" numOctaves="3" seed="7" result="n"/><feDiffuseLighting in="n" surfaceScale="2.2" diffuseConstant="1" lighting-color="#ffffff"><feDistantLight azimuth="235" elevation="50"/></feDiffuseLighting><feColorMatrix type="matrix" values="0 0 0 0 0  0 0 0 0 0  0 0 0 0 0  -3.2 0 0 0 2.35"/></filter>
<filter id="grainL" x="0" y="0" width="100%" height="100%" color-interpolation-filters="sRGB"><feTurbulence type="fractalNoise" baseFrequency="0.62" numOctaves="3" seed="7" result="n"/><feDiffuseLighting in="n" surfaceScale="2.2" diffuseConstant="1" lighting-color="#ffffff"><feDistantLight azimuth="235" elevation="50"/></feDiffuseLighting><feColorMatrix type="matrix" values="0 0 0 0 0.62  0 0 0 0 0.73  0 0 0 0 0.90  3.4 0 0 0 -2.75"/></filter>
<filter id="suede" x="0" y="0" width="100%" height="100%" color-interpolation-filters="sRGB"><feTurbulence type="fractalNoise" baseFrequency="0.85 0.70" numOctaves="2" seed="21"/><feColorMatrix type="matrix" values="0 0 0 0 0.60  0 0 0 0 0.68  0 0 0 0 0.80  1.6 0 0 0 -0.62"/></filter><filter id="nap" x="0" y="0" width="100%" height="100%" color-interpolation-filters="sRGB"><feTurbulence type="fractalNoise" baseFrequency="0.035 0.05" numOctaves="2" seed="5"/><feColorMatrix type="matrix" values="0 0 0 0 0.60  0 0 0 0 0.68  0 0 0 0 0.80  2.2 0 0 0 -0.95"/></filter>
<filter id="blast" x="0" y="0" width="100%" height="100%" color-interpolation-filters="sRGB"><feTurbulence type="fractalNoise" baseFrequency="0.9" numOctaves="2" seed="3" result="n"/><feDiffuseLighting in="n" surfaceScale="0.9" diffuseConstant="1.1" lighting-color="#ffffff"><feDistantLight azimuth="235" elevation="58"/></feDiffuseLighting></filter>
<linearGradient id="vane" x1="0" y1="-154" x2="0" y2="-70" gradientUnits="userSpaceOnUse"><stop offset="0" stop-color="#14181C"/><stop offset="0.3" stop-color="#4A5159"/><stop offset="0.67" stop-color="#8C949D"/><stop offset="1" stop-color="#6C747C"/></linearGradient><linearGradient id="frm" x1="0" y1="-182" x2="0" y2="-62" gradientUnits="userSpaceOnUse"><stop offset="0" stop-color="#0B0D10"/><stop offset="0.10" stop-color="#2A3036"/><stop offset="0.24" stop-color="#1A1E23"/><stop offset="1" stop-color="#20262B"/></linearGradient><linearGradient id="sil" x1="0" y1="270" x2="0" y2="311" gradientUnits="userSpaceOnUse"><stop offset="0" stop-color="#132B55"/><stop offset="0.3" stop-color="#0E2143"/><stop offset="0.7" stop-color="#071226"/><stop offset="1" stop-color="#03060D"/></linearGradient><linearGradient id="leath" x1="0" y1="-232" x2="0" y2="0" gradientUnits="userSpaceOnUse"><stop offset="0" stop-color="#1E2A37"/><stop offset="0.3" stop-color="#151E28"/><stop offset="0.7" stop-color="#0C1219"/><stop offset="1" stop-color="#070B0F"/></linearGradient>
<linearGradient id="bar" x1="0" y1="-62" x2="0" y2="-36" gradientUnits="userSpaceOnUse"><stop offset="0" stop-color="#717D8A"/><stop offset="0.10" stop-color="#4A535D"/><stop offset="0.55" stop-color="#272D34"/><stop offset="1" stop-color="#101317"/></linearGradient>
<linearGradient id="rail" x1="0" y1="250" x2="0" y2="266" gradientUnits="userSpaceOnUse"><stop offset="0" stop-color="#8D98A4"/><stop offset="0.18" stop-color="#59626C"/><stop offset="0.6" stop-color="#2A3037"/><stop offset="1" stop-color="#0D1013"/></linearGradient>
<linearGradient id="alu" x1="0" y1="-46" x2="0" y2="236" gradientUnits="userSpaceOnUse"><stop offset="0" stop-color="#7C8792"/><stop offset="0.12" stop-color="#626D78"/><stop offset="0.35" stop-color="#454E57"/><stop offset="0.8" stop-color="#4A545E"/><stop offset="1" stop-color="#262C33"/></linearGradient><linearGradient id="capf" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#101317"/><stop offset="1" stop-color="#22272D"/></linearGradient><linearGradient id="edge" x1="0" y1="-38" x2="0" y2="226" gradientUnits="userSpaceOnUse"><stop offset="0" stop-color="#97A1AC"/><stop offset="0.24" stop-color="#7A858F"/><stop offset="0.34" stop-color="#2A3036"/><stop offset="0.62" stop-color="#22272C"/><stop offset="0.74" stop-color="#7A858F"/><stop offset="1" stop-color="#59626C"/></linearGradient><linearGradient id="plate" x1="0" y1="-38" x2="0" y2="226" gradientUnits="userSpaceOnUse"><stop offset="0" stop-color="#23282E"/><stop offset="0.3" stop-color="#181C20"/><stop offset="1" stop-color="#0E1114"/></linearGradient>
<linearGradient id="glassV" x1="0" y1="-36" x2="0" y2="250" gradientUnits="userSpaceOnUse"><stop offset="0" stop-color="#0B0E12"/><stop offset="0.25" stop-color="#050608"/><stop offset="1" stop-color="#020203"/></linearGradient>
<radialGradient id="cavity" cx="430" cy="-110" r="230" gradientUnits="userSpaceOnUse"><stop offset="0" stop-color="#05070A"/><stop offset="1" stop-color="#010102"/></radialGradient>
<radialGradient id="faceBase" cx="0" cy="0" r="${FACE}" gradientUnits="userSpaceOnUse"><stop offset="0" stop-color="${tone(add(mul(faceAmb, 0.0075), [0.002, 0.003, 0.005]))}"/><stop offset="0.72" stop-color="${tone(add(mul(faceAmb, 0.0032), [0.0015, 0.002, 0.004]))}"/><stop offset="1" stop-color="${tone(add(mul(faceAmb, 0.0016), [0.001, 0.0015, 0.003]))}"/></radialGradient>
${LAMPS.slice(0, 2).map((l, i) => { const [x, y] = lampAt(l); return `<radialGradient id="fl${i}" cx="${f(x)}" cy="${f(y)}" r="300" gradientUnits="userSpaceOnUse"><stop offset="0" stop-color="${tone(mul(L.col[i], 0.9))}" stop-opacity="${f(Math.min(1, 0.50 * l.w * L.glow * (1 - 0.98 * L.turned[i])))}"/><stop offset="0.25" stop-color="${tone(mul(L.col[i], 0.32))}" stop-opacity="${f(0.40 * l.w * L.glow * (1 - 0.98 * L.turned[i]))}"/><stop offset="1" stop-color="${tone(mul(L.col[i], 0.2))}" stop-opacity="0"/></radialGradient>`; }).join('')}
<linearGradient id="car" x1="0" y1="-78" x2="0" y2="78" gradientUnits="userSpaceOnUse"><stop offset="0" stop-color="#4C555E"/><stop offset="0.5" stop-color="#2B3138"/><stop offset="1" stop-color="#3E464E"/></linearGradient>
<radialGradient id="capg" cx="-22" cy="-30" r="118" gradientUnits="userSpaceOnUse"><stop offset="0" stop-color="#2C333B"/><stop offset="0.55" stop-color="#171B20"/><stop offset="1" stop-color="#0A0C0F"/></radialGradient>
<clipPath id="faceC"><circle r="${FACE}"/></clipPath><clipPath id="capC"><circle r="${K.cap - 6}"/></clipPath>
<clipPath id="sillR"><path d="${SILL}"/></clipPath><clipPath id="browR"><path d="${BROW}"/></clipPath><clipPath id="ventR"><path d="${VENT}"/></clipPath><clipPath id="roofR"><path d="${ROOF}"/></clipPath><clipPath id="carrR"><path d="${carrier(9, 1)}"/></clipPath>
<clipPath id="scrR"><path d="${SCREEN}"/></clipPath>
</defs>`;
}
// ---- the wings, drawn for the right side (x > 0) and mirrored in shape only
const BROW = 'M186 -208 C212 -234 236 -243 268 -242 C420 -238 556.6 -224 643.3 -200 C703.7 -182 737.6 -146 741.4 -100 L742.4 -82 C741.4 -58 731 -47 714.1 -47 L671.6 -47 C650.9 -47 641.5 -58 635.8 -78 C618.8 -134 573.6 -166 509.4 -179 C426 -193 330 -199 250 -200 L186 -200 Z';
const CREST = 'M204 -217 C230 -231 250 -231 270 -230 C420 -226 554.7 -212 639.6 -188 C696.1 -171 726.3 -138 730.1 -98 L730.1 -76';
const UNDER = 'M186 -200 L250 -200 C330 -199 426 -193 509.4 -179 C573.6 -166 618.8 -134 635.8 -78 C641.5 -58 650.9 -47 671.6 -47 L714.1 -47';
const ROOF = 'M190 -201 L250 -201 C330 -200 426 -194 509.4 -180 C573.6 -167 618.8 -135 635.8 -79 L639.6 -62 L620.7 -62 C605.6 -114 562.2 -146 501.9 -159 C420 -173 330 -179 250 -180 L190 -180 Z';
const FRAME = 'M190 -182 L250 -182 C330 -181 420 -175 501.9 -161 C564.1 -148 607.5 -116 622.6 -62 L190 -62 Z';
const SILL = 'M222 270 L727 270 Q743 270 741 283 L737 298 Q733 311 719 311 L266 311 Q250 311 240 299 Z';
const VENT = 'M264 -155 C340 -154 424 -148 492 -137 C549 -126 586.8 -104 600 -75 Q603.7 -66 592.4 -66 L262 -66 Q246 -66 248 -80 L252 -145 Q253 -155 264 -155 Z';
const CAPS = [[691, 25], [713, 115], [698, 205]], LEAN = [-33, -21], LOBES = CAPS.map(([x, y]) => [x + LEAN[0], y + LEAN[1]]);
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

const smax = (a, b, k) => { const h = Math.max(0, k - Math.abs(a - b)) / k; return Math.max(a, b) + h * h * k / 4; };
const lobeSd = (x, y, r) => { let d = 1e9; const sm = (a, b, k) => { const h = Math.max(0, k - Math.abs(a - b)) / k; return Math.min(a, b) - h * h * k / 4; }; LOBES.forEach(([bx, by], i) => { d = sm(d, Math.hypot(x - bx, y - by) - r[i], 28); }); return d; };
const lobeEdge = (y, o, mid) => {                     // the right edge at height y: r = 41 + offset per lobe, the offset tapering into the webs
  const u = s => { const t = Math.max(0, Math.min(1, s)); return t * t * (3 - 2 * t); }, r = [41 + o + (mid - o) * u((y - LOBES[0][1] + 4) / 34), 41 + mid, 41 + o + (mid - o) * u((LOBES[2][1] - y + 4) / 34)];
  const c = [664, ...LOBES.map(l => l[0])].filter(x => lobeSd(x, y, r) <= 0); if (!c.length) return 640; let a = Math.max(...c), b = 760; for (let k = 0; k < 40; k++) { const m = (a + b) / 2; if (lobeSd(m, y, r) <= 0) a = m; else b = m; } return a;
};
const carrier = (o, mid = o) => {                    // right edge: a lobe round each knob's foot with soft valleys; left edge straight
  const R = [41 + o, 41 + mid, 41 + o], pts = [], y0 = LOBES[0][1] - R[0], y1 = LOBES[2][1] + R[2], xl = 632 - Math.min(o, 1);
  for (let y = y0; y <= y1 + 0.01; y += 1) pts.push([Math.max(lobeEdge(y, o, mid), xl + 14), Math.min(y, y1)]);
  return `M${f(xl)} ${f(y0 + 13)} Q${f(xl)} ${f(y0)} ${f(xl + 13)} ${f(y0)} ` + pts.map(p => `L${f(p[0])} ${f(p[1])}`).join(' ') + ` L${f(xl + 13)} ${f(y1)} Q${f(xl)} ${f(y1)} ${f(xl)} ${f(y1 - 13)} Z`;
};
function wing(side, st) {
  const m = side < 0 ? 'scale(-1,1)' : 'scale(1,1)';
  let s = `<g transform="${m}">`;
  // switch plate: a satin aluminium nacelle behind a black anodised plate with a thin polished edge on its upper and lower lobes
  s += `<path d="${carrier(9, 1)}" fill="#000" fill-opacity="0.7" transform="translate(2,7)" filter="url(#b5)"/><path d="${carrier(9, 1)}" fill="url(#alu)"/><g clip-path="url(#carrR)"><rect x="620" y="-60" width="140" height="310" fill="#fff" filter="url(#blast)" opacity="0.09"/><path d="${carrier(5, 0)}" fill="none" stroke="#C2CBD4" stroke-width="5" stroke-opacity="0.22" filter="url(#b2)"/></g>`;
  s += `<path d="${carrier(1.5)}" fill="url(#edge)"/><path d="${carrier(0)}" fill="url(#plate)"/>`;
  // rail under the screen and the strut up to the pod
  s += `<path d="M224 266 L238 251 L640 251 L640 262 Q640 266 634 266 Z" fill="url(#rail)"/>`;
  s += `<path d="M246 251.6 H640" stroke="#9AA5B0" stroke-width="1.3" stroke-opacity="0.7" fill="none"/>`;
  s += `</g>`;
  // the strut's light depends on the side it faces, so it is drawn per side and not mirrored
  const q = side, A = [strutA[0] * q, strutA[1]], B = [strutB[0] * q, strutB[1]], nx = snx * q, ny = sny;
  const foot = o => { const x = A[0] + nx * o, y = A[1] + ny * o, k = (266 - y) / (B[1] - A[1]); return `${f(x + (B[0] - A[0]) * k)} 266`; };
  const strip = (o0, o1, c, op = 1) => `<path d="M${f(A[0] + nx * o0)} ${f(A[1] + ny * o0)} L${foot(o0)} L${foot(o1)} L${f(A[0] + nx * o1)} ${f(A[1] + ny * o1)} Z" fill="${c}" fill-opacity="${op}"/>`;
  const lit = q < 0 ? 1 : 0.62;                      // the key stands at 10:30: the left strut's upper face looks at it
  s += strip(-15, 15, '#101317') + strip(-14, -4, '#1B2026') + strip(-4, 13, mix('#20262C', '#5A646E', lit)) + strip(9.5, 13, mix('#39424B', '#8C96A1', lit)) + strip(-5.2, -3.8, '#050607');
  // vent: a satin frame, a black cavity, three bright vanes
  s += `<g transform="${m}"><path d="${FRAME}" fill="url(#frm)"/><path d="${VENT}" fill="url(#cavity)" stroke="#000" stroke-width="3"/>`;
  s += `<g clip-path="url(#ventR)">${[319, 420, 521].map((x, i) => `<rect x="${x - 5}" y="-156" width="12" height="96" fill="#000"/><rect x="${x}" y="-156" width="3.4" height="86" fill="url(#vane)" fill-opacity="${0.55 - 0.08 * i}"/><rect x="${x}" y="-156" width="1.5" height="86" fill="url(#vane)" fill-opacity="${1 - 0.12 * i}"/>`).join('')}<path d="M240 -152 C340 -152 424 -146 492 -134 C550 -123 588 -102 602 -72" stroke="#000" stroke-width="12" stroke-opacity="0.8" fill="none" filter="url(#b5)"/></g>`;
  s += `<path d="M258 -64.4 H594.5 Q603 -65 600 -74" stroke="#7B8691" stroke-width="1.3" stroke-opacity="0.7" fill="none"/>`;
  // the hood's underside, where the lamps sit: black suede in the brow's shadow
  s += `<path d="${ROOF}" fill="#0B0D11"/><g clip-path="url(#roofR)"><rect x="180" y="-210" width="490" height="160" fill="#141820"/><rect x="180" y="-210" width="490" height="160" fill="#fff" filter="url(#nap)" opacity="0.12"/><rect x="180" y="-210" width="490" height="160" fill="#fff" filter="url(#suede)" opacity="0.20"/><path d="${UNDER}" stroke="#000" stroke-width="15" stroke-opacity="0.75" fill="none" filter="url(#b2)"/></g>`;
  // satin bar between vent and screen
  s += `<path d="M232 -62 L632 -62 Q642 -60 642 -48 L642 -44 Q642 -36 632 -36 L232 -36 Z" fill="url(#bar)"/><path d="M240 -61.4 H628" stroke="#9AA5B0" stroke-width="1.2" stroke-opacity="0.6"/></g>`;
  // screen glass
  s += `<g transform="${m}"><path d="${SCREEN}" fill="url(#glassV)" stroke="#2E353D" stroke-width="1.6"/></g>`;
  // brow: smooth navy leather over a padded roll that bends down at its outer end (ref_02)
  s += `<g transform="${m}"><path d="${BROW}" fill="#000" transform="translate(0,6)" fill-opacity="0.7" filter="url(#b5)"/><path d="${BROW}" fill="url(#leath)"/><g clip-path="url(#browR)">`;
  const key = side < 0 ? 1 : 0.8;
  s += `<path d="${UNDER}" stroke="#02040A" stroke-width="40" stroke-opacity="0.9" fill="none" filter="url(#b9)"/>`;
  s += `<path d="${CREST}" stroke="#4C5F82" stroke-width="26" stroke-opacity="${f(0.70 * key)}" fill="none" filter="url(#b9)" transform="translate(0,5)"/>`;
  s += `<path d="${CREST}" stroke="#90A6C6" stroke-width="9" stroke-opacity="${f(0.50 * key)}" fill="none" filter="url(#b5)" transform="translate(0,1)"/>`;
  s += `<rect x="160" y="-250" width="610" height="220" fill="#fff" filter="url(#grainD)" opacity="0.16"/><rect x="160" y="-250" width="610" height="220" fill="#fff" filter="url(#grainL)" opacity="0.05"/>`;
  // the leather gathers on the inside of the bend
  s += `<g filter="url(#b1)" stroke-linecap="round">${Array.from({ length: 15 }, (_, i) => { const w = (-78 + i * 4.4 + 1.7 * Math.sin(i * 2.7)) * Math.PI / 180, r0 = 123, r1 = 131 + 13 * (((i * 37) % 11) / 11), p = (r, q) => `${f(519 + r * Math.cos(w + q))} ${f(-58 + r * Math.sin(w + q))}`, e = Math.sin(Math.PI * (i + 1) / 16) ** 1.5; return `<path d="M${p(r0, 0)} Q${p((r0 + r1) / 2, 0.012)} ${p(r1, 0.004)}" stroke="#000" stroke-width="2.2" stroke-opacity="${f(0.36 * e)}" fill="none"/><path d="M${p(r0, 0.02)} Q${p((r0 + r1) / 2, 0.032)} ${p(r1, 0.024)}" stroke="#8CA3C6" stroke-width="1.4" stroke-opacity="${f(0.13 * e)}" fill="none"/>`; }).join('')}</g></g></g>`;
  // the lower dash: the car's blue suede with its row of stitches, the foot the display stands on
  s += `<g transform="${m}"><path d="${SILL}" fill="url(#sil)"/><g clip-path="url(#sillR)"><rect x="210" y="262" width="550" height="64" fill="#fff" filter="url(#nap)" opacity="0.05"/><rect x="210" y="262" width="550" height="64" fill="#fff" filter="url(#suede)" opacity="0.15"/><path d="M214 270 H760" stroke="#000" stroke-width="9" stroke-opacity="0.75" filter="url(#b2)"/><path d="M226 283.4 H752 M226 293.4 H752" stroke="#000" stroke-width="3.4" stroke-opacity="0.42"/></g><path d="M236 282.4 H733" stroke="#6F93C6" stroke-width="1.6" stroke-opacity="0.60" stroke-dasharray="7.5 4.6"/><path d="M241 292.4 H730" stroke="#5F82B4" stroke-width="1.6" stroke-opacity="0.50" stroke-dasharray="7.5 4.6"/></g>`;
  s += knobs(side);
  return s;
}
const PRINT = (() => { const CAP = '#727C86', PLATE = '#646E78', DARK = '#0B0C0E';
const spin = (n, d, w) => Array.from({ length: n }, (_, k) => `<path d="${d}" transform="rotate(${360 * k / n})" stroke-width="${w}"/>`).join('');
const FAN = `<circle r="11" stroke-width="1.4"/><circle r="1.9" fill="${CAP}" stroke="none"/>` + spin(12, 'M0 -2.4 Q2.7 -5.4 1.5 -9.4', 1.15);
const FOG = `<path d="M-1.4 -7.6 A8.4 7.6 0 0 0 -1.4 7.6 Z" stroke-width="1.5"/><path d="M2.2 -5 h8.4 M2.2 0 h8.4 M2.2 5 h8.4" stroke-width="1.3"/><path d="M6.2 -8 q2.4 2.7 0 5.3 q-2.4 2.7 0 5.3 q2.4 2.7 0 5.3" stroke-width="1.3"/>`;
const SCREEN = 'M-10.4 -2.6 Q0 -8.4 10.4 -2.6 L6.7 7.6 Q0 4 -6.7 7.6 Z';
const WASH = `<path d="${SCREEN}" stroke-width="1.4"/><path d="M0 8.6 L-5 -2.4" stroke-width="1.4"/><path d="M1.2 1.6 V-7 M1.2 -7 Q0.6 -11.6 -3.6 -11.2 M1.2 -7 Q1.8 -11.6 6 -11.2" stroke-width="1.2" stroke-dasharray="2.1 1.7" stroke-linecap="butt"/>`;
const WARM = `<path d="${SCREEN}" stroke-width="1.4"/><path d="M-3.8 3.4 q-1.7 -1.8 0 -3.6 q1.7 -1.8 0 -3.6 M0 2.8 q-1.7 -1.8 0 -3.6 q1.7 -1.8 0 -3.6 M3.8 3.4 q-1.7 -1.8 0 -3.6 q1.7 -1.8 0 -3.6" stroke-width="1.2"/>`;
const CAR = `<path d="M-17 2.4 C-12 0.6 -7.5 -0.6 -4.5 -2.9 C-2 -4.8 2.5 -5.2 6 -4.4 C10 -3.4 13.5 -2.6 16.4 -2.4 L16.8 3.4 L13.6 4.2 A3 3 0 0 0 7.8 4.2 L-7.6 4.2 A3 3 0 0 0 -13.4 4.2 L-16 4 Z" fill="${CAP}" stroke="none"/><path d="M-1.6 0.9 A2.6 1.8 0 1 1 2.6 0.7 M1.3 -0.3 L2.7 0.9 L4 -0.4" stroke="${DARK}" stroke-width="0.9"/>`;
const word = (t, x, y, s, c) => `<text x="${x}" y="${y}" font-family="Michroma" font-size="${s}" fill="${c}" text-anchor="middle">${t}</text>`;
const sym = (s) => `<g transform="translate(0,1.8)" fill="none" stroke="${CAP}" stroke-linecap="round" stroke-linejoin="round">${s}</g>`;
const at = (r, a) => [r * Math.sin(a * Math.PI / 180), -r * Math.cos(a * Math.PI / 180)].map(v => +v.toFixed(2));
// a scale that widens from a point: inner arc r0, outer arc from r0 to r1, `n` rungs
const scale = (a0, a1, r0, r1, n) => { const N = 24, out = [], inn = []; for (let k = 0; k <= N; k++) { const u = k / N, a = a0 + (a1 - a0) * u; out.push(at(r0 + (r1 - r0) * Math.sqrt(u), a)); inn.push(at(r0, a)); }
  let d = 'M' + [...out, ...inn.reverse()].map(p => p.join(' ')).join('L') + 'Z'; for (let k = 1; k <= n; k++) { const u = k / (n + 1), a = a0 + (a1 - a0) * u; d += `M${at(r0, a).join(' ')}L${at(r0 + (r1 - r0) * Math.sqrt(u), a).join(' ')}`; } return `<path d="${d}" stroke-width="0.9"/>`; };
const BLOWER = [0, 90, 180, 270].map(a => `<path d="M0 -0.4 C-2.4 -1.6 -2.2 -4.6 0.4 -4.6 C2.4 -4.6 2 -2.2 0 -0.4 Z" transform="rotate(${a + 20})" fill="${PLATE}" stroke="none"/>`).join('');
const HEAT = `<path d="M-1.6 3.4 q-1.4 -1.7 0 -3.4 q1.4 -1.7 0 -3.4 M1.6 3.4 q-1.4 -1.7 0 -3.4 q1.4 -1.7 0 -3.4" stroke-width="1"/>`;
const SEAT = `<circle cx="-1.6" cy="-3.6" r="1.1" fill="${PLATE}" stroke="none"/><path d="M-1.9 -1.6 L-0.9 2 H2.4 L3.4 4.4" stroke-width="1.2"/>`;
const plate = (p, s) => `<g transform="translate(${p.join(',')})" fill="none" stroke="${PLATE}" stroke-linecap="round" stroke-linejoin="round">${s}</g>`;
const out = { '-1': '', 1: '' };
for (const side of [-1, 1]) CAPS.forEach(([cx, cy], i) => {
  const cap = side < 0 ? [sym(FAN), sym(FOG), sym(WASH)][i] : [sym(CAR), word('AUTO', 0, 4.6, 8.8, CAP), sym(WARM)][i];
  out[side] += `<g transform="translate(${cx * side},${cy})">${cap}</g>`;
  const fx = (cx + LEAN[0]) * side, fy = cy + LEAN[1]; let b = '';
  if (side < 0) { b += word('AUTO', -2, -28.2, 7, PLATE); }
  else if (i === 0) b += plate(at(32, 14), BLOWER) + `<g fill="none" stroke="${PLATE}">${scale(-62, -6, 27, 34, 3)}</g>`;
  else if (i === 1) b += plate(at(31.5, 6), HEAT) + `<g fill="none" stroke="${PLATE}">${scale(-150, -14, 27, 34, 4)}</g>`;
  else b += plate(at(31.5, -26), SEAT) + plate(at(31.5, 14), SEAT);
  out[side] += `<g transform="translate(${fx},${fy})">${b}</g>`;
});
return out; })();
const ICON = {
  fan: `<circle r="3" fill="none" stroke-width="1.6"/><circle r="12.5" fill="none" stroke-width="1.6"/>${[0, 45, 90, 135, 180, 225, 270, 315].map(a => `<path d="M0 -4 Q4 -8 1 -11.5" transform="rotate(${a})" fill="none" stroke-width="1.5"/>`).join('')}`,
  lamp: `<path d="M-1 -8 A9 8 0 0 0 -1 8 Z" fill="none" stroke-width="1.7"/><path d="M3 -6 h8 M3 -2 h8 M3 2 h8 M3 6 h8 M7 -10 q3 5 0 10 q-3 5 0 10" fill="none" stroke-width="1.5"/>`,
  wipe: `<path d="M-12 3 Q0 -10 12 3 L8 8 Q0 1 -8 8 Z" fill="none" stroke-width="1.6"/><path d="M0 5 L6 -6 M-6 -10 v2 M0 -13 v2 M6 -11 v2" fill="none" stroke-width="1.5"/>`,
  car: `<path d="M-12 4 Q-11 -1 -5 -2 L-1 -6 H5 L9 -2 Q12 -1 12 4 Z" fill="none" stroke-width="1.6"/><circle cx="-6" cy="5" r="2.4" fill="none" stroke-width="1.5"/><circle cx="7" cy="5" r="2.4" fill="none" stroke-width="1.5"/>`,
  auto: null,
  sun: `<circle r="4.5" fill="none" stroke-width="1.6"/>${[0, 45, 90, 135, 180, 225, 270, 315].map(a => `<path d="M0 -8 v-4" transform="rotate(${a})" stroke-width="1.6"/>`).join('')}`,
};
function knobs(side) {
  const icons = side < 0 ? ['fan', 'lamp', 'wipe'] : ['car', 'auto', 'sun'], R = 26, B = 22.5;
  return CAPS.map(([x, y], i) => {
    const bx = LEAN[0] * side, by = LEAN[1], dir = Math.atan2(by, bx), pt = (r, a, o = [0, 0]) => `${f(o[0] + r * Math.cos(a))} ${f(o[1] + r * Math.sin(a))}`;
    let s = `<g transform="translate(${x * side},${y})">`;
    s += `<circle cx="${f(bx + 4 * side)}" cy="${f(by + 8)}" r="${B + 5}" fill="#000" fill-opacity="0.85" filter="url(#b5)"/><circle cx="${bx}" cy="${by}" r="${B}" fill="#07080A"/>`;
    // the visible flank of the barrel: 26 ribs that run back to its foot, brightest where it faces the key
    for (let k = 0; k < 26; k++) { const a = dir + (k - 12.5) * 7.4 * Math.PI / 180, h = 2.5 * Math.PI / 180, up = 0.07 + 0.93 * bell(a * 180 / Math.PI + 90, 90 + (-86) + 0, 30) + 0.18 * bell(a * 180 / Math.PI + 90, 90 + (side < 0 ? -20 : 200), 40);
      s += `<path d="M${pt(B, a - h, [bx, by])} L${pt(R, a - h)} L${pt(R, a + h)} L${pt(B, a + h, [bx, by])} Z" fill="${ramp([[0, '#0B0D0F'], [0.5, '#2C333A'], [1, '#707B86']], up)}"/>`; }
    // cap: a rolled rim, a recessed face, the icon and an unlit index dot
    s += `<circle r="${R}" fill="#0A0C0E"/><path d="${arc(R - 1.2, -80, 60)}" stroke="#6A747E" stroke-width="1.6" stroke-opacity="0.9" fill="none"/><path d="${arc(R - 1.2, 60, 280)}" stroke="#252A30" stroke-width="1.6" fill="none"/><circle r="21.6" fill="#050607"/><circle r="20.8" fill="url(#capf)"/><path d="${arc(20.6, 110, 250)}" stroke="#39414A" stroke-width="1" fill="none"/>`;
    s += `<circle cy="-15" r="1.7" fill="#3A2623"/>`;
    return s + '</g>';
  }).join('') + PRINT[side];
}
// ---- screens
const J = { font: 'Jost' }, CAPT = '#727C86', CELL = 0.60, AIR = 0.04;
// live figures stand in fixed cells, as the kit sets them, so no digit moves when its neighbour changes
const Fig = (str, x, y, em, o = {}) => { const w = (str.length * (CELL + AIR) - AIR) * em, x0 = o.a === 'end' ? x - w : x - w / 2; return [...str].map((d, i) => T(d, x0 + (i * (CELL + AIR) + CELL / 2) * em, y, em, { ...J, w: 600, c: (o.lead ?? 0) > i ? '#2A3036' : '#F4F6F8' })).join(''); };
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
    const tx = cx + sx * 31, ty = cy + sy * 48, bx = cx + sx * 73;
    return `<rect x="${f(tx - 6.5)}" y="${f(ty - 15)}" width="13" height="30" rx="3.2" fill="${tyreC(v)}"/><rect x="${f(bx - 31)}" y="${f(ty - 18)}" width="62" height="36" rx="2" fill="#07090B" stroke="#1C2228" stroke-width="1"/>` + Fig(String(v), bx, ty + 10.5, 30);
  };
  s += box(-1, -1, st.t[0]) + box(1, -1, st.t[1]) + box(-1, 1, st.t[2]) + box(1, 1, st.t[3]);
  s += T('°F', cx - 73, cy + 11, 33, { ...J, w: 900, c: CAPT }) + T('°F', cx + 73, cy + 11, 33, { ...J, w: 900, c: CAPT });
  s += T('TYRE STATUS', cx, 239, 28, { ...J, w: 800, c: CAPT, ls: 0.6 });
  // speed, the unit, fuel and tyre heat
  const sp = String(Math.round(st.mph)).padStart(3, '0'), lead = sp === '000' ? 2 : sp.match(/^0*/)[0].length, sx = -332;
  s += Fig(sp, sx, 72, 60, { lead });
  s += T('MPH', sx, 105, 32, { ...J, w: 900, c: CAPT, ls: 2 });
  const stack = (x, v, redLow) => { let q = ''; const still = redLow && v >= 0.995;   // free roam never burns fuel: a full stack drops to the static cap
 for (let k = 0; k < 9; k++) { const on = k < Math.round(v * 9), low = redLow ? v < 0.15 : k === 8 && v > 0.95; q += `<rect x="${x}" y="${f(205 - k * 10.6)}" width="14" height="8" rx="1" fill="${on ? (low ? '#FF3A32' : still ? CAPT : '#E9EEF2') : '#1E2429'}"/>`; } return q; };
  s += stack(sx - 32, st.fuel, true) + stack(sx + 18, st.heat, false);
  s += `<g stroke="${CAPT}" stroke-width="2" fill="none" transform="translate(${sx - 25},230)"><path d="M-8 8 V-8 H2 V8 M-10 8 H4 M-5 -5 H-1 V-1 H-5 Z M2 -2 H5 V5 a2 2 0 0 0 4 0 V-4 L6 -7"/></g>`;
  s += `<g stroke="${CAPT}" stroke-width="2" fill="none" transform="translate(${sx + 25},230)"><path d="M-6 7 C-11 2 -9 -8 -5 -9 M6 7 C11 2 9 -8 5 -9 M-7 7 H7 M-4 7 v3 M0 7 v3 M4 7 v3 M0 -7 v7 M0 3 v0.6"/></g>`;
  // brake travel on the outer edge
  s += `<rect x="-616" y="44" width="5" height="150" rx="2.5" fill="#1B2025"/><rect x="-616" y="${f(44 + 150 * (1 - st.brk))}" width="5" height="${f(150 * st.brk)}" rx="2.5" fill="${st.brk > 0 ? '#FF3A32' : '#1B2025'}"/>`;
  return s + '</g>';
}
function rightScreen(st, logo) {
  const cx = 370, cy = 122, q = 76;
  let s = '';
  s += logo;
  // the ring of the real right screen carries the G meter: a double rim open at the foot for its value
  s += `<path d="${arc(q, 214, 506)}" transform="translate(${cx},${cy})" fill="none" stroke="${CAPT}" stroke-width="3"/><path d="${arc(q - 5.5, 218, 502)}" transform="translate(${cx},${cy})" fill="none" stroke="#3A424A" stroke-width="1.2"/>`;
  s += `<g transform="translate(${cx},${cy})"><circle r="40" fill="none" stroke="#4A535B" stroke-width="1.2"/><path d="M-64 0 H64 M0 -64 V52" stroke="#343B42" stroke-width="1.2"/>`;
  const gn = Math.max(1, Math.hypot(st.glat, st.glong) / 1.5), gx = -40 * st.glat / gn, gy = 40 * st.glong / gn;   // the force the driver feels, as on every shipped dash (common/gball): braking pushes it forward, a right turn pushes it left
  s += `<circle cx="${f(gx)}" cy="${f(gy)}" r="9.5" fill="#F4F6F8"/>` + T(st.g, 11, 84, 30, { ...J, w: 600, c: '#F4F6F8', a: 'end' }) + T('G', 16, 84, 27, { ...J, w: 800, c: CAPT, a: 'start' }) + `</g>`;
  // power and its peak, where the clock and the outside temperature stand
  const rx = 602, wide = Math.max(st.hp, st.peak) > 999;   // a car that has made 1,000 keeps the smaller figures
  s += Fig(String(st.hp), rx - 50, 108, wide ? 36 : 45, { a: 'end' }) + T('HP', rx, 108, 26, { ...J, w: 900, c: CAPT, a: 'end', ls: -0.3 });
  s += `<rect x="${rx - 136}" y="126" width="136" height="5" rx="2.5" fill="#1B2025"/><rect x="${rx - 136}" y="126" width="${f(136 * Math.min(1, st.hp / st.hpMax))}" height="5" rx="2.5" fill="#E9EEF2"/><rect x="${f(rx - 136 + 136 * Math.min(1, st.peak / st.hpMax) - 1.2)}" y="121" width="2.4" height="15" fill="#E9EEF2"/>`;
  s += T('MAX', rx - 138, 167, 28, { ...J, w: 900, c: CAPT, a: 'start', ls: -0.5 }) + Fig(String(st.peak), rx, 167, wide ? 25.5 : 30, { a: 'end' });
  // throttle travel on the outer edge, the twin of the brake
  s += `<rect x="611" y="44" width="5" height="150" rx="2.5" fill="#1B2025"/><rect x="611" y="${f(44 + 150 * (1 - st.thr))}" width="5" height="${f(150 * st.thr)}" rx="2.5" fill="#E9EEF2"/>`;
  return s;
}
// ---- the light of each stage: rest blue, amber runs down from 12 o'clock through the build-up, steady amber at the shift, red wall on the limiter
function light(st) {
  const lim = !!st.limiter, sh = !lim && st.rpm >= st.shift;
  const t = lim || sh ? 1 : Math.max(0, Math.min(1, (st.rpm - 0.9 * st.shift) / (0.1 * st.shift)));
  const glow = lim ? 0.80 : sh ? 1.25 : 0.62 + 0.4 * t;
  const turned = LAMPS.map(l => smooth((t - l.o) / 0.28)), col = turned.map(a => lerp3(BLUE, AMBER, a)), wcol = lim ? LAMPS.map(() => REDL) : col;
  const wallAt = (a, k, dp = 1) => { let c = [0, 0, 0]; LAMPS.forEach((l, i) => { c = add(c, mul(deep(wcol[i], dp), l.w * (bell(a, l.a, 19) * 1.75 + bell(a, l.a, 50) * 0.26))); }); return tone(add(mul(c, k * glow * (sh ? (K.compact ? 1.12 : 1.62) : 1)), [0.004, 0.006, 0.009])); };
  const expo = 1 / (1 + 0.5 * (glow - 0.62)), rim = 1 + 0.12 * Math.max(0, Math.min(1, (glow - 1.02) / 0.23)), near = off => { const w = 2 * 222 * Math.sin(rad(off) / 2); return (200 / Math.hypot(200, w)) ** 3; };
  const wallSum = a => { let c = [0, 0, 0]; LAMPS.forEach((l, i) => { c = add(c, mul(wcol[i], l.w * near(a - l.a))); }); return mul(c, glow * expo * rim * 0.57 * (lim ? 1 : 1)); };
  const wallEven = (a, up) => { const rise = 1 - 0.55 * (1 - up) ** 2.2, c = mul(wallSum(a), rise); return lin([c[0], c[1] * 0.65 / 0.42 * deepG(rise * 0.45), c[2]]); };
  const wallLine = (a, share) => { const w = wallSum(a), c = [w[0], w[1] * 0.65 / 0.42, w[2]], m = Math.max(...c); return lin(c.map(v => (v + (m - v) * 0.2) * share)); };
  return { wallEven, wallLine, lim, sh, t, turned, on: !lim || st.on !== false, glow, col, wcol, wallAt, ring: lim ? tone(mul(REDL, 2.4)) : tone(mul(AMBER, 2.0)), warm: t };
}
function pod(st, L, top) {
  const A = k => scaleA(k, top);
  let s = `<circle cy="9" r="${POD + 9}" fill="#000" fill-opacity="0.85" filter="url(#b9)"/><circle r="${POD}" fill="#07080A"/>`;
  // toothed outer edge: reads on the top arc, where the key grazes it
  const satin = [[0, '#0A0C0E'], [0.35, '#20262C'], [0.7, '#48515B'], [1, '#97A2AE']];
  const top_ = a => 0.05 + 0.95 * bell(a, -30, 42) + 0.72 * bell(a, 34, 34) + 0.12 * bell(a, 180, 60);
  s += conic(257.6, 264.4, 240, a => ramp(satin, Math.min(1, top_(a))));
  for (let k = 4; k <= 156; k++) { const a = k * 2.25; s += `<path d="${seg(259.6, 262.8, a - 0.32, a + 0.32)}" fill="#050607"/>`; }
  s += `<path d="${seg(257.6, 264.6, -7.4, 7.4)}" fill="#07080A"/><path d="M-28 ${f(-Math.sqrt(265.8 ** 2 - 784))} L-28 -256.6 L28 -256.6 L28 ${f(-Math.sqrt(265.8 ** 2 - 784))} A265.8 265.8 0 0 0 -28 ${f(-Math.sqrt(265.8 ** 2 - 784))}Z" fill="#59636D"/><path d="M-28 -264.4 L28 -264.4" stroke="#97A2AE" stroke-width="1"/>`;
  const lip = a => 0.02 + 0.10 * bell(a, 96, 40) + 0.05 * bell(a, -38, 40);
  s += conic(LIP0, 253.4, 240, a => ramp(satin, lip(a)));
  s += conic(253.8, 255.4, 240, a => ramp([[0, '#2A3036'], [1, '#97A2AE']], Math.min(1, 0.25 + 0.8 * bell(a, -30, 50) + 0.6 * bell(a, 34, 40) + 0.3 * bell(a, 110, 50))));
  s += `<circle r="${LIP0}" fill="none" stroke="#000" stroke-width="2.4"/>`;
  // the conical wall: the brightest large area, pale at the lip, saturated at the face
  for (let i = 0; i < 12; i++) { const h = 23.2 / 12, r = 206.4 + i * h; s += conic(r, r + h + (i < 11 ? 1.2 : 0), 240, a => L.wallEven(a, (i + 0.5) / 12)); }
  s += `<circle r="${FACE + 0.2}" fill="none" stroke="#000" stroke-width="1.6" stroke-opacity="0.75"/>`;
  s += conic(229.7, 231.7, 240, a => L.wallLine(a, 1.6)) + conic(234.1, 235.5, 240, a => L.wallLine(a, 0.8));
  // ---- face
  s += `<g clip-path="url(#faceC)"><circle r="${FACE}" fill="url(#faceBase)"/><circle r="${FACE}" fill="url(#fl0)"/><circle r="${FACE}" fill="url(#fl1)"/>`;
  let wide = '', midd = '', core = '';
  for (const [li, l] of LAMPS.entries()) for (const opp of [false, true]) {
    const cw = tone(mul(deep(L.col[li], 0.62), 0.16)), cm = tone(mul(deep(L.col[li], 0.80), 0.55)), cc = tone(add(mul(L.col[li], 1.35), [0.02, 0.10, 0.05]));
    const pts = []; for (let r = K.cap - 4; r <= FACE; r += 6) { const th = streak(l, r, opp); pts.push([r, ...P(r, th)]); }
    for (let i = 1; i < pts.length; i++) {
      const r = (pts[i][0] + pts[i - 1][0]) / 2, u = r / FACE;
      const env = l.ray[+opp] * (1 + (l.rim[+opp] - 1) * smooth((u - 0.55) / 0.4));
      const w = env * L.glow, d = `M${f(pts[i - 1][1])} ${f(pts[i - 1][2])} L${f(pts[i][1])} ${f(pts[i][2])}`;
      wide += `<path d="${d}" stroke="${cw}" stroke-opacity="${f(0.34 * w * (1 - 0.92 * L.turned[li]))}"/>`; midd += `<path d="${d}" stroke="${cm}" stroke-opacity="${f(Math.min(1, 0.95 * w * (1 - 0.35 * L.turned[li])))}"/>`; core += `<path d="${d}" stroke="${cc}" stroke-opacity="${f(Math.min(1, 1.05 * w))}"/>`;
    }
  }
  s += `<g stroke-width="34" fill="none" filter="url(#b9)">${wide}</g><g stroke-width="${f(11 - 4 * L.warm)}" fill="none" filter="url(#b5)">${midd}</g><g stroke-width="3.2" fill="none" filter="url(#b2)">${core}</g>`;
  let g = ''; for (let r = K.cap + 1, k = 0; r < FACE; r += 1.25, k++) { const v = rnd(k); g += `<circle r="${f(r)}" stroke="${v > 0.5 ? '#FFFFFF' : '#000000'}" stroke-opacity="${f(v > 0.5 ? 0.015 + 0.08 * (v - 0.5) : 0.05 + 0.15 * (0.5 - v))}"/>`; }
  s += `<g fill="none" stroke-width="0.8">${g}</g>`;
  s += `<circle r="${FACE - 3}" fill="none" stroke="#000" stroke-width="16" stroke-opacity="0.45" filter="url(#b5)"/></g>`;
  if (K.compact) s += `<g clip-path="url(#faceC)"><circle r="155" fill="none" stroke="#000" stroke-width="54" stroke-opacity="0.84" filter="url(#b5)"/></g>`;
  // ---- the printed rail: two rings, rungs every 100 rpm in the first two and the last two thousands, a half mark elsewhere
  const ink = mix('#BCD3E8', '#E4CCBB', L.t), end = A(top) + 0.0;
  s += `<path d="${seg(K.compact ? 192 : RAIL_I, RAIL_O, A(st.shift / 1000), A(st.lim / 1000))}" fill="${L.lim ? '#FF6350' : '#DC4235'}"/>`;   // the rail's own cells, red; rails and rungs run on over them
  s += `<path d="${arc(RAIL_O, START, end)}" fill="none" stroke="${ink}" stroke-width="${K.compact ? 2.8 : 1.3}" stroke-opacity="0.85"/><path d="${arc(RAIL_I, START, end)}" fill="none" stroke="${ink}" stroke-width="${K.compact ? 0 : 1.1}" stroke-opacity="0.75"/>`;
  for (let k = 0; k <= top * 10; k++) {
    const q = k / 10, dense = !K.compact && (q <= 2.0001 || q >= Math.min(top - 2, Math.floor(st.shift / 1000)) - 0.0001), half = k % 5 === 0;
    if ((!half && !dense) || k % 10 === 0) continue;
    const [x0, y0] = P(half ? 188 : RAIL_I, A(q)), [x1, y1] = P(RAIL_O, A(q));
    s += `<path d="M${f(x0)} ${f(y0)} L${f(x1)} ${f(y1)}" stroke="${ink}" stroke-width="${K.compact ? 3 : half ? 1.5 : 1}" stroke-opacity="${half ? 0.9 : 0.7}"/>`;
  }
  // red zone, on the wall behind the cells: the car's low step with chamfered ends, from the live shift point to the live limiter
  {
    const a0 = A(st.shift / 1000), a1 = A(st.lim / 1000), r0 = 206.4, r1 = K.compact ? 216.5 : 214.4, ch = Math.min(3 / r1 * 180 / Math.PI, 0.4 * (a1 - a0)), low = r1 - ch * Math.PI / 180 * r1;
    const out = [P(low, a0)]; for (let i = 0; i <= 24; i++) out.push(P(r1, a0 + ch + (a1 - a0 - 2 * ch) * i / 24)); out.push(P(low, a1)); for (let i = 24; i >= 0; i--) out.push(P(r0, a0 + (a1 - a0) * i / 24));
    s += `<path d="M${out.map(q => q.map(f).join(' ')).join('L')}Z" fill="${L.lim ? '#FF6350' : '#DC4235'}"/>`;
    const [x0, y0] = P(188, a1), [x1, y1] = P(RAIL_O, a1); s += `<path d="M${f(x0)} ${f(y0)} L${f(x1)} ${f(y1)}" stroke="#C6D0DA" stroke-width="${K.compact ? 3 : 2.4}"/>`;   // the limiter: the car's longer rung
  }
  // numerals: upright, wide and square, one constant level
  const cap = K.compact ? 43.2 : top > 10 ? 20.5 : NUM_CAP;   // compact: clear of the gear ring (r 114)
  for (let q = 0; q <= top; q += K.compact ? (top > 10 ? 3 : 2) : 1) {
    const sw = K.compact ? 7.2 : top > 10 ? 3.1 : 1.9;
    if (K.compact && q >= 10 && A(q) > A(st.shift / 1000) - 24) continue;   // two figures would run under the red zone
    const size = cap / 0.72, ink = glyphs(String(q), size), c = P(1, A(q)), lim = (K.compact ? 185 : 182.5) - sw / 2;
    if (q % 10 === 4) { const w = 0.875 * size, h = 0.75 * size, x0 = ink.w / 2 - w; ink.p = ink.p.filter(p => p[0] < x0 - 1e-3); for (const [u, v] of [[0, 0], [.205, 0], [.61, .19], [1, .49], [1, .735], [.61, 1], [.38, 1], [0, .735]]) ink.p.push([x0 + u * w, (v - 0.5) * h]); }
    let lo = 90, hi = 190; for (let i = 0; i < 24; i++) { const m = (lo + hi) / 2; if (ink.p.some(p => Math.hypot(c[0] * m + p[0], c[1] * m + p[1]) > lim)) hi = m; else lo = m; }
    const x = c[0] * lo + ink.dx, y = c[1] * lo + ink.dy;
    if (Q.includes('four') && q % 10 === 4) {   // the font's 4 is closed; the car's is open
      const w4 = 0.875 * size + sw, right = c[0] * lo + ink.w / 2 + sw / 2, cp = 0.75 * size + sw, yb = c[1] * lo + ink.h / 2 + sw / 2;
      s += four(right - w4, w4, yb, cp, { c: '#000', op: 0.55, g: 5 }).replace('<path', '<path filter="url(#b2)"') + four(right - w4, w4, yb, cp, { c: '#C6D0DA' });
      if (q > 10) { const one = glyphs('1', size), xl = c[0] * lo - ink.w / 2; s += T('1', xl + one.w / 2 + one.dx, y, size, { c: '#C6D0DA', sw }); }
    } else
    s += T(String(q), x, y, size, { c: '#000', op: 0.55, sw: 7 }).replace('<text', '<text filter="url(#b2)"') + T(String(q), x, y, size, { c: '#C6D0DA', sw });
    if (st.id) (ZONES[(K.compact ? 'c_' : '') + st.id] ??= {})[q] = [c[0] * lo, c[1] * lo, ink.w, ink.h].map(v => +v.toFixed(1));
  }
  // raised steel blocks at the thousands: standing from the wall over the rail, each lit by its nearest lamps
  for (let q = 0; q <= top; q++) {
    const a = A(q), flank = sgn => { let c = [0, 0, 0]; LAMPS.forEach((l, i) => { const d = ((l.a - a) % 360 + 540) % 360 - 180; if (Math.sign(d) === sgn) c = add(c, mul(L.wcol[i], l.w * Math.exp(-((d / 60) ** 2)))); }); return tone(add(mul(c, 0.85 * L.glow), [0.012, 0.015, 0.018])); };
    s += `<g transform="rotate(${f(a)})"><rect x="-7" y="-213" width="14" height="27" rx="2" fill="#000" fill-opacity="0.75" filter="url(#b2)"/>`;
    s += `<rect x="-4.9" y="-217" width="9.8" height="27" fill="#05070A"/><rect x="-4.9" y="-217" width="1.7" height="27" fill="${flank(-1)}"/><rect x="3.2" y="-217" width="1.7" height="27" fill="${flank(1)}"/>`;
    s += `<rect x="-3.2" y="-217" width="6.4" height="23.2" fill="#27313B"/><rect x="-3.2" y="-217" width="6.4" height="8" fill="${L.wallAt(a, 0.30)}" fill-opacity="0.55"/><rect x="-3.2" y="-193.8" width="6.4" height="3.6" fill="${L.wallAt(a, 0.9)}"/><path d="M-3.2 -217 V-193.6 M3.2 -217 V-193.6" stroke="#8A96A2" stroke-width="0.8" stroke-opacity="0.7"/></g>`;
  }
  if (!K.compact) {
  // tyre-cold lens where the real car keeps its oil lamp
  s += `<circle cy="-135" r="9.4" fill="#05070A"/><circle cy="-135" r="7.4" fill="${st.cold ? '#FF5A1E' : '#33231C'}"/>` + (st.cold ? `<circle cy="-135" r="15" fill="#FF6A2A" fill-opacity="0.35" filter="url(#b5)"/><circle cx="-1.5" cy="-137" r="3.2" fill="#FFE2C4"/>` : `<circle cx="-2.2" cy="-137.4" r="1.9" fill="#A98F80" fill-opacity="0.7"/>`);
  s += T('TYRE', 0, -107.5, 15.5, { c: '#C6D0DA', sw: 1.1 }) + T('TEMP', 0, -90.5, 15.5, { c: '#C6D0DA', sw: 1.1 });
  s += T('RPM', 0, 116, 26, { c: '#C6D0DA', sw: 2.0, ls: 3 }) + T('x1000', 0, 136, 16.5, { c: '#C6D0DA', sw: 1.1 });
  }
  // ---- needle: two soft shadows thrown by the main lamps, a milled blade with a ridge, a small red tip
  const nw = K.compact ? 1.7 : 1, na = A(Math.min(st.rpm / 1000, top + 0.12)), n = [Math.cos(rad(na)), Math.sin(rad(na))];
  const quad = (r0, r1, w0, w1) => { const b = P(r0, na), e = P(r1, na); return [[b[0] + n[0] * w0, b[1] + n[1] * w0], [e[0] + n[0] * w1, e[1] + n[1] * w1], [e[0] - n[0] * w1, e[1] - n[1] * w1], [b[0] - n[0] * w0, b[1] - n[1] * w0]]; };
  const poly = p => `M${p.map(q => q.map(f).join(' ')).join('L')}Z`;
  s += `<g clip-path="url(#faceC)">`;
  if (Q.includes('shadow')) for (const [li, l] of LAMPS.slice(0, 2).entries()) { const [lx, ly] = lampAt(l), H = 50, h = 8, pr = q => [lx + (q[0] - lx) * H / (H - h), ly + (q[1] - ly) * H / (H - h)], E = (m, p) => { const [x, y] = lampAt(m), d2 = (p[0] - x) ** 2 + (p[1] - y) ** 2; return m.w * H / (H * H + d2) ** 1.5; };
    let g = ''; for (let r = K.cap - 6; r < NEEDLE; r += 6) { const p = P(r + 3, na), q = pr(p), share = E(l, q) / LAMPS.reduce((z, m) => z + E(m, q), 0); g += `<path d="${poly(quad(r, Math.min(NEEDLE, r + 6.3), 3.4 * nw, 3.4 * nw).map(pr))}" fill="#000" fill-opacity="${f(1 - (1 - Math.min(0.98, Math.max(0.25, share))) ** (1 / 2.2))}"/>`; }
    s += `<g filter="url(#b2)">${g}</g>`; }
  else for (const l of LAMPS.slice(0, 2)) { const [lx, ly] = lampAt(l), H = 46, h = 8, pr = q => [lx + (q[0] - lx) * H / (H - h), ly + (q[1] - ly) * H / (H - h)]; s += `<path d="${poly(quad(K.cap - 6, NEEDLE - 4, 5, 2.6).map(pr))}" fill="#000" fill-opacity="${f(0.62 * l.w)}" filter="url(#b2)"/>`; }
  s += `</g>`;
  const half = (r0, r1, w0, w1, sg) => { const b = P(r0, na), e = P(r1, na); return [b, e, [e[0] + sg * n[0] * w1, e[1] + sg * n[1] * w1], [b[0] + sg * n[0] * w0, b[1] + sg * n[1] * w0]]; };
  const bright = Math.cos(rad(na + 90 - 20)) > 0 ? 1 : -1;
  s += `<path d="${poly(quad(K.cap - 8, NEEDLE, (NEEDLE === 197 ? 5.0 : 3.6) * nw, (NEEDLE === 197 ? 2.5 : 3.2) * nw))}" fill="#10161D"/>` + (NEEDLE === 197 ? `<path d="${poly(half(K.cap - 8, NEEDLE - 9, 4.4 * nw, 2.1 * nw, bright))}" fill="${mix('#FFFFFF', tone(mul(L.col[1], 2)), 0.10)}"/><path d="${poly(half(K.cap - 8, NEEDLE - 9, 4.4 * nw, 2.1 * nw, -bright))}" fill="${mix('#A9B6C3', tone(mul(L.col[0], 2)), 0.16)}"/><path d="${poly(quad(NEEDLE - 9, NEEDLE, 2.1 * nw, 1.7 * nw))}" fill="#EE281C"/>` : `<path d="${poly(quad(K.cap - 8, NEEDLE - 8, 3.0 * nw, 2.7 * nw))}" fill="${mix('#E9EDF0', tone(mul(L.col[1], 2)), 0.12)}"/><path d="${poly(quad(K.cap - 8, NEEDLE - 8, 0.55 * nw, 0.5 * nw))}" fill="#7C858E"/><path d="${poly(quad(NEEDLE - 8, NEEDLE, 2.7 * nw, 2.6 * nw))}" fill="#EE281C"/>`);
  // ---- gear cap: turned steel, a thick lit chamfer, the gear standing on it
  s += `<circle cx="3" cy="7" r="${K.cap + 3}" fill="#000" fill-opacity="0.8" filter="url(#b5)"/>`;
  s += conic(K.cap - 7, K.cap, 200, a => tone(add(mul(L.col[1], 1.15 * bell(a, 62, 42) * L.glow), mul(L.col[0], 0.75 * bell(a, 326, 32) * L.glow), mul(L.col[3], 0.30 * bell(a, 190, 50) * L.glow), [0.016, 0.019, 0.023])));
  s += `<circle r="${K.cap - 6.6}" fill="url(#capg)"/><g clip-path="url(#capC)">`;
  s += conic(0.5, K.cap - 6.6, 180, a => '#FFFFFF').replace(/fill="#FFFFFF"/g, () => 'fill="#C9DDF2"').split('<path ').map((q, i) => { if (!i) return q; const a = (i - 0.5) * 2, v = 0.20 * bell(a, 62, 17) + 0.16 * bell(a, 242, 17) + 0.13 * bell(a, 326, 13) + 0.11 * bell(a, 146, 13); return `<path fill-opacity="${f(v)}" ` + q; }).join('');
  for (let r = 3, k = 0; r < K.cap - 7; r += 1.2, k++) { const v = rnd(k + 500); s += `<circle r="${f(r)}" fill="none" stroke="${v > 0.5 ? '#FFFFFF' : '#000000'}" stroke-width="0.7" stroke-opacity="${f(v > 0.5 ? 0.03 + 0.07 * (v - 0.5) : 0.22 * (0.5 - v) + 0.06)}"/>`; }
  s += `</g><circle r="${K.cap - 7}" fill="none" stroke="#000" stroke-width="1.6" stroke-opacity="0.8"/>`;
  // the fill ring closes on the gear through the build-up (kept from v4.1)
  if (L.t > 0) s += `<path d="${arc(K.cap + 1.8, 0, Math.max(2, 359.5 * L.t))}" fill="none" stroke="#000" stroke-width="3.4"/>`;
  if (L.t > 0) { const c = L.ring, w = L.t >= 1 ? 6 : 4.5; s += L.t >= 1 ? `<circle r="${K.cap + 5}" fill="none" stroke="${c}" stroke-width="${K.compact ? 9 : 13}" stroke-opacity="${K.compact ? 0.22 : 0.35}" filter="url(#b5)"/><circle r="${K.cap + 5}" fill="none" stroke="${c}" stroke-width="${w}"/>` : `<path d="${arc(K.cap + 5, 0, Math.max(2, 359.5 * L.t))}" fill="none" stroke="${c}" stroke-width="${w}" stroke-linecap="round"/>`; }
  const two = st.gear.length > 1, gk = two ? (K.compact ? 0.87 : 0.95) : 1, gx = two ? (K.compact ? 6 : 4) : 0;   // 10 stays inside the cap: a little smaller, and right of the middle because its 0 is round
  s += T(st.gear, gx, K.gy * gk, K.gear * gk, { font: 'Saira Condensed', w: 800, c: '#000', op: 0.6 }).replace('<text', '<text filter="url(#b2)" transform="translate(2,4)"') + T(st.gear, gx, K.gy * gk, K.gear * gk, { font: 'Saira Condensed', w: 800, c: L.sh ? mix('#FFFFFF', SHIFT, 0.18) : '#FFFFFF' });
  // ---- the shift lamp: the flat at 12 o'clock on the real lip becomes a lamp window; the only part that strobes
  const lit = L.lim && L.on, rest = L.lim ? '#7C7974' : '#15181C';
  const hw = K.compact ? 4.9 : 4.0;
  s += `<path d="${seg(239.5, 253.5, -hw - 0.9, hw + 0.9)}" fill="#020303"/><path d="${seg(239.5, 253.5, -hw - 0.9, hw + 0.9)}" fill="none" stroke="#6B7580" stroke-width="1"/>`;
  s += `<path d="${seg(242, 251, -hw, hw)}" fill="${lit ? '#FFF6E8' : rest}"/>`;
  if (lit) s += `<path d="${seg(243.5, 249.5, -hw + 1, hw - 1)}" fill="#FFFFFF" filter="url(#b1)"/>`;
  else if (!L.lim) s += `<path d="${arc(250, -3.4, 1.2)}" fill="none" stroke="#9AA5B0" stroke-width="1" stroke-opacity="0.6"/>`;
  return s;
}
const porsche = 'data:image/svg+xml;base64,' + Buffer.from(fs.readFileSync(ASSETS + '/logos/svg/porsche.svg', 'utf8').replace(/fill="#000000"/g, 'fill="#727B85"')).toString('base64');
const LOGO = { x: 442, y: -20, w: 164, h: 40 };      // right screen, top strip: 966 x 70 px mark -> 164 x 12
const logoMark = (guide) => `<image href="${porsche}" x="${LOGO.x}" y="${LOGO.y}" width="${LOGO.w}" height="${LOGO.h}" preserveAspectRatio="xMaxYMid meet"/>` + (guide ? `<rect x="${LOGO.x}" y="${LOGO.y}" width="${LOGO.w}" height="${LOGO.h}" fill="none" stroke="#2C9EC0" stroke-width="1.5" stroke-dasharray="5 4"/>` : '');

function full(st, guide) {
  const L = light(st);
  let s = defs(L) + `<rect width="3840" height="2160" fill="#000"/><g transform="translate(${CX},${CY})">`;
  s += `<linearGradient id="shr" x1="0" y1="196" x2="0" y2="266" gradientUnits="userSpaceOnUse"><stop offset="0" stop-color="#1A1D21"/><stop offset="0.55" stop-color="#101215"/><stop offset="1" stop-color="#060708"/></linearGradient><path d="M-176 196 L176 196 L234 265.5 L-234 265.5 Z" fill="url(#shr)"/>`;
  s += wing(-1, st) + wing(1, st) + leftScreen(st) + rightScreen(st, logoMark(guide)) + pod(st, L, st.top) + '</g>';
  if (guide) s += `<rect x="1200" y="1515" width="1440" height="560" fill="none" stroke="#2C9EC0" stroke-width="2" stroke-dasharray="12 8"/>`;
  return s;
}
function compact(st, guide) {
  K = { cap: 106, gear: 245, gy: 85.7, compact: true };   // gear cap height 168.6, the frozen box's floor is 168
  const L = light(st), J6 = { font: 'Jost', w: 600 };
  let s = defs(L) + '<g transform="translate(1920,1080)">';
  s += '<rect x="-600" y="-270" width="1200" height="540" rx="80" fill="#000"/>';
  s += pod(st, L, st.top).replace(/^.*?filter="url\(#b9\)"\/>/, '');           // no shadow outside the box
  const sp = String(Math.round(st.mph)), hp = String(st.hp);
  s += Fig(sp, -432, 40, 137) + T('MPH', -432, 112, 60, { ...J6, w: 700, c: CAPT, ls: 4 });
  s += Fig(hp, 432, 40, Math.max(st.hp, st.peak) > 999 ? 100 : 110) + T('HP', 432, 112, 60, { ...J6, w: 700, c: CAPT, ls: 4 });
  s += `<image href="${porsche}" x="292" y="-190" width="280" height="60" preserveAspectRatio="xMidYMid meet"/>`;
  if (guide) s += '<rect x="-600" y="-270" width="1200" height="540" rx="80" fill="none" stroke="#2C9EC0" stroke-width="2"/><rect x="292" y="-190" width="280" height="60" fill="none" stroke="#2C9EC0" stroke-width="1.5" stroke-dasharray="5 4"/>';
  K = { cap: CAP, gear: 160, gy: 56, compact: false };
  return s + '</g>';
}
function materials(st) {
  const L = light(st), F = { font: 'Jost', a: 'start' };
  const M = [
    ['Suede', 'Black on the hood underside, the car\'s blue on the lower dash with two rows of stitches', 'Base 0.012 black, 0.010 / 0.028 / 0.075 blue, roughness 0.95. Nap 2 to 4 px, brushed both ways', 'ComfyUI: one seamless 4096 px master for both, then Blender', c => `<rect width="400" height="250" fill="#14181F"/><rect y="132" width="400" height="118" fill="#122A54"/><rect width="400" height="250" fill="#fff" filter="url(#nap)" opacity="0.08"/><rect width="400" height="250" fill="#fff" filter="url(#suede)" opacity="0.30"/><rect width="400" height="250" fill="url(#mk)"/><path d="M0 132 H400" stroke="#000" stroke-width="4"/><path d="M0 154 H400 M6 172 H400" stroke="#6F93C6" stroke-width="2.4" stroke-dasharray="11 7"/>`],
    ['Leather, navy nappa', 'Both brows; it gathers on the inside of the bend', 'Base 0.020 / 0.027 / 0.045, roughness 0.50. Grain 1 to 2 px, almost smooth', 'Hero library leather, then Blender', c => `<rect width="400" height="250" fill="#2A3C4F"/><rect width="400" height="250" fill="#fff" filter="url(#grainD)" opacity="0.18"/><rect width="400" height="250" fill="#fff" filter="url(#grainL)" opacity="0.07"/><rect width="400" height="250" fill="url(#mk)"/>`],
    ['Aluminium, bead blasted', 'The nacelles behind the switch plates', 'Real metal 0.91, roughness 0.45, exposure -3, knee 0.12 to 0.35', 'Blender', c => `<rect width="400" height="250" fill="url(#alu)"/><rect width="400" height="250" fill="#fff" filter="url(#blast)" opacity="0.14"/><rect width="400" height="250" fill="url(#mk)"/>`],
    ['Black titanium, machined', 'Pod lip and its fine teeth, polished edge; the plates and knobs in black anodised', 'Base 0.085, roughness 0.36, edge 0.24 at roughness 0.15', 'Blender', c => `<rect width="400" height="250" fill="#1B2026"/>${Array.from({ length: 62 }, (_, i) => `<rect y="${i * 4}" width="400" height="1" fill="#fff" fill-opacity="${f(0.015 + 0.04 * ((i * 7919) % 11) / 11)}"/>`).join('')}<rect width="400" height="250" fill="url(#mk)"/><rect width="400" height="7" fill="#7C8792"/>`],
    ['Turned metal, blue-black', 'Dial face: circular grain, six hidden lamps', 'Base 0.10 / 0.12 / 0.16, roughness 0.24, 64 grooves, lamps tinted live', 'Blender: white lamp plates, colour added at run time', c => `<g transform="translate(-60,110) scale(1.55)">${pod(st, L, 9)}</g>`],
    ['White lacquer and red tip', 'Needle; printed numerals and rail in the same white', 'Needle live. Printing at one constant 0.62, never rising with the revs', 'Blender needle, kit text', c => `<rect width="400" height="250" fill="#0B0E12"/><path d="M40 131 L350 126 L350 130 L40 141 Z" fill="#A9B6C3"/><path d="M40 121 L350 124 L350 127 L40 131 Z" fill="#F4F7FA"/><path d="M350 124 L378 125 L378 129 L350 130 Z" fill="#FF3A2E"/>`],
  ];
  let s = defs(L) + '<defs><linearGradient id="mk" x1="0" y1="0" x2="0.35" y2="1"><stop offset="0" stop-color="#C9D8EE" stop-opacity="0.20"/><stop offset="0.45" stop-color="#C9D8EE" stop-opacity="0.03"/><stop offset="1" stop-color="#000" stop-opacity="0.55"/></linearGradient><clipPath id="mclip"><rect width="400" height="250" rx="10"/></clipPath></defs>';
  s += '<rect width="3840" height="2160" fill="#000"/>' + full(states.find(q => q.id === '02_mid_cruise'), false);
  s += T('T50Floodlit board v5: materials', 160, 190, 74, { ...F, w: 600, c: '#F1F4F7' }) + T('Swatches are drawn; the real ones come from ComfyUI and Blender and go to Asset check before any code.', 160, 250, 36, { ...F, w: 400, c: '#9AA5AF' });
  M.forEach((m, i) => { const x = 160 + (i % 2) * 1780, y = 340 + Math.floor(i / 2) * 330;
    s += `<g transform="translate(${x},${y})"><g clip-path="url(#mclip)">${m[4]()}</g><rect width="400" height="250" rx="10" fill="none" stroke="#2A323A" stroke-width="2"/>` + T(String(i + 1), 34, 52, 40, { font: 'Jost', w: 700, c: '#F1F4F7', a: 'middle' }) + T(m[0], 440, 52, 46, { ...F, w: 600, c: '#F1F4F7' }) + T(m[1], 440, 106, 32, { ...F, w: 500, c: '#C2CBD3' }) + T(m[2], 440, 160, 29, { ...F, w: 400, c: '#9AA5AF' }) + T(m[3], 440, 210, 29, { ...F, w: 500, c: '#7FB2E6' }) + '</g>'; });
  // numbered leaders from each part to its swatch number
  const tag = (n, x, y, tx, ty) => `<path d="M${x} ${y} L${tx} ${ty}" stroke="#7FB2E6" stroke-width="2.4" fill="none"/><circle cx="${x}" cy="${y}" r="6" fill="#7FB2E6"/><circle cx="${tx}" cy="${ty}" r="30" fill="#0B1220" stroke="#7FB2E6" stroke-width="2.4"/>` + T(String(n), tx, ty + 13, 36, { font: 'Jost', w: 700, c: '#F1F4F7', a: 'middle' });
  s += tag(1, 1440, 1606, 1010, 1480) + tag(1, 1330, 2076, 1010, 2070) + tag(2, 1230, 1640, 1010, 1640) + tag(3, 1247, 1756, 1010, 1800) + tag(4, 2068, 1572, 2830, 1480) + tag(5, 1996, 1640, 2040, 1430) + tag(6, 1800, 1732, 1700, 1430);
  return s;
}
const base = { shift: 8439, lim: 8700, top: 9, brake: false, slip: false, hand: false, cold: false, fuel: 0.78, heat: 0.55, glat: 0, glong: 0, g: '0.0', brk: 0, thr: 0, hpMax: 503 };
const states = [
  { ...base, id: '01_idle', rpm: 900, mph: 0, gear: 'N', t: [84, 84, 86, 86], hp: 0, peak: 0, cold: true, heat: 0.12 },
  { ...base, id: '02_mid_cruise', rpm: 5200, mph: 118, gear: '4', t: [172, 174, 181, 183], hp: 104, peak: 246, glat: 0.2, glong: 0.05, g: '0.2', thr: 0.35 },
  { ...base, id: '03_build_up', rpm: 8150, mph: 143, gear: '4', t: [184, 186, 197, 199], hp: 462, peak: 462, glong: 0.42, g: '0.4', thr: 1, heat: 0.66 },
  { ...base, id: '04_shift', rpm: 8500, mph: 149, gear: '4', t: [186, 188, 199, 201], hp: 488, peak: 488, glong: 0.40, g: '0.4', thr: 1, heat: 0.66 },
  { ...base, id: '05_limiter', rpm: 8680, mph: 152, gear: '5', t: [187, 189, 201, 203], hp: 490, peak: 496, limiter: true, on: true, glong: 0.36, g: '0.4', thr: 1, heat: 0.7 },
  { ...base, id: '05b_limiter_off', rpm: 8680, mph: 152, gear: '5', t: [187, 189, 201, 203], hp: 490, peak: 496, limiter: true, on: false, glong: 0.36, g: '0.4', thr: 1, heat: 0.7 },
  { ...base, id: '06_drift_braking', rpm: 7100, mph: 74, gear: '3', t: [206, 199, 238, 244], hp: 61, peak: 412, brake: true, slip: true, glat: 1.1, glong: -0.6, g: '1.3', brk: 0.8, heat: 1 },
  { ...base, id: '99_widest', rpm: 6400, mph: 444, gear: '10', t: [244, 244, 244, 244], hp: 1444, peak: 1444, hpMax: 1500, glat: -0.9, glong: 0.9, g: '1.4', thr: 0.6, brk: 0.4, heat: 0.8 },   // a check, not a board: the widest digits everywhere
  { ...base, id: '07_t50_scale', rpm: 9400, mph: 131, gear: '3', t: [178, 180, 190, 192], hp: 521, peak: 540, hpMax: 654, top: 13, shift: 11800, lim: 12100, glong: 0.5, g: '0.5', thr: 1, heat: 0.6 },
];
const css = `<style>@font-face{font-family:'Michroma';src:url(data:font/ttf;base64,${file64(ASSETS + '/fonts/michroma/Michroma-Regular.ttf')})}@font-face{font-family:'Jost';src:url(data:font/ttf;base64,${file64(ASSETS + '/fonts/jost/Jost[wght].ttf')})}@font-face{font-family:'Saira Condensed';font-weight:800;src:url(data:font/ttf;base64,${file64(ASSETS + '/fonts/saira-condensed/SairaCondensed-ExtraBold.ttf')})}</style>`;
const svg = body => `<svg xmlns="http://www.w3.org/2000/svg" xmlns:xlink="http://www.w3.org/1999/xlink" width="3840" height="2160" viewBox="0 0 3840 2160">${css}${body}</svg>`;
fs.mkdirSync(OUT, { recursive: true });
fs.writeFileSync(`${OUT}/materials.svg`, svg(materials({ ...base, id: 'm', rpm: 3000, mph: 0, gear: 'N', t: [0, 0, 0, 0], hp: 0, peak: 0 })));
const only = process.argv[4] ? process.argv[4].split(',') : null;
for (const st of states) { if (only && !only.includes(st.id)) continue; fs.writeFileSync(`${OUT}/${st.id}.svg`, svg(full(st, false))); fs.writeFileSync(`${OUT}/${st.id}_guide.svg`, svg(full(st, true))); fs.writeFileSync(`${OUT}/c_${st.id}.svg`, svg(compact(st, false))); }
{ const zf = `${OUT}/check/zones.json`; if (fs.existsSync(`${OUT}/check`)) fs.writeFileSync(zf, JSON.stringify({ ...(fs.existsSync(zf) ? JSON.parse(fs.readFileSync(zf, 'utf8')) : {}), ...ZONES })); }
console.log('ok');
