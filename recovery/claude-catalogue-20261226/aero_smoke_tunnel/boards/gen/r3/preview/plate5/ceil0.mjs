// a stand-in ceiling until ComfyUI's is there: seven rows of lights in grey panels. usage: node ceil0.mjs <out.f32> [across]
import { writeFileSync } from 'node:fs';
const [o, across] = process.argv.slice(2), N = 1024, b = Buffer.alloc(8 + N * N * 16); b.writeUInt32LE(N, 0); b.writeUInt32LE(N, 4);
for (let y = 0; y < N; y++) for (let x = 0; x < N; x++) { const [p, q] = across ? [y, x] : [x, y], cell = N / 7, d = Math.abs((p % cell) - cell / 2), along = q % 512, on = d < 15 && along > 14, frame = d < 24, seam = (p % (cell / 2)) < 2 || q % 170 < 2; const v = on ? 1 : frame ? 0.004 : seam ? 0.006 : 0.022; for (let c = 0; c < 4; c++) b.writeFloatLE(v * (c === 2 ? 1.03 : 1), 8 + (y * N + x) * 16 + c * 4); }
writeFileSync(o, b);
