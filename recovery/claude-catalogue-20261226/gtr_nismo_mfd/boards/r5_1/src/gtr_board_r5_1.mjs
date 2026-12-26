// GtrNismoMfd board R5.1 generator (scratch tool, not a repo file). R5: numeral 1 gets more ink (R4 open item: 2.4:1 < 2.5:1).
const V = process.env.V || "stroke";
import { writeFileSync } from 'node:fs';
import { readFileSync as rfs } from 'fs';
const IMG=(f)=>'data:image/png;base64,'+rfs('C:/Users/Terry/Documents/FOV and Dash digtal clusters/.claude/worktrees/orch-retro-7267b8/assets/clusters/gtr_nismo_mfd/'+f).toString('base64');
const TACH=IMG('tach_ring_l160.png'),POD=IMG('pod_ring_l160.png'),MFMB=IMG('mfm_bezel_l160.png');
const OUT = process.argv[2];
const R = (d) => d * Math.PI / 180;
let SHIFT = 6800, LIM = 7600, STAGE1 = SHIFT - 700;
const inSpan = (r) => r >= SHIFT - 1e-6 && r <= LIM + 1e-6;
const stage = (st) => st.rpm >= LIM ? "lim" : st.rpm >= SHIFT ? "shift" : st.rpm >= STAGE1 ? "build" : "rest";
const f2 = (n) => n.toFixed(2);
const pol = (cx, cy, r, a) => [cx + r * Math.sin(a), cy - r * Math.cos(a)];
const P = (cx, cy, r, a) => pol(cx, cy, r, a).map(f2).join(',');

// 7-segment glyph. x,y = top-left, h = height
const SEG = { '0': 'abcdef', '1': 'bc', '2': 'abged', '3': 'abgcd', '4': 'fgbc', '5': 'afgcd', '6': 'afgedc', '7': 'abc', '8': 'abcdefg', '9': 'abcdfg', 'N': 'abcef', 'R': 'efa', 'P': 'abefg', '-': 'g' };
function seg(ch, x, y, h, fill, ghost) {
  const w = h * 0.55, t = h * 0.13, g = t * 0.18, m = h / 2;
  const hz = (yy) => `${x + t / 2 + g},${yy} ${x + t + g},${yy - t / 2} ${x + w - t - g},${yy - t / 2} ${x + w - t / 2 - g},${yy} ${x + w - t - g},${yy + t / 2} ${x + t + g},${yy + t / 2}`;
  const vt = (xx, y0, y1) => `${xx},${y0 + g} ${xx + t / 2},${y0 + t / 2 + g} ${xx + t / 2},${y1 - t / 2 - g} ${xx},${y1 - g} ${xx - t / 2},${y1 - t / 2 - g} ${xx - t / 2},${y0 + t / 2 + g}`;
  const S = {
    a: hz(y + t / 2), g: hz(y + m), d: hz(y + h - t / 2),
    f: vt(x + t / 2, y + t / 2, y + m), b: vt(x + w - t / 2, y + t / 2, y + m),
    e: vt(x + t / 2, y + m, y + h - t / 2), c: vt(x + w - t / 2, y + m, y + h - t / 2),
  };
  const on = SEG[ch] || '';
  let s = '';
  for (const k of 'abcdefg') {
    if (on.includes(k)) s += `<polygon points="${S[k]}" fill="${fill}"/>`;
    else if (ghost) s += `<polygon points="${S[k]}" fill="${fill}" fill-opacity="${ghost}"/>`;
  }
  return s;
}
function segStr(str, x, y, h, fill, ghost, gap) {
  let s = '', xx = x;
  for (const ch of str) { s += seg(ch, xx, y, h, fill, ghost); xx += h * 0.55 + gap; }
  return s;
}
const txt = (x, y, size, str, o = {}) => `<text x="${x}" y="${y}" font-family="${o.font || 'Saira'}" font-weight="${o.w || 600}" font-size="${size}" fill="${o.fill || '#7A7A7A'}" text-anchor="${o.anchor || 'middle'}"${o.ls ? ` letter-spacing="${o.ls}"` : ''}${o.op ? ` fill-opacity="${o.op}"` : ''}>${str}</text>`;

