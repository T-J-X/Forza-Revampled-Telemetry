const fs=require('fs'),path=require('path');
const base=__dirname, root=process.argv[2];
const {top,lower,fall}=require('./paths317.json'),type=require('./outlines337.json');
const M=Math,{min,max,hypot,sin,cos,sqrt,pow}=M, X=1920,Y=1855, TAU=2*M.PI;
const clamp=x=>min(max(0,x),1),f=x=>Math.round(100*x)/100, q=x=>x*x*(3-2*x);
const rgba=(r,g,b)=>'#'+[r,g,b].map(v=>Math.round(clamp(v)*255).toString(16).padStart(2,'0')).join('');
const srgb=v=>v<.0031308?v*12.92:1.055*pow(v,1/2.4)-.055;
const C=(v,w,col=[.007,.875,.693])=>rgba(...col.map((c,i)=>srgb((c*(1-w)+[.925,.963,1][i]*w)*v)));
const line=pts=>'M'+pts.map(p=>p.map(f).join(',')).join('L');
const xy=(x,y)=>[x+X,y+Y];
const circ=(x,y,r,c,other='')=>'<circle cx="'+f(x)+'" cy="'+f(y)+'" r="'+f(r)+'" fill="'+c+'" '+other+'/>';
const shape=(d,c,other='')=>'<path fill="'+c+'" d="'+d+'" '+other+'/>';
const stroke=(d,c,w,other='')=>shape(d,'none','stroke="'+c+'" stroke-width="'+f(w)+'" stroke-linecap="round" stroke-linejoin="round" '+other);
let defs,ref;
function grad(x,y,ex,ey,stops,rad=false){
 let tag=rad?'radialGradient':'linearGradient',id='d'+(++ref);
 defs+='<'+tag+' id="'+id+'" gradientUnits="userSpaceOnUse" '+(rad?'cx="'+f(x)+'" cy="'+f(y)+'" r="'+f(ex)+'"':'x1="'+f(x)+'" x2="'+f(ex)+'" y1="'+f(y)+'" y2="'+f(ey)+'"')+'>';
 for(let [o,c,a=1] of stops)defs+='<stop offset="'+f(o)+'" stop-color="'+c+'" stop-opacity="'+f(a)+'"/>';
 defs+='</'+tag+'>';return 'url(#'+id+')'
}
function glow(x,y,r,c,v=1){return circ(x,y,r,grad(x,y,r,0,[[0,c,v],[.43,c,.32*v],[1,c,0]],true))}
function on(A,s){
 let i=0,j=A.v.length-1;
 while(i+1<j){let m=(i+j)>>1;if(A.v[m][0]<s)i=m;else j=m}
 let a=A.v[i],b=A.v[j],t=clamp((s-a[0])/(b[0]-a[0]));
 return [a[1]+t*(b[1]-a[1]),a[2]+t*(b[2]-a[2])];
}
function pt(table,r,s,m){
 let j=table.findIndex(u=>u.r>=r);j=j==-1?table.length-1:max(1,j);
 const a=table[j-1],b=table[j],t=clamp((r-a.r)/(b.r-a.r));
 const pa=on(a,s),pb=on(b,s);
 return xy(...pa.map((v,k)=>44.26*m*(v+t*(pb[k]-v))));
}
function hash(x){
 x^=x>>>16;x=M.imul(x,0x7feb352d);x^=x>>>15;x=M.imul(x,0x846ca68b);x^=x>>>16;return (x>>>8)/16777216
}
function flux(r){
 const rr=2*r,z=sqrt(rr),a=sqrt(3),b=sqrt(6);if(r<=3)return 0;
 return (z-b+.5*a*M.log(((b-a)*(z+a))/((b+a)*(z-a))))/((rr-3)*pow(rr,2.5));
}
function color(r,dr,index,x,m,lit,sec,st,phi){
 const seed=1009*index+7,hot=q(clamp((4.05-r)/.62)),fluxrel=flux(r)/flux(4.776);
 const crest=clamp(sec?(.18-dr)/.1:(.15-dr)/.08),grain=.058+.06*hash(seed^0x51ed)**2, filament=crest*(.24+.84*hash(seed^0xead)**2);
 const gapp=sqrt(.5)/(1-sqrt(.5/27)*3.466*sin(84*TAU/360)),g=sqrt(1-1.5/r)/(1+sqrt(.5/r**3)*x*sin(84*TAU/360));
 const beam=pow(g/gapp,.512),approach=clamp((g-1)/(gapp-1)),fade=sec?clamp(min((r-3)/.5,(6-r)/.9))*(st.full?1:.55):clamp((10.81/m-r)/.9);
 const white=lit?min(1,.93*hot+.80*approach*(st.tight?clamp((6-r)/1.2):1)):0;
 const swell=1+.125*sin(2*phi+hash(seed)*TAU-2*sqrt(.5/r**3)*(st.tau||0));
 const level=lit?(.35+.65*fluxrel**.85)*(1+.9*hot):(.1+.06*fluxrel**.6)*.95;
 let v=.95*fade*level*beam;
 if(lit)v*=((grain+filament)*swell)*(1-q(clamp(white*1.4)))+.94*(1+.38*approach)*q(clamp(white*1.4));
 else v*=(.14+1.2*grain+.44*filament)*swell;
 if(sec && st.loop)return C(min(1.3,.24+v+.22*crest),min(.23,.15*white),[1,.082,.39]);
 if(!st.loop)v=min(v,st.idle?.19:.49);return C(v,white);
}

