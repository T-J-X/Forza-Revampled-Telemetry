# Board R5: where it stands (2026-12-22, 23:05 UTC)

**v11 passed its R0** (Lead · Design, 21:55 UTC; `review_lead-design\FINDINGS.md`). Penpot page 07 shows it.
**v14 is the newest (2026-12-22 23:05 UTC), with Lead . Design's four points of 22:19:** mph by default (`units=eu` for km/h, x100 kPa and kW), the boost pod in psi and the power pod in x100 hp; doubled faces for a strong car (`big: 1`, states 08 and 09; the vacuum half of the boost face never doubles); the pods' needles 5 px (2.1 to 2.2:1), the rev needle 5 to 8 px with a lighter core (3.1:1 at the tip, 3.5:1 in the middle, zones in `check_all.sh`); the red zone at 0.4 past the limiter; gear 10 in a wider box that grows to the left; the first word of the wordmark for BAC, Hennessey, Radical and Apollo; TJX's own pearl logo in the zone (`logo=<key>` draws a maker's). `logos14\`, `opt14\`. The housing is still the painted one: Blender's takes its place after look test 1.
**v13:** the red zone runs to the end tick at 8,500, lit grooves 0.48, the standard Z's white ring with a blue flare (`lamp=blue`), the ring burns red at the shift in every light. Options in `opt13\`, logo test in `logos13\`. Not in Penpot yet.

What each file does:
- `zn_hw_r5.py OUT.png [black|white]`: paints the housing with the pods, 40 s; the black run also writes `glass.png` and `spill_*.png` (the ring's light on the metal, live in the game). `zn_scr_r5.py`: `ring.png`, `flare.png`.
- `zn_board_r5.mjs OUTDIR [needle= face= lamp= logo= zone=both|brand|name] [zones=1]`: the seven states as SVG and HTML; `render.py OUTDIR [state ...] [key=value ...]` draws them with Chrome.
- `rerun.sh V OPT CHECKDIR`: render, checks, measures, options, sheets, 2 min. `full_run.sh` paints first, 3 min. `logos.sh OUTDIR`: logos of every shape.
- `rl_light.py V`: light of the rev parts and the cue at the gear (RL18, RL20), part of `rerun.sh`. `review_set.py V OPT LOGOS`: `states.png`, `logos.png` and the short texts for a review.
- Checks: `check_all.sh`, `measure_r5.py` (18 sizes, photo against board), `pods_vs_photo.py` (light), `gaps.py` (neighbours, 10 px), `options.sh`, `sheets.py`.
- For Penpot: `zones=1`, then `pen_layers.py`, `pen_pictures.py`, then `serve.mjs` (127.0.0.1 only; stop it afterwards) hands the files to the tab.

For v14, from the findings: mph, doubled pod figures for strong cars, a far blacker housing (walls under 0.005, one bright line), short marks for very long names. Then Penpot.

Found on ref_15 and ref_19: the rev scale is not even. 0 at 126 deg, 2,000 at 180, 7,000 at noon: 27 deg per 1,000, then 36. The kit's `DialMode::Track` does not fit.

Older rounds: v1 to v4 without housing, v5 to v8 with it, v9 with 10 px over the row, v10 with air round the small gauges, v11 with logo and name in their ruled places.
