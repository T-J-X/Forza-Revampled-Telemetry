// TreadSeismograph board R2 generator (scratch tool on the FH6 drive, not a repo file).
// Usage: node ts_board_r2.mjs <outdir>  -> one 3840x2160 HTML per state and view, dash at its true 4K anchor.
// R2 answers the R1 review (D:\FH6\dashes\tread_seismograph\boards\R1_review_orch-reviewers\FINDINGS.md)
// and REV-LIMITER-SPEC section 7 (drop the pod row; shift_rpm marked on the scale; the stylus head locks and glows).
import { writeFileSync, mkdirSync } from 'node:fs';
const OUT = process.argv[2];
mkdirSync(OUT, { recursive: true });
const REPO = 'file:///C:/Users/Terry/Documents/FOV%20and%20Dash%20digtal%20clusters/assets/fonts/';
const f = (n) => (+n).toFixed(1);

// ---- tokens (data/design_tokens.json, adasHud + fixed roles) ----
const INK = '#F4F7FB', SHIFT = '#978DFC', GO = '#2BE37A', CAUTION = '#FFB020', WARN = '#FF2D3A';
const PRINT = '#767676';        // static print, relative luminance 0.181 (4.6:1 on black, under the 0.20 cap)
const PRINT_DIM = '#4A4A4A';    // static minor ticks 0.068
const SHIFT_MARK = '#5F5A8E';   // static shift-point notch ~0.11
const ZONE_UNLIT = '#3A1418';   // printed shift zone, unlit ~0.009
const PAPER = '#121214';        // smoked paper ~0.006, grain +-3%
const EDGE = '#2C2E33';         // cut paper edge ~0.027
const STEEL = ['#1A1C1F', '#2E3236', '#5C6168']; // pen bridge steel: dark, mid, sheen (max ~0.11)

// ---- views: camera looks back over the car, drawn as a mirror (FL on the left) ----
const VIEWS = {
  cockpit: {
    anchor: [1920, 1835], env: [-720, -320, 720, 240],
    cam: { yh: -122, f: 820, h: 1.2 }, zF: 3.0, zR: 5.6, lanes: { FL: -2.0, RL: -0.9, RR: 0.9, FR: 2.0 },
    halfW: 0.22, clip: 40 / 820 * 3.0,           // 40 px at the newest front bin
    gear: { x: 0, base: -140, cap: 170 }, speed: { x: 330, base: -150, cap: 112 }, unit: { y: -112, cap: 18 },
    rpm: { x0: -612, x1: -96, line: -206, rail: -188, num: -156, numCap: 18, trace: 72, stopH: 40 },
    logo: { x: 704, y: -292, cap: 16 }, label: 18,
  },
  hood: {
    anchor: [1920, 1760], env: [-880, -220, 880, 180],
    cam: { yh: -112, f: 900, h: 0.9 }, zF: 2.89, zR: 5.49, lanes: { FL: -2.0, RL: -0.9, RR: 0.9, FR: 2.0 },
    halfW: 0.22, clip: 32 / 900 * 2.89,
    gear: { x: 0, base: -120, cap: 94 }, speed: { x: 300, base: -124, cap: 80 }, unit: { y: -96, cap: 15 },
    rpm: { x0: -760, x1: -78, line: -164, rail: -150, num: -126, numCap: 16, trace: 40, stopH: 32 },
    logo: { x: 864, y: -196, cap: 14 }, label: 16,
  },
};
const WHEELS = ['FL', 'RL', 'RR', 'FR'];
const FRONT = { FL: true, FR: true, RL: false, RR: false };
const BINS = 256, BIN = 0.5;

// ---- deterministic noise for the road record ----
function rng(seed) { let s = seed >>> 0; return () => ((s = (s * 1664525 + 1013904223) >>> 0) / 4294967296); }
function valueNoise(seed, n, step) { const r = rng(seed); const k = []; for (let i = 0; i <= n / step + 2; i++) k.push(r() * 2 - 1);
  return (i) => { const t = i / step, a = Math.floor(t), u = t - a, w = u * u * (3 - 2 * u); return k[a] * (1 - w) + k[a + 1] * w; }; }
