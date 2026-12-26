// LfaV10Nurburgring board v3.2 generator (Lead · Design ruling 2026-12-16: constant face, Face light Real/Dim/Dark, one limiter lamp) (board tooling on D:, not repo code).
// Writes one 3840x2160 SVG per state; render with visual-review render-svg.
import fs from 'node:fs';

const OUT = 'D:/FH6/dashes/lfa_v10_nurburgring/boards/v3_3';
const CX = 1920, CY = 1835;          // cockpit anchor
const RO = 240, RI = 218;            // ring outer / inner radius (Ø480, brief)
const RD = 146;                      // black centre disc
const RF = 216;                      // face outer edge (under the ring lip)
const RN = 174;                      // numeral centre radius
const RW = 334;                      // wing arc centre radius

// Review car (tools/preview-export states.rs): limiter 8700, idle 900.
const LIM = 8700, SHIFT = Math.round(0.97 * LIM);   // 8439, OSD default 97 %
const ST = [0.75, 0.85, 0.93].map(k => Math.round(k * SHIFT)); // 6329 7173 7848
const LIM_ON = 0.985 * LIM;                           // 8570 latch in
const E = Math.ceil(1.1 * LIM / 1000) * 1000;         // 10000 scale end
const T = 8000, K = T / 2;                            // SPORT top (learned peak power 8,200 -> 8,000)

const rad = d => d * Math.PI / 180;
const P = (r, a, cx = CX, cy = CY) => [cx + r * Math.sin(rad(a)), cy - r * Math.cos(rad(a))];
const f = n => n.toFixed(1);
function sector(r1, r2, a0, a1, cx = CX, cy = CY) {
  const large = (a1 - a0) > 180 ? 1 : 0;
  const [x0, y0] = P(r2, a0, cx, cy), [x1, y1] = P(r2, a1, cx, cy);
  const [x2, y2] = P(r1, a1, cx, cy), [x3, y3] = P(r1, a0, cx, cy);
  return `M${f(x0)} ${f(y0)}A${r2} ${r2} 0 ${large} 1 ${f(x1)} ${f(y1)}L${f(x2)} ${f(y2)}A${r1} ${r1} 0 ${large} 0 ${f(x3)} ${f(y3)}Z`;
}
function arc(r, a0, a1, cx = CX, cy = CY) {
  const large = Math.abs(a1 - a0) > 180 ? 1 : 0, sweep = a1 > a0 ? 1 : 0;
  const [x0, y0] = P(r, a0, cx, cy), [x1, y1] = P(r, a1, cx, cy);
  return `M${f(x0)} ${f(y0)}A${r} ${r} 0 ${large} ${sweep} ${f(x1)} ${f(y1)}`;
}
const lin2s = v => { const c = v <= 0.0031308 ? 12.92 * v : 1.055 * Math.pow(v, 1 / 2.4) - 0.055; return Math.round(255 * Math.min(1, Math.max(0, c))); };
const s2lin = c => { c /= 255; return c <= 0.04045 ? c / 12.92 : Math.pow((c + 0.055) / 1.055, 2.4); };
const lum = ([r, g, b]) => 0.2126 * s2lin(r) + 0.7152 * s2lin(g) + 0.0722 * s2lin(b);
const hex = ([r, g, b]) => '#' + [r, g, b].map(v => v.toString(16).padStart(2, '0')).join('').toUpperCase();
// a colour of the given hue (sRGB triple at full) scaled to relative luminance L
function atLum(base, L) {
  const lb = lum(base); const k = L / lb;
  return hex(base.map(c => lin2s(s2lin(c) * k)));
}

// ---- scales ---------------------------------------------------------------
const sportA = rpm => rpm <= K ? -180 + rpm * (60 / K) : -120 + (rpm - K) * (120 / (T - K));
const autoA = rpm => 180 + 300 * rpm / E - 360; // 0 at bottom (-180), E at +120

// ---- palette roles (cockpit, OLED black) -----------------------------------
const C = {
  needleBlue: '#2A62FF', needleCore: '#A9C2FF', ghostRed: '#FF3A2E',
  g1: '#26D366', g2: '#FFB21E', g3: '#FF4A1C', hot: '#FFF3E6', bath: '#C9121C', bathHi: '#E8261C',
  ink: '#101114', print: '#787B80', printDim: '#5E6166', wingFill: '#CFE2FF', wingRail: '#5F6670',
};

