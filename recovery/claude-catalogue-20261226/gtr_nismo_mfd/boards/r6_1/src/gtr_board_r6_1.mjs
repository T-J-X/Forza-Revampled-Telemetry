// GtrNismoMfd board r6.1: r6 with Lead Design's seven changes of 2026-12-22 08:42 (scratch tool, not a repo file). Every number is measured off the car:
// ref_01 (US 2024 cluster), ref_03/ref_09 (MFM), ref_11/ref_13 (NISMO red face), n15 (Auto Express 2014 NISMO cabin, 5000 px).
import { readFileSync, writeFileSync } from 'node:fs';
const [,, OUT, PLATES, REPO, ONLY] = process.argv;
const b64 = (f) => 'data:image/png;base64,' + readFileSync(f).toString('base64');
const PL = Object.fromEntries(['tach', 'gear', 'pod', 'hub', 'dish', 'trim', 'badge', 'carbon', 'carbondish', 'carbonwell', 'digits'].map(n => [n, b64(`${PLATES}/${n}.png`)]));
const LOGO2 = Object.fromEntries(['toyota'].map(n => [n, b64(`${REPO}/assets/logos/${n}_dial.png`)]));
const LOGO = b64(`${REPO}/assets/logos/porsche_dial.png`);
const R = (d) => d * Math.PI / 180, f = (n) => (+n).toFixed(2);
const pol = (r, deg) => [r * Math.sin(R(deg)), -r * Math.cos(R(deg))];
const p2 = (r, deg) => pol(r, deg).map(f).join(' ');
const G = (x, y, s) => `<g transform="translate(${x} ${y})">${s}</g>`;
const plate = (n, w, h) => `<image href="${PL[n]}" x="${-w / 2 - 6}" y="${-h / 2 - 6}" width="${w + 12}" height="${h + 12}"/>`;
const T = (x, y, size, s, o = {}) => `<text x="${f(x)}" y="${f(y)}" font-size="${size}" font-family="${o.fam || 'Saira'}" font-weight="${o.w || 600}" fill="${o.fill || PRINT}" text-anchor="${o.a || 'middle'}" style="font-variation-settings:'wdth' ${o.wd || 100}"${o.ls ? ` letter-spacing="${o.ls}"` : ''}${o.op ? ` opacity="${o.op}"` : ''}${o.tr ? ` transform="${o.tr}"` : ''}>${s}</text>`;
const PRINT = '#E1E1E1', TICK = '#DCDCDC';           // 0.75 and 0.72 linear: the recreation terms' one constant level

