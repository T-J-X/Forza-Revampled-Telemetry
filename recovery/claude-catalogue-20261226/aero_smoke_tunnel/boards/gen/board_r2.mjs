// AeroSmokeTunnel board r2 composer (scratch tool, not a repo file).
// One 3840x2160 HTML per state, the dash at its true cockpit anchor (1920, 1835), envelope 1440x560.
// The lit-smoke plate in the window is plate.mjs's exact stream-function render, placed 1:1.
// Usage: node board_r2.mjs <outdir>
import { writeFileSync, mkdirSync } from 'node:fs';
const OUT = process.argv[2]; mkdirSync(OUT, { recursive: true });
const ROOT = 'file:///C:/Users/Terry/Documents/FOV%20and%20Dash%20digtal%20clusters/assets/fonts/';
const PLATES = 'file:///D:/FH6/dashes/aero_smoke_tunnel/boards/r2/plates/';
const f = (n) => (+n).toFixed(1);

// ---- geometry (4K px) ----
const ENV = [1200, 1555, 2640, 2115];
const WIN = [1430, 1665, 980, 430];           // flow window x, y, w, h
const CAR = [1920, 1880];                      // car centre = window centre
const HEAD = { y: 1622, x0: 1230, x1: 2412, r: 30, xd: 2442, yd: 1880 }; // ribbon path
const NOZ = Array.from({ length: 11 }, (_, k) => 1920 + (k - 5) * 52);
const GEAR = { x: 2533, base: 1885, cap: 200 }, SPEED = { x: 2533, base: 2040, cap: 112 };
// levels (relative luminance in comments)
const PRINT = '#767676';   // 0.181 static print
const SHY = '#4A4A4A';     // 0.068 shy label
const GOLD = '#967434';    // 0.19 Porsche crest gold, static brand tint (car rim, wordmark)
const TRACK = '#1C1F22';   // 0.013 ribbon rest track
const RED = '#9A2418';     // 0.07 static red sector
const AMBER = '#FFB000';   // shift colour (live)

// ribbon path: header straight, quarter turn, down the gear console's jamb
const Lstr = HEAD.x1 - HEAD.x0, Larc = Math.PI * HEAD.r / 2, Ldn = HEAD.yd - (HEAD.y + HEAD.r);
const LEN = Lstr + Larc + Ldn;
function at(u) { // u in [0,1] along the path -> [x, y, angle]
  let d = u * LEN;
  if (d <= Lstr) return [HEAD.x0 + d, HEAD.y, 0];
  d -= Lstr;
  if (d <= Larc) { const t = d / HEAD.r; return [HEAD.x1 + HEAD.r * Math.sin(t), HEAD.y + HEAD.r * (1 - Math.cos(t)), t]; }
  d -= Larc; return [HEAD.x1 + HEAD.r, HEAD.y + HEAD.r + d, Math.PI / 2];
}
// a ribbon segment from u0 to u1 as a filled polygon, thickness 7 -> 14 px along the whole path
function band(u0, u1, off = 0, thick = null) {
  const n = Math.max(2, Math.ceil((u1 - u0) * 300)); const L = [], R = [];
  for (let i = 0; i <= n; i++) {
    const u = u0 + (u1 - u0) * i / n; const [x, y, a] = at(u); const w = (thick ?? (7 + 7 * u)) / 2;
    const nx = -Math.sin(a) * -1, ny = Math.cos(a) * -1; // normal pointing up/outward
    const cx = x + nx * off, cy = y + ny * off;
    L.push([cx + nx * w, cy + ny * w]); R.push([cx - nx * w, cy - ny * w]);
  }
  return 'M' + [...L, ...R.reverse()].map((p) => `${f(p[0])},${f(p[1])}`).join(' L') + 'Z';
}

// plan-view sports car, 180 x 72, nose up, local coords (x = eta, y = xi)
const half = [[0, -90], [9, -89.5], [17, -87], [23, -82], [27, -74], [30, -62], [31.5, -52], [30.5, -42], [29, -34], [29.5, -20], [31, -6], [33.5, 8], [35.5, 22], [36, 36], [35.5, 52], [33.5, 66], [30, 77], [24, 85], [14, 89], [0, 90]];
const carPath = (() => { const pts = [...half, ...half.slice(1, -1).reverse().map(([x, y]) => [-x, y])]; return 'M' + pts.map(([x, y]) => `${f(x)},${y}`).join(' L') + 'Z'; })();
const glass = 'M0,-30 L14,-28 L20,-16 L21,8 L18,26 L0,30 L-18,26 L-21,8 L-20,-16 L-14,-28Z';
const rearGlass = 'M0,40 L15,42 L17,52 L0,55 L-17,52 L-15,42Z';

