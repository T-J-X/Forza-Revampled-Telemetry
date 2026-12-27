// Penpot plugin helpers for this board. Paste into execute_code once per tab; serve.py must be running (127.0.0.1:8973).
// Never use penpotUtils.findShapeById or export_shape here: they walk the whole file and hang the tab.
storage.base = 'http://127.0.0.1:8973/';
storage.b64 = s => { const T = 'ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/'; const L = new Uint8Array(128); for (let i = 0; i < 64; i++) L[T.charCodeAt(i)] = i; s = s.replace(/[^A-Za-z0-9+/]/g, ''); const o = new Uint8Array(Math.floor(s.length * 3 / 4)); let p = 0; for (let i = 0; i < s.length; i += 4) { const n = (L[s.charCodeAt(i)] << 18) | (L[s.charCodeAt(i + 1)] << 12) | ((L[s.charCodeAt(i + 2)] || 0) << 6) | (L[s.charCodeAt(i + 3)] || 0); o[p++] = n >> 16; if (p < o.length) o[p++] = (n >> 8) & 255; if (p < o.length) o[p++] = n & 255; } return o; };
storage.toB64 = u => { const T = 'ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/'; const r = []; for (let i = 0; i < u.length; i += 3) { const n = (u[i] << 16) | ((u[i + 1] || 0) << 8) | (u[i + 2] || 0); r.push(T[n >> 18] + T[(n >> 12) & 63] + (i + 1 < u.length ? T[(n >> 6) & 63] : '=') + (i + 2 < u.length ? T[n & 63] : '=')); } return r.join(''); };
// storage.exp(name, file): export a board of the open page and POST it to penpot\export\<file>
// storage.build(id, name, X, Y): draw ..\penpot\<id>.json as a board with named layers
// storage.pic(name, X, Y, file, w, h): a board that holds one picture

// ---- call that defined storage.exp ----

storage.toB64 = (u) => { const t = 'ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/'; const out = []; let s = ''; for (let i = 0; i < u.length; i += 3) { const a = u[i], b = i + 1 < u.length ? u[i + 1] : 0, c = i + 2 < u.length ? u[i + 2] : 0; s += t[a >> 2] + t[((a & 3) << 4) | (b >> 4)] + (i + 1 < u.length ? t[((b & 15) << 2) | (c >> 6)] : '=') + (i + 2 < u.length ? t[c & 63] : '='); if (s.length > 16000) { out.push(s); s = ''; } } out.push(s); return out.join(''); };
storage.exp = async (name, file) => { const s = penpot.root.children.find(c => c.name === name); if (!s) return 'no board'; const d = await s.export({ type: 'png', scale: 1 }); const u = d instanceof Uint8Array ? d : new Uint8Array(Object.values(d)); const r = await fetch(storage.base + 'export/' + file, { method: 'POST', body: storage.toB64(u) }); return [file, u.length, r.status]; };
const t0 = Date.now();
const r = await storage.exp('v4.1 · cockpit · 02 cruise', 'cockpit_cruise.png');
return [r, Date.now() - t0];


// ---- call that defined storage.build ----

