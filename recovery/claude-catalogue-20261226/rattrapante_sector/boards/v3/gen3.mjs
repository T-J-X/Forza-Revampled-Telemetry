// RattrapanteSector board v3 generator (board worker for orch-hypercar, 2026-12-15).
// Answers Lead · Design's v2 HOLD (..\v2_review_orch-reviewers\FINDINGS.md, items 1, 4, 5, 6, 7) and REV-LIMITER-SPEC section 7
// ("Remove the row. Carry the limiter on the arc's red sector and the split hand"): the 15-baton chord is gone; the chapter
// track itself carries build-up, shift and limiter, the 12 o'clock double baton is the only strobe (white-hot, <= 42 px).
// This file writes the vector overlay of one state (transparent background); build3.mjs renders it with visual-review
// render-svg and composites it over the Blender spun-titanium swatch (rail and split-seconds wheel face) of the pre-build kit.
// Hardware is drawn as lit objects: facets from one key light (azimuth -135 deg + 25 deg x g_lat), SVG specular-lighting
// bevels, soft contact shadows, polished chamfers whose brightness follows each edge's normal.
const rad = d => d * Math.PI / 180, f = n => n.toFixed(1);
const clamp = (x, a, b) => Math.min(b, Math.max(a, x));
const hx = h => [1, 3, 5].map(i => parseInt(h.slice(i, i + 2), 16));
export const mix = (a, b, t) => { const pa = hx(a), pb = hx(b); t = clamp(t, 0, 1); return '#' + pa.map((v, i) => Math.round(v + (pb[i] - v) * t).toString(16).padStart(2, '0')).join(''); };
export const C = {
  // hands (live parts, may be bright)
  hgL: '#F6CDB0', hgM: '#C48C6E', hgD: '#4E3226', lume: '#EAE3CB',
  blue: '#2E4C9E', blueHi: '#93A9DA', blueD: '#152452',
  // static hardware (capped: peaks <= 0.35, p95 <= 0.20 relative luminance)
  bgL: '#B08672', bgM: '#8A6252', bgD: '#38261F',            // applied pink-gold batons
  stL: '#A29E97', stM: '#4E5156', stD: '#1A1C1F',            // polished steel / titanium chamfers
  num: '#78716A', tick: '#3E3A35', tickM: '#5C564F', tickK: '#7A746B', label: '#7E776D', redPrint: '#3C0C0F',
  // live light
  ink: '#F4F1EA', go: '#3CC46A', caution: '#F2B33D', warning: '#E0262B', amber: '#FFB02E', cream: '#F3E7C6', hot: '#FFF6E8', hotGlow: '#FFE4C4',
};
export const VIEWS = {
  cockpit: {
    ax: 1920, ay: 1835, env: [1200, 1515, 1440, 560], piv: 640, R: 878, railW: 22, trO: 852, trI: 826, batO: 822, batI: 794, numR: 770, numSize: 36,
    lens: { r0: 500, r1: 740, half: 13, cap: 210 }, fade: [200, 240], handFade: [206, 240],
    wheel: { R: 480, teeth: 468 }, jawA: 19, colW: { x: -300, y: 204, r: 34 }, pivScrew: { x: 300, y: 204 },
    speed: { x: 420, y: 45, cap: 100 }, unit: { x: 420, y: 126 }, shot: { x: 420, y: 186, k: 0.14 }, logo: { x: 672, y: 214, s: 44 }, name: { x: 630, y: 222 },
  },
  hood: {
    ax: 1920, ay: 1760, env: [1040, 1540, 1760, 400], piv: 644, R: 844, railW: 20, trO: 820, trI: 796, batO: 792, batI: 766, numR: 742, numSize: 31,
    lens: { r0: 516, r1: 712, half: 13, cap: 160 }, fade: [132, 180], handFade: [150, 180],
    wheel: null, speed: { x: 410, y: 60, cap: 80 }, unit: { x: 410, y: 128 }, shot: { x: 780, y: 70, k: 0.14 }, logo: { x: -790, y: 80, s: 44 }, name: null,
  },
};
const T = (str, x, y, size, o = {}) => `<text x="${f(x)}" y="${f(y)}" font-family="${o.font || 'Jost'}" font-weight="${o.w || 500}" font-size="${f(size)}" fill="${o.c || C.ink}" fill-opacity="${o.op ?? 1}" text-anchor="${o.a || 'middle'}" letter-spacing="${o.ls || 0}"${o.stroke ? ` stroke="${o.stroke}" stroke-width="${o.sw || 4}" paint-order="stroke" stroke-linejoin="round"` : ''}>${str}</text>`;

export function stageOf(st) {   // REV-LIMITER-SPEC section 4: rest, build-up (from 0.9 x shift_rpm), shift, limiter (fallback in at 0.985 x max)
  if (st.limiter || st.rpm >= 0.985 * st.max) return 'limiter';
  if (st.rpm >= st.shift) return 'shift';
  if (st.rpm >= 0.9 * st.shift) return 'build';
  return 'rest';
}