function stageOf(rpm, onLim) {
  if (onLim) return 5;
  if (rpm >= SHIFT) return 4;
  if (rpm >= ST[2]) return 3;
  if (rpm >= ST[1]) return 2;
  if (rpm >= ST[0]) return 1;
  return 0;
}
// Face light setting (A2): Real = the real look, one constant level <= 0.75 (A1); Dim about half; Dark = house rules (face <= 0.20)
// the strobing keystone: centred at 9,500 rpm between the 9 and the 10, 7 deg of the band track
const KEY_RPM = 9500, KEY_DEG = 7;
const FACE = { real: 0.72, dim: 0.36, dark: 0.012 };
const stageCol = s => [null, C.g1, C.g2, C.g3, C.hot, C.hot][s];

// ---- defs -------------------------------------------------------------------
const DEFS = `<defs>
<filter id="g2" x="-50%" y="-50%" width="200%" height="200%"><feGaussianBlur stdDeviation="2"/></filter>
<filter id="g4" x="-50%" y="-50%" width="200%" height="200%"><feGaussianBlur stdDeviation="4"/></filter>
<filter id="g8" x="-50%" y="-50%" width="200%" height="200%"><feGaussianBlur stdDeviation="8"/></filter>
<filter id="g14" x="-50%" y="-50%" width="200%" height="200%"><feGaussianBlur stdDeviation="14"/></filter>
<radialGradient id="lipShade" cx="${CX}" cy="${CY}" r="${RF}" gradientUnits="userSpaceOnUse">
  <stop offset="0.90" stop-color="#000" stop-opacity="0"/><stop offset="1" stop-color="#000" stop-opacity="0.55"/></radialGradient>
<radialGradient id="discShade" cx="${CX}" cy="${CY}" r="${RD + 14}" gradientUnits="userSpaceOnUse">
  <stop offset="0.90" stop-color="#000" stop-opacity="0"/><stop offset="0.913" stop-color="#000" stop-opacity="0.40"/><stop offset="1" stop-color="#000" stop-opacity="0"/></radialGradient>
<radialGradient id="autoGlow" cx="${CX}" cy="${CY}" r="${RF}" gradientUnits="userSpaceOnUse">
  <stop offset="0.55" stop-color="#03040A"/><stop offset="0.74" stop-color="#060B1C"/><stop offset="0.86" stop-color="#081028"/><stop offset="0.93" stop-color="#1D3B86"/><stop offset="1" stop-color="#101C40"/></radialGradient>
<radialGradient id="bathGrad" cx="${CX}" cy="${CY}" r="${RF}" gradientUnits="userSpaceOnUse">
  <stop offset="0.66" stop-color="${C.bath}"/><stop offset="0.93" stop-color="${C.bathHi}"/><stop offset="1" stop-color="#8E0C12"/></radialGradient>
</defs>`;

