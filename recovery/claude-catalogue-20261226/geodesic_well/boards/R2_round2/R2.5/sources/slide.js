// Clearances of the rim against the gear, the speed and the side figures, over every load up to 3 g.
const V = {
  cockpit: { H: 1470, f: 835, h: 500, Zc: 1420, s: 330, gearY: 1710, speedTop: 2056 - 84, dx: 430, half: 7.5, jh: 10, side: 445, ahead: 174, back: 85, bottom: 2075 },
  hood: { H: 1556, f: 980, h: 240, Zc: 1560, s: 360, gearY: 1702, speedTop: 1930 - 78, dx: 480, half: 7.5, jh: 8, side: 486, ahead: 84, back: 48, bottom: 1940 },
  compact: { H: 1512, f: 835, h: 500, Zc: 1420, s: 330, gearY: 1752, speedTop: 2088 - 84, dx: 600, half: 9, jh: 11, side: 445, ahead: 174, back: 61, bottom: 2105 },
};
const sat = (p, l) => l * (1 - Math.exp(-p / l));
for (const [n, v] of Object.entries(V)) {
  let near = 1e9, far = 1e9, side = 1e9, face = 1e9, wn, wf, ws, wq;
  for (let g = 0; g <= 3.0001; g += 0.05) for (let a = 0; a < 360; a += 5) {
    const gx = g * Math.sin(a * Math.PI / 180), gz = g * Math.cos(a * Math.PI / 180);
    const k = 0.5 * v.s, cx = Math.sign(gx) * sat(k * Math.abs(gx), v.side), cz = v.Zc + (gz > 0 ? sat(k * gz, v.ahead) : -sat(-k * gz, v.back));
    const D = v.s * Math.min(64 / 150, 48 / 150 + 16 / 150 * g), dr = D * Math.exp(-0.5);
    for (let i = 0; i < 72; i++) {
      const t = i * 5 * Math.PI / 180, X = cx + v.s * Math.sin(t), Z = cz - v.s * Math.cos(t), x = v.f * X / Z, y = v.H + v.f * (v.h + dr) / Z;
      // speed digits: 3 cells wide +- 108
      if (Math.abs(x) < 118) { const c = v.speedTop - (y + v.half); if (c < near) { near = c; wn = [g, a]; } }
      const cs = v.dx - (Math.abs(x) + v.half); if (cs < side) { side = cs; ws = [g, a]; }
      // facing of the sheet at the rim
      const e = D / (v.s * v.s) * Math.exp(-0.5), jx = e * (X - cx), jz = e * (Z - cz), rise = v.h + dr, f = (jx * X + jz * Z + rise) / Math.hypot(X, Z, rise);
      if (f < face) { face = f; wq = [g, a]; }
    }
    const Zf = cz + v.s, yf = v.H + v.f * (v.h + dr) / Zf, xf = v.f * cx / Zf;
    if (Math.abs(xf) < 70) { const c = (yf - v.jh) - v.gearY; if (c < far) { far = c; wf = [g, a]; } }
  }
  const at = (g, z) => { const k = 0.5 * v.s, cz = v.Zc + (z > 0 ? sat(k * g, v.ahead) : -sat(k * g, v.back)); const D = v.s * Math.min(64 / 150, 48 / 150 + 16 / 150 * g), dr = D * Math.exp(-0.5); const y = (Z) => (v.H + v.f * (v.h + dr) / Z).toFixed(0); return `near ${y(cz - v.s)} far ${y(cz + v.s)} ball ${(v.H + v.f * (v.h + D) / v.Zc).toFixed(0)}`; };
  console.log(n.padEnd(8), 'speed gap', near.toFixed(1), wn, '| gear gap', far.toFixed(1), wf, '| side gap', side.toFixed(1), ws, '| least facing', face.toFixed(4), wq);
  console.log('   0 g:', at(0, 1), '| 1 g brake:', at(1, 1), '| 1 g drive:', at(1, -1));
}
