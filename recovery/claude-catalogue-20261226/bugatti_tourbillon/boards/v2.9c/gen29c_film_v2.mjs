// BugattiTourbillon board v2.9b: the prints at the radii traced on reference 02 (MEASURED.md), composited on the
// Blender plate at 1:1. Usage: node gen29b.mjs OUT FONTS PLATE.png   (without a plate: prints alone on black)
import fs from 'node:fs';
const [, , OUT, FONTS, PLATE] = process.argv;
const DIR = PLATE ? PLATE.replace(/[^\/\\]+$/, '') : null, SP = {};
function sprite(n, x, y, a) { if (process.env.PRINTS) return ''; const b = SP[n] ??= fs.readFileSync(`${DIR}${n}_k1.png`), w = b.readUInt32BE(16), h = b.readUInt32BE(20); return `<g filter="url(#drop2)"><image href="data:image/png;base64,${b.toString('base64')}" x="${f(x - w / 2)}" y="${f(y - h / 2)}" width="${w}" height="${h}" transform="rotate(${f(a)} ${f(x)} ${f(y)})"/></g>`; }
const R = 210, CX = 1920, CY = 1759, L = { x: 1570, y: 1899, r: 140 }, Q = { x: 2270, y: 1899, r: 135 };
const INK = '#E1E2E3', MIN = '#B3B4B6', LAB = '#C4C6C9', RED = '#E0262C';
const f = n => n.toFixed(1), rad = d => d * Math.PI / 180;
const P = (x, y, r, a) => [x + r * Math.sin(rad(a)), y - r * Math.cos(rad(a))];
const arc = (x, y, r, a0, a1) => { const p = P(x, y, r, a0), q = P(x, y, r, a1); return `M${f(p[0])} ${f(p[1])}A${f(r)} ${f(r)} 0 ${a1 - a0 > 180 ? 1 : 0} 1 ${f(q[0])} ${f(q[1])}`; };
const tick = (x, y, r0, r1, a, w, c) => { const p = P(x, y, r0, a), q = P(x, y, r1, a); return `<line x1="${f(p[0])}" y1="${f(p[1])}" x2="${f(q[0])}" y2="${f(q[1])}" stroke="${c}" stroke-width="${w}"/>`; };
const T = (s, x, y, z, o = {}) => `<text x="${f(x)}" y="${f(y)}" font-family="${o.font || 'Barlow Semi Condensed'}" font-weight="${o.w || 600}" font-size="${z}" fill="${o.c || INK}" fill-opacity="${o.op ?? 1}" text-anchor="middle" letter-spacing="${o.ls || 0}"${o.rot ? ` transform="rotate(${f(o.rot)} ${f(x)} ${f(y)})"` : ''}>${s}</text>`;
// Applied numerals: a soft cast shadow to the lower right, as the real raised ones (reference 01).
const N = (s, x, y, z, o = {}) => `<g filter="url(#lift)">${T(s, x, y + z * 0.35, z, o)}</g>`;
const KM=process.env.UNIT==='kmh', TOP=KM?550:360, STEP=KM?50:30, MINOR=KM?10:6;
const spA = v => -131 + 262 * v / TOP, rvA = k => -135 + 270 * k / 10;
// A tapered baton with a centre ridge, a 2 px dark edge and a shadow. w0 at the hub end, w1 at the tip.
function hand(x, y, len, tail, a, w0, w1) {
  const pts = [[-w0 * 0.35, tail], [w0 * 0.35, tail], [w0 / 2, 0], [w1 / 2, -len + w1], [0, -len], [-w1 / 2, -len + w1], [-w0 / 2, 0]].map(p => p.map(f).join(',')).join(' ');
  return `<g transform="translate(${f(x)} ${f(y)}) rotate(${f(a)})" filter="url(#drop)"><polygon points="${pts}" fill="#000" stroke="#000" stroke-width="4" stroke-linejoin="round"/><polygon points="${pts}" fill="#E1E2E3"/><polygon points="0,${f(-len)} ${f(w1 / 2)},${f(-len + w1)} ${f(w0 / 2)},0 0,0" fill="#B9BCC0"/></g>`;
}
function wheel(x, y, r, z, rot) {
  if (DIR) return sprite(r > 15 ? 'wheel24' : 'wheel18', x, y, rot);
  let d = ''; const h = 360 / z;
  for (let i = 0; i < z; i++) { const a = rot + i * h; d += [P(x, y, r - 2, a - h * .32), P(x, y, r + 2.5, a - h * .18), P(x, y, r + 2.5, a + h * .18), P(x, y, r - 2, a + h * .32)].map((q, k) => `${i + k ? 'L' : 'M'}${f(q[0])} ${f(q[1])}`).join(''); }
  let s = `<g filter="url(#lift)"><path fill-rule="evenodd" d="${d}Z M${f(x - r * .74)} ${f(y)}a${f(r * .74)} ${f(r * .74)} 0 1 0 ${f(r * 1.48)} 0a${f(r * .74)} ${f(r * .74)} 0 1 0 ${f(-r * 1.48)} 0Z" fill="url(#steel)"/>`;
  for (let k = 0; k < 4; k++) s += tick(x, y, 0, r * .78, rot + 45 + 90 * k, 3.2, '#7D838A');
  return s + `<circle cx="${f(x)}" cy="${f(y)}" r="${f(r * .34)}" fill="#8A7440"/><circle cx="${f(x)}" cy="${f(y)}" r="${f(r * .25)}" fill="url(#ruby)"/></g>`;
}
const dot = (x, y, r, a, c) => { const p = P(x, y, r, a); return `<circle cx="${f(p[0])}" cy="${f(p[1])}" r="1.15" fill="${c}"/>`; };
const pump = (x, y) => `<path d="M${f(x - 5)} ${f(y + 6)}v-12h7v12zM${f(x - 3.4)} ${f(y - 3.6)}h3.8M${f(x + 2)} ${f(y - 3)}l3 2.4v6.2q0 1.6-1.4 1.6t-1.6-1.6" fill="none" stroke="${INK}" stroke-width="1.3"/>`;
const boostIcon = (x, y) => `<path d="M${f(x + 1)} ${f(y - 5)}a5 5 0 1 0 5 5v-5h3" fill="none" stroke="${INK}" stroke-width="1.3"/><circle cx="${f(x + 1)}" cy="${f(y)}" r="1.5" fill="${INK}"/>`;
const coolant = (x, y, oil) => oil ? `<path d="M${f(x - 7)} ${f(y - 2)}l3 4h6l5-5M${f(x - 3)} ${f(y - 1)}h5v-3" fill="none" stroke="${INK}" stroke-width="1.2"/>` : `<path d="M${f(x)} ${f(y - 6)}v7M${f(x)} ${f(y - 5)}h3M${f(x)} ${f(y - 2.5)}h3M${f(x - 7)} ${f(y + 3)}q2.3-2 4.6 0t4.6 0t4.6 0" fill="none" stroke="${INK}" stroke-width="1.2"/>`;
let nArc = 0;
const SPILL = { sapphire: ['#2A4CFF', '#1430E0'], emerald: ['#24FF60', '#14C840'], diamond: ['#DCEBFF', '#8FA8C8'], amethyst: ['#A030FF', '#7A18E0'] }[process.env.JEWEL] || ['#FF2A24', '#E0141C'];
// A bearing ruby as reference 02 shows it: a smooth dark stone, its pivot hole dark to the lower left and a hard
// glint to the upper right, a thin black shadow ring, no facets. `lit` 0..1 lights it from inside.
const rubyAt = (x, y, r, lit = 0, mag = 0) => { if (process.env.PRINTS) return ''; if ((process.env.JEWEL || 'ruby') !== 'ruby') mag = 0; const id = `rb${nArc++}`, mix = (a, b) => a.map((v, i) => Math.round(v + (b[i] - v) * lit)).join(',');
  const rim = mix(mag ? [70, 0, 40] : [46, 0, 12], [170, 0, 20]), mid = mix(mag ? [205, 8, 118] : [150, 10, 38], [255, 34, 40]), core = mix(mag ? [150, 0, 80] : [96, 4, 24], [255, 120, 96]);
  const J = { sapphire: c => `rgb(${c.split(',').reverse().join(',')})`, emerald: c => { const [a, b, d] = c.split(',').map(Number); return `rgb(${b},${Math.round(a * .8)},${d})`; } , amber: c => { const [r, g, b] = c.split(',').map(Number); return `rgb(${r},${Math.round(r * .55 + g * .3)},${Math.round(g * .6)})`; }, amethyst: c => { const [r, g, b] = c.split(',').map(Number); return `rgb(${Math.round(r * .62)},${g},${Math.round(r * .95)})`; } , diamond: c => { const [r, g, b] = c.split(',').map(Number), v = Math.round(48 + .81 * (r * .8 + g * .2)); return `rgb(${Math.round(v * .86)},${Math.round(v * .94)},${v})`; } }[process.env.JEWEL]; const hue = t => J && !mag ? t.replace(/rgb\(([\d,]+)\)/g, (_, c) => J(c)) : t;
  return hue((lit > .02 ? `<circle cx="${f(x)}" cy="${f(y)}" r="${f(r * 3.4)}" fill="url(#spill)" opacity="${f(lit * .9)}" style="mix-blend-mode:screen"/>` : '') +
    `<defs><radialGradient id="${id}" cx=".46" cy=".5" r=".56"><stop offset="0" stop-color="rgb(${core})"/><stop offset=".34" stop-color="rgb(${core})"/><stop offset=".62" stop-color="rgb(${mid})"/><stop offset=".86" stop-color="rgb(${rim})"/><stop offset="1" stop-color="rgb(${mix([14, 0, 4], [90, 0, 10])})"/></radialGradient></defs>` +
    `<circle cx="${f(x)}" cy="${f(y)}" r="${f(r * 1.16)}" fill="#050405"/><circle cx="${f(x)}" cy="${f(y)}" r="${f(r)}" fill="url(#${id})"/>` +
    `<circle cx="${f(x - r * .12)}" cy="${f(y + r * .10)}" r="${f(r * .27)}" fill="rgb(${mix([8, 0, 3], [255, 200, 180])})"/><ellipse cx="${f(x + r * .14)}" cy="${f(y - r * .10)}" rx="${f(r * .29)}" ry="${f(r * .235)}" transform="rotate(38 ${f(x + r * .14)} ${f(y - r * .10)})" fill="#FFF" fill-opacity="${lit > .5 ? 1 : .92}"/>`); };
