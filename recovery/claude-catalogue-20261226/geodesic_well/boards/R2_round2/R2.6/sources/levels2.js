// light levels of the hardware: the steel, glass and ball with the lamp off (what is baked), and the glass tube's own light in cruise
const HW=require('./hw.js'),{setup,STATES}=require('./gen_r26.js'); const lin=(c)=>(c<=.04045?c/12.92:((c+.055)/1.055)**2.4);
for (const vn of ['cockpit','hood','compact']) for (const id of (process.env.ST||'A_rest_cruise').split(',')) {
  const S=setup(vn,STATES.find((q)=>q.id===id)),[raw]=HW.trace([S.job()]),[fill]=HW.fill([S.job()]),off=HW.develop(raw,{fill,glow:0,exposure:+(process.env.EXPO||0.48)}).unlit,on=HW.develop(raw,{fill,top:0.5,glow:1.26,exposure:+(process.env.EXPO||0.48)});
  const F=new Float32Array(raw.buffer.slice(raw.byteOffset+8)),L=[]; for(let i=0;i<on.w*on.h;i++){if(F[i*7+6]<0.95||Math.max(F[i*7+3],F[i*7+4],F[i*7+5])<0.35)continue;L.push(.2126*lin(on.px[i*4]/255)+.7152*lin(on.px[i*4+1]/255)+.0722*lin(on.px[i*4+2]/255));} L.sort((a,b)=>a-b); const q=(p)=>L[Math.floor(p*(L.length-1))].toFixed(3);
  console.log(vn,id,`baked: p50 ${off.p50.toFixed(3)} p95 ${off.p95.toFixed(3)} max ${off.max.toFixed(3)} (${off.n} px) | lit tube: p50 ${q(.5)} p95 ${q(.95)} max ${q(1)} (${L.length} px)`);
}