// ---- the motor-driven ring (satin titanium; static, every pixel <= 0.20 lum) --
function ring(cx, cy, slots) {
  let s = '';
  // flat band: anisotropic satin, value by angle (light from top-left), 2 deg wedges
  for (let a = 0; a < 360; a += 2) {
    const sheen = 0.5 + 0.5 * Math.cos(rad(a + 40) * 2);     // two-lobe satin streak
    const L = 0.045 + 0.095 * sheen * (0.75 + 0.25 * Math.cos(rad(a + 30)));
    s += `<path d="${sector(RI + 4, RO - 4, a, a + 2.15, cx, cy)}" fill="${atLum([200, 196, 188], L)}"/>`;
  }
  // concentric machining lines
  for (let r = RI + 6; r < RO - 4; r += 3) s += `<circle cx="${cx}" cy="${cy}" r="${r}" fill="none" stroke="#000" stroke-opacity="0.16" stroke-width="0.8"/>`;
  // outer chamfer: lit top, dark bottom; inner chamfer the reverse
  for (let a = 0; a < 360; a += 3) {
    const up = 0.5 + 0.5 * Math.cos(rad(a + 20));
    s += `<path d="${sector(RO - 4, RO, a, a + 3.2, cx, cy)}" fill="${atLum([210, 208, 204], 0.03 + 0.16 * up)}"/>`;
    s += `<path d="${sector(RI, RI + 4, a, a + 3.2, cx, cy)}" fill="${atLum([210, 208, 204], 0.03 + 0.15 * (1 - up))}"/>`;
  }
  s += `<circle cx="${cx}" cy="${cy}" r="${RO + 0.5}" fill="none" stroke="#000" stroke-width="1.5"/>`;
  // 12 through-slots at 30 deg: TFT light behind the metal
  for (let i = 0; i < 12; i++) {
    const a = i * 30, sl = slots[i];
    const [x0, y0] = P(RI + 5, a, cx, cy), [x1, y1] = P(RO - 5, a, cx, cy);
    s += `<line x1="${f(x0)}" y1="${f(y0)}" x2="${f(x1)}" y2="${f(y1)}" stroke="#030303" stroke-width="6" stroke-linecap="round"/>`;
    if (sl.lit) {
      s += `<line x1="${f(x0)}" y1="${f(y0)}" x2="${f(x1)}" y2="${f(y1)}" stroke="${sl.col}" stroke-width="9" stroke-linecap="round" opacity="0.55" filter="url(#g4)"/>`;
      s += `<line x1="${f(x0)}" y1="${f(y0)}" x2="${f(x1)}" y2="${f(y1)}" stroke="${sl.col}" stroke-width="3.6" stroke-linecap="round"/>`;
      s += `<line x1="${f(x0)}" y1="${f(y0)}" x2="${f(x1)}" y2="${f(y1)}" stroke="#FFFFFF" stroke-width="1.4" stroke-linecap="round" opacity="0.9"/>`;
    } else {
      s += `<line x1="${f(x0)}" y1="${f(y0)}" x2="${f(x1)}" y2="${f(y1)}" stroke="${C.print}" stroke-width="3" stroke-linecap="round"/>`;
    }
  }
  return s;
}

// ---- SPORT face -------------------------------------------------------------
function sportFace(st) {
  const { rpm, stage } = st;
  const needleA = sportA(rpm);
  let s = '';
  const bath = stage >= 4;
  const fl = st.face || 'real', dark = fl === 'dark';
  if (bath) {
    s += `<circle cx="${CX}" cy="${CY}" r="${(RD + RF) / 2}" fill="none" stroke="url(#bathGrad)" stroke-width="${RF - RD}"/>`;
  } else {
    // the face: one constant level per Face light setting; no rpm lift, no light trail (A1)
    s += `<circle cx="${CX}" cy="${CY}" r="${(RD + RF) / 2}" fill="none" stroke="${atLum([240, 243, 247], FACE[fl])}" stroke-width="${RF - RD}"/>`;
  }
  // red zone: live shift_rpm to scale end E; dim print until stage 3
  const rz0 = sportA(SHIFT), rz1 = Math.min(sportA(E), 120);
  if (!bath) {
    const lit = stage >= 3;
    if (lit) s += `<path d="${sector(190, RF, rz0, rz1)}" fill="#FF3218" opacity="0.6" filter="url(#g4)"/>`;
    s += `<path d="${sector(190, RF, rz0, rz1)}" fill="${lit ? '#FF3218' : '#B2281E'}"/>`;
  }
  // rev indicator band: the face's outer edge from stage-1 rpm to the needle (ref 15)
  if (stage >= 1 && stage <= 3) {
    const a0 = sportA(ST[0]);
    s += `<path d="${sector(RF - 18, RF, a0, needleA)}" fill="${stageCol(stage)}" opacity="0.55" filter="url(#g4)"/>`;
    s += `<path d="${sector(RF - 16, RF, a0, needleA)}" fill="${stageCol(stage)}"/>`;
  } // stage >= 4: no band; the red bath is whole as ref 14 (R0 v3 fix 1)
  // ticks
  const tickCol = bath ? '#FFFFFF' : dark ? C.print : C.ink;
  const ticks = [];
  for (let r = 0; r <= E; r += 500) {
    if (r < K && r % 1000) continue;
    const major = r % 1000 === 0 && (r >= K || r % 2000 === 0);
    ticks.push([r, major]);
  }
  for (const [r, major] of ticks) {
    const a = sportA(r); if (a > 120) continue;
    const [x0, y0] = P(RF - 2, a), [x1, y1] = P(RF - (major ? 22 : 11), a);
    s += `<line x1="${f(x0)}" y1="${f(y0)}" x2="${f(x1)}" y2="${f(y1)}" stroke="${tickCol}" stroke-width="${major ? 4.2 : 2.2}"/>`;
  }
  // numerals (upright, the real face prints 0 2 4 5 6 7 8 9 10)
  for (const n of [0, 2, 4, 5, 6, 7, 8, 9, 10]) {
    const a = sportA(n * 1000); if (a > 120) continue;
    const [x, y] = P(RN, a);
    s += `<text x="${f(x)}" y="${f(y + 18)}" text-anchor="middle" font-family="Lexend" font-weight="800" font-size="52" fill="${bath ? '#FFFFFF' : dark ? C.print : C.ink}">${n}</text>`;
  }
  // limiter mark (R4's red mark) on the face edge at limiter_rpm
  const la = sportA(LIM);
  const [lx0, ly0] = P(RF + 1, la), [lx1, ly1] = P(RF - 9, la);
  s += `<line x1="${f(lx0)}" y1="${f(ly0)}" x2="${f(lx1)}" y2="${f(ly1)}" stroke="${bath ? '#FFFFFF' : dark ? '#9A2A22' : '#7A0D0A'}" stroke-width="4"/>`;
  // ring lip shadow on the screen
  s += `<circle cx="${CX}" cy="${CY}" r="${RF}" fill="url(#lipShade)"/>`;
  // limiter (B3, RL13 as tightened 2026-12-16 11:27): the red-sector arc is STEADY white-hot through the
  // limiter (both phases); only a keystone of at most 42 px (glow inside) at 9,500 rpm strobes:
  // white-hot in the on phase, a dark notch (never red) in the off phase. The bath is identical on and off.
  if (stage === 5) {
    const a0 = sportA(SHIFT) + 0.6, a1 = Math.min(sportA(E), 120) - 0.6;
    s += `<path d="${sector(RF - 17, RF - 1, a0, a1)}" fill="#FFFFFF" opacity="0.6" filter="url(#g4)"/>`;
    s += `<path d="${sector(RF - 16, RF - 2, a0, a1)}" fill="#FFFFFF"/>`;
    const kc = sportA(KEY_RPM), kh = KEY_DEG / 2;
    if (!st.strobeOn) s += `<path d="${sector(RF - 16, RF - 2, kc - kh, kc + kh)}" fill="#2A0806"/>`;
  }
  return { s, needleA };
}

