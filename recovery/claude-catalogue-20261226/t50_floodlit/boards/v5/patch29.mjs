// 29: HP stands 12 px off its figure (orch-hypercar 07:50); at the shift the ground stays black metal, amber only in the rays and at the rim (Lead · Design 07:58)
import fs from 'node:fs';
let s = fs.readFileSync('gen5.mjs', 'utf8'); const rep = (a, b) => { if (s.split(a).length !== 2) throw new Error('not once: ' + a.slice(0, 60)); s = s.replace(a, b); };
rep("T(String(st.hp), rx - 33, 108, 45,", "T(String(st.hp), rx - 42, 108, 45,");
rep("const faceAmb = LAMPS.reduce((c, l, i) => add(c, mul(L.col[i], l.w * L.glow)), [0, 0, 0]);", "const dry = 1 - 0.80 * L.warm;   // amber lies in the rays only: the ground between them stays black metal\n  const faceAmb = mul(LAMPS.reduce((c, l, i) => add(c, mul(L.col[i], l.w * L.glow)), [0, 0, 0]), dry);");
rep('stop-opacity="${f(Math.min(1, 0.50 * l.w * L.glow))}"/><stop offset="0.25" stop-color="${tone(mul(L.col[i], 0.32))}" stop-opacity="${f(0.40 * l.w * L.glow)}"/>', 'stop-opacity="${f(Math.min(1, 0.50 * l.w * L.glow * dry))}"/><stop offset="0.25" stop-color="${tone(mul(L.col[i], 0.32))}" stop-opacity="${f(0.40 * l.w * L.glow * dry)}"/>');
rep('stroke-opacity="${f(0.34 * w)}"/>`; midd', 'stroke-opacity="${f(0.34 * w * (1 - 0.55 * L.warm))}"/>`; midd');
rep("return tone(add(mul(c, k * glow), [0.004, 0.006, 0.009])); };", "return tone(add(mul(c, k * glow * (sh ? 1.35 : 1)), [0.004, 0.006, 0.009])); };");
fs.writeFileSync('gen5.mjs', s);
