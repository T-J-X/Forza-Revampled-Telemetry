// BugattiTourbillon board generator: one SVG per state (geometry + text), local 4K board coords.
import fs from 'node:fs';
const OUT = process.argv[2];
const W = 1070, CX = 1920, TOP = 1517;
const R = 0.21 * W, CY = TOP + 0.22 * W;              // centre dial
const SY = CY + 0.14 * W;                              // satellites' centre y
const L = { x: CX - 0.35 * W, y: SY, r: 0.14 * W };    // left clover satellite
const Rt = { x: CX + 0.35 * W, y: SY, r: 0.135 * W };  // right power satellite
const C = {
  face: '#08090B', chap: '#2A2D31', revring: '#3A3D42', ink: '#F4ECD8', inkCool: '#F2F2EE',
  revnum: '#A6AAB0', red: '#E0262C', redGlow: '#FF4A2E', cyan: '#3CB8E8', ruby: '#B4204C', rubyHi: '#E0507A',
  ti: '#6E737A', alHi: '#D8DDE2', alMid: '#9AA0A7', alLo: '#4C5157', win: '#050607',
};
const rad = d => d * Math.PI / 180;
const P = (cx, cy, r, deg) => [cx + r * Math.sin(rad(deg)), cy - r * Math.cos(rad(deg))];
const f = n => n.toFixed(1);
function arc(cx, cy, r, a0, a1) {
  const [x0, y0] = P(cx, cy, r, a0), [x1, y1] = P(cx, cy, r, a1);
  const large = Math.abs(a1 - a0) > 180 ? 1 : 0;
  return `M${f(x0)} ${f(y0)} A${f(r)} ${f(r)} 0 ${large} 1 ${f(x1)} ${f(y1)}`;
}
function tick(cx, cy, r0, r1, deg, w, col, op = 1) {
  const [a, b] = P(cx, cy, r0, deg), [c, d] = P(cx, cy, r1, deg);
  return `<line x1="${f(a)}" y1="${f(b)}" x2="${f(c)}" y2="${f(d)}" stroke="${col}" stroke-width="${w}" stroke-opacity="${op}" stroke-linecap="butt"/>`;
}
function hand(cx, cy, len, tail, deg, w, col, lume = true) {
  const [x1, y1] = P(cx, cy, len, deg), [x0, y0] = P(cx, cy, -tail, deg);
  let s = `<line x1="${f(x0)}" y1="${f(y0)}" x2="${f(x1)}" y2="${f(y1)}" stroke="#1A1C1F" stroke-width="${w + 4}" stroke-linecap="round" opacity="0.6" transform="translate(3 5)"/>`;
  s += `<line x1="${f(x0)}" y1="${f(y0)}" x2="${f(x1)}" y2="${f(y1)}" stroke="#C9CDD2" stroke-width="${w}" stroke-linecap="round"/>`;
  if (lume) { const [lx, ly] = P(cx, cy, len * 0.35, deg); s += `<line x1="${f(lx)}" y1="${f(ly)}" x2="${f(x1)}" y2="${f(y1)}" stroke="${col}" stroke-width="${Math.max(2, w * 0.45)}" stroke-linecap="round"/>`; }
  return s;
}
const texts = [];
function T(str, x, y, size, opts = {}) {
  texts.push({ str, x, y, size, weight: opts.weight || 600, color: opts.color || C.ink, anchor: opts.anchor || 'middle', font: opts.font || 'Barlow Semi Condensed', rot: opts.rot || 0, op: opts.op ?? 1, ls: opts.ls || 0 });
}
function jewel(x, y, r, lit, accent, clear) {
  const id = `j${Math.round(x)}_${Math.round(y)}`;
  return `<defs><radialGradient id="${id}" cx="0.38" cy="0.32" r="0.75"><stop offset="0" stop-color="${lit ? '#FFFFFF' : clear ? '#C8CDD2' : C.rubyHi}"/><stop offset="0.35" stop-color="${lit ? accent : clear ? '#30343A' : C.ruby}"/><stop offset="1" stop-color="${lit ? accent : clear ? '#0C0D10' : '#4A0A1E'}"/></radialGradient></defs>` +
    `<circle cx="${f(x)}" cy="${f(y)}" r="${f(r + 3)}" fill="#B9BEC4"/><circle cx="${f(x)}" cy="${f(y)}" r="${f(r)}" fill="url(#${id})"/>` +
    (lit ? `<circle cx="${f(x)}" cy="${f(y)}" r="${f(r * 2.4)}" fill="${accent}" opacity="0.22"/>` : '');
}
function wheel(cx, cy, r, teeth, rotDeg, col) {
  let d = '';
  for (let i = 0; i < teeth; i++) {
    const a = rotDeg + i * 360 / teeth, h = 360 / teeth / 4;
    const [x0, y0] = P(cx, cy, r, a - h), [x1, y1] = P(cx, cy, r + 6, a - h * 0.5), [x2, y2] = P(cx, cy, r + 6, a + h * 0.5), [x3, y3] = P(cx, cy, r, a + h);
    d += (i ? 'L' : 'M') + `${f(x0)} ${f(y0)} L${f(x1)} ${f(y1)} L${f(x2)} ${f(y2)} L${f(x3)} ${f(y3)} `;
  }
  let s = `<path d="${d}Z" fill="${col}" fill-opacity="0.85"/>`;
  s += `<circle cx="${f(cx)}" cy="${f(cy)}" r="${f(r * 0.72)}" fill="#0C0D10"/>`;
  for (let k = 0; k < 4; k++) s += tick(cx, cy, r * 0.2, r * 0.75, rotDeg + 45 + k * 90, 5, col, 0.9);
  return s;
}

