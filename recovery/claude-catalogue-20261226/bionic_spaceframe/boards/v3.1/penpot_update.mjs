// Brings the Penpot boards of BionicSpaceframe from v3 to v3.1: the new picture and the new live layer
// in each of the nine state boards, two more boards for the widest texts, and the spec's lines.
// Usage, inside a held seat: gpu-lock run --lane penpot --thread "<thread>" ... -- node penpot_update.mjs "<thread>"
import { execFileSync } from 'node:child_process';
import fs from 'node:fs';
import http from 'node:http';
import path from 'node:path';
import { fileURLToPath, pathToFileURL } from 'node:url';
const HERE = path.dirname(fileURLToPath(import.meta.url));
const TOOLS = path.join(process.env.USERPROFILE, 'Documents', 'Dash_Tools');
const { mcpSession } = await import(pathToFileURL(path.join(TOOLS, 'penpot-writers', 'mcp-client.mjs')));
// More arguments name boards to bring in again after a change.
const thread = process.argv[2], AGAIN = process.argv.slice(3), PAGE = '07 · BionicSpaceframe';
const STATES = ['01_idle', '02_build_up', '03_shift', '04_limiter', '04b_limiter_off', '05_drift_braking', '06_upshift_glint', '07_zen', '08_logo_name'];
const MORE = [['09_top_speed', 'The widest texts: gear 10, 268 mph, lap 128, three-digit tyres'], ['10_reverse', 'R, one-digit speed, and the widest tiles of free roam']];
const status = execFileSync(path.join(TOOLS, 'bin', 'gpu-lock.exe'), ['status'], { encoding: 'utf8' });
const mine = status.split(/\r?\n/).map((l) => l.match(/^penpot-(\d+)\.lock: held by "([^"]+)"/)).find((m) => m && m[2] === thread);
if (!mine) { console.error(`no penpot seat is held by "${thread}"`); process.exit(3); }
const copy = Number(mine[1]); console.log(`seat penpot-${copy}`);
const server = http.createServer((req, res) => {
  res.setHeader('Access-Control-Allow-Origin', '*'); res.setHeader('Access-Control-Allow-Private-Network', 'true'); res.setHeader('Access-Control-Allow-Headers', '*');
  if (req.method === 'OPTIONS') return res.writeHead(204), res.end();
  const name = path.basename(new URL(req.url, 'http://x').pathname), file = path.join(HERE, name);
  if (!/^[\w.]+\.(png|svg)$/.test(name) || !fs.existsSync(file)) return res.writeHead(404), res.end();
  res.setHeader('Content-Type', 'text/plain; charset=utf-8'); res.end(name.endsWith('.png') ? fs.readFileSync(file).toString('base64') : fs.readFileSync(file, 'utf8'));
});
await new Promise((r) => server.listen(0, '127.0.0.1', r));
const base = `http://127.0.0.1:${server.address().port}`, s = await mcpSession(4400 + copy * 10 + 1, { timeoutMs: 170_000 });
const open = `const page = penpot.currentFile.pages.find((p) => p.name === ${JSON.stringify(PAGE)}); if (!page) return 'no page'; await penpot.openPage(page); if (penpot.currentPage.id !== page.id) return 'wrong page';`;
const load = (name) => `const b64 = await (await fetch('${base}/${name}.png')).text(); const bin = atob(b64), bytes = new Uint8Array(bin.length); for (let k = 0; k < bin.length; k++) bytes[k] = bin.charCodeAt(k);
  const image = await penpot.uploadMediaData('v3.1 · ${name}', bytes, 'image/png'); const svg = await (await fetch('${base}/${name}_overlay.svg')).text();`;
