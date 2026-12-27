// BionicSpaceframe board generator: a Michell torque wheel of brushed struts carries every instrument in a node.
import fs from 'node:fs';
const OUT = process.argv[2], FONTS = process.argv[3];
const AX = 1920, AY = 1835, f = n => n.toFixed(1), rad = d => d * Math.PI / 180;
const X = x => AX + x, Y = y => AY + y;
const C = { strut: '#2A2E35', sheen: '#C9CED6', node: '#34383F', ink: '#F2F4F6', primary: '#D3AE7A', shift: '#B27CFF', warn: '#E0262B', dim: '#6E737A' };
const T = (str, x, y, size, o = {}) => `<text x="${f(x)}" y="${f(y)}" font-family="${o.font || 'Michroma'}" font-weight="${o.w || 400}" font-size="${f(size)}" fill="${o.c || C.ink}" fill-opacity="${o.op ?? 1}" text-anchor="${o.a || 'middle'}" letter-spacing="${o.ls || 0}">${str}</text>`;
const R0 = 150, R1 = 222, R2 = 329;
const pol = (r, th) => [r * Math.cos(th), -r * Math.sin(th)];   // math angle, y up
function strut(pts, light, w0 = 9) {
  // brushed strut: base stroke + a sheen whose strength depends on the segment's angle to the key light
  let s = '';
  for (let i = 0; i < pts.length - 1; i++) {
    const [x0, y0] = pts[i], [x1, y1] = pts[i + 1];
    const r = Math.hypot(x0, y0), w = Math.max(5, w0 * Math.sqrt(R0 / Math.max(R0, r)));
    const segA = Math.atan2(y1 - y0, x1 - x0), k = Math.max(0, Math.cos(2 * (segA - light)));
    s += `<line x1="${f(X(x0))}" y1="${f(Y(y0))}" x2="${f(X(x1))}" y2="${f(Y(y1))}" stroke="${C.strut}" stroke-width="${f(w)}" stroke-linecap="round"/>`;
    if (k > 0.05) s += `<line x1="${f(X(x0))}" y1="${f(Y(y0))}" x2="${f(X(x1))}" y2="${f(Y(y1))}" stroke="${C.sheen}" stroke-width="${f(w * 0.35)}" stroke-opacity="${f(0.55 * k * k)}" stroke-linecap="round"/>`;
  }
  return s;
}
function spiral(a, sgn, rEnd) { const pts = []; const tEnd = Math.log(rEnd / R0); for (let i = 0; i <= 14; i++) { const t = tEnd * i / 14; pts.push(pol(R0 * Math.exp(t), a + sgn * t)); } return pts; }
function boss(x, y, r, light) {
  const [hx, hy] = [Math.cos(light) * r * 0.35, Math.sin(light) * r * 0.35];
  return `<circle cx="${f(X(x))}" cy="${f(Y(y))}" r="${f(r)}" fill="${C.node}" stroke="#14161A" stroke-width="2"/><circle cx="${f(X(x))}" cy="${f(Y(y))}" r="${f(r * 0.62)}" fill="none" stroke="${C.sheen}" stroke-opacity="0.35" stroke-width="1.5"/><circle cx="${f(X(x + hx))}" cy="${f(Y(y + hy))}" r="${f(r * 0.18)}" fill="${C.sheen}" opacity="0.35"/>`;
}
function state(st) {
  const light = rad(-135 + 25 * Math.max(-1.5, Math.min(1.5, st.glat)));   // key light azimuth (screen)
  let s = `<defs><clipPath id="env"><rect x="1200" y="1515" width="1440" height="560"/></clipPath>
<linearGradient id="beam" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#4A4F57"/><stop offset="0.5" stop-color="${C.strut}"/><stop offset="1" stop-color="#15171B"/></linearGradient></defs>`;
  s += `<rect width="3840" height="2160" fill="#000"/><g clip-path="url(#env)">`;
  // spirals: two families x 8, from the hub to ring 2
  for (let m = 0; m < 8; m++) for (const sg of [1, -1]) s += strut(spiral(m * Math.PI / 4, sg, R2), light);
  // chords: ring-2 nodes at 45°/135° up to the beam; 0°/180° to the beam ends; 225°/315° and ring-1 rears to the mounts
  const n2 = m => pol(R2, m * Math.PI / 4);
  const chords = [[n2(1), [233, -272]], [n2(3), [-233, -272]], [n2(0), [520, -272]], [n2(4), [-520, -272]], [n2(1), [470, -272]], [n2(3), [-470, -272]],
    [n2(7), [420, 210]], [n2(5), [-420, 210]], [n2(0), [420, 210]], [n2(4), [-420, 210]], [[85, 205], [420, 210]], [[-85, 205], [-420, 210]]];
  for (const [a, b] of chords) s += strut([a, [(a[0] + b[0]) / 2, (a[1] + b[1]) / 2], b], light, 6);
  // upshift glint: a bright run outward along the + family
  if (st.glint) { const pts = spiral(st.glintA, 1, R2).slice(3, 14); s += `<polyline points="${pts.map(p => `${f(X(p[0]))},${f(Y(p[1]))}`).join(' ')}" stroke="#FFFFFF" stroke-opacity="0.6" stroke-width="6" fill="none" stroke-linecap="round"/>`; }
  // node bosses at every crossing (ring 1 at 22.5°+m·45°, ring 2 at m·45°)
  for (let m = 0; m < 8; m++) { const [x, y] = pol(R1, rad(22.5 + m * 45)); s += boss(x, y, 12, light); const [x2, y2] = pol(R2, m * Math.PI / 4); if (Math.abs(y2) < 300) s += boss(x2, y2, 15, light); }
  // beam with the pod strip and the milled LED channel
  s += `<rect x="${X(-575)}" y="${Y(-312)}" width="1150" height="66" rx="10" fill="url(#beam)" stroke="#0E0F12" stroke-width="2"/>`;
  const lit = Math.min(1, Math.max(0, (st.rpm - st.idle) / (st.shift - st.idle)));
  s += `<rect x="${X(-540)}" y="${Y(-262)}" width="1080" height="12" rx="3" fill="#0B0C0E"/><rect x="${X(-540)}" y="${Y(-262)}" width="${f(1080 * lit)}" height="12" rx="3" fill="${st.rpm >= st.shift ? C.shift : C.primary}" opacity="0.9"/>`;
  for (let i = 0; i < 10; i++) {
    const x = -486 + i * 108, on = st.limiter ? st.strobeOn : st.rpm >= st.shift * (0.82 + 0.018 * i);
    const col = st.limiter || st.rpm >= st.shift ? C.shift : C.primary;
    s += `<circle cx="${f(X(x))}" cy="${f(Y(-290))}" r="24" fill="#3A3F46" stroke="${C.sheen}" stroke-opacity="0.4" stroke-width="1.5"/><circle cx="${f(X(x))}" cy="${f(Y(-290))}" r="15" fill="${on ? col : '#121316'}"/>` + (on ? `<circle cx="${f(X(x))}" cy="${f(Y(-290))}" r="30" fill="${col}" opacity="0.22"/>` : '');
  }
  // hub ring with the hexagon gear window and 8 start bosses
  s += `<circle cx="${X(0)}" cy="${Y(0)}" r="${R0}" fill="#050506" stroke="${C.node}" stroke-width="18"/>`;
  for (let m = 0; m < 8; m++) { const [x, y] = pol(R0, m * Math.PI / 4); s += boss(x, y, 13, light); }
  const hex = Array.from({ length: 6 }, (_, k) => pol(118, rad(30 + k * 60)).map((v, j) => j ? Y(v) : X(v)).map(f).join(',')).join(' ');
  s += `<polygon points="${hex}" fill="none" stroke="${C.sheen}" stroke-opacity="0.5" stroke-width="1"/>`;
  s += T(st.gear, X(0), Y(98), 280, { font: 'Saira Condensed', w: 800 });
  // speed node (left) on ring 2 at 180°
  s += `<circle cx="${X(-R2)}" cy="${Y(0)}" r="112" fill="#08090B" stroke="${C.node}" stroke-width="10"/>` + T(String(Math.round(st.mph)), X(-R2), Y(36), 120, { font: 'Saira Condensed', w: 700 }) + T('MPH', X(-R2), Y(70), 15, { c: C.dim, ls: 2 });
  // lap / street tiles hanging from ring 2 at 0°, corner-ticked, no boxes
  const tiles = st.tiles; tiles.forEach(([k, v], i) => {
    const tx = 380, ty = -70 + i * 74;
    s += `<path d="M${X(tx)} ${Y(ty - 30)} l0 10 M${X(tx)} ${Y(ty - 30)} l10 0 M${X(tx + 210)} ${Y(ty + 30)} l0 -10 M${X(tx + 210)} ${Y(ty + 30)} l-10 0" stroke="${C.dim}" stroke-width="2" fill="none"/>`;
    s += T(k, X(tx + 14), Y(ty - 8), 13, { a: 'start', c: C.dim, ls: 1.5 }) + T(v, X(tx + 14), Y(ty + 22), 34, { a: 'start', font: 'Saira Condensed', w: 700 });
  });
  // tyre nodes on ring 1
  for (const [x, y, t] of [[-205, 85, st.t[0]], [205, 85, st.t[1]], [-85, 205, st.t[2]], [85, 205, st.t[3]]]) s += `<circle cx="${X(x)}" cy="${Y(y)}" r="26" fill="#08090B" stroke="${C.node}" stroke-width="6"/>` + T(String(t), X(x), Y(y + 8), 22, { font: 'Saira Condensed', w: 700, c: t > 100 ? C.primary : C.ink });
  // column mounts with two bolts, engraved plate on the left
  for (const sg of [-1, 1]) { s += `<rect x="${X(sg * 420 - 46)}" y="${Y(196)}" width="92" height="36" rx="8" fill="${C.node}" stroke="#14161A" stroke-width="2"/>`; for (const b of [-24, 24]) s += `<circle cx="${X(sg * 420 + b)}" cy="${Y(214)}" r="7" fill="#1A1C20" stroke="${C.sheen}" stroke-opacity="0.45" stroke-width="1.5"/>`; }
  s += T('NODE 01 · AWD', X(-420), Y(186), 11, { c: '#8A9098', ls: 1.5 });
  // lamps: FUEL + SPIN (MODEL) left, LIM + LOCK (MODEL) right
  const lamp = (x, y, k, on, col) => `<rect x="${X(x - 34)}" y="${Y(y - 13)}" width="68" height="26" rx="5" fill="${on ? col : '#0E0F12'}" fill-opacity="${on ? 0.9 : 1}" stroke="#2A2E35"/>` + T(k, X(x), Y(y + 5), 12, { c: on ? '#000' : '#4A4F57' });
  s += lamp(-370, 125, 'FUEL', st.fuelLow, C.warn) + lamp(-290, 125, 'SPIN', st.spin, C.primary) + lamp(420, 160, 'LIM', st.limiter, C.shift) + lamp(500, 160, 'LOCK', st.lock, C.primary);
  // logo zone on the beam's left cheek
  s += `<rect x="${X(-700)}" y="${Y(-312)}" width="110" height="66" rx="6" fill="none" stroke="#5A5F66" stroke-dasharray="4 3"/>` + T('LOGO', X(-645), Y(-274), 12, { c: '#5A5F66' });
  s += `</g><rect x="1200" y="1515" width="1440" height="560" fill="none" stroke="#2C6E8A" stroke-width="2" stroke-dasharray="12 8" opacity="0.8"/>`;
  return s;
}
const base = { idle: 900, shift: 10800, glat: 0, limiter: false, glint: false, fuelLow: false, spin: false, lock: false };
const street = (p, b, t) => [['POWER', p], ['BOOST', b], ['TRIP', t]];
const states = [
  { ...base, id: '01_idle', gear: 'N', rpm: 900, mph: 0, tiles: street('0 hp', '0.0 bar', '12.4 mi'), t: [24, 24, 25, 25] },
  { ...base, id: '02_mid_cruise', gear: '4', rpm: 5200, mph: 84, tiles: street('412 hp', '0.9 bar', '18.1 mi'), t: [74, 76, 80, 81], glat: 1.0 },
  { ...base, id: '03_redline_strobe', gear: '5', rpm: 10950, mph: 162, tiles: [['LAP', '1:42.318'], ['BEST', '1:41.907'], ['DELTA', '+0.41']], t: [88, 90, 96, 97], limiter: true, strobeOn: true, glat: 0.2 },
  { ...base, id: '04_drift_braking', gear: '3', rpm: 6400, mph: 61, tiles: street('96 hp', '0.2 bar', '18.9 mi'), t: [92, 88, 108, 112], glat: -1.4, spin: true, lock: true },
  { ...base, id: '05_upshift_glint', gear: '5', rpm: 8100, mph: 131, tiles: street('1018 hp', '1.6 bar', '19.3 mi'), t: [84, 85, 90, 91], glint: true, glintA: rad(-45), glat: 0.3 },
];
const b64 = p => fs.readFileSync(p).toString('base64');
const css = `<style>@font-face{font-family:'Michroma';src:url(data:font/ttf;base64,${b64(FONTS + '/michroma/Michroma-Regular.ttf')})}@font-face{font-family:'Saira Condensed';font-weight:700;src:url(data:font/ttf;base64,${b64(FONTS + '/saira-condensed/SairaCondensed-Bold.ttf')})}@font-face{font-family:'Saira Condensed';font-weight:800;src:url(data:font/ttf;base64,${b64(FONTS + '/saira-condensed/SairaCondensed-ExtraBold.ttf')})}</style>`;
fs.mkdirSync(OUT, { recursive: true });
for (const st of states) {
  fs.writeFileSync(`${OUT}/${st.id}.svg`, `<svg xmlns="http://www.w3.org/2000/svg" width="3840" height="2160" viewBox="0 0 3840 2160">${css}${state(st)}</svg>`);
  fs.writeFileSync(`${OUT}/crop_${st.id}.html`, `<html><body style='margin:0;background:#000;overflow:hidden'><img src='${st.id}.svg' style='position:absolute;left:-1170px;top:-1490px'></body></html>`);
}
console.log('ok');
