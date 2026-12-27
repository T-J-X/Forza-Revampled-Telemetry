import fs from 'node:fs'; let s = fs.readFileSync('ply.mjs', 'utf8'); const rep = (a, b) => { if (s.split(a).length !== 2) throw new Error(a.slice(0, 50)); s = s.replace(a, () => b); };
rep("return 40 + 2.6 * q + 2.3 * fbm(s / 150, r / 70, 3) + 0.55 * noise(s / 34, r / 16, 9); }", "return 40 + 4.2 * q + 2.6 * fbm(s / 170, r / 70, 3) + 0.45 * noise(s / 44, r / 18, 9); }");
rep("let d = 10 + 0.030 * y + 0.012 * x + 2.6 * fbm(x / 120, y / 78, 21) + 0.7 * noise(x / 33, y / 24, 31);", "let d = 10 + 0.050 * y + 0.020 * x + 3.4 * noise(x / 120, y / 78, 21) + 1.5 * noise(x / 62, y / 43, 22) + 0.35 * noise(x / 33, y / 24, 31);");
rep("d -= 2.4 * Math.exp", "d -= 3.2 * Math.exp");
fs.writeFileSync('ply.mjs', s);
