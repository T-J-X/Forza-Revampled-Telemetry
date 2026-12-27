// PaganiHorologerie board v4.0, live layer (dash thread, 2026-12-22). Hardware: hw50.mjs, redrawn from daylight photos of real cars.
// What moves here from v3.6, each with its photo in references\views_2026-12-22:
// - Scales as on the car (A3, C3, E1, ref_01): both dials start at 7 o'clock (-150 deg); 40 deg per 1,000 rpm (280 deg for a 7,000 scale),
//   0.75 deg per km/h (285 deg), numerals 0, 20, then every 30 to 380. mph has no photo: 0 to 240 every 30 on the same sweep, ours.
// - Lettering (E1): slim, narrow, upright cream numerals wholly on the black ring (r 121), short white tick dashes outside them.
// - The unit is engraved in black slab serif at the lower left of the silver centre (A8, A9), not in the plaque.
// - The screen (A7, D2): boost bar, speed and fuel bar over the crossbar; under it the gear between two bowed light lines; the brand oval's
//   place on the bottom edge is the logo zone (the driven car's logo, here the Porsche).
// - The rev limiter keeps its two homes: the tach's own ring, and the capsule's two lines round the gear (white at rest, warm at the
//   shift, steady red on the limiter: the real screen draws them red in SPORT). Only the ring's tip strobes.
// - The needle (C1, C2, A9): slim lit blade, skeleton counterweight past the hub.
import fs from 'node:fs';
const [OUT, FONTS, LOGO] = process.argv.slice(2);
const E = [1200, 1515], R = 170, LX = 1200 + 261, RX = 1200 + 1179, DY = 1515 + 337, CX = 1920;
const TIP_ON = '#FFE8EC', TIP_OFF = '#3A1612', TIP_DEG = 11;
const C = { ink: '#E8DEC8', inkDim: '#8F8676', cyan: '#3FE0FF', yel: '#FFD24A', red: '#FF2A1E', warm: '#FFE9C2', line: '#C9CCD6' };
const rad = d => d * Math.PI / 180, f = n => n.toFixed(2);
const P = (cx, cy, r, deg) => [cx + r * Math.sin(rad(deg)), cy - r * Math.cos(rad(deg))];
const tick = (cx, cy, r0, r1, a, w, col, op = 1) => { const [x0, y0] = P(cx, cy, r0, a), [x1, y1] = P(cx, cy, r1, a); return `<line x1="${f(x0)}" y1="${f(y0)}" x2="${f(x1)}" y2="${f(y1)}" stroke="${col}" stroke-width="${w}" stroke-opacity="${op}"/>`; };
const T = (str, x, y, size, o = {}) => `<text x="${f(x)}" y="${f(y)}" font-family="${o.font || 'Saira Condensed'}" font-weight="${o.w || 600}" font-size="${f(size)}" fill="${o.c || C.ink}" fill-opacity="${o.op ?? 1}" text-anchor="${o.a || 'middle'}" letter-spacing="${o.ls || 0}"${o.rot ? ` transform="rotate(${o.rot} ${f(x)} ${f(y)})"` : ''}>${str}</text>`;
const arc = (cx, cy, r, a0, a1, w, col, op = 1) => { const [x0, y0] = P(cx, cy, r, a0), [x1, y1] = P(cx, cy, r, a1); return `<path d="M${f(x0)} ${f(y0)} A${f(r)} ${f(r)} 0 ${a1 - a0 > 180 ? 1 : 0} 1 ${f(x1)} ${f(y1)}" stroke="${col}" stroke-width="${w}" stroke-opacity="${op}" fill="none"/>`; };
let LAYERS = [];
const img = (file, x, y, w, h, deg = 0, top = false) => { LAYERS.push({ file, x, y, w, h, deg, top }); };
const sprite = (file, cx, cy, size, deg, top = false) => img(file, cx - size / 2, cy - size / 2, size, size, deg, top);

