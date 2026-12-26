// BugattiTourbillon board v3.0a: the dash's own figures (PRINTS=1), laid over the hardware from the film's scene. From v2.9d (the real racks and levers, tyre icons, the badge slot), from v2.9c and v2.9b: the prints at the radii traced on reference 02 (MEASURED.md), composited on the
// Blender plate at 1:1. Usage: node gen29b.mjs OUT FONTS PLATE.png   (without a plate: prints alone on black)
import fs from 'node:fs';
const [, , OUT, FONTS, PLATE] = process.argv;
const KEY = process.env.KEY || 0; // the light key: 0 at rest, 1 and 2 for a car leaning on its tyres to either side
const DIR = PLATE ? PLATE.replace(/[^\/\\]+$/, '') : null, SP = {};
// Each sprite's side in local px (art.rs); its file holds 2 px to one, the bridges 1.
const SIDE = { wheel_centre: 64, wheel_hub: 72, wheel_right: 54, arm_left: 296, arm_right: 296, hub_cap: 34, hand_rpm: 254, hand_speed: 366, hand_power: 262, hand_torque: 180, hand_sub: 98 };
// The small dials' hands end 47.7 px from their pivot on the car (reference 02); their sprite was rendered to 42.6.
const LONG = { hand_sub: 1.12 };
function sprite(n, x, y, a, lift = 1, k = 1) { if (process.env.PRINTS || !fs.existsSync(`${DIR}${n}_k${KEY}.png`)) return ''; const b = SP[n] ??= fs.readFileSync(`${DIR}${n}_k${KEY}.png`), w = (SIDE[n] ?? b.readUInt32BE(16)) * k, h = w * (LONG[n] ?? 1); return `<g${lift ? ' filter="url(#drop2)"' : ''}><image href="data:image/png;base64,${b.toString('base64')}" x="${f(x - w / 2)}" y="${f(y - h / 2)}" width="${w}" height="${h}"${h === w ? '' : ' preserveAspectRatio="none"'} transform="rotate(${f(a)} ${f(x)} ${f(y)})"/></g>`; }
const R = 210, CX = 1920, CY = 1759, OPENING = .699 * 210, L = { x: 1570, y: 1899, r: 140 }, Q = { x: 2270, y: 1899, r: 135 };
const INK = '#E1E2E3', MIN = '#B3B4B6', LAB = '#C4C6C9', RED = '#E0262C', AHEAD = '#B3B4B6', LINE = '#BBBCBD';
const f = n => n.toFixed(1), rad = d => d * Math.PI / 180;
const P = (x, y, r, a) => [x + r * Math.sin(rad(a)), y - r * Math.cos(rad(a))];
const arc = (x, y, r, a0, a1) => { const p = P(x, y, r, a0), q = P(x, y, r, a1); return `M${f(p[0])} ${f(p[1])}A${f(r)} ${f(r)} 0 ${a1 - a0 > 180 ? 1 : 0} 1 ${f(q[0])} ${f(q[1])}`; };
const tick = (x, y, r0, r1, a, w, c) => { const p = P(x, y, r0, a), q = P(x, y, r1, a); return `<line x1="${f(p[0])}" y1="${f(p[1])}" x2="${f(q[0])}" y2="${f(q[1])}" stroke="${c}" stroke-width="${w}"/>`; };
const T = (s, x, y, z, o = {}) => `<text x="${f(x)}" y="${f(y)}" font-family="${o.font || 'Barlow Semi Condensed'}" font-weight="${o.w || 600}" font-size="${z}" fill="${o.c || INK}" fill-opacity="${o.op ?? 1}" text-anchor="middle" letter-spacing="${o.ls || 0}"${o.rot ? ` transform="rotate(${f(o.rot)} ${f(x)} ${f(y)})"` : ''}>${s}</text>`;
// Applied numerals: a soft cast shadow to the lower right, as the real raised ones (reference 01).
const N = (s, x, y, z, o = {}) => `<g filter="url(#lift)">${T(s, x, y + z * 0.35, z, o)}</g>`;
const KM=process.env.UNIT==='kmh', TOP=KM?550:360, STEP=KM?50:30, MINOR=10;
const spA = v => -135 + 270 * v / TOP, rvA = k => -135 + 270 * k / 10;
// A side wheel's turn when its hand stands `hand` degrees from rest, by the teeth in mesh (train.rs).
const sideDeg = (hand, arbor, side) => 180 / side - hand * arbor / side;
// The hub's soft shadow on its hands, then the hub (draw.rs HUB_SHADOW).
const hubCap = (x, y, r = 13.8, tone = 1) => { if (process.env.PRINTS) return ''; const id = `hs${nArc++}`, k = r / 13.8; return `<defs><radialGradient id="${id}"><stop offset="0" stop-opacity=".75"/><stop offset=".66" stop-opacity=".75"/><stop offset="1" stop-opacity="0"/></radialGradient></defs><circle cx="${f(x)}" cy="${f(y + 2.2 * k)}" r="${f(19 * k)}" fill="url(#${id})"/><g style="filter:brightness(${(tone ** (1 / 2.4)).toFixed(3)})">` + sprite('hub_cap', x, y, 0, 0, k) + '</g>'; };
// A side wheel turns high above the long arms: a soft shade under all of it, then its teeth's own shadow (draw.rs WHEEL_SHADE; orch-hypercar and Lead · Design, 2026-12-22).
const SHADE = process.env.SHADE ? process.env.SHADE.split(',').map(Number) : [.65, 28, 38];
const wheelShadow = (x, y, a) => { if (process.env.PRINTS) return ''; const id = `ws${nArc++}`, [o, r0, r1] = SHADE; return `<defs><radialGradient id="${id}"><stop offset="${(r0 / r1).toFixed(3)}" stop-opacity="${o}"/><stop offset="1" stop-opacity="0"/></radialGradient></defs><circle cx="${f(x + 1.4)}" cy="${f(y + 2.4)}" r="${r1}" fill="url(#${id})"/><g style="filter:brightness(0)">` + [[1.4, 2.4, .5], [2.8, 4.8, .4]].map(([dx, dy, k]) => `<g opacity="${k}">${sprite('wheel_centre', x + dx, y + dy, a, 0)}</g>`).join('') + '</g>'; };
// The metal over the wheels (cross, brackets or cocks, bezel), cut from the plate's own render, and its shadow on them.
const bridge = (n, x, y, open) => { if (!DIR || !fs.existsSync(`${DIR}${n}_k${KEY}.png`)) return ''; const id = `br${nArc++}`;
  return `<clipPath id="${id}"><circle cx="${f(x)}" cy="${f(y)}" r="${f(open)}"/></clipPath><g clip-path="url(#${id})" style="filter:brightness(0)">` + [[1.4, 2.4, .5], [2.8, 4.8, .4]].map(([a, b, o]) => `<g opacity="${o}">${sprite(n, x + a, y + b, 0, 0)}</g>`).join('') + '</g>' + sprite(n, x, y, 0, 0); };
