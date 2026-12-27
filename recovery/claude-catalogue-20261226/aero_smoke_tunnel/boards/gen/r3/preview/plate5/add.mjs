// usage: node add.mjs <a.f32> <b.f32> <out.f32>
import { readFileSync, writeFileSync } from 'node:fs';
const [p, q, o] = process.argv.slice(2), a = readFileSync(p), b = readFileSync(q); if (a.length !== b.length) throw new Error('size'); for (let i = 8; i < a.length; i += 4) a.writeFloatLE(a.readFloatLE(i) + b.readFloatLE(i), i); writeFileSync(o, a);
