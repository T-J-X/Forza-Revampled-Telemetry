// TreadSeismograph board R3 generator (scratch tool on the FH6 drive, not a repo file).
// Usage: node ts_board_r3.mjs <outdir> <platesdir> [state,state] -> one 3840x2160 HTML per state and view.
// R3 is the approved R2.1 with the drawn hardware replaced by the Blender plates (perspective of the same pinhole).
// R2 answers the R1 review (D:\FH6\dashes\tread_seismograph\boards\R1_review_orch-reviewers\FINDINGS.md)
// and REV-LIMITER-SPEC section 7 (drop the pod row; shift_rpm marked on the scale; the stylus head locks and glows).
import { writeFileSync, mkdirSync, readFileSync } from 'node:fs';
const OUT = process.argv[2];
mkdirSync(OUT, { recursive: true });
const PLATES = process.argv[3], ONLY = (process.argv[4] || '').split(',').filter(Boolean);
import { existsSync } from 'node:fs';
const img = (n, r, extra = '') => existsSync(`${PLATES}/${n}.png`) ? `<image href="file:///${PLATES}/${n}.png" x="${r[0]}" y="${r[1]}" width="${r[2]}" height="${r[3]}" preserveAspectRatio="none" ${extra}/>` : `<!-- missing ${n} -->`;
const JOBS = Object.fromEntries(JSON.parse(readFileSync(`${PLATES}/jobs.json`, 'utf8')).map((j) => [j.name, j]));
const plate = (n, extra, dx = 0) => { const j = JOBS[n]; return j ? img(n, [j.rect[0] + dx, j.rect[1], j.rect[2], j.rect[3]], extra) : ''; };

const LOGO = 'file:///C:/Users/Terry/Documents/FOV%20and%20Dash%20digtal%20clusters/assets/logos/porsche_dial.png';
const REPO = 'file:///C:/Users/Terry/Documents/FOV%20and%20Dash%20digtal%20clusters/assets/fonts/';
const f = (n) => (+n).toFixed(1);

// ---- tokens (data/design_tokens.json, adasHud + fixed roles) ----
const INK = '#F4F7FB', SHIFT = '#978DFC', GO = '#2BE37A', CAUTION = '#FFB020', WARN = '#FF2D3A';
const PRINT = '#767676';        // static print, relative luminance 0.181 (4.6:1 on black, under the 0.20 cap)
const PRINT_DIM = '#4A4A4A';    // static minor ticks 0.068
const SHIFT_MARK = '#5F5A8E';   // static shift-point notch ~0.11
const ZONE_UNLIT = '#3A1418';   // printed shift zone, unlit ~0.009
const PAPER = '#121214';        // smoked paper ~0.006, grain +-3%
const TRACE = '#FFF5E1';         // the scratched line: the sheet's own cream, as light as INK (Lead · Design, 12-22 07:12)
const EDGE = '#2C2E33';         // cut paper edge ~0.027
const STEEL = ['#1A1C1F', '#2E3236', '#5C6168']; // pen bridge steel: dark, mid, sheen (max ~0.11)

// ---- views: camera looks back over the car, drawn as a mirror (FL on the left) ----
const VIEWS = {
  cockpit: { name: 'cockpit',
    anchor: [1920, 1835], env: [-720, -320, 720, 240],
    cam: { yh: -122, f: 820, h: 1.2 }, zF: 3.0, zR: 5.6, lanes: { FL: -2.0, RL: -0.9, RR: 0.9, FR: 2.0 },
    halfW: 0.22, clip: 40 / 820 * 3.0,           // 40 px at the newest front bin
    gear: { x: 0, base: -140, cap: 170, wide: 36 }, speed: { x: 330, base: -150, cap: 112 }, unit: { y: -112, cap: 18 },
    rpm: { x0: -612, x1: -96, line: -206, rail: -188, num: -156, numCap: 18, trace: 72, stopH: 40 },
    logo: { x: 704, y: -290, cap: 16, w: 200 }, label: 18,
  },
  hood: { name: 'hood',
    anchor: [1920, 1760], env: [-880, -220, 880, 180],
    cam: { yh: -112, f: 900, h: 0.9 }, zF: 3.15, zR: 5.75, lanes: { FL: -2.0, RL: -0.9, RR: 0.9, FR: 2.0 },
    halfW: 0.22, clip: 32 / 900 * 3.15,
    gear: { x: 0, base: -120, cap: 94, wide: 10 }, speed: { x: 300, base: -124, cap: 80 }, unit: { y: -96, cap: 15 },
    rpm: { x0: -760, x1: -78, line: -164, rail: -150, num: -126, numCap: 16, trace: 40, stopH: 32 },
    logo: { x: 864, y: -194, cap: 14, w: 180 }, label: 16,
  },
  // the binnacle box (COMPACT-BOX.md): the cockpit's machine at 0.86, larger instruments, no wheel labels
  compact: { name: 'compact', of: 'cockpit', s: 0.86, dy: -62 + 122 * 0.86,
    anchor: [1920, 1835], env: [-600, -270, 600, 270],
    cam: { yh: -62, f: 820 * 0.86, h: 1.2 }, zF: 3.0, zR: 5.6, lanes: { FL: -2.0, RL: -0.9, RR: 0.9, FR: 2.0 },
    halfW: 0.22, clip: 40 / 820 * 3.0, ink: 5,
    gear: { x: 0, base: -80, cap: 170, wide: 16 }, speed: { x: 516, base: -108, cap: 118, weight: 500 }, unit: { y: -46, cap: 42 },
    rpm: { x0: -556, x1: -128, line: -183, rail: -154, num: -92, numCap: 42, trace: 60, stopH: 34, u: 1.6, step: 2 },
    logo: { x: 270, y: 174, cap: 39.1, w: 540 }, label: 0,
  },
};
const WHEELS = ['FL', 'RL', 'RR', 'FR'];
const FRONT = { FL: true, FR: true, RL: false, RR: false };
const BINS = 256, BIN = 0.5;

