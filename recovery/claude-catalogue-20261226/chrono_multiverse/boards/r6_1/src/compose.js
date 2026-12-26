// Place a PNG crop at (ox,oy) on a black 3840x2160 frame. Scratch tool.
const fs=require('fs'),zlib=require('zlib');
function dec(buf){let p=8,w,h,ct,bd,idat=[];while(p<buf.length){const len=buf.readUInt32BE(p),t=buf.toString('ascii',p+4,p+8),d=buf.subarray(p+8,p+8+len);
 if(t==='IHDR'){w=d.readUInt32BE(0);h=d.readUInt32BE(4);bd=d[8];ct=d[9];}else if(t==='IDAT')idat.push(d);p+=12+len;}
 if(bd!==8)throw 'bit depth '+bd;const ch={2:3,6:4,0:1,4:2}[ct];const raw=zlib.inflateSync(Buffer.concat(idat));const st=w*ch;const out=Buffer.alloc(w*h*4);let prev=Buffer.alloc(st),q=0;
 for(let y=0;y<h;y++){const f=raw[q++];const line=Buffer.from(raw.subarray(q,q+st));q+=st;
  for(let i=0;i<st;i++){const a=i>=ch?line[i-ch]:0,b=prev[i],c=i>=ch?prev[i-ch]:0;let v;
   switch(f){case 0:v=0;break;case 1:v=a;break;case 2:v=b;break;case 3:v=(a+b)>>1;break;case 4:{const pp=a+b-c,pa=Math.abs(pp-a),pb=Math.abs(pp-b),pc=Math.abs(pp-c);v=pa<=pb&&pa<=pc?a:pb<=pc?b:c;}}
   line[i]=(line[i]+v)&255;}
  for(let x=0;x<w;x++){const o=(y*w+x)*4;if(ch>=3){out[o]=line[x*ch];out[o+1]=line[x*ch+1];out[o+2]=line[x*ch+2];out[o+3]=ch===4?line[x*ch+3]:255;}else{out[o]=out[o+1]=out[o+2]=line[x*ch];out[o+3]=ch===2?line[x*ch+1]:255;}}
  prev=line;}return {w,h,px:out};}
function crc(b){let c,t=crc.t||(crc.t=Array.from({length:256},(_,n)=>{c=n;for(let k=0;k<8;k++)c=c&1?0xedb88320^(c>>>1):c>>>1;return c>>>0;}));c=0xffffffff;for(const x of b)c=t[(c^x)&255]^(c>>>8);return (c^0xffffffff)>>>0;}
function chunk(t,d){const l=Buffer.alloc(4);l.writeUInt32BE(d.length);const td=Buffer.concat([Buffer.from(t),d]);const c=Buffer.alloc(4);c.writeUInt32BE(crc(td));return Buffer.concat([l,td,c]);}
function enc(w,h,rgb){const raw=Buffer.alloc((w*3+1)*h);for(let y=0;y<h;y++){raw[y*(w*3+1)]=0;rgb.copy(raw,y*(w*3+1)+1,y*w*3,(y+1)*w*3);}
 const ih=Buffer.alloc(13);ih.writeUInt32BE(w,0);ih.writeUInt32BE(h,4);ih[8]=8;ih[9]=2;
 return Buffer.concat([Buffer.from([137,80,78,71,13,10,26,10]),chunk('IHDR',ih),chunk('IDAT',zlib.deflateSync(raw,{level:6})),chunk('IEND',Buffer.alloc(0))]);}
const [inp,ox,oy,outp]=process.argv.slice(2);const c=dec(fs.readFileSync(inp));const W=3840,H=2160,f=Buffer.alloc(W*H*3);
for(let y=0;y<c.h;y++)for(let x=0;x<c.w;x++){const X=+ox+x,Y=+oy+y;if(X<0||Y<0||X>=W||Y>=H)continue;const i=(y*c.w+x)*4,a=c.px[i+3]/255,o=(Y*W+X)*3;
 f[o]=Math.round(c.px[i]*a);f[o+1]=Math.round(c.px[i+1]*a);f[o+2]=Math.round(c.px[i+2]*a);}
fs.writeFileSync(outp,enc(W,H,f));console.log('wrote',outp,c.w+'x'+c.h);