const dot = (x, y, r, a, c) => { const p = P(x, y, r, a); return `<circle cx="${f(p[0])}" cy="${f(p[1])}" r="1.15" fill="${c}"/>`; };
const tyre = (x, y, t) => `<circle cx="${f(x - 9.8)}" cy="${f(y)}" r="4.6" fill="none" stroke="${INK}" stroke-width="2.4"/><circle cx="${f(x - 9.8)}" cy="${f(y)}" r="1.1" fill="${INK}"/>` + T(t, x + 8, y + 4.2, 12, { w: 700 });
const pump = (x, y) => `<path d="M${f(x - 5)} ${f(y + 6)}v-12h7v12zM${f(x - 3.4)} ${f(y - 3.6)}h3.8M${f(x + 2)} ${f(y - 3)}l3 2.4v6.2q0 1.6-1.4 1.6t-1.6-1.6" fill="none" stroke="${INK}" stroke-width="1.3"/>`;
const boostIcon = (x, y) => `<path d="M${f(x + 1)} ${f(y - 5)}a5 5 0 1 0 5 5v-5h3" fill="none" stroke="${INK}" stroke-width="1.3"/><circle cx="${f(x + 1)}" cy="${f(y)}" r="1.5" fill="${INK}"/>`;
const coolant = (x, y, oil) => oil ? `<path d="M${f(x - 7)} ${f(y - 2)}l3 4h6l5-5M${f(x - 3)} ${f(y - 1)}h5v-3" fill="none" stroke="${INK}" stroke-width="1.2"/>` : `<path d="M${f(x)} ${f(y - 6)}v7M${f(x)} ${f(y - 5)}h3M${f(x)} ${f(y - 2.5)}h3M${f(x - 7)} ${f(y + 3)}q2.3-2 4.6 0t4.6 0t4.6 0" fill="none" stroke="${INK}" stroke-width="1.2"/>`;
let nArc = 0;
const SPILL = { sapphire: ['#2A4CFF', '#1430E0'], emerald: ['#24FF60', '#14C840'], diamond: ['#DCEBFF', '#8FA8C8'], amethyst: ['#A030FF', '#7A18E0'] }[process.env.JEWEL] || ['#FF2A24', '#E0141C'];
// Light falls through a stone unevenly: crimson at the left and the upper right, nearly black at the lower right (reference 02).
const shade = (x, y, r, k) => k <= 0 ? '' : `<foreignObject x="${f(x - r)}" y="${f(y - r)}" width="${f(2 * r)}" height="${f(2 * r)}"><div xmlns="http://www.w3.org/1999/xhtml" style="width:100%;height:100%;border-radius:50%;background:conic-gradient(${[[0, .39], [42, .06], [88, .36], [150, .66], [205, .42], [258, 0], [288, 0], [360, .39]].map(([a, v]) => `rgba(10,0,4,${(v * k).toFixed(3)}) ${a}deg`).join(',')})"></div></foreignObject>`;
// A bearing ruby as reference 02 shows it: a smooth dark stone, its pivot hole dark to the lower left and a hard
// glint to the upper right, a thin black shadow ring, no facets. `lit` 0..1 lights it from inside.
const rubyAt = (x, y, r, lit = 0, mag = 0) => { if (process.env.PRINTS) return ''; if ((process.env.JEWEL || 'ruby') !== 'ruby') mag = 0; const id = `rb${nArc++}`, mix = (a, b) => a.map((v, i) => Math.round(v + (b[i] - v) * lit)).join(',');
  const rim = mix(mag ? [84, 0, 48] : [74, 0, 22], [170, 0, 20]), mid = mix(mag ? [226, 14, 134] : [206, 24, 70], [255, 34, 40]), core = mix(mag ? [128, 0, 70] : [104, 4, 30], [255, 120, 96]);
  const J = { sapphire: c => `rgb(${c.split(',').reverse().join(',')})`, emerald: c => { const [a, b, d] = c.split(',').map(Number); return `rgb(${b},${Math.round(a * .8)},${d})`; } , amber: c => { const [r, g, b] = c.split(',').map(Number); return `rgb(${r},${Math.round(r * .55 + g * .3)},${Math.round(g * .6)})`; }, amethyst: c => { const [r, g, b] = c.split(',').map(Number); return `rgb(${Math.round(r * .62)},${g},${Math.round(r * .95)})`; } , diamond: c => { const [r, g, b] = c.split(',').map(Number), v = Math.round(48 + .81 * (r * .8 + g * .2)); return `rgb(${Math.round(v * .86)},${Math.round(v * .94)},${v})`; } }[process.env.JEWEL]; const hue = t => J && !mag ? t.replace(/rgb\(([\d,]+)\)/g, (_, c) => J(c)) : t;
  return hue((lit > .02 ? `<circle cx="${f(x)}" cy="${f(y)}" r="${f(r * 3.4)}" fill="url(#spill)" opacity="${f(lit * .9)}" style="mix-blend-mode:screen"/>` : '') +
    `<defs><radialGradient id="${id}" cx=".46" cy=".5" r=".56"><stop offset="0" stop-color="rgb(${core})"/><stop offset=".34" stop-color="rgb(${core})"/><stop offset=".62" stop-color="rgb(${mid})"/><stop offset=".86" stop-color="rgb(${rim})"/><stop offset="1" stop-color="rgb(${mix([14, 0, 4], [90, 0, 10])})"/></radialGradient></defs>` +
    `<circle cx="${f(x)}" cy="${f(y)}" r="${f(r * 1.11)}" fill="#050405"/><circle cx="${f(x)}" cy="${f(y)}" r="${f(r)}" fill="url(#${id})"/>` + shade(x, y, r, 1 - lit) +
    `<circle cx="${f(x - r * .12)}" cy="${f(y + r * .10)}" r="${f(r * .27)}" fill="rgb(${mix([8, 0, 3], [255, 200, 180])})"/><ellipse cx="${f(x + r * .14)}" cy="${f(y - r * .10)}" rx="${f(r * (mag ? .235 : .29))}" ry="${f(r * (mag ? .18 : .235))}" transform="rotate(38 ${f(x + r * .14)} ${f(y - r * .10)})" fill="#FFF" fill-opacity="${lit > .5 ? 1 : .86}"/>`); };
