// Gt3RsApogee board v10 generator: the newest GT3 RS you can get with the Manthey Kit = the 992.1 GT3 RS (RESEARCH
// section 12; TJX 2026-12-15 "the one you can get with a mantai kit thats the dash i want"). Analogue rev counter with
// the Racing Yellow numeral ring (TJX photo 12) between two angled 7-inch screens: left the car page (the RS's
// aerodynamics page, made a tyre page) and fuel, right the G-Force page and power. Base: board v8.3 (R0 pass).
// v10.4 (orch-supercar R0 v10.3, 1 item): the speedometer pointer ends at DR+1 with a butt cap, so its ink stays inside
// the screen glass at every angle (glass top 220 px above the dial centre); majors 13 px, longer than the minors.
// v10.3 (orch-supercar R0 v10.2, 4 items): no live red before stage 3, a degree sign on each tyre figure, the pointer,
// majors and numerals clear of each other, gear and ring "10" given room.
// v10.2 (orch-supercar R0 v10.1, 8 items): LCD km/h clear of the digits, straight window top below a smaller hub and
// tail, stage 2 with its own look, left-screen layout without collisions, upright Titillium Black script (shipped faces
// only: 600/700/900), lap/fuel hide rules. Writes OUT/<state>.svg and OUT/mask_<state>.svg (each text item in its own
// colour, for glyph-tight glance zones). Scratch tool on D: (not repo code). node gen_v10_4.mjs OUTDIR
import fs from 'node:fs';
const OUT = process.argv[2];
const CX = 1920, CY = 1800;
// The game's GT3 RS (ordinal 3781): limit 9,000 (K4), shift 0.97 = 8,730 (REV-LIMITER-SPEC 5.2), scale 0-10 (K3).
const LIM = 9000, SHIFT = 8730, TOP = 10000;
const ST1 = 0.75 * SHIFT, ST2 = 0.85 * SHIFT, ST3 = 0.93 * SHIFT;
const SWEEP0 = 1250;
const WIN = 38;   // the window's straight top edge below the hub (hub r22, tail 22: 16 px clear, R0 item 6)
const phi = rpm => 24 * (Math.min(Math.max(rpm, 0), TOP) / 1000 - 5);   // 992.1 RS face: 5 at 12 o'clock, 24° per 1,000
const f = n => n.toFixed(1);
const P = (r, d, cx = CX, cy = CY) => { const a = d * Math.PI / 180; return [cx + r * Math.sin(a), cy - r * Math.cos(a)]; };
const arc = (r, d0, d1, cx = CX, cy = CY) => { const [x0, y0] = P(r, d0, cx, cy), [x1, y1] = P(r, d1, cx, cy); return `M${f(x0)} ${f(y0)}A${r} ${r} 0 ${(d1 - d0) > 180 ? 1 : 0} 1 ${f(x1)} ${f(y1)}`; };
const seg = (r0, r1, d, cx = CX, cy = CY) => { const [a, b] = P(r0, d, cx, cy), [c, e] = P(r1, d, cx, cy); return `M${f(a)} ${f(b)}L${f(c)} ${f(e)}`; };
const ann = (r0, r1) => `M${CX - r1} ${CY}a${r1} ${r1} 0 1 0 ${2 * r1} 0a${r1} ${r1} 0 1 0 ${-2 * r1} 0ZM${CX - r0} ${CY}a${r0} ${r0} 0 1 1 ${2 * r0} 0a${r0} ${r0} 0 1 1 ${-2 * r0} 0Z`;
const TW = 'Titillium Web';
const T = (txt, size, col, x, y, o = {}) =>
  `<text${o.id ? ` data-id="${o.id}"` : ''} x="${f(x)}" y="${f(y)}" font-family="${TW}" font-weight="${o.w || 600}" font-size="${size}" fill="${col}" text-anchor="${o.anchor || 'middle'}" dominant-baseline="central"${o.italic ? ' font-style="italic"' : ''}${o.stroke ? ` stroke="${o.stroke}" stroke-width="${o.sw || 2}" stroke-linejoin="round"` : ''}>${txt}</text>`;
