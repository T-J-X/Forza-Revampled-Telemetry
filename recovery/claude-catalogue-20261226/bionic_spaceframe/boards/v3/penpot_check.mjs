// Exports one board as Penpot draws it, to check the import. Same seat rules as penpot_import.mjs.
import { execFileSync } from 'node:child_process';
import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath, pathToFileURL } from 'node:url';
const HERE = path.dirname(fileURLToPath(import.meta.url));
const TOOLS = path.join(process.env.USERPROFILE, 'Documents', 'Dash_Tools');
const { mcpSession } = await import(pathToFileURL(path.join(TOOLS, 'penpot-writers', 'mcp-client.mjs')));
const [thread, ...ids] = process.argv.slice(2), PAGE = '07 · BionicSpaceframe';
const status = execFileSync(path.join(TOOLS, 'bin', 'gpu-lock.exe'), ['status'], { encoding: 'utf8' });
const mine = status.split(/\r?\n/).map((l) => l.match(/^penpot-(\d+)\.lock: held by "([^"]+)"/)).find((m) => m && m[2] === thread);
if (!mine) { console.error('no seat'); process.exit(3); }
const s = await mcpSession(4400 + Number(mine[1]) * 10 + 1, { timeoutMs: 120_000 });
try {
  for (let i = 0; ; i++) {
    try { await s.executeCode('return 1;'); break; }
    catch (e) { if (!/No Penpot (plugin instances|sessions are connected)/.test(String(e.message)) || i >= 18) throw e; await new Promise((r) => setTimeout(r, 10_000)); }
  }
  for (const id of ids) {
    const out = JSON.parse(await s.executeCode(`const page = penpot.currentFile.pages.find((p) => p.name === ${JSON.stringify(PAGE)});
      await penpot.openPage(page);
      const b = penpot.currentPage.getShapeById(${JSON.stringify(id)});
      const bytes = await b.export({ type: 'png', scale: 0.25 });
      let bin = ''; for (let i = 0; i < bytes.length; i += 8192) bin += String.fromCharCode(...bytes.subarray(i, i + 8192));
      return { name: b.name, at: [b.x, b.y], children: b.children.map((c) => [c.name, Math.round(c.x), Math.round(c.y), c.hidden]), png: btoa(bin) };`));
    const r = out.result ?? out;
    const f = path.join(HERE, 'check', `penpot_${r.name.replace(/[^\w]+/g, '_')}.png`);
    fs.writeFileSync(f, Buffer.from(r.png, 'base64')); console.log(r.name, r.at, JSON.stringify(r.children), f);
  }
} finally { await s.close(); }