// ---- the records: 12 s over the review road, written by the dash's own record.rs and road.rs ----
const RECORD = JSON.parse(readFileSync(new URL('record.json', import.meta.url), 'utf8'));
const ORDER = ['FL', 'FR', 'RL', 'RR'], KIND = ['ink', 'kerb', 'spin', 'lock', 'air', 'lift'];

// ---- the states (+ limiter off-phase, + lateral-G parallax pair) ----
const CAR = { name: 'PORSCHE', shift: 8650, limiter: 9000 };   // 3667, 2021 911 GT3 (review default car)
const BOX = Number(process.env.BOX_SCALE || 0);
const STATES = {
  A_rest_puddle:     { rpm: 3900, gear: 4, speed: 92,  stage: 'rest',    rec: 'A', sway: 0 },
  B_buildup_kerb:    { rpm: 7900, gear: 3, speed: 71,  stage: 'buildup', rec: 'B', sway: -0.095 },
  C_shift_wheelspin: { rpm: 8700, gear: 2, speed: 58,  stage: 'shift',   rec: 'C', sway: 0.035 },
  D_limiter_airborne:{ rpm: 9000, gear: 4, speed: 129, stage: 'limiter', rec: 'D', sway: 0, strobe: 'on' },
  D2_limiter_offphase:{ rpm: 9000, gear: 4, speed: 129, stage: 'limiter', rec: 'D', sway: 0, strobe: 'off' },
  E_brake_lockup:    { rpm: 4300, gear: 3, speed: 64,  stage: 'rest',    rec: 'E', sway: 0.10 },
  F_drift_braking:   { rpm: 7100, gear: 3, speed: 74,  stage: 'buildup', rec: 'F', sway: 0.096 },
  U_upshift_pens_up: { rpm: 6350, gear: 5, speed: 103, stage: 'rest', from: 8600, rec: 'U', sway: 0, lift: 2 },
  G_tenth_gear_199:  { rpm: 6800, gear: 10, speed: 199, stage: 'buildup', rec: 'P', sway: 0 },
  Z_parked:          { rpm: 900,  gear: 'N', speed: 0,  stage: 'rest',    rec: 'P', sway: 0 },
  P1_parallax_left:  { rpm: 5200, gear: 4, speed: 88,  stage: 'rest',    rec: 'P', sway: -0.15 },
  P2_parallax_right: { rpm: 5200, gear: 4, speed: 88,  stage: 'rest',    rec: 'P', sway: 0.15 },
};

// a wheel's record in lane metres: {dd0: the pen, v: [{d, x, k, spin, slide, wet}]}; compression swings a pen outward
function deflections(st, V) {
  const out = {}, rec = RECORD[st.rec];
  for (const w of WHEELS) {
    const r = rec.wheels[ORDER.indexOf(w)], side = V.lanes[w] < 0 ? -1 : 1;
    const v = [{ d: 0, x: side * V.clip * r.pen[0], k: KIND[['Ink', 'Kerb', 'Spin', 'Lock', 'Air', 'Lift'].indexOf(r.mark)], spin: r.bins[0][3], slide: r.bins[0][4], wet: r.bins[0][5] }];
    for (const [d, s, k, spin, slide, wet] of r.bins) if (d > v[v.length - 1].d + 0.02) v.push({ d, x: side * V.clip * s, k: KIND[k], spin, slide, wet });
    out[w] = { pen: v[0].x, teeth: r.pen[1], v, notch: rec.notch };
  }
  return out;
}

// ---- projection ----
function proj(V, sway) { const { yh, f: fl, h } = V.cam;
  return (x, z) => [fl * (x - sway) / z, yh + fl * h / z]; }

function paperStrip(V, P, w, alphaScale = 1) {
  const z0 = FRONT[w] ? V.zF : V.zR, X = V.lanes[w];
  let s = '';
  const N = 64; // strip in 64 slices so the soot can fade with distance
  for (let j = 0; j < N; j++) {
    const za = z0 + (j / N) * BINS * BIN, zb = z0 + ((j + 1) / N) * BINS * BIN;
    const a = P(X - V.halfW, za), b = P(X + V.halfW, za), c = P(X + V.halfW, zb), d = P(X - V.halfW, zb);
    const fade = (j / N < 0.6 ? 1 : Math.max(0, 1 - (j / N - 0.6) / 0.4)) * Math.max(0, Math.min(1, (b[1] - V.cam.yh - 4) / 60));
    s += `<polygon points="${f(a[0])},${f(a[1])} ${f(b[0])},${f(b[1])} ${f(c[0])},${f(c[1])} ${f(d[0])},${f(d[1])}" fill="${PAPER}" fill-opacity="${(fade * alphaScale).toFixed(3)}"/>`;
  }
  // soot grain on the near 60% (filter is 3% modulation)
  const q = [P(X - V.halfW, z0), P(X + V.halfW, z0), P(X + V.halfW, z0 + 76.8), P(X - V.halfW, z0 + 76.8)];
  s += `<polygon points="${q.map((p) => f(p[0]) + ',' + f(p[1])).join(' ')}" fill="#FFFFFF" fill-opacity="0.018" filter="url(#soot)"/>`;
  // cut edges and the distance notches every 10 m (scroll with the record)
  for (const side of [-1, 1]) {
    for (let j = 0; j < 32; j++) {
      const za = z0 + (j / 32) * 128, zb = z0 + ((j + 1) / 32) * 128, fade = j / 32 < 0.6 ? 1 : Math.max(0, 1 - (j / 32 - 0.6) / 0.4);
      const a = P(X + side * V.halfW, za), b = P(X + side * V.halfW, zb);
      s += `<line x1="${f(a[0])}" y1="${f(a[1])}" x2="${f(b[0])}" y2="${f(b[1])}" stroke="${EDGE}" stroke-opacity="${fade.toFixed(3)}" stroke-width="${Math.max(0.6, 2 * z0 / za).toFixed(2)}"/>`;
    }
    for (let m = 10; m < 128; m += 10) {
      const fade = m / 128 < 0.6 ? 1 : Math.max(0, 1 - (m / 128 - 0.6) / 0.4);
      const a = P(X + side * V.halfW, z0 + m + 0.0), b = P(X + side * (V.halfW - 0.07), z0 + m);
      s += `<line x1="${f(a[0])}" y1="${f(a[1])}" x2="${f(b[0])}" y2="${f(b[1])}" stroke="#3C3F45" stroke-opacity="${fade.toFixed(3)}" stroke-width="${Math.max(0.6, 1.6 * z0 / (z0 + m)).toFixed(2)}"/>`;
    }
  }
  return s;
}