// ---------- tach ----------
const A0 = -134.4, SWEEP = 209.12;                   // 0 to full scale, ref_01
function scale(st) { const max = st.max || 8000, n = max / 1000; return { max, n, A: (rpm) => A0 + SWEEP * Math.min(rpm, max * 1.012) / max }; }
const arc = (r, a0, a1, move = 'M') => `${move}${p2(r, a0)} A${r} ${r} 0 ${Math.abs(a1 - a0) > 180 ? 1 : 0} ${a1 > a0 ? 1 : 0} ${p2(r, a1)}`;
function teeth(sc) {                                  // crest r 182.5 between the wide ticks, floor r 170 round each one
  const step = 500, n = sc.max / step, hf = 2.4, fl = .8; let d = '';
  const first = -166;                                 // the plate runs on past 0 to the LCD's edge
  d += `M${p2(182.5, first)}`; let prev = first;
  for (let i = 0; i <= n; i++) {
    const a = sc.A(i * step);
    d += ' ' + arc(182.5, prev, a - hf - fl, 'L') + ` L${p2(170, a - hf)} A170 170 0 0 1 ${p2(170, a + hf)} L${p2(182.5, a + hf + fl)}`; prev = a + hf + fl;
  }
  return { d, end: prev };
}
const EDGE_L = [[-12.5, 77.5], [-81, 169]];           // the LCD's lower-left edge, shared by the red plate and the centre plate
const LCD = `M72.5 30 L178.5 30 Q185.4 30 184.2 36.5 A187 187 0 0 1 -76.5 170.6 Q-86 175.4 -80 167.6 L-12.5 77.5 A78.5 78.5 0 0 0 72.5 30 Z`;
function notches(sc) { let d = ''; for (let i = 0; i <= sc.max / 500; i++) { const a = sc.A(i * 500); d += `M${p2(176, a - 2.8)} L${p2(170, a - 2.4)} A170 170 0 0 1 ${p2(170, a + 2.4)} L${p2(176, a + 2.8)} `; } return d; }
function carbonFace(sc, t) {                           // the standard face: carbon in the well behind the ticks, the toothed carbon plate over it with its shadow
  const d = `${t.d} ${arc(182.5, t.end, 194, 'L')} Z`, id = `cp${sc.n}`, im = (n) => `<image href="${PL[n]}" x="-204" y="-204" width="408" height="408"/>`;
  return `<g clip-path="url(#dialclip)">${im('carbonwell')}</g><clipPath id="${id}"><path d="${d}"/></clipPath><path d="${d}" fill="#000" stroke="#000" stroke-width="5" filter="url(#g2)" opacity=".85"/><g clip-path="url(#${id})">${im('carbon')}</g>`;
}
function bandOutline(sc) {                             // red plate: teeth, straight right end at y -9.6, inner r 106.5, left end on the LCD line
  const t = teeth(sc); const xr = Math.sqrt(182.5 ** 2 - 9.6 ** 2), xi = Math.sqrt(106.5 ** 2 - 9.6 ** 2);
  return `${t.d} ${arc(182.5, t.end, 90 - Math.asin(9.6 / 182.5) * 180 / Math.PI, 'L')} L${f(xi)} -9.6 A106.5 106.5 0 1 0 -35.6 100.4 L-90.5 158.5 Z`.replace('L-90.5 158.5', `L${f(-81 - 6)} ${f(169 + 3)}`);
}
function wedge(a, r0, w0, r1, w1, fill) {
  const [x0, y0] = pol(r0, a), [x1, y1] = pol(r1, a), nx = Math.cos(R(a)), ny = Math.sin(R(a));
  const q = (x, y, w) => `${f(x + nx * w)},${f(y + ny * w)}`;
  return `<polygon points="${q(x0, y0, -w0 / 2)} ${q(x0, y0, w0 / 2)} ${q(x1, y1, w1 / 2)} ${q(x1, y1, -w1 / 2)}" fill="${fill}"/>`;
}
const stageOf = (st) => st.rpm >= st.lim ? 'lim' : st.rpm >= st.shift ? 'shift' : st.rpm >= st.shift - 700 ? 'build' : 'rest';
function ticks(st, sc, step = 250) {
  let s = ''; const sg = stageOf(st), hot = sg === 'shift' || sg === 'lim';
  for (let r = 0; r <= sc.max; r += step) {
    const a = sc.A(r), k = r % 1000 === 0 ? 0 : r % 500 === 0 ? 1 : 2, red = r >= st.shift, live = hot && red && r <= st.lim;
    const c = live ? '#FFD9D0' : red ? '#C4242A' : TICK, d = live ? '#FF6A52' : red ? '#7C1418' : '#8F9092';
    if (k === 2) { s += wedge(a, 202.5, 1.5, 186, 1.3, c); continue; }
    const [r1, w0, w1] = k === 0 ? [172.8, 8.4, 4.4] : [180.5, 6.9, 3.5];
    s += wedge(a, 203, w0, r1, w1, d) + wedge(a - .16, 203, w0 - 1.5, r1 + .7, w1 - 1.2, c);   // an applied, chamfered marker: lit face, darker far side
  }
  return s;
}
const endPiece = (st, sc) => { const a1 = sc.A(st.lim); return [a1 - Math.min(6.2, (a1 - sc.A(st.shift)) * .42), a1]; };
const bandPath = (r0, r1, a0, a1) => `${arc(r1, a0, a1)} L${p2(r0, a1)} A${r0} ${r0} 0 0 0 ${p2(r0, a0)} Z`;
function combPrint(st, sc) {                            // the car's red comb on the black chapter, printed, from shift_rpm to limiter_rpm
  const a0 = sc.A(st.shift), a1 = sc.A(st.lim), C = '#B01C22';
  return (st.face === 'std' ? '' : `<path d="${bandPath(198.4, 203, a0, a1)}" fill="${C}"/>`) + wedge(a1, 203, 3.4, 184.5, 3.4, C) + wedge(a0, 203, 1.6, 191, 1.6, C);
}
function combLive(st, sc) {
  const sg = stageOf(st); if (sg !== 'shift' && sg !== 'lim') return '';
  const a0 = sc.A(st.shift), [e0, e1] = endPiece(st, sc), d = bandPath(186, 203, a0, e0 - .7);
  let s = `<path d="${d}" fill="#FF2A1A" filter="url(#g5)" opacity=".8"/><path d="${d}" fill="#F5321F"/><path d="${bandPath(191, 200.5, a0 + .5, e0 - 1.2)}" fill="#FFC9BC" filter="url(#g2)"/>`;
  const e = bandPath(184.5, 203, e0, e1 + .5);
  if (sg === 'lim' && st.strobeOn !== false) s += `<path d="${e}" fill="#FF3A26" filter="url(#g2)" opacity=".9"/><path d="${e}" fill="#FFB8A8"/><path d="${bandPath(186.5, 201, e0 + .6, e1 - .1)}" fill="#FFFFFF" filter="url(#g1)"/>`;
  else s += `<path d="${bandPath(184.5, 203, e0, e1 + .5)}" fill="#12080A"/>${st.face === 'std' ? '' : `<path d="${bandPath(198.4, 203, e0, e1 + .5)}" fill="#7E1418"/>`}` + wedge(e1, 203, 3.4, 184.5, 3.4, '#B01C22');
  return s;
}
function slice(st, sc, r0 = 160) {                                // at the shift the plate's own red teeth light between shift and limiter; the ground behind the numerals stays put
  if (!['shift', 'lim'].includes(stageOf(st))) return '';
  const a0 = sc.A(st.shift), a1 = sc.A(st.lim), d = `${arc(184, a0, a1)} L${p2(r0, a1)} A${r0} ${r0} 0 0 0 ${p2(r0, a0)} Z`;
  return `<path d="${d}" fill="url(#hotslice)"/>`;
}
const polarQuad = (r0, r1, a0, a1) => { const L = a1 - a0 > 180 ? 1 : 0; return `M${p2(r1, a0)} A${r1} ${r1} 0 ${L} 1 ${p2(r1, a1)} L${p2(r0, a1)} A${r0} ${r0} 0 ${L} 0 ${p2(r0, a0)} Z`; };
function lamp(st, q0 = 88.5, q1 = 104.5, parts = [[53.0, 55.0], [56.3, 58.4], [59.7, 61.9], [63.2, 72.0]]) {                                     // ref_01: three radial bars, then a block, r 88.5 to 104.5, 53 to 72 degrees
  const sg = stageOf(st); let s = '';
  const lit = sg === 'build' ? Math.min(3, 1 + Math.floor((st.rpm - (st.shift - 700)) / 234)) : sg === 'rest' ? 0 : 4;
  parts.forEach(([a0, a1], i) => {
    const d = polarQuad(q0, q1, a0, a1), on = i < lit;
    s += `<path d="${d}" fill="#020202" stroke="#020202" stroke-width="2.4"/>`;
    if (!on) { s += `<path d="${d}" fill="url(#lens)"/><path d="${polarQuad(q1 - 1.2, q1, a0, a1)}" fill="#8C9698" opacity=".55"/>`; return; }
    const [glow, edge, core] = sg === 'build' ? ['#FF9A1E', '#FF9E20', '#FFE2A8'] : ['#FF2A1A', '#FF3A26', '#FFC4B8'];
    s += `<path d="${d}" fill="${glow}" filter="url(#g2)" opacity=".9"/><path d="${d}" fill="${edge}"/><path d="${polarQuad(q0 + 2.1, q1 - 2.1, a0 + (a1 - a0) * .16, a1 - (a1 - a0) * .16)}" fill="${core}" filter="url(#g1)"/>`;
  });
  return s;
}
const NUM = { 0: [-108, 99.7], 1: [-146.2, 50.6], 2: [-149.9, -20.7], 3: [-120.6, -83.2], 4: [-75.3, -127.2], 5: [-10.2, -145.1], 6: [57.1, -132.0], 7: [110.5, -92.2], 8: [141.9, -40.5] };
function numerals(st, sc) {
  let s = ''; const small = sc.n > 8;
  for (let k = 0; k <= sc.n; k++) { const [x, y] = sc.max === 8000 ? NUM[k] : pol(147.2, sc.A(k * 1000));   // the car's own places at 8,000; on any other scale each numeral stands on its tick
    s += T(x, y + 13.9 * (small ? .9 : 1), small ? 35 : 40, `${k}`, { w: st.face === 'std' ? 560 : 780, wd: small ? 88 : 98 }); }
  return s;
}
function needle(a, tip, tail, w0, w1, hub = [0, 0]) {
  const q = (r, w) => { const [x, y] = pol(r, a), nx = Math.cos(R(a)), ny = Math.sin(R(a)); return [[x - nx * w / 2, y - ny * w / 2], [x + nx * w / 2, y + ny * w / 2]]; };
  const [a0, a1] = q(-tail, w0), [b0, b1] = q(tip, w1), poly = (P) => P.map(p => p.map(f).join(',')).join(' '), full = poly([a0, b0, b1, a1]);
  const [m0] = q(-tail + 2, w0 * .1), [m1] = q(tip - 3, w1 * .1), [h0] = q(-tail + 1.2, w0 - 1.6), [h1] = q(tip - 3, w1 - 1);
  const [tx, ty] = pol(tip, a), [bx, by] = pol(-tail, a), id = `nd${Math.round(a * 100)}_${tip}`;
  return `<g transform="translate(${hub[0]} ${hub[1]})"><polygon points="${full}" fill="#000" opacity=".62" filter="url(#g3)" transform="translate(4.5 -5.5)"/><polygon points="${full}" fill="#FF6A1A" opacity=".38" filter="url(#g6)"/>` +
    `<linearGradient id="${id}" gradientUnits="userSpaceOnUse" x1="${f(bx)}" y1="${f(by)}" x2="${f(tx)}" y2="${f(ty)}"><stop offset="0" stop-color="#FF8A1C"/><stop offset=".45" stop-color="#FF7414"/><stop offset="1" stop-color="#FF4410"/></linearGradient>` +
    `<polygon points="${full}" fill="url(#${id})"/><polygon points="${poly([h0, h1, m1, m0])}" fill="#FFC070" opacity=".62"/></g>`;
}
function lcd(st) {
  let s = `<path d="${LCD}" fill="#000" stroke="#000" stroke-width="7"/><path d="${LCD}" fill="url(#lcd)"/><path d="${LCD}" fill="url(#grid)"/>`;
  const W = '#F4F8FF';
  // trip distance, top right, where the car shows it (the car's gearbox-mode box is left out: the game sends no mode)
  s += T(173, 62, 36, st.trip, { a: 'end', w: 760, wd: 88, fill: W }) + T(170, 80.5, 19, 'miles', { a: 'end', w: 750, wd: 92, fill: W });
  // speed: LCD cells, 56 px tall, unit under it (the car's digits are 37 px; ours are larger for the glance)
  const str = String(st.mph), cw = 41, x1 = 108; [...str].forEach((c, i) => { const x = x1 - (str.length - i) * cw; s += `<svg x="${x}" y="82" width="41" height="65" viewBox="${+c * 38} 0 38 58" preserveAspectRatio="none"><image href="${PL.digits}" width="380" height="58"/></svg>`; });
  s += T(40, 169.5, 22, 'MPH', { w: 850, wd: 104, fill: W });
  return s + `<path d="${LCD}" fill="none" stroke="#000" stroke-width="5" filter="url(#g2)" opacity=".75"/>`;
}
function tach(st) {
  const sc = scale(st), std = st.face === 'std', band = bandOutline(sc), t = teeth(sc); let s = `<circle r="206" fill="#020203"/>`;
  if (std) s += carbonFace(sc, t);
  else s += `<path d="${band}" fill="#000" filter="url(#g3)" opacity=".9"/><path d="${band}" fill="url(#red)"/><path d="${band}" fill="url(#redsheen)"/><g clip-path="url(#bandclip${sc.n})">${slice(st, sc)}</g><path d="${band}" fill="none" stroke="url(#rededge)" stroke-width="1.3"/>` +
    `<path d="M-36 101 A106.5 106.5 0 1 1 106 -9.6 L183 -9.6 L182.6 30 L60 30 L-12 77.5 Z" fill="url(#centre)"/><path d="M106 -9.6 A106.5 106.5 0 1 0 -36 101" fill="none" stroke="#000" stroke-width="2.4" opacity=".55"/>`;
  s += `<clipPath id="bandclip${sc.n}"><path d="${band}"/></clipPath>`;
  if (std) s += `<path d="${t.d}" fill="none" stroke="#1B45B4" stroke-width="1.5"/><path d="${notches(sc)}" fill="none" stroke="#1E63FF" stroke-width="4.5" opacity=".5" filter="url(#g2)"/><path d="${notches(sc)}" fill="none" stroke="#4A98FF" stroke-width="1.7"/>`;
  s += lcd(st) + `<circle r="202" fill="none" stroke="#000" stroke-width="8" opacity=".7" filter="url(#g3)"/>` + ticks(st, sc) + combPrint(st, sc) + numerals(st, sc) + T(std ? -4 : -1, std ? -109.3 : -111, 14.6, 'RPMx1000', { w: 600 }) + lamp(st);
  if (!std && st.zone !== 'Name') s += T(118, 15.5, 18, st.name || 'TJX', { w: 800, wd: 125, ls: 2.2, fill: '#D6D6D6', tr: 'skewX(-11) translate(2 0)' });
  s += (std ? `<g clip-path="url(#dishclip)"><image href="${PL.carbondish}" x="-204" y="-204" width="408" height="408"/></g>` : `<circle r="77.5" fill="#050506"/>` + plate('dish', 152, 152)) + plate('hub', 58, 58);
  s += combLive(st, sc) + plate('tach', 460, 460) + `<path d="${arc(203.9, 99, 207)}" fill="none" stroke="#2F6BFF" stroke-width="1.6" opacity=".7"/>`;
  return s + needle(sc.A(st.rpm), 199, 25, 11.5, 3.4);
}

