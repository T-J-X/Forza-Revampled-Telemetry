// RattrapanteSector board generator v2 (orch-hypercar, 2026-12-09): split-seconds chronograph opened into a 110° fan.
// Usage: node gen2.mjs OUTDIR   (vector only; fonts come from assets/fonts through visual-review render-svg)
// Nothing is clipped to fit: every part is built inside its envelope. Only the filmstrip board crops (it is a crop view).
import fs from 'node:fs';
const OUT = process.argv[2] || '.';
const rad = d => d * Math.PI / 180, f = n => n.toFixed(1);
const clamp = (x, a, b) => Math.min(b, Math.max(a, x));
const hx = h => [1, 3, 5].map(i => parseInt(h.slice(i, i + 2), 16));
const mix = (a, b, t) => { const pa = hx(a), pb = hx(b); return '#' + pa.map((v, i) => Math.round(v + (pb[i] - v) * t).toString(16).padStart(2, '0')).join(''); };
const C = {
  goldL: '#F0C2A0', goldM: '#C98E6E', goldD: '#5A3A2C', blue: '#4F7BE8', primary: '#E3EBC4' /* token lume.dayGreen, stands in for palette primary */,
  gs: '#2E2B27', dim: '#6C675F', num: '#6A665E', label: '#7B766D', go: '#3CC46A', caution: '#F2B33D', warning: '#E0262B', ink: '#E8E4DC', ti: '#57544F',
};
const VIEWS = {
  cockpit: { ax: 1920, ay: 1835, env: [1200, 1515, 1440, 560], piv: 640, R: 878, bat: { y0: -300, y1: -270, w: 760, sw: 12, dw: 24 }, win: { w: 320, h: 210, y: -10, cap: 210, rc: 22 }, speed: { x: 462, y: 49, cap: 100 }, shot: { x: 462, y: 125 },
    wheel: { R: 515, chord: 227 }, jaws: { a: 24 }, col: { x: -330, y: 155, r: 40 }, logo: { x: 590, y: 195 }, name: { x: 548, y: 204 } },
  hood: { ax: 1920, ay: 1760, env: [1040, 1540, 1760, 400], piv: 644, R: 844, bat: { y0: -219, y1: -201, w: 700, sw: 16, dw: 28 }, win: { w: 250, h: 150, y: -20, cap: 160, rc: 18 }, speed: { x: 500, y: 95, cap: 80 }, shot: { x: 720, y: 95 },
    wheel: { R: 520, chord: 168 }, jaws: { a: 20 }, col: { x: -300, y: 120, r: 30 }, logo: { x: -835, y: 135 }, name: null },
};
const T = (str, x, y, size, o = {}) => `<text x="${f(x)}" y="${f(y)}" font-family="${o.font || 'Jost'}" font-weight="${o.w || 500}" font-size="${f(size)}" fill="${o.c || C.ink}" fill-opacity="${o.op ?? 1}" text-anchor="${o.a || 'middle'}" letter-spacing="${o.ls || 0}">${str}</text>`;

