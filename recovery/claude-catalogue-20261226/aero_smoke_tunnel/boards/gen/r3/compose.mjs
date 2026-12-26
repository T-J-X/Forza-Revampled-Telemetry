// Board r3 composer: plate (Blender) + lit tube (Blender, by revs) + smoke (exact flow) in linear light, then the print and
// the live figures in HTML. GEO=compact draws orch-scrim's 1200 x 540 box instead of the 3840 x 2160 cockpit frame.
// usage: node compose.mjs <plate.png|none> <lit.png|none> <smokeDir> <outDir> [state ...]
import { writeFileSync, mkdirSync, existsSync } from 'node:fs';
import { readPng, half, lum, knee } from './pngin.mjs';
import { savePng } from './png.mjs';
const g = await import(process.env.GEO ? `./geo_${process.env.GEO}.mjs` : './geo.mjs'), KOMP = g.NAME === 'compact';
const [plateP, litP, SM, OUT, ...only] = process.argv.slice(2); mkdirSync(OUT, { recursive: true });
const { ss, clamp, TUBE: T, TLEN } = g, [EX, EY, EW, EH] = g.ENV, N = EW * EH, SMK = g.SMOKE ?? { x0: -440, y0: -201 };
const load = (p) => { if (p === 'none' || !existsSync(p)) return null; const im = readPng(p); return half(im, Math.round(im.w / EW)); };
const plate = load(plateP), lit = load(litP);
const GAIN = +(process.env.GAIN || 3.0), CAPK = +(process.env.KNEE || 0.17), CAP = 0.35;   // plate at -3 stops; static metal rolls off to 0.35
const car = { limiter: 9000, shift: 8700 };                                                 // illustrative; Signals gives them in the build
export const STATES = {
  s01_idle: { smoke: 'idle', gear: 'N', speed: 0, rpm: 900, yaw: null },
  s02_cruise: { smoke: 'cruise', gear: 4, speed: 118, rpm: 6200, yaw: 0 },
  s03a_buildup: { smoke: 'cruise', gear: 3, speed: 90, rpm: 7900, yaw: 0 },
  s03b_shift: { smoke: 'cruise', gear: 3, speed: 96, rpm: 8750, yaw: 0 },
  s03c_limiter_on: { smoke: 'cruise', gear: 3, speed: 97, rpm: 9000, yaw: 0, strobe: 1 },
  s03d_limiter_off: { smoke: 'cruise', gear: 3, speed: 97, rpm: 9000, yaw: 0, strobe: 0.2 }, // the dark half keeps a fifth of the light
  s04_slide: { smoke: 'slide', gear: 3, speed: 64, rpm: 5200, yaw: 25 },
};
// nearest centre-line position and distance for every pixel near the tube
const sOf = new Float32Array(N), dOf = new Float32Array(N).fill(999);
{ const xe = T.lx - T.r, ye = T.y + T.r;
  for (let y = 0; y < EH; y++) for (let x = 0; x < EW; x++) { const X = EX + x + 0.5, Y = EY + y + 0.5; if (Y > T.y1 + 66 || (Y > ye + 80 && X < T.lx - 94)) continue; let s, d;
    if (X <= xe) { s = Math.max(0, X - T.x0); d = Math.hypot(X - Math.max(X, T.x0), Y - T.y); if (X > xe - 60 && Y > ye) { const d2 = Math.abs(X - T.lx); if (d2 < d) { d = d2; s = TLEN - (T.y1 - Math.min(Y, T.y1)); } } }
    else if (Y >= ye) { d = Math.hypot(X - T.lx, Y - Math.min(Y, T.y1)); s = TLEN - (T.y1 - Math.min(Y, T.y1)); }
    else { const a = Math.atan2(X - xe, ye - Y); s = xe - T.x0 + a * T.r; d = Math.abs(Math.hypot(X - xe, Y - ye) - T.r); }
    sOf[y * EW + x] = s; dOf[y * EW + x] = d; } }