// distance notches every 10 m: V cuts through the paper's edge, black with one lit flank (they scroll with the record)
function notches(V, P, first, run) {
  // `run` = metres the paper travels in a frame: a passing notch smears over them
  let s = '';
  for (const w of WHEELS) { const z0 = FRONT[w] ? V.zF : V.zR, X = V.lanes[w];
    for (const side of [-1, 1]) for (let m = first; m < 60; m += 10) {
      const e = X + side * (V.halfW + 0.004), i = X + side * (V.halfW - 0.028), L0 = 0.045 + m * 0.004, L = L0 + run / 2;
      const a = P(e, z0 + m - L), b = P(i, z0 + m), c = P(e, z0 + m + L), fade = Math.max(0, Math.min(1, (b[1] - V.cam.yh - 30) / 60)) * Math.max(0.35, L0 / L);
      if (fade <= 0) continue;
      s += `<polygon points="${f(a[0])},${f(a[1])} ${f(b[0])},${f(b[1])} ${f(c[0])},${f(c[1])}" fill="#000" fill-opacity="${fade.toFixed(2)}"/>`;
      s += `<line x1="${f(b[0])}" y1="${f(b[1])}" x2="${f(c[0])}" y2="${f(c[1])}" stroke="#8A8072" stroke-opacity="${(0.7 * fade).toFixed(2)}" stroke-width="${Math.max(0.5, 1.2 * z0 / (z0 + m)).toFixed(2)}"/>`;
    } }
  return s;
}

// a smooth curve through the vertices (monotone cubic, so it never swings past one), sampled for the screen
function curve(v) {
  const n = v.length, m = new Array(n).fill(0), s = [];
  for (let i = 0; i < n - 1; i++) s.push((v[i + 1].x - v[i].x) / (v[i + 1].d - v[i].d));
  for (let i = 1; i < n - 1; i++) m[i] = s[i - 1] * s[i] <= 0 ? 0 : 2 * s[i - 1] * s[i] / (s[i - 1] + s[i]);
  m[0] = s[0] || 0; m[n - 1] = s[n - 2] || 0;
  return (i, t) => { const h = v[i + 1].d - v[i].d, t2 = t * t, t3 = t2 * t;
    return v[i].x * (2 * t3 - 3 * t2 + 1) + h * m[i] * (t3 - 2 * t2 + t) + v[i + 1].x * (3 * t2 - 2 * t3) + h * m[i + 1] * (t3 - t2); };
}
function trace(V, P, w, data, st, inkOnly = false) {
  const z0 = FRONT[w] ? V.zF : V.zR, X = V.lanes[w], v = data[w].v, at = curve(v);
  let s = '';
  // spin: the pen smears into a caution band (the 1889 Potsdam band), width from the slip ratio
  const band = (test, width, side) => { let run = [];
    const flush = () => { if (run.length > 1) { const L = run.map((q) => P(X + q.x + (side < 0 ? -width(q) : side > 0 ? 0 : -width(q)), z0 + q.d)), R = run.map((q) => P(X + q.x + (side > 0 ? width(q) : side < 0 ? 0 : width(q)), z0 + q.d)).reverse(); out.push([L, R]); } run = []; };
    const out = []; for (const q of v) { if (test(q)) run.push(q); else flush(); } flush(); return out; };
  const poly = (L, R) => [...L, ...R].map((p) => f(p[0]) + ',' + f(p[1])).join(' ');
  if (!inkOnly) {
    // slide: the ink is dragged to the side the tyre slides to (slip angle past half its grip)
    for (const sd of [-1, 1]) for (const [L, R] of band((q) => q.slide * sd > 0.34 && q.k !== 'air' && q.k !== 'lift', (q) => V.clip * 0.75 * (Math.abs(q.slide) - 0.34) / 0.66, sd))
      s += `<polygon points="${poly(L, R)}" fill="${TRACE}" fill-opacity="0.13"/>`;
    for (const [L, R] of band((q) => q.k === 'spin', (q) => V.clip * (0.35 + 0.6 * q.spin), 0)) {
      s += `<polygon points="${poly(L, R)}" fill="${CAUTION}" fill-opacity="0.34"/>`;
      for (const E of [L, R]) s += `<polyline points="${E.map((p) => f(p[0]) + ',' + f(p[1])).join(' ')}" fill="none" stroke="${CAUTION}" stroke-opacity="0.75" stroke-width="1.6"/>`;
    }
  }
  for (let i = 0; i < v.length - 1; i++) {
    const a = v[i], b = v[i + 1], k = a.k === 'air' || a.k === 'lift' ? a.k : b.k, d = a.d;
    if (k === 'lift' || k === 'air') continue;                          // pen lifted: a gap in the record
    if (k === 'lock' && Math.round((b.d - data[w].notch + 1000) / 0.5) % 2) continue;   // lock-up: the pen skips (warning dashes)
    const fade = d / 128 < 0.6 ? 1 : Math.max(0, 1 - (d / 128 - 0.6) / 0.4);
    if (fade <= 0) continue;
    const z = z0 + d, width = Math.max(0.55, (V.ink || 2.4) * z0 / z);
    let col = TRACE, al = 140 / 255;                                      // hairline, alpha <= 140
    if (k === 'kerb') al = 158 / 255;                                   // inkMuted, no glow
    if (k === 'lock') { col = WARN; al = 0.9; }
    if (k === 'spin') { col = '#FFE2A8'; al = 0.85; }
    const y1 = P(X, z)[1], y2 = P(X, z0 + b.d)[1];
    const hz = Math.max(0, Math.min(1, (y1 - V.cam.yh - 8) / 70));      // horizon fade: no bright apex where the lanes meet
    if (hz <= 0) continue;
    const n = k === 'kerb' ? 1 : Math.max(1, Math.min(12, Math.ceil((y1 - y2) / 7))), pts = [];
    for (let j = 0; j <= n; j++) { const t = j / n, dd = a.d + (b.d - a.d) * t; pts.push(P(X + (n === 1 ? a.x + (b.x - a.x) * t : at(i, t)), z0 + dd)); }
    s += `<polyline points="${pts.map((p) => f(p[0]) + ',' + f(p[1])).join(' ')}" fill="none" stroke="${col}" stroke-opacity="${(al * hz * fade * (inkOnly ? 1.2 : 1)).toFixed(3)}" stroke-width="${(k === 'lock' ? width * 1.6 : width).toFixed(2)}" stroke-linecap="${k === 'lock' ? 'round' : 'butt'}" stroke-linejoin="round"/>`;
  }
  return s;
}

