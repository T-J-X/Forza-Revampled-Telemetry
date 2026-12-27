'use strict';
const png = require('./png.js'), D = 'D:/FH6/dashes/chrono_multiverse/boards/r6_1/r6_1_';
const load = (k) => { const m = png.read(D + k + '_crop.png'); return m; };
const lum = (m, x, y) => { const c = m.px.length / (m.w * m.h), o = (y * m.w + x) * c, f = png.dec; return 0.2126 * f(m.px[o]) + 0.7152 * f(m.px[o + 1]) + 0.0722 * f(m.px[o + 2]); };
const OX = { c: 1160, h: 1000 }, OY = { c: 1480, h: 1500 };
function stat(k, v, name, x0, y0, w, h) { const m = load(k), a = []; for (let y = y0 - OY[v]; y < y0 - OY[v] + h; y++) for (let x = x0 - OX[v]; x < x0 - OX[v] + w; x++) { const L = lum(m, x, y); if (L > 0.004) a.push(L); } a.sort((p, q) => p - q); console.log(k.padEnd(20), name.padEnd(14), 'max', a[a.length - 1].toFixed(3), 'p95', a[Math.floor(a.length * 0.95)].toFixed(3), 'median', a[a.length >> 1].toFixed(3)); }
stat('01_idle', 'c', 'crown', 1226, 1500, 200, 200); stat('02_mid_cruise', 'c', 'crown', 1226, 1500, 810, 165); stat('03_build_up', 'c', 'crown', 1226, 1500, 1160, 150); stat('04_shift', 'c', 'crown', 1226, 1500, 1380, 150); stat('07_hood_cruise', 'h', 'crown', 1118, 1520, 930, 140);
stat('02_mid_cruise', 'c', 'rest spike', 2520, 1640, 70, 60); stat('02_mid_cruise', 'c', 'logo', 1330, 2030, 360, 50); stat('02_mid_cruise', 'c', 'core left', 1205, 1735, 90, 262); stat('07_hood_cruise', 'h', 'core left', 1105, 1712, 90, 190);
stat('02_mid_cruise', 'c', 'numeral 1', 1364, 1692, 48, 60); stat('02_mid_cruise', 'c', 'unit', 1290, 1752, 200, 48);
{ const m = load('02_mid_cruise'); const rows = []; for (let y = 1660; y < 1760; y++) { let n = 0; for (let x = 1826; x < 1862; x++) if (lum(m, x - 1160, y - 1480) > 0.02) n++; rows.push(n); } let last = -1, gap = null; for (let i = 0; i < 100; i++) if (rows[i]) { if (last >= 0 && i - last > 3) gap = gap || [1660 + last, 1660 + i]; last = i; } console.log('scale 4 bottom, gear top:', gap); }
