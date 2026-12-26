// PaganiHorologerie board v3.6 (dash thread, 2026-12-16): gate round 2 item 3 (DGM1/V10): at the squint the needles only tied the
// screen figures over the silver dome; each needle now lies on its own soft shadow on the dial (the lume needle's outline grown
// 3 px, blurred at sigma 4, black at 0.8, no offset: the softbox is overhead), drawn under the blade, so the ground beside the
// needle is dark on the silver centre too.
// v3.5 (dash thread, 2026-12-16): gate round 2 and Lead · Design's R3 ruling, before code and plate v6.
// - R3 ruling 1: satin-black chapter ring (no clous) round a polished, domed silver centre; hub dome 0.17 of the dial's outer ring (80 px frame).
// - R3 ruling 2: fine diagonal fluting on the crescent, 3.54 px (lattice-locked, no beat), with an anisotropic band that moves with the key.
// - R3 ruling 3: a live lit outer dial rim, white at the top to lavender at the bottom, under 0.20 at rest.
// - R3 ruling 4: the binnacle grows a filleted lobe that carries the LIFTER button (engraved), nothing over black.
//   Plate items 1, 2 and 4 are painted over plate v5.1 here (paint_v6_preview.py): the spec plate v6 renders in Blender.
// - DGM1/OOP5: each needle carries a lit cream-white core (7 px at the root, 3 px at the tip, Y 0.86), brighter than the print (0.74)
//   and wide enough to survive the 960x540 blur gate ahead of the figures.
// - R8: the build-up arc is the print cream at 0.85 (unchanged here; the code now matches it).
// - V23: the drum lip is the window's frame: an opaque bed under the lip band, so a rolling glyph passes under it.
// - The hub lamp (code since R0, missing from the boards until now): warm at the shift, steady red on the limiter (gate round 2, RL12).
// - The cone plaque rises from 43 to 62 px above the pivot, clear of the larger hub.
// - V26: the plaque unit is not drawn below 6 px cap (1080p, thumbnails); at 4K it is unchanged.
// v3.4 (dash thread, 2026-12-16): the direction check's fixes on v3.3.
// - V6 blur gate (4.5:1 at 960x540): print ink #E8DEC8 (lighter cream); dial numerals Bold, tach 0.22 R, speed 0.15 R;
//   row labels Titillium Bold 22 px at full cream.
// - Cold reviewer: the drum's neighbours sit whole inside the window (pitch 102 px, 48 px type); the cylinder fades to
//   black over the outer 8% at each end.
// v3.3 (2026-12-16): the R1 gate's visible fixes on plate v5.1 and sprites v5.2.
// - RL18: the printed red-zone numerals and ticks stay in ink until the shift; red from the shift (family: red from stage 3).
// - DGM2: dial numerals SemiBold; screen row labels 19 px in cream at 0.8 (was 15 px, #8F8676).
// - AHP12: the unit label sits centred inside the cone plaque (71 x 20 px, 43 px above the pivot): '×1000' and 'km/h'.
// - AHP11: row values carry their unit at 20 px, so a 4-digit torque ends clear of the drum lip.
// - AHP9: TYRES and TRIP show only when the game sends them; otherwise LAT G and LONG G (verified acceleration).
// - V7: the build-up band is 9 px at 0.85 (was 5 px at 0.75), so it reads against rest at a squint.
// - OOP3: the needle is blade only; its hub is its own sprite, drawn unturned on top.
// v3.2 (2026-12-15): RL13 option (c): on the limiter the ring sector and the drum lip hold steady red; only a tip strobes.
// From board v3.1 (orch-hypercar, 2026-12-09). The hardware is the real Blender plate and sprites
// (assets/clusters/pagani_horologerie, recipe pagani_horologerie.rs); this file draws only the live layer on top.
// Answers v2 review items 1-7 and REV-LIMITER-SPEC (the limiter lives in the tach's own chapter ring and the gear drum).
import fs from 'node:fs';
const [OUT, FONTS, ASSETS] = process.argv.slice(2);
const D = 340, R = D / 2, CX = 1920, DY = 1852;
const LX = CX - 1.35 * D, RX = CX + 1.35 * D;
const SW = 1.3 * D, SH = 1.18 * D, SX = CX - SW / 2, SY = DY - R - 0.40 * D;
const ENV = [1200, 1515];                                     // plate's top-left in 4K
const TIP_ON = '#FFE8EC', TIP_OFF = '#3A1612', TIP_DEG = 11;   // tip: 11 dial degrees = 31 px of chord at R*0.955
const C = { ink: '#E8DEC8', inkDim: '#8F8676', cyan: '#3FE0FF', yel: '#FFD24A', red: '#FF2A1E', warm: '#FFE9C2' };
const rad = d => d * Math.PI / 180, f = n => n.toFixed(1);
const P = (cx, cy, r, deg) => [cx + r * Math.sin(rad(deg)), cy - r * Math.cos(rad(deg))];
const tick = (cx, cy, r0, r1, a, w, col, op = 1) => { const [x0, y0] = P(cx, cy, r0, a), [x1, y1] = P(cx, cy, r1, a); return `<line x1="${f(x0)}" y1="${f(y0)}" x2="${f(x1)}" y2="${f(y1)}" stroke="${col}" stroke-width="${w}" stroke-opacity="${op}" stroke-linecap="round"/>`; };
const T = (str, x, y, size, o = {}) => `<text x="${f(x)}" y="${f(y)}" font-family="${o.font || 'Saira Semi Condensed'}" font-weight="${o.w || 500}" font-size="${f(size)}" fill="${o.c || C.ink}" fill-opacity="${o.op ?? 1}" text-anchor="${o.a || 'middle'}" letter-spacing="${o.ls || 0}">${str}</text>`;
const arc = (cx, cy, r, a0, a1, w, col, op = 1) => { const [x0, y0] = P(cx, cy, r, a0), [x1, y1] = P(cx, cy, r, a1); return `<path d="M${f(x0)} ${f(y0)} A${f(r)} ${f(r)} 0 ${a1 - a0 > 180 ? 1 : 0} 1 ${f(x1)} ${f(y1)}" stroke="${col}" stroke-width="${w}" stroke-opacity="${op}" fill="none"/>`; };
let LAYERS = [];
const img = (file, x, y, w, h, deg = 0, top = false) => { LAYERS.push({ file, x, y, w, h, deg, top }); return ""; };
// Sweep: 270 degrees, so the 6 o'clock porthole is clear of every numeral (v2 item 4).
const A0 = -135, SPAN = 270;
const TACH_MAX = 7.0, LIMIT = 6.7;                            // Utopia: 6,700 rpm (RESEARCH)
const tachA = k => A0 + SPAN * k / TACH_MAX;
const SPD_MAX = 360, spdA = v => A0 + SPAN * v / SPD_MAX;