// Heat-tempered steel: the colours a blued hand passes through, straw to bronze to purple to blue.
const TEMPER = [[0, '196,170,112', 0], [.20, '206,166,86', .50], [.42, '176,98,44', .78], [.60, '116,50,118', .88], [.74, '66,58,168', .94], [.88, '36,92,204', 1], [1, '64,140,236', 1]];
const revIndex = st => { const k = Math.min(st.rpm / 1000, 10), a = rvA(k), u = k / st.shiftK, c = st.limiter || u >= 1 ? '255,70,50' : '236,240,245';
  return `<path d="${arc(CX, CY, R * .592, a - 6.5, a + 6.5)}" stroke="#050506" stroke-width="7" stroke-linecap="round" fill="none"/><path d="${arc(CX, CY, R * .592, a - 6.5, a + 6.5)}" stroke="rgb(${c})" stroke-width="4" stroke-linecap="round" fill="none"/>`; };
// The plate's four screwed tabs again, clipped to their own outline (half width .0445 R, from .489 R): the heat runs under them.
const tabsOver = () => { if (!PLATE) return ''; const w = .0445 * R, box = a => `M${[[-w, .489 * R], [w, .489 * R], [w, .572 * R + 1], [-w, .572 * R + 1]].map(([x, r]) => { const [px, py] = P(CX, CY, r, a), [sx, sy] = P(0, 0, x, a + 90); return `${f(px + sx)} ${f(py + sy)}`; }).join('L')}Z`;
  return `<clipPath id="tabs"><path d="${[45, 135, 225, 315].map(box).join('')}"/></clipPath><g clip-path="url(#tabs)">${plate}</g>`; };
