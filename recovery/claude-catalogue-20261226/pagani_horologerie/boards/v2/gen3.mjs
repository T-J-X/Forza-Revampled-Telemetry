// PaganiHorologerie board generator (Utopia binnacle recreation). Writes one SVG per state + crop HTML.
import fs from 'node:fs';
const OUT = process.argv[2]; const FONTS = process.argv[3];
const D = 340, R = D / 2, CX = 1920;
const DY = 1852;                          // dial centre y
const LX = CX - 1.35 * D, RX = CX + 1.35 * D;
const SW = 1.3 * D, SH = 1.18 * D, SX = CX - SW / 2, SY = DY - R - 0.40 * D;   // screen
const C = { ring: '#0E0E10', ink: '#F2F0EA', red: '#E0262A', coneHi: '#3A3E44', coneLo: '#141619', hub: '#2E3034', needle: '#D6E6FF',
  bin: '#3A3B3E', rib: '#8A8C90', scr: '#0B1A33', glow: '#3FA0FF', txt: '#F2F4F8', dim: '#A4AEC0' };
const rad = d => d * Math.PI / 180, f = n => n.toFixed(1);
let LIGHT = -45;
const P = (cx, cy, r, deg) => [cx + r * Math.sin(rad(deg)), cy - r * Math.cos(rad(deg))];
const tick = (cx, cy, r0, r1, a, w, col, op = 1) => { const [x0, y0] = P(cx, cy, r0, a), [x1, y1] = P(cx, cy, r1, a); return `<line x1="${f(x0)}" y1="${f(y0)}" x2="${f(x1)}" y2="${f(y1)}" stroke="${col}" stroke-width="${w}" stroke-opacity="${op}"/>`; };
const T = (str, x, y, size, o = {}) => `<text x="${f(x)}" y="${f(y)}" font-family="${o.font || 'Saira Semi Condensed'}" font-weight="${o.w || 500}" font-size="${f(size)}" fill="${o.c || C.ink}" fill-opacity="${o.op ?? 1}" text-anchor="${o.a || 'middle'}" letter-spacing="${o.ls || 0}"${o.rot ? ` transform="rotate(${f(o.rot)} ${f(x)} ${f(y)})"` : ''}>${str}</text>`;

