// GeodesicWell board R2 generator: full 3840x2160 SVG frames, cockpit and hood.
// Scratch tool (not in the repo). Usage: node gen.js OUTDIR
const fs = require('fs');
const path = require('path');
const OUT = process.argv[2] || 'out';
fs.mkdirSync(OUT, { recursive: true });

const LOGO = fs.readFileSync(process.argv[3] || 'porsche.svg').toString('base64');

// ---------- palette (tokens) ----------
const INK = '#F4F7FB';
const PRIMARY = '#3D8BFF';
const ACCENT = '#9FD0FF';
const SHIFT = '#8A6CFF';
const CAUTION = '#FFB020';
const WARN = '#FF2D3A';

// ---------- views ----------
// Level-horizon pinhole over the floor (floor units u). y = H + f*(h - height)/Z, x = 1920 + f*X/Z.
const VIEWS = {
  cockpit: {
    anchor: [1920, 1835], env: [-720, -320, 1440, 560],
    H: 1470, f: 835, h: 500, Zc: 1420, s: 330,
    gearCap: 176, gearY: 1722, speedCap: 84, speedY: 2040, ball: 26, jewel: [32, 20],
    reach: 1500, dissolve: 100, cell: 36, metricDx: 330,
  },
  hood: {
    anchor: [1920, 1760], env: [-880, -220, 1760, 400],
    H: 1540, f: 980, h: 240, Zc: 1560, s: 360,
    gearCap: 150, gearY: 1690, speedCap: 84, speedY: 1906, ball: 20, jewel: [30, 16],
    reach: 1500, dissolve: 90, cell: 36, metricDx: 360,
  },
};

function cam(v) {
  return (X, Y, Z) => [1920 + (v.f * X) / Z, v.H + (v.f * (v.h - Y)) / Z];
}

// Surface: z = -D exp(-rho^2 / (2 s^2)), centre (wx, wz) relative to the puck plan point (0, Zc).
function height(st, v, X, Z) {
  const dx = X - st.wx, dz = Z - (v.Zc + st.wz);
  return -st.D * Math.exp(-(dx * dx + dz * dz) / (2 * v.s * v.s));
}

const f2 = (n) => (Math.round(n * 10) / 10).toString();

function pts(arr) {
  return arr.map((p) => f2(p[0]) + ',' + f2(p[1])).join(' ');
}

// ---------- states ----------
// rpm on the review car: idle 900, limiter 9000 (EngineMaxRpm), shift 97% = 8730, on_limiter in at 0.985 x 9000 = 8865.
const IDLE = 900, LIM = 9000, SHIFT_RPM = 8730, ONLIM = 8865, STAGE1 = 0.85 * SHIFT_RPM;
function revFrac(rpm) { return Math.max(0, Math.min(1, (rpm - IDLE) / (LIM - IDLE))); }

// D: resting dent from the ball's weight (1 g vertical) plus |G| horizontal, capped.
function well(v, glat, glong) {
  const k = v.s / 150; // the research's well scaled to s
  const mag = Math.min(1.65, Math.hypot(glat, glong));
  const D = Math.min(64 * k, 48 * k + 16 * k * mag);
  // felt force = -a: braking (glong<0) slides the well ahead (+Z); right turn felt left (glat>0 -> well to -X).
  const sc = 0.5 * v.s; // half a sigma per g
  const g = Math.min(1, 1.65 / Math.max(1e-6, Math.hypot(glat, glong)));
  return { D, wx: -glat * sc * g, wz: -glong * sc * g };
}