export function render(view, st, uid = 'a') {
  const v = VIEWS[view], X = x => v.ax + x, Y = y => v.ay + y, px = X(0), py = Y(v.piv);
  const gl = st.gl || 0, az = -135 + 25 * gl, L = [Math.cos(rad(az)), Math.sin(rad(az))];   // screen vector towards the key light (upper left at rest)
  const svgAz = az + 360;                                                                   // SVG feDistantLight azimuth (clockwise from +x)
  const P = (r, deg) => [px + r * Math.sin(rad(deg)), py - r * Math.cos(rad(deg))];
  const U = deg => [Math.sin(rad(deg)), -Math.cos(rad(deg))];                                // outward radial unit
  const Tg = deg => [Math.cos(rad(deg)), Math.sin(rad(deg))];                                // clockwise tangent unit
  const dot = (a, b) => a[0] * b[0] + a[1] * b[1];
  const lit = n => clamp(0.5 + 0.62 * dot(n, L), 0, 1);
  const ang = rpm => rpm <= st.shift ? -55 + 55 * (rpm - st.idle) / (st.shift - st.idle) : Math.min(20, 20 * (rpm - st.shift) / (st.max - st.shift));
  const [ex, ey, ew, eh] = v.env;
  const arcP = (r, a0, a1) => { const [x0, y0] = P(r, a0), [x1, y1] = P(r, a1); return `M${f(x0)} ${f(y0)} A${f(r)} ${f(r)} 0 ${a1 - a0 > 180 ? 1 : 0} 1 ${f(x1)} ${f(y1)}`; };
  const band = (r0, r1, a0, a1) => { const [ax0, ay0] = P(r1, a0), [ax1, ay1] = P(r1, a1), [bx1, by1] = P(r0, a1), [bx0, by0] = P(r0, a0); return `M${f(ax0)} ${f(ay0)} A${f(r1)} ${f(r1)} 0 0 1 ${f(ax1)} ${f(ay1)} L${f(bx1)} ${f(by1)} A${f(r0)} ${f(r0)} 0 0 0 ${f(bx0)} ${f(by0)} Z`; };
  const line = (p0, p1, col, w, extra = '') => `<line x1="${f(p0[0])}" y1="${f(p0[1])}" x2="${f(p1[0])}" y2="${f(p1[1])}" stroke="${col}" stroke-width="${w}" ${extra}/>`;
  const stage = stageOf(st), onLim = stage === 'limiter', strobeOn = onLim && st.strobeOn !== false;
  const am = ang(st.rpm), as = st.split != null ? ang(st.split) : am;
  const aBuild = ang(0.9 * st.shift);
  const L0 = v.lens;
  let s = '';
  // ---------------- defs: bevel filters (static parts capped, hands bright), soft shadow, glow, fades
  s += `<defs>
<filter id="bevS${uid}" x="-15%" y="-15%" width="130%" height="130%"><feGaussianBlur in="SourceAlpha" stdDeviation="1.6" result="b"/><feSpecularLighting in="b" surfaceScale="3.5" specularConstant="0.85" specularExponent="18" lighting-color="#262422" result="s"><feDistantLight azimuth="${f(svgAz)}" elevation="34"/></feSpecularLighting><feComposite in="s" in2="SourceAlpha" operator="in" result="s2"/><feComposite in="SourceGraphic" in2="s2" operator="arithmetic" k1="0" k2="1" k3="1" k4="0"/></filter>
<filter id="bevH${uid}" x="-15%" y="-15%" width="130%" height="130%"><feGaussianBlur in="SourceAlpha" stdDeviation="1.4" result="b"/><feSpecularLighting in="b" surfaceScale="3" specularConstant="1.0" specularExponent="24" lighting-color="#E8D2C2" result="s"><feDistantLight azimuth="${f(svgAz)}" elevation="40"/></feSpecularLighting><feComposite in="s" in2="SourceAlpha" operator="in" result="s2"/><feComposite in="SourceGraphic" in2="s2" operator="arithmetic" k1="0" k2="1" k3="0.8" k4="0"/></filter>
<filter id="sh${uid}" x="-20%" y="-20%" width="140%" height="140%"><feGaussianBlur stdDeviation="4"/></filter>
<filter id="gl${uid}" x="-30%" y="-30%" width="160%" height="160%"><feGaussianBlur stdDeviation="6"/></filter>
<filter id="glS${uid}" x="-40%" y="-40%" width="180%" height="180%"><feGaussianBlur stdDeviation="2.2"/></filter>
<linearGradient id="fd${uid}" gradientUnits="userSpaceOnUse" x1="0" y1="${f(Y(v.fade[0]))}" x2="0" y2="${f(Y(v.fade[1]))}"><stop offset="0" stop-color="#fff"/><stop offset="1" stop-color="#fff" stop-opacity="0"/></linearGradient>
<mask id="mf${uid}" maskUnits="userSpaceOnUse" x="${ex}" y="${ey}" width="${ew}" height="${eh}"><rect x="${ex}" y="${ey}" width="${ew}" height="${eh}" fill="url(#fd${uid})"/></mask>
<linearGradient id="hf${uid}" gradientUnits="userSpaceOnUse" x1="0" y1="${f(Y(v.handFade[0]))}" x2="0" y2="${f(Y(v.handFade[1]))}"><stop offset="0" stop-color="#fff"/><stop offset="1" stop-color="#fff" stop-opacity="0"/></linearGradient>
<mask id="mh${uid}" maskUnits="userSpaceOnUse" x="${ex}" y="${ey}" width="${ew}" height="${eh}"><rect x="${ex}" y="${ey}" width="${ew}" height="${eh}" fill="url(#hf${uid})"/><path d="${band(v.lens.r0, v.lens.r1, -v.lens.half, v.lens.half)}" fill="#000" opacity="0.5"/></mask>
<clipPath id="ce${uid}"><rect x="${ex}" y="${ey}" width="${ew}" height="${eh}"/></clipPath>`;
  // lens setting gradient: bright on the key-light side, never dark on the far side (the rim reads all round, v2 item 4)
  const lc = P((L0.r0 + L0.r1) / 2, 0), lhw = L0.r1 * Math.sin(rad(L0.half)) + 10, lhh = (L0.r1 - L0.r0) / 2 + 10;
  s += `<linearGradient id="lr${uid}" gradientUnits="userSpaceOnUse" x1="${f(lc[0] + L[0] * lhw)}" y1="${f(lc[1] + L[1] * lhh)}" x2="${f(lc[0] - L[0] * lhw)}" y2="${f(lc[1] - L[1] * lhh)}"><stop offset="0" stop-color="#9C9993"/><stop offset="0.38" stop-color="#4A4A4E"/><stop offset="0.78" stop-color="#2E2F33"/><stop offset="1" stop-color="#56575D"/></linearGradient>
<linearGradient id="lc${uid}" gradientUnits="userSpaceOnUse" x1="${f(lc[0] + L[0] * lhw)}" y1="${f(lc[1] + L[1] * lhh)}" x2="${f(lc[0] - L[0] * lhw)}" y2="${f(lc[1] - L[1] * lhh)}"><stop offset="0" stop-color="#9E51FF" stop-opacity="0.06"/><stop offset="0.5" stop-color="#9E51FF" stop-opacity="0"/></linearGradient>`;
  s += `</defs>`;
  const sector = (r0, r1, h) => band(r0, r1, -h, h);

  // ================= DIAL (everything fades at the envelope's bottom edge) =================
  let dial = '';
  // flange: the chapter track is a dark enamel ring (true black face elsewhere); printed red zone from live shift_rpm to the limiter
  for (let a = -55; a < 20; a += 2.5) {                                        // sloped flange (rehaut): its face turns with the arc, so it catches the key light
    const k = Math.pow(Math.max(0, dot(U(a + 1.25), L)), 1.5), red = a >= 0;
    dial += `<path d="${band(v.trI, v.trO, a, Math.min(20, a + 2.56))}" fill="${red ? mix('#2C080A', '#4E1215', k) : mix('#08080A', '#1C1C1F', k)}"/>`;
  }
  // live light on the track (under the printed railway): build-up fill, shift fill, coach band, lit red zone
  const lightBand = (a0, a1, col, op, glow = true) => (glow ? `<path d="${band(v.trI - 2, v.trO + 2, a0, a1)}" fill="${col}" opacity="${op * 0.5}" filter="url(#gl${uid})"/>` : '') + `<path d="${band(v.trI + 1, v.trO - 1, a0, a1)}" fill="${col}" opacity="${op}"/>`;
  if (stage === 'build' && !st.coach) {
    const id = `bf${uid}`, [x0, y0] = P(v.trO, aBuild), [x1, y1] = P(v.trO, am);
    dial += `<defs><linearGradient id="${id}" gradientUnits="userSpaceOnUse" x1="${f(x0)}" y1="${f(y0)}" x2="${f(x1)}" y2="${f(y1)}"><stop offset="0" stop-color="${C.cream}"/><stop offset="1" stop-color="${mix(C.cream, C.amber, 0.55)}"/></linearGradient></defs>`;
    dial += `<path d="${band(v.trI - 2, v.trO + 2, aBuild, am)}" fill="url(#${id})" opacity="0.4" filter="url(#gl${uid})"/><path d="${band(v.trI + 1, v.trO - 1, aBuild, am)}" fill="url(#${id})" opacity="0.92"/>`;
  }
  if (stage === 'shift' || onLim) dial += lightBand(aBuild, 0, C.amber, 1);
  if (onLim) dial += lightBand(0, 20, C.warning, 1);                         // steady red on the limiter, both phases
  if (st.coach && st.split != null) {                                        // the coach: split hand to 12 o'clock, by band
    const d = Math.abs(st.split - st.shift), col = d <= 100 ? C.go : d <= 300 ? C.caution : C.warning;
    dial += lightBand(Math.min(0, as), Math.max(0, as), col, 0.95);
  }
  // railway: two printed rails and the ticks, printed over the light
  dial += `<path d="${arcP(v.trI + 3, -55, 20)}" stroke="${C.tick}" stroke-width="1.3" fill="none"/><path d="${arcP(v.trO - 3, -55, 20)}" stroke="${C.tick}" stroke-width="1.3" fill="none"/>`;
  for (let r = Math.ceil(st.idle / 100) * 100; r <= st.max; r += 100) {
    const a = ang(r); if (a < -55 || a > 20.01) continue; const k = r % 1000 === 0 ? 2 : r % 500 === 0 ? 1 : 0;
    dial += line(P(v.trI + 3, a), P(v.trO - (k ? 3 : 9), a), [C.tick, C.tickM, C.tickK][k], [1.3, 2, 2.6][k]);
  }
  // coach marks at -300, -100, +100 rpm of the live shift point: ticks through the track plus outer pips (no labels: v2 item 5)
  for (const [d, col] of [[-300, C.caution], [-100, C.go], [100, C.go]]) {
    const a = ang(st.shift + d); dial += line(P(v.trI, a), P(v.trO + 4, a), st.coach ? mix(col, '#000000', 0.3) : C.tickM, 2.2);   // neutral steel until the coach is live
  }
  // limiter mark at the live limiter (+20 deg): a short steel stop
  dial += line(P(v.trI - 4, 20), P(v.trO + 1, 20), C.stL, 2.6);
  // applied, faceted pink-gold batons at each 1,000 rpm (facets swap with the key light), numerals printed inside
  const baton = (a, r0, r1, w, col3 = [C.bgD, C.bgM, C.bgL]) => {
    const u = U(a), t = Tg(a), q = (rr, ww) => `${f(px + u[0] * rr + t[0] * ww)} ${f(py + u[1] * rr + t[1] * ww)}`;
    const sp = x => clamp(0.5 + (x - 0.5) * 1.9, 0, 1), bl = 0.85 * sp(lit([t[0] * -1, t[1] * -1])), br = 0.85 * sp(lit(t)), be = 0.8 * lit(u);
    let g = `<g filter="url(#sh${uid})" opacity="0.95"><path d="M${q(r0, -w / 2)} L${q(r1, -w / 2)} L${q(r1, w / 2)} L${q(r0, w / 2)} Z" transform="translate(${f(-L[0] * 6)} ${f(-L[1] * 6)})" fill="#000"/></g>`;
    const eL = bl > br ? -1 : 1, EDGE = /<path d="M[^"]*" stroke="[^"]*" stroke-width="1.1" opacity="0.8"\/>/;                                                // a crisp polished edge on the lit long side
    g += `<path d="M${q(r0 + 1, eL * (w / 2 - 0.6))} L${q(r1 - 1, eL * (w / 2 - 0.6))}" stroke="${C.bgL}" stroke-width="1.1" opacity="0.8"/>`;
    g += `<g filter="url(#bevS${uid})"><path d="M${q(r0 + 2, 0)} L${q(r0, -w / 2)} L${q(r1, -w / 2)} L${q(r1 - 3, 0)} Z" fill="${mix(col3[0], col3[2], bl)}"/><path d="M${q(r0 + 2, 0)} L${q(r0, w / 2)} L${q(r1, w / 2)} L${q(r1 - 3, 0)} Z" fill="${mix(col3[0], col3[2], br)}"/>`;
    g += `<path d="M${q(r1 - 3, 0)} L${q(r1, -w / 2)} L${q(r1, w / 2)} Z" fill="${mix(col3[0], col3[2], be)}"/></g>`;
    return g.replace(EDGE, '') + (g.match(EDGE) || [''])[0];
  };
  for (let k = Math.ceil(st.idle / 1000); k * 1000 <= st.max; k++) {
    const a = ang(k * 1000); if (a < -55 || a > 20.01) continue;
    dial += baton(a, v.batI - 4, v.batO, view === 'hood' ? 12 : 14);
    const [x, y] = P(v.numR, a);
    if (Math.abs(a) < 1.5) continue;                                           // 12 o'clock belongs to the double baton
    if (y - v.ay > v.fade[0] + 6) continue;                                    // would sit in the bottom fade
    dial += T(String(k), x, y + v.numSize * 0.36, v.numSize, { c: C.num });
  }
  // the 12 o'clock double baton (the Double Split's double stick at 12) = the shift index; its inlay is the only strobe
  {
    const w = view === 'hood' ? 8 : 9, gap = view === 'hood' ? 6 : 7, r0 = v.batI - 4, r1 = v.batO + 2, off = (w + gap) / 2;
    const inlay = onLim ? (strobeOn ? C.hot : '#2A201B') : stage === 'shift' ? C.amber : '#2A201B';
    for (const sg of [-1, 1]) {
      const g = baton(0, r0, r1, w);
      dial += `<g transform="translate(${f(sg * off)} 0)">${g}</g>`;
      const x = px + sg * off;
      if (strobeOn) dial += `<rect x="${f(x - 3.5)}" y="${f(py - r1 + 3)}" width="7" height="${f(r1 - r0 - 6)}" rx="2" fill="${C.hotGlow}" opacity="0.55" filter="url(#glS${uid})"/>`;
      dial += `<rect x="${f(x - 1.8)}" y="${f(py - r1 + 5)}" width="3.6" height="${f(r1 - r0 - 10)}" rx="1.5" fill="${inlay}"/>`;
    }
  }
  // the titanium rail: its face is the composited Blender swatch (build3.mjs); here the polished chamfers and machined end cuts
  {
    const r0 = v.R - v.railW, r1 = v.R;
    for (let a = -55; a < 55; a += 1) {
      const m = a + 0.5, u = U(m), bo = Math.pow(Math.max(0, dot(u, L)), 1.6), bi = Math.pow(Math.max(0, -dot(u, L)), 1.6);
      dial += `<path d="${arcP(r1 - 1.2, a, a + 1.02)}" stroke="${mix(C.stD, C.stL, 0.12 + 0.88 * bo)}" stroke-width="2.4" fill="none"/>`;
      dial += `<path d="${arcP(r0 + 1.2, a, a + 1.02)}" stroke="${mix(C.stD, C.stL, 0.12 + 0.88 * bi)}" stroke-width="2.4" fill="none"/>`;
    }
    for (const sg of [-1, 1]) { const a = sg * 55, t = Tg(a); const n = [t[0] * sg, t[1] * sg]; dial += line(P(r0, a), P(r1, a), mix(C.stD, C.stL, 0.15 + 0.85 * Math.max(0, dot(n, L))), 2.4); }
  }
  // ================= MECHANISM (cockpit): split-seconds wheel rim and teeth, ruby chaton, clamp levers, column wheel ==========
  if (v.wheel) {
    const wr = v.wheel.R, rot = st.split != null ? (st.wheelRotHeld ?? 0) : (st.wheelRot || 0);
    let teeth = '';
    for (let k = -60; k <= 60; k++) {
      const a = k * 0.9 + (rot % 0.9), p0 = P(v.wheel.teeth, a), p1 = P(wr + 1, a); if (p1[1] > Y(eh + ey - v.ay)) continue;
      const tl = lit(Tg(a));
      teeth += line(p0, p1, mix('#2A2C30', '#8A8E95', 0.25 + 0.6 * tl), 3);
    }
    dial += `<path d="${arcP(v.wheel.teeth - 0.5, -40, 40)}" stroke="#3A3D42" stroke-width="1.4" fill="none"/>${teeth}`;
    dial += `<path d="${arcP(v.wheel.teeth - 7, -40, 40)}" stroke="${mix(C.stD, C.stL, 0.35)}" stroke-width="1.2" fill="none" opacity="0.8"/>`;
    // ruby in a pink-gold chaton held by three blued screws, carried round with the wheel (stands still while the clamp holds)
    const ra = clamp(as * 0.4, -16, 16), [rx, ry] = P(wr - 46, ra);
    dial += `<g filter="url(#bevS${uid})"><circle cx="${f(rx)}" cy="${f(ry)}" r="15" fill="${C.bgM}"/></g><circle cx="${f(rx)}" cy="${f(ry)}" r="15" fill="none" stroke="${C.bgD}" stroke-width="1"/>`;
    dial += `<defs><radialGradient id="rb${uid}" cx="${f(0.5 + 0.28 * L[0])}" cy="${f(0.5 + 0.28 * L[1])}" r="0.75"><stop offset="0" stop-color="#FF7AA0"/><stop offset="0.35" stop-color="#B0123F"/><stop offset="0.8" stop-color="#5E0820"/><stop offset="1" stop-color="#2A020C"/></radialGradient></defs>`;
    dial += `<circle cx="${f(rx)}" cy="${f(ry)}" r="8.5" fill="url(#rb${uid})"/><circle cx="${f(rx + L[0] * 3.2)}" cy="${f(ry + L[1] * 3.2)}" r="1.6" fill="#FFD8E4"/><circle cx="${f(rx - L[0] * 2.5)}" cy="${f(ry - L[1] * 2.5)}" r="2.4" fill="#FF4A7A" opacity="0.45"/>`;
    for (let k = 0; k < 3; k++) {
      const a2 = ra + 5 + k * 0 , ang2 = 90 + k * 120 + rot, sx = rx + 25 * Math.cos(rad(ang2)), sy = ry + 25 * Math.sin(rad(ang2));
      if (sy > Y(v.fade[1])) continue;
      dial += `<circle cx="${f(sx)}" cy="${f(sy)}" r="5" fill="${C.blueD}"/><circle cx="${f(sx - L[0] * 1.2)}" cy="${f(sy - L[1] * 1.2)}" r="4" fill="${C.blue}"/><line x1="${f(sx - 3.6 * Math.cos(rad(ang2 + 40)))}" y1="${f(sy - 3.6 * Math.sin(rad(ang2 + 40)))}" x2="${f(sx + 3.6 * Math.cos(rad(ang2 + 40)))}" y2="${f(sy + 3.6 * Math.sin(rad(ang2 + 40)))}" stroke="#0A1430" stroke-width="1.3"/><circle cx="${f(sx + L[0] * 2)}" cy="${f(sy + L[1] * 2)}" r="1" fill="${C.blueHi}" opacity="0.7"/>`;
    }
    // clamp levers: polished steel with bright bevels; the jaw pads bite the rim when the split hand is held
    const closed = st.split != null && st.jaw !== 'open', gap = st.jawGap ?? (closed ? 0 : 9);
    for (const sg of [-1, 1]) {
      const a = sg * v.jawA, u = U(a), tg = Tg(a), [rx0, ry0] = P(wr + 1 + gap, a), end = sg < 0 ? [X(v.colW.x) + v.colW.r * 0.95, Y(v.colW.y) - 4] : [X(v.pivScrew.x), Y(v.pivScrew.y)];
      const pad = `M${f(rx0 - tg[0] * 18)} ${f(ry0 - tg[1] * 18)} L${f(rx0 + tg[0] * 18)} ${f(ry0 + tg[1] * 18)} L${f(rx0 + tg[0] * 15 + u[0] * 14)} ${f(ry0 + tg[1] * 15 + u[1] * 14)} L${f(rx0 - tg[0] * 15 + u[0] * 14)} ${f(ry0 - tg[1] * 15 + u[1] * 14)} Z`;
      const p0 = [rx0 + u[0] * 10, ry0 + u[1] * 10], p1 = [p0[0] + sg * 46, p0[1] - 22], pts = [p0, p1, end];
      const pl = pts.map(p => `${f(p[0])} ${f(p[1])}`).join(' L');
      dial += `<g filter="url(#sh${uid})" opacity="0.6" transform="translate(${f(-L[0] * 5)} ${f(-L[1] * 5)})"><path d="M${pl}" stroke="#000" stroke-width="18" fill="none" stroke-linejoin="miter"/></g>`;
      dial += `<g filter="url(#bevS${uid})"><path d="M${pl}" stroke="#25282C" stroke-width="17" fill="none" stroke-linejoin="miter" stroke-linecap="butt"/><path d="${pad}" fill="#33373D"/></g>`;
      for (let k = 0; k < 2; k++) {                                              // polished chamfer on the edge that faces the key light
        const [a0, a1] = [pts[k], pts[k + 1]], d = [a1[0] - a0[0], a1[1] - a0[1]], ln = Math.hypot(...d), n = [-d[1] / ln, d[0] / ln], sd = dot(n, L) >= 0 ? 1 : -1, b = Math.abs(dot(n, L));
        dial += line([a0[0] + n[0] * 7.6 * sd, a0[1] + n[1] * 7.6 * sd], [a1[0] + n[0] * 7.6 * sd, a1[1] + n[1] * 7.6 * sd], mix(C.stD, C.stL, 0.3 + 0.52 * b), 1.8, 'stroke-linecap="round"');
        dial += line([a0[0] - n[0] * 7.6 * sd, a0[1] - n[1] * 7.6 * sd], [a1[0] - n[0] * 7.6 * sd, a1[1] - n[1] * 7.6 * sd], mix(C.stD, C.stL, 0.18), 1.2);
      }
      dial += `<path d="${pad}" fill="none" stroke="${mix(C.stD, C.stL, 0.6)}" stroke-width="1.2"/>`;
    }
    // pivot screw (right) and the castellated column wheel (left): seven columns, steps one column at the capture and one at the catch-up
    { const sx = X(v.pivScrew.x), sy = Y(v.pivScrew.y);
      dial += `<g filter="url(#bevS${uid})"><circle cx="${f(sx)}" cy="${f(sy)}" r="13" fill="#2C2F34"/></g><circle cx="${f(sx)}" cy="${f(sy)}" r="7" fill="${C.blue}"/><line x1="${f(sx - 6)}" y1="${f(sy + 2)}" x2="${f(sx + 6)}" y2="${f(sy - 2)}" stroke="#0A1430" stroke-width="1.6"/><circle cx="${f(sx + L[0] * 3)}" cy="${f(sy + L[1] * 3)}" r="1.3" fill="${C.blueHi}" opacity="0.4"/>`; }
    { const cx0 = X(v.colW.x), cy0 = Y(v.colW.y), cr = v.colW.r; let cw = `<circle cx="${f(cx0)}" cy="${f(cy0)}" r="${f(cr * 0.72)}" fill="#24262A"/>`;
      for (let k = 0; k < 7; k++) {
        const a = (st.colStep || 0) * (360 / 14) + k * 360 / 7, c0 = a - 13, c1 = a + 13;
        const pa = d2 => [cx0 + cr * Math.sin(rad(d2)), cy0 - cr * Math.cos(rad(d2))], pb = d2 => [cx0 + cr * 0.7 * Math.sin(rad(d2)), cy0 - cr * 0.7 * Math.cos(rad(d2))];
        const [ax0, ay0] = pa(c0), [ax1, ay1] = pa(c1), [bx1, by1] = pb(c1 + 4), [bx0, by0] = pb(c0 - 4);
        cw += `<path d="M${f(bx0)} ${f(by0)} L${f(ax0)} ${f(ay0)} A${f(cr)} ${f(cr)} 0 0 1 ${f(ax1)} ${f(ay1)} L${f(bx1)} ${f(by1)} Z" fill="${mix('#24262A', '#6A6E75', lit([Math.sin(rad(a)), -Math.cos(rad(a))]))}"/>`;
      }
      dial += `<g filter="url(#sh${uid})" opacity="0.6"><circle cx="${f(cx0 - L[0] * 5)}" cy="${f(cy0 - L[1] * 5)}" r="${cr}" fill="#000"/></g><g filter="url(#bevS${uid})">${cw}</g>`;
      dial += `<circle cx="${f(cx0)}" cy="${f(cy0)}" r="${f(cr * 0.36)}" fill="${C.blueD}"/><circle cx="${f(cx0 - L[0])}" cy="${f(cy0 - L[1])}" r="${f(cr * 0.3)}" fill="${C.blue}"/><line x1="${f(cx0 - cr * 0.28)}" y1="${f(cy0)}" x2="${f(cx0 + cr * 0.28)}" y2="${f(cy0)}" stroke="#0A1430" stroke-width="1.6" transform="rotate(${f((st.colStep || 0) * 25.7)} ${f(cx0)} ${f(cy0)})"/><circle cx="${f(cx0 + L[0] * 4)}" cy="${f(cy0 + L[1] * 4)}" r="1.4" fill="${C.blueHi}" opacity="0.4"/>`;
    }
  }
  s += `<g mask="url(#mf${uid})">${dial}</g>`;

  // ================= HANDS: faceted pink-gold lance with a lume insert, blued-steel split hairline on top =================
  const handTip = v.trI + 16, s0 = (py - Y(v.env[1] + v.env[3] - v.ay)) / 1;
  const handMain = (a) => {
    const u = U(a), t = Tg(a), q = (rr, ww) => `${f(px + u[0] * rr + t[0] * ww)} ${f(py + u[1] * rr + t[1] * ww)}`;
    const rRoot = Math.max(0, (py - (ey + eh)) / Math.cos(rad(a)) - 20), b0 = 0.66 * handTip, b1 = 0.9 * handTip, W = 10, w0 = 4.5;
    const bl = lit([-t[0], -t[1]]), br = lit(t);
    const outline = `M${q(rRoot, -w0)} L${q(b0, -w0)} L${q(b1, -W)} L${q(handTip, 0)} L${q(b1, W)} L${q(b0, w0)} L${q(rRoot, w0)} Z`;
    let g = `<g filter="url(#sh${uid})" opacity="0.8" transform="translate(${f(-L[0] * 9)} ${f(-L[1] * 9)})"><path d="${outline}" fill="#000"/></g>`;
    g += `<g filter="url(#bevH${uid})"><path d="M${q(rRoot, 0)} L${q(rRoot, -w0)} L${q(b0, -w0)} L${q(b1, -W)} L${q(handTip, 0)} Z" fill="${mix(C.hgD, C.hgL, bl)}"/><path d="M${q(rRoot, 0)} L${q(rRoot, w0)} L${q(b0, w0)} L${q(b1, W)} L${q(handTip, 0)} Z" fill="${mix(C.hgD, C.hgL, br)}"/></g>`;
    // lume insert in the lance blade (the brief's primary-colour core; the Double Split finish shows day lume). Shift and limiter: steady shift colour
    const lumeCol = (stage === 'shift' || onLim) ? C.amber : C.lume, i0 = b0 + 8, i1 = b1, it = handTip - 14;
    const ins = `M${q(i0, -2.2)} L${q(i1, -6.4)} L${q(it, 0)} L${q(i1, 6.4)} L${q(i0, 2.2)} Z`;
    g += `<path d="M${q(i0 - 3, -2)} L${q(i1, -7.6)} L${q(it + 4, 0)} L${q(i1, 7.6)} L${q(i0 - 3, 2)} Z" fill="${mix(C.hgD, '#000000', 0.35)}"/><path d="${ins}" fill="${lumeCol}"/>`;
    if (stage === 'shift' || onLim) g += `<path d="${ins}" fill="${C.amber}" opacity="0.55" filter="url(#glS${uid})"/>`;
    return g;
  };
  const handSplit = (a) => {
    const rRoot = Math.max(0, (py - (ey + eh)) / Math.cos(rad(a)) - 20), h0 = P(rRoot, a), h1 = P(handTip + 2, a), hb = P(0.66 * handTip + 6, a), id = `bs${uid}${Math.round(a * 10)}`;
    const gli = clamp(0.5 + 0.5 * dot(Tg(a), L), 0, 1);
    return `<defs><linearGradient id="${id}" gradientUnits="userSpaceOnUse" x1="${f(h0[0])}" y1="${f(h0[1])}" x2="${f(h1[0])}" y2="${f(h1[1])}"><stop offset="0" stop-color="${C.blueD}"/><stop offset="0.55" stop-color="${C.blue}"/><stop offset="${f(0.7 + 0.2 * gli)}" stop-color="${mix(C.blue, C.blueHi, 0.55)}"/><stop offset="1" stop-color="${C.blue}"/></linearGradient></defs>` +
      line(h0, hb, '#000', 4.4, 'opacity="0.5" stroke-linecap="round"') + line(h0, h1, `url(#${id})`, 2.2, 'stroke-linecap="round"');
  };
  s += `<g mask="url(#mh${uid})">${handMain(am)}${handSplit(as)}</g>`;

  // ================= GEAR LENS: flat sapphire sector, polished setting all round, crescent from the key light =================
  {
    const h = L0.half, path = sector(L0.r0, L0.r1, h);
        const lensLit = stage === 'shift' || onLim;
    s += `<g filter="url(#bevS${uid})"><path d="${path}" fill="none" stroke="url(#lr${uid})" stroke-width="7" stroke-linejoin="round"/></g>`;
    if (lensLit) s += `<path d="${path}" fill="none" stroke="${C.amber}" stroke-width="9" stroke-linejoin="round" opacity="0.45" filter="url(#gl${uid})"/><path d="${path}" fill="none" stroke="${C.amber}" stroke-width="3" stroke-linejoin="round"/>`;
    // inner sapphire bevel: a 1 px line inside the setting, brightest where the bevel faces the key light (GGX crescent), and a
    // faint internal reflection on the opposite bevel
    const ri0 = L0.r0 + 6, ri1 = L0.r1 - 6, hi = h - 6.2 / (L0.r0 / 57.3);
    const crescent = (r, a0, a1, w, op, col = '#9A9EA5') => `<path d="${arcP(r, a0, a1)}" stroke="${col}" stroke-width="${w}" fill="none" opacity="${op}" stroke-linecap="round"/>`;
    const topFace = clamp(-L[1], 0, 1), leftFace = clamp(-L[0], 0, 1);
    s += `<path d="${sector(ri0, ri1, hi)}" fill="none" stroke="#3A3C42" stroke-width="1" opacity="0.8"/>`;
    { const aKey = -hi + 2 + 9 * gl;                                                                   // GGX lobe of the key light on the top bevel
      for (let a = -hi; a < hi; a += 0.5) { const op = 0.95 * Math.exp(-(((a + 0.25 - aKey) / 3.2) ** 2)) * (0.4 + 0.6 * topFace); if (op > 0.03) s += `<path d="${arcP(ri1, a, a + 0.52)}" stroke="#9A9EA5" stroke-width="2" fill="none" opacity="${f(op)}"/>`; } }
    s += line(P(ri0 + 12, -hi), P(ri1 - 18, -hi), '#8C9098', 1.4, `opacity="${f(0.25 + 0.55 * leftFace)}" stroke-linecap="round"`);
    s += crescent(ri0, hi - 6, hi - 0.3, 1.2, 0.3);                                                    // internal reflection, far corner
    // the gear, printed on the underside of the crystal: the hands pass behind it; a black keyline keeps it whole over a hand
    const gc = P((L0.r0 + L0.r1) / 2, 0), dx = st.gearDx ?? 0;
    const gs = st.gear === '10' ? 0.78 : 1;
    s += T(st.gear, gc[0] + dx, gc[1] + L0.cap * 0.5, L0.cap / 0.7, { font: 'Saira Condensed', w: 800, c: C.ink, stroke: '#000', sw: 6 });
    void gs;
  }

  // ================= SPEED, SHOT GROUP, NAME =================
  s += T(String(Math.round(st.kmh)), X(v.speed.x), Y(v.speed.y) + v.speed.cap * 0.5, v.speed.cap / 0.7, { font: 'Saira Condensed', w: 600, c: C.ink, ls: 2 });
  s += T('km/h', X(v.unit.x), Y(v.unit.y), view === 'hood' ? 24 : 26, { c: C.label, ls: 1 });
  { // shot group: a target, inner ring = +-100 rpm (go), outer ring = +-300 (caution); dots offset by the shift's delta
    const sx = X(v.shot.x), sy = Y(v.shot.y), k = v.shot.k;
    s += `<circle cx="${f(sx)}" cy="${f(sy)}" r="${f(100 * k)}" fill="none" stroke="${C.tickM}" stroke-width="1.4"/><circle cx="${f(sx)}" cy="${f(sy)}" r="${f(300 * k)}" fill="none" stroke="${C.tick}" stroke-width="1.4"/>`;
    s += line([sx - 52, sy], [sx + 52, sy], C.tick, 1.2) + line([sx, sy - 48], [sx, sy + 48], C.tick, 1.2);
    st.shots.forEach((dl, i) => {
      const col = Math.abs(dl) <= 100 ? C.go : Math.abs(dl) <= 300 ? C.caution : C.warning, x = sx + clamp(dl * k, -48, 48), y = sy + (i - 2) * 9;
      s += `<circle cx="${f(x)}" cy="${f(y)}" r="${i === 4 ? 7.5 : 5.5}" fill="${col}" opacity="${f(0.5 + i * 0.12)}"${i === 4 ? ` stroke="${C.ink}" stroke-width="1.2"` : ''}/>`;
    });
  }
  { const lx = X(v.logo.x), ly = Y(v.logo.y), h2 = v.logo.s / 2;   // logo zone (brand emblem; neutral test mark on the board)
    s += `<rect x="${f(lx - h2)}" y="${f(ly - h2)}" width="${v.logo.s}" height="${v.logo.s}" rx="8" fill="none" stroke="${C.label}" stroke-width="2"/><circle cx="${f(lx)}" cy="${f(ly)}" r="10" fill="none" stroke="${C.label}" stroke-width="2"/><path d="M${f(lx - h2)} ${f(ly + 9)} L${f(lx + h2)} ${f(ly - 9)}" stroke="${C.label}" stroke-width="2"/>`;
    if (v.name) s += T('DRIVER', X(v.name.x), Y(v.name.y), 19, { font: 'Michroma', w: 400, c: C.label, a: 'end', ls: 1 }); }
  void s0;
  return `<g clip-path="url(#ce${uid})">${s}</g>`;
}
export const wrap = body => `<svg xmlns="http://www.w3.org/2000/svg" width="3840" height="2160" viewBox="0 0 3840 2160">${body}</svg>`;
export const base = { idle: 900, shift: 7760, max: 8000, shots: [-140, 60, 230, -40, 20], colStep: 0, wheelRot: 0, split: null, coach: false, limiter: false, gl: 0 };
export const STATES = [
  { ...base, id: '01_idle', rpm: 900, kmh: 0, gear: 'N' },
  { ...base, id: '02_mid_cruise', rpm: 4600, kmh: 128, gear: '4', wheelRot: 8 },
  { ...base, id: '03_build_up', rpm: 7350, kmh: 171, gear: '4', wheelRot: 12 },
  { ...base, id: '04_shift', rpm: 7800, kmh: 182, gear: '4', wheelRot: 14 },
  { ...base, id: '05_limiter', rpm: 8000, kmh: 187, gear: '4', limiter: true, strobeOn: true, wheelRot: 15 },
  { ...base, id: '05b_limiter_off', rpm: 8000, kmh: 187, gear: '4', limiter: true, strobeOn: false, wheelRot: 15 },
  { ...base, id: '06_drift_braking', rpm: 5600, kmh: 96, gear: '3', split: 7500, coach: true, colStep: 1, gl: 1.0, shots: [60, 230, -40, 20, -260] },
];
