// RevueltoCorsa board v3 generator (dash build chat scratch tool, not repo code; Rust-only rule covers the repo).
// v3 after orch-reviewers' v2 re-check and REV-LIMITER-SPEC:
//  - gear: ref_01's dark core with one red keyline (a light guide with a hot core), no pale slab, no halo;
//    at the shift the core floods hot red (the steady cue at the gear, RL20, S5: lifted toward ink).
//  - ground: a perforated hexagon plate in perspective (a shallow bowl), each cell a hole with a lit far wall
//    and a shadowed near wall, lit from above, dark at the centre (ref_01, ref_05), over near-black twill.
//  - rev limiter built into the frame (RL1): the Corsa frame's chamfers and the keyline over the arc are the
//    Y's two arms; they light outside-in at 0.75 / 0.85 / 0.93 x shift_rpm (white, white, red from stage 3),
//    meet at the crown above the gear at shift_rpm (steady), and only the crown strobes on the limiter
//    (10 Hz, white-hot / dark, <= 42 px tall, RL13). The Strada look does the same with its ")(" brackets
//    and the dial's top crown.
//  - Strada look drawn (ref_02): round dial, ")(" frame brackets, side ring gauges.
import fs from 'node:fs';
const FONTS = process.argv[2], OUT = process.argv[3];
const f = n => n.toFixed(1);
const clamp = (v, a = 0, b = 1) => Math.max(a, Math.min(b, v));
const T = (txt, fam, w, size, col, x, y, anchor = 'middle', extra = '') => `<text x="${f(x)}" y="${f(y)}" font-family="${fam}" font-weight="${w}" font-size="${size}" fill="${col}" text-anchor="${anchor}" dominant-baseline="central" stroke="#000" stroke-width="${f(Math.max(4, size * 0.12))}" paint-order="stroke" stroke-linejoin="round" ${extra}>${txt}</text>`;
const TAB = 'font-variant-numeric="tabular-nums"', WIDE = 'font-stretch="125%"';
// palette (roles): red only for limits; white build-up; cyan for the e-power share
const RED = '#E2232A', RED_LIT = '#FF3B36', RED_CORE = '#FFC9C0', RED_DIM = '#5A1418', INK = '#F2F2F2', WMID = '#C9CACF',
  RD = '#D2D4D8', STAT = '#797B80', LABEL = '#797B80', NUMDIM = '#797B80', PRINT_RED = '#F21C24', TRACK = '#2C2D33', KEYDIM = '#34353C',
  CYAN = '#38D6EE', CYAN_DIM = '#0F2A30', HOT = '#FFF1EC';
// the car: the Revuelto's cut 9,500; shift 0.97 x 9,500 = 9,215; stages 0.75 / 0.85 / 0.93 of shift_rpm
const CUT = 9500, SHIFT = Math.round(0.97 * CUT), ST = [0.75, 0.85, 0.93].map(k => k * SHIFT), LIM_IN = 0.985 * CUT;
const stageOf = s => s.rpm >= LIM_IN ? 5 : s.rpm >= SHIFT ? 4 : s.rpm >= ST[2] ? 3 : s.rpm >= ST[1] ? 2 : s.rpm >= ST[0] ? 1 : 0;

// ---------- geometry: the Corsa arc (chord 1051 = 0.73 x 1440, sagitta 96 = 0.091 x chord, apex (1920, 1550))
const AR = 1486, ACX = 1920, ACY = 1550 + AR;
const U = [-1.0, -0.926, -0.828, -0.719, -0.592, -0.426, -0.228, 0, 0.281, 0.616, 1.0]; // real Corsa numeral spacing (ref_01)
const uOf = rpm => { const k = clamp(rpm / 1000, 0, 10), i = Math.min(9, Math.floor(k)), t = k - i; return U[i] + (U[i + 1] - U[i]) * t; };
const onArc = (u, dr = 0) => { const x = ACX + 525.5 * u, ang = Math.asin((x - ACX) / AR); return [ACX + (AR + dr) * Math.sin(ang), ACY - (AR + dr) * Math.cos(ang), ang]; };
const arcPath = (u0, u1, dr = 0, n = 60, move = true) => { let d = ''; for (let i = 0; i <= n; i++) { const [x, y] = onArc(u0 + (u1 - u0) * i / n, dr); d += (i || !move ? 'L' : 'M') + f(x) + ' ' + f(y); } return d; };
const GDR = 28; // D8: the guides 28 px outside the arc (40 put the crown above the envelope)
const [tlx, tly] = onArc(-0.9, GDR), [trx, try_] = onArc(0.9, GDR);
const FRAME = `M1212 2072V1700L${f(tlx)} ${f(tly)}${arcPath(-0.9, 0.9, GDR, 60, false)}L2628 1700V2072Z`;
// ---------- geometry: the Strada dial
const DC = [1920, 1800], DR = 262, BR = 279;                                          // dial and bracket hug radius
const DA = [-180, -157, -133, -108, -83, -57, -29, 0, 31, 62, 92];                     // degrees from 12 o'clock (ref_02)
const aOf = rpm => { const k = clamp(rpm / 1000, 0, 10), i = Math.min(9, Math.floor(k)), t = k - i; return (DA[i] + (DA[i + 1] - DA[i]) * t) * Math.PI / 180; };
const pol = (a, r, c = DC) => [c[0] + r * Math.sin(a), c[1] - r * Math.cos(a)];
const ringPath = (a0, a1, r, c = DC, n = 48, move = true) => { let d = ''; for (let i = 0; i <= n; i++) { const [x, y] = pol(a0 + (a1 - a0) * i / n, r, c); d += (i || !move ? 'L' : 'M') + f(x) + ' ' + f(y); } return d; };
const DEG = Math.PI / 180;