function state(s) {
  const lim = s.limiter, shift = s.shift, u = Math.min(1, s.rpm / lim), uShift = shift / lim;
  const stage1 = 0.75 * shift; // build-up starts at 0.75 x shift_rpm
  const nLit = s.onLimiter || s.rpm >= shift ? 11 : s.rpm <= stage1 ? 0 : Math.floor(11 * (s.rpm - stage1) / (shift - stage1));
  const atShift = s.rpm >= shift;
  let svg = '';
  svg += `<defs>
    <linearGradient id="frame" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#17191C"/><stop offset="0.5" stop-color="#0E0F11"/><stop offset="1" stop-color="#090A0B"/></linearGradient>
    <linearGradient id="console" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#0B0C0E"/><stop offset="1" stop-color="#060707"/></linearGradient>
    <linearGradient id="edge" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#34383D"/><stop offset="1" stop-color="#15171A"/></linearGradient>
    <linearGradient id="fill" x1="${HEAD.x0}" y1="0" x2="${HEAD.xd}" y2="0" gradientUnits="userSpaceOnUse"><stop offset="0" stop-color="#A9B1B8"/><stop offset="1" stop-color="#CDD4DA"/></linearGradient>
    <linearGradient id="sheet" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#C9D3DC" stop-opacity="0.10"/><stop offset="1" stop-color="#C9D3DC" stop-opacity="0"/></linearGradient>
    <linearGradient id="clay" x1="0" y1="0" x2="1" y2="0"><stop offset="0" stop-color="#2C2E31"/><stop offset="0.45" stop-color="#1A1B1D"/><stop offset="1" stop-color="#0F1011"/></linearGradient>
    <linearGradient id="glassG" x1="0" y1="0" x2="1" y2="1"><stop offset="0" stop-color="#20262C"/><stop offset="1" stop-color="#07090A"/></linearGradient>
    <radialGradient id="noz"><stop offset="0" stop-color="#FFF6EA"/><stop offset="0.35" stop-color="${AMBER}" stop-opacity="0.9"/><stop offset="1" stop-color="${AMBER}" stop-opacity="0"/></radialGradient>
    <radialGradient id="nozShift"><stop offset="0" stop-color="#FFD27A"/><stop offset="0.4" stop-color="${AMBER}" stop-opacity="0.75"/><stop offset="1" stop-color="${AMBER}" stop-opacity="0"/></radialGradient>
    <radialGradient id="nozBuild"><stop offset="0" stop-color="#E9EEF2"/><stop offset="0.4" stop-color="#AEB8C0" stop-opacity="0.6"/><stop offset="1" stop-color="#AEB8C0" stop-opacity="0"/></radialGradient>
    <clipPath id="win"><rect x="${WIN[0]}" y="${WIN[1]}" width="${WIN[2]}" height="${WIN[3]}" rx="8"/></clipPath>
  </defs>`;
  // ---- the frame: one machined graphite piece, window cut out, consoles either side ----
  svg += `<path fill-rule="evenodd" fill="url(#frame)" d="M${ENV[0] + 22},1562 H${ENV[2] - 22} Q${ENV[2]},1562 ${ENV[2]},1584 V2088 Q${ENV[2]},2110 ${ENV[2] - 22},2110 H${ENV[0] + 22} Q${ENV[0]},2110 ${ENV[0]},2088 V1584 Q${ENV[0]},1562 ${ENV[0] + 22},1562Z M${WIN[0] + 8},${WIN[1]} H${WIN[0] + WIN[2] - 8} Q${WIN[0] + WIN[2]},${WIN[1]} ${WIN[0] + WIN[2]},${WIN[1] + 8} V${WIN[1] + WIN[3] - 8} Q${WIN[0] + WIN[2]},${WIN[1] + WIN[3]} ${WIN[0] + WIN[2] - 8},${WIN[1] + WIN[3]} H${WIN[0] + 8} Q${WIN[0]},${WIN[1] + WIN[3]} ${WIN[0]},${WIN[1] + WIN[3] - 8} V${WIN[1] + 8} Q${WIN[0]},${WIN[1]} ${WIN[0] + 8},${WIN[1]}Z"/>`;
  svg += `<path fill="none" stroke="url(#edge)" stroke-width="1.5" d="M${ENV[0] + 22},1562.75 H${ENV[2] - 22}"/>`;
  // console recesses (left: yaw turntable readout; right: gear and speed)
  svg += `<rect x="1216" y="1680" width="198" height="414" rx="10" fill="url(#console)" stroke="#1D2024" stroke-width="1"/>`;
  svg += `<rect x="2426" y="1680" width="198" height="414" rx="10" fill="url(#console)" stroke="#1D2024" stroke-width="1"/>`;
  // window inner chamfer
  svg += `<rect x="${WIN[0] - 1.5}" y="${WIN[1] - 1.5}" width="${WIN[2] + 3}" height="${WIN[3] + 3}" rx="9.5" fill="none" stroke="#2A2E33" stroke-width="1.5"/>`;
  // ---- the window: smoke plate, light sheet under the header, turntable ----
  svg += `<image href="${PLATES}plate_${s.plate}.png" x="${WIN[0]}" y="${WIN[1]}" width="${WIN[2]}" height="${WIN[3]}"/>`;
  svg += `<g clip-path="url(#win)"><rect x="${WIN[0]}" y="${WIN[1]}" width="${WIN[2]}" height="40" fill="url(#sheet)" opacity="${s.speed > 0 ? 0.5 : 0.2}"/>`;
  // turntable: 10 degree ticks, the index points to where the air comes from (yaw beta)
  const R = 150; let tt = `<circle cx="${CAR[0]}" cy="${CAR[1]}" r="${R}" fill="none" stroke="#1E2125" stroke-width="1.2"/>`;
  for (let d = 0; d < 360; d += 10) { const a = d * Math.PI / 180, l = d % 30 ? 5 : 10; tt += `<line x1="${f(CAR[0] + R * Math.sin(a))}" y1="${f(CAR[1] - R * Math.cos(a))}" x2="${f(CAR[0] + (R + l) * Math.sin(a))}" y2="${f(CAR[1] - (R + l) * Math.cos(a))}" stroke="#26292D" stroke-width="1.2"/>`; }
  if (s.speed > 0) {
    const b = -s.yaw * Math.PI / 180; const ix = CAR[0] + (R + 14) * Math.sin(b), iy = CAR[1] - (R + 14) * Math.cos(b);
    tt += `<g transform="translate(${f(ix)} ${f(iy)}) rotate(${-s.yaw})"><path d="M0,8 L-6,-4 L6,-4Z" fill="${PRINT}"/></g>`;
  }
  svg += tt + `</g>`;
  // ---- the car: clay wind-tunnel model, plan view, brand-tinted rim ----
  svg += `<g transform="translate(${CAR[0]} ${CAR[1]})">
    <path d="${carPath}" fill="url(#clay)"/>
    <path d="${glass}" fill="url(#glassG)" stroke="#2B3035" stroke-width="0.8"/>
    <path d="${rearGlass}" fill="url(#glassG)"/>
    <path d="M-31,-40 l-7,-3 l1,6 z M31,-40 l7,-3 l-1,6 z" fill="#1E2023"/>
    <path d="${carPath}" fill="none" stroke="${GOLD}" stroke-width="1.6"/>
    <path d="M-27,-74 C-30,-60 -30,-48 -29,-34" fill="none" stroke="#3A3D41" stroke-width="1"/>
  </g>`;
  // ---- the header: crown ribbon tach (7 -> 14 px), numerals, red sector, the rake nozzles ----
  svg += `<path d="${band(0, 1)}" fill="${TRACK}"/>`;
  svg += `<path d="${band(uShift, 1, -12, 5)}" fill="${RED}"/>`; // red sector under the ribbon: shift_rpm .. limiter_rpm
  if (u > 0) {
    const col = atShift ? '#FFD36A' : 'url(#fill)'; const op = 1;
    svg += `<path d="${band(0, u)}" fill="${col}" fill-opacity="${op}"/>`;
    const [hx, hy] = at(u); svg += `<circle cx="${f(hx)}" cy="${f(hy)}" r="${f(4 + 4 * u)}" fill="${atShift ? '#FFD27A' : '#E6EBEF'}"/>`;
  }
  const [lx, ly] = at(1); svg += `<rect x="${f(lx - 8)}" y="${f(ly - 1.5)}" width="16" height="3" fill="${PRINT}"/>`; // limiter mark at limiter_rpm
  for (let k = 1; k * 1000 < shift - 200; k++) {
    const [x, y, a] = at(k * 1000 / lim);
    if (a < 0.2) { svg += `<text x="${f(x)}" y="1598" class="num">${k}</text><rect x="${f(x - 0.75)}" y="1606" width="1.5" height="5" fill="${PRINT}"/>`; }
    else { svg += `<rect x="${f(x + 11)}" y="${f(y - 0.75)}" width="5" height="1.5" fill="${PRINT}"/>`; }
  }
  // nozzles: brushed-steel stems in the header lip; their diamond tips are the stage lights
  NOZ.forEach((x, k) => {
    svg += `<rect x="${x - 3}" y="1647" width="6" height="14" fill="#25282C"/><rect x="${x - 3}" y="1647" width="2" height="14" fill="#3A3E43"/>`;
    const lit = k < nLit; let fill = '#22262A', stroke = '#4A4F55', glow = '';
    if (s.onLimiter) { if (s.strobeOn) { fill = '#FFF6EA'; stroke = '#FFE2B0'; glow = 'url(#noz)'; } else { fill = '#5A3A08'; stroke = '#7A5418'; } }
    else if (atShift) { fill = '#FFC23D'; stroke = '#FFD27A'; glow = 'url(#nozShift)'; }
    else if (lit) { fill = '#D8DEE3'; stroke = '#EEF2F5'; glow = 'url(#nozBuild)'; }
    if (glow) svg += `<ellipse cx="${x}" cy="1667" rx="22" ry="17" fill="${glow}"/>`;
    svg += `<path d="M${x},1659 L${x + 8},1667 L${x},1675 L${x - 8},1667Z" fill="${fill}" stroke="${stroke}" stroke-width="1"/>`;
  });
  // ---- right console: gear (rank 1) and speed (rank 2); the ribbon lands on the gear ----
  svg += `<text x="${GEAR.x}" y="${GEAR.base}" class="gear">${s.gear}</text>`;
  svg += `<text x="${SPEED.x}" y="${SPEED.base}" class="speed">${s.speed}</text>`;
  svg += `<text x="${SPEED.x}" y="2078" class="lab">MPH</text>`;
  // ---- left console: turntable yaw readout, brand, model tag ----
  svg += `<text x="1315" y="1722" class="lab">YAW β</text>`;
  svg += `<text x="1315" y="1800" class="yaw">${s.speed > 0 ? `${s.yaw}°` : '—'}</text>`;
  svg += `<text x="1315" y="1838" class="shy">TURNTABLE</text>`;
  svg += `<text x="1315" y="1910" class="lab">PEAK |u|</text><text x="1315" y="1962" class="peak">${s.speed > 0 ? s.peak + " U" : "—"}</text>`;
  svg += `<text x="1315" y="2022" class="brand">PORSCHE</text>`;
  svg += `<text x="1315" y="2078" class="shy">FLOW · MODEL</text>`;
  return svg;
}