// ---------- gear pod: mitred LCD segments ----------
const ON = { 0: 'abcdef', 1: 'bc', 2: 'abged', 3: 'abgcd', 4: 'fgbc', 5: 'afgcd', 6: 'afgedc', 7: 'abc', 8: 'abcdefg', 9: 'abcdfg', N: 'bcefn', R: 'abefgr' };
function glyph(c, h, w, t) {
  if (c.length > 1) return [...c].map((d, i) => `<g transform="translate(${f((i - .5) * w * .7 - (c[0] === '1' ? w * .1 : 0))} 0)">${glyph(d, h * .86, w * .6, t * .86)}</g>`).join('');
  const x = w / 2, y = h / 2, g = 1.1, m = t / 2, k = t * .42, P = (a) => a.map(p => p.map(f).join(',')).join(' ');
  const S = {
    a: [[-x + k + g, -y], [x - k - g, -y], [x - k * .25 - g, -y + k * .55], [x - t - g, -y + t], [-x + t + g, -y + t], [-x + k * .25 + g, -y + k * .55]],
    f: [[-x, -y + k + g], [-x + k * .55, -y + k * .25 + g], [-x + t, -y + t + g], [-x + t, -m - g * 1.2], [-x + m, -g], [-x, -m]],
    g: [[-x + m + g, 0], [-x + t + g, -m], [x - t - g, -m], [x - m - g, 0], [x - t - g, m], [-x + t + g, m]],
    n: [[-x + t + g, -y + t + 4], [-x + t + g, -y + t + 20], [x - t - g, y - t - 4], [x - t - g, y - t - 20]],
    r: [[-2, m + g], [14, m + g], [x, y], [x - t * 1.25, y]],
  };
  const fx = (q) => q.map(([a, b]) => [-a, b]), fy = (q) => q.map(([a, b]) => [a, -b]); S.b = fx(S.f); S.e = fy(S.f); S.c = fx(S.e); S.d = fy(S.a);
  return [...'abcdefg'].map(n => `<polygon points="${P(S[n])}" fill="#fff" fill-opacity="${ON[c].includes(n) ? 1 : .045}"/>`).join('') + (ON[c].includes('n') ? `<polygon points="${P(S.n)}" fill="#fff"/>` : '') + (ON[c].includes('r') ? `<polygon points="${P(S.r)}" fill="#fff"/>` : '');
}
function gearPod(st) {
  const hot = ['shift', 'lim'].includes(stageOf(st));
  let s = `<circle r="96" fill="#010102"/><circle r="84" fill="#0A48FF" opacity=".5" filter="url(#g6)"/><circle r="81" fill="url(#pod)"/><circle r="80.2" fill="none" stroke="#4F8CFF" stroke-width="1.3" opacity=".55"/>`;
  const lv = stageOf(st) === 'lim' ? .79 : 1; if (hot) s += `<g opacity="${lv}"><circle r="88.5" fill="none" stroke="#FF2A1A" stroke-width="9" opacity=".8" filter="url(#g3)"/><circle r="88.5" fill="none" stroke="#FF3A26" stroke-width="7"/><circle r="88.5" fill="none" stroke="#FFC4B8" stroke-width="2.6"/></g>`;
  s += `<g filter="url(#g3)" opacity=".32">${glyph(st.gear, 114, 90, 17)}</g>${glyph(st.gear, 114, 90, 17)}`;
  s += plate('gear', 236, 236) + `<circle r="94.6" fill="none" stroke="${hot ? '#FF4A34' : '#2F6BFF'}" stroke-width="2.4" opacity="${hot ? .7 * lv : .42}" filter="url(#g1)"/>`;
  return s;
}

