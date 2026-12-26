// Board R2.5 from R2.4e: the blind read's findings and the ring's clearances.
const fs = require('fs');
let s = fs.readFileSync(__dirname + '/gen_r24e.js', 'utf8');
const r = (a, b, n = 1) => { const c = s.split(a).length - 1; if (c !== n) throw new Error(`expected ${n}, found ${c}: ${a.slice(0, 90)}`); s = s.split(a).join(b); };

// --- views: gear up, speed down, side figures out, and how far the well may slide (side, ahead, back)
r("gearCap: 176, gearY: 1722, speedCap: 84, speedY: 2040, ball: 26, jewel: [32, 20],\n    reach: 1500, dissolve: 100, cell: 36, metricDx: 330,",
  "gearCap: 176, gearY: 1710, speedCap: 84, speedY: 2056, ball: 26, jewel: [32, 20], slide: [445, 174, 85],\n    reach: 1500, dissolve: 110, cell: CELLS[0], metricDx: 430,");
r("gearCap: 150, gearY: 1706, speedCap: 84, speedY: 1920, ball: 20, jewel: [30, 16],\n    reach: 1500, dissolve: 90, cell: 36, metricDx: 360,",
  "gearCap: 150, gearY: 1702, speedCap: 78, speedY: 1930, ball: 20, jewel: [30, 16], slide: [486, 48, 48],\n    reach: 1500, dissolve: 90, cell: CELLS[1], metricDx: 480,");
r("gearCap: 168, gearY: 1764, speedCap: 88, speedY: 2076, ball: 28, jewel: [34, 22],", "gearCap: 168, gearY: 1752, speedCap: 84, speedY: 2088, ball: 28, jewel: [34, 22], slide: [445, 174, 61],");
r("const VIEWS = {", "const CELLS = (process.env.CELLS || '44,54').split(',').map(Number);\nconst VIEWS = {");

// --- the slide law: half a sigma per g, easing off toward the view's limit, so the ring never reaches a reading
r("  const mag = Math.min(1.65, Math.hypot(glat, glong));", "  const mag = Math.hypot(glat, glong);");
r("  const sc = 0.5 * v.s; // half a sigma per g\n  const g = Math.min(1, 1.65 / Math.max(1e-6, Math.hypot(glat, glong)));\n  return { D, wx: -glat * sc * g, wz: -glong * sc * g };",
  "  const ease = (g, lim) => lim * (1 - Math.exp((-0.5 * v.s * Math.abs(g)) / lim));\n  return { D, wx: -Math.sign(glat) * ease(glat, v.slide[0]), wz: glong < 0 ? ease(glong, v.slide[1]) : -ease(glong, v.slide[2]) };");
r("  { id: 'G1_parallax_rest',", "  { id: 'J_launch', label: 'J · full throttle in 2nd, 1.1 g', rpm: 7000, gear: '2', mph: 41, glat: 0.05, glong: 1.1, boost: 23.4, lap: '0:03.2', lapNo: 1, flow: 0.4, beta: 0 },\n  { id: 'G1_parallax_rest',");

// --- lattice: a cross thread is as bright as its share of the row, so rows that crowd together far away do not turn to haze;
//     the sheet's far edge is round, not a straight cut
r("  const alphaAt = (Z, y) => {\n    // dissolve over v.dissolve px below yFar (smoothstep)\n    const t = Math.max(0, Math.min(1, (y - yFar) / v.dissolve));\n    return t * t * (3 - 2 * t);\n  };",
  "  const yMid = v.H + (v.f * v.h) / v.Zc;\n  const alphaAt = (Z, y, x = 1920) => {\n    const u = Math.min(1, Math.abs(x - 1920) / (0.5 * ew)), top = yFar + (yMid - yFar) * (1 - Math.sqrt(1 - u * u));\n    const t = Math.max(0, Math.min(1, (y - top) / v.dissolve));\n    return t * t * (3 - 2 * t);\n  };\n  const crowd = (Z) => Math.min(1, (v.f * v.h * cell) / (Z * Z) / v.row);");
