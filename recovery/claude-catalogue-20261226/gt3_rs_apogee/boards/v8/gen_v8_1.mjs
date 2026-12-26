// Gt3RsApogee board v8 generator: the 2023 992.1 GT3 RS cluster, recreated and made better.
// Scratch tool on D: (not repo code). node gen_v8.mjs OUTDIR ; then visual-review render-svg.
import fs from 'node:fs';
const OUT = process.argv[2];
const CX = 1920, CY = 1790;
const LIM = 8700, SHIFT = 8439, TOP = 10000;           // the game's GT3 RS (ordinal 3781), as v7
const ST1 = 0.75 * SHIFT, ST2 = 0.85 * SHIFT, ST3 = 0.93 * SHIFT;
const phi = rpm => 24 * (rpm / 1000 - 5);             // 992.1 RS face: 5 at 12, 24 deg per 1000
const f = n => n.toFixed(1);
const P = (r, d, cx = CX, cy = CY) => { const a = d * Math.PI / 180; return [cx + r * Math.sin(a), cy - r * Math.cos(a)]; };
const arc = (r, d0, d1, cx = CX, cy = CY) => { const [x0, y0] = P(r, d0, cx, cy), [x1, y1] = P(r, d1, cx, cy); return `M${f(x0)} ${f(y0)}A${r} ${r} 0 ${(d1 - d0) > 180 ? 1 : 0} 1 ${f(x1)} ${f(y1)}`; };
const seg = (r0, r1, d) => { const [a, b] = P(r0, d), [c, e] = P(r1, d); return `M${f(a)} ${f(b)}L${f(c)} ${f(e)}`; };
const ann = (r0, r1, cx = CX, cy = CY) => `M${cx - r1} ${cy}a${r1} ${r1} 0 1 0 ${2 * r1} 0a${r1} ${r1} 0 1 0 ${-2 * r1} 0ZM${cx - r0} ${cy}a${r0} ${r0} 0 1 1 ${2 * r0} 0a${r0} ${r0} 0 1 1 ${-2 * r0} 0Z`;
const T = (txt, fam, w, size, col, x, y, anchor = 'middle', extra = '') =>
  `<text x="${f(x)}" y="${f(y)}" font-family="${fam}" font-weight="${w}" font-size="${size}" fill="${col}" text-anchor="${anchor}" dominant-baseline="central" ${extra}>${txt}</text>`;
const TW = 'Titillium Web', MONO = 'B612 Mono';
const C = {
  stat: '#74777C', statDim: '#55585D', ink: '#F4F3F1', live: '#E6E7EA',
  yelPrint: '#C9A93A', yelLit: '#FFD84A', yelHot: '#FFF3CF', amber: '#FF8A3C', red: '#C0213A',
  needle: '#E4DC2A', blue: '#6FA8FF', go: '#3FD58A', warn: '#FFB23F', navy: '#060912',
};
const DEFS = `<defs>
<radialGradient id="hub" cx="0.38" cy="0.32" r="0.75"><stop offset="0" stop-color="#F2F3F5"/><stop offset="0.45" stop-color="#9DA1A8"/><stop offset="1" stop-color="#3A3C40"/></radialGradient>
<linearGradient id="bezel" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#2E3034"/><stop offset="0.45" stop-color="#0C0D0F"/><stop offset="1" stop-color="#1C1D20"/></linearGradient>
<linearGradient id="pillar" x1="0" y1="0" x2="1" y2="0"><stop offset="0" stop-color="#0A0B0D"/><stop offset="0.5" stop-color="#111215"/><stop offset="1" stop-color="#0A0B0D"/></linearGradient>
<linearGradient id="glass" x1="0" y1="0" x2="1" y2="1"><stop offset="0" stop-color="#FFFFFF" stop-opacity="0.045"/><stop offset="0.35" stop-color="#FFFFFF" stop-opacity="0"/><stop offset="1" stop-color="#FFFFFF" stop-opacity="0.015"/></linearGradient>
<linearGradient id="needle" x1="0" y1="0" x2="1" y2="0"><stop offset="0" stop-color="#9C961A"/><stop offset="1" stop-color="${C.needle}"/></linearGradient>
<radialGradient id="ground" cx="0.5" cy="0.45" r="0.7"><stop offset="0" stop-color="#0B1322"/><stop offset="1" stop-color="#04070D"/></radialGradient><clipPath id="face"><circle cx="${CX}" cy="${CY}" r="148"/></clipPath>
<filter id="glow" x="-50%" y="-50%" width="200%" height="200%"><feGaussianBlur stdDeviation="4"/></filter>
<filter id="glowL" x="-50%" y="-50%" width="200%" height="200%"><feGaussianBlur stdDeviation="9"/></filter>
</defs>`;

