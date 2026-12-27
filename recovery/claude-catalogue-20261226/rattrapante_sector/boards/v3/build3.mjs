// Builds board v3: writes each state's vector overlay (gen3.mjs), renders it with visual-review render-svg (repo OFL fonts,
// transparent background), then composites it over the Blender spun-titanium swatch of the pre-build kit (the arc rail and,
// in the cockpit, the split-seconds wheel face, both concentric with the hands' pivot). Highlights in the swatch are rolled
// off as asset-forge's img::cap_highlights(0.1, 0.195) does, so static parts stay at p95 <= 0.20 and peaks <= 0.35.
// Usage: node build3.mjs [--only cockpit|hood] [--states id,id] [--film]
import fs from 'node:fs'; import { execFileSync } from 'node:child_process';
import { readPNG, writePNG } from './png.mjs';
import { render, wrap, VIEWS, STATES, base } from './gen3.mjs';
const HERE = 'D:/FH6/dashes/rattrapante_sector/boards/v3';
const VR = `${process.env.USERPROFILE}/Documents/Dash_Tools/bin/visual-review.exe`;
const SWATCH = 'D:/FH6/dashes/rattrapante_sector/masters/google-drive/prebuild/swatches/spun_titanium_arc_rail.png';
const args = process.argv.slice(2), only = args.includes('--only') ? args[args.indexOf('--only') + 1] : null;
const pick = args.includes('--states') ? args[args.indexOf('--states') + 1].split(',') : null;
fs.mkdirSync(`${HERE}/svg`, { recursive: true }); fs.mkdirSync(`${HERE}/ov`, { recursive: true });

// ---- swatch mips (encoded sRGB floats, straight alpha), disc centre 2048, disc radius ~2006 px at 4096
const lin = v => v <= 0.04045 ? v / 12.92 : ((v + 0.055) / 1.055) ** 2.4, enc = v => v <= 0.0031308 ? v * 12.92 : 1.055 * v ** (1 / 2.4) - 0.055;
let mips = null;
function loadMips() {
  if (mips) return mips; const s = readPNG(SWATCH); const m = [s];
  for (let k = 0; k < 2; k++) { const a = m[m.length - 1], W = a.W >> 1, H = a.H >> 1, px = new Float32Array(W * H * 4);
    for (let y = 0; y < H; y++) for (let x = 0; x < W; x++) for (let c = 0; c < 4; c++) px[(y * W + x) * 4 + c] = (a.px[((2 * y) * a.W + 2 * x) * 4 + c] + a.px[((2 * y) * a.W + 2 * x + 1) * 4 + c] + a.px[((2 * y + 1) * a.W + 2 * x) * 4 + c] + a.px[((2 * y + 1) * a.W + 2 * x + 1) * 4 + c]) / 4;
    m.push({ W, H, px }); }
  return (mips = m);
}
function sample(img, x, y) {   // bilinear, returns linear RGB
  const x0 = Math.floor(x), y0 = Math.floor(y), fx = x - x0, fy = y - y0, o = [0, 0, 0];
  for (const [dx, dy, w] of [[0, 0, (1 - fx) * (1 - fy)], [1, 0, fx * (1 - fy)], [0, 1, (1 - fx) * fy], [1, 1, fx * fy]]) {
    const xx = Math.min(img.W - 1, Math.max(0, x0 + dx)), yy = Math.min(img.H - 1, Math.max(0, y0 + dy)), i = (yy * img.W + xx) * 4;
    for (let c = 0; c < 3; c++) o[c] += w * lin(img.px[i + c]); }
  return o;
}
const capHi = (Y, lo = 0.1, hi = 0.195) => Y <= lo ? Y : lo + (hi - lo) * (1 - Math.exp(-(Y - lo) / (hi - lo)));
const cl = x => Math.min(1, Math.max(0, x));

