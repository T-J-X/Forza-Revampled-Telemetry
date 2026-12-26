// KoenigseggGyro board generator (Jesko SmartCluster recreation). Frame turns with the wheel; the round core stays level.
import fs from 'node:fs';
const OUT = process.argv[2], FONTS = process.argv[3];
const rad = d => d * Math.PI / 180, f = n => n.toFixed(1);
const P = (cx, cy, r, deg) => [cx + r * Math.sin(rad(deg)), cy - r * Math.cos(rad(deg))];
const C = { ground: '#0B0A1E', cell: '#5B45B8', band: '#7A68D0', lime: '#B8E840', ink: '#F2EEF8', chromeHi: '#F4F6F8', chromeLo: '#3A3E44' };
const T = (str, x, y, size, o = {}) => `<text x="${f(x)}" y="${f(y)}" font-family="${o.font || 'Russo One'}" font-size="${f(size)}" fill="${o.c || C.ink}" fill-opacity="${o.op ?? 1}" text-anchor="${o.a || 'middle'}" letter-spacing="${o.ls || 0}"${o.rot ? ` transform="rotate(${f(o.rot)} ${f(x)} ${f(y)})"` : ''}>${str}</text>`;
function cellArc(cx, cy, r0, r1, a0, a1, n, litN, colOn, colOff, gapDeg = 1.6, whiteIdx = -1) {
  let s = ''; const step = (a1 - a0) / n;
  for (let i = 0; i < n; i++) {
    const b0 = a0 + i * step + gapDeg / 2, b1 = a0 + (i + 1) * step - gapDeg / 2;
    const p = [P(cx, cy, r1, b0), P(cx, cy, r1, b1), P(cx, cy, r0, b1), P(cx, cy, r0, b0)];
    const col = i === whiteIdx ? C.ink : (i < litN ? colOn : colOff);
    s += `<path d="M${f(p[0][0])} ${f(p[0][1])} A${f(r1)} ${f(r1)} 0 0 1 ${f(p[1][0])} ${f(p[1][1])} L${f(p[2][0])} ${f(p[2][1])} A${f(r0)} ${f(r0)} 0 0 0 ${f(p[3][0])} ${f(p[3][1])} Z" fill="${col}"/>`;
  }
  return s;
}
function cluster(cx, cy, W, frameDeg, steerDeg, st, uid) {
  const H = 0.6 * W, cr = 0.52 * H;               // screen and lime circle radius
  let s = `<defs><clipPath id="scr${uid}"><rect x="${f(cx - W / 2)}" y="${f(cy - H / 2)}" width="${f(W)}" height="${f(H)}" rx="${f(0.03 * W)}"/></clipPath>
<linearGradient id="chr${uid}" x1="0" y1="0" x2="1" y2="1"><stop offset="0" stop-color="${C.chromeHi}"/><stop offset="0.35" stop-color="#9AA0A8"/><stop offset="0.6" stop-color="${C.chromeLo}"/><stop offset="1" stop-color="#C9CED4"/></linearGradient></defs>`;
  // ---- frame group (turns with the wheel)
  let fr = '';
  const bx = cx - W / 2 - 0.06 * W, by = cy - H / 2 - 0.09 * W, bw = W * 1.12, bh = H + 0.13 * W;
  fr += `<rect x="${f(cx - 0.125 * W)}" y="${f(by + bh - 8)}" width="${f(0.25 * W)}" height="${f(0.03 * W)}" rx="6" fill="url(#chr${uid})"/>`;   // post
  fr += `<rect x="${f(bx)}" y="${f(by)}" width="${f(bw)}" height="${f(bh)}" rx="${f(0.05 * W)}" fill="url(#chr${uid})"/>`;
  fr += T('Jesko', cx + 0.28 * W, by + 0.065 * W, 0.045 * W, { font: 'Michroma', c: '#2E3238', op: 0.8 });
  fr += `<rect x="${f(cx - W / 2)}" y="${f(cy - H / 2)}" width="${f(W)}" height="${f(H)}" rx="${f(0.03 * W)}" fill="${C.ground}"/>`;
  // corner gauges (outside the circle): arcs of 8 cells, icon circle, end numerals; one white cell = value
  const corners = [
    { a0: -78, a1: -50, ix: -0.42, iy: -0.36, lo: '40', hi: '120', v: st.cool, icon: 'T' },
    { a0: 50, a1: 78, ix: 0.42, iy: -0.36, lo: 'E', hi: 'F', v: st.fuel, icon: 'F', flip: true },
    { a0: -130, a1: -102, ix: -0.42, iy: 0.36, lo: '0', hi: '6', v: st.oil, icon: 'O', flip: true },
    { a0: 102, a1: 130, ix: 0.42, iy: 0.36, lo: '0', hi: '6', v: st.fp, icon: 'P' },
  ];
  for (const c of corners) {
    const idx = Math.round(c.v * 7);
    fr += `<g clip-path="url(#scr${uid})">` + cellArc(cx, cy, cr * 1.12, cr * 1.30, c.a0, c.a1, 8, 0, C.cell, C.cell, 1.8, c.flip ? 7 - idx : idx) + `</g>`;
    const [ix, iy] = [cx + c.ix * W, cy + c.iy * H * 1.15];
    fr += `<circle cx="${f(ix)}" cy="${f(iy)}" r="${f(0.045 * W)}" fill="none" stroke="${C.lime}" stroke-width="${f(0.004 * W)}"/>` + T(c.icon, ix, iy + 0.015 * W, 0.04 * W, { c: C.lime, font: 'Michroma' });
    const [lx, ly] = P(cx, cy, cr * 1.21, c.flip ? c.a1 + 6 : c.a0 - 6), [hx, hy] = P(cx, cy, cr * 1.21, c.flip ? c.a0 - 6 : c.a1 + 6);
    fr += T(c.lo, lx, ly + 0.012 * W, 0.03 * W, { c: C.ink }) + T(c.hi, hx, hy + 0.012 * W, 0.03 * W, { c: C.lime });
  }
  // lime circle with gaps at 12 and 6 (in the level core, drawn later) and lozenge pointers on the frame's axis
  for (const side of [-1, 1]) {
    const [px, py] = P(cx, cy, cr, side * 90);
    fr += `<path d="M${f(px - side * 0.03 * W)} ${f(py)} L${f(px)} ${f(py - 0.016 * W)} L${f(px + side * 0.03 * W)} ${f(py)} L${f(px)} ${f(py + 0.016 * W)} Z" fill="${C.lime}"/>`;
    fr += `<line x1="${f(px + side * 0.03 * W)}" y1="${f(py - 4)}" x2="${f(cx + side * W / 2)}" y2="${f(py - 4)}" stroke="${C.lime}" stroke-width="2"/><line x1="${f(px + side * 0.03 * W)}" y1="${f(py + 4)}" x2="${f(cx + side * W / 2)}" y2="${f(py + 4)}" stroke="${C.lime}" stroke-width="2"/>`;
  }
  // glass reflection
  fr += `<path d="M${f(cx - W / 2)} ${f(cy - H / 2)} L${f(cx - W * 0.05)} ${f(cy - H / 2)} L${f(cx - W * 0.35)} ${f(cy + H / 2)} L${f(cx - W / 2)} ${f(cy + H / 2)} Z" fill="#FFFFFF" opacity="0.035" clip-path="url(#scr${uid})"/>`;
  s += `<g transform="rotate(${f(frameDeg)} ${f(cx)} ${f(cy)})">${fr}</g>`;
  // ---- level core (does not turn), clipped by the turned screen
  let core = '';
  const rpmFrac = Math.min(1, st.rpm / st.max);
  core += `<path d="${['M', ...P(cx, cy, cr, 8), 'A', cr, cr, 0, 0, 1, ...P(cx, cy, cr, 172)].map(v => typeof v === 'number' ? f(v) : v).join(' ')}" stroke="${C.lime}" stroke-width="${f(0.005 * W)}" fill="none"/>`;
  core += `<path d="${['M', ...P(cx, cy, cr, 188), 'A', cr, cr, 0, 0, 1, ...P(cx, cy, cr, 352)].map(v => typeof v === 'number' ? f(v) : v).join(' ')}" stroke="${C.lime}" stroke-width="${f(0.005 * W)}" fill="none"/>`;
  // rev ring over the top, broken at 12 by the gear notch
  const nRev = 20, lit = Math.round(rpmFrac * nRev);
  core += cellArc(cx, cy, cr * 0.80, cr * 0.95, -90, -12, nRev / 2, Math.min(lit, nRev / 2), C.ink, C.cell, 1.6);
  core += cellArc(cx, cy, cr * 0.80, cr * 0.95, 12, 90, nRev / 2, Math.max(0, lit - nRev / 2), C.ink, C.cell, 1.6);
  // POWER fan lower left, BOOST fan lower right (two rows)
  for (const [a0, a1, v, lab, rot] of [[-160, -100, st.power, 'POWER kW', -58], [100, 160, st.boost, 'BOOST bar', 58]]) {
    const n = 9, l = Math.round(v * n);
    core += cellArc(cx, cy, cr * 0.82, cr * 0.95, a0, a1, n, a0 < 0 ? n - l : l, a0 < 0 ? C.cell : C.ink, a0 < 0 ? C.ink : C.cell, 1.6);
    const [tx, ty] = P(cx, cy, cr * 0.70, (a0 + a1) / 2);
    core += T(lab, tx, ty, 0.022 * W, { font: 'Michroma', c: C.ink, rot });
  }
  // gear notch at 12 and tell-tales
  const gs = 0.13 * H * 1.25;
  core += `<rect x="${f(cx - gs * 0.62)}" y="${f(cy - cr * 1.0)}" width="${f(gs * 1.24)}" height="${f(gs * 1.25)}" rx="4" fill="#06051A"/>`;
  core += `<text x="${f(cx)}" y="${f(cy - cr + gs * 1.08)}" font-family="Russo One" font-size="${f(gs * 1.2)}" fill="#FFFFFF" text-anchor="middle" style="filter:drop-shadow(0 0 6px rgba(255,255,255,0.5))">${st.gear}</text>`;
  for (const dx of [-0.07, 0.07]) core += `<rect x="${f(cx + dx * W - 0.018 * W)}" y="${f(cy - 0.30 * H)}" width="${f(0.036 * W)}" height="${f(0.022 * W)}" rx="3" fill="none" stroke="${C.lime}" stroke-width="2.5"/>`;
  // band with rpm and lime arrows (shift cue: dark until the band, strobe at the limiter)
  const bw2 = 0.55 * W, bh2 = 0.14 * H, byy = cy - 0.10 * H;
  core += `<rect x="${f(cx - bw2 / 2)}" y="${f(byy - bh2 / 2)}" width="${f(bw2)}" height="${f(bh2)}" rx="${f(bh2 / 2)}" fill="${C.band}"/>`;
  core += T(String(Math.round(st.rpm)).padStart(4, '0'), cx - 0.02 * W, byy + 0.045 * H, 0.12 * H, {}) + T('rpm', cx + 0.17 * W, byy + 0.04 * H, 0.025 * W, { font: 'Michroma' });
  for (const side of [-1, 1]) {
    const on = st.limiter ? st.strobeOn : st.rpm >= st.shift * (side < 0 ? 0.96 : 0.98);
    const ax = cx + side * (bw2 / 2 + 0.005 * W);
    core += `<path d="M${f(ax)} ${f(byy - 0.04 * H)} L${f(ax + side * 0.07 * W)} ${f(byy - 0.04 * H)} L${f(ax + side * 0.07 * W)} ${f(byy - 0.08 * H)} L${f(ax + side * 0.12 * W)} ${f(byy)} L${f(ax + side * 0.07 * W)} ${f(byy + 0.08 * H)} L${f(ax + side * 0.07 * W)} ${f(byy + 0.04 * H)} L${f(ax)} ${f(byy + 0.04 * H)} Z" fill="${on ? C.lime : '#2A2F14'}"/>` + (on ? `<circle cx="${f(ax + side * 0.07 * W)}" cy="${f(byy)}" r="${f(0.04 * W)}" fill="${C.lime}" opacity="0.16"/>` : '');
  }
  // logo zone, figure pair, speed
  core += `<rect x="${f(cx - 0.13 * W)}" y="${f(cy + 0.005 * H)}" width="${f(0.26 * W)}" height="${f(0.075 * H)}" rx="3" fill="none" stroke="#9A8FD8" stroke-dasharray="4 3"/>` + T('LOGO / NAME', cx, cy + 0.06 * H, 0.022 * W, { font: 'Michroma', c: '#9A8FD8' });
  core += T(String(Math.round(st.pw)).padStart(3, '0'), cx - 0.08 * W, cy + 0.19 * H, 0.07 * H, {}) + T(String(Math.round(st.tq)).padStart(3, '0'), cx + 0.08 * W, cy + 0.19 * H, 0.07 * H, {});
  core += T(String(Math.round(st.kmh)).padStart(3, '0'), cx, cy + 0.36 * H, 0.13 * H, {}) + T('km/h', cx, cy + 0.42 * H, 0.022 * W, { font: 'Michroma' });
  // steering read: the level band's end marks vs the frame's pointers
  s += `<g clip-path="url(#scrR${uid})">${core}</g>`;
  s = s.replace('</defs>', `<clipPath id="scrR${uid}"><rect x="${f(cx - W / 2)}" y="${f(cy - H / 2)}" width="${f(W)}" height="${f(H)}" rx="${f(0.03 * W)}" transform="rotate(${f(frameDeg)} ${f(cx)} ${f(cy)})"/></clipPath></defs>`);
  return s;
}
const base = { max: 8500, shift: 8200, cool: 0.4, fuel: 0.7, oil: 0.55, fp: 0.6, limiter: false };
const states = [
  { ...base, id: '01_idle', gear: 'N', rpm: 900, kmh: 0, pw: 0, tq: 0, power: 0, boost: 0, steer: 0 },
  { ...base, id: '02_mid_cruise', gear: '4', rpm: 4300, kmh: 128, pw: 212, tq: 498, power: 0.3, boost: 0.35, steer: -6, cool: 0.55 },
  { ...base, id: '03_redline_strobe', gear: '5', rpm: 8350, kmh: 251, pw: 931, tq: 1015, power: 0.95, boost: 0.9, steer: 2, limiter: true, strobeOn: true, cool: 0.7 },
  { ...base, id: '04_drift_braking', gear: '3', rpm: 5800, kmh: 94, pw: 140, tq: 410, power: 0.2, boost: 0.25, steer: 55, cool: 0.75, fuel: 0.5 },
];
const b64 = p => fs.readFileSync(p).toString('base64');
const css = `<style>@font-face{font-family:'Russo One';src:url(data:font/ttf;base64,${b64(FONTS + '/russo-one/RussoOne-Regular.ttf')})}@font-face{font-family:'Michroma';src:url(data:font/ttf;base64,${b64(FONTS + '/michroma/Michroma-Regular.ttf')})}</style>`;
fs.mkdirSync(OUT, { recursive: true });
const env = `<rect x="1200" y="1515" width="1440" height="560" fill="none" stroke="#2C6E8A" stroke-width="2" stroke-dasharray="12 8" opacity="0.8"/>`;
for (const st of states) {
  // recommended: large frame (W 760), frame tilt clamped to ±4°, pointers split by the full steer angle
  const frame = Math.max(-4, Math.min(4, st.steer * 0.1));
  const big = cluster(1920, 1515 + 0.09 * 730 + 0.3 * 730 + 6, 730, frame, st.steer, st, 'A');
  fs.writeFileSync(`${OUT}/${st.id}.svg`, `<svg xmlns="http://www.w3.org/2000/svg" width="3840" height="2160" viewBox="0 0 3840 2160">${css}<rect width="3840" height="2160" fill="#000"/>${big}${env}</svg>`);
  // variant: life-size free-turning frame (W 464), frame turns with the full steer angle clamped to ±25°
  const small = cluster(1920, 1795, 464, Math.max(-25, Math.min(25, st.steer)), st.steer, st, 'B');
  fs.writeFileSync(`${OUT}/${st.id}_lifesize.svg`, `<svg xmlns="http://www.w3.org/2000/svg" width="3840" height="2160" viewBox="0 0 3840 2160">${css}<rect width="3840" height="2160" fill="#000"/>${small}${env}</svg>`);
  for (const v of ['', '_lifesize']) fs.writeFileSync(`${OUT}/crop_${st.id}${v}.html`, `<html><body style='margin:0;background:#000;overflow:hidden'><img src='${st.id}${v}.svg' style='position:absolute;left:-1170px;top:-1490px'></body></html>`);
}
console.log('ok');
