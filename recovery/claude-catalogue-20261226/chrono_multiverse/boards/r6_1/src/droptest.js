const { trace } = require('./trace2.js'), png = require('./png.js'), fs = require('fs');
(async () => { const W = 200, H = 160, f = new Float32Array(W * H * 4); const put = (r, X, Y) => { for (let y = 0; y < r.h; y++) for (let x = 0; x < r.w; x++) { const o = ((Y + y) * W + X + x) * 4, q = (y * r.w + x) * 5; if (Y + y >= H) continue; for (let c = 0; c < 4; c++) f[o + c] = r.px[q + c]; } };
  const n = JSON.parse(process.argv[2]), h = +process.argv[3], sg = +process.argv[4];
  for (const [row, i, y] of [['F', 0, 0], ['R', 2, 80]]) put(await trace({ view: 'drop' + row, row, sg, clamp: 0.5, drops: [0, 1].map((k) => ({ n: n[i + k], h })) }, { x: 2230, y: (row === 'F' ? 1950 : 2030) - 56, w: 200, h: 72 }, 4, 1), 0, y);
  fs.writeFileSync('dt.png', png.encodeLinear(W, H, f)); })();
