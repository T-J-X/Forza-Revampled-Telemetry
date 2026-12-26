// GlyphDotMatrix Penpot board R2 generator (scratch tool, not a repo file). Proposal A only.
// R2 answers orch-reviewers' r1 FINDINGS.md: real HDSP package for speed, epoxy gear module with
// flat grey diffused lenses, rev bar head/body/scale/redline, dimmer dyno, 5x7 PI/AWD, no board leftovers.
import { writeFileSync } from 'node:fs';
const OUT = process.argv[2];
const f2 = (n) => (+n).toFixed(2);
const G = {
  '0': ['01110', '10001', '10001', '10001', '10001', '10001', '01110'],
  '1': ['00100', '01100', '10100', '00100', '00100', '00100', '11111'],
  '2': ['01110', '10001', '00001', '00010', '00100', '01000', '11111'],
  '3': ['01110', '10001', '00001', '00110', '00001', '10001', '01110'],
  '4': ['00010', '00110', '01010', '10010', '11111', '00010', '00010'],
  '5': ['11111', '10000', '11110', '00001', '00001', '00001', '11110'],
  '6': ['00110', '01000', '10000', '11110', '10001', '10001', '01110'],
  '7': ['11111', '00001', '00010', '00100', '01000', '01000', '01000'],
  '8': ['01110', '10001', '10001', '01110', '10001', '10001', '01110'],
  '9': ['01110', '10001', '10001', '01111', '00001', '00010', '01100'],
  'N': ['10001', '11001', '10101', '10011', '10001', '10001', '10001'],
  'R': ['11110', '10001', '10001', '11110', '10100', '10010', '10001'],
  'A': ['01110', '10001', '10001', '11111', '10001', '10001', '10001'],
  'W': ['10001', '10001', '10001', '10101', '10101', '10101', '01010'],
  'D': ['11100', '10010', '10001', '10001', '10001', '10010', '11100'],
  'P': ['11110', '10001', '10001', '11110', '10000', '10000', '10000'],
  'I': ['01110', '00100', '00100', '00100', '00100', '00100', '01110'],
  ' ': ['00000', '00000', '00000', '00000', '00000', '00000', '00000'],
};
const txt = (x, y, size, str, o = {}) => `<text x="${f2(x)}" y="${f2(y)}" font-family="Titillium Web" font-weight="${o.w || 600}" font-size="${size}" fill="${o.fill || '#66666C'}" text-anchor="${o.anchor || 'middle'}"${o.ls ? ` letter-spacing="${o.ls}"` : ''}>${str}</text>`;
// Yellow 583 nm LED family (proposal A); HE-red shift lamps.
const Y = { body: '#FAC524', core: '#FFFBE6', halo: '#FAC524' };
const RD = { body: '#FF2A14', core: '#FFE8DE', halo: '#FF2A14' };
const BRK = { body: '#FF8A1A', core: '#FFE6C8', halo: '#FF8A1A' };
// scale a hex colour's intensity (stands in for Color::intensity; no alpha dimming of lit parts)
const I = (hex, k) => '#' + [1, 3, 5].map(i => Math.round(parseInt(hex.slice(i, i + 2), 16) * k).toString(16).padStart(2, '0')).join('').toUpperCase();

// round diffused LED lens (epoxy modules): lit = body + hot core, halo kept inside the lens
function lens(x, y, d, c, k = 1) {
  const r = d / 2;
  return `<circle cx="${f2(x)}" cy="${f2(y)}" r="${f2(r)}" fill="${I(c.body, k)}"/>` + (k >= 1 ? `<circle cx="${f2(x)}" cy="${f2(y)}" r="${f2(r * 0.62)}" fill="${c.core}" filter="url(#core)"/>` : '');
}
// unlit TA07-style lens: flat grey diffused face, no catchlight
const lensOff = (x, y, d) => `<circle cx="${f2(x)}" cy="${f2(y)}" r="${f2(d / 2)}" fill="#202022"/><circle cx="${f2(x)}" cy="${f2(y)}" r="${f2(d / 2)}" fill="none" stroke="#0A0A0B" stroke-width="1.2"/>`;
// HP square die: lit = white-hot core in a yellow body; unlit = blue-grey die on a gold pad
function dieOn(x, y, s) { const h = s / 2; return `<rect x="${f2(x - h - 2.5)}" y="${f2(y - h - 2.5)}" width="${f2(s + 5)}" height="${f2(s + 5)}" rx="3" fill="${Y.halo}" fill-opacity="0.45" filter="url(#dieGlow)"/><rect x="${f2(x - h)}" y="${f2(y - h)}" width="${s}" height="${s}" rx="2" fill="${Y.body}"/><rect x="${f2(x - h * 0.55)}" y="${f2(y - h * 0.55)}" width="${f2(s * 0.55)}" height="${f2(s * 0.55)}" rx="1.5" fill="${Y.core}"/>`; }
function dieOff(x, y, s) { const h = s / 2; return `<rect x="${f2(x - h - 1.5)}" y="${f2(y - h - 1.5)}" width="${f2(s + 3)}" height="${f2(s + 3)}" rx="1.5" fill="#17140E"/><rect x="${f2(x - h)}" y="${f2(y - h)}" width="${s}" height="${s}" rx="1.5" fill="#121318"/>`; }