function state(st) {
  texts.length = 0;
  const accent = '#E6B450';  // palette accent stand-in for lit jewels (tokens decide at build)
  const swing = st.glat * 25;                     // virtual light: -135° + 25° x gLat
  const lightDeg = -45 + swing;                   // upper-left at rest, clockwise screen angle from 12
  const [gx1, gy1] = P(0.5, 0.5, 0.5, lightDeg + 180), [gx2, gy2] = P(0.5, 0.5, 0.5, lightDeg);
  let s = `<defs>
<linearGradient id="al" x1="${f(gx2)}" y1="${f(gy2)}" x2="${f(gx1)}" y2="${f(gy1)}"><stop offset="0" stop-color="${C.alHi}"/><stop offset="0.45" stop-color="${C.alMid}"/><stop offset="1" stop-color="${C.alLo}"/></linearGradient>
<linearGradient id="alIn" x1="${f(gx1)}" y1="${f(gy1)}" x2="${f(gx2)}" y2="${f(gy2)}"><stop offset="0" stop-color="#E9EDF0"/><stop offset="0.5" stop-color="#6C7279"/><stop offset="1" stop-color="#2E3237"/></linearGradient>
<radialGradient id="faceG" cx="0.5" cy="0.45" r="0.6"><stop offset="0" stop-color="#121418"/><stop offset="1" stop-color="${C.face}"/></radialGradient>
<linearGradient id="tiG" x1="0" y1="0" x2="1" y2="1"><stop offset="0" stop-color="#8A9097"/><stop offset="0.5" stop-color="${C.ti}"/><stop offset="1" stop-color="#3F4348"/></linearGradient>
<radialGradient id="glassG" cx="0.3" cy="0.2" r="0.6"><stop offset="0" stop-color="#FFFFFF" stop-opacity="0.10"/><stop offset="1" stop-color="#FFFFFF" stop-opacity="0"/></radialGradient>
</defs>`;
  s += `<rect x="0" y="0" width="3840" height="2160" fill="#000000"/>`;
  // ---- housing: smooth union of three lobes + bridge, polished edge then brushed flat
  const hull = (pad) => {
    const cR = R + 34 + pad, lR = L.r + 26 + pad, rR = Rt.r + 26 + pad;
    return `<circle cx="${f(CX)}" cy="${f(CY)}" r="${f(cR)}"/><circle cx="${f(L.x)}" cy="${f(L.y)}" r="${f(lR)}"/><circle cx="${f(Rt.x)}" cy="${f(Rt.y)}" r="${f(rR)}"/>` +
      `<path d="M${f(L.x)} ${f(L.y - lR)} C${f(L.x + 40)} ${f(CY - cR * 0.62)} ${f(CX - R * 0.9)} ${f(CY - cR)} ${f(CX)} ${f(CY - cR)} C${f(CX + R * 0.9)} ${f(CY - cR)} ${f(Rt.x - 40)} ${f(CY - cR * 0.62)} ${f(Rt.x)} ${f(Rt.y - rR)} L${f(Rt.x)} ${f(Rt.y + rR)} C${f(Rt.x - 140)} ${f(Rt.y + rR - 10)} ${f(CX + 150)} ${f(CY + cR - 6)} ${f(CX)} ${f(CY + cR + 4)} C${f(CX - 150)} ${f(CY + cR - 6)} ${f(L.x + 140)} ${f(L.y + lR - 10)} ${f(L.x)} ${f(L.y + lR)} Z"/>`;
  };
  s += `<g fill="#000000" opacity="0.7" transform="translate(0 14)">${hull(6)}</g>`;   // contact shadow on black
  s += `<g fill="url(#al)">${hull(0)}</g>`;
  s += `<g fill="url(#alIn)" opacity="0.55">${hull(-10)}</g>`;
  // triangular openings: two above the satellites, two small below the centre dial
  const tri = (pts) => `<path d="M${pts.map(p => p.map(f).join(' ')).join(' L')} Z" fill="#000000" stroke="#C8CDD2" stroke-width="3" stroke-linejoin="round"/>`;
  s += tri([[CX - R - 30, CY - R * 0.62], [CX - R - 112, CY - R * 0.18], [CX - R - 26, CY - R * 0.02]]);
  s += tri([[CX + R + 30, CY - R * 0.62], [CX + R + 112, CY - R * 0.18], [CX + R + 26, CY - R * 0.02]]);
  s += tri([[CX - R + 10, CY + R + 6], [CX - 0.6 * R, CY + 0.66 * R], [CX - 0.42 * R, CY + R + 20]]);
  s += tri([[CX + R - 10, CY + R + 6], [CX + 0.6 * R, CY + 0.66 * R], [CX + 0.42 * R, CY + R + 20]]);

  // ---- centre dial
  s += `<circle cx="${f(CX)}" cy="${f(CY)}" r="${f(R + 12)}" fill="#D9DEE3"/><circle cx="${f(CX)}" cy="${f(CY)}" r="${f(R + 4)}" fill="#3B4046"/>`;
  s += `<circle cx="${f(CX)}" cy="${f(CY)}" r="${f(R)}" fill="${C.chap}"/>`;
  // speed: 0 at -131°, 550 at +131°
  const spA = v => -131 + 262 * v / 550;
  for (let v = 0; v <= 550; v += 10) s += tick(CX, CY, R * 0.70, R * (v % 50 ? 0.74 : 0.78), spA(v), v % 50 ? 2 : 4, C.inkCool, v % 50 ? 0.6 : 1);
  for (let v = 0; v <= 550; v += 50) { const [x, y] = P(CX, CY, R * 0.87, spA(v)); T(String(v), x, y + R * 0.045, R * 0.105, { weight: 700, color: C.ink }); }
  // rev ring 0..10 over 270°
  const rvA = k => -135 + 27 * k;
  s += `<circle cx="${f(CX)}" cy="${f(CY)}" r="${f(R * 0.68)}" fill="${C.revring}"/><circle cx="${f(CX)}" cy="${f(CY)}" r="${f(R * 0.48)}" fill="url(#faceG)"/>`;
  s += `<path d="${arc(CX, CY, R * 0.665, rvA(9.25), rvA(10))}" stroke="${st.limiter ? C.redGlow : C.red}" stroke-width="8" fill="none"/>`;
  for (let k = 0; k <= 10; k += 0.5) s += tick(CX, CY, R * 0.60, R * (k % 1 ? 0.63 : 0.66), rvA(k), k % 1 ? 2 : 3, k >= 9.5 ? C.red : C.revnum);
  for (let k = 1; k <= 10; k++) { const [x, y] = P(CX, CY, R * 0.545, rvA(k)); T(String(k), x, y + R * 0.028, R * 0.062, { weight: 600, color: k === 10 ? C.red : C.revnum }); }
  // house shift strip: 7 jewels set in the rev ring between 7 and 9 thousand (dark until alert)
  const nJ = 7;
  for (let i = 0; i < nJ; i++) { const k = 7.0 + i * (2.0 / (nJ - 1)); const [x, y] = P(CX, CY, R * 0.635, rvA(k) + 0.0); }
  // skeleton movement inside 0.45R: wheels, X bridge, jewels, square block
  const wr = R * 0.095;
  [[0, 0.27], [90, 0.27], [180, 0.27]].forEach(([a, rr], i) => { const [x, y] = P(CX, CY, R * rr, a); s += wheel(x, y, wr, 16, st.wheelRot * (i % 2 ? -1 : 1), '#8E949B'); });
  for (const a of [45, 135, 225, 315]) { const [x, y] = P(CX, CY, R * 0.47, a); s += `<line x1="${f(CX)}" y1="${f(CY)}" x2="${f(x)}" y2="${f(y)}" stroke="url(#tiG)" stroke-width="${f(R * 0.085)}" stroke-linecap="butt"/>`; }
  s += `<rect x="${f(CX - R * 0.07)}" y="${f(CY - R * 0.07)}" width="${f(R * 0.14)}" height="${f(R * 0.14)}" rx="4" fill="#B5BAC0"/>`;
  [[0, 0.27], [90, 0.27], [180, 0.27]].forEach(([a, rr]) => { const [x, y] = P(CX, CY, R * rr, a); s += jewel(x, y, R * 0.028, false); });
  // logo zone at 9 o'clock in the skeleton (real EB cut-out): driven car's brand
  const [lx, ly] = P(CX, CY, R * 0.27, 270);
  s += `<rect x="${f(lx - 26)}" y="${f(ly - 14)}" width="52" height="28" rx="3" fill="none" stroke="#7A8088" stroke-width="2" stroke-dasharray="4 3"/>`;
  T('LOGO', lx, ly + 5, 13, { weight: 600, color: '#7A8088' });
  // jewel strip (on top of rev ring), lit progressively from shift_rpm
  for (let i = 0; i < nJ; i++) {
    const k = 7.0 + i * (2.0 / (nJ - 1)); const [x, y] = P(CX, CY, R * 0.655, rvA(k));
    const lit = st.limiter ? st.strobeOn : st.rpm / 1000 >= k;
    s += jewel(x, y, R * 0.022, lit, accent, true);
  }
  // labels
  T('KM/H', ...P(CX, CY, R * 0.66, -118), R * 0.035, { weight: 600, color: C.revnum });
  T('TOURS MINUTE X1000', CX, CY + R * 0.43, R * 0.034, { weight: 600, color: C.revnum, ls: 1 });
  // D-window at 6 o'clock
  const wy0 = CY + R * 0.57, wy1 = CY + R * 0.97, ww = R * 1.16;
  s += `<path d="M${f(CX - ww / 2)} ${f(wy0)} L${f(CX + ww / 2)} ${f(wy0)} L${f(CX + ww / 2 - 18)} ${f(wy1 - 30)} Q${f(CX)} ${f(wy1 + 14)} ${f(CX - ww / 2 + 18)} ${f(wy1 - 30)} Z" fill="${C.win}" stroke="#55595F" stroke-width="2"/>`;
  T(st.gear, CX - ww * 0.34, wy0 + (wy1 - wy0) * 0.60, R * 0.12, { weight: 600, color: C.inkCool });
  T(String(Math.round(st.kmh)).padStart(3, '0'), CX + 6, wy0 + (wy1 - wy0) * 0.62, R * 0.20, { weight: 600, color: '#EDEFF0', font: 'Saira Condensed' });
  T('km/h', CX + 6, wy0 + (wy1 - wy0) * 0.86, R * 0.045, { weight: 500, color: C.revnum });
  // hands: rpm (short) then speed (long)
  s += hand(CX, CY, R * 0.50, R * 0.08, rvA(st.rpm / 1000), 7, C.ink);
  s += hand(CX, CY, R * 0.80, R * 0.12, spA(st.kmh), 8, C.ink);
  s += `<circle cx="${f(CX)}" cy="${f(CY)}" r="13" fill="#D9DEE3" stroke="#6A7077" stroke-width="2"/>`;
  s += `<circle cx="${f(CX)}" cy="${f(CY)}" r="${f(R)}" fill="url(#glassG)"/>`;

  // ---- left clover satellite: TEMP (two hands), CHARGE -> boost stand-in, CARBURANT fuel
  s += `<circle cx="${f(L.x)}" cy="${f(L.y)}" r="${f(L.r + 10)}" fill="#D2D7DC"/><circle cx="${f(L.x)}" cy="${f(L.y)}" r="${f(L.r)}" fill="#111316"/>`;
  const sr = 0.057 * W;
  const subs = [
    { x: L.x - L.r * 0.40, y: L.y - L.r * 0.34, kind: 'temp' },
    { x: L.x + L.r * 0.42, y: L.y - L.r * 0.30, kind: 'boost' },
    { x: L.x + L.r * 0.05, y: L.y + L.r * 0.48, kind: 'fuel' },
  ];
  for (const d of subs) {
    s += `<circle cx="${f(d.x)}" cy="${f(d.y)}" r="${f(sr + 5)}" fill="#8C9298"/><circle cx="${f(d.x)}" cy="${f(d.y)}" r="${f(sr)}" fill="url(#faceG)"/>`;
    if (d.kind === 'temp') {
      for (let k = 0; k <= 8; k++) { const a = -90 + k * 22.5; s += tick(d.x, d.y, sr * 0.80, sr * 0.95, a, 2, k >= 7 ? C.red : C.inkCool); }
      for (let k = 0; k <= 8; k++) { const a = -90 - k * 22.5; s += tick(d.x, d.y, sr * 0.80, sr * 0.95, a, 2, k >= 7 ? C.red : C.inkCool); }
      T('50°', d.x - sr * 0.55, d.y - sr * 0.02, sr * 0.2, { color: C.inkCool }); T('130°', d.x + sr * 0.48, d.y - sr * 0.08, sr * 0.2, { color: C.red });
      T('FRONT', d.x, d.y - sr * 0.4, sr * 0.13, { color: C.revnum }); T('REAR', d.x, d.y + sr * 0.5, sr * 0.13, { color: C.revnum });
      s += hand(d.x, d.y, sr * 0.78, sr * 0.1, -90 + 180 * st.tF, 3, C.ink, false);
      s += hand(d.x, d.y, sr * 0.78, sr * 0.1, -90 - 180 * st.tR + 360, 3, C.ink, false);
    } else {
      for (let k = 0; k <= 4; k++) s += tick(d.x, d.y, sr * 0.78, sr * 0.95, -120 + 60 * k, 2.5, k === 0 ? C.red : C.inkCool);
      const lab = d.kind === 'fuel' ? ['0', '1/4', '1/2', '3/4', '1'] : ['0', '0.5', '1.0', '1.5', '2.0'];
      [0, 2, 4].forEach(k => { const [x, y] = P(d.x, d.y, sr * 0.55, -120 + 60 * k); T(lab[k], x, y + 5, sr * 0.2, { color: k === 0 ? C.red : C.inkCool }); });
      T(d.kind === 'fuel' ? 'CARBURANT' : 'BOOST BAR', d.x, d.y + sr * 0.78, sr * 0.13, { color: C.revnum, ls: 1 });
      const v = d.kind === 'fuel' ? st.fuel : st.boost / 2;
      s += hand(d.x, d.y, sr * 0.8, sr * 0.12, -120 + 240 * v, 3.5, C.ink, false);
    }
    s += `<circle cx="${f(d.x)}" cy="${f(d.y)}" r="5" fill="#C9CDD2"/>`;
  }
  T('HORLOGERIE SUISSE', ...P(L.x, L.y, L.r * 0.93, -118), L.r * 0.07, { color: '#5E636A', rot: -28, ls: 1 });
  s += `<circle cx="${f(L.x)}" cy="${f(L.y)}" r="${f(L.r)}" fill="url(#glassG)"/>`;

  // ---- right satellite: power (V16 hand) and torque (EV-scale hand stand-in)
  s += `<circle cx="${f(Rt.x)}" cy="${f(Rt.y)}" r="${f(Rt.r + 10)}" fill="#D2D7DC"/><circle cx="${f(Rt.x)}" cy="${f(Rt.y)}" r="${f(Rt.r)}" fill="#0E1013"/>`;
  for (const a of [45, 135, 225, 315]) { const [x, y] = P(Rt.x, Rt.y, Rt.r * 0.45, a); s += `<line x1="${f(Rt.x)}" y1="${f(Rt.y)}" x2="${f(x)}" y2="${f(y)}" stroke="url(#tiG)" stroke-width="${f(Rt.r * 0.08)}"/>`; }
  for (const a of [0, 90, 180, 270]) { const [x, y] = P(Rt.x, Rt.y, Rt.r * 0.3, a); s += jewel(x, y, Rt.r * 0.045, false); }
  const pA = v => -140 + 280 * v / 1000;
  for (let v = 0; v <= 1000; v += 25) s += tick(Rt.x, Rt.y, Rt.r * 0.80, Rt.r * (v % 100 ? 0.86 : 0.92), pA(v), v % 100 ? 1.5 : 3, C.inkCool);
  for (let v = 200; v <= 1000; v += 200) { const [x, y] = P(Rt.x, Rt.y, Rt.r * 0.70, pA(v)); T(String(v), x, y + 6, Rt.r * 0.10, { color: C.inkCool, rot: pA(v) }); }
  s += `<path d="${arc(Rt.x, Rt.y, Rt.r * 0.56, -140, -110)}" stroke="${C.cyan}" stroke-width="5" fill="none"/>`;
  T('CHARGE', ...P(Rt.x, Rt.y, Rt.r * 0.48, -150), Rt.r * 0.065, { color: C.cyan });
  T('PUISSANCE V16', Rt.x, Rt.y + Rt.r * 0.78, Rt.r * 0.09, { color: C.inkCool, ls: 1 });
  T(st.pwrUnit, Rt.x, Rt.y + Rt.r * 0.62, Rt.r * 0.065, { color: C.revnum });
  s += hand(Rt.x, Rt.y, Rt.r * 0.55, Rt.r * 0.1, pA(st.torque), 4, C.inkCool, false);
  s += hand(Rt.x, Rt.y, Rt.r * 0.85, Rt.r * 0.12, pA(st.power), 5, C.ink);
  s += `<circle cx="${f(Rt.x)}" cy="${f(Rt.y)}" r="8" fill="#D9DEE3"/>`;
  s += `<circle cx="${f(Rt.x)}" cy="${f(Rt.y)}" r="${f(Rt.r)}" fill="url(#glassG)"/>`;
  // envelope guide
  s += `<rect x="1200" y="1515" width="1440" height="560" fill="none" stroke="#2C6E8A" stroke-width="2" stroke-dasharray="12 8" opacity="0.8"/>`;
  s += `<circle cx="1920" cy="1835" r="6" fill="#2C6E8A"/>`;
  return { geom: s, texts: texts.slice() };
}