// ---- AUTO face --------------------------------------------------------------
function autoFace(st, cx, cy) {
  const { rpm, stage } = st;
  let s = `<circle cx="${CX}" cy="${CY}" r="${RF}" fill="url(#autoGlow)" transform="translate(${cx - CX} ${cy - CY})"/>`;
  const A = r => autoA(r);
  // red zone print: shift_rpm -> E
  s += `<path d="${sector(194, RF, A(SHIFT), A(E), cx, cy)}" fill="${stage >= 3 ? '#FF3218' : '#8C1A14'}"/>`;
  for (let r = 0; r <= E; r += 250) {
    const a = A(r), major = r % 1000 === 0;
    if (major) {
      const [x0, y0] = P(RF - 3, a, cx, cy), [x1, y1] = P(RF - 18, a, cx, cy);
      s += `<line x1="${f(x0)}" y1="${f(y0)}" x2="${f(x1)}" y2="${f(y1)}" stroke="${C.print}" stroke-width="3.5"/>`;
    } else {
      const [x, y] = P(RF - 8, a, cx, cy);
      s += `<circle cx="${f(x)}" cy="${f(y)}" r="1.8" fill="${C.printDim}"/>`;
    }
  }
  for (let n = 0; n <= E / 1000; n++) {
    const [x, y] = P(RN, A(n * 1000), cx, cy);
    s += `<text x="${f(x)}" y="${f(y + 17)}" text-anchor="middle" font-family="Lexend" font-weight="800" font-size="50" fill="#787B80">${n}</text>`;
  }
  s += `<circle cx="${CX}" cy="${CY}" r="${RF}" fill="url(#lipShade)" transform="translate(${cx - CX} ${cy - CY})"/>`;
  return { s, needleA: A(rpm) };
}