function composite(view, st, ovPath, outPath) {
  const v = VIEWS[view], ov = readPNG(ovPath), W = 3840, H = 2160, out = { W, H, px: new Float32Array(W * H * 4) };
  for (let i = 0; i < W * H; i++) out.px[i * 4 + 3] = 1;
  const m = loadMips(), px = v.ax, py = v.ay + v.piv, [ex, ey, ew, eh] = v.env, rot = 25 * (st.gl || 0);
  const fadeY0 = v.ay + v.fade[0], fadeY1 = v.ay + v.fade[1];
  const r0 = v.R - v.railW, r1 = v.R;
  for (let y = ey; y < ey + eh; y++) for (let x = ex; x < ex + ew; x++) {
    const dx = x + 0.5 - px, dy = py - (y + 0.5), r = Math.hypot(dx, dy), th = Math.atan2(dx, dy) * 180 / Math.PI;
    const fade = cl((fadeY1 - (y + 0.5)) / (fadeY1 - fadeY0));
    let col = null, cov = 0, railPx = false;
    // rail: annulus r0..r1, +-55 deg, radial end cuts
    if (r > r0 - 1 && r < r1 + 1 && Math.abs(th) < 56) {
      cov = cl(r - r0 + 0.5) * cl(r1 - r + 0.5) * cl((55 - Math.abs(th)) * Math.PI / 180 * r + 0.5);
      if (cov > 0) { const img = m[1], rs = r * (1800 / v.R) / 2, ts = (th - rot) * Math.PI / 180;
        const c = sample(img, img.W / 2 + rs * Math.sin(ts), img.H / 2 - rs * Math.cos(ts)); const azL = (-135 + 25 * (st.gl || 0)) * Math.PI / 180, fac = Math.sin(th * Math.PI / 180) * Math.cos(azL) - Math.cos(th * Math.PI / 180) * Math.sin(azL);
        const t = cl((r - r0) / (r1 - r0)), nr = (t - 0.5) * 1.6, nz = Math.sqrt(Math.max(0, 1 - nr * nr));      // rounded rail section
        const mul = 0.4 + 0.4 * nz + 0.35 * nr * fac + 1.5 * Math.max(0, fac) ** 3 * Math.exp(-(((t - 0.5 - 0.3 * fac) / 0.16) ** 2));
        col = c.map(q => q * 0.62 * Math.max(0.2, mul)); railPx = true; }
    }
    // split-seconds wheel face (cockpit), r <= teeth radius - 8, under the teeth drawn by the overlay
    if (!col && v.wheel && r < v.wheel.teeth - 7.5) {
      cov = cl(v.wheel.teeth - 8 - r + 0.5);
      const img = m[2], rs = r * (1900 / v.wheel.R) / 4, ts = (th - rot) * Math.PI / 180;
      const c = sample(img, img.W / 2 + rs * Math.sin(ts), img.H / 2 - rs * Math.cos(ts)); col = c.map(q => q * 0.42);
    }
    if (!col || cov <= 0) continue;
    const Yl = 0.2126 * col[0] + 0.7152 * col[1] + 0.0722 * col[2], Yc = railPx ? capHi(Yl, 0.09, 0.24) : capHi(Yl), k = Yl > 0 ? Yc / Yl : 1;
    const i = (y * W + x) * 4, a = cov * fade;
    for (let c = 0; c < 3; c++) out.px[i + c] = enc(col[c] * k) * a;
  }
  // overlay (straight alpha) over
  for (let i = 0; i < W * H; i++) { const a = ov.px[i * 4 + 3]; if (a <= 0) continue; for (let c = 0; c < 3; c++) out.px[i * 4 + c] = ov.px[i * 4 + c] * a + out.px[i * 4 + c] * (1 - a); }
  writePNG(outPath, out);
  return out;
}
export function cropTo(img, x0, y0, w, h, path) {
  const o = { W: w, H: h, px: new Float32Array(w * h * 4) };
  for (let y = 0; y < h; y++) o.px.set(img.px.subarray(((y0 + y) * img.W + x0) * 4, ((y0 + y) * img.W + x0 + w) * 4), y * w * 4);
  writePNG(path, o); return o;
}
export const CROP = { cockpit: [1170, 1490, 1500, 610], hood: [1010, 1500, 1820, 460] };