function ring(cx, cy, r, w, id) {
  return `<circle cx="${cx}" cy="${cy}" r="${r}" fill="url(#ring)"/>` +
    `<circle cx="${cx}" cy="${cy}" r="${r - 2}" fill="none" stroke="#7C7C80" stroke-opacity="0.8" stroke-width="1.5"/>` +
    `<circle cx="${cx}" cy="${cy}" r="${r - w * 0.55}" fill="url(#bev)"/>` +
    `<circle cx="${cx}" cy="${cy}" r="${r - w}" fill="#0D0D0F"/>`;
}

function tach(st) {
  const cx = 1845, cy = 1810;
  const A = (rpm) => R(-135 + rpm / 1000 * 29.375);
  let s = ring(cx, cy, 230, 26) + `<image href="${TACH}" x="${cx-236}" y="${cy-236}" width="472" height="472" opacity="0.9" filter="url(#glint)"/>`;
  s += st.face === "std" ? `<circle cx="${cx}" cy="${cy}" r="163" fill="url(#carbon)"/>` : `<circle cx="${cx}" cy="${cy}" r="163" fill="#111113"/><circle cx="${cx}" cy="${cy}" r="163" fill="url(#carbon)"/><path d="${arcBand(cx, cy, 150, 163, A(-180), A(8180))}" fill="#8E1E26"/>`;
  s += `<circle cx="${cx}" cy="${cy}" r="112" fill="url(#cenShade)"/>`;
  s += `<path d="${arcBand(cx, cy, 112, 150, A(-180), A(8180))}" fill="#060607"/>`;
  // LCD quadrant
  const pts = [];
  for (let d = 103; d <= 208; d += 3) pts.push(P(cx, cy, 176, R(d)));
  pts.push(`${cx - 36},${cy + 74}`, `${cx + 58},${cy + 36}`);
  s += `<polygon points="${pts.join(' ')}" fill="url(#lcd)"/>`;
  s += `<polygon points="${pts.join(' ')}" fill="none" stroke="#000" stroke-opacity="0.5" stroke-width="2"/>`;
  // tooth line
  let d0 = '';
  for (let r = 0; r < 8000; r += 250) {
    const rr = (r / 250) % 2 === 0 ? 173 : 163, ro = rr === 173 ? 163 : 173;
    const p1 = P(cx, cy, rr, A(r)), p2 = P(cx, cy, rr, A(r + 250)), q = P(cx, cy, ro, A(r + 250));
    d0 += (r === 0 ? `M${p1}` : `L${p1}`) + ` A${rr} ${rr} 0 0 1 ${p2} L${q} `;
  }
  s += `<path d="${d0}" fill="none" stroke="#2A6BFF" stroke-width="5" stroke-opacity="0.35" filter="url(#soft)"/>`;
  s += `<path d="${d0}" fill="none" stroke="#3B7BFF" stroke-width="2.2"/>`;
  // ticks
  for (let r = 0; r <= 8000; r += 250) {
    const long = r % 1000 === 0, mid = r % 500 === 0;
    const [x0, y0] = pol(cx, cy, 202, A(r)), [x1, y1] = pol(cx, cy, long ? 178 : (mid ? 186 : 192), A(r));
    s += `<line x1="${f2(x0)}" y1="${f2(y0)}" x2="${f2(x1)}" y2="${f2(y1)}" stroke="${(st.rpm >= SHIFT && inSpan(r)) ? '#FF3A3A' : (r >= 7000 ? '#B83A4C' : '#7A7A7A')}" stroke-width="${long ? 7 : (mid ? 4.5 : 3)}"/>`;
  }
  const lit = st.rpm >= SHIFT;
  s += `<path d="M${P(cx, cy, 197, A(SHIFT))} A197 197 0 0 1 ${P(cx, cy, 197, A(LIM))}" fill="none" stroke="${lit ? '#FF2A2A' : '#8E1E26'}" stroke-width="${lit ? 16 : 5}"${lit ? ' filter="url(#soft)"' : ''}/>`;
  { const [mx0, my0] = pol(cx, cy, 204, A(LIM)), [mx1, my1] = pol(cx, cy, 184, A(LIM)); s += `<line x1="${f2(mx0)}" y1="${f2(my0)}" x2="${f2(mx1)}" y2="${f2(my1)}" stroke="${lit ? '#FF6A5A' : '#8E1E26'}" stroke-width="5"/>`; }
  if (lit) s += `<path d="M${P(cx, cy, 197, A(SHIFT))} A197 197 0 0 1 ${P(cx, cy, 197, A(LIM))}" fill="none" stroke="#FF9C8C" stroke-width="9"/>`;
  // numerals
  for (let k = 0; k <= 8; k++) {
    const [x, y] = pol(cx, cy, 138, A(k * 1000));
    const nf = (st.rpm >= SHIFT && inSpan(k * 1000)) ? '#FF4A4A' : (k >= 7 ? '#C04A58' : '#7A7A7A');
    const nt = txt(f2(x), f2(y + 17), 50, `${k}`, { w: 800, font: 'Saira SemiExpanded, Saira', ls: 0, fill: nf });
    if (V === "stroke" ) s += nt.replace('<text ', `<text stroke="${nf}" stroke-width="${process.env.SW || 3}" stroke-linejoin="round" paint-order="stroke" `);
    else if (V === "foot" && k === 1) s += nt.replace('<text ', `<text stroke="${nf}" stroke-width="2.4" stroke-linejoin="round" paint-order="stroke" `) + `<rect x="${f2(x - 14)}" y="${f2(y + 17 - 8)}" width="28" height="9" fill="${nf}"/>`;
    else s += nt;
  }
  s += txt(cx, cy - 70, 18, 'RPM x1000', { w: 600, ls: 1.5, fill: '#7A7A7A' });
  // in-dial upshift lamps
  for (let i = 0; i < 3; i++) {
    const sg = stage(st), on = sg === "build" || sg === "shift" || (sg === "lim" && st.strobeOn !== false);
    const col = sg === "build" ? '#FFB020' : '#FF2A2A';
    if (on && sg !== "lim") s += `<rect x="${cx + 57}" y="${cy - 63 + i * 10}" width="32" height="12" rx="3" fill="${col}" fill-opacity="0.35" filter="url(#soft)" transform="rotate(-30 ${cx + 73} ${cy - 47})"/>`;
    s += `<rect x="${cx + 60}" y="${cy - 60 + i * 10}" width="26" height="6" rx="1" fill="${on ? (sg === "build" ? col : (sg === "lim" ? '#FFE8EC' : '#FFB4A4')) : '#2A2A2D'}"${on && sg === "lim" ? ' stroke="#FF2A2A" stroke-width="1.5"' : ''} transform="rotate(-30 ${cx + 73} ${cy - 47})"/>`;
  }
  // LCD contents
  s += `<rect x="${cx - 44}" y="${cy + 59}" width="22" height="24" rx="2" fill="none" stroke="#FFF" stroke-width="2"/>` + txt(cx - 33, cy + 78, 18, 'A', { w: 700 });
  s += txt(cx - 14, cy + 80, 26, 'ODO 012708', { anchor: 'start', w: 700, ls: 0.3 });
  s += txt(cx + 86, cy + 122, 14, 'km/h', { anchor: 'start', w: 600 });
  const sp = String(st.speed);
  const h = 70, gap = 9, wd = sp.length * (h * 0.55) + (sp.length - 1) * gap;
  s += segStr(sp, cx + 80 - wd, cy + 80, h, '#FFFFFF', 0.05, gap);
  // needle
  const a = A(st.rpm);
  const tipL = pol(cx, cy, 205, a), b = (off, r) => pol(cx, cy, r, a + off);
  const nb = (w, r0, r1) => { const p = [pol(cx, cy, r0, a - R(90)), pol(cx, cy, r1, a)]; return p; };
  const pA = (r, wpx) => { const [x, y] = pol(cx, cy, r, a); const nx = Math.cos(a), ny = Math.sin(a); return [[x - nx * wpx / 2, y - ny * wpx / 2], [x + nx * wpx / 2, y + ny * wpx / 2]]; };
  const quad = (r0, w0, r1, w1) => { const [p0, p1] = pA(r0, w0), [q0, q1] = pA(r1, w1); return [p0, q0, q1, p1].map(p => p.map(f2).join(',')).join(' '); };
  s += `<polygon points="${quad(-14, 18, 208, 8)}" fill="#FF7A1A" fill-opacity="0.28" filter="url(#glow)"/>`;
  s += `<polygon points="${quad(-14, 10, 206, 4)}" fill="#FF7A1A"/>`;
  s += `<polygon points="${quad(20, 3.2, 198, 1.6)}" fill="#FFD36A"/>`;
  s += `<circle cx="${cx}" cy="${cy}" r="36" fill="url(#hub)"/><circle cx="${cx}" cy="${cy}" r="26" fill="#121214"/><circle cx="${cx}" cy="${cy}" r="26" fill="none" stroke="#000" stroke-opacity="0.6" stroke-width="3"/>`;
  return s;
}

