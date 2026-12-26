// ArNavWayfinder board round 3.1 shared drawing code (cockpit and hood).
import { writeFileSync, mkdirSync } from "node:fs";
export const C = { ink: "#F4F7FB", primary: "#3B82F6", secondary: "#94A3B8", accent: "#38BDF8", shift: "#978DFC", go: "#2BE37A", caution: "#FFB020", warn: "#FF2D3A", label: "#707C88" };
const hex = c => [1, 3, 5].map(i => parseInt(c.slice(i, i + 2), 16));
const mix = (a, b, t) => { const A = hex(a), B = hex(b); return "#" + A.map((v, i) => Math.round(v + (B[i] - v) * t).toString(16).padStart(2, "0")).join(""); };
const poly = pts => pts.map((p, i) => `${i ? "L" : "M"}${p[0].toFixed(1)} ${p[1].toFixed(1)}`).join(" ");
export function makeBoard(cfg) {
  const { W, H, AX, AY, VPY, f, h, ZN, prefix } = cfg;
  const L = (x, y) => [AX + x, AY + y];
  const scr = (x, z, k) => { const lat = x + k * z * z / 2; return L(f * lat / z, VPY + f * h / z); };
  const KL = w => cfg.kl ? `stroke="#000000" stroke-opacity="0.9" stroke-width="${w}" paint-order="stroke" stroke-linejoin="round"` : "";
  const T = (x, y, txt, fam, w, size, col, extra = "") => `<text x="${x}" y="${y}" font-family="${fam}" font-weight="${w}" font-size="${size}" fill="${col}" ${extra}>${txt}</text>`;
  let gid = 0;
  // A gate is a physical frame: two posts and a lintel, lit on the upper-left edge, dark body, soft contact shadow.
  function gate(cx, base, w, hh, o) {
    const id = "g" + (gid++), pw = o.next ? cfg.postNext : o.solid ? cfg.postFar : cfg.postOpen;
    const x0 = cx - w / 2, x1 = cx + w / 2, y0 = base - hh;
    const outer = `M${x0} ${y0}H${x1}V${base}H${x0}Z`, inner = `M${x0 + pw} ${y0 + pw}V${base}H${x1 - pw}V${y0 + pw}Z`;
    const lit = o.next ? C.caution : C.ink, litOp = o.next ? 1 : o.solid ? 0.62 : 0.5;
    let s = `<ellipse cx="${cx.toFixed(1)}" cy="${(base + 3).toFixed(1)}" rx="${(w * 0.62).toFixed(1)}" ry="6" fill="#000" opacity="0.9" filter="url(#blur5)"/>`;
    if (o.next) s += `<ellipse cx="${cx.toFixed(1)}" cy="${base.toFixed(1)}" rx="${(w * 0.55).toFixed(1)}" ry="5" fill="${C.caution}" opacity="0.28" filter="url(#blur5)"/>`;
    if (o.solid) {
      // shadow the near frame throws on whatever stands behind it (occlusion)
      s += `<path d="${outer} ${inner}" fill-rule="evenodd" fill="#000" opacity="0.85" transform="translate(7 4)" filter="url(#blur3)"/>`;
      const body0 = o.next ? mix("#000000", C.caution, 0.62) : "#5A6B80", body1 = o.next ? "#1C1406" : "#0E141B";
      s += `<defs><linearGradient id="${id}" x1="${x0}" y1="0" x2="${x1}" y2="0" gradientUnits="userSpaceOnUse"><stop offset="0" stop-color="${body0}"/><stop offset="0.5" stop-color="${body1}"/><stop offset="1" stop-color="#05080B"/></linearGradient></defs>`;
      s += `<path d="${outer} ${inner}" fill-rule="evenodd" fill="url(#${id})"/>`;
      // lit edges toward the key light: left outer edge and top outer edge; faint rim on the shadow side
      s += `<path d="M${x0 + 1.5} ${base}V${y0 + 1.5}H${x1}" fill="none" stroke="${lit}" stroke-opacity="${litOp}" stroke-width="3" stroke-linejoin="round"${o.next ? ` filter="url(#glow)"` : ""}/>`;
      s += `<path d="M${x1 - 1} ${y0 + 2}V${base}" fill="none" stroke="${lit}" stroke-opacity="0.18" stroke-width="2"/>`;
    } else {
      s += `<path d="${outer} ${inner}" fill-rule="evenodd" fill="${C.secondary}" fill-opacity="0.07"/>`;
      s += `<path d="${outer}" fill="none" stroke="${lit}" stroke-opacity="${litOp}" stroke-width="6" stroke-dasharray="14 8"/>`;
    }
    return s;
  }
  function board(st, preview) {
    let s = `<svg xmlns="http://www.w3.org/2000/svg" width="${W}" height="${H}" viewBox="0 0 ${W} ${H}">`;
    if (preview) s += `<style>@font-face{font-family:"Saira Condensed";font-weight:800;src:url("${cfg.fontDir}/saira-condensed/SairaCondensed-ExtraBold.ttf")}@font-face{font-family:"Saira Condensed";font-weight:600;src:url("${cfg.fontDir}/saira-condensed/SairaCondensed-SemiBold.ttf")}@font-face{font-family:"Saira";src:url("${cfg.fontDir}/saira/Saira[wdth,wght].ttf")}@font-face{font-family:"Titillium Web";font-weight:600;src:url("${cfg.fontDir}/titillium-web/TitilliumWeb-SemiBold.ttf")}</style>`;
    s += `<defs><filter id="blur5" x="-50%" y="-200%" width="200%" height="500%"><feGaussianBlur stdDeviation="5"/></filter><filter id="blur3" x="-30%" y="-30%" width="160%" height="160%"><feGaussianBlur stdDeviation="3"/></filter>
<filter id="glow" x="-30%" y="-30%" width="160%" height="160%"><feDropShadow dx="0" dy="0" stdDeviation="5" flood-color="${C.caution}" flood-opacity="0.75"/></filter>
<filter id="lift" x="-20%" y="-20%" width="140%" height="140%"><feDropShadow dx="0" dy="0" stdDeviation="9" flood-color="#000" flood-opacity="1"/></filter>
<linearGradient id="hz" x1="0" x2="1"><stop offset="0" stop-color="#fff" stop-opacity="0"/><stop offset="0.2" stop-color="#fff" stop-opacity="0.18"/><stop offset="0.8" stop-color="#fff" stop-opacity="0.18"/><stop offset="1" stop-color="#fff" stop-opacity="0"/></linearGradient>
<linearGradient id="fadeFar" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#fff" stop-opacity="0"/><stop offset="0.07" stop-color="#fff"/></linearGradient>
<mask id="far"><rect x="0" y="${AY + VPY}" width="${W}" height="${H}" fill="url(#fadeFar)"/></mask>
<linearGradient id="bk" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#A9C1D6"/><stop offset="0.4" stop-color="#D3DEE6"/><stop offset="0.41" stop-color="#6A6F64"/><stop offset="0.75" stop-color="#4A4D47"/><stop offset="0.76" stop-color="#B9BEC2"/><stop offset="1" stop-color="#8E9499"/></linearGradient></defs>`;
    s += st.backdrop ? `<rect width="${W}" height="${H}" fill="url(#bk)"/>` : `<rect width="${W}" height="${H}" fill="#000"/>`;
    const dx = st.g * 4 * (st.par || 1);
    s += T(AX + cfg.statusX, AY + cfg.statusY, st.charted ? "CHARTED" : "UNCHARTED", "Titillium Web", 600, 22, cfg.kl ? "#B8C1CA" : C.label, `text-anchor="end" letter-spacing="3" ${KL(5)}`);
    // road (world-fixed) with gates; the near road moves with lateral g (parallax), far parts barely
    let r = `<g mask="url(#far)">`;
    const zs = []; for (let z = ZN; z <= 180; z *= 1.05) zs.push(z);
    const shift = z => dx * ZN / z;
    const edge = side => zs.map(z => { const p = scr(side, z, st.k); return [p[0] + shift(z), p[1]]; });
    for (const side of [-0.8, 0.8]) r += (st.backdrop ? `<path d="${poly(edge(side))}" stroke="#000" stroke-opacity="0.8" stroke-width="7" fill="none"/>` : "") + `<path d="${poly(edge(side))}" stroke="${st.tint}" stroke-opacity="0.7" stroke-width="3" fill="none"/>`;
    r += `<path d="${poly([...edge(-0.8), ...edge(0.8).reverse()])} Z" fill="${st.tint}" fill-opacity="0.06"/>`;
    r += `</g>`; s += r; r = `<g>`;
    if (st.charted) { // far to near, so the near gate covers the far ones
      const gs = st.gates.slice().sort((a, b) => b[0] - a[0]);
      gs.forEach(([z, solid, next]) => { const [bx, by] = scr(0, z, st.k), x0 = bx + shift(z), nf = next ? cfg.floorNext : cfg.floorFar;
        const w = Math.max(f * 2.4 / z, nf[0]), hh = Math.max(f * 1.0 / z, nf[1]);
        r += gate(x0, by, w, hh, { solid, next }); });
    }
    r += `</g>`;
    s += r;
    // rpm rails = the rev indication (R3). Zone from the live shift_rpm (SH), drawn as the rail's last stretch toward the gear.
    // cruise/build-up: blue fill; shift: the whole lit rail steps to violet and thickens 10 -> 14 with a 4 px near-white core (brightest the rails show); limiter: rails full, violet, a halo
    // rail outside each (the 1.5 Hz pulse's bright frame, under 3 Hz, WCAG 2.3.1) and a bead at the gear end.
    { const SH = st.sh ?? 0.9, lim = st.rpm >= 1, shiftNow = st.rpm >= SH;
      const col = shiftNow ? C.shift : mix("#2F6FD6", "#6FC3FF", Math.max(0, st.rpm - 0.25) / 0.75), w = shiftNow ? 14 : 10;
      for (const side of [-1, 1]) { const a = L(side * cfg.rail.a[0], cfg.rail.a[1]), b = L(side * cfg.rail.b[0], cfg.rail.b[1]);
        const at = t => [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t], z = at(SH), e = at(Math.min(1, st.rpm));
        s += `<line x1="${a[0]}" y1="${a[1]}" x2="${b[0]}" y2="${b[1]}" stroke="${st.backdrop ? "#000" : C.ink}" stroke-opacity="${st.backdrop ? 0.55 : 0.12}" stroke-width="10" stroke-linecap="round"/>`;
        s += `<line x1="${z[0]}" y1="${z[1]}" x2="${b[0]}" y2="${b[1]}" stroke="#4A4380" stroke-opacity="${st.backdrop ? 1 : 0.9}" stroke-width="10" stroke-linecap="round"/>`;
        const n = [-(b[1] - a[1]), b[0] - a[0]], nl = Math.hypot(...n), off = 14 / nl;
        s += `<line x1="${z[0] + n[0] * off}" y1="${z[1] + n[1] * off}" x2="${z[0] - n[0] * off}" y2="${z[1] - n[1] * off}" stroke="${shiftNow ? C.shift : "#8C84D8"}" stroke-width="3" stroke-linecap="round"/>`;
        if (st.rpm > 0) s += `<line x1="${a[0]}" y1="${a[1]}" x2="${e[0].toFixed(1)}" y2="${e[1].toFixed(1)}" stroke="${col}" stroke-width="${w}" stroke-linecap="round"${shiftNow ? ' filter="url(#blur3)" opacity="0.55"' : ""}/>`;
        if (shiftNow) s += `<line x1="${a[0]}" y1="${a[1]}" x2="${e[0].toFixed(1)}" y2="${e[1].toFixed(1)}" stroke="${col}" stroke-width="${w}" stroke-linecap="round"/>`;
        if (shiftNow) s += `<line x1="${a[0]}" y1="${a[1]}" x2="${e[0].toFixed(1)}" y2="${e[1].toFixed(1)}" stroke="#F4F2FF" stroke-width="4" stroke-linecap="round"/>`;
        if (lim) { const o = 26 / nl * side, oa = [a[0] - n[0] * o, a[1] - n[1] * o], ob = [b[0] - n[0] * o, b[1] - n[1] * o];
          s += `<line x1="${oa[0]}" y1="${oa[1]}" x2="${ob[0]}" y2="${ob[1]}" stroke="#B7AFFF" stroke-width="3" stroke-linecap="round"/>`;
          if (st.limOff) s += `<circle cx="${b[0]}" cy="${b[1]}" r="9" fill="#4A4380"/>`;
          else s += `<circle cx="${b[0]}" cy="${b[1]}" r="18" fill="#FFFFFF" opacity="0.35" filter="url(#blur3)"/><circle cx="${b[0]}" cy="${b[1]}" r="12" fill="#FFFFFF"/><circle cx="${b[0]}" cy="${b[1]}" r="19" fill="none" stroke="#D9D4FF" stroke-width="2"/>`; } } }
    { const y = AY + cfg.gear.y + 15, x0 = AX - cfg.sill, x1 = AX + cfg.sill, on = st.rpm >= (st.sh ?? 0.9);
      s += `<line x1="${x0}" y1="${y}" x2="${x1}" y2="${y}" stroke="${C.ink}" stroke-opacity="0.12" stroke-width="8" stroke-linecap="round"/>`;
      if (on) s += `<line x1="${x0}" y1="${y}" x2="${x1}" y2="${y}" stroke="${C.shift}" stroke-width="12" stroke-linecap="round" filter="url(#blur3)" opacity="0.55"/><line x1="${x0}" y1="${y}" x2="${x1}" y2="${y}" stroke="${C.shift}" stroke-width="10" stroke-linecap="round"/><line x1="${x0}" y1="${y}" x2="${x1}" y2="${y}" stroke="#F4F2FF" stroke-width="3" stroke-linecap="round"/>`; }
    s += `<rect x="${AX - cfg.hzHalf}" y="${AY + VPY}" width="${2 * cfg.hzHalf}" height="1" fill="url(#hz)"/>`;
    // near plane (ornaments): shifts against the road under lateral g, and shades what it covers
    const ox = -dx;
    s += `<g transform="translate(${ox} 0)">`;
    const gc = C.ink; // the digit keeps its colour; the rails carry the shift
    s += T(AX, AY + cfg.gear.y, st.gear, "Saira Condensed", 800, cfg.gear.size, gc, `text-anchor="middle" filter="url(#lift)" ${KL(12)}`);
    s += T(AX + cfg.speed.x, AY + cfg.speed.y, st.speed, "Saira", 300, cfg.speed.size, C.ink, `text-anchor="end" filter="url(#lift)" ${KL(9)}`);
    s += T(AX + cfg.speed.x, AY + cfg.speed.y + cfg.speed.lab, "mph", "Titillium Web", 600, cfg.labSize, C.label, `text-anchor="end" ${KL(4)}`);
    if (st.ghost) { const gx = AX + cfg.ghost.x, gy = AY + cfg.ghost.y;
      s += T(gx, gy - cfg.ghost.size * 0.78, "TARGET", "Titillium Web", 600, cfg.labSize - 4, C.label, KL(4));
      s += T(gx, gy, st.ghost, "Saira Condensed", 800, cfg.ghost.size, C.caution, `filter="url(#lift)" ${KL(5)}`);
      for (let i = 0; i < st.down; i++) s += `<rect x="${gx + cfg.ghost.size * 0.55 + i * 14}" y="${gy - 26}" width="7" height="26" rx="2" fill="${C.caution}"/>`; }
    const dc = st.delta.startsWith("+") ? "#FF5A63" : C.go;
    s += T(AX + cfg.right.x, AY + cfg.right.dy, st.delta, "Saira Condensed", 800, cfg.right.dsize, dc, `filter="url(#lift)" ${KL(7)}`);
    s += T(AX + cfg.right.x, AY + cfg.right.dy + cfg.right.dlab, "s vs best lap", "Titillium Web", 600, cfg.labSize, C.label, KL(4));
    if (st.charted) { s += T(AX + cfg.right.x, AY + cfg.right.gy, "GATE", "Titillium Web", 600, cfg.labSize, C.label, KL(4));
      s += T(AX + cfg.right.x + cfg.right.glabw, AY + cfg.right.gy + 4, `${st.gateDist}&#160;m`, "Saira Condensed", 600, cfg.right.gsize, C.ink, `filter="url(#lift)" ${KL(5)}`); }
    s += `</g>`;
    cfg.notes.forEach((t, i) => { s += T(cfg.noteX, AY + cfg.noteY + i * 15, t, "Titillium Web", 600, 14, C.label); });
    return s + `</svg>`;
  }
  return function write(states, out) {
    mkdirSync(out, { recursive: true });
    for (const [n, st] of Object.entries(states)) {
      writeFileSync(`${out}/${prefix}_${n}.svg`, board(st, false));
      writeFileSync(`${out}/${prefix}_${n}_preview.html`, `<!doctype html><html><head><meta charset="utf-8"></head><body style="margin:0;background:#000">${board(st, true).replace("<svg ", '<svg style="display:block" ')}</body></html>`);
    }
    writeFileSync(`${out}/sheet.html`, `<!doctype html><html><head><meta charset="utf-8"><style>body{margin:0;background:#111}img{display:block;width:${W / 2}px;height:${H / 2}px;float:left}</style></head><body>${Object.keys(states).map(n => `<img src="${prefix}_${n}.png">`).join("")}</body></html>`);
    console.log("ok", Object.keys(states).join(" "));
  };
}