r("  function emitLine(sample, keep, torn4 = false) {", "  function emitLine(sample, keep, torn4 = false, cross = false) {");
r("      const a = alphaAt(Z, p[1]) * shade(X, Z) * sideAt(p[0], p[1]) * (1 - 0.9 * near);", "      const a = alphaAt(Z, p[1], p[0]) * (cross ? crowd(Z) : 1) * shade(X, Z) * sideAt(p[0], p[1]) * (1 - 0.9 * near);");
r("        const g = torn ? 0 : alphaAt(Z, p[1]) * sideAt(p[0], p[1]) * near;", "        const g = torn ? 0 : alphaAt(Z, p[1], p[0]) * sideAt(p[0], p[1]) * near;");
r("      const e = keep * rimLight(X, Z) * alphaAt(Z, p[1]) * sideAt(p[0], p[1]);", "      const e = keep * rimLight(X, Z) * alphaAt(Z, p[1], p[0]) * sideAt(p[0], p[1]);");
r("    emitLine(s, keepV);", "    emitLine(s, keepV, false, true);");
r("rimW: [15, 7.5],\n  },\n  hood", "rimW: [15, 7.5], row: 7.5,\n  },\n  hood");
r("rimW: [15, 7.5],\n  },\n  compact", "rimW: [15, 7.5], row: 5,\n  },\n  compact");
r("rimW: [18, 9],", "rimW: [18, 9], row: 9,");

// --- softer pools under the figures
r('<radialGradient id="pool"><stop offset="0" stop-color="#000" stop-opacity="1"/><stop offset="0.55" stop-color="#000" stop-opacity="0.92"/>', '<radialGradient id="pool"><stop offset="0" stop-color="#000" stop-opacity="0.86"/><stop offset="0.5" stop-color="#000" stop-opacity="0.72"/>');
r("    [1920 - v.metricDx - 140, ySide0 + 2, 230, 105],\n    [1920 + v.metricDx + 140, ySide0 + 2, 230, 105],", "    [1920 - v.metricDx - 80, ySide0 + 2, 210, 110],\n    [1920 + v.metricDx + 80, ySide0 + 2, 210, 110],");

// --- a hollow, not a disc: the wall that faces the driver is lit, the near wall turns away
r("      push(`<g mask=\"url(#part)\"><circle r=\"1\" fill=\"url(#cupFill)\" transform=\"matrix(${m[0]} ${m[1]} ${m[2]} ${m[3]} ${1920 + cx} ${v.H + cy})\"/></g>`);",
  "      push(`<linearGradient id=\"cupShade\" gradientUnits=\"userSpaceOnUse\" x1=\"0\" y1=\"-1\" x2=\"0\" y2=\"1\"><stop offset=\"0\" stop-color=\"#000\" stop-opacity=\"0\"/><stop offset=\"0.4\" stop-color=\"#000\" stop-opacity=\"0.08\"/><stop offset=\"0.75\" stop-color=\"#000\" stop-opacity=\"0.42\"/><stop offset=\"1\" stop-color=\"#000\" stop-opacity=\"0.62\"/></linearGradient>`);\n      push(`<g mask=\"url(#part)\"><circle r=\"1\" fill=\"url(#cupFill)\" transform=\"matrix(${m[0]} ${m[1]} ${m[2]} ${m[3]} ${1920 + cx} ${v.H + cy})\"/><circle r=\"1\" fill=\"url(#cupShade)\" transform=\"matrix(${m[0]} ${m[1]} ${m[2]} ${m[3]} ${1920 + cx} ${v.H + cy})\"/></g>`);");

// --- the rim's lips: a track you can see all the way round; beside the light they take the light's colour, both alike
r("    const lum = (sgn) => (th) => 0.11 + 0.10 * Math.max(0, sgn * -Math.cos(th)) + 0.62 * spec(th, sgn, 0.10) + 0.22 * spec(th, sgn, 0.32);\n    lipSeg(0.86, 2.4, lum(1));\n    lipSeg(-0.86, 2.4, lum(-1));",
  "    const litAt = (th) => lit || Math.abs(th) / Math.PI < frNow;\n    const lum = (sgn) => (th) => litAt(th) ? 0 : 0.30 + 0.10 * Math.max(0, sgn * -Math.cos(th)) + 0.45 * spec(th, sgn, 0.10) + 0.18 * spec(th, sgn, 0.32);\n    lipSeg(0.86, 2.4, lum(1));\n    lipSeg(-0.86, 2.4, lum(-1));\n    const lipGlow = stage === 'limiter' ? '#FF9AA0' : lit ? '#CFE0FF' : '#7FB2FF';\n    lipSeg(0.86, 2.0, (th) => (litAt(th) ? 0.55 : 0), lipGlow);\n    lipSeg(-0.86, 2.0, (th) => (litAt(th) ? 0.55 : 0), lipGlow);");
r("    const lipSeg = (dr, w, lum) => {", "    const lipSeg = (dr, w, lum, col = '#E9EDF2') => {");
r('stroke="#E9EDF2" stroke-opacity="${o.toFixed(3)}" stroke-width="${(w * widthAt(Z) / RW[0]).toFixed(2)}"/>`);', 'stroke="${col}" stroke-opacity="${o.toFixed(3)}" stroke-width="${Math.max(1.4, w * widthAt(Z) / RW[0]).toFixed(2)}"/>`);');

