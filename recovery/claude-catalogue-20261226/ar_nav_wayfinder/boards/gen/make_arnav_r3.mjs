// ArNavWayfinder R3 (REV-LIMITER-SPEC 7 "Change"): chevrons removed; the rails carry the shift (zone from live shift_rpm, step at shift, slow pulse at the limiter).
import { readFileSync, writeFileSync } from "node:fs";
let s = readFileSync("arnav_lib_r2.mjs", "utf8");
const a = s.indexOf("    // chevron strip"), b = s.indexOf("    s += T(AX + cfg.statusX");
if (a < 0 || b < 0) throw new Error("chevron block");
s = s.slice(0, a) + s.slice(b);
const r0 = s.indexOf("    // rpm rails:"), r1 = s.indexOf("    s += `<rect x=\"${AX - cfg.hzHalf}\"");
if (r0 < 0 || r1 < 0) throw new Error("rail block");
s = s.slice(0, r0) + `    // rpm rails = the rev indication (R3). Zone from the live shift_rpm (SH), drawn as the rail's last stretch toward the gear.
    // cruise/build-up: blue fill; shift: the whole lit rail steps to violet and thickens 10 -> 14 with a 4 px near-white core (brightest the rails show); limiter: rails full, violet, a halo
    // rail outside each (the 1.5 Hz pulse's bright frame, under 3 Hz, WCAG 2.3.1) and a bead at the gear end.
    { const SH = st.sh ?? 0.9, lim = st.rpm >= 1, shiftNow = st.rpm >= SH;
      const col = shiftNow ? C.shift : mix("#2F6FD6", "#6FC3FF", Math.max(0, st.rpm - 0.25) / 0.75), w = shiftNow ? 14 : 10;
      for (const side of [-1, 1]) { const a = L(side * cfg.rail.a[0], cfg.rail.a[1]), b = L(side * cfg.rail.b[0], cfg.rail.b[1]);
        const at = t => [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t], z = at(SH), e = at(Math.min(1, st.rpm));
        s += \`<line x1="\${a[0]}" y1="\${a[1]}" x2="\${b[0]}" y2="\${b[1]}" stroke="\${st.backdrop ? "#000" : C.ink}" stroke-opacity="\${st.backdrop ? 0.55 : 0.12}" stroke-width="10" stroke-linecap="round"/>\`;
        s += \`<line x1="\${z[0]}" y1="\${z[1]}" x2="\${b[0]}" y2="\${b[1]}" stroke="#4A4380" stroke-opacity="\${st.backdrop ? 1 : 0.9}" stroke-width="10" stroke-linecap="round"/>\`;
        const n = [-(b[1] - a[1]), b[0] - a[0]], nl = Math.hypot(...n), off = 14 / nl;
        s += \`<line x1="\${z[0] + n[0] * off}" y1="\${z[1] + n[1] * off}" x2="\${z[0] - n[0] * off}" y2="\${z[1] - n[1] * off}" stroke="\${shiftNow ? C.shift : "#8C84D8"}" stroke-width="3" stroke-linecap="round"/>\`;
        if (st.rpm > 0) s += \`<line x1="\${a[0]}" y1="\${a[1]}" x2="\${e[0].toFixed(1)}" y2="\${e[1].toFixed(1)}" stroke="\${col}" stroke-width="\${w}" stroke-linecap="round"\${shiftNow ? ' filter="url(#blur3)" opacity="0.55"' : ""}/>\`;
        if (shiftNow) s += \`<line x1="\${a[0]}" y1="\${a[1]}" x2="\${e[0].toFixed(1)}" y2="\${e[1].toFixed(1)}" stroke="\${col}" stroke-width="\${w}" stroke-linecap="round"/>\`;
        if (shiftNow) s += \`<line x1="\${a[0]}" y1="\${a[1]}" x2="\${e[0].toFixed(1)}" y2="\${e[1].toFixed(1)}" stroke="#F4F2FF" stroke-width="4" stroke-linecap="round"/>\`;
        if (lim) { const o = 26 / nl * side, oa = [a[0] - n[0] * o, a[1] - n[1] * o], ob = [b[0] - n[0] * o, b[1] - n[1] * o];
          s += \`<line x1="\${oa[0]}" y1="\${oa[1]}" x2="\${ob[0]}" y2="\${ob[1]}" stroke="#B7AFFF" stroke-width="3" stroke-linecap="round"/>\`;
          s += \`<circle cx="\${b[0]}" cy="\${b[1]}" r="11" fill="#E4E0FF"/><circle cx="\${b[0]}" cy="\${b[1]}" r="20" fill="none" stroke="#B7AFFF" stroke-width="3"/>\`; } } }
` + s.slice(r1);
s = s.replace(/const gc = st\.shiftNow \? C\.shift : C\.ink;/, "const gc = C.ink; // the digit keeps its colour; the rails carry the shift");
writeFileSync("arnav_lib_r3.mjs", s);
for (const [src, dst, pre] of [["arnav_r2.mjs", "arnav_r3.mjs", "R3"], ["arnav_hood_r2.mjs", "arnav_hood_r3.mjs", "R3H"]]) {
  let t = readFileSync(src, "utf8").replace("arnav_lib_r2.mjs", "arnav_lib_r3.mjs").replace(/prefix: "R2H?"/, `prefix: "${pre}"`).replace(/board round 2/, "board round 3 (rails carry the shift, REV-LIMITER-SPEC 7)");
  t = t.replace(/(  C_shift_point: \{[^\n]*\n)/, (m) => {
    const base = m.replace("C_shift_point", "X").replace(/rpm: 0\.98/, "rpm: 0.92");
    const build = m.replace("C_shift_point", "B2_build_up").replace(/rpm: 0\.98/, "rpm: 0.84").replace(/shiftNow: true, /, "").replace(/gear: "4", speed: 128/, 'gear: "4", speed: 119');
    const lim = m.replace("C_shift_point", "C2_limiter").replace(/rpm: 0\.98/, "rpm: 1").replace(/gear: "4", speed: 128/, 'gear: "4", speed: 131');
    return build + base.replace("X:", "C_shift_point:") + lim; });
  if (!t.includes("C2_limiter")) throw new Error("states " + src);
  writeFileSync(dst, t);
}
console.log("ok");