function disk(st){
 let {m,s}=st;
 const cut=10.81/m;
 const edge=(tab,r,lo,hi)=>{let n=max(1,M.ceil((hi-lo)*490)),list=[];for(let i=0;i<=n;i++)list.push(pt(tab,r,lo+i/n*(hi-lo),m));return list};
 const lanes=(table,sec)=>{
   let out='';
   for(let i=table.length-2;i>=0;i--){
     let a=table[i].r,b=min(cut,table[i+1].r);if(a>=cut)continue;
     let r=.5*(a+table[i+1].r),dr=table[i+1].r-a;
     let y=[0,s,1,2],breaks=[...new Set(y)].sort((t,u)=>t-u);
     for(let j=0;j<breaks.length-1;j++){
       const l=breaks[j],h=breaks[j+1],lit=(h<=s);
       let ring=[...edge(table,a,l,h),...edge(table,b,l,h).reverse()];
       let xmin=min(...ring.map(pt=>pt[0])),xmax=max(...ring.map(pt=>pt[0]));
       let stops=Array.from({length:25},(_,z)=>{
         let screen=xmin+(xmax-xmin)*z/24,x=(screen-X)/(44.26*m);
         let phi=M.acos(max(-1,min(1,(sec?-x:x)/(r+.6))));
         if(l>=1)phi=-phi;
         return [z/24,color(r,dr,i,x,m,lit,sec,st,phi)]
       });
       let fill=grad(xmin,Y,xmax,Y,stops);
       out+=shape(line(ring)+'Z',fill,'stroke="'+fill+'" stroke-width=".53" stroke-linejoin="round"');
     }
   }
   return out
 }
 const hidden=[...edge(top,3,1,2),...edge(top,cut,1,2).reverse()];
 const cover=shape(line(hidden)+'Z','#000');
 let bowl=lanes(lower,true),body=lanes(top,false);
 let radius=m*44.26*sqrt(6.75);
 let ring=circ(X,Y,radius,'none','stroke="'+(st.loop?'#67495c':'#80b6ad')+'" stroke-width="1.65"');
 const bloom=(id,d,alpha=.27)=>'<g id="'+id+'">'+d+'</g><use xlink:href="#'+id+'" filter="url(#bloom)" opacity="'+alpha+'"/>';
 let result=bloom('underside',bowl+ring,st.loop?.44:.21)+cover+bloom('gas',body,st.s>.12?.16:.08);
 const pos=pt(top,cut,s,m);
 if(s>0 && !st.sweep)result+=glow(...pos,22,'#a7e5e1',.45)+circ(...pos,5.5,st.loop?'#fff':'#a2c0bb');
 if(st.loop){
   const ringTop=Array.from({length:161},(_,i)=>xy(radius*cos(i/160*M.PI),-radius*sin(i/160*M.PI)));
   const low=Array.from({length:161},(_,i)=>pt(lower,4.1,i/160,m));
   result+=bloom('loop',stroke(line([...ringTop.reverse(),...low])+'Z','#ff7bb5',2.2),.45);
 }
 if(st.fall!=null){
   let item=fall[st.fall],p=xy(item.x*44.26*m,item.y*44.26*m);
   result+=glow(...p,30,'#75fff5',.82*(1-.8*item.t))+circ(...p,9-5*item.t,C(pow(.1,item.t),.85))
 }
 return result
}
let bounds={};
function text(mark,font,what,cap,x,y,fill,tracking=0,knock=0){
 const sx=font==='gear'?(what==='10'?.74:what==='N'||what==='R'?.93:1):1;
 const face=type[font],glyphs=[...String(what)].map(g=>face.glyphs[g]),scale=cap/face.cap;
 if(glyphs.some(a=>!a))throw Error('glyph '+what);
 const runs=[];let advance=0,bb=[1e5,1e5,-1e5,-1e5];
 for(const g of glyphs){
   if(g.box){let [a,b,c,d]=g.box;bb=[min(bb[0],advance+a),min(bb[1],b),max(bb[2],advance+c),max(bb[3],d)]}
   runs.push([g.d,advance]);advance+=g.advance+tracking/scale
 }
 let px=x-(bb[0]+bb[2])*scale*sx/2,py=y+(bb[3]+bb[1])*scale/2;
 bounds[mark]={font,what,cap,x,y,fill,sx,box:[px+bb[0]*scale*sx,py-bb[3]*scale,px+bb[2]*scale*sx,py-bb[1]*scale].map(f)};
 let attr=font==='index'?'stroke="'+fill+'" stroke-width="33" stroke-linejoin="round"':knock?'stroke="black" stroke-width="'+f(2*knock/scale)+'" paint-order="stroke fill" stroke-linejoin="round"':'';
 let content=runs.map(([d,a])=>shape(d,fill,'transform="translate('+f(a)+' 0)" '+attr)).join('');
 return '<g id="'+mark+'" transform="translate('+f(px)+' '+f(py)+') scale('+(scale*sx)+' '+(-scale)+')">'+content+'</g>'
}
function tick(s,h){
 const pos=t=>pt(top,10.81/1.15,clamp(t),1.15);
 const [x,y]=pos(s),[px,py]=pos(s-.001),[qx,qy]=pos(s+.001),v=hypot(qx-px,qy-py);
 return [x+(qy-py)*h/v,y-(qx-px)*h/v]
}
function scale(st){
 let out='',step=st.red>=11000?2000:1000;
 for(let a=0;a<st.red;a+=step){
  const u=a/st.red,[x,y]=tick(u,38);
  if(st.red-a<550)continue;
  out+=text('rev'+a,'index',a/1000,40,x,y,u<=st.s&&st.s>.12?'#80aba5':'#7b7b7b');
  out+=stroke(line([tick(u,5),tick(u,12)]),u<=st.s&&st.s>.12?'#d5efeb':'#686f70',2.5);
 }
 let [lx,ly]=tick(1,31);
 let centers=st.twins?[[X-144,Y+20],[X+144,Y+20]]:[[lx,ly]];
 for(let [x,y] of centers){
   let r=st.twins?12:18;
   if(st.lamp)out+=glow(x,y,r+1,'#ffb9d4',.91)+circ(x,y,.64*r,'#fff');
   else out+=circ(x,y,r*.51,'#19131a','stroke="#62334b" stroke-width="2"');
   bounds['light'+M.round(x)]={x,y,box:[x-r-1,y-r-1,x+r+1,y+r+1]}
 }
 return out
}
function funnel(st){
 let out='', x=2500,y=1950,rx=94,ry=51,g=hypot(st.lat,st.lon),cx=x+clamp(-st.lat/5)*12,cy=y+6;
 let warn=st.lon<=-.3,accent=warn?'#ffbd54':'#70decd';
 const oval=(x,y,a,b,v,rest='')=>'<ellipse cx="'+f(x)+'" cy="'+f(y)+'" rx="'+f(a)+'" ry="'+f(b)+'" fill="'+v+'" '+rest+'/>';
 const rim=grad(x-rx,y-ry,x+rx,y+ry,[[0,'#1c373d'],[.07,'#809695'],[.28,'#5d7673'],[.45,'#14272c'],[.78,'#283538'],[.97,'#7c8f90'],[1,'#274d52']]);
 out+=oval(x,y,rx,ry,'#010608','stroke="'+rim+'" stroke-width="3"');
 const light=grad(x-85,y-1,x+85,y-1,[[0,'#212b39'],[.22,'#121b22'],[.4,'#060e12'],[.66,'#04090d'],[.93,'#1b353b'],[1,'#61797e']]);
 const bowl=(t,s)=>{let r=.14+.86*t*t;return[x+rx*.97*r*cos(s),y+ry*.97*r*sin(s)+(1-t)*10]};
 let shell=(t,lo,hi)=>Array.from({length:67},(_,i)=>bowl(t,lo+(hi-lo)*i/66));
 out+=oval(x,y,rx-2,ry-2,light);
 for(let z=0;z<12;z++){
  let t=z/12,u=(z+1)/12;out+=shape(line([...shell(t,0,TAU),...shell(u,TAU,0)])+'Z','#000','opacity="'+f(.68*(1-t))+'"')
 }
 out+=oval(x,y+10,13,7,'black');
 let share=min(1,g/2.5),theta=M.atan2(st.lon,-st.lat);
 if(g>.015){
   out+=stroke(line(shell(.99,theta-.48,theta+.48)),accent,2.3,'opacity=".67"');
 }
 let [bx,by]=g<.01?[x,y+10]:bowl(sqrt(share),theta);
 out+=glow(bx,by,16,accent,.55)+circ(bx,by,5.5,accent);
 out+=text('force','label',(warn?'BRK  ':'')+g.toFixed(2)+' G',32,x,2033,'#b6cecc',.7);
 return out
}

