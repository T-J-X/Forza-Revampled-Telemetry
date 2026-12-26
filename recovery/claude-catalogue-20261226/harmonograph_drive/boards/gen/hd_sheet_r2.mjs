// Board r2 sheet: the states at 1:1 (cropped), the r1 -> r2 fixes, motion notes, rev staging, levels.
// Usage: node hd_sheet_r2.mjs <r2dir>   -> <r2dir>/HarmonographDrive_board_r2.html
import { readFileSync, writeFileSync } from 'node:fs';
const D = process.argv[2];
const lv = JSON.parse(readFileSync(`${D}/levels.json`, 'utf8'));
const ms = JSON.parse(readFileSync(`${D}/measures_r2.json`, 'utf8'));
const FONTS = 'file:///C:/Users/Terry/Documents/FOV%20and%20Dash%20digtal%20clusters/assets/fonts/';
const img = (n) => `file:///${D}/${n}_crop.png`;
const tile = (n, t) => `<figure><img src="${img(n)}" width="1520" height="620"><figcaption>${t}</figcaption></figure>`;
const st = Object.entries(lv.static).map(([k, v]) => `<tr><td>${k}</td><td><span class="sw" style="background:${v.hex}"></span>${v.hex}</td><td>${v.lum.toFixed(3)}</td></tr>`).join('');
const html = `<!doctype html><html><head><meta charset="utf-8"><style>
@font-face{font-family:'Barlow Semi Condensed';src:url('${FONTS}barlow-semi-condensed/BarlowSemiCondensed-Medium.ttf');font-weight:500}
@font-face{font-family:'Barlow Semi Condensed';src:url('${FONTS}barlow-semi-condensed/BarlowSemiCondensed-SemiBold.ttf');font-weight:600}
@font-face{font-family:'Michroma';src:url('${FONTS}michroma/Michroma-Regular.ttf')}
html,body{margin:0;background:#050506;color:#c9ced4;font-family:'Barlow Semi Condensed';font-weight:500}
.wrap{width:3840px;padding:40px 60px;box-sizing:border-box}
h1{font-family:Michroma;font-size:40px;letter-spacing:4px;margin:0 0 6px;color:#e6e9ec}
.sub{font-size:24px;color:#8b929a;margin-bottom:28px}
.grid{display:grid;grid-template-columns:1520px 1520px;gap:28px 40px}
figure{margin:0;background:#000;border:1px solid #1d2126}
figcaption{font-size:24px;padding:8px 14px;color:#aeb5bd;background:#0b0d10;font-weight:600}
.cols{display:grid;grid-template-columns:1240px 1240px 1100px;gap:40px;margin-top:36px;font-size:22px;line-height:1.38}
h2{font-family:Michroma;font-size:22px;letter-spacing:2px;color:#e0b25a;margin:0 0 10px}
table{border-collapse:collapse;width:100%;font-size:21px}td,th{border-bottom:1px solid #1d2126;padding:4px 8px;text-align:left;vertical-align:top}th{color:#8b929a}
.sw{display:inline-block;width:18px;height:18px;margin-right:8px;vertical-align:-3px;border:1px solid #333}
.ok{color:#7fd492}.no{color:#ff7a6a}
ul{margin:0;padding-left:22px}li{margin-bottom:6px}
</style></head><body><div class="wrap">
<h1>HARMONOGRAPH DRIVE · BOARD R2</h1>
<div class="sub">Catalog #41 · Psychedelic · cockpit (anchor 1920,1835; envelope 1440 × 560 from 1200,1515) · crops are 1:1 from the 3840 × 2160 frames (x 1160–2680, y 1480–2100) · car 3667 (911 GT3: max 9,500, shift 8,600, limiter 9,000) · figure ratios from the GR86 table (RESEARCH 4.5) · 2026-12-16</div>
<div class="grid">
${tile('s02_cruise_env', '02 Mid cruise · 4th · grip: the figure is frozen (k 1.66) · envelope overlay in magenta')}
${tile('s01_idle', '01 Idle · N · pen lifted: last card held at 35% ink, hollow nib, no caption ratio, no motion')}
${tile('s05_first', '05 First gear · k 4.96 (high k, calm) · build-up: lamp rings ramp to 60% from 0.8 × shift_rpm')}
${tile('s03a_shift', '03a At shift, under limiter · 3rd · lamp rings full steady, red zone live, figure tints steady shift')}
${tile('s03b_limiter_on', '03b Limiter · strobe on-phase (10 Hz, 50%): lamp rings hot core + red zone hot; figure stays steady')}
${tile('s03c_limiter_off', '03c Limiter · strobe off-phase: lamp rings dim-lit 40%, never dark; red zone steady red')}
${tile('s04_drift', '04 Wheelspin +14% · 2nd · the rosette turns forward 1.4 lobes/s (6-ghost trail = last 60 ms); caption SLIP +14%')}
<figure style="padding:20px 26px;font-size:23px;line-height:1.4"><h2>R1 → R2 (FINDINGS.md, orch-reviewers 2026-12-09)</h2><table>
<tr><th>r1 finding</th><th>r2</th></tr>
<tr><td>Envelope: arcs' "0" and caption to y 2150</td><td class="ok">Heads and arcs up 100 px; lowest pixel y 2058; unit line moved under the card. Lit outside the envelope: ${ms['s02_cruise_outside_env_lit%']}% in all five states measured.</td></tr>
<tr><td>Caption 1.9:1 (live)</td><td class="ok">Caption ${lv.live.caption.hex} on the card face: ${lv.captionOnCard}:1 (≥ 4.5:1 live); the shift tag ${lv.captionShiftOnCard}:1.</td></tr>
<tr><td>Static: numerals 0.444, rail p95 0.42, channels 0.39, brass rims</td><td class="ok">Every static colour ≤ 0.20 (max ${Math.max(...Object.values(lv.static).map((v) => v.lum)).toFixed(3)}); measured static p95 ${ms.static_p95} over 01/02/04/05. The one static max above 0.20 is the live arc fill's idle base and the overlap of gear glyphs (live parts), reported.</td></tr>
<tr><td>Burn-in: figure lit in every state</td><td class="ok">Ink fades along its length (fresh outer turns 100% → centre 18%), the card dries to 60% 6 s after it is drawn, the pen-lifted card holds 35%, parked 20 s → 20%; each redraw starts one golden angle further round. Figure zone mean ${ms['s02_cruise_fig_mean/p95/max'][0]} (02), p95 ${ms['s02_cruise_fig_mean/p95/max'][1]}.</td></tr>
<tr><td>Card has no mount; arcs hang free</td><td class="ok">The card is the table pendulum: rail knuckle, rod, yoke, two lugs. The arcs now wrap the two pendulum bobs (the gear and the speed), so every part hangs from the one rail.</td></tr>
<tr><td>Hanging lamps read as a bead row</td><td class="ok">The 15-bob row is gone (rev-limiter law: no row of dots). Shift and limiter live in the lamp ring under each bob's glass face.</td></tr>
<tr><td>One state only</td><td class="ok">Seven frames: 01, 02, 03a, 03b, 03c, 04, 05.</td></tr>
<tr><td>Painted brass and flat rail</td><td>Board shows placement and levels only; the brass rail, knuckles and the two bobs (glass face, lamp ring) are the Blender plate of stage 3, the smoked-glass soot the ComfyUI plate.</td></tr>
</table></figure>
</div>
<div class="cols">
<div><h2>The machine (sibling rule, SIBLINGS.md)</h2><ul>
<li>One brass rail across the top, clamped to the binnacle at both ends; the wordmark plaque (car brand, ${'≤'}0.20) riveted at its centre.</li>
<li>Three pendulums hang from it: the drawing table (centre, the largest object), the gear bob (left) and the speed bob (right). Readouts live inside the bobs' glass faces.</li>
<li>The figure: rotary harmonograph z = A₁e^(−dt)e^(it) + A₂e^(−dt)e^(−i(kt+φ)), A₂/A₁ = 0.43, 24 base turns, k = clamp(r_gear ÷ 3.0, 0.75, 6.0); one white-to-primary line on smoked glass, never lifted while a gear is engaged.</li>
<li>The rpm arcs are steel U-channels wrapping the outer side of each bob, filling bottom to top on the <i>ribbon</i> spring: the left one wraps the gear (RL20), the right one mirrors it on the same thresholds (RL2).</li>
<li>Caption (live, inside the card's lower band): gear · 1 : k · traction word (GRIP, SLIP ±n%, LOCK, SHIFT, LIMITER); only once the gear is learned. "× 1000 r/min" is static print under the card.</li></ul>
<h2 style="margin-top:22px">Zones (local px round the anchor)</h2><table>
<tr><td>Rail</td><td>y −290, x ±650; brackets to y −320; plaque 148 × 22 at y −318</td></tr>
<tr><td>Card</td><td>444 × 290 at (−222, −150); figure centre (0, −18), R 116; caption band y 106–140</td></tr>
<tr><td>Gear bob</td><td>centre (−470, 10), r 130; Exo 2 800 at 236 px; rod from the rail pivot (−470, −290)</td></tr>
<tr><td>Speed bob</td><td>centre (+470, 10), r 130; Exo 2 300 at 132 px tabular, MPH Michroma 17</td></tr>
<tr><td>Arcs</td><td>r 172 about each bob, 20 px channel, 150° sweep from 105° (left) / 75° (right); numerals at r 212</td></tr></table></div>
<div><h2>Motion notes</h2><ul>
<li><b>Grip is stillness:</b> with slip inside the 1.5% deadband the figure does not move by a pixel (01, 02, 05).</li>
<li><b>Wheelspin:</b> dφ/dt = 2π s ÷ 0.10 on the <i>fast</i> spring, clamp ±0.30: one lobe a second at 10% slip, in every gear; forward under wheelspin, backward under lock-up (LOCK −n%). Clutch slip &gt; 2% with clutch &gt; 0.05 smears the stroke along its turn (04 shows the trail).</li>
<li><b>Throttle → damping:</b> e^(−dT) 0.08 (lift: the spiral runs into the centre) to 0.45 (full: crisp outer turns), <i>slow</i> spring; the shape breathes only when the driver changes throttle.</li>
<li><b>Shift (a new card):</b> glyph swaps on frame 1; the old figure fades in 80 ms; the new gear's figure is drawn outside-in over 200 ms; then it dries to 60% over 6 s.</li>
<li><b>Neutral / clutch in:</b> pen lifts, card holds at 35%, hollow nib. <b>Airborne:</b> φ held. <b>Unlearned gear:</b> nominal-radius figure, no caption ratio, no turn (never fakes slip).</li>
<li><b>OLED care:</b> each redraw starts at φ₀ + 137.5°; parked 20 s → 20% ink; the rest of the frame is the shared orbit and idle dim.</li></ul>
<h2 style="margin-top:22px">Rev staging (REV-LIMITER-SPEC RL1–RL22)</h2><table>
<tr><th>Stage</th><th>What carries it</th></tr>
<tr><td>Rest</td><td>arcs fill in primary; lamp rings off (${lv.static.lampOff.hex}, ${lv.static.lampOff.lum}); printed red zone dim</td></tr>
<tr><td>Build-up</td><td>from 0.8 × shift_rpm: both lamp rings ramp 0 → 60% amber, same frame both sides (05)</td></tr>
<tr><td>Shift</td><td>shift_rpm: rings 100% steady with a light core spilling on the brass, red zone and fill head turn live red, figure tints steady <i>shift</i> (03a). Nothing pulses.</td></tr>
<tr><td>Limiter</td><td>on_limiter: only the lamp rings strobe, 10 Hz 50%: on = hot core (03b), off = 40% dim-lit, never dark (03c); reduced_flash = 2 Hz breath at 40% depth. Figure and arcs stay steady.</td></tr>
<tr><td>No cue / EV</td><td>no ring ramp, no strobe (RL17); arcs still fill</td></tr></table>
<p>Red zone shift_rpm → limiter_rpm and the limiter mark at limiter_rpm, never at the scale end (RL15). Shift reads at glance through two 222 px rings (RL12), not a hue change.</p></div>
<div><h2>Levels (relative luminance)</h2><table><tr><th>Static part</th><th>Colour</th><th>L</th></tr>${st}</table>
<table style="margin-top:14px"><tr><th>Live contrast</th><th></th></tr>
<tr><td>Gear on bob face</td><td>${lv.gearOnBobFace}:1</td></tr><tr><td>Speed on bob face</td><td>${lv.speedOnBobFace}:1</td></tr>
<tr><td>Caption on card</td><td>${lv.captionOnCard}:1</td></tr>
<tr><td>Figure zone mean / p95 / max</td><td>01 ${ms['s01_idle_fig_mean/p95/max'].join(' / ')}<br>02 ${ms['s02_cruise_fig_mean/p95/max'].join(' / ')}<br>04 ${ms['s04_drift_fig_mean/p95/max'].join(' / ')}<br>05 ${ms['s05_first_fig_mean/p95/max'].join(' / ')}</td></tr></table>
<h2 style="margin-top:22px">Plates next (stage 3)</h2><ul>
<li>ComfyUI: smoked-glass card, 4096² seamless lamp-black soot, ≤ 3% modulation.</li>
<li>Blender (Cycles, 4K): the brass rail with its knuckles and end brackets; the two brass bobs (domed glass face, lamp ring under it; off, build, shift, limiter-on keys; steel variant); the steel U-channel strip; the card's yoke and lugs. All under 0.20 at rest.</li></ul></div>
</div></div></body></html>`;
writeFileSync(`${D}/HarmonographDrive_board_r2.html`, html);