function render(view, st, uid = 'a') {
  const v = VIEWS[view], X = x => v.ax + x, Y = y => v.ay + y, px = X(0), py = Y(v.piv);
  const gl = st.gl || 0, az = -135 + 25 * 0.67 * gl, L = [Math.cos(rad(az)), Math.sin(rad(az))];   // key light, screen angle; -135 = upper left
  const P = (r, deg) => [px + r * Math.sin(rad(deg)), py - r * Math.cos(rad(deg))];
  const RAIL = v.R - 5, TR = v.R - 12, END = 54.9;
  const ang = rpm => rpm <= st.shift ? -55 + 55 * (rpm - st.idle) / (st.shift - st.idle) : Math.min(55, 20 * (rpm - st.shift) / (st.max - st.shift));
  const [ex, ey, ew, eh] = v.env, yLim = ey + eh - 8;
  const arc = (r, a0, a1) => { const [x0, y0] = P(r, a0), [x1, y1] = P(r, a1); return `M${f(x0)} ${f(y0)} A${f(r)} ${f(r)} 0 0 1 ${f(x1)} ${f(y1)}`; };
  const line = (p0, p1, col, w, extra = '') => `<line x1="${f(p0[0])}" y1="${f(p0[1])}" x2="${f(p1[0])}" y2="${f(p1[1])}" stroke="${col}" stroke-width="${w}" ${extra}/>`;
  const wr = v.wheel.R, chordY = Y(v.wheel.chord);
  let s = '';
  // ---- defs: wheel face, window rim along the key light, rail highlight, hand fades
  const phi = Math.atan2(L[0], -L[1]) * 180 / Math.PI;           // rail azimuth whose outward normal faces the key light
  const [h0x, h0y] = P(RAIL, phi - 3.97), [h1x, h1y] = P(RAIL, phi + 3.97);
  const wcx = X(0), wcy = Y(v.win.y), hw = v.win.w / 2, hh = v.win.h / 2;
  s += `<defs>
<radialGradient id="tiG${uid}" gradientUnits="userSpaceOnUse" cx="${f(px)}" cy="${f(py)}" r="${wr}"><stop offset="0.78" stop-color="#1E1D1A"/><stop offset="0.94" stop-color="#34322E"/><stop offset="1" stop-color="#6E6960"/></radialGradient>
<linearGradient id="hl${uid}" gradientUnits="userSpaceOnUse" x1="${f(h0x)}" y1="${f(h0y)}" x2="${f(h1x)}" y2="${f(h1y)}"><stop offset="0" stop-color="#B4AEA2" stop-opacity="0"/><stop offset="0.5" stop-color="#B4AEA2" stop-opacity="1"/><stop offset="1" stop-color="#B4AEA2" stop-opacity="0"/></linearGradient>
<linearGradient id="rim${uid}" gradientUnits="userSpaceOnUse" x1="${f(wcx + L[0] * hw)}" y1="${f(wcy + L[1] * hh)}" x2="${f(wcx - L[0] * hw)}" y2="${f(wcy - L[1] * hh)}"><stop offset="0" stop-color="#C8D4E0" stop-opacity="0.35"/><stop offset="0.55" stop-color="#C8D4E0" stop-opacity="0"/></linearGradient>`;
  const hands = [];  // {a, s0}
  const handS0 = a => (py - yLim) / Math.cos(rad(a));
  const addFade = (id, a) => { const s0 = handS0(a), p0 = P(s0, a), p1 = P(s0 + 90, a); s += `<linearGradient id="${id}" gradientUnits="userSpaceOnUse" x1="${f(p0[0])}" y1="${f(p0[1])}" x2="${f(p1[0])}" y2="${f(p1[1])}"><stop offset="0" stop-color="#fff" stop-opacity="0"/><stop offset="1" stop-color="#fff" stop-opacity="1"/></linearGradient><mask id="m${id}" maskUnits="userSpaceOnUse" x="${ex}" y="${ey}" width="${ew}" height="${eh}"><rect x="${ex}" y="${ey}" width="${ew}" height="${eh}" fill="url(#${id})"/></mask>`; };
  const am = ang(st.rpm), as = st.split != null ? ang(st.split) : am;
  addFade(`fm${uid}`, am); addFade(`fs${uid}`, as);
  s += `</defs>`;

  // ---- chapter rail (titanium), track band, ticks, red zone, coach ticks and ruler
  s += `<path d="${arc(RAIL, -END, END)}" stroke="${C.ti}" stroke-width="8" fill="none"/>`;
  s += `<path d="${arc(RAIL + 3, -END, END)}" stroke="#8C877E" stroke-width="1.5" fill="none" opacity="0.7"/>`;
  s += `<path d="${arc(RAIL, phi - 3.97, phi + 3.97)}" stroke="url(#hl${uid})" stroke-width="8" fill="none"/>`;
  s += `<path d="${arc(TR - 26, -55, 55)}" stroke="#4A4640" stroke-width="1.5" fill="none"/><path d="${arc(TR, -55, 55)}" stroke="#4A4640" stroke-width="1.5" fill="none"/>`;
  s += `<path d="${arc(TR, 0, 20)}" stroke="${C.warning}" stroke-width="4" fill="none"/>`;     // the red zone: shift to the limiter
  for (let r = Math.ceil(st.idle / 100) * 100; r <= st.max + 1; r += 100) {
    const a = ang(r); if (a < -54.9 || a > 54.9) continue; const major = r % 1000 === 0;
    s += line(P(TR - 26, a), P(TR, a), major ? '#8C877E' : C.dim, major ? 2.5 : 1.2);
  }
  for (let k = Math.ceil(st.idle / 1000); k * 1000 <= st.max; k++) { const a = ang(k * 1000); if (a < -54 || a > 54) continue; const [x, y] = P(TR - 56, a); s += T(String(k), x, y + 10, view === 'hood' ? 26 : 30, { c: C.num }); }
  for (const [d, col, sg] of [[100, C.go, -1], [300, C.caution, -1], [100, C.go, 1]]) { const a = ang(st.shift + sg * d); s += line(P(TR - 28, a), P(TR + 2, a), col, 2.5, 'opacity="0.8"'); }
  s += line(P(TR - 30, 0), P(TR + 3, 0), C.dim, 5);                                            // 12 o'clock index = Signals.shift_rpm
  { const rs = [[-100, 50, '−100'], [-300, 76, '−300'], [100, 50, '+100']]; for (const [d, rr, txt] of rs) { const a = ang(st.shift + d), [x, y] = P(TR - rr, a); s += T(txt, x, y + 7, 20, { c: C.label }); } }
  if (st.split != null && st.arc) {                                                              // coach band across the full chapter track
    const d = Math.abs(st.split - st.shift), col = d <= 100 ? C.go : d <= 300 ? C.caution : C.warning, a = ang(st.split);
    s += `<path d="${arc(TR - 13, Math.min(0, a), Math.max(0, a))}" stroke="${col}" stroke-width="26" fill="none" opacity="0.9"/>`;
  }
  // ---- baton chord, 15 positions, three facets each, centre one a double baton
  const n = 15, bw = v.bat.w, bh = v.bat.y1 - v.bat.y0, topK = 0.35 + 0.65 * clamp(-L[1], 0, 1);
  for (let i = 0; i < n; i++) {
    const cx = X(-bw / 2 + (i + 0.5) * bw / n), dist = Math.abs(i - 7), thr = st.shift * (0.86 + 0.14 * (1 - dist / 7));
    const lit = st.limiter ? st.strobeOn : st.rpm >= thr, w = i === 7 ? v.bat.dw : v.bat.sw, y0 = Y(v.bat.y0);
    const col = lit ? (st.limiter ? C.warning : dist <= 1 ? C.warning : dist <= 4 ? C.caution : C.go) : null;
    const cT = col ? mix(col, '#FFFFFF', 0.3 * topK) : mix(C.goldM, C.goldL, topK), cM = col || mix(C.goldD, C.goldM, 0.6), cB = col ? mix(col, '#000000', 0.45) : C.goldD;
    const h1 = bh * 0.3, h2 = bh * 0.45;
    s += `<g opacity="${lit ? 1 : 0.35}"><rect x="${f(cx - w / 2)}" y="${f(y0)}" width="${w}" height="${f(h1)}" rx="2" fill="${cT}"/><rect x="${f(cx - w / 2)}" y="${f(y0 + h1)}" width="${w}" height="${f(h2)}" fill="${cM}"/><rect x="${f(cx - w / 2)}" y="${f(y0 + h1 + h2)}" width="${w}" height="${f(bh - h1 - h2)}" rx="2" fill="${cB}"/></g>`;
    if (lit) s += `<rect x="${f(cx - w)}" y="${f(y0)}" width="${w * 2}" height="${bh}" rx="6" fill="${col}" opacity="0.2"/>`;
  }
  // ---- mechanism band: split-seconds wheel (a segment above its bridge), teeth, jewel, clamp jaws, column wheel
  const dx = Math.sqrt(wr * wr - (chordY - py) * (chordY - py));
  s += `<path d="M${f(px - dx)} ${f(chordY)} A${wr} ${wr} 0 0 1 ${f(px + dx)} ${f(chordY)} Z" fill="url(#tiG${uid})"/>`;
  s += `<line x1="${f(px - dx)}" y1="${f(chordY)}" x2="${f(px + dx)}" y2="${f(chordY)}" stroke="#2E2B27" stroke-width="6"/><line x1="${f(px - dx)}" y1="${f(chordY - 3)}" x2="${f(px + dx)}" y2="${f(chordY - 3)}" stroke="${C.dim}" stroke-width="1.5"/>`;
  let teeth = ''; for (let k = -40; k <= 40; k++) { const a = k * 0.9 + (st.split != null ? 0 : st.wheelRot), p0 = P(wr - 6, a), p1 = P(wr + 3, a); if (p0[1] > chordY - 8) continue; teeth += line(p0, p1, C.label, 1.6); }
  s += teeth;
  const rubyA = clamp(as * 0.45, -24, 24), [rx, ry] = P(wr - 34, rubyA);
  s += `<circle cx="${f(rx)}" cy="${f(ry)}" r="13" fill="#9B6E56"/><circle cx="${f(rx)}" cy="${f(ry)}" r="8" fill="#3A1E2A"/><circle cx="${f(rx - 2)}" cy="${f(ry - 2)}" r="2.5" fill="#7D5A68"/>`;
  for (const sg of [-1, 1]) {                                                                      // clamp jaws, shaped to the rim; closed on it when the split hand is held
    const a = sg * v.jaws.a, gap = st.jaw ?? (st.arc ? 0 : 12), base = P(wr + gap, a), u = [Math.sin(rad(a)), -Math.cos(rad(a))], t = [Math.cos(rad(a)), Math.sin(rad(a))];
    const pt = ([d, w]) => `${f(base[0] + u[0] * d + t[0] * w)} ${f(base[1] + u[1] * d + t[1] * w)}`;
    s += `<path d="M${[[0, -9], [0, 9], [28, 17], [78, 13], [78, -13], [28, -17]].map(pt).join(' L')} Z" fill="${C.gs}" stroke="${C.dim}" stroke-width="1.5" stroke-linejoin="round"/>`;
  }
  const cx0 = X(v.col.x), cy0 = Y(v.col.y), cr = v.col.r; let colw = '';                              // column wheel: seven pillars, steps twice per shift
  for (let k = 0; k < 7; k++) { const a = st.colStep * (360 / 14) + k * 360 / 7, [x, y] = [cx0 + cr * Math.sin(rad(a)), cy0 - cr * Math.cos(rad(a))]; colw += `<circle cx="${f(x)}" cy="${f(y)}" r="${f(cr * 0.28)}" fill="${C.gs}" stroke="${C.dim}" stroke-width="1.5"/>`; }
  s += `<circle cx="${f(cx0)}" cy="${f(cy0)}" r="${f(cr * 0.8)}" fill="#24221F" stroke="${C.dim}" stroke-width="1.5"/>${colw}<circle cx="${f(cx0)}" cy="${f(cy0)}" r="${f(cr * 0.22)}" fill="#2B4A9A"/>`;
  // ---- hands: faceted pink-gold lance (facets follow the key light), polished ridge, lume insert in the primary; blued hairline on top
  const handG = (a, id) => {
    const s0 = handS0(a), s1 = 0.62 * TR, tip = TR - 4, d = [Math.sin(rad(a)), -Math.cos(rad(a))], t = [Math.cos(rad(a)), Math.sin(rad(a))];
    const q = (ss, w) => `${f(px + d[0] * ss + t[0] * w)} ${f(py + d[1] * ss + t[1] * w)}`;
    const half = sg => { const w = 6.5 * sg, b = clamp(0.5 + 0.55 * (L[0] * t[0] * sg + L[1] * t[1] * sg), 0, 1); return `<path d="M${q(s0, 0)} L${q(s0, w)} L${q(s1, w)} L${q(tip, 0)} Z" fill="${mix(C.goldD, C.goldL, b)}"/>`; };
    const sh = 8 * 1, sd = [-L[0] * sh, -L[1] * sh];
    let g = `<g mask="url(#m${id})"><g transform="translate(${f(sd[0])} ${f(sd[1])})" opacity="0.5"><path d="M${q(s0, -6.5)} L${q(s1, -6.5)} L${q(tip, 0)} L${q(s1, 6.5)} L${q(s0, 6.5)} Z" fill="#000"/></g>`;
    g += half(-1) + half(1) + `<line x1="${q(s0, 0).split(' ')[0]}" y1="${q(s0, 0).split(' ')[1]}" x2="${q(tip - 10, 0).split(' ')[0]}" y2="${q(tip - 10, 0).split(' ')[1]}" stroke="#F8E4D2" stroke-width="1.4" opacity="0.8"/>`;
    const l0 = P(0.66 * TR, a), l1 = P(0.92 * TR, a);
    g += line(l0, l1, st.limiter ? C.warning : C.primary, 4, 'stroke-linecap="round"') + `</g>`; return g;
  };
  s += handG(am, `fm${uid}`);
  { const s0 = handS0(as), h0 = P(s0, as), h1 = P(TR - 2, as);                                   // the hairline sits over the main hand; a black halo keeps the two parts apart
    s += `<g mask="url(#mfs${uid})">` + line(h0, h1, '#000', 7, 'opacity="0.6"') + line(h0, h1, C.blue, 3) + `</g>`; }
  // ---- gear window: uncoated sapphire (no fill, no crescent), flat top that follows the chord of the fan; one 1 px rim on the key-light side
  { const Rt = py - (wcy - hh), rc = v.win.rc, xl = wcx - hw, xr = wcx + hw, yb = wcy + hh, top = x => py - Math.sqrt(Rt * Rt - (x - px) * (x - px));
    s += `<path d="M${f(xl)} ${f(yb - rc)} Q${f(xl)} ${f(yb)} ${f(xl + rc)} ${f(yb)} L${f(xr - rc)} ${f(yb)} Q${f(xr)} ${f(yb)} ${f(xr)} ${f(yb - rc)} L${f(xr)} ${f(top(xr) + rc)} Q${f(xr)} ${f(top(xr))} ${f(xr - rc)} ${f(top(xr - rc))} A${f(Rt)} ${f(Rt)} 0 0 0 ${f(xl + rc)} ${f(top(xl + rc))} Q${f(xl)} ${f(top(xl))} ${f(xl)} ${f(top(xl) + rc)} Z" fill="none" stroke="url(#rim${uid})" stroke-width="1"/>`;
  }
  s += T(st.gear, wcx, wcy + v.win.cap * 0.36, v.win.cap, { font: 'Saira Condensed', w: 800, c: '#F4F1EA' });
  // ---- speed in the right wing, shot group under it
  s += T(String(Math.round(st.kmh)), X(v.speed.x), Y(v.speed.y) + v.speed.cap * 0.36, v.speed.cap, { font: 'Saira Condensed', w: 600, c: '#F4F1EA' }) + T('km/h', X(v.speed.x) + v.speed.cap * 0.82, Y(v.speed.y) + v.speed.cap * 0.36, 20, { a: 'start', c: C.label });
  const sx = X(v.shot.x), sy = Y(v.shot.y);
  s += line([sx - 40, sy], [sx + 40, sy], '#4A4640', 1) + line([sx, sy - 24], [sx, sy + 24], C.dim, 1.5);
  st.shots.forEach((dl, i) => { const col = Math.abs(dl) <= 100 ? C.go : Math.abs(dl) <= 300 ? C.caution : C.warning; s += `<circle cx="${f(sx + clamp(dl / 10, -26, 26))}" cy="${f(sy + (i - 2) * 12)}" r="8" fill="${col}" opacity="${0.45 + i * 0.13}"/>`; });
  s += T('LAST 5 SHIFTS', sx, sy + 51, 20, { c: C.label, ls: 1 });
  // ---- logo zone 56x56 (brand emblem, here a generic square test mark at 48 px) and, in the cockpit, the name beside it in Michroma
  { const lx = X(v.logo.x), ly = Y(v.logo.y);
    s += `<rect x="${f(lx - 24)}" y="${f(ly - 24)}" width="48" height="48" rx="8" fill="none" stroke="${C.label}" stroke-width="2"/><circle cx="${f(lx)}" cy="${f(ly)}" r="11" fill="none" stroke="${C.label}" stroke-width="2"/><path d="M${f(lx - 24)} ${f(ly + 10)} L${f(lx + 24)} ${f(ly - 10)}" stroke="${C.label}" stroke-width="2"/>`;
    if (v.name) s += T('DRIVER', X(v.name.x), Y(v.name.y), 20, { font: 'Michroma', c: C.label, a: 'end', ls: 1 }); }
  return s;
}
const base = { idle: 900, shift: 7760, max: 8000, shots: [-140, 60, 230, -40, 20], colStep: 0, wheelRot: 0, split: null, arc: false, limiter: false, gl: 0 };
const states = [
  { ...base, id: '01_idle', rpm: 900, kmh: 0, gear: 'N' },
  { ...base, id: '02_mid_cruise', rpm: 4600, kmh: 128, gear: '4', wheelRot: 8 },
  { ...base, id: '03_redline_strobe', rpm: 7990, kmh: 236, gear: '5', limiter: true, strobeOn: true, wheelRot: 14 },
  { ...base, id: '04_drift_braking', rpm: 5600, kmh: 96, gear: '3', split: 7500, arc: true, colStep: 1, shots: [60, 230, -40, 20, -260] },
  { ...base, id: '05_drift_glat', rpm: 5200, kmh: 38, gear: '1', split: 7000, arc: true, colStep: 1, gl: 1.0, shots: [230, -40, 20, -260, -760] },
];
const wrap = (body) => `<svg xmlns="http://www.w3.org/2000/svg" width="3840" height="2160" viewBox="0 0 3840 2160"><rect width="3840" height="2160" fill="#000"/>${body}</svg>`;
fs.mkdirSync(OUT, { recursive: true });
if (process.argv[3] === 'extra') {   // measurement-only sweep states (different gears and speeds), so shared digit strokes are not counted static
  const ex = [['x1', 6, 187, 6200], ['x2', 7, 214, 6900], ['x3', 2, 72, 3300], ['x4', 8, 305, 7300], ['x5', 4, 150, 5100], ['x6', 9, 77, 2500]].map(([id, g, k, r]) => ({ ...base, id, gear: String(g), kmh: k, rpm: r, wheelRot: 5 }));
  for (const view of ['cockpit', 'hood']) for (const st of ex) fs.writeFileSync(`${OUT}/${view}_${st.id}.svg`, wrap(render(view, st)));
  console.log('extra ok'); process.exit(0);
}
for (const view of ['cockpit', 'hood']) for (const st of states) fs.writeFileSync(`${OUT}/${view}_${st.id}.svg`, wrap(render(view, st)));

