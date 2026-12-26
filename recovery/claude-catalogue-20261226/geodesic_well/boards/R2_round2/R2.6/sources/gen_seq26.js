// a moving 60 fps run of one state: SEQ="C:D1_limiter_on:24" node gen_seq26.js OUT. The hardware's pose stands still, so it is traced once per lamp state.
const fs = require('fs'), path = require('path'), HW = require('./hw.js'), { setup, frame, STATES } = require('./gen_r26.js');
const [k, id, n] = process.env.SEQ.split(':'), vn = { C: 'cockpit', H: 'hood', K: 'compact' }[k], base = STATES.find((q) => q.id === id), OUT = process.argv[2]; fs.mkdirSync(OUT, { recursive: true });
const ms = base.mph * 0.44704, hz = (10 * ms) / (ms + 8), b = ((base.beta || 0) * Math.PI) / 180, L = [];
for (let i = 0; i < +n; i++) { const t = i / 60, st = { ...base, flow: (base.flow || 0) + hz * Math.cos(b) * t, side: -hz * Math.sin(b) * t, ...(id[0] === 'D' ? { strobe: i % 6 < 3 ? 1 : 0 } : {}) }; const S = setup(vn, st), H = setup(vn, { ...st, flow: base.flow || 0 }); L.push({ S, job: H.job() }); }
const raws = HW.trace(L.map((q) => q.job)), fills = HW.fill(L.map((q) => q.job));
L.forEach(({ S }, i) => { const F = frame(S, raws[i], { fill: fills[i] }), f = path.join(OUT, 'frame_' + String(i).padStart(2, '0')); fs.writeFileSync(f + '.svg', F.svg); fs.writeFileSync(f + '.add.svg', F.add); fs.writeFileSync(f + '.hw.png', F.hw); const [ax, ay] = S.v.anchor, e = S.v.env; fs.writeFileSync(f + '.win', S.win.join(' ') + '\n' + [ax + e[0], ay + e[1], e[2], e[3]].join(' ')); });
console.log(id, vn, 'line rate', hz.toFixed(2), 'Hz, across', (hz * Math.abs(Math.sin(b))).toFixed(2));