// ---------- fuel and tyre heat pods: hub at (31, 1.5), marks radial to the hub (ref_01) ----------
const HUB = [31, 1.5];
function pod(v, hi, lo, icon) {
  let s = `<circle r="78" fill="#030304"/><circle r="76" fill="url(#podface)"/><circle r="41" fill="#0D0D0F"/><circle r="41" fill="none" stroke="#1D1D21" stroke-width="1"/>`;
  const mark = (x0, y0, x1, y1, w0, w1, c = PRINT) => { const L = Math.hypot(x1 - x0, y1 - y0), nx = -(y1 - y0) / L, ny = (x1 - x0) / L; return `<polygon points="${f(x0 + nx * w0 / 2)},${f(y0 + ny * w0 / 2)} ${f(x1 + nx * w1 / 2)},${f(y1 + ny * w1 / 2)} ${f(x1 - nx * w1 / 2)},${f(y1 - ny * w1 / 2)} ${f(x0 - nx * w0 / 2)},${f(y0 - ny * w0 / 2)}" fill="${c}"/>`; };
  s += mark(-43.7, -64.7, -24.6, -47.8, 5.4, 4) + mark(-65, -42.6, -46.8, -33.2, 1.9, 1.6) + mark(-76.7, -1, -50, -.6, 5, 3.4) + mark(-65.7, 38.2, -48.5, 31.3, 1.9, 1.6) + mark(-50.6, 57.1, -26.9, 41, 5.4, 4);
  s += T(-12.8, -51.9, 22.5, hi, { w: 660 }) + T(-23.7, 65.9, 22.5, lo, { w: 660 }) + icon;
  s += `<g transform="translate(${HUB[0]} ${HUB[1]})"><circle r="27" fill="#010101"/><g transform="scale(.8)">${plate('hub', 58, 58)}</g></g>`;
  s += needle(-124.3 + 75.9 * v, 82, 25, 9.4, 3.6, HUB) + plate('pod', 190, 190);
  return s;
}
const PUMP = `<g transform="translate(-34 0)" fill="${PRINT}"><path d="M-5.5 -8 H4 V7 H-5.5 Z M-3.6 -6 V-1.6 H2.1 V-6 Z" fill-rule="evenodd"/><rect x="-6.8" y="6.4" width="12.1" height="2.2"/><path d="M4 -5.2 L8 -2 V4.6 Q8 6 6.8 6 Q5.6 6 5.6 4.6 V1.2 H4" fill="none" stroke="${PRINT}" stroke-width="1.5"/><polygon points="12,-6 19.5,.3 12,6.6"/></g>`;
const TYRE = `<g transform="translate(-24 0)" fill="none" stroke="${PRINT}"><rect x="-7" y="-12" width="14" height="24" rx="4.2" stroke-width="2"/><path d="M-2.3 -11 V11 M2.3 -11 V11" stroke-width="1.3"/><path d="M-7 -5.5 H-3.4 M-7 .5 H-3.4 M-7 6.5 H-3.4 M7 -5.5 H3.4 M7 .5 H3.4 M7 6.5 H3.4" stroke-width="1.2"/></g>`;

