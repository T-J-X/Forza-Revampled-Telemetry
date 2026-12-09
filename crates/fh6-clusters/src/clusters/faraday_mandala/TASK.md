# FaradayMandala: task

Rule: from 2026-12-01 the dash's own thread (`Build FaradayMandala dash`) keeps this file current; each item has a "Done:" line that is yes or no.

## Fix round 7 (v17): the confirmed findings of the v16d panel (2026-12-09, target MERGED tonight)

The panel and its checker are in `HANDOVER.md`, `## Review panel (v16d ...)`; their full findings are in `D:\FH6\dashes\faraday_mandala\review\close_v16\panel16d_findings.md`.

1. Board first: v17 notes on the notes board, red markup on the v16 boards 02 and 03, exports in `D:\FH6\dashes\faraday_mandala\boards\v16_*.png`. Done: yes.
2. Code (look items 1, 5, 6, 8; S1, S14 where applicable): the lamp body is saturated, with a small hot core. Build-up lamps are held just under the shift colour's luminance (RL11), and the digits step down to 0.5 while a lamp is lit. The band keeps its hue. "RPM" sits inline. The still ease spans a wavelength. Only the OSD setting's cylinder count is printed. Tests: 46 passed, 1 ignored. Clippy is clean. Done: yes.
3. Plate (look items 2, 3, 4): bevelled necks (2.2 px thick, 1.4 bevel) and pods (1.6 bevel, with the necks' grain), piano-black windows at roughness 0.12, opal base 0.026 with a stronger etch, and the grain softbox at size 0.25 and power 1.2. Then the 1:1 look and Tools · Asset check. Done: no (queued on the local lane).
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