// r7 (GlyphDotMatrix build chat, Lead · Design RL1 ruling 2026-12-16): the 11 super-dots are gone.
// The revs live in the bar: build-up = the yellow fill; shift = the red zone lit steady from
// shift_rpm with a white-hot head; limiter = one white-hot element (the middle-row lenses of the
// bar's last three columns, 14 px tall) strobing at 10 Hz over the steady red zone. The steady cue
// at the gear (RL20) is the gear window's rim lit HE red from the shift point through the limiter.
// The gear stays yellow in every state (7:1 at a glance). PI is unverified telemetry: the logo zone
// takes its place.
const SHIFT = 7000, LIMIT = 7800;
const WHITE = { body: '#FFF4E0', core: '#FFFFFF', halo: '#FFE9C8' };
const mix = (a, b, t) => '#' + [1, 3, 5].map(i => Math.round(parseInt(a.slice(i, i + 2), 16) * (1 - t) + parseInt(b.slice(i, i + 2), 16) * t).toString(16).padStart(2, '0')).join('').toUpperCase();
const lin = (v) => { v /= 255; return v <= 0.04045 ? v / 12.92 : ((v + 0.055) / 1.055) ** 2.4; };
const lumHex = (h) => 0.2126 * lin(parseInt(h.slice(1, 3), 16)) + 0.7152 * lin(parseInt(h.slice(3, 5), 16)) + 0.0722 * lin(parseInt(h.slice(5, 7), 16));
const emberBody = mix('#FF2A14', '#FFF4E0', 0.5);
const emberK = 0.5 * lumHex('#FF2A14') / lumHex(emberBody); // linear luminance ratio, as the code (RL19)
const EMBER = { body: I(emberBody, Math.cbrt(emberK) ** 1.25), core: I('#FFF4E0', Math.cbrt(emberK) ** 1.25), halo: '#FFE9C8' }; // R0 fix 2 + RL19 condition: warm ember at half the red lens's luminance

function gearModule(st) {
  // single-character 5x7 epoxy module (TA07/TA12 class): matte black moulded body, flat grey diffused lenses
  let s = `<rect x="1812" y="1600" width="216" height="288" rx="6" fill="url(#epoxy)"/>`;
  s += `<rect x="1812" y="1600" width="216" height="1.5" fill="#34343A"/><rect x="1820" y="1608" width="200" height="272" rx="3" fill="#0C0C0E"/>`;
  if (st.rpm >= SHIFT) {
    // the window rim as a light pipe: 3 px HE red, 10 px spill, steady (never strobed)
    s += `<rect x="1816" y="1604" width="208" height="280" rx="6" fill="none" stroke="${I(RD.body, 0.22)}" stroke-width="10" filter="url(#core)"/>`;
    s += `<rect x="1816" y="1604" width="208" height="280" rx="6" fill="none" stroke="${RD.body}" stroke-width="3"/>`;
  }
  const g = G[st.gear];
  for (let r = 0; r < 7; r++) for (let c = 0; c < 5; c++) {
    const x = 1860 + c * 30, y = 1654 + r * 30;
    s += `<circle cx="${x}" cy="${y}" r="13.5" fill="#060607"/>`;
    s += g[r][c] === '1' ? lens(x, y, 24, Y) : lensOff(x, y, 24);
  }
  return s;
}