function gearPod(st) {
  const cx = 2180, cy = 1655;
  let s = ring(cx, cy, 118, 20) + `<image href="${POD}" x="${cx-124}" y="${cy-124}" width="248" height="248" filter="url(#glint)"/>`;
  s += `<circle cx="${cx}" cy="${cy}" r="96" fill="url(#pod)"/>`;
  const h = 140, w = h * 0.55;
  if (st.rpm >= SHIFT) s += `<circle cx="${cx}" cy="${cy}" r="98" fill="none" stroke="#FF3A3A" stroke-width="6" stroke-opacity="0.5" filter="url(#soft)"/><circle cx="${cx}" cy="${cy}" r="98" fill="none" stroke="#FF5A4A" stroke-width="3"/>`;
  if (stage(st) === "lim") s += `<g filter="url(#glow)" opacity="0.45">${seg(st.gear, cx - w / 2, cy - h / 2, h, '#FFFFFF', 0)}</g>`;
  s += seg(st.gear, cx - w / 2, cy - h / 2, h, '#FFFFFF', 0.07);
  s += `<ellipse cx="${cx - 18}" cy="${cy - 52}" rx="64" ry="30" fill="#FFFFFF" fill-opacity="0.04"/>`;
  return s;
}

function lamps(st) {
  let s = '';
  const n = 12, x0 = 1609, x1 = 2081, y = 1546, pitch = (x1 - x0) / (n - 1);
  const limiter = st.rpm >= 7600;
  for (let i = 0; i < n; i++) {
    const pair = Math.min(i, n - 1 - i); // 0 outer .. 5 inner
    const on = limiter || st.rpm >= 5500 + pair * 350;
    const col = limiter ? '#FF2A2A' : (pair < 2 ? '#3CD46A' : pair < 4 ? '#FFD23A' : '#FF2A2A');
    const x = x0 + i * pitch;
    s += `<circle cx="${f2(x)}" cy="${y}" r="14" fill="#141416"/>`;
    if (on) s += `<circle cx="${f2(x)}" cy="${y}" r="16" fill="${col}" fill-opacity="0.35" filter="url(#glow)"/><circle cx="${f2(x)}" cy="${y}" r="11.5" fill="${col}"/><circle cx="${f2(x - 3)}" cy="${y - 4}" r="4" fill="#FFF" fill-opacity="0.55"/>`;
    else s += `<circle cx="${f2(x)}" cy="${y}" r="11.5" fill="url(#lensOff)"/><circle cx="${f2(x - 3)}" cy="${y - 4}" r="2.5" fill="#FFF" fill-opacity="0.07"/>`;
  }
  return s;
}