// Heat-tempered steel: the colours a blued hand passes through, straw to bronze to purple to blue.
const TEMPER = [[0, '196,170,112', 0], [.20, '206,166,86', .50], [.42, '176,98,44', .78], [.60, '116,50,118', .88], [.74, '66,58,168', .94], [.88, '36,92,204', 1], [1, '64,140,236', 1]];
const revIndex = st => { const k = Math.min(st.rpm / 1000, 10), a = rvA(k), u = k / st.shiftK, c = st.limiter || u >= 1 ? '255,70,50' : '236,240,245';
  return `<path d="${arc(CX, CY, R * .592, a - 6.5, a + 6.5)}" stroke="#050506" stroke-width="7" stroke-linecap="round" fill="none"/><path d="${arc(CX, CY, R * .592, a - 6.5, a + 6.5)}" stroke="rgb(${c})" stroke-width="4" stroke-linecap="round" fill="none"/>`; };
const temperLayer = (st, k, blend) => { const R1 = R * .572, R0 = R * .474, box = 260, stop = st.shiftK * 27, top = Math.min(st.rpm / 1000, 10) * 27;
  const g = (st.limiter ? [[0, '150,10,12', .9], [.6, '215,20,16', 1], [1, '255,44,28', 1]] : TEMPER).map(([u, c, o]) => `rgba(${c},${(o * k).toFixed(3)}) ${f(u * stop)}deg`).join(',');
  const m = `radial-gradient(circle,transparent ${f(R0 - .6)}px,#000 ${f(R0 + .6)}px,#000 ${f(R1 - .6)}px,transparent ${f(R1 + .6)}px),conic-gradient(from -135deg,#000 ${f(Math.max(0, top - .4))}deg,transparent ${f(top + .2)}deg)`;
  return `<foreignObject x="${CX - box / 2}" y="${CY - box / 2}" width="${box}" height="${box}" style="mix-blend-mode:${blend}"><div xmlns="http://www.w3.org/1999/xhtml" style="width:${box}px;height:${box}px;background:conic-gradient(from -135deg,${g},rgba(${st.limiter ? '255,44,28' : '64,140,236'},${k}) 270deg,transparent 270.1deg);-webkit-mask:${m};-webkit-mask-composite:source-in;mask:${m};mask-composite:intersect"></div></foreignObject>`; };