function defs() {
  return `<defs>
<filter id="glow" x="-50%" y="-50%" width="200%" height="200%"><feGaussianBlur stdDeviation="7"/></filter>
<filter id="glowS" x="-50%" y="-50%" width="200%" height="200%"><feGaussianBlur stdDeviation="3.5"/></filter><filter id="glowK" x="-50%" y="-50%" width="200%" height="200%"><feGaussianBlur stdDeviation="2"/></filter>
<filter id="soft" x="-20%" y="-20%" width="140%" height="140%"><feGaussianBlur stdDeviation="1.2"/></filter>
<clipPath id="frame"><path d="${FRAME}"/></clipPath>
<linearGradient id="core" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#1A0C0E"/><stop offset="1" stop-color="#070405"/></linearGradient>
<linearGradient id="hot" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#FF9A8E"/><stop offset="0.55" stop-color="#FF6A5E"/><stop offset="1" stop-color="#F2443A"/></linearGradient>
<linearGradient id="hotDim" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#B8463E"/><stop offset="1" stop-color="#8E2A24"/></linearGradient>
<radialGradient id="disc" cx="0.5" cy="0.45" r="0.55"><stop offset="0" stop-color="#050506"/><stop offset="0.8" stop-color="#08080A"/><stop offset="1" stop-color="#101014"/></radialGradient>
<radialGradient id="rotor" cx="0.5" cy="0.15" r="0.9"><stop offset="0" stop-color="#2A2B31"/><stop offset="1" stop-color="#0A0A0C"/></radialGradient>
<linearGradient id="tile" x1="0.3" y1="0" x2="0.5" y2="1"><stop offset="0" stop-color="#62636B"/><stop offset="0.45" stop-color="#404148"/><stop offset="1" stop-color="#1E1F24"/></linearGradient>
<pattern id="twill" width="12" height="12" patternUnits="userSpaceOnUse" patternTransform="rotate(45)"><rect width="12" height="12" fill="#050506"/><rect width="6" height="6" fill="#0C0C0E"/><rect x="6" y="6" width="6" height="6" fill="#0C0C0E"/></pattern>
</defs>`;
}

// ---------- the perforated hexagon plate: a shallow bowl in perspective, lit from above
function hexPlate(look) {
  const C = [1920, look === 'strada' ? 1800 : 1830], r0 = 15, w = 1.5 * r0, h = Math.sqrt(3) * r0;
  const L = [0, -0.62, 0.78];                                   // light from above, toward the viewer
  let lips = '', holes = '', walls = '', shades = '';
  for (let col = -44, qx = -44 * w; qx <= 44 * w; col++, qx += w) {
    for (let qy = -16 * h + (Math.abs(col) % 2 ? h / 2 : 0); qy <= 16 * h; qy += h) {
      const nx = qx / 640, ny = qy / 250, rho = Math.min(1.5, Math.hypot(nx, ny));
      const m = 0.70 + 0.42 * rho * rho;                         // cells grow toward the rim of the bowl
      const px = C[0] + qx * m, py = C[1] + qy * m * 0.96;
      if (px < 1196 || px > 2644 || py < 1500 || py > 2090) continue;
      const d = Math.hypot((px - 1920) / 650, (py - 1820) / 300);
      const vig = clamp((d - 0.40) / 0.62);
      if (vig < 0.05) continue;
      // bowl normal leans toward the centre; facing = dot(normal, light)
      const k = 0.9, n = [-(px - 1920) / 720 * k, -(py - 1820) / 320 * k, 1], nl = Math.hypot(...n);
      const facing = clamp((n[0] * L[0] + n[1] * L[1] + n[2] * L[2]) / nl, 0, 1);
      const b = vig * (0.35 + 0.65 * facing * facing);
      // perspective: cells foreshorten along the radius of the bowl, more toward the rim
      const th = Math.atan2(py - 1820, (px - 1920) * 0.46), sr = 1 - 0.16 * clamp(rho, 0, 1), st = 1;
      const c = Math.cos(th), s = Math.sin(th);
      const M = [c * c * sr + s * s * st, c * s * (sr - st), c * s * (sr - st), s * s * sr + c * c * st];
      const R1 = r0 * m * 0.99, R2 = r0 * m * 0.80;
      const vx = (a, r) => { const ux = r * Math.cos(a), uy = r * Math.sin(a); return [px + M[0] * ux + M[1] * uy, py + (M[2] * ux + M[3] * uy) * 0.96]; };
      const poly = r => { let p = ''; for (let i = 0; i < 6; i++) { const [x, y] = vx(Math.PI / 3 * i, r); p += (i ? 'L' : 'M') + f(x) + ' ' + f(y); } return p + 'Z'; };
      // raised tiles on a black web (ref_01, ref_05): graded face lit from above, bright upper rim, dark lower lip
      const RT = r0 * m * 0.90;
      lips += `<path d="${poly(RT)}" fill="url(#tile)" opacity="${b.toFixed(3)}"/>`;
      let low = '', up = '';
      for (let i = 0; i <= 3; i++) { const [x, y] = vx(Math.PI / 3 * i, RT * 0.97); low += (i ? 'L' : 'M') + f(x) + ' ' + f(y); }
      for (let i = 3; i <= 6; i++) { const [x, y] = vx(Math.PI / 3 * i, RT * 0.96); up += (i > 3 ? 'L' : 'M') + f(x) + ' ' + f(y); }
      walls += `<path d="${up}" stroke="#A4A5AD" stroke-opacity="${(0.6 * b * b).toFixed(3)}" stroke-width="${f(1.6 * m)}" fill="none" stroke-linejoin="round"/>`;
      shades += `<path d="${low}" stroke="#000" stroke-opacity="0.75" stroke-width="${f(1.8 * m)}" fill="none" stroke-linejoin="round"/>`;
    }
  }
  return `<g clip-path="url(#frame)"><rect x="1190" y="1490" width="1460" height="600" fill="url(#twill)"/>${lips}${shades}<g filter="url(#soft)">${walls}</g></g>`;
}

