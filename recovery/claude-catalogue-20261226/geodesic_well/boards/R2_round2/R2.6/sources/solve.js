const H = require('./hw.js'), V = require('./views.js');
// smallest gaps in px between the hardware's outline and gear, speed, side figures over every load up to 3 g; fold; far point offset
function check(v, step = 0.15) {
  const out = { gear: 1e9, speed: 1e9, side: 1e9, fold: 1e9, far: 0, top: 1e9 }, gw = (v.gearCap / 0.7) * 0.46 * 0.5, sw = (v.speedCap / 0.7) * 0.6 * 1.5, k = v.tube / 7.4, at = {};
  const set = (n, d, g) => { if (d < out[n]) { out[n] = d; at[n] = g; } };
  for (let gx = -3; gx <= 0.001; gx += step * 2) for (let gz = -3; gz <= 3.001; gz += step) {
    if (Math.hypot(gx, gz) > 3) continue; const p = H.pose(v, -gx, -gz), g = `${gx.toFixed(1)}/${gz.toFixed(1)}`;
    for (let i = 0; i < 180; i++) {
      const th = (i / 90 - 1) * Math.PI; for (const [r, up] of [[15 * k, 8.2 * k], [-15 * k, 8.2 * k], [v.hoop[0], (13.165 * k - 0.5495 * v.hoop[0]) / 0.8357], [-v.hoop[1], (13.165 * k - 0.5495 * v.hoop[1]) / 0.8357], [0, 1.15 * v.tube + v.tube]]) {
        const [x, y] = H.toScreen(v, H.hoop(v, p, th, r, up)); if (Math.abs(x - 1920) < gw + 12 && Math.abs(th) > 1.57) set('gear', y - v.gearY, g); if (Math.abs(x - 1920) < sw + 12 && Math.abs(th) < 1.57) set('speed', v.speedY - v.speedCap - y, g);
        if (!v.compact) set('side', v.metricDx - Math.abs(x - 1920), g);
      }
    }
    const kj = v.jewelU / 33; for (const [q, up] of [[-33 * kj, 10 * kj], [33 * kj, 10 * kj], [0, 22 * kj], [-15 * kj, 20 * kj], [15 * kj, 20 * kj]]) { const P = H.hoop(v, p, Math.PI, 0, up); const [x, y] = H.toScreen(v, [P[0] + q * p.u[0], P[1] + q * p.u[1], P[2] + q * p.u[2]]); if (Math.abs(x - 1920) < gw + 12) set('gear', y - v.gearY, g); }
    const fp = H.toScreen(v, H.hoop(v, p, Math.PI)); out.far = Math.max(out.far, Math.abs(fp[0] - 1920));
    for (let a = -2.4; a <= 2.4; a += 0.2) for (let b = -2.4; b <= 2.4; b += 0.1) { const X = p.wx + a * v.s, Z = v.Zc + p.wz + b * v.s, e = 1, hx = (H.sheet(v, p, X + e, Z) - H.sheet(v, p, X - e, Z)) / 2, hz = (H.sheet(v, p, X, Z + e) - H.sheet(v, p, X, Z - e)) / 2, n = Math.hypot(hx, 1, hz), E = [-X, v.h - H.sheet(v, p, X, Z), -Z], d = (-hx * E[0] + E[1] - hz * E[2]) / n / Math.hypot(...E); set('fold', d, g); }
  }
  const p = H.pose(v, 0, 0), xs = []; for (let i = 0; i < 360; i++) xs.push(H.toScreen(v, H.hoop(v, p, (i * Math.PI) / 180))); const w = Math.max(...xs.map((q) => q[0])) - Math.min(...xs.map((q) => q[0])), hh = Math.max(...xs.map((q) => q[1])) - Math.min(...xs.map((q) => q[1]));
  return { gear: +out.gear.toFixed(1), speed: +out.speed.toFixed(1), side: +out.side.toFixed(0), fold: +out.fold.toFixed(3), far: +out.far.toFixed(1), ring: `${w.toFixed(0)}x${hh.toFixed(0)}`, at };
}
if (require.main === module) for (const n of Object.keys(V)) { const v = V[n]; console.log(n, JSON.stringify(check(v)), 'gear top above env top', v.gearY - v.gearCap - (v.anchor[1] + v.env[1]), 'speed foot to env foot', v.anchor[1] + v.env[1] + v.env[3] - v.speedY); }
module.exports = { check };
