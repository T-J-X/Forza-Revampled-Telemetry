'use strict';
const fs = require('fs'), png = require('./png.js'), { trace, LOOK, PRIMARY } = require('./trace2.js');
const base = { view: 'cockpit', sg: 0.82, clamp: 0.5, rpm: 5200, h: 86, lean: 10, limiter: 8700 };
const cool = LOOK.studio.panels[1], top = LOOK.studio.panels[2];
const key = (az, hw, hh, L, el = 41, col = [0.94, 0.955, 1.0], soft = 0.05, fall = 1.25) => ({ az, el, hw, hh, col, L, soft, fall });
const V = {
  a: { panels: [key(-66, 40, 31, 8.2), cool, top] },
  b: { panels: [key(-58, 29, 33, 8.4, 43, [0.90, 0.93, 1.0], 0.03, 0.9), cool, top] },
  c: { panels: [key(-52, 23, 34, 8.8, 44, [0.88, 0.915, 1.0], 0.025, 0.8), cool, top] },
  d: { panels: [key(-52, 23, 34, 8.8, 44, [0.88, 0.915, 1.0], 0.025, 0.8), key(44, 9, 22, 3.0, 40, [0.86, 0.92, 1.0], 0.05, 0.6), cool, top] },
};
(async () => {
  const R = { x: 1600, y: 1530, w: 220, h: 150 }, S = 3, W = R.w * S, H = R.h * S, ks = Object.keys(V), out = new Uint8Array((W * 2 + 12) * (H * 2 + 12) * 3).fill(40), T = W * 2 + 12;
  const rs = await Promise.all(ks.map((k) => trace({ ...base, look: { studio: { ...LOOK.studio, ...V[k] } } }, R, 2, S, 2)));
  rs.forEach((t, n) => { const ox = (n % 2) * (W + 12), oy = Math.floor(n / 2) * (H + 12); for (let y = 0; y < H; y++) for (let x = 0; x < W; x++) for (let c = 0; c < 3; c++) out[((oy + y) * T + ox + x) * 3 + c] = Math.round(png.enc(Math.min(1, t.px[(y * W + x) * 5 + c])) * 255); });
  fs.writeFileSync('looktest.png', png.write(T, H * 2 + 12, 3, Buffer.from(out)));
})();
