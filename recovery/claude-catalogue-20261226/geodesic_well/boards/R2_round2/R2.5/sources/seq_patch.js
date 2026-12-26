// Adds a sequence mode to a board generator: SEQ="C:C_shift_steady:24" writes a moving 60 fps run into OUT.
const fs=require('fs');const [,,src,dst]=process.argv;let s=fs.readFileSync(src,'utf8');
const rep=(a,b)=>{const c=s.split(a).length-1;if(c!==1)throw new Error(c+' x '+a.slice(0,80));s=s.replace(a,()=>b)};
rep('const xoff = st.proof ? 0 : 0;','const xoff = ((st.side || 0) * cell) % cell;');
rep('for (const vname of Object.keys(VIEWS)) {\n  for (const st of STATES) {',`if (process.env.SEQ) {
  const [vk, id, n] = process.env.SEQ.split(':'), vname = { C: 'cockpit', H: 'hood', K: 'compact' }[vk], base = STATES.find((q) => q.id === id);
  const ms = base.mph * 0.44704, hz = (10 * ms) / (ms + 8), b = ((base.beta || 0) * Math.PI) / 180;
  for (let i = 0; i < Number(n); i++) {
    const k = i / 60, st = { ...base, flow: (base.flow || 0) + hz * Math.cos(b) * k, side: -hz * Math.sin(b) * k, ...(id[0] === 'D' ? { strobe: i % 6 < 3 } : {}) };
    fs.writeFileSync(path.join(OUT, 'frame_' + String(i).padStart(2, '0') + '.svg'), frame(vname, st));
  }
  console.log(id, vname, 'line rate', hz.toFixed(2), 'Hz, across', (hz * Math.abs(Math.sin(b))).toFixed(2));
  process.exit(0);
}
for (const vname of Object.keys(VIEWS)) {
  for (const st of STATES) {`);
fs.writeFileSync(dst,s);