const temperLayer = (st, k, blend) => { const R1 = R * .572, R0 = R * .489, box = 260, stop = st.shiftK * 27, top = Math.min(st.rpm / 1000, 10) * 27;
  const g = (st.limiter ? [[0, '150,10,12', .9], [.6, '215,20,16', 1], [1, '255,44,28', 1]] : TEMPER).map(([u, c, o]) => `rgba(${c},${(o * k).toFixed(3)}) ${f(u * stop)}deg`).join(',');
  const m = `radial-gradient(circle,transparent ${f(R0 - .6)}px,#000 ${f(R0 + .6)}px,#000 ${f(R1 - .6)}px,transparent ${f(R1 + .6)}px),conic-gradient(from -135deg,#000 ${f(Math.max(0, top - .4))}deg,transparent ${f(top + .2)}deg)`;
  return `<foreignObject x="${CX - box / 2}" y="${CY - box / 2}" width="${box}" height="${box}" style="mix-blend-mode:${blend}"><div xmlns="http://www.w3.org/1999/xhtml" style="width:${box}px;height:${box}px;background:conic-gradient(from -135deg,${g},rgba(${st.limiter ? '255,44,28' : '64,140,236'},${k}) 270deg,transparent 270.1deg);-webkit-mask:${m};-webkit-mask-composite:source-in;mask:${m};mask-composite:intersect"></div></foreignObject>`; };
// A small dial's legend on its ring's lower half, tops to the centre (reference 02: 6.2 px caps, 37 px wide).
const onArc = (t, x, y, r, z, ls) => { const id = `c${nArc++}`, rr = r + .7 * z / 2, p = P(x, y, rr, 240), q = P(x, y, rr, 120); return `<g filter="url(#lift)"><path id="${id}" d="M${f(p[0])} ${f(p[1])}A${f(rr)} ${f(rr)} 0 0 0 ${f(q[0])} ${f(q[1])}" fill="none"/><text font-family="Barlow Condensed" font-weight="600" font-size="${z}" letter-spacing="${ls}" fill="${INK}" text-anchor="middle"><textPath href="#${id}" startOffset="50%">${t}</textPath></text></g>`; };
// Numeral metrics (Barlow Semi Condensed SemiBold), so a figure is placed by its own box and not by its centre.
const ADV = {"0": 0.509, "1": 0.313, "2": 0.488, "3": 0.478, "4": 0.522, "5": 0.478, "6": 0.479, "7": 0.44, "8": 0.484, "9": 0.48}, CAP = 0.71;
const wide = (t, z) => [...String(t)].reduce((a, c) => a + ADV[c] * z, 0);
// An upright figure on a dial whose nearest edge stands at `r0` along its own ray: the same gap to its tick all the way round.
const clear = (t, x, y, r0, a, z) => { const sx = Math.abs(Math.sin(rad(a))), cy = Math.abs(Math.cos(rad(a))), hw = wide(t, z) / 2, hh = CAP * z / 2, d = Math.min(sx > 1e-3 ? hw / sx : 1e9, cy > 1e-3 ? hh / cy : 1e9); return P(x, y, r0 + d, a); };
// Raised white lettering that follows its ring.
const onRing = (t, x, y, r, a, z, o = {}) => { const id = `c${nArc++}`, up = o.up ?? false, rr = up ? r - CAP * z / 2 : r + CAP * z / 2, p = P(x, y, rr, a + (up ? -60 : 60)), q = P(x, y, rr, a + (up ? 60 : -60)); return `<path id="${id}" d="M${f(p[0])} ${f(p[1])}A${f(rr)} ${f(rr)} 0 0 ${up ? 1 : 0} ${f(q[0])} ${f(q[1])}" fill="none"/><g${o.flat ? '' : ' filter="url(#lift)"'}><text font-family="Barlow Semi Condensed" font-weight="700" font-size="${z}" letter-spacing="${o.ls ?? .3}" fill="${o.c || INK}" text-anchor="middle"><textPath href="#${id}" startOffset="50%">${t}</textPath></text></g>`; };