// --- housing: the dark pillar the round counter stands on, and the two screen glasses ---
function housing() {
  let g = '<rect x="1648" y="1598" width="544" height="452" rx="6" fill="url(#pillar)"/><rect x="1648" y="1598" width="544" height="452" rx="6" fill="none" stroke="#1B1C20" stroke-width="2"/>';
  for (const [o, i] of [[1200, 1615], [2640, 2225]]) {
    const p = 'M' + o + ' 1614L' + i + ' 1590L' + i + ' 2032L' + o + ' 2014Z';
    g += '<path d="' + p + '" fill="#000" stroke="#000" stroke-width="14" stroke-linejoin="round"/>';
    g += '<path d="' + p + '" fill="url(#ground)"/>';
    g += '<path d="' + p + '" fill="none" stroke="#3C6BB0" stroke-opacity="0.22" stroke-width="10" filter="url(#glowL)"/>';
    g += '<path d="' + p + '" fill="url(#glass)"/>';
    g += '<path d="' + p + '" fill="none" stroke="#2A2E36" stroke-width="2"/>';
  }
  return g;
}

// --- the car's shift assistant: two yellow light pipes on the pillar's edges, filling with revs ---
function assistBars(s) {
  const y0 = 1960, y1 = 1640, h = y0 - y1;
  const fr = Math.max(0, Math.min(1, (s.rpm - ST1) / (SHIFT - ST1)));
  let g = '';
  for (const x of [1627, 2205]) {
    g += `<rect x="${x}" y="${y1}" width="8" height="${h}" rx="4" fill="#1A1608"/>`;
    if (fr > 0) {
      const top = y0 - h * fr, col = (s.shift || s.limiter) ? C.yelHot : C.yelLit;
      g += `<rect x="${x - 3}" y="${f(top)}" width="14" height="${f(y0 - top)}" rx="7" fill="${col}" opacity="0.55" filter="url(#glow)"/>`;
      g += `<rect x="${x}" y="${f(top)}" width="8" height="${f(y0 - top)}" rx="4" fill="${col}"/>`;
    }
  }
  return g;
}