// puddle: a clear water lens (n 1.333) lying across the record. Read from what it does, not from a drawn outline:
// the paper, its cut edges and the trace under it are magnified and pushed (refraction), the far half mirrors the
// studio sky (Schlick Fresnel at grazing view: R ~0.3-0.6 far, ~0.02 face-on), the near rim focuses a thin caustic.
function puddle(V, P, w, data, st) {
  const wet = data[w].v.filter((q) => q.wet);
  if (wet.length < 3) return '';
  const z0 = FRONT[w] ? V.zF : V.zR, X = V.lanes[w];
  const d0 = wet[0].d, d1 = wet[wet.length - 1].d, dc = (d0 + d1) / 2, rz = (d1 - d0) / 2, rx = V.halfW * 1.3;
  const shape = (k) => { const t = (k / 96) * 2 * Math.PI, wob = 1 + 0.07 * Math.sin(3 * t + 1) + 0.04 * Math.sin(5 * t);
    return P(X + 0.03 + rx * wob * Math.cos(t), z0 + dc + rz * wob * Math.sin(t)); };
  const ell = []; for (let k = 0; k <= 96; k++) ell.push(shape(k));
  const pts = ell.map((p) => f(p[0]) + ',' + f(p[1])).join(' ');
  const id = `pd_${w}`;
  const c = P(X, z0 + dc);
  let s = `<clipPath id="${id}"><polygon points="${pts}"/></clipPath>`;
  s += `<polygon points="${pts}" fill="#000"/>`;
  // the record under the water: paper, cut edges and trace, magnified 1.22 across and 1.35 along, pushed 3 px down
  let under = '';
  const zA = z0 + d0 - 2, zB = z0 + d1 + 2;
  const q = [P(X - V.halfW, zA), P(X + V.halfW, zA), P(X + V.halfW, zB), P(X - V.halfW, zB)];
  under += `<polygon points="${q.map((p) => f(p[0]) + ',' + f(p[1])).join(' ')}" fill="${PAPER}"/>`;
  under += `<polygon points="${q.map((p) => f(p[0]) + ',' + f(p[1])).join(' ')}" fill="#FFFFFF" fill-opacity="0.03" filter="url(#soot)"/>`;
  for (const sd of [-1, 1]) { const e0 = P(X + sd * V.halfW, zA), e1 = P(X + sd * V.halfW, zB);
    under += `<line x1="${f(e0[0])}" y1="${f(e0[1])}" x2="${f(e1[0])}" y2="${f(e1[1])}" stroke="#3A3D44" stroke-width="1.6"/>`; }
  under += trace(V, P, w, data, st, true);
  s += `<g clip-path="url(#${id})"><g transform="translate(${f(c[0])} ${f(c[1] + 3)}) scale(1.22 1.35) translate(${f(-c[0])} ${f(-c[1])})">${under}</g>`;
  // sky reflection on the far half: a soft cool gradient strongest at the far rim (grazing), none face-on
  const far = []; for (let k = 48; k <= 96; k++) far.push(ell[k]);
  s += `<polygon points="${[c, ...ell.slice(6, 43)].map((p) => f(p[0]) + ',' + f(p[1])).join(' ')}" fill="url(#sky_${id})" />`;
  s += `<linearGradient id="sky_${id}" gradientUnits="userSpaceOnUse" x1="0" y1="${f(c[1])}" x2="0" y2="${f(P(X, z0 + d1)[1])}"><stop offset="0" stop-color="#9FB8D8" stop-opacity="0"/><stop offset="1" stop-color="#C8DAF0" stop-opacity="0.34"/></linearGradient>`;
  // caustic: the meniscus focuses light into a thin bright crescent just inside the near rim
  const nr = []; for (let k = 54; k <= 90; k++) { const p = shape(k); nr.push([c[0] + (p[0] - c[0]) * 0.9, c[1] + (p[1] - c[1]) * 0.86]); }
  s += `<polyline points="${nr.map((p) => f(p[0]) + ',' + f(p[1])).join(' ')}" fill="none" stroke="#E4F0FF" stroke-opacity="0.28" stroke-width="1.4"/></g>`;
  // Fresnel rim: Schlick reflectance per edge segment, by how grazing the view is there (far edge most)
  for (let k = 0; k < 96; k++) {
    const t = (k / 96) * 2 * Math.PI, farness = Math.max(0, Math.sin(t)); // +z = far = screen-up
    const theta = (62 + 24 * farness) * Math.PI / 180;
    const R = 0.02 + 0.98 * Math.pow(1 - Math.cos(theta), 5);
    const op = Math.min(0.8, R * 1.6);
    if (op < 0.05) continue;
    const a = ell[k], b = ell[k + 1];
    s += `<line x1="${f(a[0])}" y1="${f(a[1])}" x2="${f(b[0])}" y2="${f(b[1])}" stroke="#EEF6FF" stroke-opacity="${op.toFixed(3)}" stroke-width="${(0.9 + 0.7 * farness).toFixed(2)}" stroke-linecap="round"/>`;
  }
  return s;
}