// ---- needle and ghost -------------------------------------------------------
function needle(a, cx, cy, col, core, r0, r1, op = 1) {
  const [ax, ay] = P(r0, a, cx, cy), [bx, by] = P(r1, a, cx, cy);
  const nx = Math.cos(rad(a)), ny = Math.sin(rad(a));
  const w0 = 5.2, w1 = 1.8;
  const d = `M${f(ax - nx * w0)} ${f(ay - ny * w0)}L${f(bx - nx * w1)} ${f(by - ny * w1)}L${f(bx + nx * w1)} ${f(by + ny * w1)}L${f(ax + nx * w0)} ${f(ay + ny * w0)}Z`;
  return `<g opacity="${op}"><path d="${d}" fill="${col}" opacity="0.6" filter="url(#g4)"/><path d="${d}" fill="${col}"/>` +
    `<line x1="${f(ax)}" y1="${f(ay)}" x2="${f(bx)}" y2="${f(by)}" stroke="${core}" stroke-width="1.8"/></g>`;
}

// Rev Peak ghost: a short pointer on the band track only (r RF-18..RF), needle blue at 60 %, clear of the numerals (R0 v3 fix 2)
function ghostMark(a, cx, cy) {
  const [ax, ay] = P(RF - 20, a, cx, cy), [bx, by] = P(RF - 1, a, cx, cy);
  const nx = Math.cos(rad(a)), ny = Math.sin(rad(a)), w0 = 1.6, w1 = 3.4;
  const d = `M${f(ax - nx * w0)} ${f(ay - ny * w0)}L${f(bx - nx * w1)} ${f(by - ny * w1)}L${f(bx + nx * w1)} ${f(by + ny * w1)}L${f(ax + nx * w0)} ${f(ay + ny * w0)}Z`;
  return `<path d="${d}" fill="${C.needleBlue}" opacity="0.6"/>`;
}

// ---- centre stack -------------------------------------------------------------
function centre(st, cx, cy, mode) {
  const { mph, gear, stage, lapTxt, gearPulse } = st;
  let s = `<circle cx="${cx}" cy="${cy}" r="${RD}" fill="#000"/>`;
  // disc edge ring: real dark blue line; steady red at shift (gear cue, RL20)
  const edge = stage >= 4 ? '#FF3218' : '#22397A';
  if (stage >= 4) s += `<circle cx="${cx}" cy="${cy}" r="${RD}" fill="none" stroke="${edge}" stroke-width="8" opacity="0.6" filter="url(#g4)"/>`;
  s += `<circle cx="${cx}" cy="${cy}" r="${RD}" fill="none" stroke="${edge}" stroke-width="${stage >= 4 ? 4 : 2.5}"/>`;
  s += `<text x="${cx}" y="${cy - 60}" text-anchor="middle" font-family="Lexend" font-weight="400" font-size="70" fill="#F4F6FA">${mph}</text>`;
  s += `<text x="${cx}" y="${cy - 37}" text-anchor="middle" font-family="Lexend" font-weight="800" font-size="24" fill="#5276D8">MPH</text>`;
  s += `<line x1="${cx - 94}" y1="${cy - 28}" x2="${cx + 94}" y2="${cy - 28}" stroke="#6C7078" stroke-width="2"/>`;
  const gTxt = gear === 0 ? 'R' : gear === 11 ? 'N' : String(gear);
  if (gearPulse) s += `<text x="${cx}" y="${cy + 46}" text-anchor="middle" font-family="Lexend" font-weight="600" font-size="84" fill="#FF3218" opacity="0.7" filter="url(#g8)">${gTxt}</text>`;
  if (mode === 'AUTO') {
    s += `<text x="${cx}" y="${cy + 46}" text-anchor="middle" font-family="Lexend" font-weight="600" font-size="84" fill="#FFFFFF">${gTxt}</text>`;
    if (gear !== 11) {
      s += `<rect x="${cx - 86}" y="${cy - 2}" width="22" height="26" rx="3" fill="none" stroke="#4A6FC4" stroke-width="2"/>`;
      s += `<text x="${cx - 75}" y="${cy + 18}" text-anchor="middle" font-family="Titillium Web" font-weight="700" font-size="20" fill="#4A6FC4">R</text>`;
      s += `<text x="${cx - 48}" y="${cy + 18}" text-anchor="middle" font-family="Titillium Web" font-weight="700" font-size="20" fill="#4A6FC4">N</text>`;
    }
    s += `<rect x="${cx - 32}" y="${cy + 55}" width="64" height="24" rx="5" fill="#787B80"/>`;
    s += `<text x="${cx}" y="${cy + 73}" text-anchor="middle" font-family="Titillium Web" font-weight="700" font-size="19" fill="#05070C">AUTO</text>`;
  } else {
    s += `<text x="${cx}" y="${cy + 46}" text-anchor="middle" font-family="Lexend" font-weight="600" font-size="84" fill="#FFFFFF">${gTxt}</text>`;
    s += `<text x="${cx}" y="${cy + 73}" text-anchor="middle" font-family="Lexend" font-weight="800" font-size="26" fill="#787B80">SPORT</text>`;
  }
  // stopwatch line (the real lap timer place)
  s += `<text x="${cx}" y="${cy + 110}" text-anchor="middle" font-family="Lexend" font-weight="500" font-size="26" fill="#E6E9EE">${lapTxt}</text>`;
  // top-view car icon with four tyre temps (Tire Pressure page replacement)
  const ix = cx + 106, iy = cy + 12;
  s += `<rect x="${ix - 11}" y="${iy - 22}" width="22" height="44" rx="9" fill="none" stroke="#787B80" stroke-width="2"/>`;
  st.tyres.forEach((t, i) => {
    const tx = ix + (i % 2 ? 13 : -17), ty = iy + (i < 2 ? -17 : 7);
    s += `<rect x="${tx}" y="${ty}" width="4" height="10" rx="1.5" fill="${t}"/>`;
  });
  return s;
}