// --- the analogue rev counter ---
function dial(s) {
  let g = '';
  // machined bezel with a polished chamfer
  g += `<path d="${ann(252, 268)}" fill="url(#bezel)" fill-rule="evenodd"/>`;
  g += `<circle cx="${CX}" cy="${CY}" r="267" fill="none" stroke="#4A4D53" stroke-width="1.5"/>`;
  g += `<circle cx="${CX}" cy="${CY}" r="253" fill="none" stroke="#8C9097" stroke-opacity="0.55" stroke-width="2"/>`;
  g += `<circle cx="${CX}" cy="${CY}" r="251" fill="#030303"/>`;
  // turned (sunray-grooved) inner ring under the numerals
  g += `<path d="${ann(150, 206)}" fill="#0A0A0B" fill-rule="evenodd"/>`;
  let grooves = '';
  for (let r = 152; r < 206; r += 3.2) grooves += `<circle cx="${CX}" cy="${CY}" r="${f(r)}"/>`;
  g += `<g fill="none" stroke="#17181B" stroke-width="1.1">${grooves}</g>`;
  g += `<circle cx="${CX}" cy="${CY}" r="150" fill="none" stroke="#9EA3AB" stroke-opacity="0.5" stroke-width="3"/><circle cx="${CX}" cy="${CY}" r="206" fill="none" stroke="#000" stroke-width="6"/><circle cx="${CX}" cy="${CY}" r="251" fill="none" stroke="#000" stroke-width="10" stroke-opacity="0.9"/>`;
  g += `<circle cx="${CX}" cy="${CY}" r="148" fill="#020202"/>`;

  // tick track: static yellow print (the car's colour), lit by the shift assistant from stage 1
  let redPrint = '', majLit = '', print = '', lit = '', hot = '', red = '', maj = '';
  for (let rpm = 0; rpm <= TOP; rpm += 100) {
    const d = phi(rpm);
    if (rpm % 1000 === 0) { if (s.rpm >= rpm && s.rpm > 1200) majLit += seg(208, 248, d); else maj += seg(208, 248, d); continue; }
    const half = rpm % 500 === 0;
    const r0 = half ? 228 : 234;
    if (rpm > LIM) { redPrint += seg(r0, 246, d); continue; }
    if (rpm > SHIFT && rpm <= LIM && s.rpm >= ST3) { red += seg(r0, 246, d); continue; }
    if (rpm >= ST1 && rpm <= Math.min(s.rpm, SHIFT)) { if (rpm >= ST3) hot += seg(226, 246, d); else lit += seg(226, 246, d); }
    else print += seg(r0, 246, d);
  }
  g += `<path d="${arc(247, phi(LIM), phi(TOP))}" stroke="${C.red}" stroke-opacity="0.5" stroke-width="8" fill="none"/>`;
  g += `<path d="${redPrint}" stroke="${C.red}" stroke-opacity="0.5" stroke-width="2.6"/>`;
  g += `<path d="${print}" stroke="${C.yelPrint}" stroke-opacity="0.42" stroke-width="2.6"/>`;
  if (red) g += `<path d="${red}" stroke="${C.red}" stroke-width="2.8"/><path d="${arc(249, phi(SHIFT), phi(LIM))}" stroke="${C.red}" stroke-width="5" fill="none" stroke-opacity="${(s.shift || s.limiter) ? 1 : 0.6}"/>`;
  if (lit) g += `<path d="${lit}" stroke="${C.yelLit}" stroke-width="7" filter="url(#glow)" opacity="0.75"/><path d="${lit}" stroke="${C.yelLit}" stroke-width="3.6"/>`;
  if (hot) { const col = (s.shift || s.limiter) ? C.yelHot : C.amber; g += `<path d="${hot}" stroke="${col}" stroke-width="8" filter="url(#glow)" opacity="0.85"/><path d="${hot}" stroke="${col}" stroke-width="3.8"/>`; }
  // limiter: a still, different picture: the shift-to-limit sector as one white-hot strip (strobed 10 Hz in motion)
  if (s.limiter) g += `<path d="${arc(237, phi(SHIFT) - 1, phi(LIM) + 1)}" stroke="${C.yelHot}" stroke-width="26" fill="none" filter="url(#glowL)" opacity="0.6"/><path d="${arc(237, phi(SHIFT) - 1, phi(LIM) + 1)}" stroke="${C.yelHot}" stroke-width="18" fill="none"/>`;
  g += `<path d="${maj}" stroke="#000" stroke-width="16" stroke-opacity="0.8" transform="translate(2 3)"/><path d="${maj}" stroke="${C.stat}" stroke-width="12"/><path d="${majLit}" stroke="#000" stroke-width="16" stroke-opacity="0.8" transform="translate(2 3)"/><path d="${majLit}" stroke="#ECEDEF" stroke-width="12"/>`;
  // the yellow 12 o'clock index (the wheel's top-centre marker, K12): lit at the shift
  g += `<path d="${seg(250, 266, 0)}" stroke="${(s.shift || s.limiter) ? C.yelHot : C.yelPrint}" stroke-opacity="${(s.shift || s.limiter) ? 1 : 0.55}" stroke-width="7"/>`;
  // numerals: static grey print, brighten once the needle has passed them
  for (let k = 0; k <= 10; k++) {
    const [x, y] = P(182, phi(k * 1000));
    const passed = s.rpm >= k * 1000 && s.rpm > 1200;
    g += T(String(k), TW, 700, 50, passed ? '#D8DADE' : C.stat, x, y);
  }
  g += T('1/min × 1000', MONO, 400, 15, C.statDim, CX, CY + 228);

  // face: model script, the digital window
  g += T('GT3 RS', TW, 400, 34, '#43464B', CX, CY - 62, 'middle', 'font-style="italic" letter-spacing="2"');
  g += `<g clip-path="url(#face)"><rect x="${CX - 150}" y="${CY + 36}" width="300" height="114" fill="${C.navy}"/>`;
  g += `<rect x="${CX - 150}" y="${CY + 36}" width="300" height="2" fill="#1A2034"/></g>`;
  // speed (rank 2) left, gear (rank 1) centre-right, delta-v to the shift on the right
  g += T(String(s.speed), TW, 600, 62, C.live, CX - 62, CY + 80, 'middle', 'font-feature-settings="tnum"');
  g += T('mph', MONO, 400, 17, C.stat, CX - 62, CY + 122);
  g += T(s.gear, TW, 700, 104, C.ink, CX + 48, CY + 92);
  if (s.shift || s.limiter) g += `<rect x="${CX + 22}" y="${CY + 140}" width="52" height="6" rx="3" fill="${C.yelHot}"/>`;
  if (false) { g += T(s.dv, TW, 600, 26, '#B9BDC4', CX + 118, CY + 76); g += T('Δv', MONO, 400, 14, C.statDim, CX + 118, CY + 104); }

  // needle and the machined hub
  const d = phi(Math.max(0, Math.min(TOP, s.rpm)));
  const [tx, ty] = P(240, d), [bx, by] = P(-44, d);
  const [l1x, l1y] = P(6, d - 90), [l2x, l2y] = P(6, d + 90);
  g += `<path d="M${f(bx)} ${f(by)}L${f(tx)} ${f(ty)}" stroke="${C.needle}" stroke-width="12" opacity="0.35" filter="url(#glow)"/>`;
  g += `<path d="M${f(bx + (l1x - CX))} ${f(by + (l1y - CY))}L${f(tx)} ${f(ty)}L${f(bx + (l2x - CX))} ${f(by + (l2y - CY))}Z" fill="url(#needle)"/>`;
  g += `<path d="M${f(bx)} ${f(by)}L${f(CX)} ${f(CY)}" stroke="#1E1F22" stroke-width="10" stroke-linecap="round"/>`;
  g += `<circle cx="${CX}" cy="${CY}" r="27" fill="#0B0B0C"/><circle cx="${CX}" cy="${CY}" r="23" fill="url(#hub)"/>`;
  g += `<circle cx="${CX}" cy="${CY}" r="23" fill="none" stroke="#C9CCD1" stroke-opacity="0.6" stroke-width="1"/>`;
  return g;
}

