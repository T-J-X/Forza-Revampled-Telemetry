import fs from 'node:fs';
let t = fs.readFileSync('gen5.mjs', 'utf8');
const rep = (a, b) => { if (!t.includes(a)) throw new Error('missing: ' + a.slice(0, 90)); t = t.replace(a, () => b); };
rep("const cap = K.compact ? 42 : top > 10 ? 20.5 : NUM_CAP, sw = K.compact ? 5.4 : top > 10 ? 3.1 : 1.9;", "const cap = K.compact ? 48 : top > 10 ? 20.5 : NUM_CAP, sw = K.compact ? 6 : top > 10 ? 3.1 : 1.9;");
rep("for (let q = 0; q <= top; q += K.compact && top > 10 ? 2 : 1) {\n    const size", "for (let q = 0; q <= top; q += K.compact ? 2 : 1) {\n    if (K.compact && q >= 10 && A(q) > A(st.shift / 1000) - 24) continue;   // two figures would run under the red zone\n    const size");
fs.writeFileSync('gen5.mjs', t);