// The test car's brand is Porsche (ordinal 3667), as on every dash; LOGO=tjx shows the custom name.
const BRAND = process.env.LOGO || 'porsche', LOGO = BRAND === 'tjx' ? null : fs.readFileSync(`${FONTS}/../logos/${BRAND}_dial.png`), lw = LOGO ? LOGO.readUInt32BE(16) : 1, lh = LOGO ? LOGO.readUInt32BE(20) : 1, BOX = {'porsche': [29, 29, 995, 99], 'bugatti': [31, 31, 993, 505], 'toyota': [29, 29, 995, 729]}[BRAND] || [0, 0, lw, lh];
// The current car's badge in a square zone, centred, its own proportions kept.
const BADGE = LOGO && (BOX[2] - BOX[0]) / (BOX[3] - BOX[1]) < 3.8;
const logo = (x, y, zw, zh) => { if (!LOGO) return T('TJX', x + 1.5, y + 4.8, 14, { font: 'Saira Condensed', w: 700, ls: 3, c: '#DCDCDC' }); const [a, b, c, d] = BOX, w = c - a, h = d - b, k = Math.min(zw / w, zh / h); return `<svg x="${f(x - w * k / 2)}" y="${f(y - h * k / 2)}" width="${f(w * k)}" height="${f(h * k)}" viewBox="${a} ${b} ${w} ${h}"><image href="data:image/png;base64,${LOGO.toString('base64')}" width="${lw}" height="${lh}" opacity=".84"/></svg>`; };
// Engraved text on a circle (dark cut, a light lower edge), centred on `a`.
const engraved = (t, x, y, r, a, z, up = true) => { const id = `e${nArc++}`, d = up ? arc(x, y, r, a - 60, a + 60) : (() => { const p = P(x, y, r, a + 60), q = P(x, y, r, a - 60); return `M${f(p[0])} ${f(p[1])}A${f(r)} ${f(r)} 0 0 0 ${f(q[0])} ${f(q[1])}`; })();
  const tx = (c, o, dy) => `<text transform="translate(0 ${dy})" font-family="Barlow Semi Condensed" font-weight="600" font-size="${z}" letter-spacing="2" fill="${c}" fill-opacity="${o}" text-anchor="middle"><textPath href="#${id}" startOffset="50%">${t}</textPath></text>`;
  return `<path id="${id}" d="${d}" fill="none"/>` + tx('#050506', .9, -1) + tx('#FFF', .28, 1) + tx('#E4E6E8', .95, 0); };