storage.build = async (id, name, X, Y, opt) => {
  opt = opt || {};
  const spec = JSON.parse(await (await fetch(storage.base + id + '.json')).text());
  const old = penpot.root.children.filter(c => c.name === name); for (const o of old) o.remove();
  const bd = penpot.createBoard(); bd.name = name; bd.resize(spec.w, spec.h); bd.x = X; bd.y = Y; bd.clipContent = true;
  bd.fills = [{ fillColor: opt.bg || '#000000', fillOpacity: 1 }];
  const ox = X - spec.x0, oy = Y - spec.y0; const log = [];
  for (const l of spec.layers) {
    if (l.kind === 'image') {
      const data = storage.b64(await (await fetch(storage.base + l.file)).text());
      const img = await penpot.uploadMediaData(l.name, data, 'image/png');
      const r = penpot.createRectangle(); r.name = l.name; r.resize(l.w, l.h); r.x = ox + l.x; r.y = oy + l.y; r.fills = [{ fillOpacity: 1, fillImage: img }]; r.strokes = [];
      bd.appendChild(r);
    } else if (l.kind === 'svg') {
      const g = penpot.createShapeFromSvg(l.svg); if (!g) { log.push('svg failed ' + l.name); continue; }
      g.name = l.name; bd.appendChild(g); g.x = X; g.y = Y;
      const kids = g.children.filter(c => c.name !== 'base-background' && c.name !== 'svg-defs');
      const rest = kids.slice(1); rest.forEach((k, i) => { if (l.names && l.names[i]) k.name = l.names[i]; });
      for (const c of g.children.filter(c => c.name === 'base-background' || c.name === 'svg-defs')) c.remove();
      if (kids[0] && kids[0].name === 'svg-rect') { kids[0].name = 'frame (no fill)'; }
      log.push(l.name + ' ' + rest.length + '/' + (l.names || []).length);
    } else {
      const made = [];
      for (const t of l.items) {
        const tx = penpot.createText(t.s); if (!tx) { log.push('text failed ' + t.s); continue; }
        const f = penpot.fonts.findByName(t.font); const v = f.variants.find(q => q.fontWeight === String(t.wt) && q.fontStyle !== 'italic') || f.variants[0]; f.applyToText(tx, v);
        tx.fontSize = String(Math.round(t.size * 100) / 100); tx.lineHeight = '1.2'; tx.letterSpacing = String(t.ls || 0); tx.align = { start: 'left', middle: 'center', end: 'right' }[t.anchor];
        tx.fills = [{ fillColor: t.fill.toUpperCase(), fillOpacity: 1 }]; tx.name = t.s; if (t.op < 1) tx.opacity = t.op;
        const w = 220, h = Math.ceil(t.size * 1.2); tx.growType = 'fixed'; tx.resize(w, h);
        const bl = t.font === 'Titillium Web' ? 0.92 : 0.948;
        bd.appendChild(tx); tx.x = ox + t.x - ({ start: 0, middle: w / 2, end: w }[t.anchor]); tx.y = oy + t.y + t.cap / 2 - bl * t.size; made.push(tx);
      }
      if (made.length > 1) { const g = penpot.group(made); g.name = l.name; }
    }
  }
  return { id: bd.id, log };
};
return [penpot.currentPage.name, penpot.root.children.length];


// ---- call that defined storage.pic ----

storage.pic = async (name, X, Y, file, w, h) => {
  for (const o of penpot.root.children.filter(c => c.name === name)) o.remove();
  const img = await penpot.uploadMediaData(file.replace(/^.*\//, ''), storage.b64(await (await fetch(storage.base + file)).text()), 'image/png');
  const bd = penpot.createBoard(); bd.name = name; bd.resize(w, h); bd.x = X; bd.y = Y; bd.clipContent = true; bd.fills = [{ fillColor: '#000000', fillOpacity: 1 }];
  const r = penpot.createRectangle(); r.name = 'Penpot export in the view'; r.resize(w, h); r.x = X; r.y = Y; r.fills = [{ fillOpacity: 1, fillImage: img }]; r.strokes = []; bd.appendChild(r); return bd.id; };
const t0 = Date.now(); const out = [];
for (const [n, x, y, f, w, h] of [
  ['v4.1 · in view · cockpit without a wheel, cruise', 0, 22000, 'comp/in_cockpit_cruise.png', 1920, 720],
  ['v4.1 · in view · cockpit without a wheel, shift', 2080, 22000, 'comp/in_cockpit_shift.png', 1920, 720],
  ['v4.1 · in view · hood, open', 0, 22880, 'comp/on_bonnet_hood_cruise.png', 1920, 760],
  ['v4.1 · in view · hood, folded to the slim strip', 2080, 22880, 'comp/on_bonnet_slim_cruise.png', 1920, 760],
  ['v4.1 · in view · compact in the GT-R, 1:1', 0, 23800, 'comp/in_gtr_cruise.png', 1280, 720],
  ['v4.1 · in view · compact in the GT-R, shift, 1:1', 1440, 23800, 'comp/in_gtr_shift.png', 1280, 720],
  ['v4.1 · in view · compact in the Subaru, 1:1', 2880, 23800, 'comp/in_subaru_cruise.png', 1450, 816]]) { await storage.pic(n, x, y, f, w, h); out.push(n); if (Date.now() - t0 > 45000) break; }
out.push(Date.now() - t0); return out;