// ---------- MFM, PRESET 1 (ref_03): screen 400 x 236 inside a 466 x 300 trim ----------
const LBL = '#B4BAC6', DIM = '#8A909C', BOOST = (b) => b < 0 ? 120 * b : 80 * b;
function cell(x, y, w, h) {
  return `<rect x="${x}" y="${y}" width="${w}" height="${h}" rx="4" fill="url(#cell)"/><rect x="${x + .75}" y="${y + .75}" width="${w - 1.5}" height="${h - 1.5}" rx="3.4" fill="none" stroke="url(#cellTL)" stroke-width="1.5"/><rect x="${x + .75}" y="${y + .75}" width="${w - 1.5}" height="${h - 1.5}" rx="3.4" fill="none" stroke="url(#cellBR)" stroke-width="1.5"/>`;
}
function fan(cx, cy, r0, r1, a0, a1, id) { return a1 - a0 < .4 ? '' : `<g transform="translate(${cx} ${cy})"><path d="${polarQuad(r0, r1, a0, a1)}" fill="url(#${id})"/></g>`; }
function mfm(st) {
  let s = `<rect x="-212" y="-129" width="424" height="258" rx="13" fill="#020203"/>`;
  const X = -200, Y = -118; let c = `<rect x="${X}" y="${Y}" width="400" height="236" fill="url(#screen)"/><rect x="${X}" y="${Y}" width="400" height="34" fill="url(#scan)"/>`;
  [...'1234ABCDEFG'].forEach((t, i) => { const x = X + 14 + i * 24.2, y = Y + 16; c += `<circle cx="${f(x)}" cy="${y}" r="10.4" fill="url(#tab)"/>` + (i ? '' : `<circle cx="${f(x)}" cy="${y}" r="10.8" fill="none" stroke="#E0281C" stroke-width="2.2"/>`) + T(x, y + 5.3, 15, t, { w: 600, fill: i ? DIM : '#D4D9E4' }); });
  c += T(X + 393, Y + 28, 34, st.lap.slice(0, -2), { a: 'end', w: 760, wd: 92, fill: '#FFC294' });
  // boost as on the car (ref_03): 0 at the top, -1 at -120, +1 at 80, +1.5 at 120 degrees
  c += cell(X + 4, Y + 33, 250, 168); const bx = X + 129, by = Y + 131, A = BOOST;
  c += `<g transform="translate(${bx} ${by})"><path d="${polarQuad(77, 88, -120, 120)}" fill="url(#collar)"/></g>` + fan(bx, by, 45, 60.5, -120, A(st.boost), 'fan');
  let tk = ''; for (let i = 0; i <= 50; i++) { const L = i % 10 === 0; tk += wedge(A(-1 + i * .05), 76.5, L ? 2.6 : 1.5, L ? 62 : 68.5, L ? 2.6 : 1.5, L ? '#D4D9E4' : LBL); } c += `<g transform="translate(${bx} ${by})">${tk}</g>`;
  for (const [v, t, dx, dy] of [[-1, '-1', -5, 3], [-.5, '-0.5', -9, 0], [0, '0', 0, 0], [.5, '0.5', 7, -1], [1, '1', 3, 0], [1.5, '+1.5', 12, 4]]) { const [x, y] = pol(93, A(v)); c += T(bx + x + dx, by + y + 5.5 + dy, 16, t, { w: 500, fill: LBL }); }
  c += T(bx, by + 9, 35, (st.boost < 0 ? '−' : '') + Math.abs(st.boost).toFixed(2), { w: 600, fill: '#FFFFFF' }) + T(bx, by + 30, 16, 'kgf/cm²', { w: 500, fill: LBL }) + T(bx, by + 63, 17, 'BOOST', { w: 600, fam: 'Titillium Web', fill: LBL });
  // torque: half dial, 0 to 700 N m; the figure is 36 px so that it reads at the glance
  c += cell(X + 259, Y + 33, 137, 98); const tx = X + 327.5, ty = Y + 94, B = (n) => -90 + 180 * n / 700;
  c += fan(tx, ty, 47, 53, -90, B(st.torque), 'fanS'); tk = ''; for (let i = 0; i <= 14; i++) tk += wedge(B(i * 50), 52, i % 7 ? 1.5 : 2.6, i % 7 ? 47 : 43.5, i % 7 ? 1.5 : 2.6, i % 7 ? LBL : '#D4D9E4'); c += `<g transform="translate(${tx} ${ty})">${tk}</g>`;
  c += T(tx, ty + 4, 36, `${st.torque}`, { w: 760, wd: 78, fill: '#FFFFFF' }) + T(tx, ty + 23, 15, 'TORQUE N·m', { w: 600, fam: 'Titillium Web', fill: LBL }) + T(tx - 53, ty + 16, 13, '0', { w: 500, fill: LBL }) + T(tx + 54, ty + 16, 13, '700', { w: 500, wd: 75, fill: LBL });
  // pedals: the car's vertical bar panel (ref_09, FR.TORQUE)
  c += cell(X + 259, Y + 135, 137, 66);
  [['ACC', st.acc, 'url(#barW)'], ['BRK', st.brk, 'url(#barR)']].forEach(([n, v, p], i) => { const x = X + 283 + i * 60, y = Y + 141, h = 38; c += `<rect x="${x}" y="${y}" width="28" height="${h}" fill="#050507" stroke="#4A4F5A" stroke-width="1"/>` + (v > .005 ? `<rect x="${x + 1.5}" y="${f(y + h - 1.5 - (h - 3) * v)}" width="25" height="${f((h - 3) * v)}" fill="${p}"/>` : '') + T(x + 14, y + 54, 14.5, n, { w: 600, fam: 'Titillium Web', fill: LBL }); for (let k = 0; k <= 4; k++) c += `<rect x="${x - 7}" y="${f(y + k * (h - 1.2) / 4)}" width="${k % 2 ? 3.5 : 5.5}" height="1.4" fill="${LBL}"/>`; });
  // title
  for (const q of [-1, 1]) c += `<circle cx="${q * 183}" cy="${Y + 219}" r="11" fill="url(#tab)" stroke="#5A6070" stroke-width="1"/><polygon points="${q * 187},${Y + 219} ${q * 179.5},${Y + 213.4} ${q * 179.5},${Y + 224.6}" fill="${LBL}"/>`;
  c += T(0, Y + 228, 26, 'PRESET 1', { w: 600, fam: 'Titillium Web', ls: .6, fill: '#D4D9E4' });
  return s + c + `<rect x="-206" y="-123" width="412" height="246" rx="8" fill="none" stroke="#000" stroke-width="8" filter="url(#g3)" opacity=".7"/>` + plate('trim', 466, 300);
}
const LOGOS = { porsche: [1024, 128, 29, 29, 995, 99], toyota: [1024, 758, 29, 29, 995, 729]};   // sheet size, then the content box
function badge(st = {}) {                                // inked into the brushed plate: the brand, the driver's name, or both (LogoZone)
  const zone = st.zone || (st.face === 'std' ? 'Both' : 'Brand'), key = st.logo || 'porsche', box = LOGOS[key], two = zone === 'Both' && st.face === 'std'; let s = '';
  if (zone !== 'Name') {
    const [W, H, x0, y0, x1, y1] = box, a = (x1 - x0) / (y1 - y0), h = Math.min(two ? 34 : 54, 178 / a), k = h / (y1 - y0), cy = two ? -10 : 0;
    s += `<image href="${key === 'porsche' ? LOGO : LOGO2[key]}" x="${f(-(x0 + x1) / 2 * k)}" y="${f(cy - (y0 + y1) / 2 * k)}" width="${f(W * k)}" height="${f(H * k)}"/>`;
  }
  if (zone === 'Name') s += T(0, 14.7, 42, st.name || 'TJX', { w: 700, wd: 115, ls: 4 }); else if (two) s += T(0, 27, 21, st.name || 'TJX', { w: 700, wd: 115, ls: 3 });
  return plate('badge', 212, 72) + `<g filter="url(#ink)" opacity=".96">${s}</g>`;
}