// ---- side wings (no backing panel; real arcs, game-fed replacements) ----------
function wing(side, cx, cy, st) {
  const sg = side === 'L' ? -1 : 1;
  let s = '';
  const g = (a) => sg * a;     // mirror
  const gauge = (aTop, aBot, frac, labels, title, warn, tpos) => {
    // rail (outline track) and live fill from the bottom end
    const a0 = g(aBot), a1 = g(aTop);
    const lo = Math.min(a0, a1), hi = Math.max(a0, a1);
    s += `<path d="${sector(RW - 7, RW + 7, lo, hi, cx, cy)}" fill="none" stroke="${C.wingRail}" stroke-width="1.6"/>`;
    const af = aBot + (aTop - aBot) * frac;
    const f0 = Math.min(g(aBot), g(af)), f1 = Math.max(g(aBot), g(af));
    s += `<path d="${sector(RW - 5, RW + 5, f0, f1, cx, cy)}" fill="${warn ? '#FFB21E' : C.wingFill}" opacity="0.45" filter="url(#g4)"/>`;
    s += `<path d="${sector(RW - 5, RW + 5, f0, f1, cx, cy)}" fill="${warn ? '#FFB21E' : C.wingFill}"/>`;
    // scale ticks and labels outside the arc
    labels.forEach(([t, txt, red]) => {
      const a = g(aBot + (aTop - aBot) * t);
      const [x0, y0] = P(RW + 8, a, cx, cy), [x1, y1] = P(RW + 20, a, cx, cy);
      s += `<line x1="${f(x0)}" y1="${f(y0)}" x2="${f(x1)}" y2="${f(y1)}" stroke="${red ? '#9A2A22' : C.wingRail}" stroke-width="2"/>`;
      if (txt) {
        const [tx, ty] = P(RW + 26, a, cx, cy);
        s += `<text x="${f(tx)}" y="${f(ty + 10)}" text-anchor="${sg < 0 ? 'end' : 'start'}" font-family="Lexend" font-weight="800" font-size="34" fill="#787B80">${txt}</text>`;
      }
    });
    // title icon-label inside the arc
    const am = g(tpos === 'top' ? aTop - 10 : (aTop + aBot) / 2);
    const [ix, iy] = P(RW + (tpos === 'top' ? 22 : 26), am, cx, cy);
    s += `<text x="${f(ix)}" y="${f(iy + 9)}" text-anchor="${sg < 0 ? 'end' : 'start'}" font-family="Lexend" font-weight="800" font-size="28" fill="#787B80">${title}</text>`;
  };
  if (side === 'L') {
    gauge(56, 84, st.tf, [[0, '40'], [0.33, '70'], [0.67, '100'], [1, '130°C', true]], 'FRONT', false, 'top');
    gauge(96, 126, st.fuel, [[0, 'E'], [0.5, ''], [1, 'F']], 'FUEL', st.fuel < 0.15);
  } else {
    gauge(56, 84, st.tr, [[0, '40'], [0.33, '70'], [0.67, '100'], [1, '130°C', true]], 'REAR', false, 'top');
    gauge(96, 126, st.tq, [[0, '0'], [0.5, ''], [1, '8']], 'TORQUE', false);
  }
  // mid value in the gap between the arcs
  const [mx, my] = P(RW + 8, g(90), cx, cy);
  const txt = side === 'L' ? `<tspan fill="#787B80" font-size="31" font-weight="800">LAP </tspan>${st.lap.replace('LAP ', '')}` : st.clock;
  s += `<text x="${f(mx)}" y="${f(my + 11)}" text-anchor="middle" font-family="Lexend" font-weight="600" font-size="36" fill="#E8EBF0">${txt}</text>`;
  return s;
}

