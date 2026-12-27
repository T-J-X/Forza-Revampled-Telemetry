// ArNavWayfinder R3.1 (build chat, 2026-12-16), from R3, pre-R0 self-check against REV-LIMITER-SPEC section 4:
// RL13: the limiter no longer pulses the rails at 1.5 Hz. The rails hold the steady shift look; only the two beads at the
//   rails' gear ends strobe at 10 Hz (40 px, white-hot on-phase, lit on the first frame). reduced_flash: a 2 Hz breath at 40% depth.
// RL20: at the shift the gear takes part: a steady violet sill on the horizon under the gear, where the two rails' lines meet.
import { readFileSync, writeFileSync } from "node:fs";
let s = readFileSync("arnav_lib_r3.mjs", "utf8");
const oldLim = s.indexOf("        if (lim) {"), endLim = s.indexOf("} } }", oldLim);
if (oldLim < 0 || endLim < 0) throw new Error("lim block");
s = s.slice(0, oldLim) + `        if (lim) { const o = 26 / nl * side, oa = [a[0] - n[0] * o, a[1] - n[1] * o], ob = [b[0] - n[0] * o, b[1] - n[1] * o];
          s += \`<line x1="\${oa[0]}" y1="\${oa[1]}" x2="\${ob[0]}" y2="\${ob[1]}" stroke="#B7AFFF" stroke-width="3" stroke-linecap="round"/>\`;
          if (st.limOff) s += \`<circle cx="\${b[0]}" cy="\${b[1]}" r="9" fill="#4A4380"/>\`;
          else s += \`<circle cx="\${b[0]}" cy="\${b[1]}" r="18" fill="#FFFFFF" opacity="0.35" filter="url(#blur3)"/><circle cx="\${b[0]}" cy="\${b[1]}" r="12" fill="#FFFFFF"/><circle cx="\${b[0]}" cy="\${b[1]}" r="19" fill="none" stroke="#D9D4FF" stroke-width="2"/>\`; ` + s.slice(endLim);
// gear sill: on the horizon under the gear; dim base always, steady violet with a near-white core from the shift on
const hz = s.indexOf("    s += `<rect x=\"${AX - cfg.hzHalf}\"");
s = s.slice(0, hz) + `    { const y = AY + cfg.gear.y + 15, x0 = AX - cfg.sill, x1 = AX + cfg.sill, on = st.rpm >= (st.sh ?? 0.9);
      s += \`<line x1="\${x0}" y1="\${y}" x2="\${x1}" y2="\${y}" stroke="\${C.ink}" stroke-opacity="0.12" stroke-width="8" stroke-linecap="round"/>\`;
      if (on) s += \`<line x1="\${x0}" y1="\${y}" x2="\${x1}" y2="\${y}" stroke="\${C.shift}" stroke-width="12" stroke-linecap="round" filter="url(#blur3)" opacity="0.55"/><line x1="\${x0}" y1="\${y}" x2="\${x1}" y2="\${y}" stroke="\${C.shift}" stroke-width="10" stroke-linecap="round"/><line x1="\${x0}" y1="\${y}" x2="\${x1}" y2="\${y}" stroke="#F4F2FF" stroke-width="3" stroke-linecap="round"/>\`; }
` + s.slice(hz);
s = s.replace("// ArNavWayfinder board round 2 shared drawing code", "// ArNavWayfinder board round 3.1 shared drawing code");
writeFileSync("arnav_lib_r31.mjs", s);
for (const [src, dst, pre, sill] of [["arnav_r3.mjs", "arnav_r31.mjs", "R31", 50], ["arnav_hood_r3.mjs", "arnav_hood_r31.mjs", "R31H", 40]]) {
  let t = readFileSync(src, "utf8").replace("arnav_lib_r3.mjs", "arnav_lib_r31.mjs").replace(/prefix: "R3H?"/, `prefix: "${pre}"`).replace(/board round 3 \(/, "board round 3.1 (limiter = 10 Hz beads, gear sill at the shift; ").replace("hzHalf:", `sill: ${sill}, hzHalf:`);
  t = t.replace(/(  C2_limiter: \{[^\n]*\n)/, m => m + m.replace("C2_limiter", "C3_limiter_off").replace("shiftNow: true, ", "shiftNow: true, limOff: true, "));
  t = t.replace(/(Idle level of the rpm rails[^"]*")/, '$1, "LIMITER: rails steady; only the two 40 px beads strobe, 10 Hz, white-hot (C2 on, C3 off); reduced_flash = 2 Hz breath at 40% depth. SHIFT: steady violet sill under the gear."');
  t = t.replace(/(Gate key: dashed = seen once, solid = two passes within 4 m, amber = next\.")/, '$1, "LIMITER: rails steady, two 40 px beads strobe 10 Hz (C2 on, C3 off); reduced_flash 2 Hz breath. SHIFT: steady violet sill under the gear."');
  if (!t.includes("C3_limiter_off") || !t.includes("sill:")) throw new Error("states " + src);
  writeFileSync(dst, t);
}
console.log("ok");