const HUB = 80;                                                // hub dome 0.17 of the dial's 420 px outer ring (R3 ruling 1; plate v6 HUB_R 36)
// The lit outer rim (R3 ruling 3): a thin light ring at the dial's edge, white at 12 o'clock to lavender at 6, Y <= 0.20 at rest.
const litRim = (cx, cy, id) => `<defs><linearGradient id="rim${id}" x1="0" y1="${cy - 171}" x2="0" y2="${cy + 171}" gradientUnits="userSpaceOnUse"><stop offset="0" stop-color="#FFFFFF"/><stop offset="1" stop-color="#B9A8FF"/></linearGradient></defs><circle cx="${f(cx)}" cy="${f(cy)}" r="171" fill="none" stroke="url(#rim${id})" stroke-width="3" stroke-opacity="0.19"/>`;
function sprite(file, cx, cy, size, deg, top = false) { return img(file, cx - size / 2, cy - size / 2, size, size, deg, top); }
// The unit label, engraved centred inside the cone's oval plaque (71 x 20 px, centre 43 px above the pivot).
const plaque = (cx, cy, str) => T(str, cx, cy - 62 + 4.5, 13, { c: C.ink, op: 0.7, font: 'Titillium Web', w: 700, ls: 1 });

function tach(st, key) {
  const cx = LX, cy = DY; let s = litRim(cx, cy, 'T');
  // Rev indication in the dial's own chapter ring (golden rule). The red zone starts at the car's live
  // shift point, not a fixed numeral; the ring between 85% of shift and shift is the build-up.
  const sh = st.shift / 1000, lim = LIMIT, now = st.rpm / 1000;
  const zone = st.phase === 'limiter' ? C.red : st.phase === 'shift' ? C.warm : C.red;
  s += arc(cx, cy, R * 0.955, tachA(sh), tachA(lim), 7, C.red, st.phase === 'limiter' ? 1 : 0.35);  // dim red zone, from live shift
  if (now > 0.85 * sh) {                                      // build-up: the chapter ring fills toward the shift point
    const a1 = tachA(Math.min(now, lim));
    const col = st.phase === 'limiter' ? C.red : st.phase === 'shift' ? C.warm : C.ink;
    s += arc(cx, cy, R * 0.955, tachA(0.85 * sh), a1, 9, col, st.phase === 'build' ? 0.85 : 1);
    if (st.phase !== 'build') s += arc(cx, cy, R * 0.955, tachA(0.85 * sh), a1, 22, col, 0.18);   // glow, steady
    if (st.phase === 'limiter') {                             // the one part that strobes (10 Hz, lit first)
      const t1 = tachA(lim), t0 = t1 - TIP_DEG;
      s += arc(cx, cy, R * 0.955, t0 - 1.5, t1, 11, '#000000', 1);  // knock out the red under the tip, with a 1.5° black seam
      if (st.tip === 'on') { s += arc(cx, cy, R * 0.955, t0, t1, 9, TIP_ON, 1) + arc(cx, cy, R * 0.955, t0 + 2, t1 - 2, 4, '#FFFFFF', 1); }
      else s += arc(cx, cy, R * 0.955, t0, t1, 9, TIP_OFF, 1);
    }
  }
  const hot = st.phase === 'shift' || st.phase === 'limiter';  // RL18: printed red only from the shift
  for (let k = 0; k <= TACH_MAX + 1e-6; k += 0.25) {
    const major = Math.abs(k % 1) < 1e-6;
    s += tick(cx, cy, R * 0.83, R * (major ? 0.92 : 0.88), tachA(k), major ? 3.2 : 1.6, hot && k >= sh - 1e-6 ? C.red : C.ink, major ? 0.95 : 0.6);
  }
  for (let k = 0; k <= TACH_MAX; k++) { const [x, y] = P(cx, cy, R * 0.68, tachA(k)); s += T(String(k), x, y + R * 0.075, R * 0.22, { c: hot && k >= sh ? C.red : C.ink, w: 700 }); }
  s += plaque(cx, cy, '×1000');
  // porthole mechanism: the rendered crown wheel and its bridge, turning with revs (v2 item 4)
  const py = cy + 0.33 * D;
  s += sprite(`crown_wheel_k${key}.png`, cx, py, 110, now * 36) + sprite(`port_bridge_k${key}.png`, cx, py, 110, 0);
  s += sprite('needle_shadow.png', cx, cy, 325, tachA(Math.min(now, 7.3)), true) + sprite(`needle_k${key}.png`, cx, cy, 325, tachA(Math.min(now, 7.3)), true) + sprite('needle_lume.png', cx, cy, 325, tachA(Math.min(now, 7.3)), true) + sprite(`hub_k${key}.png`, cx, cy, HUB, 0, true);
  if (st.phase === 'shift' || st.phase === 'limiter')      // the hub lamp (R0): warm at the shift, steady red on the limiter (RL12), r 13, 3 px, over the hub
    s += sprite(st.phase === 'limiter' ? 'lamp_red.png' : 'lamp_warm.png', cx, cy, 80, 0, true);
  return s;
}
function speedo(st, key) {
  const cx = RX, cy = DY; let s = litRim(cx, cy, 'S');
  for (let v = 0; v <= SPD_MAX; v += 10) { const major = v % 40 === 0; s += tick(cx, cy, R * 0.83, R * (major ? 0.92 : 0.88), spdA(v), major ? 3 : 1.4, C.ink, major ? 0.95 : 0.55); }
  for (let v = 0; v <= SPD_MAX; v += 40) { const [x, y] = P(cx, cy, R * 0.68, spdA(v)); s += T(String(v), x, y + R * 0.053, R * 0.15, { c: C.ink, w: 700 }); }
  s += plaque(cx, cy, 'km/h');
  const py = cy + 0.33 * D;
  s += sprite(`crown_wheel_k${key}.png`, cx, py, 110, st.kmh * 1.2) + sprite(`port_bridge_k${key}.png`, cx, py, 110, 0);
  s += sprite('needle_shadow.png', cx, cy, 325, spdA(st.kmh), true) + sprite(`needle_k${key}.png`, cx, cy, 325, spdA(st.kmh), true) + sprite('needle_lume.png', cx, cy, 325, spdA(st.kmh), true) + sprite(`hub_k${key}.png`, cx, cy, HUB, 0, true);    // the one speed readout (v2 item 1)
  return s;
}
// Gear as a rolling drum in the screen's centre: rank 1 (v2 item 3). The window lip is the shift and limiter cue.
function drum(st) {
  const w = 150, h = 240, x = CX - w / 2, y = SY + (SH - h) / 2 + 6;
  let s = `<defs><linearGradient id="drumG" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#000"/><stop offset="0.28" stop-color="#121418"/><stop offset="0.5" stop-color="#1A1D22"/><stop offset="0.72" stop-color="#121418"/><stop offset="1" stop-color="#000"/></linearGradient>
<linearGradient id="rimG" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#000"/><stop offset="0.08" stop-color="#000" stop-opacity="0"/><stop offset="0.92" stop-color="#000" stop-opacity="0"/><stop offset="1" stop-color="#000"/></linearGradient>
<clipPath id="drumClip"><rect x="${f(x)}" y="${f(y)}" width="${w}" height="${h}" rx="10"/></clipPath></defs>`;
  s += `<rect x="${f(x)}" y="${f(y)}" width="${w}" height="${h}" rx="10" fill="url(#drumG)"/>`;
  s += `<g clip-path="url(#drumClip)">` + T(st.gPrev, CX, y + h / 2 - 102 + 17, 48, { font: 'Saira Condensed', w: 600, c: C.inkDim, op: 0.55 }) +
    T(st.gear, CX, y + h / 2 + 58, 168, { font: 'Saira Condensed', w: 700, c: '#FFFFFF' }) +
    T(st.gNext, CX, y + h / 2 + 102 + 17, 48, { font: 'Saira Condensed', w: 600, c: C.inkDim, op: 0.55 }) + `<rect x="${f(x)}" y="${f(y)}" width="${w}" height="${h}" fill="url(#rimG)"/>`;
  { const bed = (st.phase === 'limiter' ? 18 : st.phase === 'shift' ? 4 : 1.5) + 2;   // V23: the lip's opaque bed, inside the window only
    s += `<rect x="${f(x - 3)}" y="${f(y + h / 2 - 84)}" width="${w + 6}" height="168" rx="8" fill="none" stroke="#000" stroke-width="${bed}"/></g>`; }
  const lip = st.phase === 'limiter' ? C.red : st.phase === 'shift' ? C.warm : '#3A3D42';
  const lw = st.phase === 'limiter' || st.phase === 'shift' ? 4 : 1.5;
  s += `<rect x="${f(x - 3)}" y="${f(y + h / 2 - 84)}" width="${w + 6}" height="168" rx="8" fill="none" stroke="${lip}" stroke-width="${lw}"/>`;
  if (st.phase === 'limiter') s += `<rect x="${f(x - 3)}" y="${f(y + h / 2 - 84)}" width="${w + 6}" height="168" rx="8" fill="none" stroke="${C.red}" stroke-width="18" stroke-opacity="0.2"/>`;
  return s;
}
// The real screen: black, sparse cyan and yellow readouts (v2 item 2), no speed (item 1), small lit area (item 7).
function screen(st) {
  let s = drum(st);
  const lx = SX + 34, rx = SX + SW - 34;
  // value at 32 px with its unit at 20 px (AHP11: a 4-digit torque ends clear of the drum lip)
  const val = (v, u) => `${v}<tspan font-size="20"> ${u}</tspan>`;
  const row = (x, y, k, v, c, a) => T(k, x, y, 22, { a, c: C.ink, font: 'Titillium Web', w: 700, ls: 2 }) + T(v, x, y + 36, 32, { a, c, font: 'Saira Condensed', w: 600 });
  s += row(lx, SY + 70, 'BOOST', val(st.boost.toFixed(1), 'bar'), C.cyan, 'start') + row(lx, SY + 160, 'TORQUE', val(st.rpm > 300 ? Math.round(st.kw * 9549 / st.rpm) : 0, 'Nm'), C.cyan, 'start') + row(lx, SY + 250, 'POWER', val(st.kw, 'kW'), C.cyan, 'start');
  // AHP9: TYRES and TRIP only when sent; otherwise LAT G and LONG G from the verified acceleration
  const tyres = st.tyre ? row(rx, SY + 160, 'TYRES', val(st.tyre, '°C'), C.yel, 'end') : row(rx, SY + 160, 'LAT G', val(st.glat.toFixed(2), 'g'), C.yel, 'end');
  const trip = st.trip ? row(rx, SY + 250, 'TRIP', val(st.trip, 'km'), C.yel, 'end') : row(rx, SY + 250, 'LONG G', val(st.glon.toFixed(2), 'g'), C.yel, 'end');
  s += (st.fuel > 0 && st.fuel < 0.995 ? row(rx, SY + 70, 'FUEL', val(Math.round(st.fuel * 100), '%'), st.fuel < 0.12 ? C.red : C.yel, 'end') : '') + tyres + trip;
  // v3.1: no drive-mode label (no telemetry source); the slot stays black
  return s;
}
function state(st) {
  const key = st.key;
  LAYERS = []; let s = "";
  s += img(`plate_cockpit_k${key}.png`, ENV[0], ENV[1], 1440, 560);
  s += screen(st) + tach(st, key) + speedo(st, key);
  s += T('PAGANI', CX, SY + SH + 50, 22, { c: C.inkDim, font: 'Titillium Web', w: 600, ls: 9 });   // logo zone: the car's brand
  s += `<rect x="1200" y="1515" width="1440" height="560" fill="none" stroke="#2C6E8A" stroke-width="2" stroke-dasharray="12 8" opacity="0.6"/>`;
  return s;
}
const base = { mode: 'COMFORT', shift: 6200, oil: 96, key: 0 };
const G = { glat: 0, glon: 0 };
const states = [
  { ...base, id: '01_idle', phase: 'idle', gear: 'N', gPrev: 'R', gNext: '1', kmh: 0, rpm: 850, fuel: 0.8, boost: 0, kw: 0, tyre: 34, trip: '12.4', ...G },
  { ...base, id: '02_mid_cruise', phase: 'cruise', gear: '4', gPrev: '3', gNext: '5', kmh: 128, rpm: 3600, fuel: 0.62, boost: 0.8, kw: 214, tyre: 71, trip: '18.1', ...G },
  { ...base, id: '03_build_up', phase: 'build', gear: '4', gPrev: '3', gNext: '5', kmh: 176, rpm: 5700, fuel: 0.6, boost: 1.4, kw: 520, tyre: 78, trip: '18.6', ...G, mode: 'SPORT' },
  { ...base, id: '04_shift', phase: 'shift', gear: '4', gPrev: '3', gNext: '5', kmh: 192, rpm: 6250, fuel: 0.58, boost: 1.6, kw: 600, tyre: 80, trip: '18.7', ...G, mode: 'SPORT' },
  { ...base, id: '05_limiter', tip: 'on', phase: 'limiter', gear: '5', gPrev: '4', gNext: '6', kmh: 247, rpm: 6700, fuel: 0.55, boost: 1.6, kw: 631, tyre: 84, trip: '19.3', ...G, mode: 'SPORT', key: 1 },
  { ...base, id: '05b_limiter_off', tip: 'off', phase: 'limiter', gear: '5', gPrev: '4', gNext: '6', kmh: 247, rpm: 6700, fuel: 0.55, boost: 1.6, kw: 631, tyre: 84, trip: '19.3', ...G, mode: 'SPORT', key: 1 },
  { ...base, id: '06_drift_braking', phase: 'cruise', gear: '3', gPrev: '2', gNext: '4', kmh: 96, rpm: 4150, fuel: 0.5, boost: 0.3, kw: 88, tyre: 0, trip: '', glat: 1.12, glon: -0.84, mode: 'SPORT', key: 2 },
  { ...base, id: '07_four_digit_torque', phase: 'shift', gear: '6', gPrev: '5', gNext: '7', kmh: 301, rpm: 6250, fuel: 0.995, boost: 2.1, kw: 1100, tyre: 0, trip: '', glat: 0.08, glon: 0.62, mode: 'SPORT', key: 0 },
];
fs.mkdirSync(OUT, { recursive: true });
const b64 = p => fs.readFileSync(p).toString('base64');
const css = `<style>@font-face{font-family:'Saira Semi Condensed';font-weight:500;src:url(data:font/ttf;base64,${b64(FONTS + '/saira-semi-condensed/SairaSemiCondensed-Medium.ttf')})}@font-face{font-family:'Saira Semi Condensed';font-weight:700;src:url(data:font/ttf;base64,${b64(FONTS + '/saira-semi-condensed/SairaSemiCondensed-Bold.ttf')})}@font-face{font-family:'Saira Condensed';font-weight:600 700;src:url(data:font/ttf;base64,${b64(FONTS + '/saira-condensed/SairaCondensed-SemiBold.ttf')})}@font-face{font-family:'Titillium Web';font-weight:400 600;src:url(data:font/ttf;base64,${b64(FONTS + '/titillium-web/TitilliumWeb-SemiBold.ttf')})}@font-face{font-family:'Titillium Web';font-weight:700;src:url(data:font/ttf;base64,${b64(FONTS + '/titillium-web/TitilliumWeb-Bold.ttf')})}</style>`;
for (const st of states) { const body = state(st); fs.writeFileSync(`${OUT}/${st.id}.svg`, `<svg xmlns="http://www.w3.org/2000/svg" width="3840" height="2160" viewBox="0 0 3840 2160">${css}${body}</svg>`); fs.writeFileSync(`${OUT}/${st.id}.layers.json`, JSON.stringify(LAYERS)); }
console.log('ok', states.length);