const cfg=[
 {id:'rest',rpm:900,gear:'N',speed:0},
 {id:'cruise',rpm:5200,gear:'4',speed:118,lat:.18,lon:.08},
 {id:'limit',rpm:8680,gear:'5',speed:152,lat:.05,lon:.42,lamp:1,loop:1},
 {id:'brake',rpm:7100,gear:'3',speed:74,lat:-.96,lon:-.58},
 {id:'shift',rpm:8265,gear:'5',speed:146,loop:1},
 {id:'off',rpm:8680,gear:'5',speed:152,lat:.05,lon:.42,loop:1},
 {id:'tenth',rpm:8680,gear:'10',speed:288,top:1},
 {id:'idle10',rpm:900,gear:'10',speed:0},
 {id:'9000',rpm:9000,red:9000,gear:'8',speed:188,loop:1},
 {id:'12100',rpm:12100,red:12100,gear:'6',speed:301,loop:1},
 {id:'18000',rpm:18000,red:18000,gear:'7',speed:389,loop:1,unit:'KM/H'}
]
for(let [id,extras] of [['inner',{tight:true}],['bright',{full:true}],['both',{twins:true}]])cfg.push({...cfg[2],id,...extras});
cfg.push({id:'zero10',gear:'10',rpm:0,speed:0},{id:'zero',gear:'N',rpm:0,speed:0},{id:'reverse',gear:'R',rpm:0,speed:0});
for(let i=1;i<=9;i++)cfg.push({id:'idle'+i,gear:String(i),rpm:900,speed:0});
function render(st){
 st={red:8700,lat:0,lon:0,unit:'MPH',...st};st.s=clamp(st.rpm/st.red);st.m=.90+.25*st.s;st.idle=st.rpm<=900;if(st.idle)st.s=0;
 defs='<filter id="bloom" x="-40%" y="-40%" width="180%" height="180%" color-interpolation-filters="sRGB"><feGaussianBlur stdDeviation="5"/></filter>';
 bounds={};ref=0;
 let groups={
  optical:disk(st),index:scale(st),
  gear:text('gear','gear',st.gear,160,X,Y,st.gear==='R'?'#ffcb73':st.gear==='N'?'#d0d7dc':'#f4fafc',st.gear==='10'?-3:0,9),
  speed:text('speed','speed',st.speed,96,2484,1621,'#eff6fa',0,0),
  unit:text('unit','label',st.unit,34,2554,1711,'#7b7b7b',1.8),
  funnel:funnel(st)
 };
 const doc=content=>'<svg xmlns="http://www.w3.org/2000/svg" xmlns:xlink="http://www.w3.org/1999/xlink" width="3840" height="2160" viewBox="0 0 3840 2160"><defs>'+defs+'</defs>'+content+'</svg>';
 let prefix=path.join(base,process.env.STUDY,st.id);
 fs.writeFileSync(prefix+'.svg',doc(Object.entries(groups).map(([k,v])=>'<g id="layer_'+k+'">'+v+'</g>').join('')));
 fs.writeFileSync(prefix+'.json',JSON.stringify({st,bounds},null,2));
 const issues=Object.entries(bounds).filter(([k,{box:[left,top,right,bot]}])=>left<1200||right>2640||top<1515||bot>2075);
 console.log(st.id,issues.map(x=>x[0]),bounds.speed.box,bounds.unit.box)
}
for(let state of cfg)if(process.argv.length==3||process.argv.slice(3).includes(state.id))render(state);