const SHIFT_SMOKE = +(process.env.SHIFT_SMOKE || 1.3), AMBER = [1.0, 0.651, 0.144], aL = lum(...AMBER), PALE = [0.94, 1.0, 1.09], pL = lum(...PALE);
let coreRef = 1; if (lit) { const v = []; for (let x = 60; x < T.lx - T.r - T.x0 - 60; x += 5) { const q = (Math.round(T.y - EY) * EW + Math.round(T.x0 - EX) + x) * 3; v.push(lum(lit.lin[q], lit.lin[q + 1], lit.lin[q + 2])); } v.sort((a, b) => a - b); coreRef = v[v.length >> 1]; console.log('lit core reference', coreRef.toFixed(3)); }
const smokes = {}, cache = (k) => smokes[k] ??= readPng(`${SM}/smoke_${k}.png`);
const PC = [g.PLUG.x, (g.PLUG.y0 + g.PLUG.y1) / 2 - 0.5], PR = KOMP ? 13 : 10.6, PG = KOMP ? 21.5 : 19.5;     // strobe: lens radius, glow radius (43 of 46 local, 39 of 42 px)
const PRINT = '#7B7B7B', F = 'file:///C:/Users/Terry/Documents/FOV%20and%20Dash%20digtal%20clusters/assets/', AX = g.AX, AY = g.AY, PW = KOMP ? 1200 : 3840, PH = KOMP ? 540 : 2160;
const css = `@font-face{font-family:SC8;src:url(${F}fonts/saira-condensed/SairaCondensed-ExtraBold.ttf)}@font-face{font-family:SC6;src:url(${F}fonts/saira-condensed/SairaCondensed-SemiBold.ttf)}@font-face{font-family:SC7;src:url(${F}fonts/saira-condensed/SairaCondensed-Bold.ttf)}@font-face{font-family:SS8;src:url(${F}fonts/saira-semi-condensed/SairaSemiCondensed-ExtraBold.ttf)}@font-face{font-family:TW7;src:url(${F}fonts/titillium-web/TitilliumWeb-Bold.ttf)}
html,body{margin:0;background:#000;overflow:hidden}img,svg{position:absolute;left:0;top:0}.gear{font-family:SC8;fill:#F3F6F9;text-anchor:middle}.speed{font-family:${KOMP ? 'SC7' : 'SC6'};fill:#E6EBEF;text-anchor:middle}.yaw{font-family:SC6;fill:#B4BCC3;text-anchor:middle}.lab{font-family:TW7;letter-spacing:3px;fill:${PRINT};text-anchor:middle}.num{font-family:SS8;fill:${PRINT};text-anchor:middle}`;
const capF = { SC8: 0.70, SC6: 0.70, SC7: 0.70, SS8: 0.70, TW7: 0.692 };
for (const [name, s] of Object.entries(STATES)) {
  if (only.length && !only.some((o) => name.includes(o))) continue;
  const u = clamp(s.rpm / car.limiter), fill = u * TLEN, shift = s.rpm >= car.shift, b = clamp((s.rpm - 0.75 * car.shift) / (0.25 * car.shift));
  const L = shift ? aL : 0.46 + 0.18 * b, tint = shift ? AMBER.map((c) => c / aL) : PALE.map((c) => c / pL), out = new Float32Array(N * 3), sm = cache(s.smoke), ox = SMK.x0 - EX, oy = SMK.y0 - EY;
  for (let y = 0; y < EH; y++) for (let x = 0; x < EW; x++) {
    const k = y * EW + x, i = k * 3; let r = 0, gg = 0, bb = 0;
    if (plate) { const Y = lum(plate.lin[i], plate.lin[i + 1], plate.lin[i + 2]) * GAIN, m = Y > 1e-6 ? knee(Y, CAPK, CAP) / Y * GAIN : 0; r = plate.lin[i] * m; gg = plate.lin[i + 1] * m; bb = plate.lin[i + 2] * m; }
    if (dOf[k] < 900) { const q = Math.min(1, dOf[k] / T.bore), m = ss(1.6, -1.6, sOf[k] - fill + 4.5 * q * q); // the light ends in a round front, like smoke pushed down a pipe
      if (m > 0) { const v = (lit ? lum(lit.lin[i], lit.lin[i + 1], lit.lin[i + 2]) / coreRef : ss(T.bore, T.bore - 1.5, dOf[k])) * L * m; r += v * tint[0]; gg += v * tint[1]; bb += v * tint[2]; } }
    const sx = x - ox, sy = y - oy; if (sx >= 0 && sy >= 0 && sx < sm.w && sy < sm.h) { const q = (sy * sm.w + sx) * 3; // from the shift point the manifold's amber light also lights the smoke: a large, steady area (RL12, RL19)
      if (shift) { const v = lum(sm.lin[q], sm.lin[q + 1], sm.lin[q + 2]) * SHIFT_SMOKE; r += v * tint[0]; gg += v * tint[1]; bb += v * tint[2]; } else { r += sm.lin[q]; gg += sm.lin[q + 1]; bb += sm.lin[q + 2]; } }
    if (s.strobe) { const d = Math.hypot(EX + x + 0.5 - PC[0], EY + y + 0.5 - PC[1]), v = (ss(PR + 0.8, PR - 1.6, d) + 0.30 * ss(PG, PR, d) ** 1.6) * s.strobe; r += v; gg += v * 0.985; bb += v * 0.94; }
    out[i] = r; out[i + 1] = gg; out[i + 2] = bb;
  }
  savePng(`${OUT}/${name}_scene.png`, EW, EH, out, null, true);
  const X = (x) => AX + x, Y = (y) => AY + y, fs = (cap, f) => (cap / capF[f]).toFixed(1), t = (x, y, c, f, cap, v) => `<text x="${X(x)}" y="${Y(y)}" class="${c}" style="font-size:${fs(cap, f)}px">${v}</text>`;
  const R = T.R, ys = g.tubeAt(car.shift / car.limiter * TLEN)[1]; let v = '';
  if (KOMP) v += `<rect x="${X(T.lx) + R + 9}" y="${Y(ys)}" width="9" height="${(T.y1 - ys).toFixed(1)}" fill="#A3281A"/>`;
  else {
    for (let k = 0; k * 1000 < car.shift; k++) { const [x, y, tx] = g.tubeAt(k * 1000 / car.limiter * TLEN); if (tx > 0.9) v += t(x, -258, 'num', 'SS8', 32, k) + `<rect x="${X(x) - 1.25}" y="${Y(-254)}" width="2.5" height="8" fill="${PRINT}"/>`; else v += `<rect x="${X(x) + 13}" y="${Y(y) - 1.25}" width="8" height="2.5" fill="${PRINT}"/>`; }
    v += `<rect x="${X(T.lx) + 14}" y="${Y(ys)}" width="6" height="${(T.y1 + 3 - ys).toFixed(1)}" fill="#A3281A"/>` + t(g.SPEED.x + 1.5, 207, 'lab', 'TW7', 25, 'MPH') + t(g.LEFT + 1.5, 207, 'lab', 'TW7', 25, 'YAW') + t(g.LEFT + (s.yaw === null ? 0 : 10), g.SPEED.base, 'yaw', 'SC6', g.SPEED.cap, s.yaw === null ? '–' : `${s.yaw}°`);
  }
  v += t(g.GEAR.x, g.GEAR.base, 'gear', 'SC8', g.GEAR.cap, s.gear) + t(g.SPEED.x, g.SPEED.base, 'speed', KOMP ? 'SC7' : 'SC6', g.SPEED.cap, s.speed);
  const lw = 240 * 1024 / 966, lh = lw / 8, // the file is 1024 x 128 with its margin; the lettering is 966 x 70
    logo = KOMP ? '' : `<img src="${F}logos/porsche_dial.png" style="left:${X(g.LEFT) - lw / 2}px;top:${Y(-96) - lh / 2}px;width:${lw}px;height:${lh.toFixed(2)}px;opacity:.4824">`;
  writeFileSync(`${OUT}/${KOMP ? 'compact' : 'cockpit'}_${name}.html`, `<!doctype html><meta charset="utf-8"><style>${css}</style><img src="${name}_scene.png" style="left:${AX + EX}px;top:${AY + EY}px">${logo}<svg width="${PW}" height="${PH}" viewBox="0 0 ${PW} ${PH}" xmlns="http://www.w3.org/2000/svg">${v}</svg>`);
}
