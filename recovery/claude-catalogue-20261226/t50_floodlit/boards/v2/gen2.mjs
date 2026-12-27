// T50Floodlit board v2 generator (pre-check of 2026-12-08 applied). One tube dial lit only by hidden rim lamps,
// between two low panes. Writes SVG per state + crop HTML.
import fs from 'node:fs';
const OUT = process.argv[2], FONTS = process.argv[3];
const D = 440, R = D / 2, CX = 1920, CY = 1515 + 0.6 * D + 6;
const PW = 420, PH = 268, PCY = CY + 0.33 * D - 4, PDX = 0.6 * D + PW / 2 + 14;
const HUB = 0.11 * D;                          // gear cap radius (brief: gear on a cap over the hub; real hub is smaller)
const rad = d => d * Math.PI / 180, f = n => n.toFixed(1);
const P = (cx, cy, r, deg) => [cx + r * Math.sin(rad(deg)), cy - r * Math.cos(rad(deg))];
const T = (str, x, y, size, o = {}) => `<text x="${f(x)}" y="${f(y)}" font-family="${o.font || 'Michroma'}" font-weight="${o.w || 400}" font-size="${f(size)}" fill="${o.c || '#E8ECEF'}" fill-opacity="${o.op ?? 1}" text-anchor="${o.a || 'middle'}" letter-spacing="${o.ls || 0}">${str}</text>`;
const A = k => 140 + 20.8 * k;                 // R1: 0 at ~4:40 (140°), clockwise, 13 at ~1:40 (410° = 50°); photos carry a few degrees of perspective error
const LAMPS = [{ a: -32, w: 0.30, span: 40 }, { a: 50, w: 0.50, span: 70 }];   // R6: right lamp brighter and wider, as ref_01
const SHIFT = '#FF6A2A';                        // palette `shift` stand-in for the lamp ramp (brief: white to shift over the last tenth)
const hex = c => [1, 3, 5].map(i => parseInt(c.slice(i, i + 2), 16));
const mix = (a, b, t) => '#' + hex(a).map((v, i) => Math.round(v + (hex(b)[i] - v) * t).toString(16).padStart(2, '0')).join('').toUpperCase();
const rnd = k => { const x = Math.sin(k * 12.9898) * 43758.5453; return x - Math.floor(x); };   // deterministic ray widths

