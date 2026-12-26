# Gt7CockpitPro board r5: orch-reviewers re-check (2026-12-08)

orch-motorsport requested this re-check (request 20261208-2010_Gt7CockpitPro_board.md). It checks the r4 "smallest board fix" items 1–6 and 8.

**Reviewer:** one seat, hmi-design-director, hat 3B, on Sonnet, looking once. There was no cold reviewer and no checker.

**Method:** the three 1440x560 frames were placed on black at (1200,1515) as `director\f_r5_*.png`. The evidence is in `director\`. Answers are findings and yes/no only.

**Spot-check by orch-reviewers, and a correction to r4:** the same full-arch `glance` zone (1300,1530 1240x140) on `f_r4_02` and `f_r5_02` gives 1.7:1 in both. The `probe` is identical too: p95 0.040, max 0.417, 9.4% lit. So the arch has not changed since r4. The 7.8:1 in r4's FINDINGS (fix 1, V6) came from a tighter zone that this round cannot reproduce. It is withdrawn: the arch body has not passed the 3:1 graphics gate since r4. See item 5 below.

## 1. Fixes

| Fix | Closed? | Evidence |
|---|---|---|
| 1 G dot clamped at 1 g | yes | at 1.08 g the dot centre is inside the ring; BRK clear (`crop_gpuck.png`) |
| 2 "mph" up 6 px | partly | raised 6 px, but the "p" tail now ends on the pod's bottom keyline (`crop_mph_r4.png`, `crop_mph.png`) |
| 3 BRK/THR/TJX dimmed | yes | max 0.159 (#6E6F71), under 0.20; the request's "about 0.17" is slightly high |
| 4 timer shows a finished stage | partly | braking shows "0–60 mph 4.21 s"; but cruise at 118 mph shows 0–60 while redline at 152 shows "0–100 mph 9.84 s". By that logic 0–100 was already finished at 118 |
| 5 braking tint dropped | yes | area 98.3% off, max 0.0097 (r4: 28% lit at 0.0052); the BRK bar is 5.0:1 at the gate |
| 6 tile 8 px left | yes, with a new touch | tile clear of the chamfer (`crop_tile.png`); "MT" under it now about 3 px from the keyline, its "T" meeting the chamfer |
| 8 shift-rpm marker | yes (drawn) | grey triangle at the arch's right end (`crop_marker.png`); 0.2006, 0.0006 over the cap; about 15 px; stays grey when the arch goes red |

## 2. Checklist lines

| Line | Answer | Note |
|---|---|---|
| V6 | no (arch) | gear 18.0 / 13.7 / 15.6:1, speed 11.5 / 11.1 / 10.9:1 pass. Arch 1.7:1 at cruise and braking, 2.8:1 at redline (needs 3:1); body 0.093, head 0.417 |
| V10 | yes, with caution | gear, speed and arch lead at squint (`sheet_squint.png`). At braking the filled amber SLIDE lamp is the strongest colour; at redline the red arch outweighs the numerals (GT7 behaviour) |
| V11 / OOP5 | no (one item) | static parts: marker 0.2006, labels 0.159, divider 0.093, slider 0.048, rings 0.026; only the marker is over |
| V15 | yes (both orders) | against `ref_01_01_gt7_cockpit_view.jpg` and `ref_03_03_gt7_bonnet_view.jpg`: speed left of gear, red tile right, arch above. GT7 shift-strip colour thresholds NOT ASSESSED |
| V17 | NOT ASSESSED | flat board fills; Blender step pending |
| OOP2 | yes | outside the pod exactly 0 |
| TV1, TV3 | no | no hardware or hero part yet |
| TV2 | yes | not the flat-outline-sheet pattern: filled live values and the red tile |
| TV4 | no | the lit run and the red change are the only moments; crest and apex lock not shown |
| TV5 | yes | own arch and split pod; still a GT7 reading |
| TV6, crest as shift rpm | not judged | for the direction check and the Blender step |

## 3. Smallest board fixes for r6

1. "mph": lift it another 3–4 px, or break the keyline under the "p".
2. "MT": move it up 4 px, or shorten the chamfer.
3. Timer: use one rule in every state, the last finished stage. If 0–100 is done by 118 mph, show it at cruise too.
4. Marker: dim it one step to about #7B (≤ 0.20). Enlarge it slightly if it is to carry the shift meaning at 0.7 m.
5. Arch body: raise the lit segments from 0.093 to about 0.12–0.15. They are live, so the 0.20 static cap does not bind; keep them under the head's 0.417. Re-gate with the zone 1300,1530 1240x140. The other option is to record a ticked-arch exception in spec.md with the measured 1.7:1.
6. SLIDE lamp at braking: ring it or dim its fill so the numerals stay first.