// pen carriage on the bridge: a polished-steel block with a capillary pen whose needle rests on the trace
function pen(V, P, w, data, st) {
  const z0 = FRONT[w] ? V.zF : V.zR, X = V.lanes[w];
  const sc = (V.cam.f / z0) / (V.cam.f / V.zF);                 // 1 at the front pens
  const [nx, ny] = P(X + data[w].pen, z0);
  const [bx, by] = P(X, z0 - 0.02);
  const W = 30 * sc, H = 18 * sc, up = (st.air && st.air.d0 <= 0.1);
  const top = by - 26 * sc;
  let s = `<g>`;
  s += `<rect x="${f(bx - W / 2)}" y="${f(top - H)}" width="${f(W)}" height="${f(H)}" rx="${f(3 * sc)}" fill="url(#steelV)"/>`;
  s += `<rect x="${f(bx - W / 2)}" y="${f(top - H)}" width="${f(W)}" height="${f(1.2 * sc)}" fill="${STEEL[2]}" fill-opacity="0.9"/>`;
  // pen arm from the carriage to the nib on the trace (pen-down)
  s += `<line x1="${f(bx)}" y1="${f(top)}" x2="${f(nx)}" y2="${f(ny - (up ? 8 * sc : 0))}" stroke="${STEEL[2]}" stroke-width="${f(2.2 * sc)}" stroke-linecap="round"/>`;
  s += `<line x1="${f(bx - 0.6 * sc)}" y1="${f(top)}" x2="${f(nx - 0.6 * sc)}" y2="${f(ny - (up ? 8 * sc : 0))}" stroke="#8A9098" stroke-opacity="0.55" stroke-width="${f(0.7 * sc)}"/>`;
  s += `<circle cx="${f(nx)}" cy="${f(ny - (up ? 8 * sc : 0))}" r="${f(2.2 * sc)}" fill="#0C0D0F" stroke="#7E848C" stroke-width="${f(0.8 * sc)}"/>`;
  s += `</g>`;
  return s;
}

// the drum each record leaves: a short steel roller across the strip at the contact patch, the paper wrapping its far side
function drum(V, P, w) {
  const z0 = FRONT[w] ? V.zF : V.zR, X = V.lanes[w];
  const a = P(X - V.halfW - 0.03, z0), b = P(X + V.halfW + 0.03, z0);
  const r = 11 * ((V.cam.f / z0) / (V.cam.f / V.zF));
  const x0 = a[0], x1 = b[0], y = a[1];
  let s = `<rect x="${f(x0)}" y="${f(y - r)}" width="${f(x1 - x0)}" height="${f(2 * r)}" rx="${f(r * 0.35)}" fill="url(#drumV)"/>`;
  s += `<rect x="${f(x0 + 2)}" y="${f(y - r * 0.62)}" width="${f(x1 - x0 - 4)}" height="${f(Math.max(0.8, r * 0.14))}" fill="${STEEL[2]}" fill-opacity="0.75"/>`;
  // the paper wrapping the drum's top: a band of the smoked paper over the roller
  const pa = P(X - V.halfW, z0), pb = P(X + V.halfW, z0);
  s += `<rect x="${f(pa[0])}" y="${f(y - r)}" width="${f(pb[0] - pa[0])}" height="${f(r * 1.05)}" fill="${PAPER}"/>`;
  s += `<rect x="${f(pa[0])}" y="${f(y - r)}" width="${f(pb[0] - pa[0])}" height="${f(r * 1.05)}" fill="#FFFFFF" fill-opacity="0.03" filter="url(#soot)"/>`;
  s += `<line x1="${f(pa[0])}" y1="${f(y - r + 0.6)}" x2="${f(pb[0])}" y2="${f(y - r + 0.6)}" stroke="#3A3D43" stroke-width="1"/>`;
  return s;
}

function bridge(V, P) {
  const L = V.lanes, fz = V.zF - 0.02, rz = V.zR - 0.02, lift = (z) => 26 * ((V.cam.f / z) / (V.cam.f / V.zF)) + 9;
  const pt = (x, z) => { const p = P(x, z); return [p[0], p[1] - lift(z)]; };
  const segs = [[pt(L.FL, fz), pt(L.FR, fz), 7], [pt(L.RL, rz), pt(L.RR, rz), 4]];
  let s = '';
  for (const [a, b, t] of segs) {
    // a round steel beam: dark body, a mid band and one soft sheen line on top (static, under 0.20)
    s += `<line x1="${f(a[0])}" y1="${f(a[1])}" x2="${f(b[0])}" y2="${f(b[1])}" stroke="${STEEL[0]}" stroke-width="${t}" stroke-linecap="round"/>`;
    s += `<line x1="${f(a[0])}" y1="${f(a[1] - t * 0.15)}" x2="${f(b[0])}" y2="${f(b[1] - t * 0.15)}" stroke="${STEEL[1]}" stroke-width="${f(t * 0.5)}" stroke-linecap="round"/>`;
    s += `<line x1="${f(a[0])}" y1="${f(a[1] - t * 0.3)}" x2="${f(b[0])}" y2="${f(b[1] - t * 0.3)}" stroke="${STEEL[2]}" stroke-opacity="0.8" stroke-width="${f(t * 0.14 + 0.4)}" stroke-linecap="round"/>`;
  }
  return s;
}

