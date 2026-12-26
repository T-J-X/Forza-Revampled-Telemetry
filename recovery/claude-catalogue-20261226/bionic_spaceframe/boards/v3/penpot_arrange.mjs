// Moves the v3 boards (and their notes) clear of the page's older boards. Same seat rules as penpot_import.mjs.
import { execFileSync } from 'node:child_process';
import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath, pathToFileURL } from 'node:url';
const HERE = path.dirname(fileURLToPath(import.meta.url));
const TOOLS = path.join(process.env.USERPROFILE, 'Documents', 'Dash_Tools');
const { mcpSession } = await import(pathToFileURL(path.join(TOOLS, 'penpot-writers', 'mcp-client.mjs')));
const thread = process.argv[2], PAGE = '07 · BionicSpaceframe';
const status = execFileSync(path.join(TOOLS, 'bin', 'gpu-lock.exe'), ['status'], { encoding: 'utf8' });
const mine = status.split(/\r?\n/).map((l) => l.match(/^penpot-(\d+)\.lock: held by "([^"]+)"/)).find((m) => m && m[2] === thread);
if (!mine) { console.error(`no penpot seat is held by "${thread}"`); process.exit(3); }
const s = await mcpSession(4400 + Number(mine[1]) * 10 + 1, { timeoutMs: 120_000 });
try {
  for (let i = 0; ; i++) {
    try { await s.executeCode('return 1;'); break; }
    catch (e) { if (!/No Penpot (plugin instances|sessions are connected)/.test(String(e.message)) || i >= 18) throw e; await new Promise((r) => setTimeout(r, 10_000)); }
  }
  const out = await s.executeCode(`const page = penpot.currentFile.pages.find((p) => p.name === ${JSON.stringify(PAGE)});
    await penpot.openPage(page);
    const all = penpot.currentPage.root.children;
    const mineOf = (c) => c.name.startsWith('v3 · ') || c.name === 'note';
    const old = all.filter((c) => !mineOf(c)), own = all.filter(mineOf);
    const box = (l) => [Math.min(...l.map((c) => c.x)), Math.min(...l.map((c) => c.y)), Math.max(...l.map((c) => c.x + c.width)), Math.max(...l.map((c) => c.y + c.height))];
    let moved = 0;
    if (old.length && own.length) {
      const a = box(old), b = box(own);
      if (a[0] < b[2] && b[0] < a[2] && a[1] < b[3] && b[1] < a[3]) {
        moved = Math.ceil((a[3] + 800 - b[1]) / 10) * 10;
        for (const c of own) c.y += moved;
      }
    }
    return { moved, shapes: penpot.currentPage.root.children.map((c) => [c.name, c.id, Math.round(c.x), Math.round(c.y), Math.round(c.width), Math.round(c.height)]) };`);
  console.log(out);
  fs.writeFileSync(path.join(HERE, 'penpot_page.json'), out);
} finally { await s.close(); }