const LIVE = 'live layer · vectors (hidden: the render holds them)', done = {};
const one = (out) => out.replace(/\s+/g, ' ').slice(0, 220);
try {
  for (let i = 0; ; i++) { try { await s.executeCode('return 1;'); break; } catch (e) { if (!/No Penpot (plugin instances|sessions are connected)/.test(String(e.message)) || i >= 30) throw e; await new Promise((r) => setTimeout(r, 10_000)); } }
  for (const name of [...STATES, ...MORE.map(([n]) => n).filter((n) => AGAIN.includes(n))]) {
    const out = await s.executeCode(`${open}
      const board = penpot.currentPage.root.children.find((c) => c.name === 'v3 · ${name}' || c.name === 'v3.1 · ${name}'); if (!board) return 'no board';
      if (board.name === 'v3.1 · ${name}' && !${AGAIN.includes(name)}) return { id: board.id, kept: true };
      // Penpot spells a slash in a name with spaces round it.
      const file = 'render · boards/v3.1/${name}.png', r = board.children.find((c) => c.name.startsWith('render')); if (!r) return 'no picture: ' + board.children.map((c) => c.name).join(' | ');
      ${load(name)}
      r.blocked = false; r.fills = [{ fillOpacity: 1, fillImage: image }]; r.name = file; r.blocked = true;
      const old = board.children.find((c) => c.name === '${LIVE}'); const g = penpot.createShapeFromSvg(svg);
      if (g) { g.name = '${LIVE}'; board.appendChild(g); g.x = board.x; g.y = board.y; g.hidden = true; if (old) old.remove(); }
      board.name = 'v3.1 · ${name}'; return { id: board.id, live: g ? g.children.length : 0, layers: board.children.length };`);
    done[name] = out; console.log(name, one(out));
  }
  for (const [i, [name, note]] of MORE.entries()) {
    const out = await s.executeCode(`${open}
      const title = 'v3.1 · ${name}', all = penpot.currentPage.root.children; const have = all.find((c) => c.name === title); if (have) return { id: have.id, kept: true };
      const at = all.find((c) => c.name === 'v3.1 · 03_shift'); if (!at) return 'no anchor board';
      ${load(name)}
      const x = at.x + 4040, y = at.y + ${i * 2460}; const board = penpot.createBoard(); board.name = title; board.resize(3840, 2160); board.x = x; board.y = y; board.fills = [{ fillColor: '#000000', fillOpacity: 1 }];
      const r = penpot.createRectangle(); r.name = 'render · boards/v3.1/${name}.png'; r.resize(3840, 2160); board.appendChild(r); r.x = x; r.y = y; r.fills = [{ fillOpacity: 1, fillImage: image }]; r.blocked = true;
      const g = penpot.createShapeFromSvg(svg); if (g) { g.name = '${LIVE}'; board.appendChild(g); g.x = x; g.y = y; g.hidden = true; }
      const t = penpot.createText(${JSON.stringify(note)}); if (t) { t.name = 'note'; t.fontSize = '44'; t.fills = [{ fillColor: '#B4BAC2', fillOpacity: 1 }]; t.x = x; t.y = y + 2180; }
      return { id: board.id, at: [x, y] };`);
    done[name] = out; console.log(name, one(out));
  }
  const spec = await s.executeCode(`${open}
    const board = penpot.currentPage.root.children.find((c) => c.name === 'v3 · spec' || c.name === 'v3.1 · spec'); if (!board) return 'no spec board'; if (board.name === 'v3.1 · spec') return { id: board.id, kept: true };
    const set = (from, to) => { const t = board.children.find((c) => (c.characters || '').startsWith(from)); if (t) t.characters = to; return !!t; };
    const ok = [set('BionicSpaceframe · board v3 ', 'BionicSpaceframe · board v3.1 (v3: R0 PASS, 2026-12-16; lettering set by measurement, 2026-12-22)'),
      set('Modules: speed', 'Modules: speed (-390, 0) and tiles (390, 0), hexagons 144 / 125 px. Pads (±470, 196). Caps: gear 232 px (R, N 212; two digits 168), speed 88 at y -4, tiles 13 and 27.'),
      set('Type: Saira', 'Type: Saira Condensed 700/800 for figures, every digit in a cell as wide as the 8; Saira SemiCondensed 600/800 for labels (OFL). Every text keeps 6 px or more from its hexagon. MPH.')];
    board.name = 'v3.1 · spec'; return { id: board.id, ok };`);
  done.spec = spec; console.log('spec', one(spec));
  const bad = Object.entries(done).filter(([, out]) => !out.includes('"id"')); if (bad.length) { console.log('NOT DONE:', bad.map(([n]) => n).join(', ')); process.exitCode = 4; }
  fs.writeFileSync(path.join(HERE, 'penpot_ids.json'), JSON.stringify({ at: new Date().toISOString(), copy, done }, null, 1));
} finally { await s.close(); server.close(); }