// one side's road: the rear wheel reads the same road a wheelbase (2.6 m = 5.2 bins) later
function roadSide(seed) { const a = valueNoise(seed, 2000, 7), b = valueNoise(seed + 7, 2000, 2.2), c = valueNoise(seed + 13, 2000, 1);
  const e = valueNoise(seed + 19, 2000, 0.5);
  return (i) => 0.24 * a(i) + 0.2 * b(i) + 0.26 * c(i) + 0.3 * e(i); }

// ---- the five states (+ limiter off-phase, + lateral-G parallax pair) ----
const CAR = { name: 'PORSCHE', shift: 8650, limiter: 9000 };   // 3667, 2021 911 GT3 (review default car)
const STATES = {
  A_rest_puddle:     { rpm: 3900, gear: 4, speed: 92,  stage: 'rest',    amp: 0.75, puddle: { wheels: ['RR', 'FR'], d0: 2.5, d1: 8.5 }, lifts: [21, 60, 103], sway: 0 },
  B_buildup_kerb:    { rpm: 7900, gear: 3, speed: 71,  stage: 'buildup', amp: 0.8, kerb: { wheels: ['FL', 'RL'], d0: 1.5, d1: 11 }, lifts: [38, 77], sway: -0.10 },
  C_shift_wheelspin: { rpm: 8700, gear: 2, speed: 58,  stage: 'shift',   amp: 0.85, spin: { wheels: ['RL', 'RR'], d0: 0, d1: 17 }, lifts: [44, 90], sway: 0.06 },
  D_limiter_airborne:{ rpm: 9000, gear: 4, speed: 129, stage: 'limiter', amp: 0.8, air: { d0: 3.5, d1: 8 }, lifts: [30, 66, 112], sway: 0, strobe: 'on' },
  D2_limiter_offphase:{ rpm: 9000, gear: 4, speed: 129, stage: 'limiter', amp: 0.8, air: { d0: 3.5, d1: 8 }, lifts: [30, 66, 112], sway: 0, strobe: 'off' },
  E_brake_lockup:    { rpm: 4300, gear: 3, speed: 64,  stage: 'rest',    amp: 0.85, lock: { wheels: ['FL', 'FR'], d0: 0, d1: 14 }, kerb: { wheels: ['FR'], d0: 30, d1: 36 }, lifts: [52, 95], sway: 0.12 },
  P1_parallax_left:  { rpm: 5200, gear: 4, speed: 88,  stage: 'rest',    amp: 0.75, lifts: [21, 60, 103], sway: -0.15 },
  P2_parallax_right: { rpm: 5200, gear: 4, speed: 88,  stage: 'rest',    amp: 0.75, lifts: [21, 60, 103], sway: 0.15 },
};