const C = {
  ink: '#F4F3F1', live: '#E6E7EA', print: '#777A7F', dim: '#4E5156', rim: '#3A3C41', rimW: '#4E5156',
  yel: '#F2D31B', mustard: '#8C7A17', yelPrint: '#C9A93A', yelHot: '#FFF3CF', amber: '#FF8A3C',
  lcdUnit: '#8A8D92', red: '#C0213A', shiftRed: '#FF3B4E', redOff: '#2A0810', green: '#3FD58A', blue: '#4F8CFF', navy: '#060912',
};
const DEFS = `<defs>
<radialGradient id="hub" cx="0.38" cy="0.32" r="0.75"><stop offset="0" stop-color="#76797E"/><stop offset="0.45" stop-color="#4A4D52"/><stop offset="1" stop-color="#1E2023"/></radialGradient>
<linearGradient id="bezel" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#2E3034"/><stop offset="0.45" stop-color="#0C0D0F"/><stop offset="1" stop-color="#1C1D20"/></linearGradient>
<linearGradient id="pillar" x1="0" y1="0" x2="1" y2="0"><stop offset="0" stop-color="#0A0B0D"/><stop offset="0.5" stop-color="#111215"/><stop offset="1" stop-color="#0A0B0D"/></linearGradient>
<radialGradient id="ground" cx="0.5" cy="0.45" r="0.7"><stop offset="0" stop-color="#0B1322"/><stop offset="1" stop-color="#04070D"/></radialGradient>
<clipPath id="face"><circle cx="${CX}" cy="${CY}" r="148"/></clipPath></defs>`;

// --- housing: the pillar the rev counter stands on, and the two screen glasses (drawn flat, skewed by the group) ---
const SCR = { L: [760, 1600], R: [2240, 3080] }, SY0 = 1572, SY1 = 2028;
const pillar = () => `<rect x="1636" y="1556" width="568" height="500" rx="8" fill="url(#pillar)" stroke="#1B1C20" stroke-width="2"/>`;
const screen = k => { const [x0, x1] = SCR[k]; return `<rect x="${x0}" y="${SY0}" width="${x1 - x0}" height="${SY1 - SY0}" rx="10" fill="url(#ground)" stroke="#2A2E36" stroke-width="2"/>`; };

