// KoenigseggGyro board v2 generator (Jesko SmartCluster recreation), orch-hypercar, 2026-12-09.
// Frame turns with the wheel; the round core stays level. Applies the 16 fixes of precheck_orch-hypercar.txt.
// Usage: node gen2.mjs OUTDIR   (vector only; fonts come from assets/fonts through visual-review render-svg)
import fs from 'node:fs';
const OUT = process.argv[2] || '.';
const rad = d => d * Math.PI / 180, f = n => n.toFixed(1);
const P = (cx, cy, r, deg) => [cx + r * Math.sin(rad(deg)), cy - r * Math.cos(rad(deg))];
const C = { ground: '#0B0A1E', cell: '#5B45B8', band: '#3A3182', lime: '#B8E840', limeOff: '#2A2F14', ink: '#F2EEF8', notch: '#06051A' };
const ENV = { x0: 1200, y0: 1515, x1: 2640, y1: 2075 };
// text: Russo One for digits (single weight 400, heavy), Titillium Web 600/700 for every label
const T = (str, x, y, size, o = {}) => `<text x="${f(x)}" y="${f(y)}" font-family="${o.font || 'Russo One'}" font-weight="${o.w || 400}" font-size="${f(size)}" fill="${o.c || C.ink}" fill-opacity="${o.op ?? 1}" text-anchor="${o.a || 'middle'}" letter-spacing="${o.ls || 0}">${str}</text>`;
const LAB = { font: 'Titillium Web', w: 600 };
function cellArc(cx, cy, r0, r1, a0, a1, n, colFn, gapDeg = 1.6) {
  let s = ''; const step = (a1 - a0) / n;
  for (let i = 0; i < n; i++) {
    const b0 = a0 + i * step + gapDeg / 2, b1 = a0 + (i + 1) * step - gapDeg / 2;
    const p = [P(cx, cy, r1, b0), P(cx, cy, r1, b1), P(cx, cy, r0, b1), P(cx, cy, r0, b0)];
    s += `<path d="M${f(p[0][0])} ${f(p[0][1])} A${f(r1)} ${f(r1)} 0 0 1 ${f(p[1][0])} ${f(p[1][1])} L${f(p[2][0])} ${f(p[2][1])} A${f(r0)} ${f(r0)} 0 0 0 ${f(p[3][0])} ${f(p[3][1])} Z" fill="${colFn(i)}"/>`;
  }
  return s;
}
// pictograms in a unit box (about +-12), drawn in lime strokes
function icon(kind, x, y, k) {
  const sw = f(2.2 * k), g = (inner) => `<g transform="translate(${f(x)} ${f(y)}) scale(${f(k)})" fill="none" stroke="${C.lime}" stroke-width="2.2" stroke-linecap="round" stroke-linejoin="round">${inner}</g>`;
  if (kind === 'cool') return g(`<path d="M-3 -12 a3 3 0 0 1 6 0 V3 a6 6 0 1 1 -6 0 Z"/><circle cx="0" cy="8.5" r="2.6" fill="${C.lime}" stroke="none"/><path d="M7 -8 h5 M7 -3 h5 M7 2 h5"/>`);
  if (kind === 'fuel') return g(`<rect x="-9" y="-11" width="12" height="22" rx="2"/><rect x="-6" y="-8" width="6" height="6" fill="${C.lime}" stroke="none"/><path d="M3 -5 h3 a3 3 0 0 1 3 3 v9 a2.2 2.2 0 0 0 4.4 0 v-9 l-3 -3"/>`);
  if (kind === 'oil') return g(`<path d="M-10 -3 h13 v10 h-13 z"/><path d="M3 0 l8 -7 h4"/><path d="M-10 -1 l-4 -5 h4"/><path d="M13 3 q-2 3 0 5 q2 -2 0 -5 z" fill="${C.lime}"/>`);
  // fuel pressure (v3): a pressure dial with its needle over a drop, nothing like the pump
  return g(`<path d="M-11 4 A11 11 0 1 1 11 4"/><path d="M-8 -1 l2 1 M0 -9 v2 M8 -1 l-2 1"/><path d="M0 3 L6 -5"/><circle cx="0" cy="3" r="1.8" fill="${C.lime}" stroke="none"/><path d="M0 7 q-3.5 4 0 6.5 q3.5 -2.5 0 -6.5 z" fill="${C.lime}" stroke="none"/>`);
}
const rot = (x, y, cx, cy, deg) => { const a = rad(deg), dx = x - cx, dy = y - cy; return [cx + dx * Math.cos(a) - dy * Math.sin(a), cy + dx * Math.sin(a) + dy * Math.cos(a)]; };