function state(st) {
  const t = Math.max(0, Math.min(1, (st.rpm - 0.9 * st.shift) / (0.1 * st.shift)));
  const lamp = mix('#D6E8FF', SHIFT, t);
  let s = `<defs>
<radialGradient id="pod" cx="0.5" cy="0.45" r="0.6"><stop offset="0.75" stop-color="#121416"/><stop offset="1" stop-color="#24282D"/></radialGradient>
${LAMPS.map((L, i) => { const [x, y] = P(0.5, 0.5, 0.52, L.a); return `<radialGradient id="flood${i}" cx="${f(x)}" cy="${f(y)}" r="0.66" fx="${f(x)}" fy="${f(y)}"><stop offset="0" stop-color="${lamp}" stop-opacity="1"/><stop offset="0.25" stop-color="${mix(lamp, '#3A6E98', 0.5)}" stop-opacity="0.75"/><stop offset="0.6" stop-color="#1F4A70" stop-opacity="0.25"/><stop offset="1" stop-color="#000" stop-opacity="0"/></radialGradient>`; }).join('')}
<radialGradient id="cap" cx="0.4" cy="0.35" r="0.7"><stop offset="0" stop-color="#3A3F45"/><stop offset="1" stop-color="#14171A"/></radialGradient>
<filter id="soft" x="-20%" y="-20%" width="140%" height="140%"><feGaussianBlur stdDeviation="10"/></filter>
<filter id="shadowBlur" x="-20%" y="-20%" width="140%" height="140%"><feGaussianBlur stdDeviation="2"/></filter>
<clipPath id="face"><circle cx="${f(CX)}" cy="${f(CY)}" r="${f(R)}"/></clipPath>
<linearGradient id="pane" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#08090B"/><stop offset="1" stop-color="#030304"/></linearGradient>
</defs><rect width="3840" height="2160" fill="#000"/>`;
  // ---- panes, inner edge curving round the pod (R12), finer vent slats
  const rc = 0.6 * D + 16;
  for (const side of [-1, 1]) {
    const cx = CX + side * PDX, x0 = cx - PW / 2, y0 = PCY - PH / 2, y1 = y0 + PH;
    const outer = side < 0 ? x0 : x0 + PW;
    const inner = y => CX + side * -1 * -Math.sqrt(Math.max(0, rc * rc - (y - CY) ** 2)) * -1;   // circle edge x at height y on this side
    const ix = y => CX + side * -Math.sqrt(Math.max(0, rc * rc - (y - CY) ** 2)) * -1 * -1;
    const edge = y => side < 0 ? Math.min(CX - Math.sqrt(Math.max(0, rc * rc - (y - CY) ** 2)), x0 + PW + 36) : Math.max(CX + Math.sqrt(Math.max(0, rc * rc - (y - CY) ** 2)), x0 - 36);
    const pts = []; for (let k = 0; k <= 12; k++) { const y = y0 + PH * k / 12; pts.push([edge(y), y]); }
    const path = (pad) => `M${f(outer + side * -pad * 0)} ${f(y0 - pad)} ` + pts.map(([x, y], k) => `L${f(x - side * pad)} ${f(k === 0 ? y0 - pad : k === 12 ? y1 + pad : y)}`).join(' ') + ` L${f(outer - side * pad)} ${f(y1 + pad)} Z`;
    s += `<path d="${path(10)}" fill="#121416" stroke-linejoin="round"/>`;   // hood
    for (let k = 0; k < 22; k++) { const vx = (side < 0 ? x0 + 20 : edge(y0) + 20) + k * 16; if (vx > (side < 0 ? edge(y0) - 24 : x0 + PW - 24)) break; s += `<rect x="${f(vx)}" y="${f(y0 - 7)}" width="9" height="4" rx="2" fill="#050506"/>`; }
    s += `<path d="${path(0)}" fill="url(#pane)" stroke="#24272B" stroke-width="2"/>`;
    s += side < 0 ? leftPane(x0, y0, edge, st) : rightPane(x0, y0, edge, st);
  }
  // ---- pod tube; knurl only along the lip outside the gap (R4)
  s += `<circle cx="${f(CX)}" cy="${f(CY + 10)}" r="${f(0.6 * D + 6)}" fill="#000" opacity="0.8"/><circle cx="${f(CX)}" cy="${f(CY)}" r="${f(0.6 * D)}" fill="url(#pod)"/>`;
  for (let k = 0; k < 180; k++) { const a = k * 2; if (a > 42 && a < 148) continue; const [x0, y0] = P(CX, CY, R + 14, a), [x1, y1] = P(CX, CY, R + 22, a); s += `<line x1="${f(x0)}" y1="${f(y0)}" x2="${f(x1)}" y2="${f(y1)}" stroke="#3A3F45" stroke-width="1" stroke-opacity="0.22"/>`; }
  // soft wall glow on the lip near each lamp (R6): blurred, wider on the right
  for (const L of LAMPS) { const [x0, y0] = P(CX, CY, R + 9, L.a - L.span / 2), [x1, y1] = P(CX, CY, R + 9, L.a + L.span / 2); s += `<path d="M${f(x0)} ${f(y0)} A${f(R + 9)} ${f(R + 9)} 0 0 1 ${f(x1)} ${f(y1)}" stroke="${lamp}" stroke-width="12" stroke-opacity="${f(0.7 * L.w)}" fill="none" filter="url(#soft)"/>`; }
  // ---- face: OLED black floor, uneven brushed rays seen faintly everywhere and strongly where the flood falls (R5)
  let rays = ''; let a = 0, k = 0;
  while (a < 360) { const w = 3 + 7 * rnd(k), b = 0.4 + 0.6 * rnd(k + 99); const [x1, y1] = P(CX, CY, R, a), [x2, y2] = P(CX, CY, R, a + w * 0.55); rays += `<path d="M${f(CX)} ${f(CY)} L${f(x1)} ${f(y1)} L${f(x2)} ${f(y2)} Z" fill="#FFFFFF" fill-opacity="${f(b)}"/>`; a += w; k++; }
  s += `<g clip-path="url(#face)"><circle cx="${f(CX)}" cy="${f(CY)}" r="${f(R)}" fill="#0A1118"/>`;
  s += `<g opacity="0.05">${rays}</g>`;
  LAMPS.forEach((L, i) => { s += `<circle cx="${f(CX)}" cy="${f(CY)}" r="${f(R)}" fill="url(#flood${i})" opacity="${f(0.9 * L.w)}"/>`; });
  s += `<mask id="lit"><rect width="3840" height="2160" fill="#000"/>${LAMPS.map((L, i) => `<circle cx="${f(CX)}" cy="${f(CY)}" r="${f(R)}" fill="url(#flood${i})" opacity="${f(2 * L.w)}"/>`).join('')}</mask><g mask="url(#lit)" opacity="0.30">${rays}</g>`;
  // numeral band flattened so the numerals keep contrast on the lit wedge (L6)
  s += `<circle cx="${f(CX)}" cy="${f(CY)}" r="${f(R * 0.835)}" fill="none" stroke="#000" stroke-width="${f(R * 0.17)}" stroke-opacity="0.32"/>`;
  // ticks (block ticks kept at weight, R4) and numerals (R7: Oxanium 600 at 0.82R)
  for (let q = 0; q <= 13.0001; q += 0.25) {
    const ang = A(q), major = Math.abs(q - Math.round(q)) < 1e-6, fine = (q < 1.5 || q > 11.5);
    if (!major && !fine && Math.abs(q * 2 - Math.round(q * 2)) > 1e-6) continue;
    const [x0, y0] = P(CX, CY, R * (major ? 0.91 : 0.945), ang), [x1, y1] = P(CX, CY, R * 0.99, ang);
    s += `<line x1="${f(x0)}" y1="${f(y0)}" x2="${f(x1)}" y2="${f(y1)}" stroke="#E8ECEF" stroke-width="${major ? 7 : 2}" stroke-opacity="${major ? 0.9 : 0.6}"/>`;
  }
  for (let q = 0; q <= 13; q++) { const [x, y] = P(CX, CY, R * 0.80, A(q)); s += T(String(q), x, y + 10, 26, { font: 'Oxanium', w: 600 }); }
  // oil lens (R8, at 0.40R so its label clears the gear cap) lit while the tyres are cold (stand-in), RPM label (R7), logo zone in the gap (R1)
  const oy = CY - 0.40 * R;
  s += `<circle cx="${f(CX)}" cy="${f(oy)}" r="7" fill="${st.oil ? '#FF4A1C' : '#2A2A2A'}"/>` + (st.oil ? `<circle cx="${f(CX)}" cy="${f(oy)}" r="20" fill="#FF8A3A" opacity="0.3"/>` : '');
  s += T('OIL', CX, oy + 24, 11) + T('TEMP', CX, oy + 37, 11);
  s += T('RPM', CX, CY + 0.36 * R, 20, { ls: 3 }) + T('x1000', CX, CY + 0.36 * R + 17, 13);
  const [lx, ly] = P(CX, CY, 0.6 * R, 95);
  s += `<rect x="${f(lx - 26)}" y="${f(ly - 30)}" width="52" height="60" rx="4" fill="none" stroke="#7A8088" stroke-width="2" stroke-dasharray="4 3"/>` + T('LOGO', lx, ly + 5, 10, { c: '#9AA0A8' });
  // computed needle shadows, soft and tapered (R14): P' = L + (P − L)·H/(H − h), H 80, h 8
  const tipA = A(Math.min(st.rpm / 1000, 13.2)), H = 80, h = 8;
  const needlePts = (w0, w1, r0, r1) => { const b = P(CX, CY, r0, tipA), e = P(CX, CY, r1, tipA), n = [Math.cos(rad(tipA)), Math.sin(rad(tipA))]; return [[b[0] + n[0] * w0, b[1] + n[1] * w0], [e[0] + n[0] * w1, e[1] + n[1] * w1], [e[0] - n[0] * w1, e[1] - n[1] * w1], [b[0] - n[0] * w0, b[1] - n[1] * w0]]; };
  LAMPS.forEach(L => {
    const Lp = P(CX, CY, R * 1.05, L.a), proj = p => [Lp[0] + (p[0] - Lp[0]) * H / (H - h), Lp[1] + (p[1] - Lp[1]) * H / (H - h)];
    const poly = needlePts(2, 0.75, HUB, R * 0.95).map(proj);
    s += `<path d="M${poly.map(p => p.map(f).join(' ')).join(' L')} Z" fill="#000" fill-opacity="${f(Math.min(0.3, 0.6 * L.w))}" filter="url(#shadowBlur)"/>`;
  });
  s += `</g>`;
  // ---- needle: tapered milled aluminium blade (R2), tinted by the lamps, small red tip; passes under the gear cap
  const np = needlePts(2, 0.75, HUB - 6, R * 0.91), rp = needlePts(1, 0.75, R * 0.91, R * 0.95);
  s += `<path d="M${np.map(p => p.map(f).join(' ')).join(' L')} Z" fill="${mix('#DFE3E6', lamp, 0.25)}"/><path d="M${rp.map(p => p.map(f).join(' ')).join(' L')} Z" fill="#E0342A"/>`;
  // gear cap (brief rank 1; R3 spun finish, bright rim only on the lamp side)
  s += `<circle cx="${f(CX)}" cy="${f(CY)}" r="${f(HUB)}" fill="url(#cap)"/>`;
  { const [x0, y0] = P(CX, CY, HUB - 1, 10), [x1, y1] = P(CX, CY, HUB - 1, 70); s += `<path d="M${f(x0)} ${f(y0)} A${f(HUB - 1)} ${f(HUB - 1)} 0 0 1 ${f(x1)} ${f(y1)}" stroke="${lamp}" stroke-width="1.5" stroke-opacity="0.8" fill="none"/>`; }
  s += T(st.gear, CX, CY + 23, 66, { font: 'Saira Condensed', w: 800, c: '#FFFFFF' });
  // face lip: dim ring, lit only near the lamps (L1)
  s += `<circle cx="${f(CX)}" cy="${f(CY)}" r="${f(R)}" fill="none" stroke="#4A5058" stroke-width="1.5"/>`;
  for (const L of LAMPS) { const [x0, y0] = P(CX, CY, R, L.a - L.span / 2), [x1, y1] = P(CX, CY, R, L.a + L.span / 2); s += `<path d="M${f(x0)} ${f(y0)} A${f(R)} ${f(R)} 0 0 1 ${f(x1)} ${f(y1)}" stroke="${lamp}" stroke-width="2" stroke-opacity="${f(L.w)}" fill="none"/>`; }
  // ---- shift strip: 7 stones (16 px) on the pod crown (house addition, logged), off at ~20 %, white in the band, red strobe at the limiter
  for (let i = 0; i < 7; i++) {
    const ang = -27 + i * 9, [x, y] = P(CX, CY, 0.6 * D - 16, ang);
    const lit = st.limiter ? st.strobeOn : st.rpm >= st.shift * (0.92 + 0.08 * (Math.abs(i - 3) === 3 ? 0 : Math.abs(i - 3) === 2 ? 0.34 : Math.abs(i - 3) === 1 ? 0.67 : 1));
    const col = st.limiter ? '#E0262B' : '#E8ECEF';
    s += `<circle cx="${f(x)}" cy="${f(y)}" r="8" fill="${lit ? col : '#3A3F45'}" fill-opacity="${lit ? 1 : 0.2}"/>` + (lit ? `<circle cx="${f(x)}" cy="${f(y)}" r="12" fill="${col}" opacity="0.22"/>` : '');
  }
  return s;
}
function leftPane(x0, y0, edge, st) {
  let s = '';
  // tell-tales as the car: red, green (side lights, steady), red; off states dim grey (L7, R11)
  s += `<path d="M${f(x0 + 60)} ${f(y0 + 38)} l9 -16 l9 16 z" fill="${st.brake ? '#E0262B' : '#2E3236'}"/>`;
  s += `<g stroke="#3CC46A" stroke-opacity="0.7" stroke-width="2.5" fill="none"><circle cx="${f(x0 + 140)}" cy="${f(y0 + 30)}" r="6"/><path d="M${f(x0 + 128)} ${f(y0 + 24)} h-6 M${f(x0 + 128)} ${f(y0 + 30)} h-6 M${f(x0 + 128)} ${f(y0 + 36)} h-6 M${f(x0 + 152)} ${f(y0 + 24)} h6 M${f(x0 + 152)} ${f(y0 + 30)} h6 M${f(x0 + 152)} ${f(y0 + 36)} h6"/></g>`;
  s += `<circle cx="${f(x0 + 222)}" cy="${f(y0 + 30)}" r="10" fill="none" stroke="${st.tc ? '#E0262B' : '#3A3E42'}" stroke-width="3"/>`;
  // tyre status: car outline, pads tinted by temperature at low luminance, white figures, °C header (R11, L1)
  const cx = x0 + 100, cy = y0 + 150;
  s += `<rect x="${f(cx - 20)}" y="${f(cy - 56)}" width="40" height="112" rx="16" fill="none" stroke="#5A5F66" stroke-width="2"/>`;
  const pad = v => v < 50 ? '#3A5A78' : v > 100 ? '#9A5A2A' : '#4E5358';
  const tyre = (dx, dy, v) => `<rect x="${f(cx + dx - 8)}" y="${f(cy + dy - 15)}" width="16" height="30" rx="4" fill="${pad(v)}"/>` + T(String(v), cx + dx * 2.5, cy + dy + 8, 20, { font: 'Jost', w: 400, c: '#F2F2F2' });
  s += tyre(-30, -36, st.t[0]) + tyre(30, -36, st.t[1]) + tyre(-30, 36, st.t[2]) + tyre(30, 36, st.t[3]);
  s += T('°C', cx + 75, cy - 70, 12, { font: 'Jost', c: '#B8BCC0' }) + T('TYRE STATUS', cx, y0 + 252, 14, { font: 'Jost', w: 500, c: '#C8CCD0', ls: 1 });
  // speed with dim leading zeros (the car's left pane)
  const sp = String(Math.round(st.kmh)).padStart(3, '0'); const lead = sp === '000' ? 2 : sp.match(/^0*/)[0].length;
  const dx = x0 + 300;
  for (let i = 0; i < 3; i++) s += T(sp[i], dx - 32 + i * 32, y0 + 104, 54, { font: 'Jost', w: 400, c: '#F2F2F2', op: i < lead ? 0.18 : 1 });
  s += T('KM/H', dx, y0 + 128, 13, { font: 'Jost', c: '#C8CCD0', ls: 2 });
  // two bars as the car: fuel (pump pictogram) and the hottest tyre (thermometer; stand-in for coolant), red top marks
  const hot = Math.max(...st.t);
  for (const [i, v] of [[0, st.fuel], [1, Math.min(1, Math.max(0, (hot - 40) / 90))]]) {
    const bx = dx - 22 + i * 40;
    for (let q = 0; q < 10; q++) s += `<rect x="${f(bx)}" y="${f(y0 + 238 - q * 10)}" width="12" height="7" fill="${q < v * 10 ? '#F2F2F2' : '#2A2D31'}"/>`;
    s += `<rect x="${f(bx)}" y="${f(y0 + 238 - 100)}" width="12" height="3" fill="#E0262B"/>`;
  }
  s += `<path d="M${f(dx - 22)} ${f(y0 + 252)} h8 v12 h-8 z M${f(dx - 14)} ${f(y0 + 255)} l3 2 v7" fill="none" stroke="#C8CCD0" stroke-width="1.5"/>`;
  s += `<path d="M${f(dx + 24)} ${f(y0 + 250)} v10" stroke="#C8CCD0" stroke-width="2"/><circle cx="${f(dx + 24)}" cy="${f(y0 + 263)}" r="3.5" fill="none" stroke="#C8CCD0" stroke-width="1.5"/>`;
  // brake bar on the pane's inner edge (brief)
  const ex = x0 + PW - 18;
  s += `<rect x="${f(ex)}" y="${f(y0 + 40)}" width="4" height="${PH - 80}" fill="#2A2D31"/><rect x="${f(ex)}" y="${f(y0 + 40 + (PH - 80) * (1 - st.brakeV))}" width="4" height="${f((PH - 80) * st.brakeV)}" fill="#E8ECEF"/>`;
  return s;
}
function rightPane(x0, y0, edge, st) {
  // the car's ring (its HVAC dial) carries the G-ball (brief); power with a peak hold stacked in the car's right column
  const cx = x0 + 150, cy = y0 + PH / 2 + 2;
  let s = `<circle cx="${f(cx)}" cy="${f(cy)}" r="100" fill="none" stroke="#F2F2F2" stroke-opacity="0.45" stroke-width="2"/>`;
  s += `<circle cx="${f(cx)}" cy="${f(cy)}" r="48" fill="none" stroke="#F2F2F2" stroke-opacity="0.18" stroke-width="1"/><path d="M${f(cx - 100)} ${f(cy)} h200 M${f(cx)} ${f(cy - 100)} v200" stroke="#F2F2F2" stroke-opacity="0.12"/>`;
  const gx = cx + 66 * Math.max(-1.5, Math.min(1.5, st.glat)), gy = cy - 66 * Math.max(-1.5, Math.min(1.5, st.glong));
  s += `<circle cx="${f(gx)}" cy="${f(gy)}" r="11" fill="#F2F2F2"/>` + T('G', cx, cy + 86, 13, { font: 'Jost', w: 500, c: '#C8CCD0', ls: 2 });
  const px = x0 + PW - 52;
  s += T(String(st.kw), px, y0 + 110, 40, { font: 'Jost', w: 400, c: '#F2F2F2', a: 'end' }) + T('kW', px + 6, y0 + 110, 14, { font: 'Jost', c: '#C8CCD0', a: 'start' }) + T('POWER', px, y0 + 136, 12, { font: 'Jost', w: 500, c: '#C8CCD0', a: 'end', ls: 1 });
  const bw = 90, bx = px - bw, by = y0 + 152;
  s += `<rect x="${f(bx)}" y="${f(by)}" width="${bw}" height="4" fill="#2A2D31"/><rect x="${f(bx)}" y="${f(by)}" width="${f(bw * st.kw / 500)}" height="4" fill="#E8ECEF"/><rect x="${f(bx + bw * st.peak / 500 - 1)}" y="${f(by - 5)}" width="2" height="14" fill="#E8ECEF"/>`;
  s += T('PEAK ' + st.peak, px, by + 24, 11, { font: 'Jost', c: '#C8CCD0', a: 'end' });
  // throttle bar on the pane's inner edge (brief)
  const ex = x0 + 14;
  s += `<rect x="${f(ex)}" y="${f(y0 + 40)}" width="4" height="${PH - 80}" fill="#2A2D31"/><rect x="${f(ex)}" y="${f(y0 + 40 + (PH - 80) * (1 - st.thr))}" width="4" height="${f((PH - 80) * st.thr)}" fill="#E8ECEF"/>`;
  return s;
}
const base = { shift: 11800, oil: false, brake: false, tc: false, fuel: 0.7, glat: 0, glong: 0, brakeV: 0, thr: 0 };
const states = [
  { ...base, id: '01_idle', rpm: 1000, kmh: 0, gear: 'N', t: [24, 24, 25, 25], kw: 0, peak: 0, oil: true },
  { ...base, id: '02_mid_cruise', rpm: 5200, kmh: 132, gear: '4', t: [68, 69, 74, 75], kw: 182, peak: 236, glat: 0.2, glong: 0.05, thr: 0.35 },
  { ...base, id: '03_redline_strobe', rpm: 12050, kmh: 238, gear: '5', t: [82, 83, 90, 91], kw: 488, peak: 492, limiter: true, strobeOn: true, glong: 0.35, thr: 1 },
  { ...base, id: '04_drift_braking', rpm: 6900, kmh: 94, gear: '3', t: [88, 85, 104, 107], kw: 61, peak: 412, brake: true, tc: true, glat: 1.1, glong: -0.6, brakeV: 0.8 },
];
const b64 = p => fs.readFileSync(p).toString('base64');
const css = `<style>@font-face{font-family:'Michroma';src:url(data:font/ttf;base64,${b64(FONTS + '/michroma/Michroma-Regular.ttf')})}@font-face{font-family:'Jost';src:url(data:font/ttf;base64,${b64(FONTS + '/jost/Jost[wght].ttf')})}@font-face{font-family:'Oxanium';src:url(data:font/ttf;base64,${b64(FONTS + '/oxanium/Oxanium[wght].ttf')})}@font-face{font-family:'Saira Condensed';font-weight:800;src:url(data:font/ttf;base64,${b64(FONTS + '/saira-condensed/SairaCondensed-ExtraBold.ttf')})}</style>`;
fs.mkdirSync(OUT, { recursive: true });
for (const st of states) {
  const body = state(st);
  fs.writeFileSync(`${OUT}/${st.id}.svg`, `<svg xmlns="http://www.w3.org/2000/svg" width="3840" height="2160" viewBox="0 0 3840 2160">${css}${body}</svg>`);
  fs.writeFileSync(`${OUT}/${st.id}_guide.svg`, `<svg xmlns="http://www.w3.org/2000/svg" width="3840" height="2160" viewBox="0 0 3840 2160">${css}${body}<rect x="1200" y="1515" width="1440" height="560" fill="none" stroke="#2C6E8A" stroke-width="2" stroke-dasharray="12 8"/></svg>`);
  fs.writeFileSync(`${OUT}/crop_${st.id}.html`, `<html><body style='margin:0;background:#000;overflow:hidden'><img src='${st.id}_guide.svg' style='position:absolute;left:-1170px;top:-1490px'></body></html>`);
}
console.log('ok');