// --- the analogue rev counter, Racing Yellow numeral ring ---
// The rev limiter is built into the counter's own yellow tick track (board v8.3, Lead · Design pass): the track lights
// from stage 1 (0.75 × shift), its lit ticks grow long from stage 2 (0.85), turns amber from stage 3 (0.93), and everything goes white-hot at the shift; the
// shift→limit sector is dim red from stage 3, red with an ink core at the shift (S5: the core lifts toward ink), long
// white-hot ticks on the limiter's on phase and red-dark on the off phase. Nothing else changes on the limiter.
function dial(s) {
  const cue = s.rpm >= SHIFT || s.limiter;
  let g = `<path d="${ann(252, 268)}" fill="url(#bezel)" fill-rule="evenodd"/>`;
  g += `<circle cx="${CX}" cy="${CY}" r="267" fill="none" stroke="#3E4146" stroke-width="1.5"/><circle cx="${CX}" cy="${CY}" r="251" fill="#030303"/>`;
  // the Racing Yellow ring: mustard at rest (static cap 0.20), lit RS yellow from 1,250 rpm to the revs (departure D11)
  const R = 180, W = 60;
  g += `<circle cx="${CX}" cy="${CY}" r="${R}" fill="none" stroke="${C.mustard}" stroke-width="${W}"/>`;
  if (s.rpm > SWEEP0) g += `<path d="${arc(R, phi(SWEEP0), phi(Math.min(s.rpm, LIM)))}" fill="none" stroke="${C.yel}" stroke-width="${W}"/>`;
  for (let k = 0; k <= 10; k++) {
    const [x, y] = P(R, phi(k * 1000));
    g += T(k, k === 10 ? 44 : 58, '#000', x, y, { w: 900, stroke: '#000', sw: 2.5, id: `num${k}` });
    if (k < 10) { const [hx, hy] = P(R, phi(k * 1000 + 500)); g += `<circle cx="${f(hx)}" cy="${f(hy)}" r="5" fill="#000"/>`; }
  }
  g += `<circle cx="${CX}" cy="${CY}" r="148" fill="#020202"/>`;
  // tick track outside the ring
  let print = '', lit = '', lit2 = '', hot = '', sector = '', redPrint = '', maj = '', majLit = '';
  for (let rpm = 0; rpm <= TOP; rpm += 100) {
    const d = phi(rpm);
    if (rpm % 1000 === 0) { if (s.rpm >= rpm && s.rpm > SWEEP0) majLit += seg(214, 250, d); else maj += seg(214, 250, d); continue; }
    const r0 = rpm % 500 === 0 ? 222 : 230;
    if (rpm > LIM) { redPrint += seg(r0, 248, d); continue; }
    if (rpm > SHIFT) { sector += seg(226, 248, d); continue; }
    if (rpm >= ST1 && rpm <= s.rpm) { if (rpm >= ST3) hot += seg(218, 248, d); else if (rpm >= ST2) lit2 += seg(218, 248, d); else lit += seg(226, 248, d); }
    else print += seg(r0, 248, d);
  }
  g += `<path d="${arc(249, phi(LIM), phi(TOP))}" stroke="${C.red}" stroke-opacity="0.55" stroke-width="6" fill="none"/>`;
  g += `<path d="${redPrint}" stroke="${C.red}" stroke-opacity="0.55" stroke-width="3"/>`;
  g += `<path d="${print}" stroke="${C.yelPrint}" stroke-opacity="0.42" stroke-width="3"/>`;
  if (lit) g += `<path d="${lit}" stroke="${cue ? C.yelHot : C.yel}" stroke-width="4"/>`;
  // stage 2 (0.85 × shift): the lit ticks grow long; the sector stays print red until stage 3 (RL4, RL18)
  if (lit2) g += `<path d="${lit2}" stroke="${cue ? C.yelHot : C.yel}" stroke-width="4.6"/>`;
  if (hot) g += `<path d="${hot}" stroke="${cue ? C.yelHot : C.amber}" stroke-width="4.2"/>`;
  if (s.limiter && !s.off) g += `<path d="${sector.replace(/M/g, 'M')}" stroke="${C.yelHot}" stroke-width="7"/><path d="${arc(212, phi(SHIFT), phi(LIM))}" stroke="${C.yelHot}" stroke-width="6" fill="none"/>`;
  else if (s.limiter) g += `<path d="${sector}" stroke="${C.redOff}" stroke-width="5"/>`;
  else if (s.rpm >= SHIFT) g += `<path d="${sector}" stroke="${C.shiftRed}" stroke-width="7"/><path d="${sector}" stroke="#FFE2E5" stroke-width="2.4"/>`;
  else if (s.rpm >= ST3) g += `<path d="${sector}" stroke="${C.red}" stroke-opacity="0.8" stroke-width="4"/>`;
  else g += `<path d="${sector}" stroke="${C.red}" stroke-opacity="0.45" stroke-width="3"/>`;
  g += `<path d="${maj}" stroke="#74777C" stroke-width="11"/><path d="${majLit}" stroke="#ECEDEF" stroke-width="11"/>`;
  g += `<path d="${seg(253, 267, 0)}" stroke="${cue ? C.yelHot : C.yelPrint}" stroke-opacity="${cue ? 1 : 0.5}" stroke-width="7"/>`;
  g += T('1/min × 1000', 34, C.print, CX, CY + 228, { w: 900, id: 'rpmUnit' });
  // face: the GT3 RS wordmark in upright Titillium Web Black, both solid (D12) and the digital window
  g += T('GT3', 56, C.print, CX - 50, CY - 76, { w: 900, id: 'scriptGT3' }) + T('RS', 56, C.print, CX + 62, CY - 76, { w: 900, id: 'scriptRS' });
  g += `<g clip-path="url(#face)"><rect x="${CX - 150}" y="${CY + WIN}" width="300" height="${150 - WIN}" fill="${C.navy}"/><rect x="${CX - 150}" y="${CY + WIN}" width="300" height="2" fill="#1A2034"/></g>`;
  // the window (straight top edge, as ref 02): speed over km/h on the left, the gear right of it where the real car
  // stacks PRND; the gear turns RS yellow at the cue and a short bar lights under it (RL20; departures D18, D19)
  g += T(s.speed, 60, C.live, CX - 30, CY + 64, { w: 600, id: 'speed' }) + T('km/h', 32, C.lcdUnit, CX - 30, CY + 112, { w: 900, id: 'kmh' });
  g += T(s.gear, 96, cue ? '#FFE45C' : C.ink, CX + 66, CY + 74, { w: 700, id: 'gear' });
  if (cue) g += `<rect x="${CX + 51}" y="${CY + 113}" width="30" height="6" rx="2" fill="${C.yel}"/>`;
  // needle (white, as TJX's close-up) and the hub
  const d = phi(s.rpm), [tx, ty] = P(246, d), [bx, by] = P(-22, d), [l1x, l1y] = P(7, d - 90), [l2x, l2y] = P(7, d + 90);
  g += `<path d="M${f(bx + l1x - CX)} ${f(by + l1y - CY)}L${f(tx)} ${f(ty)}L${f(bx + l2x - CX)} ${f(by + l2y - CY)}Z" fill="${C.ink}"/>`;
  g += `<circle cx="${CX}" cy="${CY}" r="22" fill="#0B0B0C"/><circle cx="${CX}" cy="${CY}" r="19" fill="url(#hub)"/>`;
  return g;
}

