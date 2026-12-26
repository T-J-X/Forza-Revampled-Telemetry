const http=require('http'),fs=require('fs'),path=require('path');
const ROOT="D:/FH6/dashes/chrono_multiverse/boards/r6_1";
http.createServer((q,r)=>{
  const h={'Access-Control-Allow-Origin':'*','Access-Control-Allow-Private-Network':'true','Access-Control-Allow-Headers':'*','Access-Control-Allow-Methods':'GET,POST,OPTIONS'};
  if(q.method==='OPTIONS'){r.writeHead(204,h);return r.end();}
  const name=path.basename(decodeURIComponent(q.url.split('?')[0]));
  if(q.method==='POST'){let b='';q.on('data',c=>b+=c);q.on('end',()=>{fs.writeFileSync(path.join(ROOT,name),Buffer.from(b,'base64'));r.writeHead(200,h);r.end('ok '+name);});return;}
  const f=path.join(ROOT,name);
  if(!fs.existsSync(f)){r.writeHead(404,h);return r.end('missing');}
  const d=fs.readFileSync(f);
  if(name.endsWith('.png')){r.writeHead(200,{...h,'Content-Type':'text/plain'});return r.end(d.toString('base64'));}
  r.writeHead(200,{...h,'Content-Type':'text/plain'});r.end(d.toString('utf8'));
}).listen(48718,'127.0.0.1',()=>console.log('serving on 48718'));