// ---- compose ----------------------------------------------------------------
function frame(st) {
  const mode = st.mode || 'SPORT';
  const cx = CX + (st.slide || 0), cy = CY;
  let body = '';
  // wings first (their radius clears the ring)
  body += wing('L', cx, cy, st) + wing('R', cx, cy, st);
  let face;
  if (mode === 'AUTO') face = autoFace(st, cx, cy);
  else face = sportFace(st);
  const darkFl = st.face === 'dark';
  body += face.s;
  // slots: stage cue converging on 12 o'clock (above the gear); limiter strobes all 12
  const slots = Array.from({ length: 12 }, () => ({ lit: false }));
  const S = st.stage;
  const order = [[10, 2], [11, 1], [0]];   // clock positions, pairs closing in on 12
  if (S >= 1 && S <= 3 && !(darkFl && S < 3)) for (let i = 0; i < S; i++) for (const c of order[i]) slots[c] = { lit: true, col: stageCol(S) };
  if (S === 4) for (const c of [10, 11, 0, 1, 2]) slots[c] = { lit: true, col: C.hot };
  if (S === 5) for (let c = 0; c < 12; c++) slots[c] = { lit: true, col: C.hot };   // steady in both phases; only the lamp strobes
  body += centre(st, cx, cy, mode);
  // needle: from just inside the disc edge to the face edge (never over the speed digits)
  if (st.ghost) body += ghostMark(mode === 'AUTO' ? autoA(st.ghost) : sportA(st.ghost), cx, cy);
  const nA = face.needleA;
  if (mode === 'AUTO') body += needle(nA, cx, cy, '#FF4B2B', '#FFD0C4', 130, 212);
  else body += needle(nA, cx, cy, C.needleBlue, C.needleCore, 130, 212);
  body += `<circle cx="${cx}" cy="${cy}" r="${RD}" fill="url(#discShade)" transform="translate(${cx - CX} 0)"/>`;
  body += ring(cx, cy, slots);
  if (st.osd) {
    body += `<rect x="1210" y="1600" width="420" height="440" rx="18" fill="#05070C" stroke="#2A3550" stroke-width="2"/>`;
    body += `<text x="1420" y="1820" text-anchor="middle" font-family="Titillium Web" font-weight="600" font-size="24" fill="#5E6880">OSD panel (fh6-osd)</text>`;
  }
  return `<svg xmlns="http://www.w3.org/2000/svg" width="3840" height="2160" viewBox="0 0 3840 2160"><rect width="3840" height="2160" fill="#000"/>${DEFS}${body}</svg>`;
}

const tyreC = { cool: '#4C7DFF', ok: '#36D47A', warm: '#FFB21E', hot: '#FF3A2E' };
const base = { tf: 0.42, tr: 0.48, fuel: 0.62, tq: 0.30, lap: 'LAP 2', clock: '12:56', tyres: [tyreC.ok, tyreC.ok, tyreC.ok, tyreC.ok] };
const mk = (o) => { const st = { ...base, ...o }; st.stage = stageOf(st.rpm, !!st.onLim); return st; };

