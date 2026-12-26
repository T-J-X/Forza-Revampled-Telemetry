// AeroSmokeTunnel flow model (scratch tool for the board, not a repo file).
// Exact Joukowski potential flow round the ellipse A = 90, B = 36 (RESEARCH.md §4):
//   zeta = z + c^2 / z,  a = 63, c^2 = 1701
//   F(z) = U (z e^{-i alpha} + a^2 e^{i alpha} / z) + i Gamma / (2 pi) ln(z / a)
//   + rotating-frame term (§4.4): F_rot = -i Omega c^2 a^2 / z^2, psi_rel = Im F + 1/2 Omega |zeta|^2
//   + Foppl pair with circle-theorem images (§4.5, MODEL)
// Body frame: xi from nose to tail (screen down), eta to the car's right (screen right).
export const A = 90, B = 36, a = 63, c2 = 1701;

// complex helpers on [re, im]
const add = (p, q) => [p[0] + q[0], p[1] + q[1]];
const sub = (p, q) => [p[0] - q[0], p[1] - q[1]];
const mul = (p, q) => [p[0] * q[0] - p[1] * q[1], p[0] * q[1] + p[1] * q[0]];
const div = (p, q) => { const d = q[0] * q[0] + q[1] * q[1]; return [(p[0] * q[0] + p[1] * q[1]) / d, (p[1] * q[0] - p[0] * q[1]) / d]; };
const csqrt = (p) => { const r = Math.hypot(p[0], p[1]); const re = Math.sqrt(Math.max(0, (r + p[0]) / 2)); const im = Math.sign(p[1] || 1) * Math.sqrt(Math.max(0, (r - p[0]) / 2)); return [re, im]; };
const cexp = (t) => [Math.cos(t), Math.sin(t)];
const clog = (p) => [Math.log(Math.hypot(p[0], p[1])), Math.atan2(p[1], p[0])];
const conj = (p) => [p[0], -p[1]];

// inverse map, root with |z| >= a
export function zOf(zeta) {
  const s = csqrt(sub(mul(zeta, zeta), [4 * c2, 0]));
  const z1 = [(zeta[0] + s[0]) / 2, (zeta[1] + s[1]) / 2];
  const z2 = [(zeta[0] - s[0]) / 2, (zeta[1] - s[1]) / 2];
  return Math.hypot(z1[0], z1[1]) >= Math.hypot(z2[0], z2[1]) ? z1 : z2;
}

// params: { U, alpha (rad), Gamma, Omega, foppl: r0/a or 0 }
export function makeFlow(P) {
  const U = P.U ?? 1, al = P.alpha ?? 0, G = P.Gamma ?? 0, Om = P.Omega ?? 0;
  const eA = cexp(-al), eB = cexp(al);
  // Foppl pair in the circle plane (a = 1 scaled by a), turned to the flow
  const vort = [];
  if (P.foppl && P.foppl > 1) {
    const r0 = P.foppl, y0 = (r0 * r0 - 1) / (2 * r0), x0 = Math.sqrt(r0 * r0 - y0 * y0);
    const kap = (r0 * r0 + 1) * (r0 * r0 - 1) ** 2 / r0 ** 5;
    const g = 2 * Math.PI * kap * U * a; // |Gamma| of each vortex
    for (const [yy, gam] of [[y0, -g], [-y0, g]]) { // upper (y>0) clockwise
      const zi = mul([x0 * a, yy * a], eB);
      const im = div([a * a, 0], conj(zi));
      vort.push({ zi, im, gam });
    }
  }
  function F(zeta) {
    const z = zOf(zeta);
    let f = mul([U, 0], add(mul(z, eA), div(mul([a * a, 0], eB), z)));
    if (G) f = add(f, mul([0, G / (2 * Math.PI)], clog(div(z, [a, 0]))));
    if (Om) f = add(f, mul([0, -Om * c2 * a * a], div([1, 0], mul(z, z))));
    for (const v of vort) {
      // -i gam/(2pi) [ln(z - zi) - ln(z - im)]
      const L = sub(clog(sub(z, v.zi)), clog(sub(z, v.im)));
      f = add(f, mul([0, -v.gam / (2 * Math.PI)], L));
    }
    return f;
  }
  function psi(xi, eta) {
    const f = F([xi, eta]);
    return f[1] + (Om ? 0.5 * Om * (xi * xi + eta * eta) : 0);
  }
  // velocity from the stream function: u_xi = d psi/d eta, u_eta = -d psi/d xi
  function vel(xi, eta, h = 0.25) {
    const ue = (psi(xi, eta + h) - psi(xi, eta - h)) / (2 * h);
    const un = -(psi(xi + h, eta) - psi(xi - h, eta)) / (2 * h);
    return [ue, un];
  }
  const inside = (xi, eta) => (xi * xi) / (A * A) + (eta * eta) / (B * B) < 1;
  return { psi, vel, inside, U, alpha: al };
}

// self-check against RESEARCH.md §4.2 when run directly
if (process.argv[1] && process.argv[1].endsWith('flow.mjs')) {
  // RESEARCH's frame for §4.2 is the plain catalog one: x along the major axis, y across.
  // Our xi is x, eta is y.
  const f0 = makeFlow({ alpha: 0 });
  const pts0 = [[0, 60], [0, 100], [200, 50], [-150, 40]];
  console.log('alpha 0, Gamma 0:', pts0.map(([x, y]) => f0.psi(x, y).toFixed(6)).join(' '), ' expect 32.000000 80.246504 46.999529 35.340132');
  const f1 = makeFlow({ alpha: 20 * Math.PI / 180, Gamma: 150 });
  const pts1 = [[0, 60], [200, 50], [-150, 40], [0, -120]];
  console.log('alpha 20, Gamma 150:', pts1.map(([x, y]) => f1.psi(x, y).toFixed(6)).join(' '), ' expect 36.069854 12.602151 91.775274 -78.911777');
  const v = f0.vel(0, 36.0001); console.log('shoulder speed', Math.hypot(...v).toFixed(5), 'expect 1.4');
  let mx = -1e9, mn = 1e9; for (let t = 0; t < 360; t++) { const x = 90.0000001 * Math.cos(t * Math.PI / 180), y = 36.0000001 * Math.sin(t * Math.PI / 180); const p = f1.psi(x, y); mx = Math.max(mx, p); mn = Math.min(mn, p); }
  console.log('psi spread on ellipse (alpha 20, Gamma 150):', (mx - mn).toExponential(2));
  const fp = makeFlow({ alpha: 0.35, foppl: 1.27, Omega: 1 / 900 });
  mx = -1e9; mn = 1e9; for (let t = 0; t < 360; t++) { const x = 90 * Math.cos(t * Math.PI / 180), y = 36 * Math.sin(t * Math.PI / 180); const p = fp.psi(x, y); mx = Math.max(mx, p); mn = Math.min(mn, p); }
  console.log('psi_rel spread on ellipse (Foppl + rotation):', (mx - mn).toExponential(2));
}