function speedPackage(st) {
  // HP HDSP-2000-class 4-character package: glass lid over dark ceramic, square dice on gold pads,
  // gold bond wires, a driver die between the characters of each pair (ref_34, ref_07, ref_20)
  const x0 = 2036, y0 = 1700, W = 376, H = 160, p = 14, die = 11.5, cw = 5 * p, dg = 22, pg = 24;
  let s = `<rect x="${x0}" y="${y0}" width="${W}" height="${H}" rx="6" fill="url(#lidEdge)"/>`;
  s += `<rect x="${x0 + 5}" y="${y0 + 5}" width="${W - 10}" height="${H - 10}" rx="4" fill="#15121B"/>`;
  const str = String(st.speed).padStart(4, ' ');
  // pair layout: [c0][drv][c1]  gap  [c2][drv][c3]
  const X0 = x0 + 14, X = [X0, X0 + cw + dg, X0 + 2 * cw + dg + pg, X0 + 3 * cw + 2 * dg + pg];
  const top = y0 + 38;
  for (let i = 0; i < 4; i++) {
    const g = G[str[i]];
    // gold pads and bond wires above and below the character
    for (let c = 0; c < 5; c++) {
      const px = X[i] + c * p + p / 2;
      s += `<rect x="${f2(px - 3)}" y="${y0 + 14}" width="6" height="9" fill="#6B5524"/><rect x="${f2(px - 3)}" y="${y0 + H - 23}" width="6" height="9" fill="#6B5524"/>`;
      s += `<path d="M${f2(px)},${y0 + 22} Q${f2(px + 4)},${y0 + 30} ${f2(px + 2)},${top - 4}" fill="none" stroke="#8A7030" stroke-width="0.9" stroke-opacity="0.8"/>`;
    }
    for (let r = 0; r < 7; r++) for (let c = 0; c < 5; c++) {
      const dx = X[i] + c * p + p / 2, dy = top + r * p;
      s += g[r][c] === '1' ? dieOn(dx, dy, die) : dieOff(dx, dy, die);
    }
  }
  // driver dice between the characters of each pair, with fanned bond wires
  for (const dx of [X[0] + cw + 1, X[2] + cw + 1]) {
    s += `<rect x="${dx}" y="${top - 2}" width="20" height="${7 * p}" fill="#1A1B1E"/><rect x="${dx + 3}" y="${top + 2}" width="14" height="${7 * p - 8}" fill="url(#ic)"/>`;
    for (let k = 0; k < 7; k++) s += `<line x1="${dx}" y1="${top + 4 + k * p}" x2="${dx - 6}" y2="${top + 8 + k * p}" stroke="#8A7030" stroke-width="0.8"/><line x1="${dx + 20}" y1="${top + 4 + k * p}" x2="${dx + 26}" y2="${top + 8 + k * p}" stroke="#8A7030" stroke-width="0.8"/>`;
  }
  // glass lid sheen (one forward-tilted sheet)
  s += `<rect x="${x0 + 5}" y="${y0 + 5}" width="${W - 10}" height="${H - 10}" rx="4" fill="url(#lidSheen)"/>`;
  s += txt(x0 + W / 2, y0 + H + 34, 30, 'km/h', { fill: '#7A7A80', w: 600 });
  return s;
}

function revBar(st) {
  let s = `<rect x="1330" y="1922" width="1180" height="70" rx="3" fill="#09090A"/><rect x="1330" y="1922" width="1180" height="1.5" fill="#26262A"/><rect x="1330" y="1994" width="1180" height="22" rx="3" fill="#09090A"/>`;
  for (let m = 1; m < 8; m++) s += `<rect x="${1337 + m * 144 - 1}" y="1924" width="2" height="68" fill="#000"/>`;
  const idle = 800, max = 8000, red = SHIFT;
  const col = (rpm) => Math.round((rpm - idle) / (max - idle) * 64);
  const lit = Math.max(0, Math.min(64, col(st.rpm))), redCol = col(red), peakCol = col(st.peak);
  const shift = st.rpm >= SHIFT, limiter = st.rpm >= LIMIT;
  for (let k = 0; k < 64; k++) {
    const x = 1346 + 18 * k, isRed = k >= redCol;
    for (const y of [1942, 1960, 1978]) {
      const strobeEl = limiter && k >= 62 && y === 1960; // R0 fix 1: two columns, 32 x 14 px
      if (strobeEl) {
        s += st.strobeOn ? `<circle cx="${x}" cy="${y}" r="10" fill="${WHITE.halo}" fill-opacity="0.5" filter="url(#core)"/>` + lens(x, y, 14, WHITE) : lens(x, y, 14, EMBER); // R0 fix 2: off phase keeps an 18% warm-white ember (limiter only)
      } else if (shift && isRed) {
        // shift and limiter: the whole red zone lit steady
        s += lens(x, y, 14, RD);
      } else if (k < lit) {
        const head = k >= lit - 2, c = isRed ? RD : Y;
        s += head ? lens(x, y, 14, shift ? WHITE : c) : lens(x, y, 14, c, (c === RD || k <= peakCol) ? 0.75 : 0.5);
      } else if (lit === 0 && k === 0) { s += lens(x, y, 14, Y, 0.55); } else s += isRed ? `<circle cx="${x}" cy="${y}" r="7" fill="#2A1010"/>` : lensOff(x, y, 14);
    }
    const bOn = k < Math.round(st.brake * 64);
    s += bOn ? lens(x, 2005, 14, BRK) : lensOff(x, 2005, 14);
  }
  s += txt(1318, 2013, 24, 'BRK', { anchor: 'end', fill: '#7A7A80', w: 600 });
  // printed scale on the panel under the strip: x1000 rpm, red from 7
  for (let r = 1; r <= 8; r++) { const x = 1346 + 18 * col(r * 1000); s += txt(x, 2058, 28, r, { fill: r >= 7 ? '#A8342A' : '#7A7A80', w: 600 }); }
  s += txt(1318, 2058, 15, 'x1000 r/min', { anchor: 'end', fill: '#7A7A80', w: 600 });
  return s;
}