function wheelLabels(V, P) {
  let s = '';
  if (!V.label) return s;
  for (const w of WHEELS) {
    const z0 = FRONT[w] ? V.zF : V.zR, [x, y] = P(V.lanes[w], z0);
    const q = V.cam.f / z0 / 273.333, dx = (V.lanes[w] < 0 ? -1 : 1) * (92 * q + (FRONT[w] ? 6 : 16));
    const anchor = V.lanes[w] < 0 ? 'end' : 'start';
    s += `<text x="${f(x + dx)}" y="${f(y + 2)}" font-family="Titillium Web" font-weight="600" font-size="${f(V.label / 0.69)}" letter-spacing="1.5" fill="${PRINT}" text-anchor="${anchor}">${w}</text>`;
  }
  return s;
}

// rpm drum strip: a short 1.5 s trace scrolling up from a heated stylus riding a rail to the live limiter stop beside the gear
function rpmStrip(V, st, frameT) {
  const R = V.rpm, lim = CAR.limiter, shift = CAR.shift, U = R.u || 1;
  const X = (r) => R.x0 + (R.x1 - R.x0) * Math.min(1, r / lim);
  let s = '';
  // unlit print: the scale is 0..limiter_rpm of the live car (RL15: the stop is limiter_rpm, not a rounded end)
  s += `<line x1="${R.x0}" y1="${R.line}" x2="${R.x1}" y2="${R.line}" stroke="${PRINT_DIM}" stroke-width="${1.5 * U}"/>`;
  for (let r = 0; r <= lim; r += R.step ? 1000 : 500) {
    const major = r % (R.step ? 1000 * R.step : 1000) === 0, x = X(r);
    s += `<line x1="${f(x)}" y1="${R.line}" x2="${f(x)}" y2="${R.line + (major ? 9 : 5) * U}" stroke="${major ? PRINT : PRINT_DIM}" stroke-width="${(major ? 1.6 : 1.2) * U}"/>`;
    if (major) s += `<text x="${f(x)}" y="${R.num}" font-family="Titillium Web" font-weight="600" font-size="${f(R.numCap / 0.69)}" fill="${PRINT}" text-anchor="middle">${r / 1000}</text>`;
  }
  if (!R.step) s += `<text x="${R.x0 - 18}" y="${R.num}" font-family="Titillium Web" font-weight="600" font-size="${f(R.numCap * 0.8 / 0.69)}" letter-spacing="1" fill="${PRINT}" text-anchor="end">×1000</text>`;
  // printed shift zone from the live shift_rpm to the limiter (unlit), and the shift notch
  const zx0 = X(shift), zx1 = R.x1;
  const lit = st.stage === 'shift' || st.stage === 'limiter';
  s += `<rect x="${f(zx0)}" y="${R.line - 5 * U}" width="${f(zx1 - zx0)}" height="${10 * U}" fill="${lit ? SHIFT : ZONE_UNLIT}"/>`;
  if (lit) s += `<rect x="${f(zx0)}" y="${R.line - 9 * U}" width="${f(zx1 - zx0)}" height="${18 * U}" fill="${SHIFT}" fill-opacity="0.35" filter="url(#soft)"/>`;
  s += `<path d="M${f(zx0)},${R.line - 4 * U} l${-5 * U},${-9 * U} h${10 * U} z" fill="${lit ? SHIFT : SHIFT_MARK}"/>`;
  // rail under the line
  s += plate('rpm_' + V.name, '');
  // the 1.5 s trace: the stylus history, scrolling up, tapered and faded; colour from the stage it was written in
  const hist = [];
  for (let k = 0; k <= 45; k++) {               // 45 samples over 1.5 s
    const t = k / 45;
    let r;
    if (st.stage === 'limiter') r = t < 0.55 ? lim : lim - (t - 0.55) * 2400;
    else if (st.stage === 'shift') r = st.rpm - t * 1100 + Math.sin(t * 9) * 40;
    else if (st.stage === 'buildup') r = st.rpm - t * 1500;
    else if (st.from) r = t < 0.06 ? st.rpm + (st.from - st.rpm) * t / 0.06 : st.from - (t - 0.06) * 1900;
    else if (st.speed === 0) r = st.rpm;
    else r = st.rpm + Math.sin(t * 7 + 1) * 120 - t * 200;
    hist.push([X(Math.max(0, r)), R.line - t * R.trace, r]);
  }
  const stageCol = (r) => (r >= shift ? SHIFT : r >= 0.93 * shift ? WARN : r >= 0.85 * shift ? CAUTION : r >= 0.75 * shift ? GO : INK);
  for (let k = 0; k < hist.length - 1; k++) {
    const t = k / 45, [x1, y1, r] = hist[k], [x2, y2] = hist[k + 1];
    const col = st.stage === 'rest' && !st.from ? TRACE : stageCol(r) === INK ? TRACE : stageCol(r);
    const a = (st.stage === 'rest' ? 0.55 : 0.9) * (1 - t) ** 1.4;
    s += `<line x1="${f(x1)}" y1="${f(y1)}" x2="${f(x2)}" y2="${f(y2)}" stroke="${col}" stroke-opacity="${a.toFixed(3)}" stroke-width="${((4.6 * (1 - t) + 0.7) * U).toFixed(2)}" stroke-linecap="round"/>`;
  }
  // the end stop at limiter_rpm, beside the gear: a steel block with a lens face (<= 42 px). Only it strobes (10 Hz).
  const sx = R.x1 + 4, sh = R.stopH;
  const strobeOn = st.stage === 'limiter' && st.strobe === 'on';
  if (st.stage === 'limiter') s += plate('stop_lit_' + V.name, `style="mix-blend-mode:screen" opacity="${strobeOn ? 1 : 0.2}"`);
  // the heated stylus head (TASK "pinned emissive"): rides the rail with rpm, tip on the line. rest: cold steel;
  // build-up: the tip heats in the stage colour; from shift_rpm the head LOCKS on the shift notch and glows violet, steady
  // (spec 7); the trace keeps writing the true rpm out to the stop; at the limiter only the stop lens strobes.
  const locked = st.stage === 'shift' || st.stage === 'limiter';
  const hx = st.stage === 'shift' ? X(shift) : X(Math.min(st.rpm, lim));   // on the limiter it has run on to the stop
  const tipCol = st.stage === 'rest' ? '#3A3D42' : st.stage === 'buildup' ? stageCol(st.rpm) : SHIFT;
  // the stylus sprite: the nearest of the poses rendered along the rail (its own parallax), moved to the value
  const n = Object.keys(JOBS).filter((q) => q.startsWith(`stylus_${V.name}_`)).length, u = (hx - R.x0) / (R.x1 - R.x0) * (n - 1), i = Math.round(u);
  const xi = R.x0 + (R.x1 - R.x0) * i / (n - 1);
  if (locked) s += `<ellipse cx="${f(hx)}" cy="${R.line}" rx="${20 * U}" ry="${26 * Math.min(U, 1.3)}" fill="${SHIFT}" fill-opacity="0.45" filter="url(#glow)"/>`;
  else if (st.stage !== 'rest') s += `<circle cx="${f(hx)}" cy="${R.line}" r="${8 * U}" fill="${tipCol}" fill-opacity="0.5" filter="url(#soft)"/>`;
  s += plate(`stylus_${V.name}_${i}`, '', hx - xi);
  if (locked) s += plate('head_lit_' + V.name, 'style="mix-blend-mode:screen" filter="url(#violet)"', hx - (R.x0 + (R.x1 - R.x0) * 0.5));
  else if (st.stage !== 'rest') s += `<circle cx="${f(hx)}" cy="${R.line}" r="${4.2 * U}" fill="${tipCol}"/>`;
  return s;
}