const DEFS = `<defs>
${[1, 2, 3, 5, 6, 9].map(n => `<filter id="g${n}" x="-1" y="-1" width="3" height="3"><feGaussianBlur stdDeviation="${n}"/></filter>`).join('')}
<filter id="ink" x="-.1" y="-.4" width="1.2" height="1.8" color-interpolation-filters="sRGB"><feColorMatrix in="SourceAlpha" values="0 0 0 0 .95 0 0 0 0 .95 0 0 0 0 .95 0 0 0 .5 0"/><feOffset dy="1" result="hi"/><feColorMatrix in="SourceAlpha" values="0 0 0 0 .055 0 0 0 0 .057 0 0 0 0 .062 0 0 0 1 0" result="dk"/><feMerge><feMergeNode in="hi"/><feMergeNode in="dk"/></feMerge></filter>
<clipPath id="dialclip"><circle r="204"/></clipPath><clipPath id="dishclip"><circle r="77"/></clipPath>
<linearGradient id="red" gradientUnits="userSpaceOnUse" x1="-165" y1="120" x2="150" y2="-140"><stop offset="0" stop-color="#B21C1C"/><stop offset=".45" stop-color="#A91617"/><stop offset="1" stop-color="#941114"/></linearGradient>
<radialGradient id="redsheen" gradientUnits="userSpaceOnUse" cx="-190" cy="60" r="170"><stop offset="0" stop-color="#FF8A80" stop-opacity=".07"/><stop offset=".5" stop-color="#FF8A80" stop-opacity=".05"/><stop offset="1" stop-color="#FF8A80" stop-opacity="0"/></radialGradient>
<linearGradient id="rededge" gradientUnits="userSpaceOnUse" x1="-150" y1="130" x2="150" y2="-140"><stop offset="0" stop-color="#F0685E"/><stop offset=".55" stop-color="#8E1417"/><stop offset="1" stop-color="#4A070A"/></linearGradient>
<linearGradient id="centre" gradientUnits="userSpaceOnUse" x1="-90" y1="70" x2="90" y2="-90"><stop offset="0" stop-color="#19191B"/><stop offset="1" stop-color="#0A0A0B"/></linearGradient>
<radialGradient id="hotslice" gradientUnits="userSpaceOnUse" cx="0" cy="0" r="184"><stop offset=".87" stop-color="#FF2A1A" stop-opacity="0"/><stop offset=".925" stop-color="#FF3420" stop-opacity=".9"/><stop offset="1" stop-color="#FF7A5A"/></radialGradient>
<radialGradient id="hotband" gradientUnits="userSpaceOnUse" cx="0" cy="0" r="203"><stop offset=".943" stop-color="#FF4A34"/><stop offset=".972" stop-color="#FFD2C6"/><stop offset="1" stop-color="#FF5A40"/></radialGradient>
<linearGradient id="lens" gradientUnits="userSpaceOnUse" x1="60" y1="-30" x2="105" y2="-60"><stop offset="0" stop-color="#3E4446"/><stop offset="1" stop-color="#596163"/></linearGradient>
<linearGradient id="tooth" gradientUnits="userSpaceOnUse" x1="-150" y1="130" x2="140" y2="-130"><stop offset="0" stop-color="#5AA0FF"/><stop offset=".5" stop-color="#2D74FF"/><stop offset="1" stop-color="#1A4CD8"/></linearGradient>
<radialGradient id="dishshade" gradientUnits="userSpaceOnUse" cx="26" cy="-26" r="92"><stop offset="0" stop-color="#000" stop-opacity=".1"/><stop offset="1" stop-color="#000" stop-opacity=".72"/></radialGradient>
<radialGradient id="lcd" gradientUnits="userSpaceOnUse" cx="60" cy="95" r="150"><stop offset="0" stop-color="#0A3BD8"/><stop offset=".6" stop-color="#062FC0"/><stop offset="1" stop-color="#03208E"/></radialGradient>
<radialGradient id="lcdC" gradientUnits="userSpaceOnUse" cx="60" cy="95" r="150"><stop offset="0" stop-color="#0935C4"/><stop offset=".6" stop-color="#052AAC"/><stop offset="1" stop-color="#031C80"/></radialGradient>
<pattern id="grid" width="2.25" height="2.25" patternUnits="userSpaceOnUse"><rect width="2.25" height=".5" fill="#02135E" opacity=".34"/><rect width=".5" height="2.25" fill="#02135E" opacity=".34"/></pattern>
<radialGradient id="pod" gradientUnits="userSpaceOnUse" cx="0" cy="6" r="82"><stop offset="0" stop-color="#0E49E2"/><stop offset=".55" stop-color="#073AD0"/><stop offset="1" stop-color="#0327A0"/></radialGradient>
<radialGradient id="podC" gradientUnits="userSpaceOnUse" cx="0" cy="6" r="88"><stop offset="0" stop-color="#072FA2"/><stop offset=".55" stop-color="#04258E"/><stop offset="1" stop-color="#021868"/></radialGradient>
<radialGradient id="podface" gradientUnits="userSpaceOnUse" cx="46" cy="-34" r="98"><stop offset="0" stop-color="#1B1B1E"/><stop offset=".55" stop-color="#0A0A0C"/><stop offset="1" stop-color="#050506"/></radialGradient>
<linearGradient id="screen" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#151A2C"/><stop offset=".16" stop-color="#0A0D18"/><stop offset="1" stop-color="#05060B"/></linearGradient>
<pattern id="scan" width="4" height="3.2" patternUnits="userSpaceOnUse"><rect width="4" height="1.1" fill="#5A6C9C" opacity=".22"/></pattern>
<radialGradient id="tab" cx=".5" cy=".3" r=".75"><stop offset="0" stop-color="#2A2E3A"/><stop offset=".7" stop-color="#0C0E14"/><stop offset="1" stop-color="#1E222E"/></radialGradient>
<linearGradient id="cell" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#121626"/><stop offset=".3" stop-color="#080A12"/><stop offset="1" stop-color="#0C0F1A"/></linearGradient>
<linearGradient id="cellTL" x1="0" y1="0" x2="1" y2="1"><stop offset="0" stop-color="#8C9CD0" stop-opacity=".85"/><stop offset=".35" stop-color="#3C4668" stop-opacity=".5"/><stop offset=".6" stop-color="#3C4668" stop-opacity=".25"/></linearGradient>
<linearGradient id="cellBR" x1="1" y1="1" x2="0" y2="0"><stop offset="0" stop-color="#7484BC" stop-opacity=".8"/><stop offset=".3" stop-color="#3C4668" stop-opacity=".25"/><stop offset=".6" stop-color="#3C4668" stop-opacity="0"/></linearGradient>
<radialGradient id="collar" gradientUnits="userSpaceOnUse" cx="0" cy="0" r="88"><stop offset=".875" stop-color="#171B2A"/><stop offset=".93" stop-color="#363F5C"/><stop offset="1" stop-color="#10131E"/></radialGradient>
<radialGradient id="fan" gradientUnits="userSpaceOnUse" cx="0" cy="0" r="60.5"><stop offset=".74" stop-color="#5A6072" stop-opacity=".0"/><stop offset=".8" stop-color="#C6CEE0" stop-opacity=".8"/><stop offset="1" stop-color="#FFFFFF"/></radialGradient>
<radialGradient id="fanC" gradientUnits="userSpaceOnUse" cx="0" cy="0" r="76"><stop offset=".89" stop-color="#8A93A8" stop-opacity=".2"/><stop offset=".94" stop-color="#C6CEE0"/><stop offset="1" stop-color="#DDE2EC"/></radialGradient>
<radialGradient id="fanS" gradientUnits="userSpaceOnUse" cx="0" cy="0" r="53"><stop offset=".86" stop-color="#5A6072" stop-opacity=".0"/><stop offset=".9" stop-color="#C6CEE0" stop-opacity=".9"/><stop offset="1" stop-color="#DDE2EC"/></radialGradient>
<linearGradient id="barW" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#FFFFFF"/><stop offset="1" stop-color="#8E97AC"/></linearGradient>
<linearGradient id="barR" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#FF5A3C"/><stop offset="1" stop-color="#9A1E14"/></linearGradient>
</defs>`;