const A0 = -150;
const rev = { full: 7, span: 280, a: k => A0 + 280 * k / 7 }, LIMIT = 6.7;
const SPEED = {
  'km/h': { a: v => A0 + 285 * v / 380, max: 380, nums: [0, ...Array.from({ length: 13 }, (_, i) => 20 + 30 * i)], tick: 10, unit: 'Km/h' },
  mph: { a: v => A0 + 285 * v / 240, max: 240, nums: Array.from({ length: 9 }, (_, i) => 30 * i), tick: 10, unit: 'Mph' },
};
const rimLight = (cx, id) => `<defs><linearGradient id="rim${id}" x1="0" y1="${DY - 171}" x2="0" y2="${DY + 171}" gradientUnits="userSpaceOnUse"><stop offset="0" stop-color="#FFFFFF"/><stop offset="1" stop-color="#B9A8FF"/></linearGradient></defs><circle cx="${cx}" cy="${DY}" r="171" fill="none" stroke="url(#rim${id})" stroke-width="3" stroke-opacity="0.19"/>`;
const engrave = (cx, a, b) => { const x = cx - (b ? 45 : 50), y = DY + 24; return `<g transform="rotate(-17 ${x} ${y})">` + T(a, x, y, b ? 13 : 16, { font: 'STIX Two Text', w: 700, c: '#050506', op: 0.9, ls: 0.5 }) + (b ? T(b, x, y + 12, 13, { font: 'STIX Two Text', w: 700, c: '#050506', op: 0.9, ls: 0.5 }) : '') + '</g>'; };
// the needle, pointing up from its pivot: soft shadow, skeleton counterweight, lit blade
const blade = (g) => `M${-3.4 - g} -26 L${-1.3 - g} ${-151 - g} L${1.3 + g} ${-151 - g} L${3.4 + g} -26 Z`;
const needle = (cx, deg) => `<g transform="translate(${cx} ${DY}) rotate(${f(deg)})"><path d="${blade(3)}" fill="#000" fill-opacity="0.8" filter="url(#sh)"/><path d="M-4 24 L-7 58 Q-7 63 -2 63 L2 63 Q7 63 7 58 L4 24" fill="none" stroke="#000" stroke-opacity="0.75" stroke-width="7" filter="url(#sh)"/><path d="M-4 24 L-7 58 Q-7 63 -2 63 L2 63 Q7 63 7 58 L4 24" fill="none" stroke="url(#steel)" stroke-width="2.6"/><path d="${blade(1.2)}" fill="#B9B4E8" fill-opacity="0.35" filter="url(#gl)"/><path d="${blade(0)}" fill="#EDEBFF"/><path d="M-1.3 -28 L-0.6 -149 L0.6 -149 L1.3 -28 Z" fill="#FFF"/></g>`;
const DEFS = `<defs><filter id="sh" x="-20" y="-180" width="40" height="260" filterUnits="userSpaceOnUse"><feGaussianBlur stdDeviation="4"/></filter><filter id="gl" x="-20" y="-180" width="40" height="260" filterUnits="userSpaceOnUse"><feGaussianBlur stdDeviation="2.2"/></filter><linearGradient id="steel" x1="-8" y1="0" x2="8" y2="0" gradientUnits="userSpaceOnUse"><stop offset="0" stop-color="#D9DBE2"/><stop offset="0.5" stop-color="#6F727A"/><stop offset="1" stop-color="#A9ACB5"/></linearGradient></defs>`;

