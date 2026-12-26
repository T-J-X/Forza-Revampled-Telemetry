// T50Floodlit board v4.1 generator (from gen4.mjs): fixes RL13 from Lead · Design's v4 R0 (v4_review_orch-reviewers/FINDINGS.md).
// v4.1 touches only the limiter (05 lit, 05b dark): the red is held steady (the whole lip lit red, the gear ring and the live
// red zone steady, the face lit amber as at the shift with no red wash), and only the two lamp crescents strobe, white-hot
// (core #FFF6E8) in the lit phase and smoked in the dark phase, inside a band of about 20 px on the lip, outside the ticks. 10 Hz, lit first.
// T50Floodlit board v3 generator: answers orch-reviewers' v2 review (FINDINGS.md, 2026-12-09).
// One tube dial lit only by two hidden rim lamps, between two hooded panes. Writes one SVG per state and a guide SVG.
// v3 changes: smooth lamp falloff and a lit lip crescent from placed lamps (Q1); the lamps change colour smoothly, with
// no crown dots and no strobe (Q2); a spun hub cap R 100 with a 137 px gear (Q3); two long soft needle shadows with
// a penumbra that widens with distance (Q4); a spun face with fine circular grain and soft anisotropic streaks; a
// chunky machined bezel; sweep 271°; hooded panes with an arched top; the logo zone only in the guide.
import fs from 'node:fs';
const OUT = process.argv[2], FONTS = process.argv[3];
const D = 440, R = D / 2, CX = 1920, CY = 1515 + 0.6 * D + 6;
const PW = 420, PH = 268, PCY = CY + 0.33 * D - 4, PDX = 0.6 * D + PW / 2 + 14;
const HUB = 100;                                // spec: Ø200 cap over the hub, gear cap 150 (here 137)
const rad = d => d * Math.PI / 180, f = n => n.toFixed(1);
const P = (cx, cy, r, deg) => [cx + r * Math.sin(rad(deg)), cy - r * Math.cos(rad(deg))];
const T = (str, x, y, size, o = {}) => `<text x="${f(x)}" y="${f(y)}" font-family="${o.font || 'Michroma'}" font-weight="${o.w || 400}" font-size="${f(size)}" fill="${o.c || '#E8ECEF'}" fill-opacity="${o.op ?? 1}" text-anchor="${o.a || 'middle'}" letter-spacing="${o.ls || 0}"${o.halo ? ` stroke="#000" stroke-opacity="${o.halo}" stroke-width="4" paint-order="stroke"` : ''}>${str}</text>`;
const SWEEP = 271, START = 137;                 // ref_01: 0 at ~4:30, 13 at ~1:40, gap centred near 3 o'clock
const A = k => START + SWEEP / 13 * k;
const GAP0 = START + SWEEP - 360, GAP1 = START;  // 48° .. 137°
const LAMPS = [{ a: -34, w: 0.55, span: 52 }, { a: 62, w: 0.75, span: 84 }];   // right lamp brighter and wider (ref_01)
const SHIFT = '#FF6A2A';
const STROBE_HALF = [15, 13];                    // v4.1: half-span (deg) of each lamp's limiter strobe crescent
const hex = c => [1, 3, 5].map(i => parseInt(c.slice(i, i + 2), 16));
const mix = (a, b, t) => '#' + hex(a).map((v, i) => Math.round(v + (hex(b)[i] - v) * t).toString(16).padStart(2, '0')).join('').toUpperCase();
const rnd = k => { const x = Math.sin(k * 12.9898) * 43758.5453; return x - Math.floor(x); };
const arc = (r, a0, a1) => { const [x0, y0] = P(CX, CY, r, a0), [x1, y1] = P(CX, CY, r, a1); return `M${f(x0)} ${f(y0)} A${f(r)} ${f(r)} 0 ${a1 - a0 > 180 ? 1 : 0} 1 ${f(x1)} ${f(y1)}`; };