// --- the fill: finer steps (no ripple), and a build-up that gathers light toward the shift
r("    const n = Math.max(4, Math.round(120 * (t1 / Math.PI)));", "    const n = Math.max(4, Math.round(220 * (t1 / Math.PI)));");
r("  // glow halo (wide), then core with taper 9 px near -> 5 px far\n  push(`<g filter=\"url(#g16)\">`);", "  // glow halo (wide), then core with taper 9 px near -> 5 px far\n  const bq = Math.max(0, Math.min(1, (st.rpm - STAGE1) / (SHIFT_RPM - STAGE1))), gather = stage === 'build' ? 0.35 + 0.65 * bq : 0;\n  push(`<g filter=\"url(#g16)\" mask=\"url(#part)\">`);");
r('stroke-opacity="${lit ? 0.75 : 0.30}" stroke-width="${lit ? 24 : 14}"', 'stroke-opacity="${lit ? 0.75 : 0.30 + 0.36 * gather}" stroke-width="${lit ? 24 : 14 + 8 * gather}"');
r("        if (head < 0.16) col = ACCENT;", "        col = mix(col, '#9BE1FF', Math.max(0, 1 - head / (0.20 + 0.45 * gather)));");
r('      push(`<line x1="${f2(a[i].p[0])}" y1="${f2(a[i].p[1])}" x2="${f2(a[i + 1].p[0])}" y2="${f2(a[i + 1].p[1])}" stroke="${col}" stroke-width="${wpx.toFixed(1)}" stroke-linecap="round"/>`);',
  '      push(`<line x1="${a[i].p[0].toFixed(2)}" y1="${a[i].p[1].toFixed(2)}" x2="${a[i + 1].p[0].toFixed(2)}" y2="${a[i + 1].p[1].toFixed(2)}" stroke="${col}" stroke-width="${wpx.toFixed(2)}" stroke-linecap="round"/>`);');
r('stroke="#FFFFFF" stroke-opacity="${lit ? 0.72 : 0.6}" stroke-width="2.6" stroke-linecap="round"/>`);', 'stroke="#FFFFFF" stroke-opacity="${lit ? 0.72 : 0.6 + 0.3 * gather}" stroke-width="${(2.6 + 1.2 * gather).toFixed(2)}" stroke-linecap="round" stroke-linejoin="round"/>`);');
r("      const r = stage === 'build' ? 9 : 7;", "      const r = stage === 'build' ? 9 + 2 * bq : 7;");
r("    const a = []; for (let i = 0; i <= n; i++) a.push(ringPt(t0", "    const a = []; for (let i = 0; i <= n; i++) a.push(ringPt(t0", 0);

// --- the jewel: dark until the limiter, but a lens in a seat that takes the rim's light at its ends
r("      // a cold glint on the unlit lens so it reads as glass-in-a-seat, not a hole\n", "      if (lit) {\n        const hc = stage === 'limiter' ? WARN : PRIMARY;\n        push(`<linearGradient id=\"jewelEdge\" x1=\"0\" y1=\"0\" x2=\"1\" y2=\"0\"><stop offset=\"0\" stop-color=\"#fff\" stop-opacity=\"0.95\"/><stop offset=\"0.3\" stop-color=\"${hc}\" stop-opacity=\"0.55\"/><stop offset=\"0.7\" stop-color=\"${hc}\" stop-opacity=\"0.55\"/><stop offset=\"1\" stop-color=\"#fff\" stop-opacity=\"0.95\"/></linearGradient><linearGradient id=\"jewelBelly\" x1=\"0\" y1=\"0\" x2=\"0\" y2=\"1\"><stop offset=\"0.35\" stop-color=\"${hc}\" stop-opacity=\"0\"/><stop offset=\"1\" stop-color=\"${hc}\" stop-opacity=\"0.6\"/></linearGradient>`);\n        push(`<ellipse cx=\"${f2(j[0])}\" cy=\"${f2(j[1])}\" rx=\"${jw / 2 - 1}\" ry=\"${jh / 2 - 1}\" fill=\"url(#jewelBelly)\" stroke=\"url(#jewelEdge)\" stroke-width=\"2.4\"/>`);\n      }\n      // a cold glint on the unlit lens so it reads as glass-in-a-seat, not a hole\n");