// Numeral metrics (Barlow Semi Condensed SemiBold), so a figure is placed by its own box and not by its centre.
const ADV = {"0": 0.509, "1": 0.313, "2": 0.488, "3": 0.478, "4": 0.522, "5": 0.478, "6": 0.479, "7": 0.44, "8": 0.484, "9": 0.48}, CAP = 0.71;
const wide = (t, z) => [...String(t)].reduce((a, c) => a + ADV[c] * z, 0);
// An upright figure on a dial whose nearest edge stands at `r0` along its own ray: the same gap to its tick all the way round.
const clear = (t, x, y, r0, a, z) => { const sx = Math.abs(Math.sin(rad(a))), cy = Math.abs(Math.cos(rad(a))), hw = wide(t, z) / 2, hh = CAP * z / 2, d = Math.min(sx > 1e-3 ? hw / sx : 1e9, cy > 1e-3 ? hh / cy : 1e9); return P(x, y, r0 + d, a); };
// Raised white lettering that follows its ring.
const onRing = (t, x, y, r, a, z, o = {}) => { const id = `c${nArc++}`, up = o.up ?? false, rr = up ? r - CAP * z / 2 : r + CAP * z / 2, p = P(x, y, rr, a + (up ? -60 : 60)), q = P(x, y, rr, a + (up ? 60 : -60)); return `<path id="${id}" d="M${f(p[0])} ${f(p[1])}A${f(rr)} ${f(rr)} 0 0 ${up ? 1 : 0} ${f(q[0])} ${f(q[1])}" fill="none"/><g${o.flat ? '' : ' filter="url(#lift)"'}><text font-family="Barlow Semi Condensed" font-weight="700" font-size="${z}" letter-spacing="${o.ls ?? .3}" fill="${o.c || INK}" text-anchor="middle"><textPath href="#${id}" startOffset="50%">${t}</textPath></text></g>`; };
// The test car's brand is Porsche (ordinal 3667), as on every dash; LOGO=tjx shows the custom name.
const BRAND = process.env.LOGO || 'porsche', LOGO = BRAND === 'tjx' ? null : fs.readFileSync(`${FONTS}/../logos/${BRAND}_dial.png`), lw = LOGO ? LOGO.readUInt32BE(16) : 1, lh = LOGO ? LOGO.readUInt32BE(20) : 1, BOX = {"porsche": [29, 29, 995, 99], "ferrari": [29, 29, 995, 247], "lamborghini": [29, 29, 995, 261], "mclaren": [29, 29, 995, 108], "bmw": [31, 31, 993, 993], "mercedes_amg": [29, 29, 995, 130], "nissan": [29, 29, 995, 838], "toyota": [29, 553, 995, 729], "koenigsegg": [29, 29, 995, 275], "pagani": [29, 29, 995, 156], "aston_martin": [29, 29, 995, 422], "bugatti": [31, 31, 993, 505]}[BRAND] || [0, 0, lw, lh];
// The current car's badge in a square zone, centred, its own proportions kept.
// v2: the rule of draw.rs (WORDMARK_ASPECT = 4.0, on the whole file, not the content box). Toyota is cropped to its lettering (rows 553..728), so it is always a wordmark here.
const WORD_ONLY = new Set(['toyota']);
const BADGE = LOGO && !WORD_ONLY.has(BRAND) && lw / Math.max(lh, 1) < 4;
const logo = (x, y, zw, zh) => { if (!LOGO) return T('TJX', x + 1.5, y + 4.8, 14, { font: 'Saira Condensed', w: 700, ls: 3, c: '#DCDCDC' }); const [a, b, c, d] = BOX, w = c - a, h = d - b, k = Math.min(zw / w, zh / h); return `<svg x="${f(x - w * k / 2)}" y="${f(y - h * k / 2)}" width="${f(w * k)}" height="${f(h * k)}" viewBox="${a} ${b} ${w} ${h}"><image href="data:image/png;base64,${LOGO.toString('base64')}" width="${lw}" height="${lh}" opacity=".84"/></svg>`; };
// Engraved text on a circle (dark cut, a light lower edge), centred on `a`.
const engraved = (t, x, y, r, a, z, up = true) => { const id = `e${nArc++}`, d = up ? arc(x, y, r, a - 60, a + 60) : (() => { const p = P(x, y, r, a + 60), q = P(x, y, r, a - 60); return `M${f(p[0])} ${f(p[1])}A${f(r)} ${f(r)} 0 0 0 ${f(q[0])} ${f(q[1])}`; })();
  const tx = (c, o, dy) => `<text transform="translate(0 ${dy})" font-family="Barlow Semi Condensed" font-weight="600" font-size="${z}" letter-spacing="2" fill="${c}" fill-opacity="${o}" text-anchor="middle"><textPath href="#${id}" startOffset="50%">${t}</textPath></text>`;
  return `<path id="${id}" d="${d}" fill="none"/>` + tx('#050506', .9, -1) + tx('#FFF', .28, 1) + tx('#E4E6E8', .95, 0); };
