// node hires.js STATE X Y W H SCALE OUT : the crown alone, traced natively at SCALE, over black
'use strict';
const fs = require('fs'), png = require('./png.js'), { trace, VIEWS, xrpm } = require('./trace2.js');
const [k, x, y, w, h, s, out] = process.argv.slice(2), full = { x0: VIEWS.cockpit.l, x1: VIEWS.cockpit.r };
const ST = { cruise: { view: 'cockpit', sg: 0.82, clamp: 0.5, rpm: 5200, h: 86, lean: 10, limiter: 8700 }, shift: { view: 'cockpit', sg: 1.2, rpm: 8500, h: 100, limiter: 8700, seam: { ...full, level: 1, col: 'shift', under: 1 } } };
trace(ST[k], { x: +x, y: +y, w: +w, h: +h }, 3, +s, 6).then((t) => { const b = Buffer.alloc(t.w * t.h * 3); for (let i = 0; i < t.w * t.h; i++) for (let c = 0; c < 3; c++) b[i * 3 + c] = Math.round(png.enc(Math.min(1, t.px[i * 5 + c])) * 255); fs.writeFileSync(out, png.write(t.w, t.h, 3, b)); console.log(t.w, t.h); });