const STATES = [
  { id: 'A_rest_cruise', label: 'A · cruise (rest stage)', rpm: 5200, gear: '4', mph: 118, glat: 0.18, glong: 0.08, boost: 8.4, lap: '1:42.6', flow: 0.0, beta: 1 },
  { id: 'B_buildup', label: 'B · build-up (from 0.85 x shift_rpm)', rpm: 8150, gear: '4', mph: 131, glat: 0.05, glong: 0.42, boost: 21.7, lap: '1:42.9', flow: 0.3, beta: 0 },
  { id: 'C_shift_steady', label: 'C · shift (steady, at shift_rpm)', rpm: 8760, gear: '4', mph: 136, glat: 0.05, glong: 0.40, boost: 22.0, lap: '1:42.9', flow: 0.45, beta: 0 },
  { id: 'D1_limiter_on', label: 'D1 · limiter: rim white-hot steady, jewel on-frame (10 Hz)', rpm: 8900, gear: '4', mph: 138, glat: 0.04, glong: 0.38, boost: 22.1, lap: '1:43.0', flow: 0.5, beta: 0, strobe: true },
  { id: 'D2_limiter_off', label: 'D2 · limiter: jewel off-frame', rpm: 8900, gear: '4', mph: 138, glat: 0.04, glong: 0.38, boost: 22.1, lap: '1:43.0', flow: 0.5, beta: 0, strobe: false },
  { id: 'E_braking', label: 'E · braking 1.2 g (well slides ahead)', rpm: 4300, gear: '3', mph: 74, glat: 0.0, glong: -1.2, boost: 0.0, lap: '1:43.1', flow: 0.7, beta: 0 },
  { id: 'F_grip_tear', label: 'F · grip loss: the rim tears (signature)', rpm: 7100, gear: '3', mph: 82, glat: -0.96, glong: -0.3, boost: 14.2, lap: '1:43.4', flow: 0.2, beta: 27, tear: { side: 1, len: 0.85 } },
  { id: 'G1_parallax_rest', label: 'G1 · parallax proof, t = 0 (0 g)', rpm: 6000, gear: '5', mph: 67, glat: 0, glong: 0, boost: 12.0, lap: '1:42.6', flow: 0.0, beta: 0, proof: 0 },
  { id: 'G2_parallax_1g', label: 'G2 · parallax proof, t = +1/6 s (1 g right turn)', rpm: 6000, gear: '5', mph: 67, glat: 1.0, glong: 0, boost: 12.0, lap: '1:42.6', flow: 0.0 + (30 * (1 / 6)) / 4, beta: 0, proof: 1 },
];

function stageOf(st) {
  if (st.rpm >= ONLIM) return 'limiter';
  if (st.rpm >= SHIFT_RPM) return 'shift';
  if (st.rpm >= STAGE1) return 'build';
  return 'rest';
}