function state(st, guide) {
  // v4 rev limiter (REV-LIMITER-SPEC): the two floodlamps ARE the instrument. Four stages from Signals:
  // rest; build-up from 0.9 x live shift_rpm (the lamps warm, a fill ring closes round the gear cap);
  // shift at shift_rpm (amber, steady, ring closed, brightest); limiter (v4.1, RL13: the whole lip, the gear ring and the
  // live red zone held steady red; only the two lamp crescents strobe, white-hot, in a band of about 26 px on the lip).
  const atLim = !!st.limiter, atShift = !atLim && st.rpm >= st.shift;
  const t = atLim || atShift ? 1 : Math.max(0, Math.min(1, (st.rpm - 0.9 * st.shift) / (0.1 * st.shift)));
  const on = !atLim || st.strobeOn !== false;   // the limiter strobe's phase: it changes the two crescents and nothing else
  const lampBase = mix('#9CC4FF', SHIFT, t);
  const lamp = atLim ? '#FF2A1E' : lampBase;    // cool blue-white, warming to amber; steady red on the limiter (lip, gear ring)
  const faceLamp = lampBase;                    // the light the lamps throw on the face, needle and cap: never red, no wash
  const glow = atLim ? 1.0 : atShift ? 1.2 : 0.4 + 0.6 * t;   // shift is the brightest steady level (RL11); limiter steady
  const deep = mix('#1D57B8', '#B8401A', t);    // the face's colour where the light has fallen off
  const vl = -135 + 25 * st.glat;               // VirtualLight for the machined parts' studio catchlight
  let s = `<defs>
${LAMPS.map((L, i) => { const [x, y] = P(CX, CY, R * 1.04, L.a); return `<radialGradient id="flood${i}" gradientUnits="userSpaceOnUse" cx="${f(x)}" cy="${f(y)}" r="${f(1.55 * R)}"><stop offset="0" stop-color="${faceLamp}" stop-opacity="0.95"/><stop offset="0.12" stop-color="${mix(faceLamp, deep, 0.35)}" stop-opacity="0.80"/><stop offset="0.35" stop-color="${deep}" stop-opacity="0.45"/><stop offset="0.65" stop-color="${deep}" stop-opacity="0.14"/><stop offset="1" stop-color="${deep}" stop-opacity="0"/></radialGradient>`; }).join('')}
<radialGradient id="faceBase" gradientUnits="userSpaceOnUse" cx="${f(CX)}" cy="${f(CY)}" r="${f(R)}"><stop offset="0" stop-color="#07101E"/><stop offset="1" stop-color="#030812"/></radialGradient>
<radialGradient id="cap" gradientUnits="userSpaceOnUse" cx="${f(CX - 30)}" cy="${f(CY - 34)}" r="${f(HUB * 1.4)}"><stop offset="0" stop-color="#2E343B"/><stop offset="1" stop-color="#101317"/></radialGradient>
<linearGradient id="bezel" gradientUnits="userSpaceOnUse" x1="${f(P(CX, CY, R, vl)[0])}" y1="${f(P(CX, CY, R, vl)[1])}" x2="${f(P(CX, CY, R, vl + 180)[0])}" y2="${f(P(CX, CY, R, vl + 180)[1])}"><stop offset="0" stop-color="#3A4048"/><stop offset="0.45" stop-color="#191C20"/><stop offset="1" stop-color="#0C0E10"/></linearGradient>
<filter id="soft" x="-30%" y="-30%" width="160%" height="160%"><feGaussianBlur stdDeviation="7"/></filter>
<filter id="streak" x="-10%" y="-10%" width="120%" height="120%"><feGaussianBlur stdDeviation="1.6"/></filter>
<filter id="core" x="-20%" y="-20%" width="140%" height="140%"><feGaussianBlur stdDeviation="1.5"/></filter>
<filter id="pen" x="-20%" y="-20%" width="140%" height="140%"><feGaussianBlur stdDeviation="5"/></filter>
${atLim ? '<filter id="hot" x="-20%" y="-20%" width="140%" height="140%"><feGaussianBlur stdDeviation="2"/></filter>\n' : ''}<clipPath id="face"><circle cx="${f(CX)}" cy="${f(CY)}" r="${f(R)}"/></clipPath>
<clipPath id="capc"><circle cx="${f(CX)}" cy="${f(CY)}" r="${f(HUB)}"/></clipPath>
<mask id="lit"><rect width="3840" height="2160" fill="#000"/>${LAMPS.map((L, i) => `<circle cx="${f(CX)}" cy="${f(CY)}" r="${f(R)}" fill="url(#flood${i})" opacity="${f(Math.min(1, 1.5 * L.w))}"/>`).join('')}</mask>
<linearGradient id="pane" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#08090B"/><stop offset="1" stop-color="#030304"/></linearGradient>
</defs><rect width="3840" height="2160" fill="#000"/>`;
  // ---- panes: a hood with an arched top that wraps round the pod, the screen's inner edge following the pod
  const rc = 0.6 * D + 16;
  for (const side of [-1, 1]) {
    const cx = CX + side * PDX, x0 = cx - PW / 2, y0 = PCY - PH / 2, y1 = y0 + PH;
    const outer = side < 0 ? x0 : x0 + PW;
    const edge = y => side < 0 ? Math.min(CX - Math.sqrt(Math.max(0, rc * rc - (y - CY) ** 2)), x0 + PW + 36) : Math.max(CX + Math.sqrt(Math.max(0, rc * rc - (y - CY) ** 2)), x0 - 36);
    // hood: arched top (rises 22 px toward the pod), rounded outer corners
    const ix = edge(y0 - 28), ox = outer + side * 12, rr = 34;
    const hood = `M${f(ix)} ${f(y0 - 34)} Q${f((ix + ox) / 2)} ${f(y0 - 40)} ${f(ox - side * rr)} ${f(y0 - 14)} Q${f(ox)} ${f(y0 - 6)} ${f(ox)} ${f(y0 + rr - 10)} L${f(ox)} ${f(y1 - rr + 10)} Q${f(ox)} ${f(y1 + 12)} ${f(ox - side * rr)} ${f(y1 + 12)} L${f(edge(y1) - side * 10)} ${f(y1 + 12)} Z`;
    s += `<path d="${hood}" fill="#111316"/>`;
    s += `<path d="M${f(ix)} ${f(y0 - 34)} Q${f((ix + ox) / 2)} ${f(y0 - 40)} ${f(ox - side * rr)} ${f(y0 - 14)}" fill="none" stroke="#2A2E33" stroke-width="2"/>`;
    for (let k = 0; k < 22; k++) { const vx = (side < 0 ? x0 + 24 : edge(y0) + 24) + k * 16; if (vx > (side < 0 ? edge(y0) - 28 : x0 + PW - 28)) break; const u = (vx - Math.min(ix, ox)) / Math.abs(ox - ix), vy = y0 - 22 + 10 * (side < 0 ? 1 - u : u) ** 2 - 4; s += `<rect x="${f(vx)}" y="${f(vy)}" width="9" height="4" rx="2" fill="#050506"/>`; }
    const pts = []; for (let k = 0; k <= 12; k++) { const y = y0 + PH * k / 12; pts.push([edge(y), y]); }
    const scr = `M${f(outer)} ${f(y0 + 12)} Q${f(outer)} ${f(y0)} ${f(outer - side * 12)} ${f(y0)} ` + pts.map(([x, y]) => `L${f(x)} ${f(y)}`).join(' ') + ` L${f(outer - side * 12)} ${f(y1)} Q${f(outer)} ${f(y1)} ${f(outer)} ${f(y1 - 12)} Z`;
    s += `<path d="${scr}" fill="url(#pane)" stroke="#24272B" stroke-width="2"/>`;
    s += side < 0 ? leftPane(x0, y0, st) : rightPane(x0, y0, st);
  }
  // ---- pod tube and the knurled lip outside the gap
  s += `<circle cx="${f(CX)}" cy="${f(CY + 10)}" r="${f(0.6 * D + 6)}" fill="#000" opacity="0.8"/><circle cx="${f(CX)}" cy="${f(CY)}" r="${f(0.6 * D)}" fill="#101215"/>`;
  s += `<circle cx="${f(CX)}" cy="${f(CY)}" r="${f(0.6 * D - 1)}" fill="none" stroke="#24282D" stroke-width="2"/>`;
  for (let k = 0; k < 180; k++) { const a = k * 2; if (a > GAP0 - 2 && a < GAP1 + 2) continue; const [x0, y0] = P(CX, CY, R + 24, a), [x1, y1] = P(CX, CY, R + 34, a); s += `<line x1="${f(x0)}" y1="${f(y0)}" x2="${f(x1)}" y2="${f(y1)}" stroke="#3A3F45" stroke-width="1.2" stroke-opacity="0.30"/>`; }
  // ---- chunky machined bezel R .. R+22: dark machined ring, inner chamfer, the studio catchlight at the VirtualLight
  s += `<circle cx="${f(CX)}" cy="${f(CY)}" r="${f(R + 11)}" fill="none" stroke="url(#bezel)" stroke-width="22"/>`;
  s += `<circle cx="${f(CX)}" cy="${f(CY)}" r="${f(R + 21.5)}" fill="none" stroke="#050607" stroke-width="1.5"/>`;
  s += `<path d="${arc(R + 15, vl - 22, vl + 22)}" stroke="#8A929C" stroke-width="2" stroke-opacity="0.55" fill="none" stroke-linecap="round" filter="url(#core)"/>`;
  // ---- face: spun base, falloff from each placed lamp, circular grain, soft anisotropic streaks where the light falls
  s += `<g clip-path="url(#face)"><circle cx="${f(CX)}" cy="${f(CY)}" r="${f(R)}" fill="url(#faceBase)"/>`;
  LAMPS.forEach((L, i) => { s += `<circle cx="${f(CX)}" cy="${f(CY)}" r="${f(R)}" fill="url(#flood${i})" opacity="${f(Math.min(1, L.w * glow))}"/>`; });
  let grain = ''; for (let r = HUB + 2, k = 0; r < R; r += 1.7, k++) grain += `<circle cx="${f(CX)}" cy="${f(CY)}" r="${f(r)}" fill="none" stroke="#FFFFFF" stroke-width="0.8" stroke-opacity="${f(0.015 + 0.04 * rnd(k + 7))}"/>`;
  s += `<g>${grain}</g>`;
  let rays = ''; for (let a = 0, k = 0; a < 360; k++) { const w = 0.5 + 1.4 * rnd(k), b = 0.25 + 0.75 * rnd(k + 99) ** 2; const [x1, y1] = P(CX, CY, R, a), [x2, y2] = P(CX, CY, R, a + w); rays += `<path d="M${f(CX)} ${f(CY)} L${f(x1)} ${f(y1)} L${f(x2)} ${f(y2)} Z" fill="#DDEBFF" fill-opacity="${f(b)}"/>`; a += w + 0.6 + 2.2 * rnd(k + 31); }
  s += `<g mask="url(#lit)" opacity="0.42" filter="url(#streak)">${rays}</g>`;
  // the outer chapter track: a satin band the lamps graze
  s += `<circle cx="${f(CX)}" cy="${f(CY)}" r="${f(R * 0.955)}" fill="none" stroke="#9AB4D8" stroke-opacity="0.10" stroke-width="${f(R * 0.09)}"/>`;
  // ticks and numerals (Oxanium 800 33 px at 0.80R): a soft, blurred shade under the numeral circle (no hard band) and a halo
  s += `<circle cx="${f(CX)}" cy="${f(CY)}" r="${f(R * 0.80)}" fill="none" stroke="#000" stroke-opacity="${atShift ? 0.95 : 0.86}" stroke-width="${atShift ? 64 : 58}" filter="url(#soft)"/>`;   // v4: deeper shade so numeral 10 clears 2.5:1
  for (let q = 0; q <= 13.0001; q += 0.25) {
    const ang = A(q), major = Math.abs(q - Math.round(q)) < 1e-6, half = Math.abs(q * 2 - Math.round(q * 2)) < 1e-6;
    const [x0, y0] = P(CX, CY, R * (major ? 0.91 : half ? 0.935 : 0.95), ang), [x1, y1] = P(CX, CY, R * 0.995, ang);
    s += `<line x1="${f(x0)}" y1="${f(y0)}" x2="${f(x1)}" y2="${f(y1)}" stroke="#74777C" stroke-width="${major ? 6 : 1.6}" stroke-opacity="${major ? 1 : 0.8}"/>`;
  }
  // red zone from the live shift_rpm to the limiter (RL15), never a fixed numeral; printed dim, live red (steady) on the limiter
  s += `<path d="${arc(R * 0.975, A(st.shift / 1000), A(st.lim / 1000))}" stroke="#D02A2E" stroke-width="${atLim ? 8 : 5}" stroke-opacity="${atLim ? 0.95 : 0.40}" fill="none"/>`;
  s += `<line x1="${f(P(CX, CY, R * 0.93, A(st.lim / 1000))[0])}" y1="${f(P(CX, CY, R * 0.93, A(st.lim / 1000))[1])}" x2="${f(P(CX, CY, R * 0.995, A(st.lim / 1000))[0])}" y2="${f(P(CX, CY, R * 0.995, A(st.lim / 1000))[1])}" stroke="#D02A2E" stroke-width="3" stroke-opacity="${atLim ? 1 : 0.5}"/>`;
  for (let q = 0; q <= 13; q++) { const [x, y] = P(CX, CY, R * 0.80, A(q)); s += T(String(q), x, y + 13, 37, { font: 'Oxanium', w: 800, c: '#76797E', halo: 0.95 }) + T(String(q), x, y + 13, 37, { font: 'Oxanium', w: 800, c: '#76797E' }).replace('<text ', '<text stroke="#76797E" stroke-width="1.6" '); }
  // oil tell-tale lens over the cap, RPM x1000 under it
  const oy = CY - 150;
  s += `<circle cx="${f(CX)}" cy="${f(oy)}" r="7" fill="${st.oil ? '#FF4A1C' : '#2A2A2A'}"/>` + (st.oil ? `<circle cx="${f(CX)}" cy="${f(oy)}" r="18" fill="#FF8A3A" opacity="0.28"/>` : '');
  s += T('OIL', CX, oy + 24, 12, { c: '#777A7F', halo: 0.7 }) + T('TEMP', CX, oy + 38, 12, { c: '#777A7F', halo: 0.7 });
  s += T('RPM', CX, CY + 126, 31, { ls: 3, c: '#777A7F', halo: 0.75 }) + T('RPM', CX, CY + 126, 31, { ls: 3, c: '#777A7F' }).replace('<text ', '<text stroke="#777A7F" stroke-width="2.4" ') + T('x1000', CX, CY + 143, 15, { c: '#777A7F', halo: 0.75 });
  // ---- needle shadows: one per lamp, P' = L + (P − L)·H/(H − h), lamps low on the rim (H 40) and the needle 8 px up,
  // so each shadow runs long away from its lamp; a hard core plus a penumbra that widens toward the tip
  const tipA = A(Math.min(st.rpm / 1000, 13.15)), H = 40, h = 7;
  const needlePts = (w0, w1, r0, r1) => { const b = P(CX, CY, r0, tipA), e = P(CX, CY, r1, tipA), n = [Math.cos(rad(tipA)), Math.sin(rad(tipA))]; return [[b[0] + n[0] * w0, b[1] + n[1] * w0], [e[0] + n[0] * w1, e[1] + n[1] * w1], [e[0] - n[0] * w1, e[1] - n[1] * w1], [b[0] - n[0] * w0, b[1] - n[1] * w0]]; };
  const poly = pts => `M${pts.map(p => p.map(f).join(' ')).join(' L')} Z`;
  LAMPS.forEach(L => {
    const Lp = P(CX, CY, R * 1.04, L.a), proj = p => [Lp[0] + (p[0] - Lp[0]) * H / (H - h), Lp[1] + (p[1] - Lp[1]) * H / (H - h)];
    s += `<path d="${poly(needlePts(4, 1.5, HUB - 4, R * 0.95).map(proj))}" fill="#000" fill-opacity="${f(0.6 * L.w + 0.35)}" filter="url(#core)"/>`;
    s += `<path d="${poly(needlePts(6, 7, HUB - 4, R * 0.95).map(proj))}" fill="#000" fill-opacity="${f(0.3 * L.w + 0.1)}" filter="url(#pen)"/>`;
  });
  s += `</g>`;
  // ---- the needle: a milled blade with a lit flank and a shaded flank, red tip; it passes under the cap
  const tipR = R * 0.95, bodyR = R * 0.89;
  const b0 = P(CX, CY, HUB - 8, tipA), b1 = P(CX, CY, bodyR, tipA), n = [Math.cos(rad(tipA)), Math.sin(rad(tipA))];
  const side = (w0, w1, sgn) => [b0, b1, [b1[0] + sgn * n[0] * w1, b1[1] + sgn * n[1] * w1], [b0[0] + sgn * n[0] * w0, b0[1] + sgn * n[1] * w0]];
  const lightSide = Math.cos(rad(tipA + 90 - LAMPS[1].a)) > 0 ? 1 : -1;
  s += `<path d="${poly(side(4.5, 1.6, lightSide))}" fill="${mix('#F2F4F6', faceLamp, 0.20)}"/><path d="${poly(side(4.5, 1.6, -lightSide))}" fill="${mix('#8E969E', faceLamp, 0.15)}"/>`;
  s += `<path d="${poly(needlePts(1.6, 0.8, bodyR, tipR))}" fill="#E0342A"/>`;
  // ---- the spun cap: circular grain, a bow-tie anisotropic highlight toward the bright lamp, a lit chamfer
  s += `<circle cx="${f(CX)}" cy="${f(CY + 4)}" r="${f(HUB + 2)}" fill="#000" opacity="0.6" filter="url(#core)"/>`;
  s += `<circle cx="${f(CX)}" cy="${f(CY)}" r="${f(HUB)}" fill="url(#cap)"/><g clip-path="url(#capc)">`;
  for (let r = 4, k = 0; r < HUB; r += 1.4, k++) s += `<circle cx="${f(CX)}" cy="${f(CY)}" r="${f(r)}" fill="none" stroke="#FFFFFF" stroke-width="0.7" stroke-opacity="${f(0.02 + 0.05 * rnd(k + 300))}"/>`;
  for (const a0 of [LAMPS[1].a, LAMPS[1].a + 180]) { const [x1, y1] = P(CX, CY, HUB, a0 - 9), [x2, y2] = P(CX, CY, HUB, a0 + 9); s += `<path d="M${f(CX)} ${f(CY)} L${f(x1)} ${f(y1)} L${f(x2)} ${f(y2)} Z" fill="${faceLamp}" opacity="${a0 === LAMPS[1].a ? 0.26 : 0.12}" filter="url(#soft)"/>`; }
  s += `</g><circle cx="${f(CX)}" cy="${f(CY)}" r="${f(HUB - 1.5)}" fill="none" stroke="#3E454D" stroke-width="3"/>`;
  s += `<path d="${arc(HUB - 1.5, LAMPS[1].a - 40, LAMPS[1].a + 40)}" stroke="${faceLamp}" stroke-width="3" stroke-opacity="0.85" fill="none" stroke-linecap="round"/>`;
  s += `<path d="${arc(HUB - 1.5, vl - 25, vl + 25)}" stroke="#C8CED6" stroke-width="2" stroke-opacity="0.45" fill="none" stroke-linecap="round"/>`;
  // the fill lands on the gear (RL20): a ring round the cap closes clockwise from 12 through the build-up, shut at the shift
  if (t > 0) {
    const rr = HUB + 7, wRing = atShift || atLim ? 6 : 4.5;
    if (t >= 1) s += `<circle cx="${f(CX)}" cy="${f(CY)}" r="${f(rr)}" fill="none" stroke="${lamp}" stroke-width="${wRing}"/>` + `<circle cx="${f(CX)}" cy="${f(CY)}" r="${f(rr)}" fill="none" stroke="${lamp}" stroke-width="16" stroke-opacity="0.35" filter="url(#soft)"/>`;   // steady, never strobed
    else s += `<path d="${arc(rr, 0, Math.max(1, 359.9 * t))}" stroke="${lamp}" stroke-width="${wRing}" fill="none" stroke-linecap="round"/>`;
  }
  s += T(st.gear, CX, CY + 69, 196, { font: 'Saira Condensed', w: 800, c: atShift ? mix('#FFFFFF', SHIFT, 0.18) : '#FFFFFF' });
  // ---- lit lip: the inner edge of the bezel catches each lamp as a soft crescent, wider on the right (ref_01)
  s += `<circle cx="${f(CX)}" cy="${f(CY)}" r="${f(R + 0.5)}" fill="none" stroke="#3A4048" stroke-width="1.5"/>`;
  // crescents scale with the stage (dim at rest and cruise, RL18); on the limiter the whole lip lights: a shape change, not only hue (RL19)
  if (atLim) {
    // the red lip is steady (the same in both strobe phases). Each lamp sits behind a smoked lens set into the lip (steady, so
    // the strobe never swaps a saturated red for white: no red flash), and only the lens crescent strobes (RL13 v4.1): white-hot
    // in the lit phase (a 6 px glow, blur 2, under a 3 px core #FFF6E8, on the bezel at r R+9, outside the ticks, inside the
    // lens's 20 px band), smoked in the dark phase. The crescents stay on the upper lip (STROBE_HALF), where the band's height
    // on screen stays under the 42 px strip limit.
    s += `<circle cx="${f(CX)}" cy="${f(CY)}" r="${f(R + 3)}" fill="none" stroke="${lamp}" stroke-width="14" stroke-opacity="0.8" filter="url(#soft)"/><circle cx="${f(CX)}" cy="${f(CY)}" r="${f(R + 1.5)}" fill="none" stroke="${mix(lamp, '#FFFFFF', 0.3)}" stroke-width="2.5"/>`;
    LAMPS.forEach((L, i) => {
      const hs = STROBE_HALF[i];
      s += `<path d="${arc(R + 9, L.a - hs - 4, L.a + hs + 4)}" stroke="#15110F" stroke-width="20" stroke-opacity="0.96" fill="none" stroke-linecap="round" filter="url(#core)"/>`;
      if (on) {
        s += `<path d="${arc(R + 9, L.a - hs, L.a + hs)}" stroke="#FFE4C4" stroke-width="6" stroke-opacity="${f(Math.min(1, 0.55 + 0.5 * L.w))}" fill="none" stroke-linecap="round" filter="url(#hot)"/>`;
        s += `<path d="${arc(R + 8.5, L.a - hs * 0.8, L.a + hs * 0.8)}" stroke="#FFF6E8" stroke-width="3" fill="none" stroke-linecap="round"/>`;
      } else {
        s += `<path d="${arc(R + 8.5, L.a - hs * 0.8, L.a + hs * 0.8)}" stroke="#2A2320" stroke-width="3" fill="none" stroke-linecap="round"/>`;
      }
    });
  } else {
    const k = Math.min(1, glow);
    for (const L of LAMPS) {
      s += `<path d="${arc(R + 3, L.a - L.span / 2, L.a + L.span / 2)}" stroke="${lamp}" stroke-width="12" stroke-opacity="${f(0.75 * L.w * k)}" fill="none" filter="url(#soft)"/>`;
      s += `<path d="${arc(R + 1.5, L.a - L.span * 0.3, L.a + L.span * 0.3)}" stroke="${mix(lamp, '#FFFFFF', 0.4)}" stroke-width="2.5" stroke-opacity="${f(L.w * k)}" fill="none" stroke-linecap="round"/>`;
    }
  }
  // ---- logo zone in the gap, where the real dial carries its badge: the guide shows it, an export leaves it to the kit
  if (guide) { const [lx, ly] = P(CX, CY, 140, 92); s += `<rect x="${f(lx - 28)}" y="${f(ly - 28)}" width="56" height="56" rx="4" fill="none" stroke="#2C6E8A" stroke-width="2" stroke-dasharray="4 3"/>`; }
  return s;
}
function leftPane(x0, y0, st) {
  let s = '';
  s += `<path d="M${f(x0 + 60)} ${f(y0 + 38)} l9 -16 l9 16 z" fill="${st.brake ? '#E0262B' : '#2E3236'}"/>`;
  s += `<g stroke="#3CC46A" stroke-opacity="0.7" stroke-width="2.5" fill="none"><circle cx="${f(x0 + 140)}" cy="${f(y0 + 30)}" r="6"/><path d="M${f(x0 + 128)} ${f(y0 + 24)} h-6 M${f(x0 + 128)} ${f(y0 + 30)} h-6 M${f(x0 + 128)} ${f(y0 + 36)} h-6 M${f(x0 + 152)} ${f(y0 + 24)} h6 M${f(x0 + 152)} ${f(y0 + 30)} h6 M${f(x0 + 152)} ${f(y0 + 36)} h6"/></g>`;
  s += `<circle cx="${f(x0 + 222)}" cy="${f(y0 + 30)}" r="10" fill="none" stroke="${st.tc ? '#E0262B' : '#3A3E42'}" stroke-width="3"/>`;
  const cx = x0 + 100, cy = y0 + 150;
  s += `<rect x="${f(cx - 20)}" y="${f(cy - 56)}" width="40" height="112" rx="16" fill="none" stroke="#5A5F66" stroke-width="2"/>`;
  const pad = v => v < 50 ? '#3A5A78' : v > 100 ? '#9A5A2A' : '#4E5358';
  const tyre = (dx, dy, v) => `<rect x="${f(cx + dx - 8)}" y="${f(cy + dy - 15)}" width="16" height="30" rx="4" fill="${pad(v)}"/>` + T(String(v), cx + dx * 2.5, cy + dy + 8, 20, { font: 'Jost', w: 400, c: '#F2F2F2' });
  s += tyre(-30, -36, st.t[0]) + tyre(30, -36, st.t[1]) + tyre(-30, 36, st.t[2]) + tyre(30, 36, st.t[3]);
  s += T('°C', cx + 75, cy - 70, 12, { font: 'Jost', c: '#B8BCC0' });
  const sp = String(Math.round(st.kmh)).padStart(3, '0'); const lead = sp === '000' ? 2 : sp.match(/^0*/)[0].length;
  const dx = x0 + 300;
  for (let i = 0; i < 3; i++) s += T(sp[i], dx - 32 + i * 32, y0 + 104, 54, { font: 'Jost', w: 400, c: '#F2F2F2', op: i < lead ? 0.18 : 1 });
  s += T('KM/H', dx, y0 + 128, 13, { font: 'Jost', c: '#C8CCD0', ls: 2 });
  const hot = Math.max(...st.t);
  for (const [i, v] of [[0, st.fuel], [1, Math.min(1, Math.max(0, (hot - 40) / 90))]]) {
    const bx = dx - 22 + i * 40;
    for (let q = 0; q < 10; q++) s += `<rect x="${f(bx)}" y="${f(y0 + 238 - q * 10)}" width="12" height="7" fill="${q < v * 10 ? '#F2F2F2' : '#2A2D31'}"/>`;
    s += `<rect x="${f(bx)}" y="${f(y0 + 238 - 100)}" width="12" height="3" fill="#E0262B"/>`;
  }
  s += `<path d="M${f(dx - 22)} ${f(y0 + 252)} h8 v12 h-8 z M${f(dx - 14)} ${f(y0 + 255)} l3 2 v7" fill="none" stroke="#C8CCD0" stroke-width="1.5"/>`;
  s += `<path d="M${f(dx + 24)} ${f(y0 + 250)} v10" stroke="#C8CCD0" stroke-width="2"/><circle cx="${f(dx + 24)}" cy="${f(y0 + 263)}" r="3.5" fill="none" stroke="#C8CCD0" stroke-width="1.5"/>`;
  const ex = x0 + PW - 18;
  s += `<rect x="${f(ex)}" y="${f(y0 + 40)}" width="4" height="${PH - 80}" fill="#2A2D31"/><rect x="${f(ex)}" y="${f(y0 + 40 + (PH - 80) * (1 - st.brakeV))}" width="4" height="${f((PH - 80) * st.brakeV)}" fill="#E8ECEF"/>`;
  return s;
}
function rightPane(x0, y0, st) {
  const cx = x0 + 150, cy = y0 + PH / 2 + 2;
  let s = `<circle cx="${f(cx)}" cy="${f(cy)}" r="100" fill="none" stroke="#F2F2F2" stroke-opacity="0.45" stroke-width="2"/>`;
  s += `<circle cx="${f(cx)}" cy="${f(cy)}" r="48" fill="none" stroke="#F2F2F2" stroke-opacity="0.18" stroke-width="1"/><path d="M${f(cx - 100)} ${f(cy)} h200 M${f(cx)} ${f(cy - 100)} v200" stroke="#F2F2F2" stroke-opacity="0.12"/>`;
  const gx = cx + 66 * Math.max(-1.5, Math.min(1.5, st.glat)), gy = cy - 66 * Math.max(-1.5, Math.min(1.5, st.glong));
  s += `<circle cx="${f(gx)}" cy="${f(gy)}" r="11" fill="#F2F2F2"/>` + T('G', cx, cy + 86, 13, { font: 'Jost', w: 500, c: '#C8CCD0', ls: 2 });
  const px = x0 + PW - 52;
  s += T(String(st.kw), px, y0 + 110, 40, { font: 'Jost', w: 400, c: '#F2F2F2', a: 'end' }) + T('kW', px + 6, y0 + 110, 14, { font: 'Jost', c: '#C8CCD0', a: 'start' });
  const bw = 90, bx = px - bw, by = y0 + 152;
  s += `<rect x="${f(bx)}" y="${f(by)}" width="${bw}" height="4" fill="#2A2D31"/><rect x="${f(bx)}" y="${f(by)}" width="${f(bw * st.kw / 500)}" height="4" fill="#E8ECEF"/><rect x="${f(bx + bw * st.peak / 500 - 1)}" y="${f(by - 5)}" width="2" height="14" fill="#E8ECEF"/>`;
  s += T('PEAK ' + st.peak, px, by + 24, 11, { font: 'Jost', c: '#C8CCD0', a: 'end' });
  const ex = x0 + 14;
  s += `<rect x="${f(ex)}" y="${f(y0 + 40)}" width="4" height="${PH - 80}" fill="#2A2D31"/><rect x="${f(ex)}" y="${f(y0 + 40 + (PH - 80) * (1 - st.thr))}" width="4" height="${f((PH - 80) * st.thr)}" fill="#E8ECEF"/>`;
  return s;
}
const base = { shift: 11800, lim: 12100, oil: false, brake: false, tc: false, fuel: 0.7, glat: 0, glong: 0, brakeV: 0, thr: 0 };
const states = [
  { ...base, id: '01_idle', rpm: 1000, kmh: 0, gear: 'N', t: [24, 24, 25, 25], kw: 0, peak: 0, oil: true },
  { ...base, id: '02_mid_cruise', rpm: 5200, kmh: 132, gear: '4', t: [68, 69, 74, 75], kw: 182, peak: 236, glat: 0.2, glong: 0.05, thr: 0.35 },
  { ...base, id: '03_build_up', rpm: 11300, kmh: 209, gear: '5', t: [80, 81, 88, 89], kw: 462, peak: 462, glong: 0.4, thr: 1 },
  { ...base, id: '04_shift', rpm: 11850, kmh: 219, gear: '5', t: [81, 82, 89, 90], kw: 480, peak: 480, glong: 0.38, thr: 1 },
  { ...base, id: '05_limiter', rpm: 12100, kmh: 238, gear: '5', t: [82, 83, 90, 91], kw: 488, peak: 492, limiter: true, strobeOn: true, glong: 0.35, thr: 1 },
  { ...base, id: '05b_limiter_off', rpm: 12100, kmh: 238, gear: '5', t: [82, 83, 90, 91], kw: 488, peak: 492, limiter: true, strobeOn: false, glong: 0.35, thr: 1 },
  { ...base, id: '06_drift_braking', rpm: 6900, kmh: 94, gear: '3', t: [88, 85, 104, 107], kw: 61, peak: 412, brake: true, tc: true, glat: 1.1, glong: -0.6, brakeV: 0.8 },
];
const b64 = p => fs.readFileSync(p).toString('base64');
const css = `<style>@font-face{font-family:'Michroma';src:url(data:font/ttf;base64,${b64(FONTS + '/michroma/Michroma-Regular.ttf')})}@font-face{font-family:'Jost';src:url(data:font/ttf;base64,${b64(FONTS + '/jost/Jost[wght].ttf')})}@font-face{font-family:'Oxanium';src:url(data:font/ttf;base64,${b64(FONTS + '/oxanium/Oxanium[wght].ttf')})}@font-face{font-family:'Saira Condensed';font-weight:800;src:url(data:font/ttf;base64,${b64(FONTS + '/saira-condensed/SairaCondensed-ExtraBold.ttf')})}</style>`;
fs.mkdirSync(OUT, { recursive: true });
const svg = body => `<svg xmlns="http://www.w3.org/2000/svg" width="3840" height="2160" viewBox="0 0 3840 2160">${css}${body}</svg>`;
for (const st of states) {
  fs.writeFileSync(`${OUT}/${st.id}.svg`, svg(state(st, false)));
  fs.writeFileSync(`${OUT}/${st.id}_guide.svg`, svg(state(st, true) + `<rect x="1200" y="1515" width="1440" height="560" fill="none" stroke="#2C6E8A" stroke-width="2" stroke-dasharray="12 8"/>`));
}
console.log('ok');