const css = `@font-face{font-family:SC8;src:url(${ROOT}saira-condensed/SairaCondensed-ExtraBold.ttf)}
@font-face{font-family:SC6;src:url(${ROOT}saira-condensed/SairaCondensed-SemiBold.ttf)}
@font-face{font-family:TW6;src:url(${ROOT}titillium-web/TitilliumWeb-SemiBold.ttf)}
html,body{margin:0;background:#000}
.gear{font-family:SC8;font-size:286px;fill:#F3F6F9;text-anchor:middle}
.speed{font-family:SC6;font-size:160px;fill:#E3E8EC;text-anchor:middle;font-variant-numeric:tabular-nums}
.yaw{font-family:SC6;font-size:66px;fill:#8E959B;text-anchor:middle}
.lab{font-family:TW6;font-size:26px;letter-spacing:4px;fill:${PRINT};text-anchor:middle}
.shy{font-family:TW6;font-size:20px;letter-spacing:4px;fill:${SHY};text-anchor:middle}
.brand{font-family:TW6;font-size:24px;letter-spacing:6px;fill:${GOLD};text-anchor:middle}
.peak{font-family:SC6;font-size:44px;fill:#8E959B;text-anchor:middle}
.num{font-family:TW6;font-size:32px;fill:${PRINT};text-anchor:middle}`;