// --- the slip chevron: clear of the ball, and there only while the car slides
r("  if (st.mph > 11) {\n    const b = (st.beta * Math.PI) / 180;\n    const L = 120;", "  const slideT = Math.max(0, Math.min(1, (Math.abs(st.beta) - 2) / 4)), slideA = slideT * slideT * (3 - 2 * slideT);\n  if (st.mph > 11 && slideA > 0) {\n    const b = (st.beta * Math.PI) / 180;\n    const [L0, L, back, wide] = vname === 'hood' ? [120, 300, 60, 34] : [110, 240, 42, 26];");
r("    const base = [Math.sin(b) * 52, v.Zc + Math.cos(b) * 52];", "    const base = [Math.sin(b) * L0, v.Zc + Math.cos(b) * L0];");
r("    const side = [Math.cos(b) * 14, -Math.sin(b) * 14];", "    const side = [Math.cos(b) * wide, -Math.sin(b) * wide];");
r("Math.sin(b) * 22", "Math.sin(b) * back", 2);
r("Math.cos(b) * 22", "Math.cos(b) * back", 2);
r('stroke-opacity="0.7" stroke-width="3" stroke-linecap="round"/>`);\n    const side', 'stroke-opacity="${(0.9 * slideA).toFixed(3)}" stroke-width="3.4" stroke-linecap="round"/>`);\n    const side');
r('stroke="${col}" stroke-opacity="0.7" stroke-width="3" stroke-linejoin="round" stroke-linecap="round"/>`);', 'stroke="${col}" stroke-opacity="${(0.9 * slideA).toFixed(3)}" stroke-width="3.4" stroke-linejoin="round" stroke-linecap="round"/>`);');

// --- the ball: a shadow away from the key, and the lit bowl in its lower half
r('  push(`<ellipse cx="${f2(contact[0])}" cy="${f2(contact[1] + 2)}" rx="${R * 1.25}" ry="${R * 0.34}" fill="url(#ballShadow)"/>`);',
  '  push(`<ellipse cx="${f2(contact[0] + R * 0.42)}" cy="${f2(contact[1] + R * 0.14)}" rx="${R * 1.9}" ry="${R * 0.56}" fill="url(#ballShadow)"/>`);\n  push(`<ellipse cx="${f2(contact[0])}" cy="${f2(contact[1] + 1)}" rx="${R * 1.05}" ry="${R * 0.30}" fill="url(#ballShadow)"/>`);');
r("  // reflection of the lit ring on the lower hemisphere\n", "  // the lit bowl fills the lower half, dark again at the foot where the ball shades itself\n  {\n    const gc = stage === 'limiter' ? WARN : tear ? CAUTION : PRIMARY, k = lit ? 0.92 : 0.16 + 0.30 * frNow + 0.2 * gather;\n    push(`<linearGradient id=\"bowl\" gradientUnits=\"userSpaceOnUse\" x1=\"0\" y1=\"${f2(bc[1] + R * 0.1)}\" x2=\"0\" y2=\"${f2(bc[1] + R)}\"><stop offset=\"0\" stop-color=\"${gc}\" stop-opacity=\"0\"/><stop offset=\"0.28\" stop-color=\"${gc}\" stop-opacity=\"${k.toFixed(3)}\"/><stop offset=\"0.7\" stop-color=\"${gc}\" stop-opacity=\"${(k * 0.5).toFixed(3)}\"/><stop offset=\"1\" stop-color=\"#000\" stop-opacity=\"0.6\"/></linearGradient>`);\n    push(`<path d=\"M ${f2(bc[0] - R)} ${f2(bc[1] + R * 0.12)} Q ${f2(bc[0])} ${f2(bc[1] + R * 0.72)} ${f2(bc[0] + R)} ${f2(bc[1] + R * 0.12)} L ${f2(bc[0] + R)} ${f2(bc[1] + R)} L ${f2(bc[0] - R)} ${f2(bc[1] + R)} Z\" fill=\"url(#bowl)\"/>`);\n  }\n  // reflection of the lit ring on the lower hemisphere\n");

// --- the speed on the same axis as the gear and the ball
r("  const sx0 = 1920 - (cells * adv) / 2 - 34;", "  const sx0 = 1920 - (cells * adv) / 2, pair = digits.length < cells ? -((cells - digits.length) * adv) / 2 : 0;");
r("    const cx = sx0 + adv * (i + 0.5);", "    const cx = sx0 + pair + adv * (i + 0.5);");
// --- the lap's own number says which lap the time is
r("'start', 'LAP', st.lap)", "'start', `LAP ${st.lapNo || 3}`, st.lap)");
// the unit follows the figures, so the gap stays the same at 41 and at 141
r('<text x="${f2(sx0 + cells * adv + 14)}" y="${v.speedY}"', '<text x="${f2(sx0 + cells * adv + pair + 14)}" y="${v.speedY}"');
fs.writeFileSync(__dirname + '/gen_r25a.js', s);
console.log('ok');