// returns { svg, bounds:{minX,minY,maxX,maxY} } of the hardware that must sit inside the cockpit envelope
function cluster(cx, cy, W, frameDeg, st, uid, wGlobalK) {
  const k = W / 660, H = 0.6 * W, cr = 0.46 * H;       // k scales every pixel constant; cr = lime circle radius
  const lightDeg = -135 + 25 * st.glat;                  // one virtual light, screen space, swings with lateral G
  const L = [Math.cos(rad(lightDeg)), Math.sin(rad(lightDeg))];
  // light vector for a gradient on an object inside the rotating frame: counter-rotate by the frame angle
  const lg = (id, stops, R) => {
    const a = rot(cx + L[0] * R, cy + L[1] * R, cx, cy, -frameDeg), b = rot(cx - L[0] * R, cy - L[1] * R, cx, cy, -frameDeg);
    return `<linearGradient id="${id}${uid}" gradientUnits="userSpaceOnUse" x1="${f(a[0])}" y1="${f(a[1])}" x2="${f(b[0])}" y2="${f(b[1])}">${stops.map(([o, c]) => `<stop offset="${o}" stop-color="${c}"/>`).join('')}</linearGradient>`;
  };
  const lgScreen = (id, stops, gx, gy, R) => `<linearGradient id="${id}${uid}" gradientUnits="userSpaceOnUse" x1="${f(gx + L[0] * R)}" y1="${f(gy + L[1] * R)}" x2="${f(gx - L[0] * R)}" y2="${f(gy - L[1] * R)}">${stops.map(([o, c]) => `<stop offset="${o}" stop-color="${c}"/>`).join('')}</linearGradient>`;
  const sx0 = cx - W / 2, sy0 = cy - H / 2, rx = 0.03 * W;
  const bx = cx - W / 2 - 0.06 * W, by = cy - H / 2 - 0.09 * W, bw = W * 1.12, bh = H + 0.13 * W;
  const postX = cx - 0.125 * W, postY = by + bh - 8 * k, postW = 0.25 * W, postH = 0.03 * W + 8 * k;
  let defs = `<clipPath id="scr${uid}"><rect x="${f(sx0)}" y="${f(sy0)}" width="${f(W)}" height="${f(H)}" rx="${f(rx)}"/></clipPath>`
    + `<clipPath id="scrR${uid}"><rect x="${f(sx0)}" y="${f(sy0)}" width="${f(W)}" height="${f(H)}" rx="${f(rx)}" transform="rotate(${f(frameDeg)} ${f(cx)} ${f(cy)})"/></clipPath>`
    + lg('chm', [[0, '#9AA0A8'], [0.42, '#3A3E44'], [0.58, '#202328'], [1, '#585E66']], 0.6 * W)
    + lg('bod', [[0, '#1E2126'], [1, '#0F1114']], 0.6 * W)
    + `<filter id="glow${uid}" x="-40%" y="-40%" width="180%" height="180%"><feGaussianBlur stdDeviation="${f(5 * k)}"/></filter>`;
  // ---- frame group (turns with the wheel)
  let fr = '';
  fr += `<rect x="${f(postX)}" y="${f(postY)}" width="${f(postW)}" height="${f(postH)}" rx="${f(5 * k)}" fill="#16181C" stroke="url(#chm${uid})" stroke-width="${f(2 * k)}"/>`;
  fr += `<rect x="${f(bx)}" y="${f(by)}" width="${f(bw)}" height="${f(bh)}" rx="${f(0.05 * W)}" fill="url(#bod${uid})" stroke="url(#chm${uid})" stroke-width="${f(3 * k)}"/>`;
  fr += `<rect x="${f(bx + 7 * k)}" y="${f(by + 7 * k)}" width="${f(bw - 14 * k)}" height="${f(bh - 14 * k)}" rx="${f(0.045 * W)}" fill="none" stroke="#2A2E34" stroke-width="${f(1.2 * k)}"/>`;
  fr += `<rect x="${f(sx0)}" y="${f(sy0)}" width="${f(W)}" height="${f(H)}" rx="${f(rx)}" fill="${C.ground}"/>`;
  // corner gauges outside the circle, 8 cells each, one white cell = value. near = end beside the band, far = corner end.
  // v4: the game sends no coolant, fuel, oil or pressure, so the corners carry throttle, brake and the two G axes
  const gauges = [
    { a0: -70, a1: -42, ix: -0.41, iy: -0.37, ends: [['0', C.ink, -78], ['100', C.lime, -36]], v: st.thr, lowAtEnd: false, tag: 'THR' },
    { a0: 42, a1: 70, ix: 0.41, iy: -0.37, ends: [['100', C.lime, 36], ['0', C.ink, 78]], v: st.brk, lowAtEnd: true, tag: 'BRK' },
    { a0: -132, a1: -104, ix: -0.41, iy: 0.37, ends: [['2', C.lime, -98], ['0', C.ink, -138]], v: Math.min(1, Math.abs(st.glat) / 2), lowAtEnd: false, tag: 'LAT' },
    { a0: 104, a1: 132, ix: 0.41, iy: 0.37, ends: [['0', C.ink, 98], ['2', C.lime, 138]], v: Math.min(1, Math.abs(st.glon) / 2), lowAtEnd: true, tag: 'LON' },
  ];
  for (const g of gauges) {
    const idx = Math.round(g.v * 7);
    fr += `<g clip-path="url(#scr${uid})">` + cellArc(cx, cy, cr * 1.10, cr * 1.27, g.a0, g.a1, 8, i => (g.lowAtEnd ? 7 - i : i) === idx ? C.ink : C.cell, 1.8) + `</g>`;
    const ix = cx + g.ix * W, iy = cy + g.iy * H;
    fr += `<circle cx="${f(ix)}" cy="${f(iy)}" r="${f(0.045 * W)}" fill="none" stroke="${C.lime}" stroke-width="${f(0.004 * W)}"/>` + T(g.tag, ix, iy + 5 * k, 14 * k, { ...LAB, c: C.lime });
    for (const [txt, col, ang] of g.ends) {
      const [nx, ny] = P(cx, cy, cr * (txt.length > 2 ? 1.17 : 1.2), ang);
      fr += T(txt, nx, ny + 0.011 * W, 0.028 * W, { font: 'Titillium Web', w: 700, c: col });
    }
  }
  // lozenge pointers on the frame's own horizontal axis, double lime rule out to the screen edge
  for (const side of [-1, 1]) {
    const [px, py] = P(cx, cy, cr, side * 90);
    fr += `<g clip-path="url(#scr${uid})"><path d="M${f(px - side * 0.03 * W)} ${f(py)} L${f(px)} ${f(py - 0.016 * W)} L${f(px + side * 0.03 * W)} ${f(py)} L${f(px)} ${f(py + 0.016 * W)} Z" fill="#6A5CC0"/>`;
    for (const dy of [-4 * k, 4 * k]) fr += `<line x1="${f(px + side * 0.03 * W)}" y1="${f(py + dy)}" x2="${f(cx + side * W / 2)}" y2="${f(py + dy)}" stroke="${C.lime}" stroke-width="${f(2 * k)}"/>`;
    fr += `</g>`;
  }
  // cover-glass window reflection, <= 0.02 white, slides with the light
  const gx = 0.12 * W * st.glat;
  fr += `<path d="M${f(sx0 + gx)} ${f(sy0)} L${f(cx - W * 0.05 + gx)} ${f(sy0)} L${f(cx - W * 0.33 + gx)} ${f(sy0 + H)} L${f(sx0 + gx)} ${f(sy0 + H)} Z" fill="#FFFFFF" opacity="0.02" clip-path="url(#scr${uid})"/>`;
  // 12c: the rim's 12 o'clock stripe (turns with the wheel, R16)
  fr += `<rect x="${f(cx - 14 * k)}" y="${f(by + 1.5 * k)}" width="${f(28 * k)}" height="${f(6 * k)}" rx="${f(2 * k)}" fill="#C9CED4" opacity="0.55"/>`;
  let s = `<defs>${defs}</defs><g transform="rotate(${f(frameDeg)} ${f(cx)} ${f(cy)})">${fr}</g>`;
  // ---- level core (does not turn), clipped by the turned screen
  let core = '';
  const rpmFrac = Math.min(1, st.rpm / st.max), shiftFrac = st.rpm / st.shift;
  const arc = (a0, a1) => `<path d="M${P(cx, cy, cr, a0).map(f).join(' ')} A${f(cr)} ${f(cr)} 0 0 1 ${P(cx, cy, cr, a1).map(f).join(' ')}" stroke="${C.lime}" stroke-width="${f(0.0055 * W)}" fill="none"/>`;
  core += arc(8, 172) + arc(188, 352);
  // 12c: the hub ring, a thin dim steel ring just inside the lime circle
  core += `<circle cx="${f(cx)}" cy="${f(cy)}" r="${f(cr * 0.975)}" fill="none" stroke="#6E7378" stroke-opacity="0.45" stroke-width="${f(1.4 * k)}"/>`;
  // rev ring over the top, 9 o'clock to 3 o'clock, broken at 12 by the gear notch (MODEL: fill rule unconfirmed)
  const lit = st.limiter ? 10 : Math.round(rpmFrac * 10);
  const zone = Math.min(9, Math.floor(st.shift / st.max * 10));
  const revCol = g => g >= lit ? C.cell : (g >= zone ? C.lime : C.ink);   // g counts from the bottom on both sides
  core += cellArc(cx, cy, cr * 0.82, cr * 0.94, -80, -22, 10, i => revCol(i), 1.6);
  core += cellArc(cx, cy, cr * 0.82, cr * 0.94, 22, 80, 10, i => revCol(9 - i), 1.6);
  // POWER (left) and BOOST (right) fans, two rows deep, both fill from the bottom end upward (MODEL)
  for (const [side, v, lab, unit] of [[-1, st.power, 'POWER', 'kW'], [1, st.boost, 'BOOST', 'bar']]) {
    const n = 7, nl = Math.round(v * n);
    for (const [r0, r1] of [[0.82, 0.94], [0.66, 0.78]]) {
      core += side < 0
        ? cellArc(cx, cy, cr * r0, cr * r1, -140, -104, n, i => i < nl ? C.ink : C.cell, 1.5)
        : cellArc(cx, cy, cr * r0, cr * r1, 104, 140, n, i => (n - 1 - i) < nl ? C.ink : C.cell, 1.5);
    }
    core += T(lab, cx + side * 62 * k, cy + 58 * k, 15 * k, { ...LAB, c: C.ink, ls: 0.5 * k }) + T(unit, cx + side * 62 * k, cy + 76 * k, 15 * k, { ...LAB, c: C.lime });
  }
  // gear notch at 12 (cap about 85 px at W 660), glow under the numeral
  const nw = 100 * k, nh = 112 * k, ny = cy - cr - 4 * k, gsz = 118 * k;
  // v3: no box behind the gear; the notch is only the gap in the rev ring (it was a lighter patch)
  core += `<g filter="url(#glow${uid})" opacity="0.35">${T(st.gear, cx, ny + 100 * k, gsz, { c: '#FFFFFF' })}</g>` + T(st.gear, cx, ny + 100 * k, gsz, { c: '#FFFFFF' });
  // gear-ready tell-tale (dark until the learned upshift point): ring and chevron, no empty outlines
  const ttOn = st.rpm >= st.shift * 0.96, tcol = ttOn ? C.lime : C.limeOff, ty = cy - 48 * k;
  core += `<circle cx="${f(cx)}" cy="${f(ty)}" r="${f(13 * k)}" fill="none" stroke="${tcol}" stroke-width="${f(2.2 * k)}"/><path d="M${f(cx - 6 * k)} ${f(ty + 3 * k)} L${f(cx)} ${f(ty - 4 * k)} L${f(cx + 6 * k)} ${f(ty + 3 * k)}" fill="none" stroke="${tcol}" stroke-width="${f(2.6 * k)}" stroke-linecap="round" stroke-linejoin="round"/>`;
  // band across the circle's centre with rpm, and the shift arrows inside its ends (42 px tall)
  const bw2 = 0.93 * cr * 2, bh2 = 0.14 * H;
  core += `<rect x="${f(cx - bw2 / 2)}" y="${f(cy - bh2 / 2)}" width="${f(bw2)}" height="${f(bh2)}" rx="${f(bh2 / 2)}" fill="${C.band}"/>`;
  // limiter picture (differs from the shift): the band's own rim turns lime, steady, while the arrows strobe
  if (st.limiter) core += `<rect x="${f(cx - bw2 / 2)}" y="${f(cy - bh2 / 2)}" width="${f(bw2)}" height="${f(bh2)}" rx="${f(bh2 / 2)}" fill="none" stroke="${C.lime}" stroke-opacity="${st.rim ?? 1}" stroke-width="${f(3 * k)}"/>`;   // v4: the rim breathes 2 Hz between 0.6 and 1.0
  core += T(String(Math.round(st.rpm)).padStart(4, '0'), cx - 18 * k, cy + 0.055 * H, 0.13 * H, { ls: 3 * k }) + T('rpm', cx + 84 * k, cy + 7 * k, 18 * k, { ...LAB, c: C.ink });
  const aH = 34 * k, aL = 42 * k, aTail = 14 * k, aHead = 19 * k;   // v4 05b: each strobing arrow <= 42 px on its longest side (Lead Design HOLD)
  // rev limiter, golden rule (RESEARCH section 7, option 1): the screen's own indicator arrows ARE the strip.
  // They fill inward from the tail over the last 8% before the live shift point (shape, not only colour),
  // are solid and steady at the shift, and strobe at the limiter (where the band rim also turns lime).
  const fill = st.limiter ? (st.strobeOn ? 1 : 0) : Math.max(0, Math.min(1, (shiftFrac - 0.92) / 0.08));
  for (const side of [-1, 1]) {
    const ax0 = cx + side * (bw2 / 2 - 10 * k), ax1 = ax0 - side * aL, hx = ax0 - side * aHead;     // ax0 = tip
    const d = `M${f(ax0)} ${f(cy)} L${f(hx)} ${f(cy - aH / 2)} L${f(hx)} ${f(cy - aTail / 2)} L${f(ax1)} ${f(cy - aTail / 2)} L${f(ax1)} ${f(cy + aTail / 2)} L${f(hx)} ${f(cy + aTail / 2)} L${f(hx)} ${f(cy + aH / 2)} Z`;
    core += `<path d="${d}" fill="${C.limeOff}"/>`;
    if (fill > 0) {
      const id = `af${uid}${side < 0 ? 'l' : 'r'}`, fx = side < 0 ? ax1 : ax1 - aL * fill, fw = aL * fill;
      core += `<clipPath id="${id}"><rect x="${f(side < 0 ? ax1 - fw : ax1)}" y="${f(cy - aH)}" width="${f(fw)}" height="${f(2 * aH)}"/></clipPath><path d="${d}" fill="${C.lime}" clip-path="url(#${id})"/>`;
      if (fill >= 1 && !st.limiter) core +=   // v4: no glow on the strobing arrows
         `<path d="${d}" fill="${C.lime}" opacity="0.35" filter="url(#glow${uid})"/>`;
    }
  }
  // under the band: logo zone 64 x 64 at (cx-32, cy+30), left empty in the export; trip pair; speed
  core += T(String(Math.round(st.tripA)).padStart(3, '0'), cx - 44 * k, cy + 116 * k, 26 * k, {}) + T(String(Math.round(st.tripB)).padStart(3, '0'), cx + 44 * k, cy + 116 * k, 26 * k, {})
    + T('km', cx, cy + 114 * k, 14 * k, { ...LAB, c: C.lime });
  core += T(String(Math.round(st.kmh)).padStart(3, '0'), cx, cy + 166 * k, 0.155 * H, { ls: 8 * k }) + T('km/h', cx + 82 * k, cy + 170 * k, 18 * k, { ...LAB, c: C.ink, a: 'start' });
  s += `<g clip-path="url(#scrR${uid})">${core}</g>`;

  // ---- bounds of the turned hardware (bezel and post corners rotated about the centre)
  let minX = 1e9, minY = 1e9, maxX = -1e9, maxY = -1e9;
  for (const [x, y] of [[bx, by], [bx + bw, by], [bx, by + bh], [bx + bw, by + bh], [postX, postY + postH], [postX + postW, postY + postH]]) {
    const [rx2, ry2] = rot(x, y, cx, cy, frameDeg); minX = Math.min(minX, rx2); maxX = Math.max(maxX, rx2); minY = Math.min(minY, ry2); maxY = Math.max(maxY, ry2);
  }
  return { svg: s, bounds: { minX, minY, maxX, maxY }, geom: { cx, cy, W, H, cr, k, logo: [cx - 32 * k, cy + 30 * k, 64 * k, 64 * k] } };
}