// --- left screen: Track Screen tyres page (tyre temperature replaces pressure, as the 992.2 page) + fuel ---
function tyres(s) {
  const cx = 1407, cy = 1790; let g = '';
  g += T('Track', TW, 600, 30, C.stat, cx, 1636);
  // top-down 911 silhouette: rounded body, glasshouse, four tyres
  g += `<path d="M${cx - 44} ${cy - 104}q44 -24 88 0l6 70q4 60 -2 120q-46 22 -96 0q-6 -60 -2 -120z" fill="#15171B" stroke="#3A3D43" stroke-width="2"/>`;
  g += `<path d="M${cx - 30} ${cy - 40}q30 -12 60 0l2 64q-32 10 -64 0z" fill="#090A0C" stroke="#2C2F34" stroke-width="1.5"/>`;
  const tyre = (x, y, t) => {
    const col = t < 70 ? C.blue : t > 105 ? C.warn : C.live;
    return `<rect x="${x - 10}" y="${y - 24}" width="20" height="48" rx="6" fill="${t < 70 ? '#1C2B45' : t > 105 ? '#3D2A10' : '#2A2C31'}"/>` +
      (()=>{const rx=x + (x < cx ? -92 : 92), rr=40, fr=Math.max(0,Math.min(1,(t-30)/100));return '<path d="'+arc(rr,-135,135,rx,y)+'" stroke="#26324A" stroke-width="7" fill="none"/>'+'<path d="'+arc(rr,-135,-135+270*fr,rx,y)+'" stroke="'+col+'" stroke-width="7" fill="none" stroke-linecap="round"/>'+T(String(t), TW, 700, 34, '#F2F3F5', rx, y, 'middle', 'font-feature-settings="tnum"');})();
  };
  g += tyre(cx - 56, cy - 70, s.tyre[0]) + tyre(cx + 56, cy - 70, s.tyre[1]) + tyre(cx - 56, cy + 74, s.tyre[2]) + tyre(cx + 56, cy + 74, s.tyre[3]);
  g += T('°C', MONO, 400, 15, C.statDim, cx, cy + 128);
  // fuel
  const fw = 260, fx = cx - fw / 2, fy = 1968;
  g += `<rect x="${fx}" y="${fy}" width="${fw}" height="8" rx="4" fill="#1A1C20"/><rect x="${fx}" y="${fy}" width="${f(fw * s.fuel)}" height="8" rx="4" fill="${s.fuel < 0.15 ? C.warn : '#A9ADB4'}"/>`;
  g += T('FUEL', MONO, 400, 15, C.statDim, fx, fy - 20, 'start') + T(`${Math.round(s.fuel * 100)}%`, TW, 600, 24, '#B9BDC4', fx + fw, fy - 22, 'end');
  return g;
}