const jobs = [];
for (const view of ['cockpit', 'hood']) { if (only && only !== view) continue;
  for (const st of STATES) { if (pick && !pick.includes(st.id)) continue; jobs.push({ view, st, name: `${view}_${st.id}` }); } }
// filmstrip frames (cockpit): the catch-up on an upshift, as in v2 (which passed as the signature)
const fs0 = { ...base, kmh: 118, gear: '3', rpm: 7500 };
const after = [60, 230, -40, 20, -260];
export const FILM = [
  { st: { ...fs0, id: 'f0' }, cap: ['t = -0.05 s: hands superimposed at 7,500 rpm in 3rd', 'clamp open, column wheel at step 0, build-up fill lit, no coach band'] },
  { st: { ...fs0, id: 'f1', split: 7500, coach: true, colStep: 1, gear: '4' }, cap: ['t = 0: gear edge 3 to 4; the hairline freezes, the jaws bite', 'clamp closed, column step 1, coach band 260 rpm short (caution)'] },
  { st: { ...fs0, id: 'f2', rpm: 6400, split: 7500, coach: true, colStep: 1, gear: '4' }, cap: ['t = 0.3 s: the main hand falls with the revs, the split hand holds', 'clamp closed, the wheel and its ruby stand still'] },
  { st: { ...fs0, id: 'f3', rpm: 5580, split: 7500, coach: true, colStep: 1, gear: '4' }, cap: ['t = 1.2 s: the hold ends, 1,920 rpm between the hands', 'clamp closed, column step 1'] },
  { st: { ...fs0, id: 'f4', rpm: 5580, split: 5772, coach: false, jawGap: 5, colStep: 2, gear: '4' }, cap: ['t = 1.26 s: catch-up on the snap spring, 90% in 63 ms, no overshoot', 'clamp opening, column step 2, band gone'] },
  { st: { ...fs0, id: 'f5', rpm: 5580, split: null, colStep: 2, gear: '4', shots: after }, cap: ['t = 1.30 s: rejoined; the shot-group dot lands (-260 rpm, caution ring)', 'clamp open, column step 2'] },
];
if (args.includes('--film')) for (const fr of FILM) jobs.push({ view: 'cockpit', st: fr.st, name: `film_${fr.st.id}` });

for (const j of jobs) fs.writeFileSync(`${HERE}/svg/${j.name}.svg`, wrap(render(j.view, j.st, j.name.replace(/[^a-z0-9]/gi, ''))));
execFileSync(VR, ['render-svg', ...jobs.map(j => `${HERE}/svg/${j.name}.svg`), '--background', 'none', '--out', `${HERE}/ov`], { stdio: ['ignore', 'ignore', 'inherit'] });
for (const j of jobs) {
  const full = composite(j.view, j.st, `${HERE}/ov/${j.name}.png`, `${HERE}/full_${j.name}.png`);
  const [cx, cy, cw, ch] = CROP[j.view]; cropTo(full, cx, cy, cw, ch, `${HERE}/crop_${j.name}.png`);
  console.log('built', j.name);
}

