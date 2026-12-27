// T50Floodlit board generator: one floodlit tube dial between two low panes. Writes SVG per state + crop HTML.
import fs from 'node:fs';
const OUT = process.argv[2], FONTS = process.argv[3];
const D = 440, R = D / 2, CX = 1920, CY = 1517 + 0.6 * D + 2;
const PW = 420, PH = 276, PCY = CY + 0.33 * D, PDX = 0.6 * D + PW / 2 + 14;
const rad = d => d * Math.PI / 180, f = n => n.toFixed(1);
const P = (cx, cy, r, deg) => [cx + r * Math.sin(rad(deg)), cy - r * Math.cos(rad(deg))];
const T = (str, x, y, size, o = {}) => `<text x="${f(x)}" y="${f(y)}" font-family="${o.font || 'Michroma'}" font-weight="${o.w || 400}" font-size="${f(size)}" fill="${o.c || '#E8ECEF'}" fill-opacity="${o.op ?? 1}" text-anchor="${o.a || 'middle'}" letter-spacing="${o.ls || 0}">${str}</text>`;
const A = k => 125 + 22.7 * k;               // real scale: 0 at ~4 o'clock, clockwise, 13 at ~2 o'clock
const LAMPS = [-35, 35];                      // lamp azimuths under the lip (board choice; real count unknown)
function state(st) {
  const warm = 0;  // floodlight colour stays cool; it never strobes
  let s = `<defs>
<radialGradient id="pod" cx="0.5" cy="0.45" r="0.6"><stop offset="0.75" stop-color="#121416"/><stop offset="1" stop-color="#2A2E33"/></radialGradient>
${LAMPS.map((a, i) => { const [x, y] = P(0.5, 0.5, 0.52, a); return `<radialGradient id="flood${i}" cx="${f(x)}" cy="${f(y)}" r="0.62" fx="${f(x)}" fy="${f(y)}"><stop offset="0" stop-color="#D6E8FF" stop-opacity="1"/><stop offset="0.25" stop-color="#7FB6E0" stop-opacity="0.75"/><stop offset="0.6" stop-color="#1F4A70" stop-opacity="0.25"/><stop offset="1" stop-color="#000" stop-opacity="0"/></radialGradient>`; }).join('')}
<clipPath id="face"><circle cx="${f(CX)}" cy="${f(CY)}" r="${f(R)}"/></clipPath>
<linearGradient id="pane" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#08090B"/><stop offset="1" stop-color="#030304"/></linearGradient>
</defs><rect width="3840" height="2160" fill="#000"/>`;
  // panes (behind the pod), inner edge curving round it
  for (const side of [-1, 1]) {
    const cx = CX + side * PDX, x0 = cx - PW / 2, y0 = PCY - PH / 2;
    s += `<rect x="${f(x0 - 10)}" y="${f(y0 - 26)}" width="${PW + 20}" height="${PH + 36}" rx="26" fill="#121416"/>`;              // hood
    for (let k = 0; k < 14; k++) s += `<rect x="${f(x0 + 30 + k * 28)}" y="${f(y0 - 18)}" width="16" height="6" rx="3" fill="#050506"/>`; // slatted vents
    s += `<rect x="${f(x0)}" y="${f(y0)}" width="${PW}" height="${PH}" rx="18" fill="url(#pane)" stroke="#24272B" stroke-width="2"/>`;
    s += side < 0 ? leftPane(x0, y0, st) : rightPane(x0, y0, st);
  }
  // pod tube
  s += `<circle cx="${f(CX)}" cy="${f(CY + 10)}" r="${f(0.6 * D + 6)}" fill="#000" opacity="0.8"/>`;
  s += `<circle cx="${f(CX)}" cy="${f(CY)}" r="${f(0.6 * D)}" fill="url(#pod)"/>`;
  for (let k = 0; k < 180; k++) { const [a, b] = P(CX, CY, R + 14, k * 2), [c, d] = P(CX, CY, R + 22, k * 2); s += `<line x1="${f(a)}" y1="${f(b)}" x2="${f(c)}" y2="${f(d)}" stroke="#3A3F45" stroke-width="2"/>`; }  // knurled lip
  // inner wall glow near the lamps
  for (const a of LAMPS) { const [x0, y0] = P(CX, CY, R + 7, a - 16), [x1, y1] = P(CX, CY, R + 7, a + 16); s += `<path d="M${f(x0)} ${f(y0)} A${f(R + 7)} ${f(R + 7)} 0 0 1 ${f(x1)} ${f(y1)}" stroke="#BFD9F2" stroke-width="6" stroke-opacity="0.45" fill="none" stroke-linecap="round"/>`; }
  // face: black (OLED) with sunburst seen only where the flood falls
  let rays = '';
  for (let k = 0; k < 144; k++) { const a0 = k * 2.5, [x1, y1] = P(CX, CY, R, a0), [x2, y2] = P(CX, CY, R, a0 + 1.25); rays += `<path d="M${f(CX)} ${f(CY)} L${f(x1)} ${f(y1)} L${f(x2)} ${f(y2)} Z" fill="#FFFFFF"/>`; }
  s += `<g clip-path="url(#face)"><circle cx="${f(CX)}" cy="${f(CY)}" r="${f(R)}" fill="#020405"/>`;
  LAMPS.forEach((a, i) => { s += `<circle cx="${f(CX)}" cy="${f(CY)}" r="${f(R)}" fill="url(#flood${i})" opacity="0.45"/>`; });
  s += `<mask id="lit"><rect width="3840" height="2160" fill="#000"/>${LAMPS.map((a, i) => `<circle cx="${f(CX)}" cy="${f(CY)}" r="${f(R)}" fill="url(#flood${i})"/>`).join("")}</mask><g mask="url(#lit)" opacity="0.35">${rays}</g>`;
  LAMPS.forEach((a, i) => { s += `<g opacity="0.22" style="mix-blend-mode:multiply"></g>`; });
  // ticks and numerals
  for (let k = 0; k <= 13; k += 0.25) {
    const a = A(k), major = Math.abs(k - Math.round(k)) < 1e-6, fine = (k < 1.5 || k > 11.5);
    if (!major && !fine && Math.abs(k * 2 - Math.round(k * 2)) > 1e-6) continue;
    const [x0, y0] = P(CX, CY, R * (major ? 0.90 : 0.94), a), [x1, y1] = P(CX, CY, R * 0.99, a);
    s += `<line x1="${f(x0)}" y1="${f(y0)}" x2="${f(x1)}" y2="${f(y1)}" stroke="#E8ECEF" stroke-width="${major ? 7 : 2}" stroke-opacity="${major ? 0.9 : 0.6}"/>`;
  }
  for (let k = 0; k <= 13; k++) { const [x, y] = P(CX, CY, R * 0.79, A(k)); s += T(String(k), x, y + 11, 25, { c: '#E8ECEF' }); }
  // labels, oil lens, logo zone in the gap at 3 o'clock
  s += `<circle cx="${f(CX)}" cy="${f(CY - 0.38 * R)}" r="8" fill="${st.oil ? '#FF4A1C' : '#2A2A2A'}"/>` + (st.oil ? `<circle cx="${f(CX)}" cy="${f(CY - 0.38 * R)}" r="22" fill="#FF8A3A" opacity="0.3"/>` : '');
  s += T('OIL', CX, CY - 0.38 * R + 28, 11) + T('TEMP', CX, CY - 0.38 * R + 42, 11);
  s += T('RPM', CX, CY + 0.30 * R, 22, { ls: 3 }) + T('x1000', CX, CY + 0.30 * R + 18, 11);
  const [lx, ly] = P(CX, CY, 0.6 * R, 92);
  s += `<rect x="${f(lx - 26)}" y="${f(ly - 30)}" width="52" height="60" rx="4" fill="none" stroke="#7A8088" stroke-width="2" stroke-dasharray="4 3"/>` + T('LOGO', lx, ly + 5, 10, { c: '#7A8088' });
  // needle shadows from each lamp: P' = L + (P − L)·H/(H − h), H 80, h 8 (board units = px)
  const tipA = A(Math.min(st.rpm / 1000, 13.2)), H = 80, h = 8;
  LAMPS.forEach(a => {
    const L = P(CX, CY, R * 1.05, a), tip = P(CX, CY, R * 0.95, tipA), base = [CX, CY];
    const proj = p => [L[0] + (p[0] - L[0]) * H / (H - h), L[1] + (p[1] - L[1]) * H / (H - h)];
    const t2 = proj(tip), b2 = proj(base);
    s += `<line x1="${f(b2[0])}" y1="${f(b2[1])}" x2="${f(t2[0])}" y2="${f(t2[1])}" stroke="#000" stroke-width="9" stroke-opacity="0.38" stroke-linecap="round"/>`;
  });
  s += `</g>`;
  // needle: milled aluminium, red tip, no tail
  const tip = P(CX, CY, R * 0.95, tipA), red = P(CX, CY, R * 0.91, tipA);
  s += `<line x1="${f(CX)}" y1="${f(CY)}" x2="${f(red[0])}" y2="${f(red[1])}" stroke="#DFE3E6" stroke-width="5" stroke-linecap="round"/>`;
  s += `<line x1="${f(red[0])}" y1="${f(red[1])}" x2="${f(tip[0])}" y2="${f(tip[1])}" stroke="#E0342A" stroke-width="5" stroke-linecap="round"/>`;
  s += `<circle cx="${f(CX)}" cy="${f(CY)}" r="${f(0.04 * D)}" fill="#C9CDD2" stroke="#6A7077" stroke-width="2"/>`;
  s += `<circle cx="${f(CX)}" cy="${f(CY)}" r="${f(R)}" fill="none" stroke="#9AA3AC" stroke-width="2.5"/>`;
  // shift rail: 7 jewel lamps on the hood above the pod (house addition; dark until the band, strobes at the limiter)
  for (let i = 0; i < 7; i++) {
    const a = -27 + i * 9, [x, y] = P(CX, CY, 0.6 * D - 10, a);
    const lit = st.limiter ? st.strobeOn : st.rpm >= st.shift * (0.92 + 0.08 * (Math.abs(i - 3) === 3 ? 0 : Math.abs(i - 3) === 2 ? 0.34 : Math.abs(i - 3) === 1 ? 0.67 : 1));
    const col = st.limiter ? '#E0262B' : '#D6E8FF';
    s += `<circle cx="${f(x)}" cy="${f(y)}" r="6.5" fill="${lit ? col : '#16181B'}" stroke="#4A4F55" stroke-width="1.5"/>` + (lit ? `<circle cx="${f(x)}" cy="${f(y)}" r="14" fill="${col}" opacity="0.25"/>` : '');
  }
  s += `<rect x="1200" y="1515" width="1440" height="560" fill="none" stroke="#2C6E8A" stroke-width="2" stroke-dasharray="12 8" opacity="0.8"/>`;
  return s;
}
function leftPane(x0, y0, st) {
  let s = '';
  // telltales row
  s += `<path d="M${f(x0 + 70)} ${f(y0 + 40)} l9 -16 l9 16 z" fill="${st.brake ? '#E0262B' : '#3A1A1C'}"/>`;
  s += `<circle cx="${f(x0 + 220)}" cy="${f(y0 + 32)}" r="10" fill="none" stroke="#E0262B" stroke-opacity="${st.tc ? 1 : 0.25}" stroke-width="3"/>`;
  // tyre status: car outline + four temps
  const cx = x0 + 110, cy = y0 + 160;
  s += `<rect x="${f(cx - 20)}" y="${f(cy - 56)}" width="40" height="112" rx="16" fill="none" stroke="#5A5F66" stroke-width="2"/>`;
  const tyre = (dx, dy, t) => `<rect x="${f(cx + dx - 8)}" y="${f(cy + dy - 15)}" width="16" height="30" rx="4" fill="#D9DDE1"/>` + T(String(t), cx + dx * 2.4, cy + dy + 8, 20, { font: 'Jost', w: 400, c: '#F2F2F2' });
  s += tyre(-30, -36, st.t[0]) + tyre(30, -36, st.t[1]) + tyre(-30, 36, st.t[2]) + tyre(30, 36, st.t[3]);
  s += T('TYRE °C', cx, y0 + 262, 16, { font: 'Jost', w: 400, c: '#B8BCC0', ls: 1 });
  // speed with dim leading zeros
  const sp = String(Math.round(st.kmh)).padStart(3, '0'); const lead = sp.match(/^0*/)[0].length === 3 ? 2 : sp.match(/^0*/)[0].length;
  const dx = x0 + 330;
  for (let i = 0; i < 3; i++) s += T(sp[i], dx - 34 + i * 34, y0 + 110, 56, { font: 'Jost', w: 400, c: '#F2F2F2', op: i < lead ? 0.18 : 1 });
  s += T('KM/H', dx, y0 + 134, 14, { font: 'Jost', c: '#B8BCC0', ls: 2 });
  // fuel and coolant bars
  for (const [i, v] of [[0, st.fuel], [1, st.cool]]) { const bx = dx - 22 + i * 40; for (let k = 0; k < 10; k++) s += `<rect x="${f(bx)}" y="${f(y0 + 250 - k * 10)}" width="12" height="7" fill="${k < v * 10 ? '#F2F2F2' : '#2A2D31'}"/>`; }
  s += T('FUEL', dx - 16, y0 + 278, 11, { font: 'Jost', c: '#B8BCC0' }) + T('H2O', dx + 24, y0 + 278, 11, { font: 'Jost', c: '#B8BCC0' });
  return s;
}
function rightPane(x0, y0, st) {
  // the real HVAC circle becomes the gear ring (the car shows no gear)
  const cx = x0 + 170, cy = y0 + PH / 2 + 4;
  let s = `<circle cx="${f(cx)}" cy="${f(cy)}" r="104" fill="none" stroke="#F2F2F2" stroke-opacity="0.85" stroke-width="2"/>`;
  s += `<line x1="${f(cx - 70)}" y1="${f(cy + 34)}" x2="${f(cx + 70)}" y2="${f(cy + 34)}" stroke="#F2F2F2" stroke-opacity="0.4" stroke-width="1.5"/>`;
  s += T(st.gear, cx, cy + 22, 92, { font: 'Jost', w: 300, c: '#FFFFFF' });
  s += T('GEAR', cx, cy + 66, 16, { font: 'Jost', w: 500, c: '#D6D9DC', ls: 2 });
  s += T(st.mode, cx, cy - 66, 14, { font: 'Jost', w: 500, c: '#B8BCC0', ls: 2 });
  s += T(st.l1, x0 + 360, y0 + 132, 24, { font: 'Jost', c: '#F2F2F2' }) + T(st.l2, x0 + 360, y0 + 164, 18, { font: 'Jost', c: '#B8BCC0' });
  return s;
}
const base = { shift: 11800, mode: 'AUTO', oil: false, brake: false, tc: false, fuel: 0.7, cool: 0.5 };
const states = [
  { ...base, id: '01_idle', rpm: 1000, kmh: 0, gear: 'N', t: [24, 24, 25, 25], l1: '0 kW', l2: 'POWER', limiter: false },
  { ...base, id: '02_mid_cruise', rpm: 5200, kmh: 132, gear: '4', t: [68, 69, 74, 75], l1: '182 kW', l2: 'POWER', limiter: false },
  { ...base, id: '03_redline_strobe', rpm: 12050, kmh: 238, gear: '5', t: [82, 83, 90, 91], l1: '488 kW', l2: 'POWER', limiter: true, strobeOn: true, mode: 'TRACK' },
  { ...base, id: '04_drift_braking', rpm: 6900, kmh: 94, gear: '3', t: [88, 85, 104, 107], l1: '61 kW', l2: 'POWER', limiter: false, brake: true, tc: true, mode: 'TRACK', oil: false },
];
const b64 = p => fs.readFileSync(p).toString('base64');
const css = `<style>@font-face{font-family:'Michroma';src:url(data:font/ttf;base64,${b64(FONTS + '/michroma/Michroma-Regular.ttf')})}@font-face{font-family:'Jost';src:url(data:font/ttf;base64,${b64(FONTS + '/jost/' + fs.readdirSync(FONTS + '/jost').find(n => /\.ttf$/i.test(n)))})}</style>`;
fs.mkdirSync(OUT, { recursive: true });
for (const st of states) {
  fs.writeFileSync(`${OUT}/${st.id}.svg`, `<svg xmlns="http://www.w3.org/2000/svg" width="3840" height="2160" viewBox="0 0 3840 2160">${css}${state(st)}</svg>`);
  fs.writeFileSync(`${OUT}/crop_${st.id}.html`, `<html><body style='margin:0;background:#000;overflow:hidden'><img src='${st.id}.svg' style='position:absolute;left:-1170px;top:-1490px'></body></html>`);
}
console.log('ok');