function arcBand(cx, cy, r0, r1, a0, a1) {
  const l = (a1 - a0) > Math.PI ? 1 : 0;
  return `M${P(cx, cy, r1, a0)} A${r1} ${r1} 0 ${l} 1 ${P(cx, cy, r1, a1)} L${P(cx, cy, r0, a1)} A${r0} ${r0} 0 ${l} 0 ${P(cx, cy, r0, a0)} Z`;
}
function mfmGauge(cx, cy, r, from, to, v, vmin, vmax, labels, red) {
  const A = (x) => R(from + (x - vmin) / (vmax - vmin) * (to - from));
  let s = '';
  s += `<path d="${arcBand(cx, cy, r * 0.72, r, A(vmin), A(Math.max(vmin + 1e-3, v)))}" fill="url(#mfmFill)"/>`;
  const steps = 80;
  for (let i = 0; i <= steps; i++) {
    const x = vmin + (vmax - vmin) * i / steps, long = i % 16 === 0;
    const [x0, y0] = pol(cx, cy, r + 2, A(x)), [x1, y1] = pol(cx, cy, r - (long ? 14 : 8), A(x));
    const isRed = red !== undefined && x >= red;
    s += `<line x1="${f2(x0)}" y1="${f2(y0)}" x2="${f2(x1)}" y2="${f2(y1)}" stroke="${isRed ? '#A8362A' : '#787C86'}" stroke-width="${long ? 3 : 1.4}"/>`;
  }
  for (const [x, t] of labels) { const [lx, ly] = pol(cx, cy, r + 20, A(x)); s += txt(f2(lx), f2(ly + 6), r > 50 ? 17 : 12, t, { w: 500, fill: '#787C86' }); }
  return s;
}
function mfm(st) {
  let s = '';
  s += `<rect x="1212" y="1640" width="380" height="360" rx="24" fill="url(#ring)"/><image href="${MFMB}" x="1206" y="1634" width="392" height="372" opacity="0.85"/>`;
  s += `<rect x="1214" y="1642" width="376" height="356" rx="22" fill="none" stroke="#FFF" stroke-opacity="0.5" stroke-width="1.5"/>`;
  s += `<rect x="1220" y="1648" width="364" height="344" rx="16" fill="#0B0B0C"/>`;
  s += `<rect x="1224" y="1652" width="356" height="336" rx="12" fill="#0B0B0D"/>`;
  s += `<rect x="1224" y="1652" width="356" height="336" rx="12" fill="url(#recess)"/><rect x="1224" y="1652" width="356" height="336" rx="12" fill="url(#lcdGlass)"/>`;
  // tabs
  const tabs = ['1', '2', '3', '4', 'A', 'B'];
  tabs.forEach((t, i) => {
    const x = 1244 + i * 33, y = 1668;
    s += `<circle cx="${x}" cy="${y}" r="12" fill="#141416" stroke="#3A3A3E" stroke-width="1"/>` + txt(x, y + 5, 14, t, { w: 600, fill: '#787C88' });
    if (i === 0) s += `<circle cx="${x}" cy="${y}" r="13.5" fill="none" stroke="#B81B12" stroke-width="2.5"/>`;
  });
  s += txt(1572, 1675, 20, st.lap, { anchor: 'end', w: 500, fill: '#FFD53E' });
  // cells
  const cell = (x, y, w, h) => `<rect x="${x}" y="${y}" width="${w}" height="${h}" rx="6" fill="#0E0E10" stroke="#2C2C30" stroke-width="1.5"/>`;
  s += cell(1230, 1692, 214, 240) + cell(1452, 1692, 124, 116) + cell(1452, 1816, 124, 116);
  s += mfmGauge(1337, 1822, 68, -135, 135, st.boost, -1, 1.5, [[-1, '-1'], [-0.5, '-0.5'], [0, '0'], [0.5, '0.5'], [1, '1'], [1.5, '+1.5']], 1.2);
  s += txt(1337, 1834, 18, 'kgf/cm²', { w: 600, fill: '#787C86' });
  s += txt(1337, 1872, 26, st.boost.toFixed(2), { w: 600, fill: '#FFFFFF' });
  s += txt(1337, 1922, 20, 'BOOST', { w: 600, fill: '#787C86', font: 'Titillium Web', ls: 0.5 });
  s += mfmGauge(1514, 1764, 30, -100, 100, st.torque, 0, 700, [], undefined);
  s += txt(1514, 1788, 18, String(st.torque), { w: 600, fill: '#FFFFFF' });
  s += txt(1514, 1806, 14, 'TORQUE N·m', { w: 600, fill: '#787C86', font: 'Titillium Web' });
  for (const [i, lab, v, fill] of [[0, 'ACC', st.acc, 'url(#mfmFill)'], [1, 'BRK', st.brk, '#D2412E']]) {
    const bx = 1478 + i * 46, by = 1830, bh = 74;
    s += `<rect x="${bx}" y="${by}" width="26" height="${bh}" fill="#121114" stroke="#4A4A4E" stroke-width="1.2"/>`;
    s += `<rect x="${bx + 2}" y="${(by + bh - 2 - (bh - 4) * v).toFixed(1)}" width="22" height="${((bh - 4) * v).toFixed(1)}" fill="${fill}"/>`;
    s += txt(bx + 13, by + bh + 18, 18, lab, { w: 600, fill: '#787C86', font: 'Titillium Web' });
  }
  
  // title bar
  s += `<circle cx="1246" cy="1962" r="12" fill="#141416" stroke="#3A3A3E"/><polygon points="1250,1955 1241,1962 1250,1969" fill="#787C88"/>`;
  s += `<circle cx="1558" cy="1962" r="12" fill="#141416" stroke="#3A3A3E"/><polygon points="1554,1955 1563,1962 1554,1969" fill="#787C88"/>`;
  s += txt(1402, 1970, 22, 'PRESET 1', { w: 600, fill: '#787C88', font: 'Titillium Web', ls: 1 });
  return s;
}

