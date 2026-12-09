# FaradayMandala: task

Rule: from 2026-12-01 the dash's own thread (`Build FaradayMandala dash`) keeps this file current; each item has a "Done:" line that is yes or no.

## PARKED 2026-12-09 19:00 UTC (Project Lead): round 7 waits for the weekly usage reset (2026-12-15 13:00 UTC), unless TJX overrides

The Lead's reason: weekly usage at 86% with nearly 6 days left; another full round and a second six-lead panel cost too much for an Abstract dash, and TJX's order puts Motorsport and Liquid Glass first. On resume, start at "Resume here" below. Nothing is queued on any lane.

### The 13 confirmed gaps of the v16d panel, each with its fix and its owner step

| # | Gap (checker-confirmed) | Fix | Owner step | Status |
|---|---|---|---|---|
| 1 | Lit lamps sit under the speed and rpm at the glance | Build-up lamps held just under the shift colour's luminance (`build_cap`); digits step to 0.5 while a lamp is lit (`READOUT_UNDER_LAMPS`) | code | coded (`b574f938`); measure with `glance` on the v17 render |
| 2 | The opal diffuser cannot be named | `OPAL` 0.026, `OPAL_COLOR_SD` 1.0, `OPAL_BUMP` (1.0, 0.8) | plate | recipe edited; plate not rendered |
| 3 | Necks, pods and spun parts read flat | `NECK_T` 2.2 with `NECK_BEVEL` 1.4, `POD_BEVEL` 1.6 with the necks' grain, `GRAIN_SOFT` (70, 22, 0.25, 1.2) | plate | recipe edited; plate not rendered |
| 4 | Windows read grey under painted black | `WINDOW_ROUGH` 0.12 (piano black); then lower `WINDOW_SMOKE` (0.95 in mod.rs) to about 0.4 against the new plate | plate, then code | recipe edited; smoke waits for the plate |
| 5 | Limiter red washes to salmon; build-up lamps pink and mint | Band's hot middle keeps its hue (no ink lerp); lamp body unlifted, small hot core (`lamp_stops`) | code | coded; probe the hue on the v17 render |
| 6 | Label grammar differs between the two pods | "RPM" inline after the rpm digits, as the speed's unit | code (board markup on 02) | coded |
| 7 | Hex-nut look of the gear surround (D16) | Base glow or key share on the gear surround | board first, then code | not started |
| 8 | Stray contour fragments round the gear | Still-zone ease spans a wavelength (`still_w` to 2× clamp) | code | coded |
| 9 | The "3" crowds a lamp (D12) | Move or leave out the scale numeral under the lamp | board first, then code | not started |
| 10 | Lamp release tail shows one dimmed frame (U6) | House `ShiftLights` behaviour: reported as request 15 | record | done (request 15) |
| 11 | Band head at 2.9:1 | Re-measure on v17 with `glance --zone band`; raise the head if still under 3:1 | code | not measured |
| 12 | Dish flicker on the strobe (DGM7) | Try widening `RING_SOFT_DEG` (0.6); re-run `flash` 0-59 and 30-41 | code | not started |
| 13 | Silhouette echo of a sibling (D18) | Reported in part: the dish, crown and necks are this dash's own | record | to write in the closing review |

### Resume here
1. Render the v17 plate (`etch/forge.sh` equivalent: `asset-forge --masters faraday_mandala build --set faraday_mandala`, local lane, about 30 min), look at it 1:1, then Tools · Asset check (A1–A10) for the new masters.
2. Gaps 7 and 9 on the board first (notes board and red markup), then code; gap 4's smoke; gap 12.
3. Build preview-export, render v17, measure: glance (all 4 states), band hue probe, 1:1 crops of necks, pods, windows and opal, flash 0-59 and 30-41, static, stretch, cvd, upshift frames.
4. Then items 5 to 7 below.



The panel and its checker are in `HANDOVER.md`, `## Review panel (v16d ...)`; their full findings are in `D:\FH6\dashes\faraday_mandala\review\close_v16\panel16d_findings.md`.

1. Board first: v17 notes on the notes board, red markup on the v16 boards 02 and 03, exports in `D:\FH6\dashes\faraday_mandala\boards\v16_*.png`. Done: yes.
2. Code (gaps 1, 5, 6, 8; S1, S14 where applicable): the lamp body is saturated, with a small hot core. Build-up lamps are held just under the shift colour's luminance (RL11), and the digits step down to 0.5 while a lamp is lit. The band keeps its hue. "RPM" sits inline. The still ease spans a wavelength. Only the OSD setting's cylinder count is printed. Tests: 46 passed, 1 ignored. Clippy is clean. Done: yes.
3. Plate (gaps 2, 3, 4): bevelled necks (2.2 px thick, 1.4 bevel) and pods (1.6 bevel, with the necks' grain), piano-black windows at roughness 0.12, opal base 0.026 with a stronger etch, and the grain softbox at size 0.25 and power 1.2. Then the 1:1 look and Tools · Asset check. Done: no (cancelled from the local queue when parked).
4. Render v17, then measure: glance (lamps against speed), probe of the band hue, the 1:1 crops of the necks, pods, windows and opal, flash over 0 to 59, and static. Set `WINDOW_SMOKE` from the new window. Done: no.
5. Goldens on WSL lavapipe (write, check twice, byte-identical), with the log saved under `review/close17/` and quoted. dash_gates. A full workspace gate with `--no-fail-fast` and its log saved. Done: no.
6. Live bench at the final head, with the binary built at that head and the head written into the log. Done: no.
7. Closing review v17 (frozen expectations first) and one cold reviewer, with the raw text saved. The panel again, then the checker, then the rule-16 merge. Done: no.

Record items fixed in this round: RESEARCH departures 22 to 24, §1's reading, the domain-wall claim, the superseded flip and §11 lines, byte 228, the verbatim support for B2 and L1, and RESEARCH.md:192. Also fixed:
- `optics.md`: the TeX, the design-model label and S36.
- The handover: Changes from the real display, Shared places touched (`f21e5cbb`), requests 2, 5, 6 and 13 to 15, the siblings' note, and the label on the v13 Review findings.
- The README and SKILLS board ids.
- The ledger: the upscaler licence, and that the refiner ran.
- The recipe's module docs.

Reported, not changed:
- U6: the house `ShiftLights` release (request 15).
- U10: the hood picker (request 14).
- S15: the resume guard (request 9).
- S16/T7: the recipe's hero overrides (request 11).
- KPR7: the unused prebuild files (request 4).
- D18: the silhouette, in part. The dish, crown and necks are this dash's own.
- S18: `figure_zone` takes the host's layout view by design.
- S17: the prompt's "seamless tileable" is dropped at the next etch regeneration (changing it now would regenerate the asset).
