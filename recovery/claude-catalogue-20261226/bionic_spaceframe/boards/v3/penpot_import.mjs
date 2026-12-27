// Imports board v3 into the Penpot master file: page "07 · BionicSpaceframe", one 3840x2160 board per
// state (the 4K board image, with the live layer's vectors as a hidden group over it) and a spec board.
// Usage, with a seat held by gpu-lock (`take --lane penpot --thread <thread>`):
//   node penpot_import.mjs "<thread>"
// It finds the seat it holds, waits for its tab, skips boards that already exist, and writes penpot_ids.json.
import { execFileSync } from 'node:child_process';
import fs from 'node:fs';
import http from 'node:http';
import path from 'node:path';
import { fileURLToPath, pathToFileURL } from 'node:url';

const HERE = path.dirname(fileURLToPath(import.meta.url));
const TOOLS = path.join(process.env.USERPROFILE, 'Documents', 'Dash_Tools');
const { mcpSession } = await import(pathToFileURL(path.join(TOOLS, 'penpot-writers', 'mcp-client.mjs')));
const thread = process.argv[2];
const PAGE = '07 · BionicSpaceframe';
const STATES = [
  ['01_idle', 'Idle: 900 rpm, N, 0 mph; every window dark'],
  ['02_build_up', 'Build-up: two window pairs lit outside-in in the brand primary, 1.0 g lateral'],
  ['03_shift', 'Shift point: all ten windows steady in the palette shift colour, gear hexagon in shift'],
  ['04_limiter', 'Limiter, strobe on: LIM lamp and the one 24 px lens in the top hub boss (10 Hz)'],
  ['04b_limiter_off', 'Limiter, strobe off: windows, hub and LIM hold steady; only the lens is dark'],
  ['05_drift_braking', 'Drift under braking: rear tyres sliding, SPIN lamp (MODEL)'],
  ['06_upshift_glint', 'Upshift: the glint runs from the hub along the load path to the column mounts'],
  ['07_zen', 'Zen: the gear alone'],
  ['08_logo_name', 'Logo zone with the custom driver name'],
];
const SPEC = [
  ['BionicSpaceframe · board v3 (R0 PASS, 2026-12-16)', 46],
  ['Cockpit envelope 1440 x 560 px round the anchor (1920, 1835). Hood view: the same layout at 0.7, 8 px lower.', 26],
  ['Frame: Michell truss, r = 176 e^(±t); ring 1 = 260.65 px, ring 2 = 386.05 px. 45 members, 48 at most.', 26],
  ['Modules: speed (-390, 0) and tiles (390, 0), hexagons 144 / 125 px. Pads (±470, 196). Gear cap 336 px font, Saira Condensed 800.', 26],
  ['Tyres FL FR RL RR at (±240.81, ±99.75), sockets 31 px. Lamps SPIN, FUEL, LIM, LOCK at x -285, -78, 78, 285, y 205, 84 x 30 px.', 26],
  ['Beam windows: ten, centres x = -468 + 104 i, 38 px tall, milled lip 5 px. They light outside-in from the first rev stage.', 26],
  ['Shift: windows and gear hexagon steady in the palette shift colour. Limiter: one lens at (0, -176), 24 px, 10 Hz; 2 Hz breath with reduced flash.', 26],
  ['Colours: ink #F2F4F6, label #B4BAC2, shift = palette (#B27CFF), warn #E0262B, primary = the car brand (#D3AE7A for Porsche).', 26],
  ['Type: Saira Condensed 700/800 for figures, Saira SemiCondensed 600/800 for labels (OFL). MPH.', 26],
  ['Plate v3 differs from this board in seven small ways that Lead · Design cleared on 2026-12-22: paler blasted aluminium, zinc bolts, a brick bond line, milled lips, beam feet 9 px lower, tyre bosses 3 px larger, module bolts 5 px further out.', 26],
  ['Two more, for stage 4: hollow webs that swell into the members and leave triangular windows (ref_05), and lower chords that bow 14 px.', 26],
];

const status = execFileSync(path.join(TOOLS, 'bin', 'gpu-lock.exe'), ['status'], { encoding: 'utf8' });
const mine = status.split(/\r?\n/).map((l) => l.match(/^penpot-(\d+)\.lock: held by "([^"]+)"/)).find((m) => m && m[2] === thread);
if (!mine) { console.error(`no penpot seat is held by "${thread}"`); process.exit(3); }
const copy = Number(mine[1]);
console.log(`seat penpot-${copy}`);