function dialNumerals(cx, list, size, col) { return list.map(([a, t, c]) => { const [x, y] = P(cx, DY, t === '0' && size < 30 ? 128 : 121, t === '0' ? a + (size < 30 ? 2 : 5) : a); return T(t, x, y + size * 0.35, size, { c: c || col, w: 600 }); }).join(''); }
function tach(st) {
  const cx = LX, sh = st.shift / 1000, now = st.rpm / 1000, hot = st.phase === 'shift' || st.phase === 'limiter'; let s = rimLight(cx, 'T');
  s += arc(cx, DY, 162.35, rev.a(sh), rev.a(LIMIT), 8, C.red, st.phase === 'limiter' ? 1 : 0.5);
  if (now > 0.85 * sh) {
    const a1 = rev.a(Math.min(now, LIMIT)), a0 = rev.a(0.85 * sh), col = st.phase === 'limiter' ? C.red : st.phase === 'shift' ? C.warm : C.ink;
    s += arc(cx, DY, 162.35, a0, a1, 11, col, st.phase === 'build' ? 0.85 : 1);
    if (st.phase !== 'build') s += arc(cx, DY, 162.35, a0, a1, 24, col, 0.18);
    if (st.phase === 'limiter') { const t1 = rev.a(LIMIT), t0 = t1 - TIP_DEG; s += arc(cx, DY, 162.35, t0 - 1.5, t1, 13, '#000'); s += st.tip === 'on' ? arc(cx, DY, 162.35, t0, t1, 11, TIP_ON) + arc(cx, DY, 162.35, t0 + 2, t1 - 2, 5, '#FFFFFF') : arc(cx, DY, 162.35, t0, t1, 11, TIP_OFF); }
  }
  for (let i = 0; i <= 28; i++) { const k = i / 4, major = i % 4 === 0; s += tick(cx, DY, major ? 142 : 146, 154, rev.a(k), major ? 3.2 : 2, hot && k >= sh ? C.red : C.ink, major ? 0.95 : 0.6); }
  s += dialNumerals(cx, Array.from({ length: 8 }, (_, k) => [rev.a(k), String(k), hot && k >= sh ? C.red : 0]), 38, C.ink) + engrave(cx, 'RPM', '×1000');
  sprite('crown_wheel_k0.png', cx, DY + 112.2, 110, now * 36); sprite('port_bridge_k0.png', cx, DY + 112.2, 110, 0);
  s += needle(cx, rev.a(Math.min(now, 7.1))); sprite(`hub_k${st.key}.png`, cx, DY, 72, 0, true);
  return s;
}
function speedo(st) {
  const cx = RX, S = SPEED[st.unit]; let s = rimLight(cx, 'S');
  for (let v = 0; v <= S.max; v += S.tick) { const major = S.nums.includes(v); s += tick(cx, DY, major ? 142 : 146, 154, S.a(v), major ? 3 : 2, C.ink, major ? 0.95 : 0.55); }
  s += dialNumerals(cx, S.nums.map(v => [S.a(v), String(v)]), 29, C.ink) + engrave(cx, S.unit);
  sprite('crown_wheel_k0.png', cx, DY + 112.2, 110, st.v * 1.2); sprite('port_bridge_k0.png', cx, DY + 112.2, 110, 0);
  s += needle(cx, S.a(Math.min(st.v, S.max * 1.02))); sprite(`hub_k${st.key}.png`, cx, DY, 72, 0, true);
  return s;
}
// the lamp on the hub's bevel: warm at the shift, steady red on the limiter (RL12); over the hub sprite
const lamp = st => st.phase === 'shift' || st.phase === 'limiter' ? `<circle cx="${LX}" cy="${DY}" r="27" fill="none" stroke="${st.phase === 'limiter' ? C.red : C.warm}" stroke-width="3"/><circle cx="${LX}" cy="${DY}" r="27" fill="none" stroke="${st.phase === 'limiter' ? C.red : C.warm}" stroke-width="11" stroke-opacity="0.18"/>` : '';