const STATES = {
  '01_idle':               mk({ rpm: 900, gear: 11, mph: 0, tf: 0.18, tr: 0.2, tq: 0.04, lapTxt: '0:00:00.00', clock: '12:51', tyres: [tyreC.cool, tyreC.cool, tyreC.cool, tyreC.cool], lap: 'LAP 1' }),
  '02_mid_cruise':         mk({ rpm: 5200, gear: 4, mph: 118, lapTxt: '0:01:12.48', clock: '12:53', tq: 0.36 }),
  '03_redline_strobe':     mk({ rpm: 8680, gear: 5, mph: 152, onLim: true, strobeOn: true, gearPulse: true, lapTxt: '0:01:31.06', clock: '12:54', tf: 0.62, tr: 0.7, tq: 0.88, tyres: [tyreC.warm, tyreC.warm, tyreC.ok, tyreC.ok] }),
  '03b_redline_strobe_off':mk({ rpm: 8680, gear: 5, mph: 152, onLim: true, strobeOn: false, gearPulse: true, lapTxt: '0:01:31.06', clock: '12:54', tf: 0.62, tr: 0.7, tq: 0.88, tyres: [tyreC.warm, tyreC.warm, tyreC.ok, tyreC.ok] }),
  '04_drift_braking':      mk({ rpm: 7100, gear: 3, mph: 74, ghost: 7950, lapTxt: '0:01:44.92', clock: '12:55', tf: 0.7, tr: 0.86, tq: 0.22, fuel: 0.12, tyres: [tyreC.warm, tyreC.warm, tyreC.hot, tyreC.hot] }),
  's0_rest_6000':          mk({ rpm: 6000, gear: 4, mph: 131, lapTxt: '0:01:20.02', tq: 0.7 }),
  's1_stage1_6600':        mk({ rpm: 6600, gear: 4, mph: 140, lapTxt: '0:01:20.40', tq: 0.78 }),
  's2_stage2_7400':        mk({ rpm: 7400, gear: 4, mph: 151, lapTxt: '0:01:20.81', tq: 0.84 }),
  's3_stage3_8000':        mk({ rpm: 8000, gear: 4, mph: 160, lapTxt: '0:01:21.17', tq: 0.86 }),
  's4_shift_8460':         mk({ rpm: 8460, gear: 4, mph: 166, lapTxt: '0:01:21.44', tq: 0.84 }),
  's5_limiter_on':         mk({ rpm: 8680, gear: 4, mph: 168, onLim: true, strobeOn: true, gearPulse: true, lapTxt: '0:01:21.60', tq: 0.8 }),
  's5b_limiter_off':       mk({ rpm: 8680, gear: 4, mph: 168, onLim: true, strobeOn: false, gearPulse: true, lapTxt: '0:01:21.60', tq: 0.8 }),
  '05_auto_cruise':        mk({ mode: 'AUTO', rpm: 5200, gear: 4, mph: 118, lapTxt: 'TRIP A  42.6 mi', clock: '12:53', tq: 0.36 }),
  '06_osd_ring_slide':     mk({ mode: 'AUTO', rpm: 900, gear: 11, mph: 0, slide: 110, osd: true, lapTxt: 'TRIP A  42.6 mi', clock: '12:57', tq: 0.04 }),
};
const D = { face: 'dark' };
Object.assign(STATES, {
  'dim_02_mid_cruise':  mk({ ...STATES['02_mid_cruise'], face: 'dim' }),
  'dim_s4_shift_8460':  mk({ ...STATES['s4_shift_8460'], face: 'dim' }),
  'dark_s0_rest_6000':  mk({ ...STATES['s0_rest_6000'], ...D }),
  'dark_s1_stage1_6600':mk({ ...STATES['s1_stage1_6600'], ...D }),
  'dark_s2_stage2_7400':mk({ ...STATES['s2_stage2_7400'], ...D }),
  'dark_s3_stage3_8000':mk({ ...STATES['s3_stage3_8000'], ...D }),
  'dark_s4_shift_8460': mk({ ...STATES['s4_shift_8460'], ...D }),
  'dark_s5_limiter_on': mk({ ...STATES['s5_limiter_on'], ...D }),
  'dark_s5b_limiter_off':mk({ ...STATES['s5b_limiter_off'], ...D }),
});

fs.mkdirSync(OUT, { recursive: true });
for (const [k, st] of Object.entries(STATES)) fs.writeFileSync(`${OUT}/${k}.svg`, frame(st));
fs.writeFileSync(`${OUT}/states.json`, JSON.stringify({ LIM, SHIFT, ST, LIM_ON, E, T, K, states: Object.fromEntries(Object.entries(STATES).map(([k, v]) => [k, { rpm: v.rpm, stage: v.stage, gear: v.gear, mph: v.mph, mode: v.mode || 'SPORT', face: v.face || 'real' }])) }, null, 1));
console.log('wrote', Object.keys(STATES).length, 'states; shift', SHIFT, 'stages', ST, 'E', E);