// ---------- compact layout: the 1200 x 540 binnacle box, laid out again (COMPACT-BOX.md) ----------
const LCD_C = `M54 -3 L178 -3 Q187 -3 186.8 4 A187 187 0 0 1 -76.5 170.6 Q-86 175.4 -80 167.6 L-38.5 37.9 A54 54 0 0 0 54 -3 Z`;
function tachC(st) {
  const sc = scale(st), std = st.face === 'std', t = teeth(sc), ri = 99, xr = Math.sqrt(182.5 ** 2 - 9.6 ** 2), xi = Math.sqrt(ri * ri - 9.6 ** 2);
  const band = `${t.d} ${arc(182.5, t.end, 90 - Math.asin(9.6 / 182.5) * 180 / Math.PI, 'L')} L${f(xi)} -9.6 A${ri} ${ri} 0 1 0 -47.8 86.7 L-87 172 Z`, id = `bc${sc.n}`;
  let s = `<circle r="206" fill="#020203"/><clipPath id="${id}"><path d="${band}"/></clipPath>`;
  if (std) s += carbonFace(sc, t) + `<path d="${t.d}" fill="none" stroke="#1B45B4" stroke-width="2"/><path d="${notches(sc)}" fill="none" stroke="#1E63FF" stroke-width="5" opacity=".5" filter="url(#g2)"/><path d="${notches(sc)}" fill="none" stroke="#4A98FF" stroke-width="2.6"/>`;
  else s += `<path d="${band}" fill="#000" filter="url(#g3)" opacity=".9"/><path d="${band}" fill="url(#red)"/><path d="${band}" fill="url(#redsheen)"/><g clip-path="url(#${id})">${slice(st, sc, 173)}</g><path d="${band}" fill="none" stroke="url(#rededge)" stroke-width="1.8"/><path d="M-47.8 86.7 A${ri} ${ri} 0 1 1 ${f(xi)} -9.6 L54 -3 L-38.5 37.9 Z" fill="url(#centre)"/>`;
  const W = '#F4F8FF', cw = 52, x1 = 110; s += `<path d="${LCD_C}" fill="#000" stroke="#000" stroke-width="7"/><path d="${LCD_C}" fill="url(#lcdC)"/>`; const str = String(st.mph);
  [...str].forEach((c, i) => { s += T(x1 - (str.length - i - .5) * cw, 140, 117, c, { w: 820, wd: 70, fill: W }); });   // at this size the LCD's cells are under a pixel: solid, heavier figures
  s += T(119, 49, 58, 'MPH', { w: 760, wd: 82, fill: W }) + `<path d="${LCD_C}" fill="none" stroke="#000" stroke-width="5" filter="url(#g2)" opacity=".75"/><circle r="202" fill="none" stroke="#000" stroke-width="8" opacity=".7" filter="url(#g3)"/>`;
  s += ticks(st, sc, 500) + combPrint(st, sc); for (let k = 0; k <= sc.n; k++) { const [x, y] = pol(136.5, sc.A(k * 1000)); s += T(x, y + (sc.n > 8 ? 16.5 : 21), sc.n > 8 ? 47 : 60, `${k}`, { w: std ? 740 : 900, wd: sc.n > 8 ? 84 : 96 }); }
  s += lamp(st, 60, 93, [[38, 43.5], [47.5, 53], [57, 62.5], [66.5, 83]]) + `<circle r="52" fill="#050506"/>` + `<g transform="scale(.67)">${std ? `<g clip-path="url(#dishclip)"><image href="${PL.carbondish}" x="-204" y="-204" width="408" height="408"/></g>` : plate('dish', 152, 152)}</g><g transform="scale(.8)">${plate('hub', 58, 58)}</g>`;
  s += combLive(st, sc) + plate('tach', 460, 460) + `<path d="${arc(203.9, 95, 207)}" fill="none" stroke="#2F6BFF" stroke-width="1.6" opacity=".7"/>`;
  return s + needle(sc.A(st.rpm), 199, 25, 13, 4);
}
function gearPodC(st) {
  const hot = ['shift', 'lim'].includes(stageOf(st));
  let s = `<circle r="96" fill="#010102"/><circle r="89.5" fill="url(#podC)"/><circle r="88.6" fill="none" stroke="#4F8CFF" stroke-width="1.6" opacity=".45"/>`;
  const lv = stageOf(st) === 'lim' ? .79 : 1; if (hot) s += `<g opacity="${lv}"><circle r="92.6" fill="none" stroke="#FF2A1A" stroke-width="6" opacity=".7" filter="url(#g2)"/><circle r="92.6" fill="none" stroke="#FF3A26" stroke-width="6"/><circle r="92.6" fill="none" stroke="#FFC4B8" stroke-width="2.8"/></g>`;
  return s + `<g filter="url(#g3)" opacity=".32">${glyph(st.gear, 161, 90, 19.5)}</g>${glyph(st.gear, 161, 90, 19.5)}` + plate('gear', 236, 236) + `<circle r="94.6" fill="none" stroke="${hot ? '#FF4A34' : '#2F6BFF'}" stroke-width="2.4" opacity="${hot ? .7 * lv : .42}" filter="url(#g1)"/>`;
}
function mfmC(st) {                                     // the same trim, one page: the boost dial, its figure and its name
  let s = `<rect x="-212" y="-129" width="424" height="258" rx="13" fill="#020203"/><rect x="-200" y="-118" width="400" height="236" fill="url(#screen)"/>`;
  s += cell(-196, -114, 392, 228); const bx = -91, by = 14, A = BOOST;
  s += `<g transform="translate(${bx} ${by})"><path d="${polarQuad(70, 86, -120, 120)}" fill="#141826" stroke="#3A425A" stroke-width="1.6"/></g>` + (A(st.boost) > -119 ? `<g transform="translate(${bx} ${by})"><path d="${polarQuad(71.5, 84.5, -119.4, A(st.boost))}" fill="#B9C0CE"/></g>` : '');
  let tk = ''; for (const v of [-1, -.5, 0, .5, 1, 1.5]) tk += wedge(A(v), 105, 5, 89, 5, '#D4D9E4'); s += `<g transform="translate(${bx} ${by})">${tk}</g>`;
  s += T(181, 9, 124, Math.abs(st.boost).toFixed(1), { w: 850, wd: 68, fill: '#FFFFFF', a: 'end' }) + (st.boost < 0 ? `<rect x="8" y="-41" width="23" height="13" fill="#FFFFFF"/>` : '') + T(181, 86, 76, 'BOOST', { w: 700, wd: 62, fill: '#D4D9E4', a: 'end' });
  return s + `<rect x="-206" y="-123" width="412" height="246" rx="8" fill="none" stroke="#000" stroke-width="8" filter="url(#g3)" opacity=".7"/>` + plate('trim', 466, 300);
}
function podC(v, icon) {                                // the car's small dial without the letters, which would not hold the floor
  let s = `<circle r="78" fill="#030304"/><circle r="76" fill="url(#podface)"/>`; const mark = (x0, y0, x1, y1, w0, w1) => { const L = Math.hypot(x1 - x0, y1 - y0), nx = -(y1 - y0) / L, ny = (x1 - x0) / L; return `<polygon points="${f(x0 + nx * w0 / 2)},${f(y0 + ny * w0 / 2)} ${f(x1 + nx * w1 / 2)},${f(y1 + ny * w1 / 2)} ${f(x1 - nx * w1 / 2)},${f(y1 - ny * w1 / 2)} ${f(x0 - nx * w0 / 2)},${f(y0 - ny * w0 / 2)}" fill="${PRINT}"/>`; };
  s += mark(-43.7, -64.7, -22, -45.5, 7, 5.4) + mark(-65, -42.6, -44, -32, 3, 2.6) + mark(-76.7, -1, -48, -.6, 7, 5) + mark(-65.7, 38.2, -46, 30.2, 3, 2.6) + mark(-50.6, 57.1, -24, 39, 7, 5.4) + icon;
  return s + `<g transform="translate(${HUB[0]} ${HUB[1]})"><circle r="27" fill="#010101"/><g transform="scale(.8)">${plate('hub', 58, 58)}</g></g>` + needle(-124.3 + 75.9 * v, 82, 25, 11, 4.6, HUB) + plate('pod', 190, 190);
}
const TYRE_C = `<g transform="translate(4 -47) scale(1.15)" fill="none" stroke="${PRINT}"><rect x="-8" y="-13" width="16" height="26" rx="4.6" stroke-width="2.6"/><path d="M0 -12 V12" stroke-width="2.4"/><path d="M-8 -5.5 H-3.6 M-8 1 H-3.6 M-8 7.5 H-3.6 M8 -5.5 H3.6 M8 1 H3.6 M8 7.5 H3.6" stroke-width="2.2"/></g>`;
const GS = (x, y, k, s) => `<g transform="translate(${x} ${y}) scale(${k})">${s}</g>`;
const compact = (st) => GS(-402, -58, .798, mfmC(st)) + GS(-402, 130, 1.6, badge(st)) + GS(486, 162, 1.03, podC(st.heat, TYRE_C)) + GS(420, -96, 1.398, gearPodC(st)) + GS(27, 0, 1.0435, tachC(st));

