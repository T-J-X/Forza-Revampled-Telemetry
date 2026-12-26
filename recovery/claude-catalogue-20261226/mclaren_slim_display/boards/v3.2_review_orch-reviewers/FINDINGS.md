# MclarenSlimDisplay hood v3.2: R0 (Lead · Design draft, 2026-12-15)

Request: `D:\FH6\orchestrators\reviewers\requests\20261215-1320_MclarenSlimDisplay_hood_v3.2.md`. Board: `boards\v3_2\` (the seven `hood_0*` 4K frames, their 1760x400 crops at offset 1040,1560, `sheet_v3_2.png`, the `fold_*` frames, `gen_v3_2.mjs.txt`). Previous HOLD: `boards\v3\review_orch-reviewers\FINDINGS.md`. Law: `REV-LIMITER-SPEC.md` section 4 and the Supercar row of section 7.

Result: **HOLD.** Every v3 item is fixed: one device carries the limiter, seven states are drawn, the red sector is live, the ring is calm, the glow is gone and the tyre quad is live. What is left is glance work: the shift cue is too small to read at 960x540 (RL12), nothing marks the shift at the gear (RL20), a small halo strobes outside the sector, and three live labels are under 4.5:1.

Method: detail judged on 1:1 and 3x nearest-neighbour crops of the 4K frames. States were diffed in numpy (changed pixel = max channel difference > 8). Glance used `visual-review glance` (960x540, sigma 1.5) and static parts `visual-review static` over all seven states (region 1040,1560,1760,400).

| Line | Yes/No | Finding |
|---|---|---|
| Golden rule | yes | The slim strip is the only rev band that changes state. No pod, dot row or shift-light row was added. Measured: lim_on against lim_off changes 1,297 px, all inside the strip sector (x 2421-2467, y 1578-1608), and the ring changes 0 px. The ring tach reads rpm in the 720S palette (red to orange arc, rim-lit chrome needle) and never takes a limiter look. |
| v3 HOLD: golden rule / RL2 (two rev devices) | yes | Fixed. The ring has no white-hot state and no bloom. Its dim red marker uses the same live SHIFT to LIM span as the strip (`gen_v3_2.mjs.txt`: the same SHIFT and LIM constants for both). |
| v3 HOLD: RL4 (four states missing) | yes | Fixed. Seven states are drawn: rest, cruise, build-up (0.93), shift, limiter on, limiter off and drift braking. |
| v3 HOLD: RL11/RL12 (no shift frame) | no | The shift frame now exists, but it fails RL12 (see that line). RL11 passes, narrowly: at glance the shift sector's bright level is 0.185 against 0.153 for the build-up strip, and the limiter on-phase contrast is 11.4:1. At 4K the red sector (#E0402F, Y 0.197) is dimmer than the orange build-up fill next to it (#FF7A3C, Y about 0.355), so the shift cue is a darker block beside a brighter bar. |
| v3 HOLD: RL13 (whole strip strobed) | yes | Fixed. Only the shift-to-limiter sector strobes. The rest of the strip keeps its build-up look. See the RL13 line for the halo. |
| v3 HOLD: RL15 (red fixed at 7-9) | yes | Fixed. The red sector runs from SHIFT 8,439 to LIM 8,700, x 2427.7-2461.3 (33.6 px), and is dim (#4A1612, Y 0.021) until the shift. The limiter mark sits at 8,700 and the scale runs on to 9. |
| v3 HOLD: section 7 row | yes | See the section 7 line. |
| v3 HOLD: RL18 | yes | Still holds (see the RL18 line). |
| v3 HOLD: RL20 (not assessed) | no | There is now a shift frame to judge, and it has no cue at the gear (see the RL20 line). |
| v3 HOLD: glow behind the gear | yes | Removed. The hood draws no `tipGlow`, `glow` or `glowL` filter; the only filter in the dash is the limiter's `glowS`. At 1:1 there is no bloom round the gear at cruise or at the limiter. |
| v3 HOLD: dead widget (tyre quad) | yes | Fixed. Four live tyre temperatures sit beside the car. The pads stay dark below 100° and turn amber from 100° (drift: 102°, 108° and 111° amber). Their contrast fails (see the contrast line). |
| v3 HOLD: envelope use | yes | Lap time and trip now fill the space between the G ring and the left bracket. The content box is x 1060-2779, y 1581-1951, inside 1760x400. |
| v3 HOLD: glance (not measured) | no | Now measured. Gear, speed and power pass. Tyre temperatures, the mode label and the gearbox "M" fail 4.5:1 (see the contrast line). The bright-bonnet run is still NOT ASSESSED. |
| Section 7 row (Supercar, Change: "Stage the arc's last segment from shift_rpm instead of brightening the whole ring") | yes | With the strip as the rev band (the Project Lead's call), the strip's last segment (shift_rpm to limiter_rpm) is the staged part, and nothing brightens the whole ring or strip. Between lim_on and lim_off the ring changes 0 px. |
| RL4 four states | yes | Each state is a different still. Full-frame diffs: build-up/shift 9,966 px changed (strip only 1,551), shift/lim_on 13,828 (strip 1,797), shift/lim_off 13,104 (strip 1,073), lim_on/lim_off 1,297 (all in the sector). Sector centre colours: rest, cruise and build-up (74,22,18) Y 0.021; shift (224,64,47) Y 0.197; lim_on (255,241,194) Y 0.881; lim_off (58,20,16) Y 0.014. Fill at x 1500: rest track (42,43,48); cruise white (216,218,223); build-up and later orange (255,122,60). Stage marks at 0.75, 0.85 and 0.93 light as each is reached. |
| RL12 shift reads at 960x540 by shape or area | no | The shift is a hue change (dim red to red) on a sector 33.6 x 15 px at 4K, which is 8.4 x 3.75 px at glance size: under the rule's 5 px. The sector grows from the 7 px track to 15 px, still under 5 px at glance. The strip fill itself reads 3.9:1 at glance (7 px tall), and the shift sector 4.6:1. A car with shift at 0.97 of limiter always gets a sector this narrow. Blind read: NOT ASSESSED (not run). |
| RL13 only the limiter strobes | no | The strobe area is correct: only the sector, 15 px tall (31 px with halo, under 42). On #FFF1C2, off #3A1410; neither is saturated red (R/(R+G+B) 0.37 and 0.62), so there is no red flash. The lim_on frame adds a `glowS` halo (blur 2.5) that strobes 6-8 px beyond the sector on every side (changed bbox y 1578-1608, x 2421-2467 against the sector's y 1586-1601, x 2428-2461). The rule says no halo pulses beyond the strip. The 10 Hz rate, first-frame-lit, the 10° field and the 21-frame flash audit are NOT ASSESSED: the board has two stills, no sequence. |
| RL15 red from live shift_rpm | yes | The sector is drawn from xOf(SHIFT) to xOf(LIM), not at a scale numeral. Note: the ring's own arc gradient starts at #E0402F red at 0 rpm, so some red shows at rest and cruise. That is the 720S reference palette (accepted at v1/v2), not a red zone, but RL18 says "live red appears only from stage 3". Lead to confirm the reference wins here. |
| RL18 static ≤ 0.20 (p95) | yes | All seven states: static p95 0.187 (22,702 lit static px), max 0.569 in 2-6 px slivers of shared live-glyph strokes. Strip static p95 0.187 (scale numerals and ticks), none above 0.20. Ring static p95 0.162, none above 0.20. Dim red sector Y 0.021. The tool reports "static structure stays at or below 0.2 (p95): yes" and "static parts dimmer than live data: yes". |
| RL20 cue ends at the gear | no | The strip sector sits about 500 px right of and 200 px above the gear (sector x 2428-2461, y 1586; gear centre 1915,1796). At the shift nothing marks the gear: the gear colour does not change and nothing sits beside it. The ring's fill wraps the gear, but the ring is deliberately calm. The limiter side passes (no gear pulse; the strip strobe is the only limiter cue). Conflict: the v3 fix list said "the ring and the gear stay calm in every state", and RL20 asks for a steady gear cue at the shift. A steady, non-pulsing gear change at the shift does not add a second limiter device; Lead to rule. |
| Contrast: gear 7:1 | yes | Glance: rest 8.9:1, build-up and shift 10.6:1, limiter 10.4:1, drift 10.2:1. |
| Contrast: live text 4.5:1 | no | Pass: speed 7.1-7.7:1, power 6.3-7.0:1, lap 4.8-5.5:1, trip 4.6-4.9:1, G value 4.9-5.2:1. Fail: tyre temperatures (Saira Condensed 24 px) RR 3.7-4.3:1 in every state, FL 4.0-4.6:1; the drive-mode label "COMFORT/SPORT/TRACK" (20 px, #F26B1D) 2.0-2.9:1; the gearbox-mode "M" (#A0582A, 24 px) 1.7-1.8:1. |
| Bright-bonnet run | NOT ASSESSED | The frames are opaque black, so there is no alpha to put over a bonnet plate. It needs a render over a white or silver bonnet backdrop. |

**Verdict: HOLD.** Fixes for v3.3:
1. **RL12:** at shift_rpm, the strip must change by shape or large area, not hue alone. For example, the lit strip steps up to at least 20 px tall at 4K (5 px at glance), and the shift state is brighter than the build-up fill, not a red dimmer than the orange beside it. The strobe stays on the same sector, at most 42 px. Run a blind read of build-up, shift and limiter.
2. **RL20:** add a steady cue at the gear from shift_rpm: for example, the gear numeral steps to the shift colour. No pulse and no glow; the strip strobe stays the only limiter cue. Lead to confirm, since this changes the v3 line "gear stays calm".
3. **RL13:** remove the `glowS` halo from the lim_on sector, or keep it inside the sector's own rectangle, so nothing strobes outside the strip.
4. **Contrast:** bring the tyre temperatures, the drive-mode label and the gearbox "M" to at least 4.5:1 at glance (larger and/or brighter ink), and re-measure.
5. Run the bright-bonnet test, and the flash audit on a limiter-hold sequence, before build.

## Lead · Design rulings (2026-12-15), confirming the draft: HOLD
- **RL20 against the v3 line "the gear stays calm":** a steady step of the gear numeral to the shift colour at shift_rpm is allowed. It is not a pulse, a glow or a second limiter device. "Calm" means no pulse and no glow. Fix 2 stands.
- **The ring's red at 0 rpm:** the reference wins. The 720S gradient is the car's own palette, not a live red stage, so RL15 is yes. Record it in the handover as a reference departure from RL18's "live red only from stage 3".
- The other fixes (1, 3, 4, 5) stand as written. An R0 on v3.3 needs only the shift and limiter frames, the gear crop, the contrast table and a blind read.

## v3.3 (2026-12-15): PASS
Evidence: v3_3\hood_03..06_crop.png at 1:1, flash.txt, and orch-supercar's gates (49/49 zones, bonnet 36/36).
- RL12 / RL11 yes. At the shift the sector steps from the 7 px track to a 25 px block, brighter than the orange fill, so the cue reads by size, not only hue.
- RL20 yes. The gear holds steady in the shift colour from the shift and through both limiter phases, with no pulse.
- RL4 yes. Build-up, shift, limiter on (cream block) and limiter off (dark block) are four distinct stills.
- RL13 yes. No halo. The flash audit shows 817 px in a 34x25 box at 10 Hz, 25 px tall, the worst 10° field at 817 of 21,526 px. The WCAG one-second count is NOT ASSESSED (30 frames); re-run it at build on 60 or more frames.
- Contrast and bonnet: yes per the gates; nothing is under 4.5:1 at 1:1.
- **Ruling on the dropped "M" and drive-mode label: yes.** Neither is in the packet (rule 2). The drivetrain readout ("RWD") is in the packet (`drivetrain`), so in code it must be driven by the field, not printed per board. Nit: "RWD" touches the bottom keyline; lift it about 8 px.
Carried to code: a blind read of build-up, shift and limiter, and the one-second flash count.

## Ruling on the held face plate and strip glass (recipe 6dc53738), 2026-12-15
- **Screen face plate (anti-glare glass):** yes as **fold-only**. Draw it during the unfold and fade it to 0 by the end of the unfold, so no backing slab sits over the bonnet once open. It never draws in the open, steady state.
- **Strip window glass:** keep it out. The strip stays an open window in a carbon twill rim. A glass fill there would be a static slab over the bonnet (v1's rejection). If the strip needs a glass cue, it is the rim's own inner edge highlight, within the 0.35 static-glint cap.
- The ring plate with no baked ticks: yes (the ticks stay live).