const server = http.createServer((req, res) => {
  res.setHeader('Access-Control-Allow-Origin', '*');
  res.setHeader('Access-Control-Allow-Private-Network', 'true');
  res.setHeader('Access-Control-Allow-Headers', '*');
  if (req.method === 'OPTIONS') return res.writeHead(204), res.end();
  const name = path.basename(new URL(req.url, 'http://x').pathname);
  const file = path.join(HERE, name);
  if (!/^[\w.]+\.(png|svg)$/.test(name) || !fs.existsSync(file)) return res.writeHead(404), res.end();
  res.setHeader('Content-Type', 'text/plain; charset=utf-8');
  res.end(name.endsWith('.png') ? fs.readFileSync(file).toString('base64') : fs.readFileSync(file, 'utf8'));
});
await new Promise((r) => server.listen(0, '127.0.0.1', r));
const base = `http://127.0.0.1:${server.address().port}`;
const s = await mcpSession(4400 + copy * 10 + 1, { timeoutMs: 170_000 });
const open = `let page = penpot.currentFile.pages.find((p) => p.name === ${JSON.stringify(PAGE)});
  if (page) await penpot.openPage(page);`;
const ids = {};
try {
  for (let i = 0; ; i++) {
    try { await s.executeCode('return 1;'); break; }
    catch (e) {
      if (!/No Penpot (plugin instances|sessions are connected)/.test(String(e.message)) || i >= 18) throw e;
      await new Promise((r) => setTimeout(r, 10_000));
    }
  }
  console.log(await s.executeCode(`${open}
    if (!page) { page = penpot.createPage(); page.name = ${JSON.stringify(PAGE)}; await penpot.openPage(page); }
    return { page: page.id, name: penpot.currentPage.name, boards: penpot.currentPage.root.children.length };`));
  for (const [i, [name, note]] of STATES.entries()) {
    const out = await s.executeCode(`${open}
      if (penpot.currentPage.name !== ${JSON.stringify(PAGE)}) return 'wrong page';
      const title = ${JSON.stringify(`v3 · ${name}`)};
      const old = penpot.currentPage.root.children.find((c) => c.name === title);
      if (old) return { id: old.id, kept: true };
      const b64 = await (await fetch('${base}/${name}.png')).text();
      const bin = atob(b64), bytes = new Uint8Array(bin.length);
      for (let k = 0; k < bin.length; k++) bytes[k] = bin.charCodeAt(k);
      const image = await penpot.uploadMediaData(title, bytes, 'image/png');
      const x = ${(i % 3) * 4040}, y = ${Math.floor(i / 3) * 2460};
      const board = penpot.createBoard();
      board.name = title; board.resize(3840, 2160); board.x = x; board.y = y;
      board.fills = [{ fillColor: '#000000', fillOpacity: 1 }];
      const r = penpot.createRectangle();
      r.name = 'render · boards/v3/${name}.png'; r.resize(3840, 2160);
      board.appendChild(r); r.x = x; r.y = y;
      r.fills = [{ fillOpacity: 1, fillImage: image }]; r.blocked = true;
      const svg = await (await fetch('${base}/${name}_overlay.svg')).text();
      const g = penpot.createShapeFromSvg(svg);
      if (g) { g.name = 'live layer · vectors (hidden: the render holds them)'; board.appendChild(g); g.x = x; g.y = y; g.hidden = true; }
      const t = penpot.createText(${JSON.stringify(note)});
      if (t) { t.name = 'note'; t.fontSize = '44'; t.fills = [{ fillColor: '#B4BAC2', fillOpacity: 1 }]; t.x = x; t.y = y + 2180; }
      return { id: board.id, vectors: g ? g.children.length : 0 };`);
    ids[name] = out;
    console.log(name, out.replace(/\s+/g, ' ').slice(0, 200));
  }
  const spec = await s.executeCode(`${open}
    const title = 'v3 · spec';
    const old = penpot.currentPage.root.children.find((c) => c.name === title);
    if (old) return { id: old.id, kept: true };
    const lines = ${JSON.stringify(SPEC)}, x = 0, y0 = ${3 * 2460};
    const board = penpot.createBoard();
    board.name = title; board.resize(3840, 1000); board.x = x; board.y = y0;
    board.fills = [{ fillColor: '#0B0C0E', fillOpacity: 1 }];
    let y = y0 + 60;
    for (const [text, size] of lines) {
      const t = penpot.createText(text);
      if (!t) continue;
      t.fontSize = String(size); t.fills = [{ fillColor: '#F2F4F6', fillOpacity: 1 }];
      board.appendChild(t); t.x = x + 80; t.y = y; y += size * 2.4 + 20;
    }
    return { id: board.id, lines: lines.length };`);
  ids.spec = spec;
  console.log('spec', spec.replace(/\s+/g, ' ').slice(0, 200));
  fs.writeFileSync(path.join(HERE, 'penpot_ids.json'), JSON.stringify({ at: new Date().toISOString(), copy, ids }, null, 1));
} finally {
  await s.close();
  server.close();
}