function dyno(st) {
  let s = '';
  const Pf = (x) => Math.max(0, Math.sin(Math.min(1, x / 0.82) * Math.PI / 2) * (x > 0.82 ? 1 - (x - 0.82) * 1.6 : 1));
  const Tf = (x) => 0.62 + 0.22 * Math.sin(Math.min(1, x / 0.5) * Math.PI / 2) - (x > 0.62 ? (x - 0.62) * 0.9 : 0);
  let peakC = 0, peakV = 0;
  for (let c = 0; c < 64; c++) {
    const x = c / 63, pr = Math.round(Pf(x) * 22); if (pr > peakV) { peakV = pr; peakC = c; }
    for (let r = 0; r < pr; r++) s += `<circle cx="${1250 + 8 * c}" cy="${1824 - 8 * r}" r="3" fill="${I(Y.body, r === pr - 1 ? 0.58 : 0.75)}"/>`;
    const tr = Math.round(Tf(x) * 22);
    s += `<circle cx="${1250 + 8 * c}" cy="${1824 - 8 * tr}" r="2.6" fill="none" stroke="${I('#FF8A1A', 0.66)}" stroke-width="1.4"/>`;
  }
  for (let i = -1; i <= 1; i++) s += `<circle cx="${1250 + 8 * (peakC + i)}" cy="${1824 - 8 * (peakV + 1 + (i === 0 ? 1 : 0))}" r="3" fill="${I(Y.body, 0.6)}"/>`;
  const oc = Math.round((st.rpm - 800) / 7200 * 63), orow = Math.round(Pf(oc / 63) * 22 * st.throttle);
  for (const [dx, dy] of [[0, 0], [1, 0], [0, 1], [1, 1]]) s += `<circle cx="${1250 + 8 * (oc + dx)}" cy="${1824 - 8 * (orow + dy)}" r="3.2" fill="${I(Y.body, 0.68)}"/>`;
  s += txt(1250, 1862, 16, 'POWER ●   TORQUE ○   learned at full throttle', { anchor: 'start', fill: '#7A7A80', w: 600 });
  return s;
}

function cellGlyph(ch, x0, y0, p, d, k) {
  // a small 5x7 character on its own cells (shy column): lit dots in the LED colour, unlit cells dark
  const g = G[ch] || G[' ']; let s = '';
  for (let r = 0; r < 7; r++) for (let c = 0; c < 5; c++) {
    const x = x0 + c * p, y = y0 + r * p;
    s += g[r][c] === '1' ? `<rect x="${f2(x - d / 2)}" y="${f2(y - d / 2)}" width="${d}" height="${d}" rx="1" fill="${I(Y.body, k)}"/>` : `<rect x="${f2(x - d / 2)}" y="${f2(y - d / 2)}" width="${d}" height="${d}" rx="1" fill="#141418"/>`;
  }
  return s;
}
function shyColumn(st) {
  // logo zone (2432, 1587, 192 x 96) in static ink, then DRIVE
  let s = `<rect x="2432" y="1587" width="192" height="96" fill="none" stroke="#1A1A1E" stroke-width="1" stroke-dasharray="4 4"/>`;
  s += txt(2528, 1644, 26, 'BRAND', { fill: '#5E5E64', w: 600, ls: 4 });
  s += txt(2432, 1712, 16, 'DRIVE', { anchor: 'start', fill: '#6A6A70' });
  for (let i = 0; i < 3; i++) s += cellGlyph(st.drive[i], 2436 + i * 48, 1728, 8, 6.4, 0.5);
  // boost column, labelled
  s += txt(1217, 1690, 22, 'BST', { fill: '#7A7A80', w: 600 });
  for (let i = 0; i < 9; i++) { const y = 1832 - i * 16.5, on = i < Math.round(Math.max(0, st.boost) / 1.5 * 9); s += on ? lens(1217, y, 10, Y, 0.8) : lensOff(1217, y, 10); }
  return s;
}