// --- screen pages: one big round dial per screen, as the real 992.1 RS draws them (ref 02, TJX close-up) ---
// left: the speedometer with the RS's "Aerodynamics" page inside it, made a tyre page (the game sends no aero
// setting, D13), fuel under it; right: the G-Force page, total g and lap time under it.
const DR = 218, LC = [1180, 1792], RC = [2660, 1792];
const psi = v => -135 + 270 * Math.min(Math.max(v, 0), 350) / 350;
function speedo(s) {
  const [cx, cy] = LC;
  let minor = '', major = '', nums = '';
  for (let v = 0; v <= 350; v += 10) {
    if (v % 50 === 0) { major += seg(DR - 13, DR, psi(v), cx, cy); const [x, y] = P(DR - 62, psi(v), cx, cy); nums += T(v, 44, C.print, x, y, { w: 900, id: `spd${v}` }); }
    else minor += seg(DR - 12, DR, psi(v), cx, cy);
  }
  let o = `<path d="${minor}" stroke="${C.yelPrint}" stroke-opacity="0.42" stroke-width="3"/><path d="${major}" stroke="#74777C" stroke-width="7"/>${nums}`;
  // the scale's unit inside the dial, under the car, between 0 and 350 (as a real speedometer; R0 item 7)
  o += T('km/h', 36, C.print, cx, cy + 122, { w: 900, id: 'spdKmh' });
  // the car, top-down, with its four tyre temperatures; each figure carries a degree sign, the bands and RESEARCH 12.1 give °C (a
  // "Tyres °C" label over the car read as a scale row, and on the car it fell under 2.5:1; R0 v10.2 item 3). The packet's unit is unverified (telemetry.rs: Forza has sent
  // Fahrenheit): code converts F→C, (t − 32) × 5/9, pending check C on the real game; the bands are in °C.
  o += `<path d="M${cx - 18} ${cy - 52}Q${cx} ${cy - 62} ${cx + 18} ${cy - 52}L${cx + 23} ${cy + 54}Q${cx} ${cy + 68} ${cx - 23} ${cy + 54}Z" fill="none" stroke="${C.print}" stroke-width="3"/>`;
  const tc = t => t >= 110 ? C.shiftRed : t >= 100 ? C.amber : t >= 75 ? C.green : C.blue;
  [[-1, -1, 0], [1, -1, 1], [-1, 1, 2], [1, 1, 3]].forEach(([sx, sy, i]) => {
    const x = cx + sx * 34, y = cy + (sy < 0 ? -34 : 50);
    o += `<rect x="${x - 6}" y="${y - 15}" width="12" height="30" rx="3" fill="${tc(s.tyre[i])}"/>` + T(`${s.tyre[i]}°`, 30, C.ink, cx + sx * 46, y, { w: 700, anchor: sx < 0 ? 'end' : 'start', id: `tyre${i}` });
  });
  // fuel, alone on the row under the dial (where the real page has its trip lines). Hidden while the game holds fuel
  // at 1 (free roam, fuel ≥ 0.995: nothing to read and a static block on OLED)
  if (s.fuel < 0.995) o += T('Fuel', 44, C.print, cx - 14, cy + 190, { w: 900, anchor: 'end', id: 'lblFuel' }) + T(`${Math.round(s.fuel * 100)} %`, 52, s.fuel < 0.15 ? '#FFC24A' : C.ink, cx + 6, cy + 190, { w: 700, anchor: 'start', id: 'fuelval' });
  // the speed pointer: a short yellow pointer over the tick band (r 202–219, butt ends; the band is r 205–218), clear of
  // the numerals inside and of the screen glass's edge outside (ref 02; R0 v10.2 item 4, R0 v10.3 item 1)
  const d = psi(s.speed), [ax, ay] = P(DR - 16, d, cx, cy), [bx, by] = P(DR + 1, d, cx, cy);
  o += `<path d="M${f(ax)} ${f(ay)}L${f(bx)} ${f(by)}" stroke="${C.yel}" stroke-width="10" stroke-linecap="butt"/>`;
  return o;
}
function gDial(s) {
  const [cx, cy] = RC;
  let o = '';
  [70, 140].forEach(rr => { o += `<circle cx="${cx}" cy="${cy}" r="${rr}" fill="none" stroke="#2E3034" stroke-width="2"/>`; });
  o += `<path d="M${cx - 170} ${cy}H${cx + 170}M${cx} ${cy - 150}V${cy + 150}" stroke="#2E3034" stroke-width="2"/>`;
  const [gx, gy] = s.g;
  o += T('G-Force', 46, C.print, cx, cy - 188, { w: 900, id: 'lblG' }) + T('1 g', 46, C.print, cx + 116, cy - 124, { w: 900, anchor: 'start', id: 'ring1g' });
  o += `<circle cx="${f(cx + gx * 140)}" cy="${f(cy - gy * 140)}" r="15" fill="${C.yel}"/>`;
  // lap: the running lap time; with no lap running (free roam, menus) a "No lap" in print grey
  o += T(`${Math.hypot(gx, gy).toFixed(1)} g`, 44, C.ink, cx - 96, cy + 186, { w: 700, id: 'totalg' })
    + (s.lap ? T(s.lap, 44, C.ink, cx + 96, cy + 186, { w: 700, id: 'lap' }) : T('No lap', 44, C.print, cx + 96, cy + 186, { w: 900, id: 'lapNone' }));
  return o;
}
const S = {
  '01_idle': { thr: 0, brk: 0, rpm: 900, gear: 'N', speed: 0, tyre: [41, 41, 39, 40], fuel: 0.82, g: [0, 0], power: 4, lap: null },
  '02_mid_cruise': { thr: 0.45, brk: 0, rpm: 5200, gear: '4', speed: 118, tyre: [82, 84, 88, 90], fuel: 0.64, g: [0.3, 0.2], power: 210, lap: '0:48.2' },
  '03a_stage1': { thr: 1, brk: 0, rpm: 6800, gear: '5', speed: 132, tyre: [88, 90, 94, 96], fuel: 0.63, g: [0.1, 0.5], power: 320, lap: '0:59.8' },
  '03b_stage2': { thr: 1, brk: 0, rpm: 7700, gear: '5', speed: 141, tyre: [90, 92, 96, 98], fuel: 0.63, g: [0.1, 0.5], power: 360, lap: '1:01.4' },
  '03_build_up': { thr: 1, brk: 0, rpm: 8350, gear: '5', speed: 148, tyre: [91, 93, 97, 99], fuel: 0.63, g: [0.1, 0.45], power: 380, lap: '1:02.7' },
  '04_shift': { thr: 1, brk: 0, rpm: 8760, gear: '5', speed: 152, tyre: [92, 94, 98, 101], fuel: 0.63, g: [0.05, 0.45], power: 386, lap: '1:03.9' },
  '05_limiter': { thr: 1, brk: 0, rpm: 9000, gear: '5', speed: 154, limiter: true, tyre: [92, 94, 99, 102], fuel: 0.63, g: [0, 0.3], power: 380, lap: '1:04.4' },
  '05b_limiter_off': { thr: 1, brk: 0, rpm: 9000, gear: '5', speed: 154, limiter: true, off: true, tyre: [92, 94, 99, 102], fuel: 0.63, g: [0, 0.3], power: 380, lap: '1:04.5' },
  '06_drift_braking': { thr: 0.2, brk: 0.75, rpm: 7100, gear: '3', speed: 74, tyre: [98, 112, 104, 118], fuel: 0.12, g: [-0.9, -0.8], power: 120, lap: '1:21.5' },
};
fs.mkdirSync(OUT, { recursive: true });
// mask: only the tagged text items, each in its own colour (R = 6 × (index + 1), G = 255), same transforms and clip
const IDS = [];
function mask(svg) {
  const keep = svg.match(/<g [^>]*>|<\/g>|<text data-id="[^"]*"[^>]*>[^<]*<\/text>/g) || [];
  const body = keep.map(t => {
    const m = t.match(/^<text data-id="([^"]*)"/); if (!m) return t;
    let i = IDS.indexOf(m[1]); if (i < 0) { IDS.push(m[1]); i = IDS.length - 1; }
    const col = `rgb(${6 * (i + 1)},255,0)`;
    return t.replace(/ fill="[^"]*"/, ` fill="${col}"`).replace(/ stroke="[^"]*"/, ` stroke="${col}"`);
  }).join('');
  return `<svg xmlns="http://www.w3.org/2000/svg" width="3840" height="2160" viewBox="0 0 3840 2160"><rect width="3840" height="2160" fill="#000"/>${DEFS}${body}</svg>`;
}
for (const [k, s] of Object.entries(S)) {
  const left = screen('L') + speedo(s);
  const right = screen('R') + gDial(s);
  const svg = `<svg xmlns="http://www.w3.org/2000/svg" width="3840" height="2160" viewBox="0 0 3840 2160"><rect width="3840" height="2160" fill="#000"/>${DEFS}`
    + `<g transform="translate(1600 0) skewY(-3.3) translate(-1600 0)">${left}</g><g transform="translate(2240 0) skewY(3.3) translate(-2240 0)">${right}</g>`
    + pillar() + dial(s) + '</svg>';
  fs.writeFileSync(`${OUT}/${k}.svg`, svg);
  fs.writeFileSync(`${OUT}/mask_${k}.svg`, mask(svg));
}
fs.writeFileSync(`${OUT}/mask_ids.json`, JSON.stringify(IDS));
console.log('ok', IDS.length);