function smallPod(cx, cy, v, top, bot, icon) {
  let s = ring(cx, cy, 75, 13);
  s += `<circle cx="${cx}" cy="${cy}" r="62" fill="#141416"/>`;
  // scale on the left: from 220 deg (bottom-left) to 320 deg (top-left), value 0..1
  const A = (x) => R(220 + x * 100);
  for (let i = 0; i <= 4; i++) {
    const [x0, y0] = pol(cx, cy, 58, A(i / 4)), [x1, y1] = pol(cx, cy, i % 2 === 0 ? 46 : 50, A(i / 4));
    s += `<line x1="${f2(x0)}" y1="${f2(y0)}" x2="${f2(x1)}" y2="${f2(y1)}" stroke="#7A7A7A" stroke-width="${i % 2 === 0 ? 4 : 2.5}"/>`;
  }
  const [tx, ty] = pol(cx, cy, 36, A(1)), [bx, by] = pol(cx, cy, 36, A(0));
  s += txt(f2(tx), f2(ty + 7), 18, top, { w: 600, fill: '#7A7A7A' }) + txt(f2(bx), f2(by + 7), 18, bot, { w: 600, fill: '#7A7A7A' });
  s += icon;
  const hx = cx + 14, hy = cy;
  const a = A(v); const [nx, ny] = [hx + 62 * Math.sin(a), hy - 62 * Math.cos(a)];
  s += `<line x1="${hx}" y1="${hy}" x2="${f2(nx)}" y2="${f2(ny)}" stroke="#FF7A1A" stroke-width="5" stroke-linecap="round"/><line x1="${hx}" y1="${hy}" x2="${f2(nx)}" y2="${f2(ny)}" stroke="#FFD36A" stroke-width="1.6"/>`;
  s += `<circle cx="${hx}" cy="${hy}" r="11" fill="url(#hub)"/><circle cx="${hx}" cy="${hy}" r="7" fill="#121214"/>`;
  return s;
}

