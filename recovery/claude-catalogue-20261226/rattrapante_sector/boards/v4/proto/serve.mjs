// Serves the board's PNGs as base64 text to the Penpot plugin on this PC only: node serve.mjs <board dir> [port]
import http from 'node:http'; import fs from 'node:fs'; import path from 'node:path';
const [, , DIR, PORT = '47143'] = process.argv, H = { 'Access-Control-Allow-Origin': '*', 'Access-Control-Allow-Private-Network': 'true', 'Access-Control-Allow-Methods': 'GET, OPTIONS', 'Access-Control-Allow-Headers': '*', 'Cache-Control': 'no-store' };
http.createServer((q, r) => { const n = path.basename(decodeURIComponent(new URL(q.url, 'http://x').pathname)); if (q.method === 'OPTIONS') { r.writeHead(204, H); return r.end(); }
  const f = path.join(DIR, n); if (!/^[\w.-]+\.png$/.test(n) || !fs.existsSync(f)) { r.writeHead(404, H); return r.end('no'); }
  r.writeHead(200, { ...H, 'Content-Type': 'text/plain' }); r.end(fs.readFileSync(f).toString('base64')); console.log(new Date().toISOString().slice(11, 19), n); }).listen(+PORT, '127.0.0.1', () => console.log('listening on', PORT));
setTimeout(() => process.exit(0), 90 * 60 * 1000);