function readouts(V, st) {
  let s = '';
  const G = V.gear, S = V.speed, lit = st.stage === 'shift' || st.stage === 'limiter';
  // gear: Saira Condensed 800 with the black keyline; at the shift a steady violet keyline (RL20), limiter: HeroGear 2 Hz pulse (on-phase drawn)
  const gfs = G.cap / 0.70, gx = String(st.gear).length > 1 ? G.x + G.wide : G.x;
  if (lit) s += `<text x="${gx}" y="${G.base}" font-family="Saira Condensed" font-weight="800" font-size="${f(gfs)}" fill="${SHIFT}" fill-opacity="0.55" text-anchor="middle" filter="url(#glow)">${st.gear}</text>`;
  s += `<text x="${gx}" y="${G.base}" font-family="Saira Condensed" font-weight="800" font-size="${f(gfs)}" fill="${lit ? '#E9E6FF' : INK}" stroke="${lit ? SHIFT : '#000'}" stroke-width="${lit ? 4 : 6}" paint-order="stroke" stroke-linejoin="round" text-anchor="middle">${st.gear}</text>`;
  const sfs = S.cap / 0.70, sx = V.of ? S.x : S.x + 250 * (S.cap / 112);
  s += `<text x="${sx}" y="${S.base}" font-family="Saira" font-weight="${S.weight || 300}" font-size="${f(sfs)}" fill="${INK}" stroke="#000" stroke-width="5" paint-order="stroke" text-anchor="end" style="font-variant-numeric: tabular-nums">${st.speed}</text>`;
  s += `<text x="${sx}" y="${V.unit.y}" font-family="Titillium Web" font-weight="600" font-size="${f(V.unit.cap / 0.69)}" letter-spacing="2" fill="${PRINT}" text-anchor="end">MPH</text>`;
  const lk = V.logo.w / 966;   // the wordmark fills 29..995 x 29..99 of its 1024 x 128 image
  s += `<image href="${LOGO}" x="${f(V.logo.x - 995 * lk)}" y="${f(V.logo.y - V.logo.cap - 29 * lk)}" width="${f(1024 * lk)}" height="${f(128 * lk)}" opacity="0.46"/>`;
  return s;
}