const states = [
  { id: '01_idle', title: 'Idle (P, 0 km/h, 850 rpm; movement still)', gear: 'N', kmh: 0, rpm: 850, power: 30, torque: 60, fuel: 0.78, boost: 0.0, tF: 0.15, tR: 0.15, glat: 0, limiter: false, wheelRot: 0, pwrUnit: 'HP' },
  { id: '02_mid_cruise', title: 'Mid cruise (4th, 128 km/h, 4,200 rpm)', gear: '4', kmh: 128, rpm: 4200, power: 260, torque: 340, fuel: 0.62, boost: 0.6, tF: 0.45, tR: 0.5, glat: 0.2, limiter: false, wheelRot: 22, pwrUnit: 'HP' },
  { id: '03_redline_strobe', title: 'Redline strobe (5th, 262 km/h, limiter; strip on-phase)', gear: '5', kmh: 262, rpm: 9700, power: 940, torque: 610, fuel: 0.55, boost: 1.8, tF: 0.6, tR: 0.66, glat: 0.1, limiter: true, strobeOn: true, wheelRot: 41, pwrUnit: 'HP' },
  { id: '04_drift_braking', title: 'Drift + braking (3rd, 96 km/h, 5,600 rpm, light swung by lateral G)', gear: '3', kmh: 96, rpm: 5600, power: 120, torque: 280, fuel: 0.5, boost: 0.2, tF: 0.72, tR: 0.9, glat: 1.3, limiter: false, wheelRot: 63, pwrUnit: 'HP' },
];
fs.mkdirSync(OUT, { recursive: true });
const all = [];
for (const st of states) {
  const { geom, texts } = state(st);
  const txt = texts.map(t => `<text x="${f(t.x)}" y="${f(t.y)}" font-family="${t.font}" font-weight="${t.weight}" font-size="${f(t.size)}" fill="${t.color}" fill-opacity="${t.op}" text-anchor="${t.anchor}" letter-spacing="${t.ls}"${t.rot ? ` transform="rotate(${f(t.rot)} ${f(t.x)} ${f(t.y)})"` : ''}>${t.str}</text>`).join('');
  const b64 = p => fs.readFileSync(OUT + '/' + p).toString('base64'); const fontCss = `<style>@font-face{font-family:'Barlow Semi Condensed';src:url(data:font/ttf;base64,${b64('BSC.ttf')})}@font-face{font-family:'Saira Condensed';src:url(data:font/ttf;base64,${b64('SC.ttf')})}</style>`;
  fs.writeFileSync(`${OUT}/${st.id}.svg`, `<svg xmlns="http://www.w3.org/2000/svg" width="3840" height="2160" viewBox="0 0 3840 2160">${fontCss}${geom}${txt}</svg>`);
  all.push({ id: st.id, title: st.title, geom: `<svg xmlns="http://www.w3.org/2000/svg" width="3840" height="2160" viewBox="0 0 3840 2160">${geom}</svg>`, texts });
}
fs.writeFileSync(`${OUT}/penpot.json`, JSON.stringify(all));
console.log('ok', all.map(a => [a.id, a.geom.length, a.texts.length]));