function dial(cx, cy, kind, st, uid) {
  let s = '';
  const a0 = -150, a1 = 135;
  // collar (R2/R3): dark machined ring, radial ribs, bright outer edge only
  s += `<circle cx="${f(cx)}" cy="${f(cy)}" r="${f(R + 40)}" fill="url(#bin)"/>`;
  for (let k = 0; k < 120; k++) { const a = k * 3, g = 0.10 + 0.22 * Math.max(0, Math.cos(rad(a - LIGHT))); s += tick(cx, cy, R + 13, R + 37, a, 1.4, '#8A8C90', g) + tick(cx, cy, R + 13, R + 37, a + 1.5, 1.4, '#16171A', 0.6); }
  s += `<circle cx="${f(cx)}" cy="${f(cy)}" r="${f(R + 39)}" fill="none" stroke="url(#chrome)" stroke-width="3"/><circle cx="${f(cx)}" cy="${f(cy)}" r="${f(R + 12)}" fill="#0C0D0F"/>`;
  // rim (raised inner lip) + chapter ring
  s += `<circle cx="${f(cx)}" cy="${f(cy)}" r="${f(R + 10)}" fill="url(#chrome)"/><circle cx="${f(cx)}" cy="${f(cy)}" r="${f(R + 6)}" fill="#1A1C1F"/><circle cx="${f(cx)}" cy="${f(cy)}" r="${f(R + 2)}" fill="none" stroke="#8A8F96" stroke-width="1.2"/>`;
  s += `<circle cx="${f(cx)}" cy="${f(cy)}" r="${f(R)}" fill="${C.ring}"/>`;
  // cone + hub
  s += `<circle cx="${f(cx)}" cy="${f(cy)}" r="${f(0.33 * D)}" fill="url(#cone)"/>`;
  for (let k = 0; k < 36; k++) s += tick(cx, cy, 0.10 * D, 0.32 * D, k * 10, 1, '#FFFFFF', 0.04);   // spun grain
  { const la = st.lightDeg; const [x0, y0] = P(cx, cy, 0.325 * D, la - 38), [x1, y1] = P(cx, cy, 0.325 * D, la + 38); s += `<path d="M${f(x0)} ${f(y0)} A${f(0.325 * D)} ${f(0.325 * D)} 0 0 1 ${f(x1)} ${f(y1)}" stroke="#C4C8CE" stroke-width="2.5" stroke-opacity="0.75" fill="none"/>`; }
  // porthole at 6 o'clock with crown wheel + jewel
  const py = cy + 0.33 * D, pr = 0.15 * D;
  s += `<circle cx="${f(cx)}" cy="${f(py)}" r="${f(pr + 5)}" fill="url(#chrome)"/><circle cx="${f(cx)}" cy="${f(py)}" r="${f(pr + 2)}" fill="#1A1C1F"/><circle cx="${f(cx)}" cy="${f(py)}" r="${f(pr)}" fill="#07080A"/>`;
  const wa = kind === 'rpm' ? st.rpm / 1000 * 36 : st.kmh * 1.2;
  s += `<circle cx="${f(cx)}" cy="${f(py)}" r="${f(pr - 2)}" fill="none" stroke="#000" stroke-width="5" stroke-opacity="0.8"/>`;
  let d = ''; const z = 30;
  for (let i = 0; i < z; i++) { const a = wa + i * 360 / z, h = 360 / z / 4; const pts = [P(cx, py, pr * 0.72, a - h), P(cx, py, pr * 0.86, a - h * 0.5), P(cx, py, pr * 0.86, a + h * 0.5), P(cx, py, pr * 0.72, a + h)]; d += (i ? 'L' : 'M') + pts.map(p => `${f(p[0])} ${f(p[1])}`).join(' L') + ' '; }
  s += `<path d="${d}Z" fill="#8E9399"/><circle cx="${f(cx)}" cy="${f(py)}" r="${f(pr * 0.66)}" fill="#15171A"/>`;
  for (let k = 0; k < 5; k++) { const a0 = wa + k * 72; const [x0, y0] = P(cx, py, pr * 0.16, a0), [xm, ym] = P(cx, py, pr * 0.42, a0 + 14), [x1, y1] = P(cx, py, pr * 0.66, a0 + 10); s += `<path d="M${f(x0)} ${f(y0)} Q${f(xm)} ${f(ym)} ${f(x1)} ${f(y1)}" stroke="#8E9399" stroke-width="3.5" fill="none"/>`; }
  s += `<rect x="${f(cx - pr * 0.95)}" y="${f(py - pr * 0.16)}" width="${f(pr * 1.9)}" height="${f(pr * 0.32)}" rx="4" fill="#2A2D31" stroke="#8A8F96" stroke-width="1.2"/>` + [-0.7, 0.7].map(u => `<circle cx="${f(cx + u * pr)}" cy="${f(py)}" r="3.2" fill="#3A56A0" stroke="#9AA0A7" stroke-width="0.8"/>`).join('');
  s += `<circle cx="${f(cx)}" cy="${f(py)}" r="${f(pr * 0.17)}" fill="url(#jewel${uid})"/>`;
  // scales
  if (kind === 'rpm') {
    const A = k => -150 + 40 * k;  // 0 at -150°, 6,700 at +118° (RESEARCH step 1)
    if (st.rpm >= 0.92 * 6700) s += `<path d="M${P(cx, cy, R * 0.90, A(6.2)).map(f).join(' ')} A${f(R * 0.90)} ${f(R * 0.90)} 0 0 1 ${P(cx, cy, R * 0.90, A(7.0)).map(f).join(' ')}" stroke="${C.red}" stroke-width="24" stroke-opacity="0.22" fill="none"/>`;
    for (let k = 0; k <= 7.0001; k += 0.25) s += tick(cx, cy, R * 0.86, R * (k % 1 ? 0.91 : 0.95), A(k), k % 1 ? 2 : 3.5, k >= 6.7 ? C.red : C.ink);
    for (let k = 0; k <= 7; k++) { const [x, y] = P(cx, cy, R * 0.735, A(k)); s += T(String(k), x, y + R * 0.06, R * 0.17, { c: k === 7 ? C.red : C.ink }); }
    s += needle(cx, cy, A(Math.min(st.rpm, 7400) / 1000));
  } else {
    const A = v => -150 + 0.75 * v;   // 200 at 12
    for (let v = 0; v <= 380; v += 10) s += tick(cx, cy, R * 0.86, R * ((v === 0 || v === 20 || (v - 20) % 30 === 0) ? 0.95 : 0.91), A(v), (v === 0 || v === 20 || (v - 20) % 30 === 0) ? 3 : 1.5, C.ink);
    const nums = [0, 20, 50, 80, 110, 140, 170, 200, 230, 260, 290, 320, 350, 380];
    for (const v of nums) { const [x, y] = P(cx, cy, R * 0.735, v === 0 ? A(0) - 5 : v === 20 ? A(20) + 3 : A(v)); s += T(String(v), x, y + R * 0.045, R * 0.115, { c: C.ink }); }
    s += needle(cx, cy, A(st.kmh));
  }
  // oval plaque above the hub (engraved, blank) and hub
  s += `<ellipse cx="${f(cx)}" cy="${f(cy - R * 0.25)}" rx="${f(R * 0.2)}" ry="${f(R * 0.06)}" fill="#2A2D31" stroke="#8A8F96" stroke-width="1.5"/>`;
  s += `<circle cx="${f(cx)}" cy="${f(cy)}" r="${f(0.085 * D)}" fill="url(#hub)"/>`;
  return s;
}
function needle(cx, cy, a) {
  const tip = P(cx, cy, R * 0.92, a), l = P(cx, cy, 0.06 * D, a - 90), r = P(cx, cy, 0.06 * D, a + 90);
  const sx = -Math.sin(rad(LIGHT)) * 4, sy = Math.cos(rad(LIGHT)) * 4, st2 = P(cx, cy, R * 0.80, a);
  const base = (p, w) => P(cx, cy, 0.0, 0);
  const bl = [cx + (l[0] - cx) * 0.12, cy + (l[1] - cy) * 0.12], br = [cx + (r[0] - cx) * 0.12, cy + (r[1] - cy) * 0.12];
  return `<path d="M${f(bl[0] + sx)} ${f(bl[1] + sy)} L${f(st2[0] + sx)} ${f(st2[1] + sy)} L${f(br[0] + sx)} ${f(br[1] + sy)} Z" fill="#000" opacity="0.35"/>` +
    `<path d="M${f(bl[0])} ${f(bl[1])} L${f(tip[0])} ${f(tip[1])} L${f(br[0])} ${f(br[1])} Z" fill="${C.needle}"/>` +
    `<line x1="${f(cx)}" y1="${f(cy)}" x2="${f(tip[0])}" y2="${f(tip[1])}" stroke="${C.needle}" stroke-width="6" stroke-opacity="0.18"/>`;
}
function screen(st) {
  let s = `<rect x="${f(SX - 6)}" y="${f(SY - 6)}" width="${f(SW + 12)}" height="${f(SH + 12)}" rx="10" fill="#0A0B0D"/><rect x="${f(SX - 6.5)}" y="${f(SY - 6.5)}" width="${f(SW + 13)}" height="${f(SH + 13)}" rx="10" fill="none" stroke="#8A8C90" stroke-opacity="0.3" stroke-width="1"/>`;
  s += `<rect x="${f(SX)}" y="${f(SY)}" width="${f(SW)}" height="${f(SH)}" rx="6" fill="url(#scr)"/>`;
  // top band: coolant bar (L), speed (C), fuel bar (R)
  const bw = SW * 0.24, by = SY + 34;
  const bar = (x, frac, lab, warn, lo, hi) => `<rect x="${f(x)}" y="${f(by)}" width="${f(bw)}" height="10" rx="5" fill="#22304A"/><rect x="${f(x)}" y="${f(by)}" width="${f(bw * frac)}" height="10" rx="5" fill="${warn ? C.red : C.txt}"/>` + T(lab, x, by + 34, 18, { a: 'start', c: C.dim, font: 'Titillium Web', w: 600 }) + T(lo, x, by - 6, 13, { a: 'start', c: C.dim, font: 'Titillium Web' }) + T(hi, x + bw, by - 6, 13, { a: 'end', c: C.dim, font: 'Titillium Web' });
  s += bar(SX + 22, st.boost / 2, 'BOOST bar', false, '0', '2.0') + bar(SX + SW - 22 - bw, st.fuel, 'FUEL', st.fuel < 0.12, '0', '4/4');
  s += T(String(Math.round(st.kmh)), CX, SY + 86, 64, { font: 'Saira Condensed', w: 600, c: C.txt }) + T('km/h', CX, SY + 110, 18, { c: C.dim, font: 'Titillium Web' });
  // COMFORT tab and gear drum capsule
  s += `<rect x="${f(CX - 62)}" y="${f(SY + 136)}" width="124" height="28" rx="6" fill="#16294C"/>` + T(st.mode, CX, SY + 157, 17, { c: C.txt, font: 'Titillium Web', w: 700, ls: 1.5 });
  const capW = 112, capH = 200, capY = SY + 170;
  const cap = C.glow;  // steady: only the brow rail strobes
  s += `<rect x="${f(CX - capW / 2 - 10)}" y="${f(capY - 10)}" width="${f(capW + 20)}" height="${f(capH + 20)}" rx="56" fill="${cap}" opacity="0.18"/>`;
  s += `<rect x="${f(CX - capW / 2)}" y="${f(capY)}" width="${capW}" height="${capH}" rx="52" fill="url(#capG)" stroke="${cap}" stroke-width="4"/>`;
  s += T(st.gPrev, CX, capY + 44, 30, { font: 'Saira Condensed', w: 600, c: C.dim, op: 0.7 });
  s += T(st.gear, CX, capY + 134, 108, { font: 'Saira Condensed', w: 700, c: '#FFFFFF' });
  s += T(st.gNext, CX, capY + 186, 30, { font: 'Saira Condensed', w: 600, c: C.dim, op: 0.7 });
  // left column: data lines
  const lx = SX + 24; let ly = SY + 196;
  for (const [k, v] of st.lines) { s += T(k, lx, ly, 16, { a: 'start', c: C.dim, font: 'Titillium Web', w: 600 }) + T(v, lx, ly + 28, 26, { a: 'start', c: C.txt, font: 'Saira Condensed', w: 600 }); ly += 70; }
  // right column: four tyre corners round a car outline
  const ox = SX + SW - 92, oy = SY + 250;
  s += `<rect x="${f(ox - 18)}" y="${f(oy - 52)}" width="36" height="104" rx="16" fill="none" stroke="#5A6A86" stroke-width="2"/>`;
  const tyre = (dx, dy, t) => { const col = t > 0.85 ? '#FF8A3D' : t > 0.6 ? '#E8D36A' : '#7EC8FF'; return `<rect x="${f(ox + dx - 9)}" y="${f(oy + dy - 16)}" width="18" height="32" rx="5" fill="${col}"/>` + T(String(Math.round(60 + 60 * t)), ox + dx + (dx < 0 ? -18 : 18), oy + dy + 7, 18, { a: dx < 0 ? 'end' : 'start', c: C.txt, font: 'Saira Condensed', w: 600 }); };
  s += tyre(-30, -34, st.tFL) + tyre(30, -34, st.tFR) + tyre(-30, 34, st.tRL) + tyre(30, 34, st.tRR) + T('TYRE °C', ox, oy + 80, 14, { c: C.dim, font: 'Titillium Web', w: 600, ls: 1 });
  return s;
}
function binnacle(st) {
  // crescent: wraps both dials and rises in a brow over the screen
  const top = SY - 26, bot = DY + R + 0.14 * D, xl = LX - R - 0.22 * D, xr = RX + R + 0.22 * D;
  const path = `M${f(xl)} ${f(DY)} C${f(xl)} ${f(DY - R - 40)} ${f(LX - 40)} ${f(DY - R - 70)} ${f(SX - 40)} ${f(DY - R - 40)} C${f(SX - 30)} ${f(top + 40)} ${f(SX)} ${f(top)} ${f(CX)} ${f(top)} C${f(SX + SW)} ${f(top)} ${f(SX + SW + 30)} ${f(top + 40)} ${f(SX + SW + 40)} ${f(DY - R - 40)} C${f(RX + 40)} ${f(DY - R - 70)} ${f(xr)} ${f(DY - R - 40)} ${f(xr)} ${f(DY)} C${f(xr)} ${f(bot)} ${f(RX)} ${f(bot + 10)} ${f(RX - R * 0.6)} ${f(bot)} L${f(LX + R * 0.6)} ${f(bot)} C${f(LX)} ${f(bot + 10)} ${f(xl)} ${f(bot)} ${f(xl)} ${f(DY)} Z`;
  let s = `<clipPath id="binClip"><path d="${path}"/></clipPath>`;
  s += `<path d="${path}" fill="#000" opacity="0.7" transform="translate(0 14)"/>`;
  s += `<path d="${path}" fill="url(#bin)"/>`;
  // fluting: straight ribs at 30 deg, light raked by lateral G
  let ribs = '';
  for (let k = -80; k < 160; k++) { const x0 = 900 + k * 7; const g = 0.12 + 0.20 * Math.max(0, Math.cos(rad(k * 2.2 + st.glat * 40))); ribs += `<line x1="${x0}" y1="2200" x2="${f(x0 + 1350 * Math.tan(rad(30)))}" y2="850" stroke="${C.rib}" stroke-width="1.2" stroke-opacity="${f(g)}"/><line x1="${x0 + 3.5}" y1="2200" x2="${f(x0 + 3.5 + 1350 * Math.tan(rad(30)))}" y2="850" stroke="#121315" stroke-width="1.4" stroke-opacity="0.6"/>`; }
  s += `<g clip-path="url(#binClip)">${ribs}</g>`;
  s += `<path d="${path}" fill="none" stroke="#B8BCC2" stroke-opacity="0.55" stroke-width="3"/>`;
  // two dark rounded slots in the shoulders above the dials
  for (const x of [SX - 24, SX + SW + 24]) s += `<rect x="${f(x - 15)}" y="${f(DY - R - 20)}" width="30" height="70" rx="14" fill="#050506" stroke="#3A3C40" stroke-width="1.5"/>`;
  // shift rail in the brow: 9 lamps set in the ribs (house addition)
  const n = 9;
  for (let i = 0; i < n; i++) {
    const x = CX - 160 + i * 40, y = top + 13;
    const on = st.limiter ? st.strobeOn : st.rpm >= st.shift - (n - 1 - Math.abs(i - (n - 1) / 2) * 2) * 0;
    const lit = st.limiter ? st.strobeOn : st.rpm >= st.shift * (0.90 + 0.10 * (Math.abs(i - 4) === 4 ? 0 : Math.abs(i - 4) === 3 ? 0.25 : Math.abs(i - 4) === 2 ? 0.5 : Math.abs(i - 4) === 1 ? 0.75 : 1));
    const col = st.limiter ? C.red : '#F2F0EA';
    s += `<circle cx="${f(x)}" cy="${f(y)}" r="10" fill="#0E0F11"/><circle cx="${f(x)}" cy="${f(y)}" r="8" fill="${lit ? col : '#1A1416'}"/><circle cx="${f(x - 2.5)}" cy="${f(y - 2.5)}" r="2" fill="#FFFFFF" opacity="${lit ? 0.7 : 0.18}"/>`;
    if (lit) s += `<circle cx="${f(x)}" cy="${f(y)}" r="15" fill="${col}" opacity="0.22"/>`;
  }
  // logo zone: oval under the screen (real car: PAGANI wordmark)
  s += `<ellipse cx="${f(CX)}" cy="${f(SY + SH + 40)}" rx="86" ry="26" fill="#141518" stroke="#A9ADB3" stroke-width="2"/>` + T('LOGO', CX, SY + SH + 47, 18, { c: '#8A8E94', font: 'Titillium Web', w: 700, ls: 3 });
  { const [bx, by2] = P(LX, DY, R + 50, -140); s += `<circle cx="${f(bx)}" cy="${f(by2)}" r="30" fill="#1E2023" stroke="url(#chrome)" stroke-width="2"/><circle cx="${f(bx)}" cy="${f(by2)}" r="19" fill="url(#hub)"/>` + T('LIFTER', bx, by2 + 48, 13, { c: '#9A9EA4', font: 'Titillium Web', w: 600, ls: 3 }); }
  return s;
}
function state(st) {
  const lightDeg = -45 + 25 * st.glat; st.lightDeg = lightDeg; LIGHT = lightDeg;
  const [x1, y1] = P(0.5, 0.5, 0.5, lightDeg), [x2, y2] = P(0.5, 0.5, 0.5, lightDeg + 180);
  const jewel = uid => `<radialGradient id="jewel${uid}" cx="0.35" cy="0.3" r="0.8"><stop offset="0" stop-color="#FFFFFF"/><stop offset="0.4" stop-color="#BFD6FF"/><stop offset="1" stop-color="#2A3A5A"/></radialGradient>`;
  let s = `<defs>
<linearGradient id="chrome" x1="${f(x1)}" y1="${f(y1)}" x2="${f(x2)}" y2="${f(y2)}"><stop offset="0" stop-color="#F4F6F8"/><stop offset="0.5" stop-color="#8E9399"/><stop offset="1" stop-color="#3C4046"/></linearGradient>
<linearGradient id="bin" x1="${f(x1)}" y1="${f(y1)}" x2="${f(x2)}" y2="${f(y2)}"><stop offset="0" stop-color="#55575B"/><stop offset="0.5" stop-color="${C.bin}"/><stop offset="1" stop-color="#1E1F22"/></linearGradient>
<radialGradient id="cone" cx="${f(0.5 + 0.18 * Math.sin(rad(lightDeg)))}" cy="${f(0.5 - 0.18 * Math.cos(rad(lightDeg)))}" r="0.7"><stop offset="0" stop-color="${C.coneHi}"/><stop offset="1" stop-color="${C.coneLo}"/></radialGradient>
<radialGradient id="hub" cx="0.35" cy="0.3" r="0.75"><stop offset="0" stop-color="#C9CCD0"/><stop offset="0.25" stop-color="#4A4C50"/><stop offset="1" stop-color="#121315"/></radialGradient>
<radialGradient id="capG" cx="0.5" cy="0.5" r="0.6"><stop offset="0" stop-color="#1B4F8F"/><stop offset="1" stop-color="#071226"/></radialGradient>
<linearGradient id="scr" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#0E2142"/><stop offset="1" stop-color="#060E1E"/></linearGradient>
${jewel('L')}${jewel('R')}</defs>`;
  s += `<rect width="3840" height="2160" fill="#000"/>`;
  s += binnacle(st) + screen(st) + dial(LX, DY, 'rpm', st, 'L') + dial(RX, DY, 'speed', st, 'R');
  s += `<rect x="1200" y="1515" width="1440" height="560" fill="none" stroke="#2C6E8A" stroke-width="2" stroke-dasharray="12 8" opacity="0.8"/>`;
  return s;
}
const base = { mode: 'COMFORT', shift: 6500, cool: 0.55, wheel: 0, glat: 0 };
const states = [
  { ...base, id: '01_idle', gear: 'N', gPrev: 'R', gNext: '1', kmh: 0, rpm: 850, fuel: 0.8, boost: 0, lines: [['POWER', '0 kW'], ['TORQUE', '0 Nm'], ['TRIP', '12.4 km']], tFL: 0.1, tFR: 0.1, tRL: 0.1, tRR: 0.1, limiter: false },
  { ...base, id: '02_mid_cruise', gear: '4', gPrev: '3', gNext: '5', kmh: 128, rpm: 3600, fuel: 0.62, boost: 0.8, lines: [['POWER', '214 kW'], ['TORQUE', '568 Nm'], ['TRIP', '18.1 km']], tFL: 0.45, tFR: 0.47, tRL: 0.55, tRR: 0.56, limiter: false, wheel: 15, glat: 0.2 },
  { ...base, id: '03_redline_strobe', gear: '5', gPrev: '4', gNext: '6', kmh: 247, rpm: 6720, fuel: 0.55, boost: 1.6, lines: [['POWER', '631 kW'], ['TORQUE', '897 Nm'], ['TRIP', '19.3 km']], tFL: 0.6, tFR: 0.62, tRL: 0.7, tRR: 0.72, limiter: true, strobeOn: true, wheel: 30, mode: 'SPORT', glat: 0.1 },
  { ...base, id: '04_drift_braking', gear: '3', gPrev: '2', gNext: '4', kmh: 96, rpm: 6150, fuel: 0.5, boost: 0.3, lines: [['POWER', '88 kW'], ['TORQUE', '412 Nm'], ['TRIP', '18.9 km']], tFL: 0.7, tFR: 0.62, tRL: 0.92, tRR: 0.95, limiter: false, wheel: 45, glat: 1.3, mode: 'SPORT' },
];
fs.mkdirSync(OUT, { recursive: true });
const b64 = p => fs.readFileSync(p).toString('base64');
const css = `<style>@font-face{font-family:'Saira Semi Condensed';font-weight:500;src:url(data:font/ttf;base64,${b64(FONTS + '/saira-semi-condensed/SairaSemiCondensed-Medium.ttf')})}@font-face{font-family:'Saira Condensed';font-weight:600 700;src:url(data:font/ttf;base64,${b64(FONTS + '/saira-condensed/SairaCondensed-SemiBold.ttf')})}@font-face{font-family:'Titillium Web';font-weight:400 700;src:url(data:font/ttf;base64,${b64(FONTS + '/titillium-web/TitilliumWeb-SemiBold.ttf')})}</style>`;
for (const st of states) {
  fs.writeFileSync(`${OUT}/${st.id}.svg`, `<svg xmlns="http://www.w3.org/2000/svg" width="3840" height="2160" viewBox="0 0 3840 2160">${css}${state(st)}</svg>`);
  fs.writeFileSync(`${OUT}/crop_${st.id}.html`, `<html><body style='margin:0;background:#000;overflow:hidden'><img src='${st.id}.svg' style='position:absolute;left:-1170px;top:-1490px'></body></html>`);
}
console.log('ok');