// ---------- light guides: an emission core with fall-off spilling onto the plate (RL3)
function guide(d, mode, w = 6) {
  // mode: 'dim' | 'dimred' | 'white' | 'red' | 'hot' (the strobe's on-phase)
  if (mode === 'dim') return `<path d="${d}" stroke="${KEYDIM}" stroke-width="${w - 2}" fill="none" stroke-linecap="round" stroke-linejoin="round"/>`;
  if (mode === 'dimred') return `<path d="${d}" stroke="${RED_DIM}" stroke-width="${w - 2}" fill="none" stroke-linecap="round" stroke-linejoin="round"/>`;
  // RL11 / S5: the build-up white peaks at about 0.75 of the shift's bright level; the shift ('shift') is the brightest the rev element shows
  const body = mode === 'white' ? '#8A8C93' : mode === 'hot' ? '#FFE0D8' : RED_LIT;
  const core = mode === 'white' ? '#B2B4BA' : mode === 'hot' ? '#FFFFFF' : mode === 'shift' ? '#FFE8E2' : RED_CORE;
  const halo = mode === 'white' ? '#8A8C93' : mode === 'hot' ? '#FFE4DE' : RED;
  const ho = mode === 'white' ? 0.30 : mode === 'shift' ? 0.55 : 0.42, cw = mode === 'shift' ? Math.max(2, w * 0.5) : Math.max(1.5, w / 3);
  return `<path d="${d}" stroke="${halo}" stroke-width="${w + 12}" opacity="${ho}" fill="none" stroke-linecap="round" filter="url(#glowS)"/>` +
    `<path d="${d}" stroke="${body}" stroke-width="${w}" fill="none" stroke-linecap="round" stroke-linejoin="round"/>` +
    `<path d="${d}" stroke="${core}" stroke-width="${cw}" fill="none" stroke-linecap="round" stroke-linejoin="round"/>`;
}

const KEY_PX = 22, KEY_GATE = 12;
function keystone(d) {
  return `<path d="${d}" stroke="#FFF1EC" stroke-width="15" opacity="0.40" fill="none" stroke-linecap="round" filter="url(#glowK)"/>` +
    `<path d="${d}" stroke="#FFFFFF" stroke-width="9" fill="none" stroke-linecap="round"/>`;
}