const GL = process.env.GL || "0 0.1 0.2 0.29 0.35 0.39 0.42 0.44 0.46 0.52 0.63";
const DEFS = `<defs>
<linearGradient id="ring" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#3A3A3E"/><stop offset="0.45" stop-color="#26262A"/><stop offset="1" stop-color="#141416"/></linearGradient>
<linearGradient id="bev" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#101012"/><stop offset="1" stop-color="#38383B"/></linearGradient>
<radialGradient id="red" cx="0.5" cy="0.5" r="0.5"><stop offset="0.66" stop-color="#7A181C"/><stop offset="0.8" stop-color="#D9363A"/><stop offset="1" stop-color="#9E2226"/></radialGradient>
<pattern id="carbon" width="12" height="12" patternUnits="userSpaceOnUse" patternTransform="rotate(45)"><rect width="12" height="12" fill="#17171A"/><rect width="6" height="6" fill="#222226"/><rect x="6" y="6" width="6" height="6" fill="#222226"/></pattern>
<radialGradient id="cenShade" cx="0.4" cy="0.35" r="0.7"><stop offset="0" stop-color="#FFFFFF" stop-opacity="0.06"/><stop offset="1" stop-color="#000" stop-opacity="0.45"/></radialGradient>
<linearGradient id="lcd" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#072C9E"/><stop offset="1" stop-color="#011D84"/></linearGradient>
<radialGradient id="pod" cx="0.5" cy="0.45" r="0.55"><stop offset="0" stop-color="#0E3E86"/><stop offset="0.7" stop-color="#082C66"/><stop offset="1" stop-color="#041A40"/></radialGradient>
<radialGradient id="hub" cx="0.4" cy="0.35" r="0.7"><stop offset="0" stop-color="#7C7C80"/><stop offset="0.6" stop-color="#4A4A4E"/><stop offset="1" stop-color="#202022"/></radialGradient>
<radialGradient id="lensOff" cx="0.45" cy="0.4" r="0.6"><stop offset="0" stop-color="#1A1A1D"/><stop offset="1" stop-color="#08080A"/></radialGradient>
<linearGradient id="mfmFill" x1="0" y1="1" x2="1" y2="0"><stop offset="0" stop-color="#FFFFFF"/><stop offset="1" stop-color="#C0DEFA"/></linearGradient>
<filter id="glint" color-interpolation-filters="sRGB"><feComponentTransfer><feFuncR type="table" tableValues="${GL}"/><feFuncG type="table" tableValues="${GL}"/><feFuncB type="table" tableValues="${GL}"/></feComponentTransfer></filter>
<filter id="glow" x="-1" y="-1" width="3" height="3"><feGaussianBlur stdDeviation="6"/></filter>
<filter id="soft" x="-0.2" y="-0.2" width="1.4" height="1.4"><feGaussianBlur stdDeviation="2"/></filter>
<linearGradient id="recess" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#000" stop-opacity="0.85"/><stop offset="0.12" stop-color="#000" stop-opacity="0"/></linearGradient>
<linearGradient id="lcdGlass" x1="0" y1="0" x2="1" y2="1"><stop offset="0" stop-color="#9FB4E0" stop-opacity="0.05"/><stop offset="0.3" stop-color="#9FB4E0" stop-opacity="0"/></linearGradient>
</defs>`;

