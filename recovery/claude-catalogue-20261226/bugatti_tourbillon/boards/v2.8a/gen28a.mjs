// BugattiTourbillon board v2.8 (orch-hypercar gate pre-walk at b40389d2, 2026-12-16 11:45; fixes on the board first):
// static print at or under 0.20 luminance (V11/OOP5: ticks, numerals, labels, hub); the 4th wheel and ruby at 9 o'clock with
// the logo beside it, no rimmed box (ref04, AHP3/AHP12); a polished turned hub on a square plate and a brushed-steel X bridge
// (ref02, ref04, AHP4); speed ticks stop short of the rubies (V18); the red inlay steady on the limiter (only the rubies flash);
// the gear pulses at 2 Hz on the limiter (RL20, HeroGear); speed digits bold, leading zeros 0.6 (V6 idle contrast);
// speed hand to 0.84R (ref02 protractor); left dial: two white batons and a coolant icon on the temperature sub-dial (no F/R/°C),
// BOOST/CARBURANT off their rims, HORLOGERIE SUISSE at -137°, fuel hand dimmed at a full tank; right dial: wheels under its
// four rubies, inner numerals 2/4/6/8/10.
// v2.7 (TJX 2026-12-16: "dont drift from the real one needs 1:1 we do mph"; from gen26).
// Changes from v2.6, each to the real car (references 02, 07, 09, 12): the MPH dial 0-360 with numerals every 30
// (Bugatti's VP1 MPH plate), MPH printed small between 0 and 30; the window as the real one (speed centred,
// leading zeros dimmed, the gear letter small at the left, the unit under the speed); every hand white (polished
// steel with a lume insert), no accent tip and no dark stem.
// v2.6: R0 HOLD on RL4: limiter on-phase white-hot + inlay full; from gen25 v2.5b
// BugattiTourbillon board v2 generator (fix round on orch-reviewers' findings of 2026-12-01).
// Changes from v1.1: gear leads the window (cap >= 57 px); hands told apart (speed: dark stem + lume beyond 0.70R;
// rpm: 0.60R + accent tip); jewel strip in the rev track (16 px, smoked until lit); housing fits 1515..2075;
// dark flats with bright chamfers; four wheels, racks and pinions; torque scale; raised rev ring; no CHARGE arc.
import fs from 'node:fs';
const OUT = process.argv[2], FONTS = process.argv[3];
const W = 1000, CX = 1920, TOP = 1515 + 24;
const R = 0.21 * W, CY = TOP + 0.22 * W, SY = CY + 0.14 * W;
const L = { x: CX - 0.35 * W, y: SY, r: 0.14 * W }, Rt = { x: CX + 0.35 * W, y: SY, r: 0.135 * W };
const PRINT = '#7C7970', PRINT_MINOR = '#4E4D4A', REVNUM = '#767A7E', LABEL = '#6E7276', BRIDGE_HI = '#7E8388', BRIDGE_LO = '#3C4045';   // v2.8: static print at or under 0.20 luminance
const C = { face: '#08090B', chap: '#1E2024', revring: '#2C2F34', ink: '#F4ECD8', inkCool: '#CFCFCB', revnum: '#A4AAB0', red: '#E0262C', ruby: '#B4204C', rubyHi: '#E0507A', accent: '#E6B450', lume: '#F4ECD8' };
const rad = d => d * Math.PI / 180, f = n => n.toFixed(1);
const P = (cx, cy, r, deg) => [cx + r * Math.sin(rad(deg)), cy - r * Math.cos(rad(deg))];
const arc = (cx, cy, r, a0, a1) => { const [x0, y0] = P(cx, cy, r, a0), [x1, y1] = P(cx, cy, r, a1); return `M${f(x0)} ${f(y0)} A${f(r)} ${f(r)} 0 ${Math.abs(a1 - a0) > 180 ? 1 : 0} 1 ${f(x1)} ${f(y1)}`; };
const tick = (cx, cy, r0, r1, a, w, col, op = 1) => { const [x0, y0] = P(cx, cy, r0, a), [x1, y1] = P(cx, cy, r1, a); return `<line x1="${f(x0)}" y1="${f(y0)}" x2="${f(x1)}" y2="${f(y1)}" stroke="${col}" stroke-width="${w}" stroke-opacity="${op}"/>`; };
const T = (str, x, y, size, o = {}) => `<text x="${f(x)}" y="${f(y)}" font-family="${o.font || 'Barlow Semi Condensed'}" font-weight="${o.w || 600}" font-size="${f(size)}" fill="${o.c || C.ink}" fill-opacity="${o.op ?? 1}" text-anchor="${o.a || 'middle'}" letter-spacing="${o.ls || 0}"${o.rot ? ` transform="rotate(${f(o.rot)} ${f(x)} ${f(y)})"` : ''}${o.glow ? ` style="filter:drop-shadow(0 0 4px rgba(244,226,190,0.45))"` : ''}>${str}</text>`;
function wheel(cx, cy, r, z, rot, col = '#9AA0A7') {   // involute-like teeth, crossed spokes, jewel bearing
  let d = '';
  for (let i = 0; i < z; i++) { const a = rot + i * 360 / z, h = 360 / z; const p = [P(cx, cy, r - 1.5, a - h * 0.32), P(cx, cy, r + 2.5, a - h * 0.18), P(cx, cy, r + 2.5, a + h * 0.18), P(cx, cy, r - 1.5, a + h * 0.32)]; d += (i ? 'L' : 'M') + p.map(q => `${f(q[0])} ${f(q[1])}`).join(' L') + ' '; }
  let s = `<path d="${d}Z" fill="${col}"/><circle cx="${f(cx)}" cy="${f(cy)}" r="${f(r * 0.78)}" fill="#0B0C0E"/><circle cx="${f(cx)}" cy="${f(cy)}" r="${f(r * 0.78)}" fill="none" stroke="${col}" stroke-width="2.5"/>`;
  for (let k = 0; k < 4; k++) s += tick(cx, cy, r * 0.18, r * 0.78, rot + 45 + k * 90, 3.5, col);
  return s;
}
function jewel(x, y, r, mode, accent) {   // mode: 'ruby' | 'off' | 'lit'
  const id = `j${Math.round(x)}_${Math.round(y)}`;
  const st = mode === 'hot' ? ['#FFFFFF', '#FFE4EA', '#B4204C'] : mode === 'lit' ? ['#FFE6EE', accent, '#8A1030'] : mode === 'off' ? ['#3A1A22', '#1A080E', '#060203'] : [C.rubyHi, C.ruby, '#4A0A1E'];
  return `<defs><radialGradient id="${id}" cx="0.38" cy="0.32" r="0.75"><stop offset="0" stop-color="${st[0]}"/><stop offset="0.45" stop-color="${st[1]}"/><stop offset="1" stop-color="${st[2]}"/></radialGradient></defs>` +
    `<circle cx="${f(x)}" cy="${f(y)}" r="${f(r + (r < 4 ? 0.6 : 1.5))}" fill="${mode === 'ruby' ? '#8A8F96' : '#1C1D20'}"/><circle cx="${f(x)}" cy="${f(y)}" r="${f(r)}" fill="url(#${id})"/>` + (mode === 'lit' ? `<circle cx="${f(x)}" cy="${f(y)}" r="${f(r * 1.35)}" fill="${accent}" opacity="0.25"/>` : mode === 'hot' ? `<circle cx="${f(x)}" cy="${f(y)}" r="${f(r * 1.6)}" fill="#FFE4EA" opacity="0.30"/>` : '');   // v2.6: limiter on-phase white-hot, ruby rim kept
}
function hand(cx, cy, len, tail, deg, w, tipFrom, tipCol, hair = true, tipW = null) {
  const [x1, y1] = P(cx, cy, len, deg), [x0, y0] = P(cx, cy, -tail, deg), [tx, ty] = P(cx, cy, tipFrom, deg);
  return `<line x1="${f(x0 + 3)}" y1="${f(y0 + 5)}" x2="${f(x1 + 3)}" y2="${f(y1 + 5)}" stroke="#000" stroke-width="${w + 3}" stroke-opacity="0.55" stroke-linecap="round"/>` +
    `<line x1="${f(x0)}" y1="${f(y0)}" x2="${f(x1)}" y2="${f(y1)}" stroke="#A9AFB6" stroke-width="${w}" stroke-linecap="round"/>` +
    (hair ? `<line x1="${f(x0)}" y1="${f(y0)}" x2="${f(x1)}" y2="${f(y1)}" stroke="#B8BDC3" stroke-width="1.2" stroke-opacity="0.8"/>` : '') +
    `<line x1="${f(tx)}" y1="${f(ty)}" x2="${f(x1)}" y2="${f(y1)}" stroke="${tipCol}" stroke-width="${f(tipW || w * 0.7)}" stroke-linecap="round"/>`;
}
function state(st) {
  const accent = C.accent, light = -45 + 25 * st.glat;   // VirtualLight: -135° + 25° x gLat (CATALOG, Rules)
  const [gx1, gy1] = P(0.5, 0.5, 0.5, light + 180), [gx2, gy2] = P(0.5, 0.5, 0.5, light);
  let s = `<defs>
<linearGradient id="cham" x1="${f(gx2)}" y1="${f(gy2)}" x2="${f(gx1)}" y2="${f(gy1)}"><stop offset="0" stop-color="#A9AFB5"/><stop offset="0.5" stop-color="#5E646B"/><stop offset="1" stop-color="#2E3237"/></linearGradient>
<linearGradient id="flat" x1="${f(gx2)}" y1="${f(gy2)}" x2="${f(gx1)}" y2="${f(gy1)}"><stop offset="0" stop-color="#2A2D31"/><stop offset="1" stop-color="#121417"/></linearGradient>
<radialGradient id="faceG" cx="0.5" cy="0.45" r="0.6"><stop offset="0" stop-color="#101215"/><stop offset="1" stop-color="${C.face}"/></radialGradient>
<linearGradient id="tiG" x1="0" y1="0" x2="1" y2="1"><stop offset="0" stop-color="#5E646B"/><stop offset="0.5" stop-color="#4E535A"/><stop offset="1" stop-color="#2E3237"/></linearGradient>
<linearGradient id="chaton" x1="${f(gx2)}" y1="${f(gy2)}" x2="${f(gx1)}" y2="${f(gy1)}"><stop offset="0" stop-color="#F2D79A"/><stop offset="0.5" stop-color="#B08A4A"/><stop offset="1" stop-color="#4A3418"/></linearGradient>
<filter id="washBlur" x="-60%" y="-60%" width="220%" height="220%"><feGaussianBlur stdDeviation="6"/></filter>
<path id="engr" d="${arc(L.x, L.y, L.r + 6.5, -170, -104)}"/><path id="engr2" d="${(() => { const r = L.r + 13, [x0, y0] = P(L.x, L.y, r, 165), [x1, y1] = P(L.x, L.y, r, 70); return `M${f(x0)} ${f(y0)} A${f(r)} ${f(r)} 0 0 0 ${f(x1)} ${f(y1)}`; })()}"/>
</defs><rect width="3840" height="2160" fill="#000"/>`;
  // housing: one union; a bright chamfer only round the outside (hull +4 under hull 0), dark brushed flats
  const hull = pad => { const cR = R + 30 + pad, lR = L.r + 22 + pad, rR = Rt.r + 22 + pad;
    return `<circle cx="${f(CX)}" cy="${f(CY)}" r="${f(cR)}"/><circle cx="${f(L.x)}" cy="${f(L.y)}" r="${f(lR)}"/><circle cx="${f(Rt.x)}" cy="${f(Rt.y)}" r="${f(rR)}"/>` +
      `<path d="M${f(L.x)} ${f(L.y - lR)} C${f(L.x + 40)} ${f(CY - cR * 0.62)} ${f(CX - R * 0.9)} ${f(CY - cR)} ${f(CX)} ${f(CY - cR)} C${f(CX + R * 0.9)} ${f(CY - cR)} ${f(Rt.x - 40)} ${f(CY - cR * 0.62)} ${f(Rt.x)} ${f(Rt.y - rR)} L${f(Rt.x)} ${f(Rt.y + rR)} C${f(Rt.x - 140)} ${f(Rt.y + rR - 10)} ${f(CX + 150)} ${f(CY + cR - 6)} ${f(CX)} ${f(CY + cR + 4)} C${f(CX - 150)} ${f(CY + cR - 6)} ${f(L.x + 140)} ${f(L.y + lR - 10)} ${f(L.x)} ${f(L.y + lR)} Z"/>`; };
  s += `<g fill="#000" opacity="0.7" transform="translate(0 12)">${hull(4)}</g><g fill="url(#cham)">${hull(4)}</g><g fill="url(#flat)">${hull(0)}</g>`;
  const tri = pts => `<path d="M${pts.map(p => p.map(f).join(' ')).join(' L')} Z" fill="#000" stroke="url(#cham)" stroke-width="3.5" stroke-linejoin="round"/>`;
  s += tri([[CX - R - 30, CY - R * 0.62], [CX - R - 108, CY - R * 0.18], [CX - R - 26, CY - R * 0.02]]) + tri([[CX + R + 30, CY - R * 0.62], [CX + R + 108, CY - R * 0.18], [CX + R + 26, CY - R * 0.02]]);
  s += tri([[CX - R + 10, CY + R + 4], [CX - 0.6 * R, CY + 0.66 * R], [CX - 0.42 * R, CY + R + 16]]) + tri([[CX + R - 10, CY + R + 4], [CX + 0.6 * R, CY + 0.66 * R], [CX + 0.42 * R, CY + R + 16]]);
  // ---- centre dial: stepped polished bezel (bright only at its edge)
  s += `<circle cx="${f(CX)}" cy="${f(CY)}" r="${f(R + 12)}" fill="url(#cham)"/><circle cx="${f(CX)}" cy="${f(CY)}" r="${f(R + 8)}" fill="#1A1C1F"/><circle cx="${f(CX)}" cy="${f(CY)}" r="${f(R + 3)}" fill="none" stroke="#6A7077" stroke-width="1.5"/>`;
  s += `<circle cx="${f(CX)}" cy="${f(CY)}" r="${f(R)}" fill="${C.chap}"/>`;
  const spA = v => -131 + 262 * v / 360;   // v2.7: the MPH dial, 0-360
  const rubyA0 = -135 + 27 * st.shiftK - 2.5, rubyA1 = -135 + 27 * st.limK + 2.5;   // v2.8 (V18): ticks across the ruby row start past the chatons
  for (let v = 0; v <= 360; v += 10) { const a = spA(v), r0 = a >= rubyA0 && a <= rubyA1 ? R * 0.68 + 9 : R * 0.70; s += tick(CX, CY, r0, R * (v % 30 ? 0.74 : 0.78), a, v % 30 ? 2 : 4, v % 30 ? PRINT_MINOR : PRINT); }
  for (let v = 0; v <= 360; v += 30) { const [x, y] = P(CX, CY, R * 0.87, spA(v)); s += T(String(v), x, y + R * 0.045, R * 0.105, { w: 700, c: PRINT }); }   // backlit ceramic numerals
  { const a = spA(15), [x, y] = P(CX, CY, R * 0.905, a); s += T('MPH', x, y + 4, 11.4, { c: LABEL, ls: 0.7, rot: a + 180 }); }   // v2.7: the unit between 0 and 30, tops to the centre
  // raised rev ring: drop shadow + bright top edge
  const rvA = k => -135 + 27 * k;
  s += `<circle cx="${f(CX + 3)}" cy="${f(CY + 5)}" r="${f(R * 0.68)}" fill="#000" opacity="0.6"/><circle cx="${f(CX)}" cy="${f(CY)}" r="${f(R * 0.68)}" fill="${C.revring}"/>`;
  s += `<path d="${arc(CX, CY, R * 0.675, -150, 20)}" stroke="#AEB4BA" stroke-width="2" fill="none" opacity="0.7"/>`;
  s += `<circle cx="${f(CX)}" cy="${f(CY)}" r="${f(R * 0.48)}" fill="url(#faceG)"/>`;
  // v2.5 (R0, RL15): the red sector is engraved on the chapter ring from LIVE shift_rpm to limiter_rpm (no painted 9.25–10);
  // a thin inlaid red line, one stop under the stones, so in squint the lit rubies and the sector are two masses (fix 6).
  s += `<path d="${arc(CX, CY, R * 0.695, rvA(st.shiftK), rvA(st.limK))}" stroke="${C.red}" stroke-width="${st.limiter ? 4 : 3}" stroke-opacity="${st.limiter ? 1 : 0.55}" fill="none"/>`;   // v2.8: the inlay full and steady through the limiter (only the rubies flash)
  for (let k = 0; k <= 10; k += 0.5) if (k < st.shiftK - 0.05 || k > st.limK + 0.05) s += tick(CX, CY, R * 0.60, R * (k % 1 ? 0.63 : 0.66), rvA(k), k % 1 ? 2 : 3, k >= st.shiftK ? C.red : REVNUM);
  for (let k = 1; k <= 10; k++) { const [x, y] = P(CX, CY, R * 0.545, rvA(k)); s += T(String(k), x, y + R * 0.035, R * 0.085, { c: k >= st.shiftK ? C.red : REVNUM }); }
  // skeleton: four wheels (12/3/6/9) with jewels, a pinion and a rack driving the rpm hand, X bridge, EB cut-out (logo) in the block
  const wr = R * 0.095;
  s += wheel(CX, CY, R * 0.30 - wr - 1, 40, -st.rot * 0.5, '#7E848B');   // 10: centre wheel on the hub meshing the train (the link to the hands)
  [0, 90, 180].forEach((a, i) => { const [x, y] = P(CX, CY, R * 0.30, a); s += wheel(x, y, wr, 24, st.rot); });
  const [pxx, pyy] = P(CX, CY, R * 0.30, 0); { const pr = wr * 0.5, qx = pxx + wr * 1.5, qy = pyy + wr * 0.55; let d = ''; for (let i = 0; i < 10; i++) { const a = -st.rot * 1.8 + i * 36; const p = [P(qx, qy, pr - 2, a - 10), P(qx, qy, pr + 3, a - 6), P(qx, qy, pr + 3, a + 6), P(qx, qy, pr - 2, a + 10)]; d += (i ? 'L' : 'M') + p.map(q => `${f(q[0])} ${f(q[1])}`).join(' L') + ' '; } s += `<path d="${d}Z" fill="#B8BDC3"/><circle cx="${f(qx)}" cy="${f(qy)}" r="3" fill="#2A2D31"/>`; }   // pinion meshing the 12 o'clock wheel
  const rackX = CX + R * 0.30 + wr - 1, rackY0 = CY - R * 0.14 + st.rack * 0.4, rackY1 = rackY0 + R * 0.28;     // vertical rack beside the 3 o'clock wheel
  let rack = `<rect x="${f(rackX + 4)}" y="${f(rackY0)}" width="6" height="${f(rackY1 - rackY0)}" fill="#9AA0A7"/>`; for (let y = rackY0; y < rackY1; y += 6) rack += `<rect x="${f(rackX)}" y="${f(y)}" width="4" height="3" fill="#9AA0A7"/>`; s += rack;
  for (const a of [45, 135, 225, 315]) { const [x, y] = P(CX, CY, R * 0.47, a); const lit = Math.max(0, Math.cos(rad(a - light))); s += `<line x1="${f(CX)}" y1="${f(CY)}" x2="${f(x)}" y2="${f(y)}" stroke="${BRIDGE_LO}" stroke-width="${f(R * 0.08 + 2)}" stroke-linecap="square"/><line x1="${f(CX)}" y1="${f(CY)}" x2="${f(x)}" y2="${f(y)}" stroke="${BRIDGE_HI}" stroke-width="${f(R * 0.08 - 2)}" stroke-opacity="${f(0.75 + 0.25 * lit)}"/>`;   // v2.8: brushed steel (ref02), body at or under 0.20
    for (let k = -3; k <= 3; k++) { const o = k * R * 0.011, nx = Math.cos(rad(a)), ny = Math.sin(rad(a)); s += `<line x1="${f(CX + o * nx)}" y1="${f(CY + o * ny)}" x2="${f(x + o * nx)}" y2="${f(y + o * ny)}" stroke="#9CA1A6" stroke-width="0.6" stroke-opacity="${f(0.10 + 0.25 * lit)}"/>`; } }
  [0, 90, 180].forEach(a => { const [x, y] = P(CX, CY, R * 0.30, a); s += jewel(x, y, R * 0.028, 'ruby'); });
  { const [x, y] = P(CX, CY, R * 0.42, 270); s += `<circle cx="${f(x)}" cy="${f(y)}" r="${f(R * 0.045)}" fill="${BRIDGE_LO}" stroke="${BRIDGE_HI}" stroke-width="1.2"/>` + jewel(x, y, R * 0.028, 'ruby'); }   // v2.8: the 4th ruby at 9 o'clock in its own jewel setting, the logo beside it (ref04)
  { // v2.8: the square hub plate with a polished turned centre (ref04), no rimmed logo box; the logo (the car's, at or under 0.20) beside the 9 o'clock ruby
    s += `<rect x="${f(CX - 22)}" y="${f(CY - 22)}" width="44" height="44" rx="6" fill="${BRIDGE_LO}" stroke="${BRIDGE_HI}" stroke-width="1.5"/>`;
    for (let r = 15; r > 2; r -= 2.5) s += `<circle cx="${f(CX)}" cy="${f(CY)}" r="${f(r)}" fill="none" stroke="${r % 5 < 2.5 ? '#6E7378' : '#3E4247'}" stroke-width="1.4"/>`;
    { const [hx, hy] = P(CX, CY, 9, light); s += `<ellipse cx="${f(hx)}" cy="${f(hy)}" rx="7" ry="3" fill="#B8BDC2" opacity="0.35" transform="rotate(${f(light + 90)} ${f(hx)} ${f(hy)})"/>`; }
    if (!st.name) s += T('PORSCHE', CX - 52, CY + 2.5, 7, { c: LABEL, w: 700, ls: 0.6 });
    s += '' + `<rect x="${f(CX - 74)}" y="${f(CY - 22)}" width="44" height="44" fill="none" stroke="#2C6E8A" stroke-width="0.8" stroke-dasharray="3 3" class="guide"/>`; }   // logo zone 44x44 (guide only)
  // jewel strip: 7 stones in the rev track at 7–9k, 16 px, smoked until lit; thresholds follow the car's shift rpm (board: 9,000)
  // v2.5 (R0 section 7, RL4): seven rubies set in gold chatons ON the chapter ring, the first at live shift_rpm, the last at limiter_rpm.
  // rest: all smoked; build-up: 2 / 4 / 6 light at 0.75 / 0.85 / 0.93 of shift; shift: all 7 steady; limiter: all 7 strobe.
  { const rr = st.rpm / 1000 / st.shiftK, nLit = st.limiter ? (st.strobeOn ? 7 : 0) : rr >= 1 ? 7 : rr >= 0.93 ? 6 : rr >= 0.85 ? 4 : rr >= 0.75 ? 2 : 0;
    // v2.5b: one row on the chapter ring's outer edge, the stones sized to the live band (no pavé cluster):
    // a narrow band gives a fine jewelled arc, a wide one bigger stones; never a stack of beads.
    const rr0 = R * 0.68, pitch = rr0 * rad(27 * (st.limK - st.shiftK) / 6), sr = Math.min(4.4, pitch * 0.32), cr = Math.min(7, pitch * 0.48);
    // v2.8a (R0 RL13): only the last stones flash, those whose box (centre to centre plus one chaton) fits 40 px; the rest hold lit.
    const strobeFrom = 7 - Math.min(7, Math.floor(Math.max(0, (40 - 2 * cr) / pitch)) + 1);
    for (let i = 0; i < 7; i++) { const k = st.shiftK + (st.limK - st.shiftK) * i / 6, [x, y] = P(CX, CY, rr0, rvA(k));
      s += `<circle cx="${f(x + 1)}" cy="${f(y + 1.5)}" r="${f(cr + 0.5)}" fill="#000" opacity="0.6"/><circle cx="${f(x)}" cy="${f(y)}" r="${f(cr)}" fill="url(#chaton)"/><circle cx="${f(x)}" cy="${f(y)}" r="${f(sr + 1)}" fill="#120A06"/>`;
      const mode = st.limiter ? (i < strobeFrom ? 'lit' : st.strobeOn ? 'hot' : 'off') : i < nLit ? 'lit' : 'off';
      s += jewel(x, y, sr, mode, '#FF4D7A'); } }
  // v2.5 (open fix 1): TOURS MINUTE X1000 engraved: dark upper wall, light lower lip, recessed floor at about 0.20 luminance
  { const ty = CY + R * 0.515, o = { w: 600, ls: 2 }; s += T('TOURS MINUTE X1000', CX, ty - 1.2, 15, { ...o, c: '#000000', op: 0.9 }) + T('TOURS MINUTE X1000', CX, ty + 1.2, 15, { ...o, c: '#9EA4AA', op: 0.8 }) + T('TOURS MINUTE X1000', CX, ty, 15, { ...o, c: '#3E4247' }); }
  // window at 6: gear leads (cap >= 57 px), speed beside it, one face, one ink
  const wy0 = CY + R * 0.57, wy1 = CY + R * 0.97, ww = R * 1.16;
  s += `<path d="M${f(CX - ww / 2)} ${f(wy0)} L${f(CX + ww / 2)} ${f(wy0)} L${f(CX + ww / 2 - 18)} ${f(wy1 - 30)} Q${f(CX)} ${f(wy1 + 14)} ${f(CX - ww / 2 + 18)} ${f(wy1 - 30)} Z" fill="#050607" stroke="${st.rpm / 1000 >= st.shiftK || st.limiter ? accent : '#55595F'}" stroke-width="${st.rpm / 1000 >= st.shiftK || st.limiter ? 3.5 : 2}"/>`;   // v2.5 RL20: steady accent rim at the shift and through the limiter, never pulsing
  // v2.7: as the real window (reference 02, scaled by the numerals' radius): gear cap 15 at (-76, +138), speed cap 37
  // centred at (+2, +146.5) with the leading zeros dimmed, the unit (cap 9.5) under it
  s += T(st.gear, CX - 76, CY + 145.5, 21, { font: 'Saira Condensed', w: 700, c: '#FFFFFF', op: st.limiter && !st.strobeOn ? 0.45 : 1, glow: st.limiter && st.strobeOn });   // v2.8 RL20: the gear pulses at 2 Hz on the limiter (HeroGear)
  { const v = String(Math.round(st.mph)), z = '0'.repeat(Math.max(0, 3 - v.length));
    s += `<text x="${f(CX + 2)}" y="${f(CY + 165)}" font-family="Saira Condensed" font-weight="700" font-size="52" text-anchor="middle"><tspan fill="#FFFFFF" fill-opacity="0.6">${z}</tspan><tspan fill="#FFFFFF">${v}</tspan></text>`; }
  s += T('mph', CX + 2, CY + 177, 13.5, { c: '#D0D4DA' });
  // hands: rpm to 0.60R with an accent tip; speed on a dark polished stem with lume beyond 0.70R
  // v2.7: both hands white as the real car's: polished steel batons, a lume insert from the hub out
  s += hand(CX, CY, R * 0.60, R * 0.08, rvA(st.rpm / 1000), 8, R * 0.10, C.lume, true, 4);
  s += hand(CX, CY, R * 0.84, R * 0.12, spA(st.mph), 7, R * 0.10, C.lume, true, 3.5);   // v2.8: 0.84R, the real tip at the speed scale (ref02 protractor)
  for (let r = 11; r > 1; r -= 2.2) s += `<circle cx="${f(CX)}" cy="${f(CY)}" r="${f(r)}" fill="${r > 8 ? '#4A4F54' : 'none'}" stroke="${r % 4.4 < 2.2 ? '#767B80' : '#3A3E43'}" stroke-width="1.2"/>`;   // v2.8: polished turned hub cap over the hands
  
  // ---- left clover: TYRE °C (front solid, rear hollow), BOOST bar (no red at zero), CARBURANT
  s += `<circle cx="${f(L.x)}" cy="${f(L.y)}" r="${f(L.r + 9)}" fill="url(#cham)"/><circle cx="${f(L.x)}" cy="${f(L.y)}" r="${f(L.r + 4)}" fill="#1A1C1F"/><circle cx="${f(L.x)}" cy="${f(L.y)}" r="${f(L.r)}" fill="#0E1013"/>`;
  s += `<text font-family="Barlow Semi Condensed" font-weight="600" font-size="12" fill="${LABEL}" letter-spacing="3"><textPath href="#engr">HORLOGERIE SUISSE</textPath></text>` + `<text font-family="Barlow Semi Condensed" font-weight="600" font-size="12" fill="${LABEL}" letter-spacing="3"><textPath href="#engr2">HYBRIDE RECHARGEABLE</textPath></text>` + T(st.name || '1 / 250', L.x, L.y - L.r + 16, 11, { c: LABEL });   // v2.8a: Name mode engraves the driver's name on the 1 / 250 plate
  const sr = 0.057 * W;
  const subs = [{ x: L.x - L.r * 0.40, y: L.y - L.r * 0.34, k: 'temp' }, { x: L.x + L.r * 0.42, y: L.y - L.r * 0.30, k: 'boost' }, { x: L.x + L.r * 0.05, y: L.y + L.r * 0.48, k: 'fuel' }];
  for (const d of subs) {
    s += `<circle cx="${f(d.x)}" cy="${f(d.y)}" r="${f(sr + 4)}" fill="#5E646B"/><circle cx="${f(d.x)}" cy="${f(d.y)}" r="${f(sr)}" fill="url(#faceG)"/>`;
    if (d.k === 'temp') {
      for (let k = 0; k <= 8; k++) { s += tick(d.x, d.y, sr * 0.80, sr * 0.95, -90 + k * 22.5, 2, k >= 7 ? C.red : PRINT) + tick(d.x, d.y, sr * 0.80, sr * 0.95, -90 - k * 22.5, 2, k >= 7 ? C.red : PRINT); }
      s += T('50', d.x - sr * 0.60, d.y - 4, sr * 0.17, { c: PRINT }) + T('130', d.x + sr * 0.56, d.y - 4, sr * 0.17, { c: C.red }) + T('90', d.x, d.y - sr * 0.52, sr * 0.17, { c: PRINT }) + T('50', d.x - sr * 0.60, d.y + 16, sr * 0.17, { c: PRINT }) + T('130', d.x + sr * 0.56, d.y + 16, sr * 0.17, { c: C.red }) + T('90', d.x, d.y + sr * 0.66, sr * 0.17, { c: PRINT }) + `<line x1="${f(d.x - sr * 0.95)}" y1="${f(d.y)}" x2="${f(d.x + sr * 0.95)}" y2="${f(d.y)}" stroke="#3A3E44" stroke-width="1"/>`;
      { const ix = d.x, iy = d.y + sr * 0.36; s += `<path d="M${f(ix)} ${f(iy - 9)} v9 M${f(ix - 1.8)} ${f(iy - 6)} h3.6 M${f(ix - 1.8)} ${f(iy - 3)} h3.6" stroke="${LABEL}" stroke-width="1.4" fill="none"/><circle cx="${f(ix)}" cy="${f(iy + 1.5)}" r="2.2" fill="${LABEL}"/><path d="M${f(ix - 9)} ${f(iy + 6)} q2.25 -2 4.5 0 t4.5 0 t4.5 0 t4.5 0" stroke="${LABEL}" stroke-width="1.2" fill="none"/>`; }   // v2.8: the real coolant icon; no F/R/°C (they clashed with 130)
      s += hand(d.x, d.y, sr * 0.78, sr * 0.1, -90 + 180 * st.tF, 3, sr * 0.5, C.lume);
      s += hand(d.x, d.y, sr * 0.62, sr * 0.1, 270 - 180 * st.tR, 3, sr * 0.4, C.lume);   // v2.8: two white batons, as the real dial (rear the shorter)
    } else {
      for (let k = 0; k <= 4; k++) s += tick(d.x, d.y, sr * 0.78, sr * 0.95, -120 + 60 * k, 2.5, d.k === 'fuel' && k === 0 ? C.red : PRINT);
      const lab = d.k === 'fuel' ? ['0', '1/4', '1/2', '3/4', '1'] : ['0', '0.5', '1.0', '1.5', '2.0'];
      [0, 1, 2, 3, 4].forEach(k => { const [x, y] = P(d.x, d.y, sr * 0.55, -120 + 60 * k); s += T(lab[k], x, y + 5, sr * (k % 2 ? 0.16 : 0.2), { c: d.k === 'fuel' && k === 0 ? C.red : PRINT }); }); s += d.k === 'fuel' ? `<path d="M${f(d.x - 6)} ${f(d.y + sr * 0.22)} h9 v14 h-9 z M${f(d.x + 3)} ${f(d.y + sr * 0.22 + 4)} l4 3 v8" fill="none" stroke="${LABEL}" stroke-width="1.6"/>` : `<path d="M${f(d.x - 7)} ${f(d.y + sr * 0.30)} a7 7 0 1 1 14 0" fill="none" stroke="${LABEL}" stroke-width="1.6"/><line x1="${f(d.x)}" y1="${f(d.y + sr * 0.30)}" x2="${f(d.x + 4)}" y2="${f(d.y + sr * 0.30 - 6)}" stroke="${LABEL}" stroke-width="1.6"/>`;
      s += T(d.k === 'fuel' ? 'CARBURANT' : 'BOOST bar', d.x, d.y + sr * 0.68, sr * 0.13, { c: LABEL, ls: 1 });   // v2.8: off the rim
      { const full = d.k === 'fuel' && st.fuel >= 0.995; s += `<g opacity="${full ? 0.25 : 1}">` + hand(d.x, d.y, sr * 0.8, sr * 0.12, -120 + 240 * (d.k === 'fuel' ? st.fuel : st.boost / 2), 3.5, sr * 0.5, C.lume) + `</g>`; }   // v2.8 OOP10: dimmed to 0.20 at a full tank (free roam)
    }
    s += `<circle cx="${f(d.x)}" cy="${f(d.y)}" r="4.5" fill="${REVNUM}"/>`;
  }
  // ---- right dial: V16 power (outer, hp) and torque (inner scale 0–10 x100 Nm, its own hand); skeleton behind
  s += `<circle cx="${f(Rt.x)}" cy="${f(Rt.y)}" r="${f(Rt.r + 9)}" fill="url(#cham)"/><circle cx="${f(Rt.x)}" cy="${f(Rt.y)}" r="${f(Rt.r + 4)}" fill="#1A1C1F"/><circle cx="${f(Rt.x)}" cy="${f(Rt.y)}" r="${f(Rt.r)}" fill="#0C0E11"/>`;
  for (const a of [45, 135, 225, 315]) { const [x, y] = P(Rt.x, Rt.y, Rt.r * 0.42, a); s += `<line x1="${f(Rt.x)}" y1="${f(Rt.y)}" x2="${f(x)}" y2="${f(y)}" stroke="url(#tiG)" stroke-width="${f(Rt.r * 0.07)}"/>`; }
  for (const a of [0, 90, 180, 270]) { const [x, y] = P(Rt.x, Rt.y, Rt.r * 0.28, a); s += wheel(x, y, Rt.r * 0.085, 18, st.rot * 0.7) + jewel(x, y, Rt.r * 0.04, 'ruby'); }   // v2.8: a wheel under each ruby
  const pA = v => -140 + 280 * v / 1000, tA = v => -120 + 240 * v / 10;
  for (let v = 0; v <= 1000; v += 25) s += tick(Rt.x, Rt.y, Rt.r * 0.80, Rt.r * (v % 100 ? 0.86 : 0.92), pA(v), v % 100 ? 1.5 : 3, v % 100 ? PRINT_MINOR : PRINT);
  for (let v = 200; v <= 1000; v += 200) { const [x, y] = P(Rt.x, Rt.y, Rt.r * 0.70, pA(v)); s += T(String(v), x, y + 6, Rt.r * 0.10, { c: PRINT, rot: pA(v) }); }
  for (let v = 0; v <= 10; v++) s += tick(Rt.x, Rt.y, Rt.r * 0.50, Rt.r * (v % 5 ? 0.54 : 0.57), tA(v), v % 2 ? 1.5 : 2.5, REVNUM);
  for (const v of [2, 4, 6, 8, 10]) { const [x, y] = P(Rt.x, Rt.y, Rt.r * 0.44, tA(v)); s += T(String(v), x, y + 4, Rt.r * 0.07, { c: REVNUM }); }   // v2.8: the real inner numerals
  s += T('PUISSANCE V16 · HP', Rt.x, Rt.y + Rt.r * 0.80, 12, { c: LABEL, ls: 1 }) + T('COUPLE ×100 Nm', Rt.x, Rt.y + Rt.r * 0.64, 7.6, { c: LABEL });
  s += hand(Rt.x, Rt.y, Rt.r * 0.54, Rt.r * 0.08, tA(st.torque / 100), 4, Rt.r * 0.36, C.lume);
  s += hand(Rt.x, Rt.y, Rt.r * 0.86, Rt.r * 0.12, pA(st.power), 5, Rt.r * 0.66, C.lume);
  s += `<circle cx="${f(Rt.x)}" cy="${f(Rt.y)}" r="8" fill="#4A4F54" stroke="#767B80" stroke-width="1.2"/>`;
  return s;
}
// v2.5: a car with shift 8,600 and limiter 9,400 rpm, so the sector visibly follows the live values (not the old painted 9.25–10)
const base = { glat: 0, limiter: false, shiftK: 8.6, limK: 9.4, maxK: 9.4, rot: 0, rack: 0 };
const states = [
  { ...base, id: '01_rest', title: 'Rest · N · 0 mph · 850 rpm · movement still, rubies smoked', gear: 'N', mph: 0, rpm: 850, power: 30, torque: 60, fuel: 0.78, boost: 0, tF: 0.15, tR: 0.12 },
  { ...base, id: '02_mid_cruise', title: 'Mid cruise · 4th · 80 mph · 4,200 rpm', gear: '4', mph: 80, rpm: 4200, power: 260, torque: 340, fuel: 0.62, boost: 0.6, tF: 0.45, tR: 0.58, glat: 0.2, rot: 22, rack: 8 },
  { ...base, id: '03_build_up', title: 'Build-up · 4th · 127 mph · 7,350 rpm (0.85 of shift): 4 of 7 rubies', gear: '4', mph: 127, rpm: 7350, power: 760, torque: 590, fuel: 0.58, boost: 1.6, tF: 0.55, tR: 0.66, glat: 0.1, rot: 34, rack: 16 },
  { ...base, id: '04_shift', title: 'Shift · 4th · 147 mph · 8,650 rpm: all 7 steady, window rim lit', gear: '4', mph: 147, rpm: 8650, power: 900, torque: 600, fuel: 0.56, boost: 1.75, tF: 0.58, tR: 0.7, glat: 0.1, rot: 38, rack: 20 },
  { ...base, id: '05_limiter', title: 'Limiter · 5th · 163 mph · 9,400 rpm: rubies strobe (on-phase), inlay and rim steady, gear pulse up', gear: '5', mph: 163, rpm: 9400, power: 940, torque: 610, fuel: 0.55, boost: 1.8, tF: 0.6, tR: 0.74, glat: 0.1, limiter: true, strobeOn: true, rot: 41, rack: 22 },
  { ...base, id: '05b_limiter_off', title: 'Limiter · off-phase: rubies dark, inlay and rim steady, gear pulse down', gear: '5', mph: 163, rpm: 9400, power: 940, torque: 610, fuel: 0.55, boost: 1.8, tF: 0.6, tR: 0.74, glat: 0.1, limiter: true, strobeOn: false, rot: 41, rack: 22 },
  { ...base, id: '07_name_mode', title: 'Logo setting Name: the driver\'s name on the 1 / 250 plate, the 9 o\'clock ruby alone (Both: emblem in the zone + name on the plate)', gear: '4', mph: 80, rpm: 4200, power: 260, torque: 340, fuel: 0.62, boost: 0.6, tF: 0.45, tR: 0.58, glat: 0.2, rot: 22, rack: 8, name: 'T. JX' },
  { ...base, id: '06_drift_braking', title: 'Drift + braking · 3rd · 60 mph · light swung by lateral G · free roam, full tank: fuel hand dimmed', gear: '3', mph: 60, rpm: 5600, power: 120, torque: 280, fuel: 1.0, boost: 0.2, tF: 0.72, tR: 0.92, glat: 1.3, rot: 63, rack: 12 },
];
const b64 = p => fs.readFileSync(p).toString('base64');
const css = `<style>@font-face{font-family:'Barlow Semi Condensed';src:url(data:font/ttf;base64,${b64(FONTS + '/barlow-semi-condensed/BarlowSemiCondensed-SemiBold.ttf')})}@font-face{font-family:'Saira Condensed';font-weight:600 700;src:url(data:font/ttf;base64,${b64(FONTS + '/saira-condensed/SairaCondensed-Bold.ttf')})}@font-face{font-family:'Saira Condensed';font-weight:500;src:url(data:font/ttf;base64,${b64(FONTS + '/saira-condensed/SairaCondensed-Medium.ttf')})}</style>`;
fs.mkdirSync(OUT, { recursive: true });
for (const st of states) {
  fs.writeFileSync(`${OUT}/${st.id}.svg`, `<svg xmlns="http://www.w3.org/2000/svg" width="3840" height="2160" viewBox="0 0 3840 2160">${css}${state(st)}</svg>`);
  fs.writeFileSync(`${OUT}/${st.id}_guide.svg`, `<svg xmlns="http://www.w3.org/2000/svg" width="3840" height="2160" viewBox="0 0 3840 2160">${css}${state(st)}<rect x="1200" y="1515" width="1440" height="560" fill="none" stroke="#2C6E8A" stroke-width="2" stroke-dasharray="12 8"/><circle cx="1920" cy="1835" r="6" fill="#2C6E8A"/></svg>`);
  fs.writeFileSync(`${OUT}/crop_${st.id}.html`, `<html><body style='margin:0;background:#000;overflow:hidden'><img src='${st.id}_guide.svg' style='position:absolute;left:-1170px;top:-1490px'></body></html>`);
}
console.log('ok');