// ---------- Corsa: frame, Y arms (rev stages), arc
function corsaY(s) {
  const st = stageOf(s); let g = '';
  const lit = st >= 4 ? 'shift' : st >= 3 ? 'red' : 'white';
  for (const side of [-1, 1]) {
    const A = [side < 0 ? 1212 : 2628, 1700], B = side < 0 ? [tlx, tly] : [trx, try_];
    const chamfer = `M${A[0]} ${A[1]}L${f(B[0])} ${f(B[1])}`;
    const reach = st >= 4 ? 0.30 : st >= 3 ? 0.30 : st >= 2 ? 0.55 : 0.9;          // |u| the arm has burned to
    g += guide(chamfer, st >= 1 ? lit : 'dimred', 7);
    g += guide(arcPath(side * 0.9, side * 0.30, GDR, 40), 'dim', 6);
    if (st >= 2) g += guide(arcPath(side * 0.9, side * reach, GDR, 40), lit, 6);
  }
  // the crown over the gear (u -0.30..0.30): closes at the shift (steady), strobes on the limiter
  const crown = arcPath(-0.30, 0.30, GDR, 30);
  if (st === 4) g += guide(crown, 'shift', 7);
  else if (st === 5) {
    // the limiter: the crown holds the shift light with a steady dark gate at its centre; only the keystone in the gate strobes
    const gp = (KEY_PX / 2 + KEY_GATE) / 525.5, k = KEY_PX / 2 / 525.5;
    g += guide(arcPath(-gp, gp, GDR, 6), 'dim', 7) + guide(arcPath(-0.30, -gp, GDR, 24), 'shift', 7) + guide(arcPath(gp, 0.30, GDR, 24), 'shift', 7);
    if (s.strobe !== 'off') g += keystone(arcPath(-k, k, GDR, 4));
  } else g += guide(crown, 'dim', 7);
  return g;
}
function corsaArc(s) {
  const st = stageOf(s); let g = '';
  // track and fill: white to the shift point, red beyond it
  g += `<path d="${arcPath(-1, 1)}" stroke="${TRACK}" stroke-width="10" fill="none"/>`;
  if (s.rpm > 50) g += `<path d="${arcPath(-1, uOf(Math.min(s.rpm, SHIFT)))}" stroke="${INK}" stroke-width="8" fill="none"/>`;
  if (s.rpm > SHIFT) g += `<path d="${arcPath(uOf(SHIFT), uOf(s.rpm))}" stroke="${RED_LIT}" stroke-width="10" fill="none"/>`;
  // red sector from shift_rpm to limiter_rpm (RL15): printed dim at rest, lit from stage 3
  let hatch = ''; for (let r = SHIFT; r <= CUT; r += 32) { const [x0, y0] = onArc(uOf(r), -10), [x1, y1] = onArc(uOf(r), -44); hatch += `M${f(x0)} ${f(y0)}L${f(x1)} ${f(y1)}`; }
  g += `<path d="${hatch}" stroke="${st >= 3 ? RED_LIT : '#6E1A1E'}" stroke-width="2.5"/>`;
  const [lx0, ly0] = onArc(uOf(CUT), 6), [lx1, ly1] = onArc(uOf(CUT), -48);
  g += `<path d="M${f(lx0)} ${f(ly0)}L${f(lx1)} ${f(ly1)}" stroke="${st >= 3 ? RED_LIT : '#7A1C20'}" stroke-width="5"/>`;
  let tmin = '', tmaj = ''; for (let r = 0; r <= 10000; r += 250) { const maj = r % 1000 === 0; const [x0, y0] = onArc(uOf(r), -6), [x1, y1] = onArc(uOf(r), maj ? -26 : -14); const s2 = `M${f(x0)} ${f(y0)}L${f(x1)} ${f(y1)}`; if (maj) tmaj += s2; else tmin += s2; }
  g += `<path d="${tmin}" stroke="#3C3E44" stroke-width="2"/><path d="${tmaj}" stroke="#6A6C72" stroke-width="3.5"/>`;
  for (let k = 0; k <= 10; k++) {
    const big = k >= 4, [x, y] = onArc(uOf(k * 1000), big ? -74 : -58), near = Math.abs(k * 1000 - s.rpm) <= 500 && s.rpm > 600;
    const col = k === 10 ? (st >= 3 ? '#FF4A50' : PRINT_RED) : near ? INK : big ? STAT : NUMDIM;
    g += T(k, 'SA', 700, big ? 60 : 50, col, x, y, 'middle', `font-style="italic" ${WIDE}`);
  }
  // e-power share: a cyan light guide inside the numerals (live; dark track at zero power)
  g += `<path d="${arcPath(-0.96, 0.96, -112)}" stroke="${CYAN_DIM}" stroke-width="5" fill="none"/>`;
  if (s.pw > 0.01) g += `<path d="${arcPath(-0.96, -0.96 + 1.92 * s.pw, -112)}" stroke="${CYAN}" stroke-width="12" opacity="0.35" fill="none" filter="url(#glowS)"/><path d="${arcPath(-0.96, -0.96 + 1.92 * s.pw, -112)}" stroke="${CYAN}" stroke-width="5" fill="none"/>`;
  // printed scale legends, diagonal like the real ones
  const rx = 1392, ry = 1786;
  g += `<g transform="rotate(-24 ${rx} ${ry})">${T('RPM x1000', 'TW', 900, 30, LABEL, rx, ry)}${T('% POWER x10', 'TW', 900, 28, '#1E8796', rx - 6, ry + 26)}</g>`;
  // the lit marker at the exact rpm
  if (s.rpm > 50) { const [mx0, my0] = onArc(uOf(s.rpm), 10), [mx1, my1] = onArc(uOf(s.rpm), -34); g += `<path d="M${f(mx0)} ${f(my0)}L${f(mx1)} ${f(my1)}" stroke="${st >= 3 ? RED : '#C8CCD6'}" stroke-width="12" opacity="0.5" filter="url(#glowS)"/><path d="M${f(mx0)} ${f(my0)}L${f(mx1)} ${f(my1)}" stroke="#FFFFFF" stroke-width="4"/>`; }
  return g;
}
// ---------- the gear: dark core + one red keyline light guide; floods hot at the shift
function gear(s, cx, cy, size, look) {
  const st = stageOf(s), flood = st >= 4;
  const keyBody = look === 'strada' && !flood ? '#E8EAEE' : s.gear === 'N' && !flood ? '#B8BCC4' : RED_LIT;
  const keyCore = look === 'strada' && !flood ? '#FFFFFF' : s.gear === 'N' && !flood ? '#E6E8EC' : '#FFD2CA';
  const sk = `transform="skewX(-12) translate(${f(cy * Math.tan(12 * DEG))} 0)"`;
  const base = `x="${cx}" y="${cy}" font-family="SSC" font-weight="800" font-size="${size}" text-anchor="middle" dominant-baseline="central" ${sk}`;
  let g = '';
  g += `<text ${base} fill="${flood ? 'url(#hot)' : 'url(#core)'}" stroke="${keyBody}" stroke-width="${f(size * 0.13)}" paint-order="stroke" stroke-linejoin="miter">${s.gear}</text>`;
  g += `<text ${base} fill="none" stroke="${flood ? HOT : keyCore}" stroke-width="${f(size * 0.028)}" stroke-linejoin="miter">${s.gear}</text>`;
  return g;
}
function neighbours(s, cx, cy, dx, size) {
  const order = ['R', 'N', '1', '2', '3', '4', '5', '6', '7', '8'], i = order.indexOf(s.gear);
  let g = '';
  const sk = (y) => `font-style="italic" ${WIDE}`;
  if (i > 0) g += T(order[i - 1], 'SA', 800, size, '#B4B6BC', cx - dx, cy, 'middle', sk());
  if (i >= 0 && i < order.length - 1) g += T(order[i + 1], 'SA', 800, size, '#B4B6BC', cx + dx, cy, 'middle', sk());
  return g;
}
function rotor(cx, labels, active, r = 96) {
  // the real mode rotors, half visible at the bottom edge: knurled metal ring, red pointer (static, under the cap)
  const cy = 2074; let g = '';
  g += `<path d="M${cx - r} ${cy}A${r} ${r} 0 0 1 ${cx + r} ${cy}Z" fill="url(#rotor)"/>`;
  let kn = ''; for (let a = -84; a <= 84; a += 6) { const t = a * DEG; kn += `M${f(cx + (r - 2) * Math.sin(t))} ${f(cy - (r - 2) * Math.cos(t))}L${f(cx + (r - 14) * Math.sin(t))} ${f(cy - (r - 14) * Math.cos(t))}`; }
  g += `<path d="${kn}" stroke="#4A4B52" stroke-width="3"/>`;
  g += `<path d="M${cx - r} ${cy}A${r} ${r} 0 0 1 ${cx + r} ${cy}" stroke="#55565D" stroke-width="2" fill="none"/>`;
  g += `<path d="M${cx - r + 26} ${cy}A${r - 26} ${r - 26} 0 0 1 ${cx + r - 26} ${cy}" stroke="#2A2B30" stroke-width="2" fill="none"/>`;
  labels.forEach((lab, i) => { const a = (i - (labels.length - 1) / 2) * (r < 90 ? 62 : 58); g += `<g transform="rotate(${a} ${cx} ${cy})">${T(lab, 'TW', 900, lab === active ? 30 : 27, lab === active ? PRINT_RED : LABEL, cx, cy - r - 20)}</g>`; });
  g += `<path d="M${cx} ${cy - r + 16}V${cy - r + 40}" stroke="#D8282E" stroke-width="5" stroke-linecap="round"/>`;
  return g;
}
function bars(s) {
  // outer verticals like the real battery / fuel bars: throttle left (white), brake right (red); 0-100
  let g = '';
  for (const [x, v, lab, c, side] of [[1240, s.thr, 'THR', INK, -1], [2600, s.brk, 'BRK', RED_LIT, 1]]) {
    g += `<path d="M${x} 1735V1985" stroke="#1C1D22" stroke-width="10" stroke-linecap="round"/>`;
    if (v > 0.01) g += `<path d="M${x} 1985V${f(1985 - 250 * v)}" stroke="${c}" stroke-width="10" stroke-linecap="round"/>`;
    g += T('100', 'TW', 900, 30, LABEL, x - side * 30, 1735) + T('0', 'TW', 900, 30, LABEL, x - side * 24, 1985) + T(lab, 'TW', 900, 30, LABEL, x, 2030);
  }
  return g;
}
function tyreBars(s) {
  // parallel to the chamfers, as the real coolant / oil bars: tyre temperature front (left) and rear (right)
  let g = '';
  for (const [side, v, lab] of [[-1, s.tyreF, 'TYRE F'], [1, s.tyreR, 'TYRE R']]) {
    const A = [side < 0 ? 1212 : 2628, 1700], B = side < 0 ? [tlx, tly] : [trx, try_];
    const dx = B[0] - A[0], dy = B[1] - A[1], Ln = Math.hypot(dx, dy), ux = dx / Ln, uy = dy / Ln, nx = uy * side * -1, ny = -Math.abs(ux);
    const off = 44, p = t => [A[0] + dx * t + nx * off, A[1] + dy * t + ny * off];
    const [x0, y0] = p(0.22), [x1, y1] = p(0.78), [xv, yv] = p(0.22 + 0.56 * v), [xr, yr] = p(0.70);
    g += `<path d="M${f(x0)} ${f(y0)}L${f(x1)} ${f(y1)}" stroke="#1E1F24" stroke-width="9"/>`;
    g += `<path d="M${f(x0)} ${f(y0)}L${f(xv)} ${f(yv)}" stroke="${v > 0.86 ? '#FFA82E' : '#D6D8DC'}" stroke-width="9"/>`;
    g += `<path d="M${f(xr)} ${f(yr - 9)}L${f(xr)} ${f(yr + 9)}" stroke="#6A5A3A" stroke-width="2.5"/>`;
    const [lx, ly] = p(0.5);
    g += T(lab, 'TW', 900, 28, LABEL, lx + nx * 38, ly + ny * 38) + T('50', 'TW', 900, 28, LABEL, x0 - ux * 34, y0 - uy * 34) + T('110', 'TW', 900, 28, LABEL, x1 + ux * 40, y1 + uy * 40);
  }
  return g;
}
function gMeter(s, gx, gy, r) {
  let g = `<circle cx="${gx}" cy="${gy}" r="${r}" fill="none" stroke="#4A4C52" stroke-width="2.5"/><circle cx="${gx}" cy="${gy}" r="${r / 2}" fill="none" stroke="#33353A" stroke-width="1.5"/><path d="M${gx - r} ${gy}H${gx + r}M${gx} ${gy - r}V${gy + r}" stroke="#33353A" stroke-width="1.5"/>`;
  g += `<circle cx="${f(gx + s.glat * r * 0.66)}" cy="${f(gy - s.glong * r * 0.66)}" r="16" fill="${RED}" opacity="0.5" filter="url(#glowS)"/><circle cx="${f(gx + s.glat * r * 0.66)}" cy="${f(gy - s.glong * r * 0.66)}" r="10" fill="${RED_LIT}"/>`;
  return g;
}
function corsaWings(s) {
  let g = '';
  const gx = 1490, gy = 1902; g += gMeter(s, gx, gy, 56);
  g += T(`${s.gtot.toFixed(1)}`, 'SC', 600, 52, RD, gx + 78, gy + 2, 'start', TAB) + T('G', 'TW', 900, 30, LABEL, gx + 160, gy + 10, 'start');
  g += T('POWER', 'TW', 900, 32, LABEL, 2390, 1808) + T(s.power, 'SC', 600, 86, RD, 2410, 1876, 'end', TAB) + T('hp', 'TW', 900, 34, LABEL, 2420, 1892, 'start');
  g += `<rect x="2260" y="1934" width="270" height="9" rx="4.5" fill="#1C1D22"/>`;
  if (s.pw > 0.01) g += `<rect x="2260" y="1934" width="${f(270 * s.pw)}" height="9" rx="4.5" fill="${RD}"/>`;
  return g;
}
function corsa(s) {
  return frameDim() + corsaArc(s) + corsaY(s) + tyreBars(s) + bars(s) + corsaWings(s) + neighbours(s, 1920, 1800, 236, 52) + gear(s, 1920, 1770, 244, 'corsa') +
    T(s.speed, 'SC', 600, 120, INK, 1920, 1990, 'middle', TAB) + T('mph', 'TW', 900, 34, LABEL, 2008, 1972, 'start') +
    rotor(1648, ['STRADA', 'SPORT', 'CORSA'], 'CORSA') + rotor(2192, ['CHARGE', 'HYBRID', 'PERFORM'], 'HYBRID');
}
function frameDim() { return `<path d="M1212 1700V2068" stroke="#26272C" stroke-width="2"/><path d="M2628 1700V2068" stroke="#26272C" stroke-width="2"/>`; }