// ---- filmstrip board: the live split-seconds moment, cockpit, six 1:1 frames (x 1560..2280, y 1535..2075) with the shot group beside each
const fs0 = { ...base, shift: 7760, max: 8000, shots: [-140, 60, 230, -40, 20], kmh: 118, gear: '3', rpm: 7500, wheelRot: 0 };
const after = [60, 230, -40, 20, -260];
const frames = [
  { st: { ...fs0, rpm: 7500 }, cap: ['t = −0.05 s: hands superimposed at 7500 rpm', 'clamp open · column step 0 · no arc'] },
  { st: { ...fs0, rpm: 7500, split: 7500, arc: true, colStep: 1, gear: '4' }, cap: ['t = 0 s: gear edge, hairline freezes, jaws close', 'clamp closed · column step 1 · arc 260 rpm amber'] },
  { st: { ...fs0, rpm: 6400, split: 7500, arc: true, colStep: 1, gear: '4' }, cap: ['t = 0.3 s: main hand falling, split held', 'clamp closed · column step 1 · arc held'] },
  { st: { ...fs0, rpm: 5580, split: 7500, arc: true, colStep: 1, gear: '4' }, cap: ['t = 1.2 s: hold ends, main hand 1920 rpm lower', 'clamp closed · column step 1 · arc held'] },
  { st: { ...fs0, rpm: 5580, split: 5772, arc: false, jaw: 6, colStep: 2, gear: '4' }, cap: ['t = 1.26 s: snap, 90% in 63 ms', 'clamp opening · column step 2 · arc gone'] },
  { st: { ...fs0, rpm: 5580, split: null, colStep: 2, gear: '4', shots: after }, cap: ['t = 1.30 s: rejoined, shot-group dot lands (−260, amber)', 'clamp open · column step 2 · dot at the group'] },
];
let fb = T('RattrapanteSector · split-seconds catch-up on an upshift · cockpit · 1:1 frames · shift point 7760 rpm, shift made at 7500 rpm', 1920, 120, 34, { c: '#8C877E' });
frames.forEach((fr, k) => {
  const col = k % 3, row = Math.floor(k / 3), x0 = 375 + col * 1050, y0 = 250 + row * 760;
  fb += `<defs><g id="fr${k}">${render("cockpit", fr.st, "f" + k)}</g></defs>`;
  fb += `<clipPath id="cm${k}"><rect x="1560" y="1535" width="720" height="540"/></clipPath><clipPath id="ci${k}"><rect x="2262" y="1925" width="218" height="93"/></clipPath>`;
  fb += `<g transform="translate(${x0 - 1560} ${y0 - 1535})"><g clip-path="url(#cm${k})"><use href="#fr${k}"/></g></g>`;
  fb += `<g transform="translate(${x0 + 740 - 2262} ${y0 + 440 - 1925})"><g clip-path="url(#ci${k})"><use href="#fr${k}"/></g></g>`;
  fb += `<rect x="${x0 - 0.5}" y="${y0 - 0.5}" width="721" height="541" fill="none" stroke="#2E2B27"/><rect x="${x0 + 740 - 0.5}" y="${y0 + 440 - 0.5}" width="219" height="94" fill="none" stroke="#2E2B27"/>`;
  fb += T(fr.cap[0], x0, y0 - 52, 22, { c: '#B8B2A6', a: 'start' }) + T(fr.cap[1], x0, y0 - 22, 20, { c: C.label, a: 'start' });
});
fb += T('hold 1.2 s · catch-up on the snap spring (90% in 63 ms, no overshoot) · column wheel steps twice per shift · coach band: go ≤ 100 rpm, caution ≤ 300, warning beyond', 1920, 1860, 22, { c: '#8C877E' });
fb += T('inset beside each frame: the shot group at 1:1 (x 2262..2480, y 1925..2018)', 1920, 1900, 20, { c: C.label });
fs.writeFileSync(`${OUT}/filmstrip_cockpit.svg`, wrap(fb));
console.log('ok');
