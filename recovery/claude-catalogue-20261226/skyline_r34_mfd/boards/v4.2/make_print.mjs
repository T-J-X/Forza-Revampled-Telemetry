// Writes gen42_print.mjs: the board without its drawn hardware, on black, so that only what the kit draws
// is left (scales, figures, the display's pages, legends, logo). A needle and its cap cut it out in black.
// The picture is added to a Blender plate in linear light (look tests).
//   node make_print.mjs && node gen42_print.mjs 02_mid rev_d     writes print\*.svg
import fs from 'node:fs';
let s = fs.readFileSync(new URL('./gen42.mjs', import.meta.url), 'utf8');
for (const n of ['binnacle', 'well', 'screws', 'needle', 'coverStreak', 'gearWindow', 'odometer', 'mfd', 'lampBay', 'limiterMark']) {
  if (!s.includes(`function ${n}(`)) throw new Error('no ' + n);
  s = s.replace(`function ${n}(`, `function ${n}_board(`);
}
s = s.replace("path.join(OUT, 'svg')", "path.join(OUT, 'print')");
s += `
function binnacle() { return ''; }
function well() { return ''; }
function screws() { return ''; }
function coverStreak() { return ''; }
function lampBay(st, pr) { return lampBay_board({ ...st, housing: false }, pr); }
function limiterMark(cx, cy, a, st) { return st.stage === 'limiter' && st.strobeOn ? limiterMark_board(cx, cy, a, st) : ''; }
function needle(cx, cy, a, pr, light, under = '') {
  const q = (r, w) => { const [x, y] = pt(cx, cy, r * R, a), n = [-Math.sin(rad(a)), Math.cos(rad(a))]; return f(x + n[0] * w * R) + ',' + f(y + n[1] * w * R); };
  const e = 1.7 / R, half = [[-0.23 - 4.5 / R, 0.0235 + e], [0.42, 0.0165 + e], [0.85 + 1.5 / R, 0.0085 + 1.2 / R]];
  const poly = [...half.map(([r, w]) => q(r, w)), ...half.reverse().map(([r, w]) => q(r, -w))].join(' ');
  return under + '<circle cx="' + f(cx) + '" cy="' + f(cy) + '" r="' + f(0.13 * R) + '" fill="#000"/><polygon points="' + poly + '" fill="#000"/>';
}
function gearWindow(cx, cy, st, pr) {
  // The glass is the plate's: the board's own window without its first four shapes.
  const o = gearWindow_board(cx, cy, st, pr), from = o.indexOf('<path', o.lastIndexOf('stroke-width="1.6"/>'));
  const signs = st.stage === 'shift' || st.stage === 'limiter' ? o.slice(from) : o.slice(o.indexOf('<text'));
  return '<g>' + signs;
}
function odometer(cx, cy, st, pr) {
  const h = 0.285 * R, y = cy + 0.53 * R;
  return T(cx, y + h / 2, String(st.mph), 45, { family: 'Saira Condensed', weight: 800, fill: pr.lcd });
}
function mfd(st, pr) {
  const cx = X(STRIP.cx), leg = { family: 'Saira SemiCondensed', weight: 600, fill: C.legend, slant: 0 }, small = { ...leg, family: 'Saira Condensed' };
  let o = '<g>' + screen(st, pr) + T(cx + 1, Y(STRIP.rev), 'REV.', 11, leg) + T(cx - 34, Y(STRIP.push) + 4, 'TV', 7, leg);
  o += T(cx + 13, Y(STRIP.push) - 6, 'PUSH', 8, small) + T(cx + 13, Y(STRIP.push) + 7, 'ENTER/RESET', 8, small);
  const kx = X(SC.x) + 95, ky = Y(LEDGE) + 8;
  ['DISP', 'RETURN', 'MENU', 'MODE'].forEach((q, i) => { o += T(kx + i * 45 + (i > 1 ? 12 : 0) + 22, ky + 11.5, q, 7.5, leg); });
  return o + '</g>';
}
console.log('needles, degrees clockwise from 12:', JSON.stringify(Object.fromEntries(S.filter((q) => want(q.file)).map((q) => { const st = { ...base, ...q }; return [q.file, [revAngle(st.rpm, revEnd(st.limRpm)) + 90, mphAngle(st.mph, st.speedEnd) + 90].map((v) => +(((v + 180) % 360) - 180).toFixed(2))]; }))));
`;
fs.writeFileSync(new URL('./gen42_print.mjs', import.meta.url), s);