function state(st) { if (KM) st = { ...st, mph: st.mph * 1.609344 }; nArc = 0;
  // The two centre hands a little brighter (1.12), so their white stands 4.5:1 or more off every arm of the cross on all three light keys.
  let s = `<defs><filter id="lit" filterUnits="userSpaceOnUse" x="0" y="0" width="3840" height="2160" color-interpolation-filters="linearRGB"><feComponentTransfer><feFuncR type="linear" slope="1.12"/><feFuncG type="linear" slope="1.12"/><feFuncB type="linear" slope="1.12"/></feComponentTransfer></filter><filter id="lift" x="-30%" y="-30%" width="170%" height="170%"><feDropShadow dx=".8" dy="1.1" stdDeviation="0" flood-color="#6E7278" flood-opacity="1"/><feDropShadow dx="1.6" dy="2.6" stdDeviation="1.2" flood-color="#000" flood-opacity="0.85"/></filter><filter id="drop" filterUnits="userSpaceOnUse" x="-400" y="-400" width="800" height="800"><feDropShadow dx="3" dy="5" stdDeviation="2.2" flood-color="#000" flood-opacity="0.75"/></filter><filter id="halo" filterUnits="userSpaceOnUse" x="1700" y="1540" width="440" height="440"><feGaussianBlur stdDeviation="5"/></filter><filter id="tip" filterUnits="userSpaceOnUse" x="1700" y="1540" width="440" height="440"><feGaussianBlur stdDeviation="2"/></filter><filter id="drop2" x="-20%" y="-20%" width="150%" height="150%"><feDropShadow dx="2" dy="3.5" stdDeviation="1.8" flood-color="#000" flood-opacity="0.8"/></filter><radialGradient id="spill"><stop offset="0" stop-color="${SPILL[0]}" stop-opacity=".85"/><stop offset=".35" stop-color="${SPILL[1]}" stop-opacity=".38"/><stop offset="1" stop-color="${SPILL[1]}" stop-opacity="0"/></radialGradient><radialGradient id="ruby" cx=".38" cy=".32" r=".75"><stop offset="0" stop-color="#F08AA6"/><stop offset=".4" stop-color="#B4204C"/><stop offset="1" stop-color="#3A0816"/></radialGradient><linearGradient id="steel" x1="0" y1="0" x2="1" y2="1"><stop offset="0" stop-color="#A9AFB6"/><stop offset="1" stop-color="#4A4F55"/></linearGradient></defs>`;
  // Centre movement (reference 02): in the upper window the revs' two wheels, in the lower one the speed's (train.rs).
  const axis = CY - 1.35, revs = rvA(st.rpm / 1000) + 135, spd = spA(st.mph) + 135;
  // The two long arms (train.rs): deepest, seen in the dial's opening, each swinging a 6.3th of its hand from the pose it was traced in.
  s += `<clipPath id="opening"><circle cx="${CX}" cy="${CY}" r="${f(OPENING)}"/></clipPath><g clip-path="url(#opening)">${sprite('arm_left', CX - 160, CY - 50, -spd / 6.3, 0)}${sprite('arm_right', CX + 155, CY - 50, (43.2 - revs) / 6.3, 0)}${wheelShadow(...P(CX, CY, R * .279, 0), sideDeg(revs, 32, 30))}${wheelShadow(...P(CX, CY, R * .266, 180), sideDeg(spd, 32, 30))}</g>`;
  for (const [r, a, hand, top, id] of [[.279, 0, revs, axis - 38.4, 'up'], [.266, 180, spd, axis, 'down']]) s += `<clipPath id="arbor_${id}"><rect x="${f(CX - 19)}" y="${f(top)}" width="38" height="38.4"/></clipPath><g clip-path="url(#arbor_${id})">${sprite('wheel_hub', CX, axis, hand, 0)}</g>` + sprite('wheel_centre', ...P(CX, CY, R * r, a), sideDeg(hand, 32, 30), 0);
  s += bridge('bridge', CX, CY, OPENING);
  // Speed: numerals 0.865 R on the sunk black ring, ticks on the grey ring 0.705-0.77 R.
  for (let v = 0; v <= TOP; v += MINOR) s += tick(CX, CY, R * (v % STEP ? .725 : .705), R * (v % STEP ? .750 : .762), spA(v), v % STEP ? 1.8 : 4, v % STEP ? MIN : INK);
  for (let v = 0; v <= TOP; v += STEP) s += N(v, ...(v === 0 ? P(CX, CY, R * .86, spA(0) + 3.5) : v === TOP ? P(CX, CY, R * .86, spA(TOP) - 3.5) : clear(v, CX, CY, R * .786, spA(v), 22.5)), 22.5); // the first and the last stand 3.5 degrees inside their ticks, as on the car
  s += `<g transform="translate(${P(CX, CY, R * .875, spA(TOP * .05)).map(f)}) rotate(${f(spA(TOP * .05) + 180)})">${T(KM ? 'KM/H' : 'MPH', 0, 4, 11.5, { w: 700 })}</g>`;
  if (!process.env.PRINTS) s += temperLayer(st, .92, 'color') + temperLayer(st, st.limiter ? .05 : .16, 'screen') + tabsOver(); // the rev ring heat-colours behind the hand, under its four steel tabs
  // Revs on the raised satin ring: the figures the hand has passed bright, the others at 0.45, only the 10 red (references 01 and 07).
  for (let k = 0; k <= 10; k++) s += N(k, ...P(CX, CY, R * .522, rvA(k)), 18, { c: k === 10 ? '#FF3A30' : k * 1000 <= st.rpm ? INK : AHEAD, w: 700 });
  s += onRing('TOURS MINUTE X1000', CX, CY, R * .520, 180, 8, { ls: .2 });
  // The red line on the polished inner bezel (0.468 R), from the shift point to the 10. Its halo follows only the lit part.
  { const r = R * .468, a0 = rvA(st.shiftK), a1 = rvA(st.limK), k = st.rpm / 1000 / st.shiftK, lit = k >= 1 ? 1 : k >= .95 ? .8 : k >= .88 ? .62 : k >= .8 ? .45 : .3;
    const held = st.limiter ? a1 - 28 / r * 180 / Math.PI : a1, path = (x, y, w, c, o, e = '', q = r) => `<path d="${arc(CX, CY, q, x, y)}" stroke="${c}" stroke-width="${w}" stroke-opacity="${o}" fill="none"${e}/>`;
    const wide = k >= 1 && !st.limiter; // at the shift the line is full white and 8 px wide, 94 to 102 px out (Lead · Design, 2026-12-22: the shift has to stand out from the frame before it)
    if (!process.env.PRINTS || k >= 1) s += path(rvA(0), Math.min(rvA(st.rpm / 1000), a0 - .8), wide ? 8 : 4.2, st.limiter ? '#A81016' : wide ? '#FFF' : LINE, 1, '', wide ? 98 : r); // the white line from 0 to the hand (references 01 and 07), up to the red: red with the ring on the limiter
    const end = rvA(10); s += path(a0 - .8, end, 6.4, '#050506', 1) + path(a0, end, 4.2, '#A81016', 1); // one clean arc to the 10, as on reference 02
    if (lit > .4) s += path(a0, Math.max(a0, held), 12, '#FF3A2E', .55 * lit, ' filter="url(#halo)"');
    s += path(a0, st.limiter ? Math.max(a0, held) : end, 4.2, lit === 1 ? '#FF3A30' : '#E0262C', lit > .4 ? lit : 0);
    if (st.limiter) { const tip = (x, y, w, c) => path(x, y, w, c, 1, '', 98); // 8 px wide, in the band of the wide white line (Lead · Design, 2026-12-22)
      s += tip(held - .6, a1 + .6, 9.4, '#101114') + (st.on ? tip(held, a1, 8, '#FFF') : ''); } } // the tip is dark steel between flashes: no red changes
  { const u = st.rpm / 1000 / st.shiftK, on = t => Math.min(1, Math.max(0, (u - t) / .02)); // the rubies light one by one into the shift
    for (const [rr, a, t, z] of [[.279, 0, .80, 8], [.343, 87.7, .86, 8], [.266, 180, .92, 8], [.339, 271.2, .97, 8]]) s += rubyAt(...P(CX, CY, R * rr, a), z, on(t)); s += rubyAt(...P(CX, CY, R * .644, 0), 6.6, on(.98), 1); }
  // Window: gear left, speed centred, unit under it.
  s += (BADGE ? logo(CX + 65.5, CY + 131.5, 46, 30) : logo(CX, CY + 165.5, 96, 13)) + T(st.gear, CX - 76, CY + 146, 27, { font: 'Saira Condensed', w: 700, c: '#FFF' });
  const v = String(Math.round(st.mph)); s += `<text x="${CX}" y="${CY + 155}" font-family="Saira Condensed" font-weight="700" font-size="45" text-anchor="middle"><tspan fill="#68737F">${'0'.repeat(3 - v.length)}</tspan><tspan fill="#FFF">${v}</tspan></text>` + T(KM ? 'km/h' : 'mph', BADGE ? CX : CX + 76, CY + (BADGE ? 171 : 142), BADGE ? 13 : 15, { c: LAB });
  s += `<g filter="url(#lit)">${sprite('hand_rpm', CX, CY, rvA(st.rpm / 1000)) + sprite('hand_speed', CX, CY, spA(st.mph))}</g>` + hubCap(CX, CY);
  // Left pod.
  const S = [[-64.5, -33.8], [60.4, -36.9], [3, 71.7]].map(p => [L.x + p[0], L.y + p[1]]), q = 57;
  // 1/250, CRAFTED and BY TJX are cut into the plate, 99 - infinity stands on it (Blender).
  { const [x, y] = S[0]; for (const d of [1, -1]) for (let k = 0; k <= 24; k++) { const a = d > 0 ? -78 + 156 * k / 24 : 258 - 156 * k / 24, c = k >= 18 ? RED : INK; s += k % 6 ? dot(x, y, q * .87, a, c) : tick(x, y, q * .78, q * .93, a, 2.8, c); }
    for (const d of [-1, 1]) s += T('50°', x - q * .50, y + d * 12 + 4.8, 13.8) + T('130°', x + q * .52, y + d * 12 + 4.8, 13.8, { c: '#FF3A30' }) + T('90°', x, y + d * q * .60 + 4.8, 13.8);
    s += `<rect x="${f(x - q * .86)}" y="${f(y - 2.5)}" width="${f(q * 1.72)}" height="5" rx="1.5" fill="#4A4E54"/>` + tyre(x, y - 17, 'F') + tyre(x, y + 17, 'R');
    s += sprite('hand_sub', x, y, -78 + 156 * st.tF) + sprite('hand_sub', x, y, 258 - 156 * st.tR); }
  for (const [i, lab, name, val] of [[1, ['0', '0.5', '1.0', '1.5', '2.0'], 'BOOST BAR', st.boost / 2], [2, ['0', '1/4', '1/2', '3/4', '1'], 'CARBURANT', st.fuel]]) {
    const [x, y] = S[i]; for (let k = 0; k <= 24; k++) { const a = -135 + 270 * k / 24, c = i === 2 && k < 6 ? RED : INK; s += k % 6 ? dot(x, y, q * .87, a, c) : tick(x, y, q * .78, q * .93, a, 2.8, c); }
    lab.forEach((t, k) => { const [a, b] = P(x, y, q * .56, -135 + 67.5 * k); s += T(t, a, b + 5, 14.4, { c: i === 2 && !k ? RED : INK }); });
    s += onArc(name, x, y, q * .85, 8.9, .15) + (i === 2 ? pump(x, y + q * .40) : boostIcon(x - 2, y + q * .40)) + sprite('hand_sub', x, y, -135 + 270 * val); }
  S.forEach(([x, y], i) => { s += hubCap(x, y, i ? 7.1 : 9.6, .5); });
  // Right pod: power outside, torque on the bright inner ring.
  const pA = v => -135 + 270 * v / 1000, tA = v => -135 + 270 * v / 10;
  for (const a of [0, 90, 180, 270]) { const [x, y] = P(Q.x, Q.y, Q.r * .30, a); s += sprite('wheel_right', x, y, sideDeg(pA(st.power) + 135, 39, 52), 0); }
  s += bridge('bridge_right', Q.x, Q.y, .46 * Q.r);
  for (let v = 0; v <= 1000; v += 25) s += tick(Q.x, Q.y, Q.r * .812, Q.r * .856, pA(v), v % 200 ? 2.5 : 3.4, INK);
  for (let v = 0; v <= 1000; v += 200) { const a = pA(v); s += `<g filter="url(#lift)"><g transform="translate(${P(Q.x, Q.y, Q.r * .903, a).map(f)}) rotate(${f(Math.abs(a) > 100 ? a + 180 : a)})">${T(v === 1000 ? 1001 : v, 0, CAP * 14 / 2, 14, { w: 700 })}</g></g>`; }
  for (let k = 0; k <= 20; k++) s += tick(Q.x, Q.y, Q.r * .519, Q.r * .561, tA(k / 2), k % 4 ? 2.3 : 3, INK);
  for (let v = 0; v <= 10; v += 2) s += N(v, ...P(Q.x, Q.y, Q.r * .612, tA(v)), 14.5, { w: 700 });
  // The brake-charge scale on the steel ring, as the real one, and the torque ring's unit beside it.
  for (const a of [212, 197, 182]) s += tick(Q.x, Q.y, Q.r * .520, Q.r * .555, a, 2.4, '#2E8CFF');
  s += onRing('CHARGE', Q.x, Q.y, Q.r * .612, 197, 11, { c: '#8FD0FF', flat: 1, ls: .4 }) + onRing('NM X100', Q.x, Q.y, Q.r * .612, 158, 9, { ls: .2 });
  s += `<g transform="translate(${P(Q.x, Q.y, Q.r * .905, pA(50)).map(f)}) rotate(${f(pA(50) + 180)})">${T('HP', 0, 3.5, 10, { w: 700 })}</g>`;
  for (const a of [0, 90, 180, 270]) s += rubyAt(...P(Q.x, Q.y, Q.r * .30, a), 5.4, 0); // the right dial's four rubies, over their wheels, under its hands
  s += sprite('hand_torque', Q.x, Q.y, tA(st.torque / 100)) + sprite('hand_power', Q.x, Q.y, pA(st.power)) + hubCap(Q.x, Q.y);
  return s;
}
const b = { shiftK: 8.6, limK: 9.4 };
const states = process.env.FRAMES ? JSON.parse(fs.readFileSync(process.env.FRAMES, 'utf8')) : {
  '01_rest': { ...b, gear: 'N', mph: 0, rpm: 850, power: 30, torque: 60, fuel: .78, boost: 0, tF: .15, tR: .12 },
  '02_mid_cruise': { ...b, gear: '4', mph: 80, rpm: 4200, power: 260, torque: 340, fuel: .62, boost: .6, tF: .45, tR: .58 },
  '03_build_up': { ...b, gear: '4', mph: 127, rpm: 7750, power: 760, torque: 590, fuel: .58, boost: 1.6, tF: .55, tR: .66 },
  '04_shift': { ...b, gear: '4', mph: 147, rpm: 8650, power: 900, torque: 600, fuel: .56, boost: 1.75, tF: .58, tR: .7 },
  '05_limiter': { ...b, gear: '4', mph: 160, rpm: 9400, power: 940, torque: 610, fuel: .55, boost: 1.8, tF: .6, tR: .74, limiter: true, on: true },
  '05b_limiter_off': { ...b, gear: '4', mph: 160, rpm: 9400, power: 940, torque: 610, fuel: .55, boost: 1.8, tF: .6, tR: .74, limiter: true, on: false },
};
if (!process.env.FRAMES && +KEY) { for (const k of Object.keys(states)) delete states[k]; states['06_drift'] = { ...b, gear: '3', mph: 74, rpm: 6300, power: 560, torque: 520, fuel: .6, boost: 1.3, tF: .62, tR: .84 }; }
const b64 = p => fs.readFileSync(p).toString('base64'), face = (n, w, p) => `@font-face{font-family:'${n}';font-weight:${w};src:url(data:font/ttf;base64,${b64(FONTS + p)})}`;
const css = `<style>${face('Barlow Semi Condensed', '500 700', '/barlow-semi-condensed/BarlowSemiCondensed-SemiBold.ttf')}${face('Barlow Condensed', '500 700', '/barlow-condensed/BarlowCondensed-SemiBold.ttf')}${face('Saira Condensed', '600 700', '/saira-condensed/SairaCondensed-Bold.ttf')}</style>`;
const plate = PLATE ? `<image href="data:image/png;base64,${b64(PLATE)}" x="1200" y="1515" width="1440" height="560"/>` : '';
for (const [id, st] of Object.entries(states)) fs.writeFileSync(`${OUT}/${id}.svg`, `<svg xmlns="http://www.w3.org/2000/svg" ${process.env.FRAMES ? 'width="1440" height="560" viewBox="1200 1515 1440 560"' : 'width="3840" height="2160" viewBox="0 0 3840 2160"'}>${css}${process.env.PRINTS ? "" : `<rect width="3840" height="2160"/>`}${plate}${state(st)}</svg>`);
console.log('ok', Object.keys(states).length);
