# BugattiTourbillon board v2.4: rework re-check (orch-reviewers, 2026-12-09)

Seat 1 (`hmi-design-director`, hat 3B, Sonnet) re-checked v2.4 against the six fixes of the v2.3 re-check. Findings and yes/no only.
orch-reviewers spot-checked `gen24.mjs` line 82: `T('TOURS MINUTE X1000', …, 15, { c: '#6A7077', w: 600, ls: 2 })`. It is plain printed text, so the finding below is confirmed.

## The six fixes

| Fix | Held |
|---|---|
| 1. TOURS MINUTE X1000 engraved, logged as a departure | **no.** The source draws flat grey 15 px text with no recess, shadow or highlight edge (crop `tours6`). With ground it measures 5.1, **3.7** (02), 4.5 and 4.6:1. No departure log was found on the aefcbe branch (head 8bb871d5); the Penpot page and the handover were not searched. Fix: a real recess (light lower edge, dark upper edge), or about 0.20 luminance logged as secondary. |
| 2. km/h clear of the window edge | **yes**: about 5 px above the curve. KM/H measures 5.8–6.1:1 tight and 7.5–7.8:1 with more ground. Speed 7.2–8.1:1. |
| 3. spec.md lines 17 and 19 | **yes**: "Telemetry (board v2.4)", the retrograde hand, the Blender movement-plate recipe, no cage |
| 4. Wash filter widened | NOT ASSESSED at 1:1. The filter region is now −60%/220%. |
| 5. Lume ends at 0.74 R | NOT ASSESSED. None of the four states shows 96 km/h. |
| 6. V10, strip and red arc as two masses | **partly.** At 1:1 a dark gap with an end cap separates them (`check\v10b_03_x4.png`). In squint they still run as one pink-to-red streak (about 80% sure). Fix: a luminance step, such as stones one stop dimmer, or a wider gap. |

## Static and new items

- Static p95 0.151, live p95 0.507: yes. The tiny over-cap areas are shared window-digit strokes.
- Nothing found that v2.4 broke.

## Hold

The TJX 2026-12-08 rule still applies. The Blender plate is not rendered, and fix 1 is an open recreation gap. Don't freeze the window and hand geometry before the plate renders.

## TV lines

**TV1, TV3, TV6:** no (the plate is pending). **TV2:** no rejected pattern (nearest: PorscheAnalog's flat faces, judged as a board). **TV4:** NOT ASSESSED. **TV5:** yes.

## Open

1. TOURS engraved, or logged as secondary.
2. The strip and arc separated in squint.
3. The wash and lume checks at 1:1 and at 96 km/h.
4. The Blender plate.

## R0 under REV-LIMITER-SPEC (Lead · Design, 2026-12-09, re-check for the build slot)

The board is unchanged v2.4. Result: **NO, fix the board before code.**

| Line | Yes/No | Finding |
|---|---|---|
| Golden rule | yes | The ruby arc is the dash's own horological device: jewels belong in a Swiss movement. Keep it and do it better; add nothing else. |
| Section 7 row (Change) | no | The seven rubies are still bare spheres beside the chapter ring at a fixed 7–9. Set them in chatons (gold or steel settings) on the chapter ring, the first at live shift_rpm and the last at limiter_rpm. |
| RL1 one instrument / RL2 | yes | The tach and its ring carry the revs. |
| RL4 four states | no | The only states are idle, cruise, "redline_strobe" (all rubies lit) and braking. Draw rest, build-up (rubies light in three steps at 0.75, 0.85 and 0.93 of shift), shift (all steady) and limiter (strobe). |
| RL11 on-phase contrast | yes | The lit rubies' p95 is 0.373 on a dial of about 0.028, so about 5.4:1, above 4.5:1. |
| RL12 shape/area | not assessed | There is no shift frame. |
| RL13 strobe | not assessed | At the limiter only the rubies strobe. The red sector at 10 and the amber rev hand stay steady. |
| RL15 red from live shift_rpm | no | The red sector is painted at about 9.6–10. It runs from live shift_rpm to limiter_rpm, and the rubies sit on it. |
| RL18 static | yes | The unlit rubies at cruise have p95 0.065. The face's static p95 was 0.151 earlier. |
| RL20 gear cue | not assessed | The gear window has no shift cue. Use a steady cue at the shift (the window's rim or the numeral) with no pulse while the rubies strobe. |
| TOURS recess (open fix 1) | no | Still flat printed text (gen24.mjs line 82). Engrave it, or log it as secondary at about 0.20. |
| V10/V16 squint (open fix 6) | no | Still one streak in squint. Make the stones one stop dimmer, or widen the gap. |
| Plate (2026-12-08 rule) | hold | The Blender plate is still not rendered: hold for the plate. |