// ---- measurement-only sweep (other gears and speeds) so shared digit strokes are not counted static; written to check/sweep
if (args.includes('--sweep')) {
  fs.mkdirSync(`${HERE}/check/sweep`, { recursive: true });
  const ex = [['x1', '6', 207, 6200], ['x2', '7', 254, 6900], ['x3', '2', 72, 3300], ['x4', '1', 35, 2100], ['x5', '5', 150, 5100], ['x6', 'R', 9, 1500]].map(([id, gear, kmh, rpm]) => ({ ...base, id, gear, kmh, rpm, wheelRot: 5 }));
  const sj = []; for (const view of ['cockpit', 'hood']) for (const st of ex) { const name = `${view}_${st.id}`; fs.writeFileSync(`${HERE}/svg/${name}.svg`, wrap(render(view, st, name))); sj.push({ view, st, name }); }
  execFileSync(VR, ['render-svg', ...sj.map(j => `${HERE}/svg/${j.name}.svg`), '--background', 'none', '--out', `${HERE}/ov`], { stdio: ['ignore', 'ignore', 'inherit'] });
  for (const j of sj) composite(j.view, j.st, `${HERE}/ov/${j.name}.png`, `${HERE}/check/sweep/full_${j.name}.png`);
  console.log('sweep ok');
}
// ---- filmstrip board (cockpit): six 1:1 frames of the catch-up (x 1575..2235, y 1535..2075 of each composite) plus the shot group inset
if (args.includes('--film')) {
  const W = 3840, H = 2160, out = { W, H, px: new Float32Array(W * H * 4) }; for (let i = 0; i < W * H; i++) out.px[i * 4 + 3] = 1;
  const paste = (img, sx, sy, w, h, dx, dy) => { for (let y = 0; y < h; y++) out.px.set(img.px.subarray(((sy + y) * 3840 + sx) * 4, ((sy + y) * 3840 + sx + w) * 4), ((dy + y) * W + dx) * 4); };
  let cap = `<text x="1920" y="120" font-family="Jost" font-weight="500" font-size="34" fill="#8C877E" text-anchor="middle">RattrapanteSector board v3 · split-seconds catch-up on an upshift · cockpit · 1:1 frames · shift point 7,760 rpm, shift made at 7,500 rpm</text>`;
  FILM.forEach((fr, k) => {
    const img = readPNG(`${HERE}/full_film_${fr.st.id}.png`), col = k % 3, row = Math.floor(k / 3), x0 = 375 + col * 1050, y0 = 250 + row * 760;
    paste(img, 1575, 1535, 660, 540, x0, y0); paste(img, 2285, 1975, 115, 95, x0 + 680, y0 + 445);
    cap += `<rect x="${x0 - 0.5}" y="${y0 - 0.5}" width="661" height="541" fill="none" stroke="#2E2B27"/><rect x="${x0 + 679.5}" y="${y0 + 444.5}" width="116" height="96" fill="none" stroke="#2E2B27"/>`;
    cap += `<text x="${x0}" y="${y0 - 52}" font-family="Jost" font-weight="500" font-size="22" fill="#B8B2A6">${fr.cap[0]}</text><text x="${x0}" y="${y0 - 22}" font-family="Jost" font-weight="500" font-size="20" fill="#7E776D">${fr.cap[1]}</text>`;
  });
  cap += `<text x="1920" y="1860" font-family="Jost" font-weight="500" font-size="22" fill="#8C877E" text-anchor="middle">hold 1.2 s, then the snap spring (90% in 63 ms, no overshoot) · the column wheel steps twice per shift · coach band on the chapter track: go within 100 rpm, caution within 300, warning beyond</text>`;
  cap += `<text x="1920" y="1900" font-family="Jost" font-weight="500" font-size="20" fill="#7E776D" text-anchor="middle">inset beside each frame: the shot-group target at 1:1 (inner ring 100 rpm, outer ring 300 rpm)</text>`;
  fs.writeFileSync(`${HERE}/svg/filmstrip_caps.svg`, wrap(cap));
  execFileSync(VR, ['render-svg', `${HERE}/svg/filmstrip_caps.svg`, '--background', 'none', '--out', `${HERE}/ov`], { stdio: ['ignore', 'ignore', 'inherit'] });
  const ov = readPNG(`${HERE}/ov/filmstrip_caps.png`);
  for (let i = 0; i < W * H; i++) { const a = ov.px[i * 4 + 3]; if (a > 0) for (let c = 0; c < 3; c++) out.px[i * 4 + c] = ov.px[i * 4 + c] * a + out.px[i * 4 + c] * (1 - a); }
  writePNG(`${HERE}/filmstrip_cockpit.png`, out); console.log('filmstrip ok');
}