// ---------- frame ----------
function frame(vname, st, opt = {}) {
  const v = VIEWS[vname];
  const P = cam(v);
  const w = well(v, st.glat, st.glong);
  const S = { ...w };
  const stage = stageOf(st);
  const [ax, ay] = v.anchor;
  const [ex, ey, ew, eh] = v.env;
  const EX = ax + ex, EY = ay + ey;
  const out = [];
  const push = (s) => out.push(s);
  const bg = opt.daylight ? '#B9BEC4' : '#000000';
  push(`<svg xmlns="http://www.w3.org/2000/svg" xmlns:xlink="http://www.w3.org/1999/xlink" width="3840" height="2160" viewBox="0 0 3840 2160">`);
  push(`<defs>
<filter id="g6" x="-50%" y="-50%" width="200%" height="200%"><feGaussianBlur stdDeviation="6"/></filter>
<filter id="g16" x="-50%" y="-50%" width="200%" height="200%"><feGaussianBlur stdDeviation="16"/></filter>
<filter id="g3" x="-50%" y="-50%" width="200%" height="200%"><feGaussianBlur stdDeviation="2.5"/></filter>
<filter id="g30" x="-80%" y="-80%" width="260%" height="260%"><feGaussianBlur stdDeviation="30"/></filter>
<radialGradient id="pool"><stop offset="0" stop-color="#000" stop-opacity="1"/><stop offset="0.55" stop-color="#000" stop-opacity="0.92"/><stop offset="1" stop-color="#000" stop-opacity="0"/></radialGradient>
<radialGradient id="ballBody" cx="0.5" cy="0.5" r="0.5">
 <stop offset="0" stop-color="#2A2F36"/><stop offset="0.62" stop-color="#14171B"/><stop offset="0.9" stop-color="#3A414A"/><stop offset="1" stop-color="#7A848F"/></radialGradient>
<linearGradient id="ballSky" x1="0" y1="0" x2="0" y2="1">
 <stop offset="0" stop-color="#DDE6F0" stop-opacity="0.85"/><stop offset="0.38" stop-color="#9AA6B3" stop-opacity="0.55"/><stop offset="0.5" stop-color="#000" stop-opacity="0"/></linearGradient>
<radialGradient id="ballShadow"><stop offset="0" stop-color="#000" stop-opacity="0.95"/><stop offset="1" stop-color="#000" stop-opacity="0"/></radialGradient>
<clipPath id="env"><rect x="${EX}" y="${EY}" width="${ew}" height="${eh}"/></clipPath>
<linearGradient id="farFade" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#fff" stop-opacity="0"/><stop offset="1" stop-color="#fff" stop-opacity="1"/></linearGradient>
<linearGradient id="sideFade" x1="0" y1="0" x2="1" y2="0"><stop offset="0" stop-color="#fff" stop-opacity="0"/><stop offset="0.1" stop-color="#fff" stop-opacity="1"/><stop offset="0.9" stop-color="#fff" stop-opacity="1"/><stop offset="1" stop-color="#fff" stop-opacity="0"/></linearGradient>
</defs>`);
  push(`<rect width="3840" height="2160" fill="${bg}"/>`);

  // ----- lattice -----
  const Zpuck = v.Zc;
  const Znear = (v.f * v.h) / (EY + eh - v.H); // near edge of the envelope
  const Zfar = Zpuck + v.reach;
  const yFar = v.H + (v.f * v.h) / Zfar;
  const cell = v.cell;
  const phase = (st.flow * cell) % cell; // world flow along +Z toward the driver
  const lat = [];
  const cup = [];
  const tear = st.tear;
  const wcX = S.wx, wcZ = v.Zc + S.wz;
  // Tear: a rift in the floor cloth, from the ring's side point on the sliding side outward.
  // Rift frame: u along the rift (0 at the ring), w across it. Half-width hw(u) tapers to 0 at Lr.
  const TW0 = tear ? 130 * tear.len : 0;
  const TLr = tear ? 1.35 * v.s * tear.len : 0;
  const tdir = tear ? [tear.side * Math.cos(-0.5), Math.sin(-0.5)] : [1, 0]; // opens toward the driver's side of the floor
  const riftFrame = (X, Z) => {
    const ox = wcX + tdir[0] * v.s, oz = wcZ + tdir[1] * v.s;
    const dx = X - ox, dz = Z - oz;
    const u = dx * tdir[0] + dz * tdir[1];
    const w = -dx * tdir[1] + dz * tdir[0];
    const hw = u < -0.35 * v.s || u > TLr ? 0 : TW0 * Math.max(0, Math.min(1, (u + 0.35 * v.s) / (0.35 * v.s))) * (1 - Math.max(0, u) / TLr);
    return { u, w, hw, ox, oz };
  };
  const inTear = (X, Z) => {
    if (!tear) return 0;
    const r = riftFrame(X, Z);
    return Math.abs(r.w) < r.hw ? 1 : 0;
  };
  // cloth retracts from the cut: points beside the rift are pushed away from it
  const retract = (X, Z) => {
    if (!tear) return [X, Z];
    const r = riftFrame(X, Z);
    if (r.hw <= 0) return [X, Z];
    const d = Math.abs(r.w) - r.hw;
    if (d < 0) return [X, Z];
    const push = 0.45 * r.hw * Math.exp(-d / 45) * Math.sign(r.w || 1);
    return [X - tdir[1] * push, Z + tdir[0] * push];
  };
  const cutEnds = [];
  const alphaAt = (Z, y) => {
    // dissolve over v.dissolve px below yFar (smoothstep)
    const t = Math.max(0, Math.min(1, (y - yFar) / v.dissolve));
    return t * t * (3 - 2 * t);
  };
  const shade = (X, Z) => {
    // far wall faces the eye: brighter; near wall faces away: dimmer (B4 crowding sells depth)
    const e = 2;
    const fz = (height(S, v, X, Z + e) - height(S, v, X, Z - e)) / (2 * e);
    return Math.max(0.45, Math.min(2.4, 1 + 5.5 * fz));
  };
  const lit = stage === 'shift' || stage === 'limiter';
  function emitLine(sample) {
    // sample: array of [X,Z]; emit segments with alpha buckets
    let cur = null;
    let curCup = null;
    const flush = () => { if (cur && cur.p.length > 1) lat.push(cur); cur = null; };
    const flushCup = () => { if (curCup && curCup.p.length > 1) cup.push(curCup); curCup = null; };
    let prevP = null, prevTorn = false;
    for (const [X0, Z0] of sample) {
      if (Z0 < Znear * 0.98 || Z0 > Zfar + 1) { flush(); flushCup(); prevP = null; continue; }
      const torn = inTear(X0, Z0);
      const [X, Z] = retract(X0, Z0);
      const Y = height(S, v, X, Z);
      const p = P(X, Y, Z);
      const a = alphaAt(Z, p[1]) * shade(X, Z);
      if (torn && !prevTorn && prevP) cutEnds.push(prevP);
      if (!torn && prevTorn) cutEnds.push(p);
      prevTorn = torn; prevP = torn ? null : p;
      if (a <= 0.02 || torn) { flush(); flushCup(); continue; }
      const bucket = Math.round(a * 8) / 8;
      if (!cur || cur.a !== bucket) { const last = cur && cur.p[cur.p.length - 1]; flush(); cur = { a: bucket, p: last ? [last] : [] }; }
      cur.p.push(p);
      const rho = Math.hypot(X - wcX, Z - wcZ);
      if (lit && rho < v.s) { if (!curCup) curCup = { p: [] }; curCup.p.push(p); } else flushCup();
    }
    flush(); flushCup();
  }
  const Xspan = 1100 * (Zfar / Znear);
  // lines of constant Z (cross lines), flowing toward the driver
  for (let k = -2; Znear + k * cell < Zfar + cell; k++) {
    const Z = Znear + k * cell + phase;
    const s = [];
    for (let X = -Xspan; X <= Xspan; X += 8) s.push([X, Z]);
    emitLine(s);
  }
  // lines of constant X (rails), rotated? keep axis-aligned to velocity (no rotation on the board)
  const xoff = st.proof ? 0 : 0;
  for (let X = -Math.ceil(Xspan / cell) * cell + xoff; X <= Xspan; X += cell) {
    const s = [];
    for (let Z = Znear * 0.98; Z <= Zfar; Z += 6) s.push([X, Z]);
    emitLine(s);
  }
  // legibility pools: the lattice parts under the ornament plane's text (a mask, never a painted blob)
  const gearSize0 = v.gearCap / 0.7, gearW0 = gearSize0 * 0.46;
  const ySide0 = v.H + (v.f * v.h) / v.Zc + 8;
  const pools = [
    [1920, v.gearY - v.gearCap * 0.5, gearW0 * 1.1, v.gearCap * 0.8],
    [1920, v.speedY - v.speedCap * 0.5, v.speedCap * 2.9, v.speedCap * 0.95],
    [1920 - v.metricDx - 140, ySide0 + 2, 230, 105],
    [1920 + v.metricDx + 140, ySide0 + 2, 230, 105],
  ];
  push(`<mask id="part" maskUnits="userSpaceOnUse" x="0" y="0" width="3840" height="2160"><rect width="3840" height="2160" fill="#fff"/>`);
  for (const [cx, cy, rx, ry] of pools) push(`<ellipse cx="${f2(cx)}" cy="${f2(cy)}" rx="${f2(rx)}" ry="${f2(ry)}" fill="url(#pool)"/>`);
  push(`</mask>`);
  push(`<g clip-path="url(#env)">`);
  push(`<g id="lattice" fill="none" stroke="${INK}" stroke-width="2" stroke-linecap="round" mask="url(#part)">`);
  for (const l of lat) push(`<polyline points="${pts(l.p)}" stroke-opacity="${Math.min(0.42, 0.14 * l.a).toFixed(3)}"/>`);
  push(`</g>`);
  if (lit) {
    push(`<g id="cupLight" fill="none" stroke="${SHIFT}" stroke-linecap="round">`);
    for (const l of cup) push(`<polyline points="${pts(l.p)}" stroke-width="3" stroke-opacity="0.62"/>`);
    push(`</g>`);
    push(`<g filter="url(#g6)" fill="none" stroke="${SHIFT}" stroke-linecap="round">`);
    for (const l of cup) push(`<polyline points="${pts(l.p)}" stroke-width="6" stroke-opacity="0.35"/>`);
    push(`</g>`);
  }

  // ----- ring at rho = s on the surface -----
  const ringPt = (th) => { // th 0 = near point (toward driver), +pi = far point; right side = +
    const X = wcX + v.s * Math.sin(th);
    const Z = wcZ - v.s * Math.cos(th);
    return P(X, height(S, v, X, Z), Z);
  };
  const ringPath = (t0, t1, n = 90) => { const a = []; for (let i = 0; i <= n; i++) a.push(ringPt(t0 + ((t1 - t0) * i) / n)); return a; };
  const tearGap = (th) => {
    if (!tear) return false;
    // gap centred on the side point of the sliding side
    const c = Math.atan2(tdir[0], -tdir[1]);
    return Math.abs(th - c) < Math.asin(Math.min(0.95, (TW0 * 1.25) / v.s));
  };
  // the groove (unlit form): always present, dim (static cap <= 0.20)
  const groove = [];
  {
    let seg = [];
    for (let i = 0; i <= 360; i++) {
      const th = -Math.PI + (2 * Math.PI * i) / 360;
      if (tearGap(th)) { if (seg.length > 1) groove.push(seg); seg = []; continue; }
      seg.push(ringPt(th));
    }
    if (seg.length > 1) groove.push(seg);
  }
  for (const g of groove) push(`<polyline points="${pts(g)}" fill="none" stroke="${INK}" stroke-opacity="0.16" stroke-width="7" stroke-linecap="round"/>`);
  for (const g of groove) push(`<polyline points="${pts(g)}" fill="none" stroke="#000" stroke-opacity="0.9" stroke-width="3" stroke-linecap="round"/>`);
  // red zone printed from the live shift_rpm to the limiter, both arms, outer lip (dim)
  const fS = revFrac(SHIFT_RPM);
  for (const sgn of [1, -1]) {
    const a = ringPath(sgn * fS * Math.PI, sgn * Math.PI, 20).map((p, i, arr) => p);
    push(`<polyline points="${pts(a)}" fill="none" stroke="${WARN}" stroke-opacity="${lit ? 0 : 0.28}" stroke-width="3"/>`);
  }
  // seats every 1000 rpm (unlit ticks), both arms
  for (let r = 1000; r <= LIM; r += 1000) {
    const fr = revFrac(r);
    for (const sgn of [1, -1]) {
      const th = sgn * fr * Math.PI;
      if (tearGap(th)) continue;
      const c = ringPt(th);
      const X = wcX + v.s * 1.07 * Math.sin(th), Z = wcZ - v.s * 1.07 * Math.cos(th);
      const o = P(X, height(S, v, X, Z), Z);
      push(`<line x1="${f2(c[0])}" y1="${f2(c[1])}" x2="${f2(o[0])}" y2="${f2(o[1])}" stroke="${INK}" stroke-opacity="${r === 1000 * Math.round(SHIFT_RPM / 1000) ? 0.3 : 0.22}" stroke-width="3" stroke-linecap="round"/>`);
    }
  }
  // limiter mark at the far point: a notch across the groove (form, unlit)
  {
    const c = ringPt(Math.PI);
    // (the limiter jewel sits here; drawn with the fill)
  }

  // fill: two arms from the near point up both sides toward the far point (behind the gear)
  const fr = revFrac(st.rpm);
  // shift: violet, steady. limiter: the rim holds white-hot, steady (the lock picture); only the jewel strobes.
  const fillCol = stage === 'limiter' ? '#F1EDFF' : lit ? SHIFT : PRIMARY;
  const arms = [];
  for (const sgn of [1, -1]) {
    const t1 = lit ? Math.PI : fr * Math.PI;
    const n = Math.max(4, Math.round(120 * (t1 / Math.PI)));
    const segs = [];
    let seg = [];
    for (let i = 0; i <= n; i++) {
      const th = sgn * (t1 * i) / n;
      if (tearGap(th)) { if (seg.length > 1) segs.push(seg); seg = []; continue; }
      seg.push({ p: ringPt(th), t: (t1 * i) / n });
    }
    if (seg.length > 1) segs.push(seg);
    arms.push(...segs);
  }
  // glow halo (wide), then core with taper 9 px near -> 5 px far
  push(`<g filter="url(#g16)">`);
  for (const a of arms) push(`<polyline points="${pts(a.map((q) => q.p))}" fill="none" stroke="${lit ? SHIFT : fillCol}" stroke-opacity="${lit ? 0.6 : 0.42}" stroke-width="${stage === 'limiter' ? 22 : 16}" stroke-linecap="round"/>`);
  push(`</g>`);
  for (const a of arms) {
    for (let i = 0; i < a.length - 1; i++) {
      const t = a[i].t / Math.PI;
      const wpx = 9 - 4 * t;
      let col = fillCol;
      if (!lit && stage === 'build') {
        // build-up: the head third runs from primary to accent (brighter) — position + brightness
        const head = fr - t;
        if (head < 0.16) col = ACCENT;
      }
      push(`<line x1="${f2(a[i].p[0])}" y1="${f2(a[i].p[1])}" x2="${f2(a[i + 1].p[0])}" y2="${f2(a[i + 1].p[1])}" stroke="${col}" stroke-width="${wpx.toFixed(1)}" stroke-linecap="round"/>`);
    }
    // white-hot core line on the lit fill
    push(`<polyline points="${pts(a.map((q) => q.p))}" fill="none" stroke="#FFFFFF" stroke-opacity="${lit ? 0.55 : 0.35}" stroke-width="2" stroke-linecap="round"/>`);
  }
  // head beads (meniscus) at the fill tips, rest and build-up only
  if (!lit && fr > 0.02) {
    for (const sgn of [1, -1]) {
      const th = sgn * fr * Math.PI;
      if (tearGap(th)) continue;
      const p = ringPt(th);
      const r = stage === 'build' ? 9 : 7;
      push(`<circle cx="${f2(p[0])}" cy="${f2(p[1])}" r="${r * 2.2}" fill="${stage === 'build' ? ACCENT : PRIMARY}" opacity="0.35" filter="url(#g6)"/>`);
      push(`<circle cx="${f2(p[0])}" cy="${f2(p[1])}" r="${r}" fill="#FFFFFF"/>`);
    }
  }
  // the limiter jewel: one lens seated on the rim at the far point, where the arms meet, under the gear.
  // Unlit in every other state (dark, #595959 rim: the form shows); on the limiter it is the only strobe
  // (10 Hz, white-hot on-frame, dark off-frame); its glow stays inside a 40 px box (RL13).
  {
    const j = ringPt(Math.PI);
    const jw = v.jewel[0], jh = v.jewel[1];
    const on = stage === 'limiter' && st.strobe;
    push(`<!-- limiter jewel ${jw}x${jh} px at ${f2(j[0])},${f2(j[1])}; glow box <= ${jw + 10} px -->`);
    push(`<ellipse cx="${f2(j[0])}" cy="${f2(j[1])}" rx="${jw / 2}" ry="${jh / 2}" fill="${on ? '#FFFFFF' : '#08080A'}" stroke="${on ? '#FFFFFF' : '#595959'}" stroke-width="2"/>`);
    if (on) {
      push(`<ellipse cx="${f2(j[0])}" cy="${f2(j[1])}" rx="${jw / 2 + 2}" ry="${jh / 2 + 2}" fill="#FFFFFF" opacity="0.8" filter="url(#g3)"/>`);
    } else {
      // a cold glint on the unlit lens so it reads as glass-in-a-seat, not a hole
      push(`<ellipse cx="${f2(j[0] - jw * 0.18)}" cy="${f2(j[1] - jh * 0.2)}" rx="${jw * 0.16}" ry="${jh * 0.12}" fill="#FFFFFF" opacity="0.28"/>`);
    }
  }

  // tear: frayed amber thread ends along the wedge edges and the ring gap caps
  if (tear) {
    // the rift's two lips: the retracted cloth edge, lit amber (caution), wide glow so it reads at glance
    const lips = [[], []];
    for (let u = -0.3 * v.s; u <= TLr; u += 4) {
      const o = riftFrame(wcX + tdir[0] * (v.s + u), wcZ + tdir[1] * (v.s + u));
      const hw = o.hw;
      if (hw <= 0) continue;
      lips.forEach((lip, i) => {
        const sg = i ? 1 : -1;
        // a torn edge, not a drawn one: irregular saw-tooth along the lip
        const jag = 0.22 * TW0 * (Math.abs(((u / 23 + (i ? 0.37 : 0.81) + 0.5 * Math.sin(u / 41 + i)) % 1) - 0.5) * 2 - 0.5) * Math.min(1, hw / (0.4 * TW0));
        const w = sg * (hw * 1.45 + jag);
        const X = o.ox + tdir[0] * u - tdir[1] * w, Z = o.oz + tdir[1] * u + tdir[0] * w;
        lip.push(P(X, height(S, v, X, Z), Z));
      });
    }
    // the dark rift itself (true black, the hole in the floor)
    const poly = lips[0].concat(lips[1].slice().reverse());
    push(`<g mask="url(#part)">`); push(`<polygon points="${pts(poly)}" fill="#000"/>`); push(`</g>`);
    push(`<g mask="url(#part)">`);
    // under-glow: the hot edge light spilling into the hole (area, for the glance read)
    push(`<polygon points="${pts(poly)}" fill="${CAUTION}" fill-opacity="0.16" filter="url(#g16)"/>`);
    for (const l of lips) {
      push(`<polyline points="${pts(l)}" fill="none" stroke="${CAUTION}" stroke-opacity="0.6" stroke-width="26" stroke-linecap="round" filter="url(#g16)"/>`);
      push(`<polyline points="${pts(l)}" fill="none" stroke="${CAUTION}" stroke-width="6" stroke-linecap="round"/>`);
      push(`<polyline points="${pts(l)}" fill="none" stroke="#FFF3D6" stroke-width="2" stroke-linecap="round"/>`);
    }
    // frayed thread ends: every cut lattice line ends in a small amber bead
    for (const p of cutEnds) push(`<circle cx="${f2(p[0])}" cy="${f2(p[1])}" r="3.2" fill="${CAUTION}"/>`);
    push(`</g>`);
    // ring gap caps
    const c = Math.atan2(tdir[0], -tdir[1]);
    const ga = Math.asin(Math.min(0.95, (TW0 * 1.25) / v.s));
    for (const e of [-1, 1]) {
      const p = ringPt(c + e * ga);
      push(`<circle cx="${f2(p[0])}" cy="${f2(p[1])}" r="24" fill="${CAUTION}" opacity="0.5" filter="url(#g6)"/>`);
      push(`<circle cx="${f2(p[0])}" cy="${f2(p[1])}" r="8" fill="${CAUTION}"/>`);
    }
  }

  // ----- β chevron on the floor at the ball's contact point -----
  const ballPlan = [0, v.Zc];
  const bY = height(S, v, ballPlan[0], ballPlan[1]);
  const contact = P(ballPlan[0], bY, ballPlan[1]);
  if (st.mph > 11) {
    const b = (st.beta * Math.PI) / 180;
    const L = 120;
    const tip = [Math.sin(b) * L, v.Zc + Math.cos(b) * L];
    const tipP = P(tip[0], height(S, v, tip[0], tip[1]), tip[1]);
    const base = [Math.sin(b) * 52, v.Zc + Math.cos(b) * 52];
    const baseP = P(base[0], height(S, v, base[0], base[1]), base[1]);
    const col = Math.abs(st.beta) > 6 ? CAUTION : INK;
    push(`<line x1="${f2(baseP[0])}" y1="${f2(baseP[1])}" x2="${f2(tipP[0])}" y2="${f2(tipP[1])}" stroke="${col}" stroke-opacity="0.7" stroke-width="3" stroke-linecap="round"/>`);
    const side = [Math.cos(b) * 14, -Math.sin(b) * 14];
    const l1 = [tip[0] - Math.sin(b) * 22 + side[0], tip[1] - Math.cos(b) * 22 + side[1]];
    const l2 = [tip[0] - Math.sin(b) * 22 - side[0], tip[1] - Math.cos(b) * 22 - side[1]];
    const p1 = P(l1[0], height(S, v, l1[0], l1[1]), l1[1]);
    const p2 = P(l2[0], height(S, v, l2[0], l2[1]), l2[1]);
    push(`<polyline points="${pts([p1, tipP, p2])}" fill="none" stroke="${col}" stroke-opacity="0.7" stroke-width="3" stroke-linejoin="round" stroke-linecap="round"/>`);
  }

  // ----- the ball: polished steel bearing on the slope -----
  const R = v.ball;
  const bc = [contact[0], contact[1] - R * 0.92];
  push(`<ellipse cx="${f2(contact[0])}" cy="${f2(contact[1] + 2)}" rx="${R * 1.25}" ry="${R * 0.34}" fill="url(#ballShadow)"/>`);
  push(`<circle cx="${f2(bc[0])}" cy="${f2(bc[1])}" r="${R}" fill="url(#ballBody)"/>`);
  push(`<clipPath id="ballClip"><circle cx="${f2(bc[0])}" cy="${f2(bc[1])}" r="${R - 0.5}"/></clipPath>`);
  push(`<g clip-path="url(#ballClip)">`);
  push(`<ellipse cx="${f2(bc[0])}" cy="${f2(bc[1] - R * 0.35)}" rx="${R * 0.95}" ry="${R * 0.62}" fill="url(#ballSky)"/>`);
  // reflection of the lit ring on the lower hemisphere
  const refl = lit ? SHIFT : (tear ? CAUTION : PRIMARY);
  push(`<path d="M ${f2(bc[0] - R * 0.92)} ${f2(bc[1] + R * 0.18)} Q ${f2(bc[0])} ${f2(bc[1] + R * 0.78)} ${f2(bc[0] + R * 0.92)} ${f2(bc[1] + R * 0.18)}" fill="none" stroke="${refl}" stroke-width="${(R * 0.16).toFixed(1)}" stroke-opacity="0.85"/>`);
  // lattice reflected (fine lines, curved)
  for (let i = -3; i <= 3; i++) push(`<path d="M ${f2(bc[0] + i * R * 0.24)} ${f2(bc[1] + R * 0.05)} Q ${f2(bc[0] + i * R * 0.3)} ${f2(bc[1] + R * 0.6)} ${f2(bc[0] + i * R * 0.2)} ${f2(bc[1] + R)}" fill="none" stroke="${INK}" stroke-opacity="0.12" stroke-width="1"/>`);
  push(`</g>`);
  push(`<ellipse cx="${f2(bc[0] - R * 0.34)}" cy="${f2(bc[1] - R * 0.46)}" rx="${R * 0.22}" ry="${R * 0.12}" transform="rotate(-28 ${f2(bc[0] - R * 0.34)} ${f2(bc[1] - R * 0.46)})" fill="#FFFFFF" opacity="0.95"/>`);
  push(`<circle cx="${f2(bc[0])}" cy="${f2(bc[1])}" r="${R - 0.5}" fill="none" stroke="#FFFFFF" stroke-opacity="0.35" stroke-width="1"/>`);
  push(`</g>`); // end env clip

  // ----- ornament plane (screen-fixed): legibility pools, gear, speed -----
  const gearSize = v.gearCap / 0.7;
  const gearCol = st.gear === 'R' ? WARN : (lit ? SHIFT : INK);
  const gearW = gearSize * 0.46;
  push(`<g id="ornaments">`);
  // contact shadow of the gear on the floor (the far wall), proves the plane is above the floor
  if (lit) push(`<text x="1920" y="${v.gearY}" text-anchor="middle" font-family="Saira Condensed" font-weight="800" font-size="${f2(gearSize)}" fill="${SHIFT}" opacity="0.55" filter="url(#g16)">${st.gear}</text>`);
  push(`<text x="1920" y="${v.gearY}" text-anchor="middle" font-family="Saira Condensed" font-weight="800" font-size="${f2(gearSize)}" fill="${gearCol}" stroke="#000" stroke-opacity="${opt.daylight ? 0.9 : 0}" stroke-width="${opt.daylight ? 6 : 0}" paint-order="stroke">${st.gear}</text>`);
  // speed: tabular, ghost 8s, Saira Light
  const spSize = v.speedCap / 0.7;
  const digits = String(st.mph);
  const adv = spSize * 0.6;
  const cells = 3;
  const sx0 = 1920 - (cells * adv) / 2 - 34;
  for (let i = 0; i < cells; i++) {
    const cx = sx0 + adv * (i + 0.5);
    push(`<text x="${f2(cx)}" y="${v.speedY}" text-anchor="middle" font-family="Saira" font-weight="300" font-size="${f2(spSize)}" fill="${INK}" fill-opacity="0.045">8</text>`);
    const d = digits.padStart(cells, ' ')[i];
    if (d !== ' ') push(`<text x="${f2(cx)}" y="${v.speedY}" text-anchor="middle" font-family="Saira" font-weight="300" font-size="${f2(spSize)}" fill="${INK}" stroke="#000" stroke-opacity="${opt.daylight ? 0.9 : 0}" stroke-width="${opt.daylight ? 5 : 0}" paint-order="stroke">${d}</text>`);
  }
  push(`<text x="${f2(sx0 + cells * adv + 14)}" y="${v.speedY}" font-family="Saira Condensed" font-weight="700" font-size="${f2(36 / 0.7)}" letter-spacing="3" fill="${INK}" fill-opacity="0.47" stroke="#000" stroke-opacity="${opt.daylight ? 0.9 : 0}" stroke-width="${opt.daylight ? 4 : 0}" paint-order="stroke">MPH</text>`);
  push(`</g>`);

  // ----- secondary figures: ornament plane, flanking the well at the ring's side height -----
  const ySide = v.H + (v.f * v.h) / v.Zc + 8;
  const dx = v.metricDx;
  function metric(x, anchor, label, value) {
    const fs = 44 / 0.7;
    const lx = anchor === 'end' ? x - 150 : x + 150;
    let s = '';
    const k = opt.daylight ? ` stroke="#000" stroke-opacity="0.9" stroke-width="4" paint-order="stroke"` : '';
    s += `<text x="${f2(x)}" y="${f2(ySide)}" text-anchor="${anchor}" font-family="Saira Condensed" font-weight="600" font-size="${f2(fs)}" fill="${INK}"${k}>${value}</text>`;
    s += `<text x="${f2(x)}" y="${f2(ySide + 34)}" text-anchor="${anchor}" font-family="Titillium Web" font-weight="600" font-size="${f2(16 / 0.692)}" letter-spacing="3.8" fill="${INK}" fill-opacity="0.50"${k}>${label}</text>`;
    return s;
  }
  if (st.boost > 0.5) push(metric(1920 - dx, 'end', 'BOOST PSI', st.boost.toFixed(1)));
  push(metric(1920 + dx, 'start', 'LAP', st.lap));

  // ----- logo zone: ornament plane, top right of the envelope, dim, on no working element -----
  const lz = 54;
  push(`<filter id="toInk"><feColorMatrix type="matrix" values="0 0 0 0 0.957  0 0 0 0 0.969  0 0 0 0 0.984  0 0 0 1 0"/></filter>`);
  push(`<image href="data:image/svg+xml;base64,${LOGO}" x="${EX + ew - 250 - 40}" y="${EY + 40}" width="250" height="17" opacity="${opt.daylight ? 0.6 : 0.42}" filter="${opt.daylight ? '' : 'url(#toInk)'}" preserveAspectRatio="xMidYMid meet"/>`);

  if (opt.guides) {
    push(`<rect x="${EX}" y="${EY}" width="${ew}" height="${eh}" fill="none" stroke="#FF00FF" stroke-opacity="0.35" stroke-width="2" stroke-dasharray="12 8"/>`);
  }
  push(`</svg>`);
  return out.join('\n');
}

const manifest = [];
for (const vname of Object.keys(VIEWS)) {
  for (const st of STATES) {
    const name = `R2_${vname === 'cockpit' ? 'C' : 'H'}_${st.id}`;
    fs.writeFileSync(path.join(OUT, name + '.svg'), frame(vname, st));
    manifest.push([name, st.label, vname]);
  }
  if (vname === 'hood') {
    const st = STATES[0];
    const name = 'R2_H_A_rest_cruise_daylight';
    fs.writeFileSync(path.join(OUT, name + '.svg'), frame(vname, st, { daylight: true }));
    manifest.push([name, 'A · cruise over a flat bright bonnet (#B9BEC4), keylines on', vname]);
  }
}
fs.writeFileSync(path.join(OUT, 'manifest.json'), JSON.stringify(manifest, null, 1));
console.log('wrote', manifest.length, 'frames');