function state(st) { if (KM) st = { ...st, mph: st.mph * 1.609344 }; nArc = 0;
  let s = `<defs><filter id="lift" x="-30%" y="-30%" width="170%" height="170%"><feDropShadow dx=".8" dy="1.1" stdDeviation="0" flood-color="#6E7278" flood-opacity="1"/><feDropShadow dx="1.6" dy="2.6" stdDeviation="1.2" flood-color="#000" flood-opacity="0.85"/></filter><filter id="drop" filterUnits="userSpaceOnUse" x="-400" y="-400" width="800" height="800"><feDropShadow dx="3" dy="5" stdDeviation="2.2" flood-color="#000" flood-opacity="0.75"/></filter><filter id="halo" filterUnits="userSpaceOnUse" x="1700" y="1540" width="440" height="440"><feGaussianBlur stdDeviation="5"/></filter><filter id="tip" filterUnits="userSpaceOnUse" x="1700" y="1540" width="440" height="440"><feGaussianBlur stdDeviation="2"/></filter><filter id="drop2" x="-20%" y="-20%" width="150%" height="150%"><feDropShadow dx="2" dy="3.5" stdDeviation="1.8" flood-color="#000" flood-opacity="0.8"/></filter><radialGradient id="spill"><stop offset="0" stop-color="${SPILL[0]}" stop-opacity=".85"/><stop offset=".35" stop-color="${SPILL[1]}" stop-opacity=".38"/><stop offset="1" stop-color="${SPILL[1]}" stop-opacity="0"/></radialGradient><radialGradient id="ruby" cx=".38" cy=".32" r=".75"><stop offset="0" stop-color="#F08AA6"/><stop offset=".4" stop-color="#B4204C"/><stop offset="1" stop-color="#3A0816"/></radialGradient><linearGradient id="steel" x1="0" y1="0" x2="1" y2="1"><stop offset="0" stop-color="#A9AFB6"/><stop offset="1" stop-color="#4A4F55"/></linearGradient></defs>`;
  // Centre movement: the jewels where the real ones sit (0.28 R at 12, 0.34 at 3, 0.27 at 6).
  for (const [r, a, d] of [[.282, 0, 1], [.335, 85, -1], [.267, 180, 1]]) { const [x, y] = P(CX, CY, R * r, a); s += wheel(x, y, 20, 24, d * st.rot); }
  if (DIR && fs.existsSync(`${DIR}brackets_k1.png`)) s += sprite('brackets', CX, CY, 0);
  // Speed: numerals 0.865 R on the sunk black ring, ticks on the grey ring 0.705-0.77 R.
  for (let v = 0; v <= TOP; v += MINOR) s += tick(CX, CY, R * (v % STEP ? .725 : .705), R * (v % STEP ? .750 : .762), spA(v), v % STEP ? 1.8 : 4, v % STEP ? MIN : INK);
  for (let v = 0; v <= TOP; v += STEP) s += N(v, ...clear(v, CX, CY, R * .786, spA(v), 22.5), 22.5);
  s += `<g transform="translate(${P(CX, CY, R * .875, spA(TOP * .039)).map(f)}) rotate(${f(spA(TOP * .039) + 180)})">${T(KM ? 'KM/H' : 'MPH', 0, 4, 11.5, { w: 700 })}</g>`;
  s += temperLayer(st, .92, 'color') + temperLayer(st, .16, 'screen'); // the rev ring heat-colours behind the hand
  // Revs on the raised satin ring: white figures, only the 10 red (reference 02).
  for (let k = 0; k <= 10; k++) s += N(k, ...P(CX, CY, R * .522, rvA(k)), 18, { c: k === 10 ? '#FF3A30' : INK, w: 700 });
  s += onRing('TOURS MINUTE X1000', CX, CY, R * .520, 180, 8, { ls: .2 });
  // The red line on the polished inner bezel (0.478 R), from the shift point to the 10. Its halo follows only the lit part.
  { const r = R * .478, a0 = rvA(st.shiftK), a1 = rvA(st.limK), k = st.rpm / 1000 / st.shiftK, lit = k >= 1 ? 1 : k >= .95 ? .8 : k >= .88 ? .62 : k >= .8 ? .45 : .3;
    const held = st.limiter ? a1 - 28 / r * 180 / Math.PI : a1, path = (x, y, w, c, o, e = '') => `<path d="${arc(CX, CY, r, x, y)}" stroke="${c}" stroke-width="${w}" stroke-opacity="${o}" fill="none"${e}/>`;
    const end = rvA(10); s += path(a0 - .8, end, 6.4, '#050506', 1) + path(a0, end, 4.2, '#A81016', 1); // one clean arc to the 10, as on reference 02
    if (lit > .4) s += path(a0, Math.max(a0, held), 12, '#FF3A2E', .55 * lit, ' filter="url(#halo)"');
    s += path(a0, st.limiter ? Math.max(a0, held) : end, 4.2, lit === 1 ? '#FF3A30' : '#E0262C', lit > .4 ? lit : 0);
    if (st.limiter) s += path(held - .6, a1 + .6, 7.4, '#101114', 1) + (st.on ? path(held, a1, 6, '#FFF', 1) : ''); } // the tip is dark steel between flashes: no red changes
  { const u = st.rpm / 1000 / st.shiftK, on = t => Math.min(1, Math.max(0, (u - t) / .02)); // the rubies light one by one into the shift
    for (const [rr, a, t, z] of [[.282, 0, .80, 7.8], [.335, 85, .86, 7.8], [.267, 180, .92, 7.8], [.342, 275, .97, 7.8]]) s += rubyAt(...P(CX, CY, R * rr, a), z, on(t)); s += rubyAt(...P(CX, CY, R * .644, 0), 6.6, on(.98), 1); }
  // Window: gear left, speed centred, unit under it.
  s += (BADGE ? logo(CX + 76, CY + 138, 50, 34) : logo(CX, CY + 165.5, 96, 13)) + T(st.gear, CX - 76, CY + 146, 27, { font: 'Saira Condensed', w: 700, c: st.rpm / 1000 >= st.shiftK ? '#FF4A3A' : '#FFF' });
  const v = String(Math.round(st.mph)); s += `<text x="${CX}" y="${CY + 155}" font-family="Saira Condensed" font-weight="700" font-size="45" text-anchor="middle"><tspan fill="#FFF" fill-opacity=".5">${'0'.repeat(3 - v.length)}</tspan><tspan fill="#FFF">${v}</tspan></text>` + T(KM ? 'km/h' : 'mph', BADGE ? CX : CX + 76, CY + (BADGE ? 171 : 142), BADGE ? 13 : 15, { c: LAB });
  s += DIR ? sprite('hand_rpm', CX, CY, rvA(st.rpm / 1000)) + sprite('hand_speed', CX, CY, spA(st.mph)) + sprite('hub_cap', CX, CY, 0) : hand(CX, CY, R * .575, R * .14, rvA(st.rpm / 1000), 11, 7) + hand(CX, CY, R * .80, R * .13, spA(st.mph), 12, 7);
  if (!DIR) s += `<circle cx="${CX}" cy="${CY}" r="14" fill="url(#steel)" stroke="#111" stroke-width="1.5"/><circle cx="${CX}" cy="${CY}" r="8" fill="#B9BEC4" stroke="#3A3F45" stroke-width="1.5"/><circle cx="${CX}" cy="${CY}" r="3.4" fill="#26292D"/>`;
  // Left pod.
  const S = [[-64.5, -33.8], [60.4, -36.9], [3, 71.7]].map(p => [L.x + p[0], L.y + p[1]]), q = 57;
  // 1/250, CRAFTED and BY TJX are cut into the plate, 99 - infinity stands on it (Blender).
  { const [x, y] = S[0]; for (const d of [1, -1]) for (let k = 0; k <= 24; k++) { const a = d > 0 ? -78 + 156 * k / 24 : 258 - 156 * k / 24, c = k >= 18 ? RED : INK; s += k % 6 ? dot(x, y, q * .87, a, c) : tick(x, y, q * .78, q * .93, a, 2.8, c); }
    for (const d of [-1, 1]) s += T('50°', x - q * .50, y + d * 12 + 4.5, 12) + T('130°', x + q * .52, y + d * 12 + 4.5, 12, { c: '#FF3A30' }) + T('90°', x + 2, y + d * q * .58 + 4.5, 12);
    s += `<rect x="${f(x - q * .86)}" y="${f(y - 2.5)}" width="${f(q * 1.72)}" height="5" rx="1.5" fill="#4A4E54"/>` + coolant(x + 1, y - 15, true) + coolant(x + 1, y + 17, false);
    s += hand(x, y, q * .82, 4, -90 + 180 * st.tF, 5, 3.4) + hand(x, y, q * .82, 4, 270 - 180 * st.tR, 5, 3.4); }
  for (const [i, lab, name, val] of [[1, ['0', '0.5', '1.0', '1.5', '2.0'], 'BOOST BAR', st.boost / 2], [2, ['0', '1/4', '1/2', '3/4', '1'], 'CARBURANT', st.fuel]]) {
    const [x, y] = S[i]; for (let k = 0; k <= 24; k++) { const a = -135 + 270 * k / 24, c = i === 2 && k < 6 ? RED : INK; s += k % 6 ? dot(x, y, q * .87, a, c) : tick(x, y, q * .78, q * .93, a, 2.8, c); }
    lab.forEach((t, k) => { const [a, b] = P(x, y, q * .56, -135 + 67.5 * k); s += T(t, a, b + 4.5, 12.5, { c: i === 2 && !k ? RED : INK }); });
    s += T(name, x, y + q * .88, 7.5, { c: INK, ls: .4 }) + (i === 2 ? pump(x, y + q * .40) : boostIcon(x - 2, y + q * .40)) + hand(x, y, q * .82, 5, -135 + 270 * val, 5, 3.4); }
  for (const [x, y] of S) s += `<circle cx="${f(x)}" cy="${f(y)}" r="5.5" fill="url(#steel)" stroke="#0A0A0B"/>`;
  // Right pod: power outside, torque on the bright inner ring.
  const pA = v => -135 + 270 * v / 1000, tA = v => -135 + 270 * v / 10;
  for (const a of [0, 90, 180, 270]) { const [x, y] = P(Q.x, Q.y, Q.r * .28, a); s += wheel(x, y, 12.5, 18, st.rot * .7); }
  for (let v = 0; v <= 1000; v += 25) s += tick(Q.x, Q.y, Q.r * .815, Q.r * (v % 100 ? .840 : .855), pA(v), v % 100 ? 1.6 : 3, v % 100 ? MIN : INK);
  for (let v = 0; v <= 1000; v += 200) { const a = pA(v); s += `<g filter="url(#lift)"><g transform="translate(${P(Q.x, Q.y, Q.r * .903, a).map(f)}) rotate(${f(Math.abs(a) > 100 ? a + 180 : a)})">${T(v, 0, CAP * 14 / 2, 14, { w: 700 })}</g></g>`; }
  for (let k = 0; k <= 20; k++) s += tick(Q.x, Q.y, Q.r * .520, Q.r * (k % 4 ? .545 : .560), tA(k / 2), k % 4 ? 1.4 : 2.6, k % 4 ? MIN : INK);
  for (let v = 0; v <= 10; v += 2) s += N(v, ...P(Q.x, Q.y, Q.r * .612, tA(v)), 14.5, { w: 700 });
  // The brake-charge scale on the steel ring, as the real one, and the torque ring's unit beside it.
  for (const a of [212, 197, 182]) s += tick(Q.x, Q.y, Q.r * .520, Q.r * .555, a, 2.4, '#2E8CFF');
  s += onRing('CHARGE', Q.x, Q.y, Q.r * .608, 200, 8, { c: '#4FB6FF', flat: 1, ls: .8 }) + onRing('NM X100', Q.x, Q.y, Q.r * .608, 158, 8);
  s += `<g transform="translate(${P(Q.x, Q.y, Q.r * .905, pA(50)).map(f)}) rotate(${f(pA(50) + 180)})">${T('HP', 0, 3.5, 10, { w: 700 })}</g>`;
  for (const a of [0, 90, 180, 270]) s += rubyAt(...P(Q.x, Q.y, Q.r * .28, a), 5.4, 0); // the right dial's four rubies, over their wheels, under its hands
  s += (DIR ? sprite('hand_power', Q.x, Q.y, pA(st.power)) + sprite('hand_torque', Q.x, Q.y, tA(st.torque / 100)) : hand(Q.x, Q.y, Q.r * .82, 16, pA(st.power), 7, 4.5)) + `<circle cx="${Q.x}" cy="${Q.y}" r="9" fill="url(#steel)" stroke="#111"/><circle cx="${Q.x}" cy="${Q.y}" r="4" fill="#26292D"/>`;
  return s;
}
const b = { shiftK: 8.6, limK: 9.4, rot: 0 };
const states = process.env.FRAMES ? JSON.parse(fs.readFileSync(process.env.FRAMES, 'utf8')) : {
  '01_rest': { ...b, gear: 'N', mph: 0, rpm: 850, power: 30, torque: 60, fuel: .78, boost: 0, tF: .15, tR: .12 },
  '02_mid_cruise': { ...b, gear: '4', mph: 80, rpm: 4200, power: 260, torque: 340, fuel: .62, boost: .6, tF: .45, tR: .58, rot: 22 },
  '03_build_up': { ...b, gear: '4', mph: 127, rpm: 7750, power: 760, torque: 590, fuel: .58, boost: 1.6, tF: .55, tR: .66, rot: 34 },
  '04_shift': { ...b, gear: '4', mph: 147, rpm: 8650, power: 900, torque: 600, fuel: .56, boost: 1.75, tF: .58, tR: .7, rot: 38 },
  '05_limiter': { ...b, gear: '5', mph: 163, rpm: 9400, power: 940, torque: 610, fuel: .55, boost: 1.8, tF: .6, tR: .74, rot: 41, limiter: true, on: true },
  '05b_limiter_off': { ...b, gear: '5', mph: 163, rpm: 9400, power: 940, torque: 610, fuel: .55, boost: 1.8, tF: .6, tR: .74, rot: 41, limiter: true, on: false },
};
const b64 = p => fs.readFileSync(p).toString('base64'), face = (n, w, p) => `@font-face{font-family:'${n}';font-weight:${w};src:url(data:font/ttf;base64,${b64(FONTS + p)})}`;
const css = `<style>${face('Barlow Semi Condensed', '500 700', '/barlow-semi-condensed/BarlowSemiCondensed-SemiBold.ttf')}${face('Saira Condensed', '600 700', '/saira-condensed/SairaCondensed-Bold.ttf')}</style>`;
const plate = PLATE ? `<image href="data:image/png;base64,${b64(PLATE)}" x="1200" y="1515" width="1440" height="560"/>` : '';
for (const [id, st] of Object.entries(states)) fs.writeFileSync(`${OUT}/${id}.svg`, `<svg xmlns="http://www.w3.org/2000/svg" ${process.env.FRAMES ? 'width="1440" height="560" viewBox="1200 1515 1440 560"' : 'width="3840" height="2160" viewBox="0 0 3840 2160"'}>${css}<rect width="3840" height="2160"/>${plate}${state(st)}</svg>`);
console.log('ok', Object.keys(states).length);