const base = { shift: 6800, lim: 7600, max: 8000 };
const STATES = {
  '01_idle': { rpm: 850, gear: 'N', mph: 0, boost: -.62, torque: 0, acc: 0, brk: 0, lap: '0:00.000', lapNo: '1', trip: '0.0', fuel: .97, heat: .22 },
  '02_mid_cruise': { rpm: 4300, gear: '4', mph: 73, boost: .62, torque: 312, acc: .42, brk: 0, lap: '1:42.318', lapNo: '2', trip: '4.6', fuel: .68, heat: .5 },
  '02b_build_up': { rpm: 6620, gear: '4', mph: 112, boost: 1.12, torque: 604, acc: 1, brk: 0, lap: '1:44.902', lapNo: '2', trip: '4.7', fuel: .68, heat: .52 },
  '03a_shift_held': { rpm: 7200, gear: '5', mph: 122, boost: 1.12, torque: 602, acc: 1, brk: 0, lap: '1:42.318', lapNo: '3', trip: '7.9', fuel: .66, heat: .62 },
  '03_redline_strobe': { rpm: 7650, gear: '5', mph: 133, boost: 1.18, torque: 588, acc: 1, brk: 0, lap: '1:42.318', lapNo: '3', trip: '8.0', fuel: .66, heat: .62 },
  '04_drift_braking': { rpm: 5400, gear: '3', mph: 60, boost: -.2, torque: 140, acc: .2, brk: .7, lap: '0:58.004', lapNo: '3', trip: '8.8', fuel: .64, heat: .78 },
};
STATES['03b_limiter_off_frame'] = { ...STATES['03_redline_strobe'], strobeOn: false };
STATES['03c_car_low_rpm'] = { ...STATES['03a_shift_held'], rpm: 5300, shift: 5000, lim: 5700, max: 6000, mph: 98, gear: '4' };
STATES['03d_car_high_rpm'] = { ...STATES['03a_shift_held'], rpm: 9100, shift: 8800, lim: 9500, max: 10000, mph: 141 };
STATES['05_gear_10'] = { ...STATES['02_mid_cruise'], gear: '10', mph: 199, rpm: 6100, zone: 'Name' };
STATES['06_reverse'] = { ...STATES['01_idle'], gear: 'R', mph: 4, rpm: 1500, logo: 'toyota', fuel: .3, heat: .1 };
STATES['02_mid_cruise_std_face'] = { ...STATES['02_mid_cruise'], face: 'std' };
STATES['03a_shift_held_std_face'] = { ...STATES['03a_shift_held'], face: 'std' };
const FONT = `@font-face{font-family:Saira;src:url('file:///${REPO}/assets/fonts/saira/Saira[wdth,wght].ttf');font-weight:100 900;font-stretch:50% 125%}@font-face{font-family:'Titillium Web';src:url('file:///${REPO}/assets/fonts/titillium-web/TitilliumWeb-SemiBold.ttf');font-weight:600}`;
export const POS = { tach: [1920, 1795], gear: [2248, 1692], fuel: [2224, 1899], heat: [2399, 1836], mfm: [1434, 1751], badge: [1434, 1953] };
// pages for the renderer: plates by file, not embedded, and every state inline in one page with its own ids
const lite = (h) => { for (const n in PL) h = h.split(PL[n]).join(`file:///${PLATES}/${n}.png`); for (const n in LOGO2) h = h.split(LOGO2[n]).join(`file:///${REPO}/assets/logos/${n}_dial.png`); return h.split(LOGO).join(`file:///${REPO}/assets/logos/porsche_dial.png`); };
const own = (h, k) => h.replace(/id="([\w.]+)"/g, `id="${k}$1"`).replace(/url\(#([\w.]+)\)/g, `url(#${k}$1)`);
const page = (b) => `<!doctype html><meta charset="utf-8"><style>${FONT}html,body{margin:0;background:#000}svg{display:block}</style>${b}`;
const all = { full: [], c: [], cg: [] }; let k = 0;
for (const [name, s0] of (ONLY ? ONLY.split(',').map(n => [n, STATES[n]]) : Object.entries(STATES))) {
  const st = { ...base, ...s0 };
  const body = G(...POS.mfm, mfm(st)) + G(...POS.badge, badge(st)) + G(...POS.fuel, pod(st.fuel, 'F', 'E', PUMP)) + G(...POS.heat, pod(st.heat, 'H', 'C', TYRE)) + G(...POS.gear, gearPod(st)) + G(...POS.tach, tach(st));
  const svg = (vb, w, h) => `<svg xmlns="http://www.w3.org/2000/svg" width="${w}" height="${h}" viewBox="${vb}">${DEFS}<rect x="0" y="0" width="3840" height="2160" fill="#000"/>${body}</svg>`;
  const cs = (w, h) => `<svg xmlns="http://www.w3.org/2000/svg" width="${w}" height="${h}" viewBox="-600 ${-600 * h / w} 1200 ${1200 * h / w}">${DEFS}<rect x="-600" y="-271" width="1200" height="542" fill="#000"/>${compact(st)}</svg>`;
  writeFileSync(`${OUT}/${name}.svg`, svg('0 0 3840 2160', 3840, 2160)); writeFileSync(`${OUT}/c_${name}.svg`, cs(1200, 540));
  all.full.push(own(lite(svg('1190 1505 1460 580', 1460, 580)), `a${k}_`)); all.c.push(own(lite(cs(1200, 540)), `b${k}_`)); all.cg.push(own(lite(cs(526, 237)), `c${k++}_`));
}
for (const n in all) writeFileSync(`${OUT}/_${n}.html`, page(all[n].join('')));
console.log('ok');
