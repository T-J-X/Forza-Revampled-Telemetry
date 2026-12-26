// Board R2.5b from R2.5a: inside a lit bowl and its halo the grey sheet gives way to the light.
const fs = require('fs');
let s = fs.readFileSync(__dirname + '/gen_r25a.js', 'utf8');
const r = (a, b, n = 1) => { const c = s.split(a).length - 1; if (c !== n) throw new Error(`expected ${n}, found ${c}: ${a.slice(0, 90)}`); s = s.split(a).join(b); };
// the rim's ellipse on screen, needed before the lattice is drawn
const a0 = s.indexOf("    // the rim's ellipse from its own outline: centre and half axes"), a1 = s.indexOf("    const glowCol = stage === 'limiter' ? WARN : PRIMARY;");
if (a0 < 0 || a1 < 0) throw new Error('ellipse block');
const block = s.slice(a0, a1); s = s.slice(0, a0) + "    const { cx, cy, m } = ell;\n" + s.slice(a1);
r("  const threads = [], embers = [];", "  const ell = (() => {\n" + block + "    return { cx, cy, m, k: m[0] * m[3] - m[1] * m[2] };\n  })();\n  // how much of the grey sheet is left at a screen point: none in a lit bowl, all of it 56 px outside the rim\n  const sheetAt = (p) => {\n    if (!lit) return 1;\n    const x = p[0] - 1920 - ell.cx, y = p[1] - v.H - ell.cy, q = Math.hypot((ell.m[3] * x - ell.m[2] * y) / ell.k, (ell.m[0] * y - ell.m[1] * x) / ell.k);\n    if (q <= 1) return 0;\n    const t = Math.min(1, (Math.hypot(x, y) * (1 - 1 / q)) / 56);\n    return t * t * (3 - 2 * t);\n  };\n  const threads = [], embers = [];");
r("* shade(X, Z) * sideAt(p[0], p[1]) * (1 - 0.9 * near);", "* shade(X, Z) * sideAt(p[0], p[1]) * (1 - 0.9 * near) * sheetAt(p);");
r("Math.min(stage === 'limiter' ? 0.21 : 0.42, 0.14 * l.a)", "Math.min(0.42, 0.14 * l.a)");
// the light on a thread stays where the grey thread itself has gone
r("      if (a <= 0.02 || torn) {", "      if (torn || alphaAt(Z, p[1], p[0]) * sideAt(p[0], p[1]) <= 0.02) {");
r("      const bucket = Math.round(a * 8) / 8;\n      if (!cur || cur.a !== bucket) { const last = cur && cur.p[cur.p.length - 1]; flush(); cur = { a: bucket, p: last ? [last] : [] }; }\n      cur.p.push(p);", "      const bucket = Math.round(a * 8) / 8;\n      if (bucket <= 0) flush(); else {\n        if (!cur || cur.a !== bucket) { const last = cur && cur.p[cur.p.length - 1]; flush(); cur = { a: bucket, p: last ? [last] : [] }; }\n        cur.p.push(p);\n      }");
fs.writeFileSync(__dirname + '/gen_r25b.js', s);
console.log('ok');
