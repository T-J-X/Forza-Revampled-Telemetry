// RattrapanteSector board generator: split-seconds chronograph opened into a 110° fan (cockpit + hood).
import fs from 'node:fs';
const OUT = process.argv[2], FONTS = process.argv[3];
const rad = d => d * Math.PI / 180, f = n => n.toFixed(1);
const C = { goldL: '#F0C2A0', goldM: '#C98E6E', goldD: '#5A3A2C', blue: '#2A56C6', blueG: '#A9C4FF', lume: '#FF7A1A', gs: '#3A3732', gsL: '#CFC6B0', ruby: '#9E0F3A', rubyG: '#FF5C8A', ti: '#57544F', go: '#3CC46A', caution: '#F2B33D', warning: '#E0262B', ink: '#E8E4DC' };
const VIEWS = {
  cockpit: { ax: 1920, ay: 1835, env: [1200, 1515, 1440, 560], piv: 640, R: 878, bat: { y0: -300, y1: -270, w: 760 }, lens: { r: 130, y: -10, cap: 210 }, speed: { x: 462, y: 49, cap: 100 }, shot: { x: 462, y: 140 }, wheel: { R: 480 }, jaws: { x: 164, y: 189 }, col: { x: -330, y: 200, r: 40 }, name: { x: 590, y: 222 } },
  hood: { ax: 1920, ay: 1760, env: [1040, 1540, 1760, 400], piv: 644, R: 820, bat: { y0: -218, y1: -194, w: 700 }, lens: { r: 100, y: -20, cap: 160 }, speed: { x: 500, y: 95, cap: 80 }, shot: { x: 720, y: 95 }, wheel: { R: 500 }, jaws: { x: 104, y: 155 }, col: { x: -300, y: 150, r: 30 }, name: { x: -780, y: 160 } },
};
const T = (str, x, y, size, o = {}) => `<text x="${f(x)}" y="${f(y)}" font-family="${o.font || 'Jost'}" font-weight="${o.w || 500}" font-size="${f(size)}" fill="${o.c || C.ink}" fill-opacity="${o.op ?? 1}" text-anchor="${o.a || 'middle'}" letter-spacing="${o.ls || 0}">${str}</text>`;
function render(view, st) {
  const v = VIEWS[view], X = x => v.ax + x, Y = y => v.ay + y, px = X(0), py = Y(v.piv);
  const P = (r, deg) => [px + r * Math.sin(rad(deg)), py - r * Math.cos(rad(deg))];
  const ang = rpm => rpm <= st.shift ? -55 + 55 * (rpm - st.idle) / (st.shift - st.idle) : Math.min(55, 20 * (rpm - st.shift) / (st.max - st.shift));
  const rpmAt = a => a <= 0 ? st.idle + (a + 55) / 55 * (st.shift - st.idle) : st.shift + a / 20 * (st.max - st.shift);
  const [ex, ey, ew, eh] = v.env;
  let s = `<defs><clipPath id="env"><rect x="${ex}" y="${ey}" width="${ew}" height="${eh}"/></clipPath>
<linearGradient id="gold" x1="0" y1="0" x2="1" y2="0"><stop offset="0" stop-color="${C.goldD}"/><stop offset="0.5" stop-color="${C.goldL}"/><stop offset="1" stop-color="${C.goldM}"/></linearGradient>
<radialGradient id="tiG" cx="0.5" cy="1" r="1"><stop offset="0.85" stop-color="#2A2826"/><stop offset="1" stop-color="${C.ti}"/></radialGradient></defs>`;
  s += `<rect width="3840" height="2160" fill="#000"/><g clip-path="url(#env)">`;
  // titanium rail (chapter arc) and railway track
  const arc = (r, a0, a1) => { const [x0, y0] = P(r, a0), [x1, y1] = P(r, a1); return `M${f(x0)} ${f(y0)} A${f(r)} ${f(r)} 0 0 1 ${f(x1)} ${f(y1)}`; };
  s += `<path d="${arc(v.R + 8, -56, 56)}" stroke="${C.ti}" stroke-width="10" fill="none"/>`;
  s += `<path d="${arc(v.R + 2, -56, 56)}" stroke="#8C877E" stroke-width="1.5" fill="none" opacity="0.7"/>`;
  s += `<path d="${arc(v.R - 28, -55, 55)}" stroke="#4A4640" stroke-width="1.5" fill="none"/><path d="${arc(v.R - 2, -55, 55)}" stroke="#4A4640" stroke-width="1.5" fill="none"/>`;
  for (let r = st.idle; r <= st.max + 1; r += 100) { const a = ang(r); if (a < -55.01 || a > 55.01) continue; const [x0, y0] = P(v.R - 28, a), [x1, y1] = P(v.R - 2, a); const major = r % 1000 === 0; s += `<line x1="${f(x0)}" y1="${f(y0)}" x2="${f(x1)}" y2="${f(y1)}" stroke="${major ? C.ink : '#6C675F'}" stroke-width="${major ? 3 : 1.2}"/>`; }
  for (let k = Math.ceil(st.idle / 1000); k * 1000 <= st.max; k++) { const a = ang(k * 1000); if (a < -54 || a > 54) continue; const [x, y] = P(v.R - 58, a); s += T(String(k), x, y + 10, view === 'hood' ? 26 : 30, { c: '#B8B2A6' }); }
  // coach ticks at 12 (shift rpm ±100 / ±300), and the coach arc when the split hand is parted
  for (const [d, col] of [[100, C.go], [300, C.caution]]) for (const sg of [-1, 1]) { const a = ang(st.shift + sg * d); const [x0, y0] = P(v.R - 34, a), [x1, y1] = P(v.R + 2, a); s += `<line x1="${f(x0)}" y1="${f(y0)}" x2="${f(x1)}" y2="${f(y1)}" stroke="${col}" stroke-width="3"/>`; }
  const [zx0, zy0] = P(v.R - 34, 0), [zx1, zy1] = P(v.R + 6, 0); s += `<line x1="${f(zx0)}" y1="${f(zy0)}" x2="${f(zx1)}" y2="${f(zy1)}" stroke="${C.ink}" stroke-width="5"/>`;
  if (st.split != null) { const d = Math.abs(st.split - st.shift), col = d <= 100 ? C.go : d <= 300 ? C.caution : C.warning; s += `<path d="${arc(v.R - 15, Math.min(0, ang(st.split)), Math.max(0, ang(st.split)))}" stroke="${col}" stroke-width="22" fill="none" opacity="0.9"/>`; }
  // baton chord: 15 positions, the centre one a double baton (shift lights)
  const n = 15, bw = v.bat.w;
  for (let i = 0; i < n; i++) {
    const cx = X(-bw / 2 + (i + 0.5) * bw / n), dist = Math.abs(i - 7);
    const thr = st.shift * (0.86 + 0.14 * (1 - dist / 7));
    const lit = st.limiter ? st.strobeOn : st.rpm >= thr;
    const col = lit ? (st.limiter ? C.warning : dist <= 1 ? C.warning : dist <= 4 ? C.caution : C.go) : '#141312';
    const w = i === 7 ? 18 : 9;
    s += `<rect x="${f(cx - w / 2)}" y="${f(Y(v.bat.y0))}" width="${w}" height="${v.bat.y1 - v.bat.y0}" rx="2" fill="${lit ? col : 'url(#gold)'}" opacity="${lit ? 1 : 0.35}"/>` + (lit ? `<rect x="${f(cx - w)}" y="${f(Y(v.bat.y0) - 6)}" width="${w * 2}" height="${v.bat.y1 - v.bat.y0 + 12}" rx="6" fill="${col}" opacity="0.2"/>` : '');
  }
  // mechanism band: split-seconds wheel rim, clamp jaws, column wheel
  const wr = v.wheel.R, wcx = px, wcy = py;
  s += `<circle cx="${f(wcx)}" cy="${f(wcy)}" r="${f(wr)}" fill="url(#tiG)"/>`;
  let teeth = ''; for (let k = -40; k <= 40; k++) { const a = k * 0.9 + (st.split != null ? 0 : st.wheelRot); const [x0, y0] = [wcx + (wr - 6) * Math.sin(rad(a)), wcy - (wr - 6) * Math.cos(rad(a))], [x1, y1] = [wcx + (wr + 3) * Math.sin(rad(a)), wcy - (wr + 3) * Math.cos(rad(a))]; teeth += `<line x1="${f(x0)}" y1="${f(y0)}" x2="${f(x1)}" y2="${f(y1)}" stroke="#9A948A" stroke-width="1.6"/>`; }
  s += teeth;
  const rubyA = (st.split != null ? ang(st.split) : ang(st.rpm)) * 0.6; const [rx, ry] = [wcx + (wr - 34) * Math.sin(rad(rubyA)), wcy - (wr - 34) * Math.cos(rad(rubyA))];
  s += `<circle cx="${f(rx)}" cy="${f(ry)}" r="13" fill="${C.goldM}"/><circle cx="${f(rx)}" cy="${f(ry)}" r="8" fill="${C.ruby}"/><circle cx="${f(rx - 2)}" cy="${f(ry - 2)}" r="2.5" fill="${C.rubyG}"/>`;
  for (const sg of [-1, 1]) {   // clamp jaws: closed on the rim when the split hand is held
    const jx = X(sg * v.jaws.x), jy = Y(v.jaws.y), gap = st.split != null ? 0 : 14;
    s += `<path d="M${f(jx + sg * 70)} ${f(jy - 30 - gap)} L${f(jx + sg * 8)} ${f(jy - 14 - gap)} L${f(jx)} ${f(jy - 2 - gap)} L${f(jx + sg * 70)} ${f(jy + 8 - gap)} Z" fill="${C.gs}" stroke="${C.gsL}" stroke-width="2"/>`;
  }
  // column wheel: castellated, steps on a shift
  const cx0 = X(v.col.x), cy0 = Y(v.col.y), cr = v.col.r; let col = '';
  for (let k = 0; k < 7; k++) { const a = st.colStep * (360 / 14) + k * 360 / 7; const [x, y] = [cx0 + cr * Math.sin(rad(a)), cy0 - cr * Math.cos(rad(a))]; col += `<circle cx="${f(x)}" cy="${f(y)}" r="${f(cr * 0.28)}" fill="${C.gs}" stroke="${C.gsL}" stroke-width="1.5"/>`; }
  s += `<circle cx="${f(cx0)}" cy="${f(cy0)}" r="${f(cr * 0.8)}" fill="#2A2824" stroke="${C.gsL}" stroke-width="1.5"/>${col}<circle cx="${f(cx0)}" cy="${f(cy0)}" r="${f(cr * 0.22)}" fill="${C.blue}"/>`;
  // hands: main lance (pink gold, lume insert, ridge), split hairline (blued steel) on top
  const handPath = (a, w) => { const tip = P(v.R - 6, a), l = P(v.R * 0.45, a - w), r = P(v.R * 0.45, a + w), b1 = P(v.R * 0.2, a - w * 0.5), b2 = P(v.R * 0.2, a + w * 0.5); return `M${f(b1[0])} ${f(b1[1])} L${f(l[0])} ${f(l[1])} L${f(tip[0])} ${f(tip[1])} L${f(r[0])} ${f(r[1])} L${f(b2[0])} ${f(b2[1])} Z`; };
  const am = ang(st.rpm);
  s += `<path d="${handPath(am, 0.9)}" fill="#000" opacity="0.5" transform="translate(4 7)"/>`;
  s += `<path d="${handPath(am, 0.9)}" fill="url(#gold)"/>`;
  const l0 = P(v.R * 0.55, am), l1 = P(v.R * 0.9, am); s += `<line x1="${f(l0[0])}" y1="${f(l0[1])}" x2="${f(l1[0])}" y2="${f(l1[1])}" stroke="${st.limiter ? C.warning : C.lume}" stroke-width="4" stroke-linecap="round"/>`;
  const as = st.split != null ? ang(st.split) : am; const s0 = P(v.R * 0.2, as), s1 = P(v.R - 2, as);
  s += `<line x1="${f(s0[0])}" y1="${f(s0[1])}" x2="${f(s1[0])}" y2="${f(s1[1])}" stroke="${C.blue}" stroke-width="2.5"/>`;
  // gear lens (flat sapphire; the hands pass behind it)
  const gx = X(0), gy = Y(v.lens.y);
  s += `<circle cx="${f(gx)}" cy="${f(gy)}" r="${v.lens.r}" fill="#000" fill-opacity="0.72" stroke="#C8D4E0" stroke-opacity="0.7" stroke-width="1.5"/>`;
  s += `<path d="M${f(gx - v.lens.r * 0.75)} ${f(gy - v.lens.r * 0.55)} A${v.lens.r} ${v.lens.r} 0 0 1 ${f(gx + v.lens.r * 0.55)} ${f(gy - v.lens.r * 0.8)}" stroke="#FFFFFF" stroke-opacity="0.18" stroke-width="5" fill="none"/>`;
  s += T(st.gear, gx, gy + v.lens.cap * 0.36, v.lens.cap, { font: 'Saira Condensed', w: 800, c: '#F4F1EA' });
  // speed in the right wing, shot group under it
  s += T(String(Math.round(st.kmh)), X(v.speed.x), Y(v.speed.y) + v.speed.cap * 0.36, v.speed.cap, { font: 'Saira Condensed', w: 600, c: '#F4F1EA' }) + T('km/h', X(v.speed.x) + v.speed.cap * 1.05, Y(v.speed.y) + v.speed.cap * 0.36, v.speed.cap * 0.22, { a: 'start', c: '#9A948A' });
  const sx = X(v.shot.x), sy = Y(v.shot.y);
  s += `<line x1="${f(sx - 40)}" y1="${f(sy)}" x2="${f(sx + 40)}" y2="${f(sy)}" stroke="#4A4640" stroke-width="1"/><line x1="${f(sx)}" y1="${f(sy - 10)}" x2="${f(sx)}" y2="${f(sy + 10)}" stroke="#6C675F" stroke-width="1.5"/>`;
  st.shots.forEach((d, i) => { const col = Math.abs(d) <= 100 ? C.go : Math.abs(d) <= 300 ? C.caution : C.warning; s += `<circle cx="${f(sx + d / 10)}" cy="${f(sy + (i - 2) * 3)}" r="${i === 4 ? 6 : 4.5}" fill="${col}" opacity="${0.45 + i * 0.13}"/>`; });
  s += T(view === 'hood' ? '' : 'LAST 5 SHIFTS', sx, sy + 26, 13, { c: '#6C675F', ls: 1 });
  // name / logo zone
  s += `<rect x="${f(X(v.name.x) - 90)}" y="${f(Y(v.name.y) - 16)}" width="180" height="30" rx="3" fill="none" stroke="#6C675F" stroke-dasharray="4 3"/>` + T('NAME / LOGO', X(v.name.x), Y(v.name.y) + 5, 13, { font: 'Michroma', c: '#8A847A' });
  s += `</g><rect x="${ex}" y="${ey}" width="${ew}" height="${eh}" fill="none" stroke="#2C6E8A" stroke-width="2" stroke-dasharray="12 8" opacity="0.8"/>`;
  return s;
}
const base = { idle: 900, shift: 7760, max: 8000, shots: [-140, 60, 230, -40, 20], colStep: 0, wheelRot: 0, split: null, limiter: false };
const states = [
  { ...base, id: '01_idle', rpm: 900, kmh: 0, gear: 'N' },
  { ...base, id: '02_mid_cruise', rpm: 4600, kmh: 128, gear: '4', wheelRot: 8 },
  { ...base, id: '03_redline_strobe', rpm: 7990, kmh: 236, gear: '5', limiter: true, strobeOn: true, wheelRot: 14 },
  { ...base, id: '04_drift_braking', rpm: 5600, kmh: 96, gear: '3', split: 7520, colStep: 1, shots: [60, 230, -40, 20, -240] },
];
const b64 = p => fs.readFileSync(p).toString('base64');
const css = `<style>@font-face{font-family:'Jost';src:url(data:font/ttf;base64,${b64(FONTS + '/jost/Jost[wght].ttf')})}@font-face{font-family:'Saira Condensed';font-weight:600;src:url(data:font/ttf;base64,${b64(FONTS + '/saira-condensed/SairaCondensed-SemiBold.ttf')})}@font-face{font-family:'Saira Condensed';font-weight:800;src:url(data:font/ttf;base64,${b64(FONTS + '/saira-condensed/SairaCondensed-ExtraBold.ttf')})}@font-face{font-family:'Michroma';src:url(data:font/ttf;base64,${b64(FONTS + '/michroma/Michroma-Regular.ttf')})}</style>`;
fs.mkdirSync(OUT, { recursive: true });
for (const view of ['cockpit', 'hood']) for (const st of states) {
  const id = `${view}_${st.id}`;
  fs.writeFileSync(`${OUT}/${id}.svg`, `<svg xmlns="http://www.w3.org/2000/svg" width="3840" height="2160" viewBox="0 0 3840 2160">${css}${render(view, st)}</svg>`);
  const [l, t] = view === 'hood' ? [1010, 1500] : [1170, 1490];
  fs.writeFileSync(`${OUT}/crop_${id}.html`, `<html><body style='margin:0;background:#000;overflow:hidden'><img src='${id}.svg' style='position:absolute;left:-${l}px;top:-${t}px'></body></html>`);
}
console.log('ok');