// ---------- Strada: round dial, ")(" brackets carrying the stages, side ring gauges
function bracket(side) {
  // returns the four pieces of one bracket: top straight (tip -> hug), ring up to the crown, hug down, bottom straight
  const tip = [1920 + side * 355, 1557], a0 = side * 55 * DEG, aBot = side * 125 * DEG, bot = [1920 + side * 330, 2045];
  const [hx, hy] = pol(a0, BR), [bx, by] = pol(aBot, BR);
  return {
    top: `M${f(tip[0])} ${f(tip[1])}L${f(hx)} ${f(hy)}`,
    up: (toDeg) => ringPath(a0, side * toDeg * DEG, BR, DC, 30),
    hug: ringPath(a0, aBot, BR, DC, 40),
    low: `M${f(bx)} ${f(by)}L${f(bot[0])} ${f(bot[1])}`,
  };
}
function stradaY(s) {
  const st = stageOf(s), lit = st >= 4 ? 'shift' : st >= 3 ? 'red' : 'white'; let g = '';
  for (const side of [-1, 1]) {
    const b = bracket(side);
    g += guide(b.hug, st >= 4 ? 'shift' : 'dim', 5) + guide(b.low, st >= 4 ? 'shift' : 'dim', 5);
    g += guide(b.up(20), 'dim', 5);
    g += guide(b.top, st >= 1 ? lit : 'dim', 6);
    if (st >= 2) g += guide(b.up(st >= 3 ? 20 : 38), lit, 5);
  }
  const crown = ringPath(-20 * DEG, 20 * DEG, BR, DC, 24);
  if (st === 4) g += guide(crown, 'shift', 7);
  else if (st === 5) {
    const gp = (KEY_PX / 2 + KEY_GATE) / BR, k = KEY_PX / 2 / BR;
    g += guide(ringPath(-gp, gp, BR, DC, 6), 'dim', 7) + guide(ringPath(-20 * DEG, -gp, BR, DC, 20), 'shift', 7) + guide(ringPath(gp, 20 * DEG, BR, DC, 20), 'shift', 7);
    if (s.strobe !== 'off') g += keystone(ringPath(-k, k, BR, DC, 4));
  } else g += guide(crown, 'dim', 7);
  return g;
}
function stradaDial(s) {
  const st = stageOf(s); let g = '';
  g += `<circle cx="${DC[0]}" cy="${DC[1]}" r="${DR}" fill="url(#disc)"/><circle cx="${DC[0]}" cy="${DC[1]}" r="${DR}" fill="none" stroke="#3A3B42" stroke-width="2"/>`;
  g += `<circle cx="${DC[0]}" cy="${DC[1]}" r="${DR - 74}" fill="none" stroke="#1E1F24" stroke-width="2"/>`;
  const a0 = aOf(0), a1 = aOf(10000);
  g += `<path d="${ringPath(a0, a1, DR - 12, DC, 90)}" stroke="${TRACK}" stroke-width="12" fill="none"/>`;
  if (s.rpm > 50) g += `<path d="${ringPath(a0, aOf(Math.min(s.rpm, SHIFT)), DR - 12, DC, 90)}" stroke="${INK}" stroke-width="9" fill="none"/>`;
  if (s.rpm > SHIFT) g += `<path d="${ringPath(aOf(SHIFT), aOf(s.rpm), DR - 12, DC, 20)}" stroke="${RED_LIT}" stroke-width="12" fill="none"/>`;
  let hatch = ''; for (let r = SHIFT; r <= CUT; r += 32) { const [x0, y0] = pol(aOf(r), DR - 22), [x1, y1] = pol(aOf(r), DR - 52); hatch += `M${f(x0)} ${f(y0)}L${f(x1)} ${f(y1)}`; }
  g += `<path d="${hatch}" stroke="${st >= 3 ? RED_LIT : '#6E1A1E'}" stroke-width="2.5"/>`;
  { const [x0, y0] = pol(aOf(CUT), DR - 2), [x1, y1] = pol(aOf(CUT), DR - 56); g += `<path d="M${f(x0)} ${f(y0)}L${f(x1)} ${f(y1)}" stroke="${st >= 3 ? RED_LIT : '#7A1C20'}" stroke-width="5"/>`; }
  let tmin = '', tmaj = ''; for (let r = 0; r <= 10000; r += 250) { const maj = r % 1000 === 0; const [x0, y0] = pol(aOf(r), DR - 20), [x1, y1] = pol(aOf(r), DR - (maj ? 44 : 32)); const s2 = `M${f(x0)} ${f(y0)}L${f(x1)} ${f(y1)}`; if (maj) tmaj += s2; else tmin += s2; }
  g += `<path d="${tmin}" stroke="#3C3E44" stroke-width="2"/><path d="${tmaj}" stroke="#6A6C72" stroke-width="3.5"/>`;
  for (let k = 1; k <= 10; k++) {
    const [x, y] = pol(aOf(k * 1000), DR - 72), near = Math.abs(k * 1000 - s.rpm) <= 500 && s.rpm > 600;
    const col = k === 10 ? (st >= 3 ? '#FF4A50' : PRINT_RED) : near ? INK : STAT;
    g += T(k, 'SA', 700, 46, col, x, y, 'middle', `font-style="italic" ${WIDE}`);
  }
  // e-power share: cyan on the dial's left rim (ref_05), live
  g += `<path d="${ringPath(-178 * DEG, -40 * DEG, DR + 14, DC, 50)}" stroke="${CYAN_DIM}" stroke-width="5" fill="none"/>`;
  if (s.pw > 0.01) { const e = ringPath(-178 * DEG, (-178 + 138 * s.pw) * DEG, DR + 14, DC, 50); g += `<path d="${e}" stroke="${CYAN}" stroke-width="12" opacity="0.35" fill="none" filter="url(#glowS)"/><path d="${e}" stroke="${CYAN}" stroke-width="5" fill="none"/>`; }
  if (s.rpm > 50) { const [x0, y0] = pol(aOf(s.rpm), DR + 2), [x1, y1] = pol(aOf(s.rpm), DR - 58); g += `<path d="M${f(x0)} ${f(y0)}L${f(x1)} ${f(y1)}" stroke="${st >= 3 ? RED : '#C8CCD6'}" stroke-width="12" opacity="0.5" filter="url(#glowS)"/><path d="M${f(x0)} ${f(y0)}L${f(x1)} ${f(y1)}" stroke="#FFFFFF" stroke-width="4"/>`; }
  g += T('RPM x1000', 'TW', 900, 28, LABEL, 1920, 2028);
  return g;
}
function ringGauge(cx, cy, r, v, label, value, unit, s) {
  let g = `<circle cx="${cx}" cy="${cy}" r="${r + 10}" fill="#040405"/>`;
  const a0 = -135 * DEG, a1 = 135 * DEG;
  g += `<path d="${ringPath(a0, a1, r, [cx, cy], 60)}" stroke="#1E1F24" stroke-width="14" fill="none"/>`;
  if (v > 0.01) g += `<path d="${ringPath(a0, a0 + (a1 - a0) * v, r, [cx, cy], 60)}" stroke="${INK}" stroke-width="14" fill="none"/>`;
  let tk = ''; for (let i = 0; i <= 10; i++) { const a = a0 + (a1 - a0) * i / 10, [x0, y0] = pol(a, r - 14, [cx, cy]), [x1, y1] = pol(a, r - (i % 5 ? 22 : 30), [cx, cy]); tk += `M${f(x0)} ${f(y0)}L${f(x1)} ${f(y1)}`; }
  g += `<path d="${tk}" stroke="#55575D" stroke-width="2.5"/>`;
  g += `<circle cx="${cx}" cy="${cy}" r="${r - 46}" fill="none" stroke="#2A2B30" stroke-width="2"/>`;
  g += T(label, 'TW', 900, 30, LABEL, cx, cy - 34) + T(value, 'SC', 600, 58, RD, cx, cy + 10, 'middle', TAB) + T(unit, 'TW', 900, 30, LABEL, cx, cy + 50);
  return g;
}
function strada(s) {
  let g = frameDim();
  // side ring gauges, like the real coolant / battery dials: G (left), power (right)
  g += `<circle cx="1468" cy="1772" r="118" fill="#040405"/>` + gMeter(s, 1468, 1772, 96) + T('G', 'TW', 900, 30, LABEL, 1468, 1636) + T(`${s.gtot.toFixed(1)}`, 'SC', 600, 54, RD, 1468, 1918, 'middle', TAB);
  g += ringGauge(2372, 1772, 108, s.pw, 'POWER', s.power, 'hp', s);
  g += stradaY(s) + stradaDial(s) + bars(s);
  g += gear(s, 1920, 1752, 172, 'strada');
  g += T(s.speed, 'SC', 600, 92, INK, 1920, 1900, 'middle', TAB) + T('mph', 'TW', 900, 32, LABEL, 1920, 1960);
  g += rotor(1460, ['CITTÀ', 'STRADA', 'SPORT'], 'STRADA', 78) + rotor(2380, ['CHARGE', 'HYBRID', 'PERFORM'], 'HYBRID', 78);
  return g;
}