const DEFS = `<defs>
<filter id="core" x="-0.5" y="-0.5" width="2" height="2"><feGaussianBlur stdDeviation="1.6"/></filter>
<filter id="dieGlow" x="-0.6" y="-0.6" width="2.2" height="2.2"><feGaussianBlur stdDeviation="2"/></filter>
<filter id="lamp" x="-1" y="-1" width="3" height="3"><feGaussianBlur stdDeviation="5"/></filter>
<linearGradient id="epoxy" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#151518"/><stop offset="1" stop-color="#0A0A0C"/></linearGradient>
<linearGradient id="lidEdge" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#4A4458"/><stop offset="0.08" stop-color="#221E2A"/><stop offset="1" stop-color="#16131C"/></linearGradient>
<linearGradient id="lidSheen" x1="0" y1="0" x2="0.35" y2="1"><stop offset="0" stop-color="#FFFFFF" stop-opacity="0.20"/><stop offset="0.16" stop-color="#FFFFFF" stop-opacity="0.08"/><stop offset="0.22" stop-color="#FFFFFF" stop-opacity="0"/><stop offset="0.8" stop-color="#FFFFFF" stop-opacity="0"/><stop offset="1" stop-color="#FFFFFF" stop-opacity="0.04"/></linearGradient>
<pattern id="ic" width="4" height="4" patternUnits="userSpaceOnUse"><rect width="4" height="4" fill="#1E1F23"/><rect width="2" height="1" fill="#2A2B30"/><rect y="2" x="2" width="2" height="1" fill="#141518"/></pattern>
</defs>`;

const STATES = {
  '01_idle': { rpm: 850, gear: 'N', speed: 0, peak: 6700, brake: 0, boost: 0, throttle: 0.05, pi: 'A800', drive: 'AWD' },
  '02_mid_cruise': { rpm: 4300, gear: '4', speed: 118, peak: 6700, brake: 0, boost: 0.6, throttle: 0.45, pi: 'A800', drive: 'AWD' },
  '03_redline_strobe': { rpm: 7850, gear: '5', speed: 214, peak: 6700, brake: 0, boost: 1.2, throttle: 1, pi: 'A800', drive: 'AWD', strobeOn: true },
  '04_drift_braking': { rpm: 6400, gear: '3', speed: 96, peak: 6700, brake: 0.7, boost: 0, throttle: 0.2, pi: 'A800', drive: 'AWD' },
  'h1_shift_held': { rpm: 7300, gear: '5', speed: 201, peak: 6700, brake: 0, boost: 1.2, throttle: 1, pi: 'A800', drive: 'AWD' },
  'h2_limiter_off': { rpm: 7850, gear: '5', speed: 214, peak: 6700, brake: 0, boost: 1.2, throttle: 1, pi: 'A800', drive: 'AWD', strobeOn: false },
};
for (const [name, st] of Object.entries(STATES)) {
  let s = `<svg xmlns="http://www.w3.org/2000/svg" width="3840" height="2160" viewBox="0 0 3840 2160">${DEFS}<rect width="3840" height="2160" fill="#000"/>`;
  s += dyno(st) + gearModule(st) + speedPackage(st) + revBar(st) + shyColumn(st);
  s += `</svg>`;
  const html = `<!doctype html><html><head><meta charset="utf-8"><link href="https://fonts.googleapis.com/css2?family=Titillium+Web:wght@400;600&display=block" rel="stylesheet"><style>html,body{margin:0;background:#000}</style></head><body>${s}</body></html>`;
  writeFileSync(`${OUT}/${name}.svg`, s);
  writeFileSync(`${OUT}/${name}.html`, html);
}
console.log('ok');