// pendulum G-meter satellite (Jesko analogue G meter, RESEARCH R17): level housing left of the screen; the pendulum hangs along the felt force
function gmeter(gx, gy, R, st, uid) {
  const phi = -Math.atan2(st.glat, 1) * 180 / Math.PI;      // right turn (glat > 0) swings the bob to the left
  const lightDeg = -135 + 25 * st.glat, L = [Math.cos(rad(lightDeg)), Math.sin(rad(lightDeg))];
  const grad = `<linearGradient id="gm${uid}" gradientUnits="userSpaceOnUse" x1="${f(gx + L[0] * R)}" y1="${f(gy + L[1] * R)}" x2="${f(gx - L[0] * R)}" y2="${f(gy - L[1] * R)}"><stop offset="0" stop-color="#9AA0A8"/><stop offset="0.45" stop-color="#3A3E44"/><stop offset="0.6" stop-color="#202328"/><stop offset="1" stop-color="#585E66"/></linearGradient>`
    + `<radialGradient id="gmf${uid}" cx="0.5" cy="0.45" r="0.6"><stop offset="0" stop-color="#26300E"/><stop offset="1" stop-color="#141A07"/></radialGradient>`;
  let s = `<defs>${grad}</defs>`;
  // v3: chronograph-style housing (knurled steel ring) on a cradle lug that ties it to the cluster's left flank
  s += `<path d="M${f(gx + R * 0.55)} ${f(gy + R * 0.62)} L${f(gx + R + 26)} ${f(gy + R * 0.40)} L${f(gx + R + 26)} ${f(gy + R * 0.78)} L${f(gx + R * 0.30)} ${f(gy + R * 0.98)} Z" fill="#16181C" stroke="url(#gm${uid})" stroke-width="2"/>`;
  s += `<circle cx="${f(gx)}" cy="${f(gy)}" r="${f(R + 7)}" fill="#0C0D10" stroke="url(#gm${uid})" stroke-width="2"/>`;
  for (let i = 0; i < 72; i++) { const a = i * 5, [x0, y0] = P(gx, gy, R + 1, a), [x1, y1] = P(gx, gy, R + 6, a); s += `<line x1="${f(x0)}" y1="${f(y0)}" x2="${f(x1)}" y2="${f(y1)}" stroke="#8A9098" stroke-opacity="${f(0.15 + 0.35 * Math.max(0, Math.cos(rad(a + 45))))}" stroke-width="1.3"/>`; }
  s += `<circle cx="${f(gx)}" cy="${f(gy)}" r="${f(R)}" fill="#101215" stroke="url(#gm${uid})" stroke-width="4"/>`;
  s += `<circle cx="${f(gx)}" cy="${f(gy)}" r="${f(R * 0.86)}" fill="url(#gmf${uid})" stroke="#2A2E34" stroke-width="1.5"/>`;
  const py = gy - R * 0.28;                                   // pivot
  for (const g of [-1.5, -1, -0.75, -0.5, -0.25, 0, 0.25, 0.5, 0.75, 1, 1.5]) {
    const a = Math.atan(g) * 180 / Math.PI, long = g === 0 || Math.abs(g) === 1;
    const p0 = [gx + (R * 0.60) * Math.sin(rad(a)), py + (R * 0.60) * Math.cos(rad(a))], p1 = [gx + (R * (long ? 0.74 : 0.69)) * Math.sin(rad(a)), py + (R * (long ? 0.74 : 0.69)) * Math.cos(rad(a))];
    s += `<line x1="${f(p0[0])}" y1="${f(p0[1])}" x2="${f(p1[0])}" y2="${f(p1[1])}" stroke="${C.lime}" stroke-width="${long ? 2.6 : 1.6}" stroke-linecap="round"/>`;
  }
  s += T('G', gx, gy - R * 0.5, 17, { font: 'Titillium Web', w: 700, c: C.lime });
  const bobL = R * 0.52, bx2 = gx + bobL * Math.sin(rad(phi)), by2 = py + bobL * Math.cos(rad(phi));
  s += `<line x1="${f(gx)}" y1="${f(py)}" x2="${f(bx2)}" y2="${f(by2)}" stroke="#C9CED4" stroke-width="2.4" stroke-linecap="round"/><circle cx="${f(bx2)}" cy="${f(by2)}" r="7" fill="${C.lime}"/><circle cx="${f(gx)}" cy="${f(py)}" r="4.5" fill="#C9CED4"/>`;
  return { svg: s, bounds: { minX: gx - R - 9, minY: gy - R - 9, maxX: gx + R + 27, maxY: gy + R + 9 }, phi };
}