// ---------- states
const base = { gear: '5', speed: 152, power: '1015', pw: 1.0, thr: 1.0, brk: 0, glat: 0, glong: 0.45, gtot: 0.5, tyreF: 0.65, tyreR: 0.72 };
const S = {
  '01_idle':           { rpm: 950,  gear: 'N', speed: 0,   power: '0',    pw: 0,    thr: 0,    brk: 0,    glat: 0,   glong: 0,    gtot: 0.0, tyreF: 0.25, tyreR: 0.25 },
  '02_mid_cruise':     { rpm: 5400, gear: '4', speed: 118, power: '412',  pw: 0.41, thr: 0.45, brk: 0,    glat: 0.3, glong: 0.2,  gtot: 0.4, tyreF: 0.5,  tyreR: 0.55 },
  '03_redline_strobe': { ...base, rpm: 9480, strobe: 'on' },
  '04_drift_braking':  { rpm: 7300, gear: '3', speed: 74,  power: '0',    pw: 0,    thr: 0,    brk: 0.85, glat: 0.9, glong: -1.0, gtot: 1.3, tyreF: 0.85, tyreR: 0.95 },
  's0_rest':           { ...base, rpm: 6400, power: '702', pw: 0.69 },
  's1_stage1':         { ...base, rpm: 7000, power: '768', pw: 0.76 },
  's2_stage2':         { ...base, rpm: 7900, power: '866', pw: 0.85 },
  's3_stage3':         { ...base, rpm: 8650, power: '948', pw: 0.93 },
  's4_shift':          { ...base, rpm: 9250, power: '1012', pw: 0.99 },
  's5_limiter_on':     { ...base, rpm: 9480, strobe: 'on' },
  's6_limiter_off':    { ...base, rpm: 9480, strobe: 'off' },
};
const css = [
  `@font-face{font-family:SA;src:url('file:///${FONTS}/saira/Saira[wdth,wght].ttf');font-weight:100 900;font-stretch:50% 125%}`,
  `@font-face{font-family:SSC;src:url('file:///${FONTS}/saira-semi-condensed/SairaSemiCondensed-ExtraBold.ttf');font-weight:800}`,
  `@font-face{font-family:SC;src:url('file:///${FONTS}/saira-condensed/SairaCondensed-SemiBold.ttf');font-weight:600}`,
  `@font-face{font-family:TW;src:url('file:///${FONTS}/titillium-web/TitilliumWeb-SemiBold.ttf');font-weight:600}`,
  `@font-face{font-family:TW;src:url('file:///${FONTS}/titillium-web/TitilliumWeb-Bold.ttf');font-weight:700}`,
  `@font-face{font-family:TW;src:url('file:///${FONTS}/titillium-web/TitilliumWeb-Black.ttf');font-weight:900}`,
].join('');
const page = svg => `<!doctype html><html><head><meta charset="utf-8"><style>${css}html,body{margin:0;background:#000;overflow:hidden}</style></head><body>${svg}</body></html>`;
const HC = { corsa: hexPlate('corsa'), strada: hexPlate('strada') };
const list = [];
for (const look of ['corsa', 'strada']) {
  for (const [k, s] of Object.entries(S)) {
    const body = look === 'corsa' ? corsa(s) : strada(s);
    const svg = `<svg xmlns="http://www.w3.org/2000/svg" width="3840" height="2160" viewBox="0 0 3840 2160"><rect width="3840" height="2160" fill="#000"/>${defs()}${HC[look]}${body}</svg>`;
    const name = `${look}_${k}`;
    fs.writeFileSync(`${OUT}/${name}.html`, page(svg));
    fs.writeFileSync(`${OUT}/${name}.svg`, svg);
    list.push(name);
  }
}
fs.writeFileSync(`${OUT}/list.txt`, list.join('\n'));
console.log(`ok ${list.length} frames; SHIFT ${SHIFT}, stages ${ST.map(Math.round).join('/')}, limiter in ${LIM_IN}`);
