// sends files of this folder as base64 to the Penpot tab, on this PC only (127.0.0.1); POST /save?name=x.png writes a base64 picture into pen/out
import http from 'node:http'; import { readFileSync, writeFileSync, mkdirSync } from 'node:fs'; import { basename } from 'node:path';
const HERE = 'D:/FH6/dashes/z_nismo_sport/boards/r5/', H = { 'Access-Control-Allow-Origin': '*', 'Access-Control-Allow-Private-Network': 'true', 'Access-Control-Allow-Headers': '*' };
mkdirSync(HERE + 'pen/out', { recursive: true });
http.createServer((q, r) => { const u = new URL(q.url, 'http://x'); if (q.method === 'OPTIONS') { r.writeHead(204, H); return r.end(); }
  if (q.method === 'POST') { let b = ''; q.on('data', (d) => (b += d)); q.on('end', () => { writeFileSync(HERE + 'pen/out/' + basename(u.searchParams.get('name') || 'x.png'), Buffer.from(b, 'base64')); r.writeHead(200, H); r.end('ok'); }); return; }
  try { const p = u.pathname.slice(1); if (p.includes('..')) throw 0; const b = readFileSync(HERE + p); r.writeHead(200, { ...H, 'Content-Type': 'text/plain' }); r.end(u.searchParams.has('text') ? b.toString('utf8') : b.toString('base64')); } catch { r.writeHead(404, H); r.end(); } }).listen(47157, '127.0.0.1', () => console.log('serving on 127.0.0.1:47157'));