const base = { max: 8500, shift: 8200, thr: 0, brk: 0, glon: 0, limiter: false };
const states = [
  { ...base, id: '01_idle', gear: 'N', rpm: 900, kmh: 0, tripA: 0, tripB: 0, power: 0, boost: 0, steer: 0, glat: 0 },
  { ...base, id: '02_mid_cruise', thr: 0.45, glon: 0.2, gear: '4', rpm: 4300, kmh: 128, tripA: 12, tripB: 3, power: 0.3, boost: 0.35, steer: -6, glat: -0.15 },
  { ...base, id: '03_build_up', thr: 1, glon: 0.6, gear: '4', rpm: 7900, kmh: 196, tripA: 12, tripB: 3, power: 0.85, boost: 0.8, steer: 2, glat: 0.1 },
  { ...base, id: '04_shift', thr: 1, glon: 0.5, gear: '4', rpm: 8250, kmh: 205, tripA: 12, tripB: 3, power: 0.92, boost: 0.88, steer: 2, glat: 0.1 },
  { ...base, id: '05_limiter', thr: 1, glon: 0.3, gear: '5', rpm: 8500, kmh: 251, tripA: 87, tripB: 41, power: 0.95, boost: 0.9, steer: 2, glat: 0.2, limiter: true, strobeOn: true },
  { ...base, id: '05b_limiter_off', thr: 1, glon: 0.3, gear: '5', rpm: 8500, kmh: 251, tripA: 87, tripB: 41, power: 0.95, boost: 0.9, steer: 2, glat: 0.2, limiter: true, strobeOn: false, rim: 0.6 },
  { ...base, id: '06_drift_braking', thr: 0, brk: 0.85, glon: -1.1, gear: '3', rpm: 5800, kmh: 94, tripA: 23, tripB: 6, power: 0.2, boost: 0.25, steer: 55, glat: 1.0 },
];
fs.mkdirSync(OUT, { recursive: true });
const wrap = (inner, cap) => `<svg xmlns="http://www.w3.org/2000/svg" width="3840" height="2160" viewBox="0 0 3840 2160"><rect width="3840" height="2160" fill="#000"/>${inner}${cap}</svg>`;
const report = [];
const check = (name, b) => { const ok = b.minX >= ENV.x0 && b.maxX <= ENV.x1 && b.minY >= ENV.y0 && b.maxY <= ENV.y1; report.push(`${name}: x ${b.minX.toFixed(1)}..${b.maxX.toFixed(1)} y ${b.minY.toFixed(1)}..${b.maxY.toFixed(1)} ${ok ? 'INSIDE' : 'OUTSIDE'}`); if (!ok) process.exitCode = 2; };
const geomOut = {};
for (const st of states) {
  const frame = Math.max(-4, Math.min(4, st.steer * 0.1));                         // variant A: clamp +-4 deg at W 660
  const real = st.steer / 127 * 522;
  const cl = cluster(1920, 1812, 660, frame, st, 'A');
  const gm = gmeter(1432, 1812, 88, st, 'A');      // v3: beside the bezel's left flank on a cradle lug, centred on the core
  check(`A ${st.id} bezel+post (frame ${frame.toFixed(2)} deg)`, cl.bounds); check(`A ${st.id} g-meter`, gm.bounds);
  const cap = `<text x="1200" y="2124" font-family="Titillium Web" font-weight="600" font-size="22" fill="#8A86A8">${st.id.replace(/_/g, ' ')}   steer ${st.steer}   frame ${frame.toFixed(1)} deg (real wheel mapping ${real.toFixed(0)} deg, board clamp +-4)   gLat ${st.glat}   light ${(-135 + 25 * st.glat).toFixed(1)} deg   pendulum ${gm.phi.toFixed(1)} deg</text>`;
  fs.writeFileSync(`${OUT}/${st.id}.svg`, wrap(cl.svg + gm.svg, ''));            // v3: no caption in the export (V20)
  fs.writeFileSync(`${OUT}/${st.id}_caption.svg`, wrap(cl.svg + gm.svg, cap));   // caption only in this copy
  geomOut[st.id] = cl.geom;
  // variant B (25 deg) is TJX's call (fix 13) and is not redrawn in v3
}
fs.writeFileSync(`${OUT}/geom.json`, JSON.stringify(geomOut, null, 1));
fs.writeFileSync(`${OUT}/envelope_check.txt`, report.join('\n') + '\n');
console.log(report.join('\n'));
