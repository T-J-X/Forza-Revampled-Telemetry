const S=10,B=8/3,H=0.005;
const f=(p,r)=>[S*(p[1]-p[0]),p[0]*(r-p[2])-p[1],p[0]*p[1]-B*p[2]];
const rk=(p,r)=>{const a=f(p,r),b=f(p.map((q,i)=>q+H/2*a[i]),r),c=f(p.map((q,i)=>q+H/2*b[i]),r),d=f(p.map((q,i)=>q+H*c[i]),r);return p.map((q,i)=>q+H/6*(a[i]+2*b[i]+2*c[i]+d[i]));};
let seed=7;const rnd=()=>{seed=(seed*16807)%2147483647;return seed/2147483647;};
for(const D of [2,3,4]) for(const r of [10,14,18,20,22,23,24]){
  const e=Math.sqrt(B*(r-1)),E=[e,e,r-1];let same=0,other=0,none=0;const tt=[];
  for(let k=0;k<60;k++){let u=[rnd()-.5,rnd()-.5,rnd()-.5];const m=Math.hypot(...u);let p=E.map((q,i)=>q+D*u[i]/m);
    let t=0,cap=0;for(;t<400;t+=H){p=rk(p,r);const d1=Math.hypot(p[0]-e,p[1]-e,p[2]-r+1),d2=Math.hypot(p[0]+e,p[1]+e,p[2]-r+1);if(d1<0.04){cap=1;break;}if(d2<0.04){cap=2;break;}}
    if(cap==1){same++;tt.push(t);}else if(cap==2)other++;else none++;}
  tt.sort((a,b)=>a-b);console.log(`D ${D} rho ${r}: own eye ${same}, other ${other}, not settled in 400u ${none}; median time to 1 px ${tt.length?tt[tt.length>>1].toFixed(1):'-'} u`);
}