const car = { limiter: 9000, shift: 8700 }; // 2021 Porsche 911 GT3 (preview car 3667): numbers from Signals in the build
const STATES = {
  s01_idle: { ...car, plate: '01', gear: 'N', speed: 0, rpm: 900, yaw: 0, peak: "1.40" },
  s02_cruise: { ...car, plate: '02', gear: 4, speed: 118, rpm: 6200, yaw: 0, peak: "1.40" },
  s03a_shift: { ...car, plate: '03', gear: 3, speed: 96, rpm: 8750, yaw: 0, peak: "1.40" },
  s03b_limit_on: { ...car, plate: '03', gear: 3, speed: 97, rpm: 9000, onLimiter: true, strobeOn: true, yaw: 0, peak: "1.40" },
  s03c_limit_off: { ...car, plate: '03', gear: 3, speed: 97, rpm: 9000, onLimiter: true, strobeOn: false, yaw: 0, peak: "1.40" },
  s03d_buildup: { ...car, plate: '03', gear: 3, speed: 90, rpm: 7900, yaw: 0, peak: "1.40" },
  s04_drift_brake: { ...car, plate: '04', gear: 3, speed: 64, rpm: 5200, yaw: 25, peak: "1.98" },
};
for (const [name, s] of Object.entries(STATES)) {
  const body = `<svg xmlns="http://www.w3.org/2000/svg" width="3840" height="2160" viewBox="0 0 3840 2160">${state(s)}</svg>`;
  writeFileSync(`${OUT}/cockpit_${name}.html`, `<!doctype html><html><head><meta charset="utf-8"><style>${css}</style></head><body>${body}</body></html>`);
}
console.log('wrote', Object.keys(STATES).length, 'states to', OUT);