function deflections(st, V) {
  const out = {};
  const side = { L: roadSide(11), R: roadSide(29) };
  for (const w of WHEELS) {
    const s = side[w[1]], lag = FRONT[w] ? 0 : 5.2, dd = [], kind = [];
    for (let i = 0; i < BINS; i++) {
      const d = i * BIN;
      let v = st.amp * V.clip * (0.62 * s(i + lag) + 0.38 * Math.sign(s(i + lag + 0.5)) * Math.pow(Math.abs(s(i * 3.1 + lag)), 3) * 2.2);  // road noise with sharp bumps, inside the clip at cruise
      let k = 'ink';
      if (st.kerb && st.kerb.wheels.includes(w) && d >= st.kerb.d0 && d <= st.kerb.d1) {
        // abrupt onset at the oldest end (d1), taper toward the newest (B8); one tooth per bin; clipped (off-scale)
        const t = (st.kerb.d1 - d) / (st.kerb.d1 - st.kerb.d0);
        v = (i % 2 ? 1 : -1) * V.clip * 1.6 * Math.exp(-2.2 * t); k = 'kerb';
      }
      if (st.spin && st.spin.wheels.includes(w) && d >= st.spin.d0 && d <= st.spin.d1) k = 'spin';
      if (st.lock && st.lock.wheels.includes(w) && d >= st.lock.d0 && d <= st.lock.d1) k = 'lock';
      if (st.air && d >= st.air.d0 && d <= st.air.d1) k = 'air';
      if (st.lifts && st.lifts.some((L) => Math.abs(d - L) < 0.26)) k = 'lift';
      dd.push(Math.max(-V.clip, Math.min(V.clip, v))); kind.push(k);
    }
    out[w] = { dd, kind };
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

function trace(V, P, w, data, st) {
  const z0 = FRONT[w] ? V.zF : V.zR, X = V.lanes[w];
  const { dd, kind } = data[w];
  let s = '';
  const pts = dd.map((v, i) => P(X + v, z0 + i * BIN));
  // spin: the pen smears into a caution band (the 1889 Potsdam band), width from the slip ratio
  if (st.spin && st.spin.wheels.includes(w)) {
    const L = [], R = [];
    for (let i = 0; i < BINS; i++) if (kind[i] === 'spin') {
      const d = i * BIN, wdt = V.clip * (0.95 - 0.5 * (d - st.spin.d0) / (st.spin.d1 - st.spin.d0));
      L.push(P(X + dd[i] - wdt, z0 + d)); R.unshift(P(X + dd[i] + wdt, z0 + d));
    }
    s += `<polygon points="${[...L, ...R].map((p) => f(p[0]) + ',' + f(p[1])).join(' ')}" fill="${CAUTION}" fill-opacity="0.34"/>`;
    s += `<polyline points="${L.map((p) => f(p[0]) + ',' + f(p[1])).join(' ')}" fill="none" stroke="${CAUTION}" stroke-opacity="0.75" stroke-width="1.6"/>`;
    s += `<polyline points="${R.slice().reverse().map((p) => f(p[0]) + ',' + f(p[1])).join(' ')}" fill="none" stroke="${CAUTION}" stroke-opacity="0.75" stroke-width="1.6"/>`;
  }
  for (let i = 0; i < BINS - 1; i++) {
    const k = kind[i], d = i * BIN;
    if (k === 'lift' || k === 'air') continue;                          // pen lifted: a gap in the record
    if (k === 'lock' && i % 2 === 1) continue;                          // lock-up: the pen skips (warning dashes)
    const fade = d / 128 < 0.6 ? 1 : Math.max(0, 1 - (d / 128 - 0.6) / 0.4);
    if (fade <= 0) continue;
    const z = z0 + d, width = Math.max(0.55, 2.4 * z0 / z);
    let col = INK, a = 140 / 255;                                       // hairline, alpha <= 140
    if (k === 'kerb') { col = INK; a = 158 / 255; }                     // inkMuted, no glow
    if (k === 'lock') { col = WARN; a = 0.9; }
    if (k === 'spin') { col = '#FFE2A8'; a = 0.85; }
    const [x1, y1] = pts[i], [x2, y2] = pts[i + 1];
    const hz = Math.max(0, Math.min(1, (y1 - V.cam.yh - 8) / 70));   // horizon fade: no bright apex where the lanes meet
    if (hz <= 0) continue;
    a *= hz;
    s += `<line x1="${f(x1)}" y1="${f(y1)}" x2="${f(x2)}" y2="${f(y2)}" stroke="${col}" stroke-opacity="${(a * fade).toFixed(3)}" stroke-width="${(k === 'lock' ? width * 1.6 : width).toFixed(2)}" stroke-linecap="round"/>`;
  }
  return s;
}

// puddle: a clear water lens (n 1.333) lying across the record. Read from what it does, not from a drawn outline:
// the paper, its cut edges and the trace under it are magnified and pushed (refraction), the far half mirrors the
// studio sky (Schlick Fresnel at grazing view: R ~0.3-0.6 far, ~0.02 face-on), the near rim focuses a thin caustic.
function puddle(V, P, w, data, st) {
  if (!st.puddle || !st.puddle.wheels.includes(w)) return '';
  const z0 = FRONT[w] ? V.zF : V.zR, X = V.lanes[w];
  const d0 = st.puddle.d0, d1 = st.puddle.d1, dc = (d0 + d1) / 2, rz = (d1 - d0) / 2, rx = V.halfW * 1.3;
  const shape = (k) => { const t = (k / 96) * 2 * Math.PI, wob = 1 + 0.07 * Math.sin(3 * t + 1) + 0.04 * Math.sin(5 * t);
    return P(X + 0.03 + rx * wob * Math.cos(t), z0 + dc + rz * wob * Math.sin(t)); };
  const ell = []; for (let k = 0; k <= 96; k++) ell.push(shape(k));
  const pts = ell.map((p) => f(p[0]) + ',' + f(p[1])).join(' ');
  const id = `pd_${w}`;
  const c = P(X, z0 + dc);
  const { dd } = data[w];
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
  const iA = Math.max(0, Math.floor((d0 - 2) / BIN)), iB = Math.ceil((d1 + 2) / BIN);
  for (let i = iA; i < iB; i++) {
    const a = P(X + dd[i], z0 + i * BIN), b = P(X + dd[i + 1], z0 + (i + 1) * BIN), z = z0 + i * BIN;
    under += `<line x1="${f(a[0])}" y1="${f(a[1])}" x2="${f(b[0])}" y2="${f(b[1])}" stroke="${INK}" stroke-opacity="0.66" stroke-width="${(2.4 * z0 / z).toFixed(2)}" stroke-linecap="round"/>`;
  }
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
  const [nx, ny] = P(X + data[w].dd[0], z0);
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
  for (const w of WHEELS) {
    const z0 = FRONT[w] ? V.zF : V.zR, [x, y] = P(V.lanes[w], z0);
    const dx = FRONT[w] ? (V.lanes[w] < 0 ? -1 : 1) * (V.halfW * V.cam.f / z0 + 14) : (V.lanes[w] < 0 ? -1 : 1) * (V.halfW * V.cam.f / z0 + 12);
    const anchor = V.lanes[w] < 0 ? 'end' : 'start';
    s += `<text x="${f(x + dx)}" y="${f(y + 2)}" font-family="Titillium Web" font-weight="600" font-size="${f(V.label / 0.69)}" letter-spacing="1.5" fill="${PRINT}" text-anchor="${anchor}">${w}</text>`;
  }
  return s;
}

// rpm drum strip: a short 1.5 s trace scrolling up from a heated stylus riding a rail to the live limiter stop beside the gear
function rpmStrip(V, st, frameT) {
  const R = V.rpm, lim = CAR.limiter, shift = CAR.shift;
  const X = (r) => R.x0 + (R.x1 - R.x0) * Math.min(1, r / lim);
  let s = '';
  // unlit print: the scale is 0..limiter_rpm of the live car (RL15: the stop is limiter_rpm, not a rounded end)
  s += `<line x1="${R.x0}" y1="${R.line}" x2="${R.x1}" y2="${R.line}" stroke="${PRINT_DIM}" stroke-width="1.5"/>`;
  for (let r = 0; r <= lim; r += 500) {
    const major = r % 1000 === 0, x = X(r);
    s += `<line x1="${f(x)}" y1="${R.line}" x2="${f(x)}" y2="${R.line + (major ? 9 : 5)}" stroke="${major ? PRINT : PRINT_DIM}" stroke-width="${major ? 1.6 : 1.2}"/>`;
    if (major) s += `<text x="${f(x)}" y="${R.num}" font-family="Titillium Web" font-weight="600" font-size="${f(R.numCap / 0.69)}" fill="${PRINT}" text-anchor="middle">${r / 1000}</text>`;
  }
  s += `<text x="${R.x0 - 18}" y="${R.num}" font-family="Titillium Web" font-weight="600" font-size="${f(R.numCap * 0.8 / 0.69)}" letter-spacing="1" fill="${PRINT}" text-anchor="end">×1000</text>`;
  // printed shift zone from the live shift_rpm to the limiter (unlit), and the shift notch
  const zx0 = X(shift), zx1 = R.x1;
  const lit = st.stage === 'shift' || st.stage === 'limiter';
  s += `<rect x="${f(zx0)}" y="${R.line - 5}" width="${f(zx1 - zx0)}" height="10" fill="${lit ? SHIFT : ZONE_UNLIT}"/>`;
  if (lit) s += `<rect x="${f(zx0)}" y="${R.line - 9}" width="${f(zx1 - zx0)}" height="18" fill="${SHIFT}" fill-opacity="0.35" filter="url(#soft)"/>`;
  s += `<path d="M${f(zx0)},${R.line - 4} l-5,-9 h10 z" fill="${lit ? SHIFT : SHIFT_MARK}"/>`;
  // rail under the line
  s += `<line x1="${R.x0}" y1="${R.rail}" x2="${R.x1}" y2="${R.rail}" stroke="url(#steelH)" stroke-width="3"/>`;
  // the 1.5 s trace: the stylus history, scrolling up, tapered and faded; colour from the stage it was written in
  const hist = [];
  for (let k = 0; k <= 45; k++) {               // 45 samples over 1.5 s
    const t = k / 45;
    let r;
    if (st.stage === 'limiter') r = t < 0.55 ? lim : lim - (t - 0.55) * 2400;
    else if (st.stage === 'shift') r = st.rpm - t * 1100 + Math.sin(t * 9) * 40;
    else if (st.stage === 'buildup') r = st.rpm - t * 1500;
    else r = st.rpm + Math.sin(t * 7 + 1) * 120 - t * 200;
    hist.push([X(Math.max(0, r)), R.line - t * R.trace, r]);
  }
  const stageCol = (r) => (r >= shift ? SHIFT : r >= 0.93 * shift ? WARN : r >= 0.85 * shift ? CAUTION : r >= 0.75 * shift ? GO : INK);
  for (let k = 0; k < hist.length - 1; k++) {
    const t = k / 45, [x1, y1, r] = hist[k], [x2, y2] = hist[k + 1];
    const col = st.stage === 'rest' ? INK : stageCol(r);
    const a = (st.stage === 'rest' ? 0.55 : 0.9) * (1 - t) ** 1.4;
    s += `<line x1="${f(x1)}" y1="${f(y1)}" x2="${f(x2)}" y2="${f(y2)}" stroke="${col}" stroke-opacity="${a.toFixed(3)}" stroke-width="${(4.6 * (1 - t) + 0.7).toFixed(2)}" stroke-linecap="round"/>`;
  }
  // the end stop at limiter_rpm, beside the gear: a steel block with a lens face (<= 42 px). Only it strobes (10 Hz).
  const sx = R.x1 + 4, sh = R.stopH;
  s += `<rect x="${f(sx)}" y="${f(R.line - sh / 2)}" width="12" height="${sh}" rx="2" fill="url(#steelV)"/>`;
  const strobeOn = st.stage === 'limiter' && st.strobe === 'on';
  if (strobeOn) {
    s += `<rect x="${f(sx + 2)}" y="${f(R.line - sh / 2 + 3)}" width="8" height="${sh - 6}" rx="2" fill="#FFF6F0"/>`;
  } else {
    s += `<rect x="${f(sx + 2)}" y="${f(R.line - sh / 2 + 3)}" width="8" height="${sh - 6}" rx="2" fill="${st.stage === 'limiter' ? '#6E66B8' : '#202226'}"/>`;
  }
  // the heated stylus head (TASK "pinned emissive"): rides the rail with rpm, tip on the line. rest: cold steel;
  // build-up: the tip heats in the stage colour; from shift_rpm the head LOCKS on the shift notch and glows violet, steady
  // (spec 7); the trace keeps writing the true rpm out to the stop; at the limiter only the stop lens strobes.
  const locked = st.stage === 'shift' || st.stage === 'limiter';
  const hx = locked ? X(shift) : X(Math.min(st.rpm, lim));
  const tipCol = st.stage === 'rest' ? '#3A3D42' : st.stage === 'buildup' ? stageCol(st.rpm) : SHIFT;
  s += `<path d="M${f(hx - 10)},${R.rail + 11} h20 l-3,-15 h-14 z" fill="url(#steelV)"/>`;
  s += `<line x1="${f(hx)}" y1="${R.rail - 4}" x2="${f(hx)}" y2="${R.line + 1}" stroke="${STEEL[2]}" stroke-width="2.6" stroke-linecap="round"/>`;
  if (locked) {
    s += `<ellipse cx="${f(hx)}" cy="${R.line}" rx="20" ry="26" fill="${SHIFT}" fill-opacity="0.45" filter="url(#glow)"/>`;
    s += `<rect x="${f(hx - 8)}" y="${R.line - 15}" width="16" height="30" rx="8" fill="${SHIFT}"/>`;
    s += `<rect x="${f(hx - 4)}" y="${R.line - 11}" width="8" height="22" rx="4" fill="#E6E2FF"/>`;
  } else {
    if (st.stage !== 'rest') s += `<circle cx="${f(hx)}" cy="${R.line}" r="8" fill="${tipCol}" fill-opacity="0.5" filter="url(#soft)"/>`;
    s += `<circle cx="${f(hx)}" cy="${R.line}" r="${st.stage === 'rest' ? 3.2 : 4.2}" fill="${tipCol}"/>`;
  }
  return s;
}

function readouts(V, st) {
  let s = '';
  const G = V.gear, S = V.speed, lit = st.stage === 'shift' || st.stage === 'limiter';
  // gear: Saira Condensed 800 with the black keyline; at the shift a steady violet keyline (RL20), limiter: HeroGear 2 Hz pulse (on-phase drawn)
  const gfs = G.cap / 0.70;
  if (lit) s += `<text x="${G.x}" y="${G.base}" font-family="Saira Condensed" font-weight="800" font-size="${f(gfs)}" fill="${SHIFT}" fill-opacity="0.55" text-anchor="middle" filter="url(#glow)">${st.gear}</text>`;
  s += `<text x="${G.x}" y="${G.base}" font-family="Saira Condensed" font-weight="800" font-size="${f(gfs)}" fill="${lit ? '#E9E6FF' : INK}" stroke="${lit ? SHIFT : '#000'}" stroke-width="${lit ? 4 : 6}" paint-order="stroke" stroke-linejoin="round" text-anchor="middle">${st.gear}</text>`;
  const sfs = S.cap / 0.70;
  s += `<text x="${S.x + 250 * (S.cap / 112)}" y="${S.base}" font-family="Saira" font-weight="300" font-size="${f(sfs)}" fill="${INK}" stroke="#000" stroke-width="5" paint-order="stroke" text-anchor="end" style="font-variant-numeric: tabular-nums">${st.speed}</text>`;
  s += `<text x="${S.x + 250 * (S.cap / 112)}" y="${V.unit.y}" font-family="Titillium Web" font-weight="600" font-size="${f(V.unit.cap / 0.69)}" letter-spacing="2" fill="${PRINT}" text-anchor="end">MPH</text>`;
  s += `<text x="${V.logo.x}" y="${V.logo.y}" font-family="Titillium Web" font-weight="700" font-size="${f(V.logo.cap / 0.69)}" letter-spacing="5" fill="${PRINT}" text-anchor="end">${CAR.name}</text>`;
  return s;
}

function frame(viewName, stateName) {
  const V = VIEWS[viewName], st = STATES[stateName], P0 = proj(V, st.sway || 0);
  const data = deflections(st, V);
  let g = '';
  for (const w of ['RL', 'RR', 'FL', 'FR']) g += paperStrip(V, P0, w);
  for (const w of ['RL', 'RR', 'FL', 'FR']) g += trace(V, P0, w, data, st);
  for (const w of ['RL', 'RR', 'FL', 'FR']) g += puddle(V, P0, w, data, st);
  for (const w of ['RL', 'RR', 'FL', 'FR']) g += drum(V, P0, w);
  g += bridge(V, P0);
  for (const w of ['RL', 'RR', 'FL', 'FR']) g += pen(V, P0, w, data, st);
  g += wheelLabels(V, P0);
  const top = rpmStrip(V, st) + readouts(V, st);
  const [ax, ay] = V.anchor;
  const defs = `<defs>
    <filter id="soot" x="0" y="0" width="1" height="1"><feTurbulence type="fractalNoise" baseFrequency="0.9" numOctaves="3" seed="7"/><feColorMatrix values="0 0 0 0 1  0 0 0 0 1  0 0 0 0 1  0.33 0.33 0.33 0 0"/><feComposite in2="SourceGraphic" operator="in"/></filter>
    <filter id="glow" x="-100%" y="-100%" width="300%" height="300%"><feGaussianBlur stdDeviation="9"/></filter>
    <filter id="soft" x="-50%" y="-50%" width="200%" height="200%"><feGaussianBlur stdDeviation="3.5"/></filter>
    <linearGradient id="steelV" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="${STEEL[2]}"/><stop offset="0.35" stop-color="${STEEL[1]}"/><stop offset="1" stop-color="${STEEL[0]}"/></linearGradient>
    <linearGradient id="drumV" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#3E4248"/><stop offset="0.3" stop-color="${STEEL[2]}"/><stop offset="0.55" stop-color="${STEEL[1]}"/><stop offset="1" stop-color="#08090A"/></linearGradient>
    <linearGradient id="steelH" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="${STEEL[2]}"/><stop offset="1" stop-color="${STEEL[0]}"/></linearGradient>
  </defs>`;
  const svg = `<svg xmlns="http://www.w3.org/2000/svg" width="3840" height="2160" viewBox="0 0 3840 2160">${defs}<rect width="3840" height="2160" fill="#000"/><g transform="translate(${ax} ${ay})">${g}${top}</g></svg>`;
  const css = `@font-face{font-family:'Saira Condensed';font-weight:800;src:url('${REPO}saira-condensed/SairaCondensed-ExtraBold.ttf')}
@font-face{font-family:'Saira';font-weight:100 900;src:url('${REPO}saira/Saira%5Bwdth,wght%5D.ttf')}
@font-face{font-family:'Titillium Web';font-weight:600;src:url('${REPO}titillium-web/TitilliumWeb-SemiBold.ttf')}
@font-face{font-family:'Titillium Web';font-weight:700;src:url('${REPO}titillium-web/TitilliumWeb-Bold.ttf')}
html,body{margin:0;background:#000}`;
  const name = `${viewName}_${stateName}`;
  writeFileSync(`${OUT}/${name}.html`, `<!doctype html><html><head><meta charset="utf-8"><style>${css}</style></head><body>${svg}</body></html>`);
  writeFileSync(`${OUT}/${name}.svg`, svg);
}

for (const v of Object.keys(VIEWS)) for (const s of Object.keys(STATES)) frame(v, s);
// RL15/RL16 proof: the scale at eight limiters, drawn on one page
{
  const V = VIEWS.cockpit; let g = ''; const lims = [[4500, 4300], [7000, 6800], [7050, 6850], [8700, 8450], [9500, 9200], [12000, 11600], [18000, 17400], [20500, 19800]];
  lims.forEach(([lim, sh], i) => {
    const R = { ...V.rpm, line: 120 + i * 110, rail: 138 + i * 110, num: 170 + i * 110 }, X = (r) => R.x0 + (R.x1 - R.x0) * r / lim;
    const step = lim > 15000 ? 4000 : lim > 10000 ? 2000 : 1000;
    g += `<text x="${R.x0 - 130}" y="${R.line + 6}" font-family="Titillium Web" font-weight="600" font-size="24" fill="${PRINT}">${lim}</text>`;
    g += `<line x1="${R.x0}" y1="${R.line}" x2="${R.x1}" y2="${R.line}" stroke="${PRINT_DIM}" stroke-width="1.5"/>`;
    for (let r = 0; r <= lim; r += step / 2) { const major = r % step === 0, x = X(r);
      g += `<line x1="${f(x)}" y1="${R.line}" x2="${f(x)}" y2="${R.line + (major ? 9 : 5)}" stroke="${major ? PRINT : PRINT_DIM}" stroke-width="1.4"/>`;
      if (major && R.x1 - x > 22) g += `<text x="${f(x)}" y="${R.num}" font-family="Titillium Web" font-weight="600" font-size="26" fill="${PRINT}" text-anchor="middle">${r / 1000}</text>`; }
    g += `<rect x="${f(X(sh))}" y="${R.line - 4}" width="${f(R.x1 - X(sh))}" height="8" fill="${ZONE_UNLIT}"/><path d="M${f(X(sh))},${R.line - 4} l-5,-9 h10 z" fill="${SHIFT_MARK}"/>`;
    g += `<rect x="${R.x1 + 4}" y="${R.line - 20}" width="12" height="40" rx="2" fill="url(#steelV)"/>`;
  });
  const svg = `<svg xmlns="http://www.w3.org/2000/svg" width="1400" height="1040" viewBox="0 0 1400 1040"><defs><linearGradient id="steelV" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="${STEEL[2]}"/><stop offset="1" stop-color="${STEEL[0]}"/></linearGradient></defs><rect width="1400" height="1040" fill="#000"/><g transform="translate(780 0)">${g}</g></svg>`;
  writeFileSync(`${OUT}/rl15_limiters.html`, `<!doctype html><html><head><meta charset="utf-8"><style>@font-face{font-family:'Titillium Web';font-weight:600;src:url('${REPO}titillium-web/TitilliumWeb-SemiBold.ttf')}html,body{margin:0;background:#000}</style></head><body>${svg}</body></html>`);
}
console.log('ok');