function frame(viewName, stateName) {
  const V = VIEWS[viewName], st = STATES[stateName], most = V.of ? 0.05 : 0.15, sway = Math.max(-most, Math.min(most, st.sway || 0)), P0 = proj(V, sway);
  const data = deflections(st, V);
  // the belts lie in the ground plane: a sideways step of the eye is a shear about the horizon. The plates are drawn in
  // the px of the view they were rendered for (`M`); the compact box shows the cockpit's smaller and lower.
  const mName = V.of || viewName, M = VIEWS[mName], k = sway / M.cam.h, dF = -sway * M.cam.f / M.zF, dR = -sway * M.cam.f / M.zR;
  const shear = `transform="matrix(1 0 ${(-k).toFixed(5)} 1 ${(k * M.cam.yh).toFixed(3)} 0)"`;
  const mp = (n, extra = '', dx = 0) => { const p = plate(`${n}_${mName}`, extra, dx); return V.of && p ? `<g transform="matrix(${V.s} 0 0 ${V.s} 0 ${V.dy.toFixed(3)})">${p}</g>` : p; };
  const v = st.speed / 2.23694, ramp = (x, a, b) => { const t = Math.max(0, Math.min(1, (x - a) / (b - a))); return t * t * (3 - 2 * t); };
  const grain = 1 - ramp(v, 0.3, 3), spun = ramp(v, 0.3, 1.5);        // motion.rs paper_blur
  let g = mp('belts', shear) + (grain > 0 ? mp('grain', `${shear} opacity="${grain.toFixed(2)}"`) : '');
  g += notches(V, P0, RECORD[st.rec].notch, v / 60);
  for (const w of ['RL', 'RR', 'FL', 'FR']) g += trace(V, P0, w, data, st);
  for (const w of ['RL', 'RR', 'FL', 'FR']) g += puddle(V, P0, w, data, st);
  const part = (w) => (FRONT[w] ? 'front' : 'rear') + w[1];
  const spin = (w) => (spun > 0 ? mp(`spun_${part(w)}`, `opacity="${spun.toFixed(2)}"`, FRONT[w] ? dF : dR) : '');
  // the box's own soft shadow on the paper under it (the kit draws movers' shadows)
  const shade = (w) => { const z0 = FRONT[w] ? V.zF : V.zR, q = V.cam.f / z0 / 273.333, [cx, cy] = P0(V.lanes[w] + data[w].pen, z0 + 0.02);
    return `<ellipse cx="${f(cx)}" cy="${f(cy - 3 * q)}" rx="${f(19 * q)}" ry="${f(6 * q)}" fill="#000" fill-opacity="0.55" filter="url(#soft)"/>`; };
  const pen3 = (w) => mp(`pen_${part(w)}_${st.lift || (data[w].v[0].k === 'air' ? 2 : 0)}`, '', M.cam.f * data[w].pen / (FRONT[w] ? M.zF : M.zR) + (FRONT[w] ? dF : dR));
  for (const [row, d, L, R] of [['rear', dR, 'RL', 'RR'], ['front', dF, 'FL', 'FR']])
    g += shade(L) + shade(R) + mp(`row_${row}`, '', d) + spin(L) + spin(R) + pen3(L) + pen3(R);
  g += wheelLabels(V, P0);
  const top = rpmStrip(V, st) + readouts(V, st);
  const [ax, ay] = V.anchor;
  const defs = `<defs>
    <filter id="soot" x="0" y="0" width="1" height="1"><feTurbulence type="fractalNoise" baseFrequency="0.9" numOctaves="3" seed="7"/><feColorMatrix values="0 0 0 0 1  0 0 0 0 1  0 0 0 0 1  0.33 0.33 0.33 0 0"/><feComposite in2="SourceGraphic" operator="in"/></filter>
    <filter id="violet"><feColorMatrix values="0.592 0 0 0 0  0 0.553 0 0 0  0 0 1 0 0  0 0 0 1 0"/></filter>
    <filter id="glow" x="-100%" y="-100%" width="300%" height="300%"><feGaussianBlur stdDeviation="9"/></filter>
    <filter id="soft" x="-50%" y="-50%" width="200%" height="200%"><feGaussianBlur stdDeviation="3.5"/></filter>
    <linearGradient id="steelV" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="${STEEL[2]}"/><stop offset="0.35" stop-color="${STEEL[1]}"/><stop offset="1" stop-color="${STEEL[0]}"/></linearGradient>
    <linearGradient id="drumV" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#3E4248"/><stop offset="0.3" stop-color="${STEEL[2]}"/><stop offset="0.55" stop-color="${STEEL[1]}"/><stop offset="1" stop-color="#08090A"/></linearGradient>
    <linearGradient id="steelH" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="${STEEL[2]}"/><stop offset="1" stop-color="${STEEL[0]}"/></linearGradient>
  </defs>`;
  // BOX_SCALE: the binnacle box alone, drawn at the size a car gives it (the kit draws at that size too)
  const [W, H, place] = BOX ? [Math.round(1200 * BOX), Math.round(540 * BOX), `translate(${600 * BOX} ${270 * BOX}) scale(${BOX})`] : [3840, 2160, `translate(${ax} ${ay})`];
  const svg = `<svg xmlns="http://www.w3.org/2000/svg" width="${W}" height="${H}" viewBox="0 0 ${W} ${H}">${defs}<rect width="${W}" height="${H}" fill="#000"/><g transform="${place}">${g}${top}</g></svg>`;
  const css = `@font-face{font-family:'Saira Condensed';font-weight:800;src:url('${REPO}saira-condensed/SairaCondensed-ExtraBold.ttf')}
@font-face{font-family:'Saira';font-weight:100 900;src:url('${REPO}saira/Saira%5Bwdth,wght%5D.ttf')}
@font-face{font-family:'Titillium Web';font-weight:600;src:url('${REPO}titillium-web/TitilliumWeb-SemiBold.ttf')}
@font-face{font-family:'Titillium Web';font-weight:700;src:url('${REPO}titillium-web/TitilliumWeb-Bold.ttf')}
html,body{margin:0;background:#000}`;
  const name = `${viewName}_${stateName}`;
  writeFileSync(`${OUT}/${name}.html`, `<!doctype html><html><head><meta charset="utf-8"><style>${css}</style></head><body>${svg}</body></html>`);
  writeFileSync(`${OUT}/${name}.svg`, svg);
}

for (const v of Object.keys(VIEWS)) if (!BOX || v === 'compact') if (JOBS['belts_' + (VIEWS[v].of || v)]) for (const s of Object.keys(STATES)) if (!ONLY.length || ONLY.some((o) => s.startsWith(o))) frame(v, s);
console.log('ok');