const SX0 = E[0] + 499, SX1 = E[0] + 941, Y = y => E[1] + y;
// one gear capsule: two bowed lines from under the crossbar to the logo, 9 px of bow (A7, D2)
const DRUM = { y0: 166, y1: 412, x: 84, bow: 9 };
const capsule = (side, w, col, op) => { const x = CX + side * DRUM.x, y0 = Y(DRUM.y0), y1 = Y(DRUM.y1), h = (y1 - y0) / 2, r = (h * h + DRUM.bow * DRUM.bow) / (2 * DRUM.bow), xi = x - side * DRUM.bow; return `<path d="M${f(xi)} ${f(y0)} A${f(r)} ${f(r)} 0 0 ${side < 0 ? 0 : 1} ${f(xi)} ${f(y1)}" fill="none" stroke="${col}" stroke-width="${w}" stroke-opacity="${op}" stroke-linecap="round"/>`; };
function drum(st) {
  const w = 150, x = CX - w / 2, y0 = Y(DRUM.y0), h = DRUM.y1 - DRUM.y0, mid = y0 + h / 2, lim = st.phase === 'limiter', sh = st.phase === 'shift';
  let s = `<defs><linearGradient id="drumG" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#000"/><stop offset="0.3" stop-color="#0D0F12"/><stop offset="0.5" stop-color="#14171B"/><stop offset="0.7" stop-color="#0D0F12"/><stop offset="1" stop-color="#000"/></linearGradient><linearGradient id="fadeG" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#000"/><stop offset="0.1" stop-color="#000" stop-opacity="0"/><stop offset="0.9" stop-color="#000" stop-opacity="0"/><stop offset="1" stop-color="#000"/></linearGradient><clipPath id="drumClip"><rect x="${x}" y="${y0}" width="${w}" height="${h}"/></clipPath></defs><rect x="${x}" y="${y0}" width="${w}" height="${h}" fill="url(#drumG)"/><g clip-path="url(#drumClip)">`;
  s += T(st.gPrev, CX, mid - 102 + 17, 48, { w: 600, c: C.inkDim, op: 0.6 }) + T(st.gear, CX, mid + 58, 168, { w: 700, c: '#FFFFFF' }) + T(st.gNext, CX, mid + 102 + 17, 48, { w: 600, c: C.inkDim, op: 0.6 }) + `<rect x="${x}" y="${y0}" width="${w}" height="${h}" fill="url(#fadeG)"/></g>`;
  const col = lim ? C.red : sh ? C.warm : C.line;
  for (const k of [-1, 1]) s += (lim || sh ? capsule(k, 18, col, 0.2) : '') + capsule(k, lim || sh ? 5 : 2.5, col, lim || sh ? 1 : 0.42);
  return s;
}
const curved = (cx, a0, a1, str, id) => { const [x0, y0] = P(cx, DY, 213, a0), [x1, y1] = P(cx, DY, 213, a1); return `<path id="${id}" d="M${f(x0)} ${f(y0)} A213 213 0 0 0 ${f(x1)} ${f(y1)}" fill="none"/>` + ['#000;0.9;0.8', '#B9BCC6;0.62;0'].map(v => { const [c, o, d] = v.split(';'); return `<text font-family="Titillium Web" font-weight="700" font-size="13.5" letter-spacing="2.2" fill="${c}" fill-opacity="${o}" text-anchor="middle" transform="translate(0 ${d})"><textPath href="#${id}" startOffset="50%">${str}</textPath></text>`; }).join(''); };
const labels = curved(LX, 250, 200, 'LIFTER', 'lab0') + curved(RX, 160, 110, 'SOFT', 'lab1');
const icon = { // drawn from the photo at 5x, as plain strokes
  boost: (x, y) => `<g transform="translate(${x} ${y})" fill="none" stroke="${C.ink}" stroke-width="2.4" stroke-opacity="0.8"><circle r="7"/><circle r="2.4"/><path d="M0 -7 H13 M5.5 -4.4 H13"/></g>`,
  fuel: (x, y, c) => `<g transform="translate(${x} ${y})" fill="none" stroke="${c}" stroke-width="2.2" stroke-opacity="0.85"><path d="M-7 8 V-8 H3 V8 M-9 8 H5 M-7 -1 H3 M3 -4 L7 -1 V5 Q7 7.5 9.5 7.5 Q11 7.5 11 5 V-3 L7.5 -7"/></g>`,
};
function strip(st) { // over the crossbar: boost bar, speed, fuel bar
  const x0 = SX0 + 26, w = 112, xr = SX1 - 26 - w, yb = Y(124), mph = st.unit === 'mph'; let s = '';
  const max = mph ? 30 : 2, bv = Math.max(0, Math.min(1, st.boost * (mph ? 14.504 : 1) / max));
  s += `<rect x="${x0}" y="${yb}" width="${w}" height="6" fill="#23262B"/><rect x="${x0}" y="${yb}" width="${f(w * bv)}" height="6" fill="${C.cyan}"/>`;
  for (const [i, t] of (mph ? ['0', '15', '30'] : ['0', '1', '2']).entries()) s += T(t, x0 + w * i / 2, yb - 8, 22, { a: ['start', 'middle', 'end'][i], w: 700 });
  s += icon.boost(x0 + 32, yb - 37) + T(mph ? 'psi' : 'bar', x0 + 52, yb - 31, 21, { a: 'start', w: 700, op: 0.9 });
  const v = String(Math.round(st.v)); s += T(v, CX - 14, Y(131), 62, { w: 700, c: '#FFFFFF' }) + T(st.unit, CX + 30, Y(131), 22, { a: 'start', w: 700 });
  if (st.fuel > 0 && st.fuel < 0.995) { const low = st.fuel < 0.12, c = low ? C.red : C.yel; s += `<rect x="${xr}" y="${yb}" width="${w}" height="6" fill="#23262B"/><rect x="${xr}" y="${yb}" width="${f(w * st.fuel)}" height="6" fill="${c}"/>` + T('E', xr, yb - 8, 22, { a: 'start', w: 700 }) + T('1/2', xr + w / 2, yb - 8, 22, { w: 700 }) + T('F', xr + w, yb - 8, 22, { a: 'end', w: 700 }) + icon.fuel(xr + w - 34, yb - 39, low ? C.red : C.ink); }
  return s;
}
function screen(st) {
  const lx = SX0 + 26, rx = SX1 - 26, mph = st.unit === 'mph', Wk = st.kw, nm = st.rpm > 300 ? st.kw * 9549 / st.rpm : 0;
  const val = (v, u) => `${v}<tspan font-size="${u.length > 3 ? 19 : 21}"> ${u}</tspan>`;
  const row = (x, y, k, v, c, a) => T(k, x, y, 22, { a, c: C.ink, font: 'Titillium Web', w: 700, ls: 2 }) + T(v, x, y + 39, 36, { a, c, w: 600 });
  let s = strip(st) + drum(st);
  s += row(lx, Y(216), 'TORQUE', mph ? val(Math.round(nm * 0.7376), 'lb-ft') : val(Math.round(nm), 'Nm'), C.cyan, 'start') + row(lx, Y(318), 'POWER', mph ? val(Math.round(Wk * 1.341), 'hp') : val(Wk, 'kW'), C.cyan, 'start');
  s += st.tyre ? row(rx, Y(216), 'TYRES', mph ? val(Math.round(st.tyre * 1.8 + 32), '°F') : val(st.tyre, '°C'), C.yel, 'end') : row(rx, Y(216), 'LAT G', val(st.glat.toFixed(2), 'g'), C.yel, 'end');
  s += st.trip ? row(rx, Y(318), 'TRIP', mph ? val((st.trip * 0.6214).toFixed(1), 'mi') : val(st.trip.toFixed(1), 'km'), C.yel, 'end') : row(rx, Y(318), 'LONG G', val(st.glon.toFixed(2), 'g'), C.yel, 'end');
  // the logo zone: 250 x 44 px, the driven car's logo (the Porsche by default)
  s += `<image x="${CX - 125 * 1024 / 966}" y="${Y(448) - 125 * 128 / 966}" width="${250 * 1024 / 966}" height="${250 * 128 / 966}" href="data:image/png;base64,${logo}" opacity="0.62"/>`;
  return s;
}
const base = { shift: 6200, key: 0, glat: 0, glon: 0, unit: 'km/h' };
const states = [
  { ...base, id: '01_idle', phase: 'idle', gear: 'N', gPrev: 'R', gNext: '1', v: 0, rpm: 850, fuel: 0.8, boost: 0, kw: 0, tyre: 34, trip: 12.4 },
  { ...base, id: '02_mid_cruise', phase: 'cruise', gear: '4', gPrev: '3', gNext: '5', v: 128, rpm: 3600, fuel: 0.62, boost: 0.8, kw: 214, tyre: 71, trip: 18.1 },
  { ...base, id: '02b_mid_cruise_mph', unit: 'mph', phase: 'cruise', gear: '4', gPrev: '3', gNext: '5', v: 80, rpm: 3600, fuel: 0.62, boost: 0.8, kw: 214, tyre: 71, trip: 18.1 },
  { ...base, id: '03_build_up', phase: 'build', gear: '4', gPrev: '3', gNext: '5', v: 176, rpm: 5700, fuel: 0.6, boost: 1.4, kw: 520, tyre: 78, trip: 18.6 },
  { ...base, id: '04_shift', phase: 'shift', gear: '4', gPrev: '3', gNext: '5', v: 192, rpm: 6250, fuel: 0.58, boost: 1.6, kw: 600, tyre: 80, trip: 18.7 },
  { ...base, id: '05_limiter', tip: 'on', phase: 'limiter', gear: '5', gPrev: '4', gNext: '6', v: 247, rpm: 6700, fuel: 0.55, boost: 1.6, kw: 631, tyre: 84, trip: 19.3, key: 1 },
  { ...base, id: '05b_limiter_off', tip: 'off', phase: 'limiter', gear: '5', gPrev: '4', gNext: '6', v: 247, rpm: 6700, fuel: 0.55, boost: 1.6, kw: 631, tyre: 84, trip: 19.3, key: 1 },
  { ...base, id: '06_drift_braking', phase: 'cruise', gear: '3', gPrev: '2', gNext: '4', v: 96, rpm: 4150, fuel: 0.5, boost: 0.3, kw: 88, tyre: 0, trip: 0, glat: 1.12, glon: -0.84, key: 2 },
  { ...base, id: '07_four_digit_torque', unit: 'mph', phase: 'shift', gear: '6', gPrev: '5', gNext: '7', v: 187, rpm: 6250, fuel: 0.09, boost: 2.1, kw: 1100, tyre: 0, trip: 0, glat: 0.08, glon: 0.62 },
];
fs.mkdirSync(OUT, { recursive: true });
const b64 = p => fs.readFileSync(p).toString('base64'), logo = b64(LOGO);
const face = (n, w, p) => `@font-face{font-family:'${n}';font-weight:${w};src:url(data:font/ttf;base64,${b64(`${FONTS}/${p}`)})}`;
const css = `<style>${face('Saira Condensed', 600, 'saira-condensed/SairaCondensed-SemiBold.ttf')}${face('Saira Condensed', 700, 'saira-condensed/SairaCondensed-Bold.ttf')}${face('Titillium Web', 700, 'titillium-web/TitilliumWeb-Bold.ttf')}${face('STIX Two Text', '400 700', 'stix-two-text/STIXTwoText[wght].ttf')}</style>`;
for (const st of states) {
  LAYERS = []; img(`hw_k${st.key}.png`, E[0], E[1], 1440, 560);
  const body = DEFS + labels + screen(st) + tach(st) + speedo(st), svg = x => `<svg xmlns="http://www.w3.org/2000/svg" width="3840" height="2160" viewBox="0 0 3840 2160">${css}${x}</svg>`;
  fs.writeFileSync(`${OUT}/${st.id}.svg`, svg(body)); fs.writeFileSync(`${OUT}/${st.id}.top.svg`, svg(lamp(st)));
  LAYERS.push({ file: `../top_${st.id}.png`, x: 0, y: 0, w: 3840, h: 2160, deg: 0, top: true });
  fs.writeFileSync(`${OUT}/${st.id}.layers.json`, JSON.stringify(LAYERS));
}
console.log('ok', states.length);
