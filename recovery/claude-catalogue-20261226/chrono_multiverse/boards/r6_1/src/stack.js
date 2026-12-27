// stack PNG crops into one sheet: node stack.js out gap file...
const png = require('./png.js'), fs = require('fs'); const [out, gap, ...f] = process.argv.slice(2);
const im = f.map((x) => png.read(x)), W = Math.max(...im.map((i) => i.w)), g = +gap, H = im.reduce((a, i) => a + i.h, 0) + g * (im.length - 1), b = Buffer.alloc(W * H * 3, 0); let y0 = 0;
for (const i of im) { for (let y = 0; y < i.h; y++) for (let x = 0; x < i.w; x++) { const o = ((y0 + y) * W + x) * 3, q = (y * i.w + x) * 4; for (let c = 0; c < 3; c++) b[o + c] = Math.round(i.px[q + c] * i.px[q + 3] * 255); } y0 += i.h; if (y0 < H) for (let y = 0; y < g; y++) for (let x = 0; x < W; x++) b.fill(60, ((y0 + y) * W + x) * 3, ((y0 + y) * W + x) * 3 + 3); y0 += g; }
fs.writeFileSync(out, png.write(W, H, 3, b)); console.log(out, W + 'x' + H);