const STATES = {
  '01_idle': { acc: 0, brk: 0, rpm: 850, gear: 'N', speed: 0, boost: -0.62, torque: 0, power: 0, lap: '0:00.000', fuel: 0.7, heat: 0.3 },
  '02_mid_cruise': { acc: 0.42, brk: 0, rpm: 4300, gear: '4', speed: 118, boost: 0.62, torque: 312, power: 412, lap: '1:42.318', fuel: 0.68, heat: 0.5 },
  '03_redline_strobe': { acc: 1, brk: 0, rpm: 7850, gear: '5', speed: 214, boost: 1.18, torque: 588, power: 586, lap: '1:42.318', fuel: 0.66, heat: 0.62 },
  '04_drift_braking': { acc: 0.2, brk: 0.7, rpm: 6400, gear: '3', speed: 96, boost: -0.2, torque: 140, power: 190, lap: '0:58.004', fuel: 0.64, heat: 0.78 },
};

STATES['03a_shift_held'] = { ...STATES['03_redline_strobe'], rpm: 7200, speed: 196, boost: 1.12, torque: 602 };
STATES['03_redline_strobe'].rpm = 7650;
STATES['03b_limiter_off_frame'] = { ...STATES['03_redline_strobe'], strobeOn: false };
STATES['03c_car_shift6000'] = { ...STATES['03a_shift_held'], rpm: 6300, speed: 158, gear: '4', shift: 6000, lim: 6900 };
STATES['02_mid_cruise_std_face'] = { ...STATES['02_mid_cruise'], face: 'std' };
STATES['03_redline_option_lamp_row'] = { ...STATES['03_redline_strobe'], lampRow: true };
const fuelIcon = (cx, cy) => `<rect x="${cx - 32}" y="${cy - 9}" width="11" height="15" rx="1.5" fill="#7A7A7A"/><rect x="${cx - 30}" y="${cy - 7}" width="7" height="5" fill="#141416"/>`;
const heatIcon = (cx, cy) => `<rect x="${cx - 28}" y="${cy - 12}" width="4" height="18" rx="2" fill="#7A7A7A"/><circle cx="${cx - 26}" cy="${cy + 7}" r="5" fill="#7A7A7A"/><line x1="${cx - 35}" y1="${cy + 12}" x2="${cx - 17}" y2="${cy + 12}" stroke="#7A7A7A" stroke-width="2"/>`;

for (const [name, st] of Object.entries(STATES)) {
  SHIFT = st.shift || 6800; LIM = st.lim || 7600; STAGE1 = SHIFT - 700;
  let s = `<svg xmlns="http://www.w3.org/2000/svg" width="3840" height="2160" viewBox="0 0 3840 2160">${DEFS}<rect width="3840" height="2160" fill="#000"/>`;
  s += mfm(st) + tach(st) + (st.lampRow ? lamps(st) : '') + gearPod(st);
  s += smallPod(2170, 1955, st.fuel, 'F', 'E', fuelIcon(2170, 1955));
  s += smallPod(2365, 1845, st.heat, 'H', 'C', heatIcon(2365, 1845));
  s += `</svg>`;
  const html = `<!doctype html><html><head><meta charset="utf-8"><link href="https://fonts.googleapis.com/css2?family=Saira:wght@400;500;600;700&family=Saira+SemiExpanded:wght@600;800&family=Titillium+Web:wght@400;600&display=block" rel="stylesheet"><style>html,body{margin:0;background:#000}</style></head><body>${s}</body></html>`;
  writeFileSync(`${OUT}/${name}.svg`, s);
  writeFileSync(`${OUT}/${name}.html`, html);
}
console.log('ok');
