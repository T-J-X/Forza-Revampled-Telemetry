# AmgMbuxTrackPace board v3.1 · CHECK (2026-12-16, R0 HOLD fixes)

Tool: visual-review glance (960x540 blur gate), static, cvd; frames in this folder. Raw lines: `glance_all.txt` (97 zone lines, 97 yes, 0 no), `static.txt`.

## What changed from v3 (R0 HOLD, orch-supercar 11:33)
1. Stage 3 (>= 0.93 x shift) was the dimmest build-up stage (band 4.2:1, "no" in v3's own glance_all.txt, left out of the v3 CHECK table: my error). v3.1: stage-3 cells #FF5468 with a hot core #FFD2D7 (0.76 of the cell height); stage 1 ice #BFD6FF -> #7FA2E0 and stage 2 amber #FFB020 -> #E89418, so the build-up rises.
   Band mean luminance, cockpit: stage 1 0.304, stage 2 0.320, stage 3 0.369, shift 0.749 (v3: 0.489 / 0.407 / 0.213 / 0.750). Hood: 0.319 / 0.331 / 0.382 / 0.751.
   Stage 3 band zone: cockpit 6.3:1, hood 7.2:1 (needs 4.5:1): yes. Shift stays brightest (RL11, 0.749 vs 0.369, 2.0x).
2. Hood 01: the timing column widened to x 2470..2780; "0-60 mph" ink ends at 2627, "Ready" starts at 2692: 65 px clear (needs 16): yes.
Shift, limiter and every other state: pixel-identical to v3 except the hood timing column (checked by image diff), so the v3 flash and strobe audit stands.

**Correction, 2026-12-22 (measured again):** identical to v3 are states 01 to 03, the shift and the limiter, in both views (hood: outside the timing column). State 04 and build-up stages 1 to 3 are not: they changed with the new stage colours of point 1. The flash and strobe audit still stands.

## CHECK (worst state per zone)
| Line | Needs | Cockpit | Hood | Yes/no |
|---|---|---|---|---|
| Gear (glance) | 7:1 | 11.6 (N idle) | 10.8 | yes |
| Speed | 4.5:1 | 12.2 | 11.4 | yes |
| Lap time | 4.5:1 | 9.8 | 9.5 | yes |
| Delta | 4.5:1 | 6.9 | 6.9 | yes |
| Best | 4.5:1 | 5.6 | 5.5 | yes |
| Sector | 4.5:1 | 5.9 | - | yes |
| G values / total | 4.5:1 | 5.3 / 5.5 | 4.7 | yes |
| Timers "Ready" | 4.5:1 | 10.5 | 9.5 | yes |
| Rev band stage 3 | 4.5:1 | 6.3 | 7.2 | yes |
| Build-up rises, shift brightest (RL11) | order | 0.304<0.320<0.369<0.749 | 0.319<0.331<0.382<0.751 | yes |
| Static print (labels) | 2.5:1 | 2.5-2.8 | 2.6-2.8 | yes |
| Static p95 | <= 0.20 | 0.196 | 0.199 | yes |
| Static dimmer than live | - | yes | yes | yes |
| Flash, 10-degree field | <= 25% | 8% (v3 audit, frames unchanged) | - | yes |
| Strobe height | <= 42 px | 25 px (34 with glow) | - | yes |
| Hood 01 label/value gap | >= 16 px | - | 65 px | yes |

Every "no": none in v3.1.

Note on the salmon-red G values (R0, not blocking): kept as recreation. The real TRACK PACE G-meter shows its maxima in red (owner's manual, ref_12); live values stay white. Loss/limit red stays reserved for the shift mark and stage 3.