// --- right screen: the Chrono lap page (the 992's stopwatch page), free-roam fallback ---
function chrono(s) {
  const cx = 2432, cy = 1800, r = 116; let g = '';
  let tk = '';
  for (let i = 0; i < 60; i++) { const a = i * 6 * Math.PI / 180, r0 = i % 5 === 0 ? r - 16 : r - 8; tk += `M${f(cx + r0 * Math.sin(a))} ${f(cy - r0 * Math.cos(a))}L${f(cx + r * Math.sin(a))} ${f(cy - r * Math.cos(a))}`; }
  g += `<path d="${tk}" stroke="${C.statDim}" stroke-width="2"/>`;
  if (s.lap) {
    g += `<path d="${arc(r + 10, 0, 359.9 * s.lap.prog, cx, cy)}" stroke="#C9CCD2" stroke-width="4" fill="none" stroke-linecap="round"/>`;
    g += T(s.lap.time, TW, 600, 54, C.live, cx, cy - 8, 'middle', 'font-feature-settings="tnum"');
    const dcol = s.lap.delta.startsWith('−') ? C.go : C.warn;
    g += T(s.lap.delta, TW, 700, 36, dcol, cx, cy + 46, 'middle', 'font-feature-settings="tnum"');
    g += T(`LAP ${s.lap.n}`, MONO, 700, 17, C.stat, cx - 120, 1966, 'start') + T(`BEST ${s.lap.best}`, MONO, 400, 17, C.stat, cx + 120, 1966, 'end');
  } else {
    g += T(s.elapsed, TW, 600, 54, C.live, cx, cy - 8, 'middle', 'font-feature-settings="tnum"');
    g += T('FREE ROAM', MONO, 400, 17, C.stat, cx, cy + 44);
  }
  g += T('Chrono', TW, 600, 30, C.stat, cx, 1626);
  g += T('TRACK', TW, 700, 28, C.statDim, cx, 2006);
  return g;
}

const S = {
  '01_idle': { rpm: 900, gear: 'N', speed: 0, tyre: [41, 41, 39, 40], fuel: 0.82, elapsed: 'T+ 04:12' },
  '02_mid_cruise': { rpm: 5200, gear: '4', speed: 118, dv: '+73', tyre: [82, 84, 88, 90], fuel: 0.64, lap: { time: '0:48.2', delta: '−0.38', n: 3, best: '1:41.9', prog: 0.47 } },
  '03_build_up': { rpm: 7900, gear: '5', speed: 146, dv: '+6', tyre: [91, 93, 97, 99], fuel: 0.63, lap: { time: '1:02.7', delta: '−0.22', n: 3, best: '1:41.9', prog: 0.61 } },
  '04_shift': { rpm: 8450, gear: '5', speed: 151, shift: true, tyre: [92, 94, 98, 101], fuel: 0.63, lap: { time: '1:03.9', delta: '−0.19', n: 3, best: '1:41.9', prog: 0.62 } },
  '05_limiter': { rpm: 8700, gear: '5', speed: 152, limiter: true, tyre: [92, 94, 99, 102], fuel: 0.63, lap: { time: '1:04.4', delta: '−0.12', n: 3, best: '1:41.9', prog: 0.63 } },
  '06_drift_braking': { rpm: 7100, gear: '3', speed: 74, dv: '+14', tyre: [98, 112, 104, 118], fuel: 0.12, lap: { time: '1:21.5', delta: '+0.21', n: 3, best: '1:41.9', prog: 0.8 } },
};
fs.mkdirSync(OUT, { recursive: true });
for (const [k, s] of Object.entries(S)) {
  const svg = `<svg xmlns="http://www.w3.org/2000/svg" width="3840" height="2160" viewBox="0 0 3840 2160"><rect width="3840" height="2160" fill="#000"/>${DEFS}${housing()}${assistBars(s)}${dial(s)}<g transform="translate(1615 0) skewY(-3.3) translate(-1615 0)">${tyres(s)}</g><g transform="translate(2225 0) skewY(3.3) translate(-2225 0)">${chrono(s)}</g></svg>`;
  fs.writeFileSync(`${OUT}/${k}.svg`, svg);
}
console.log('ok');
