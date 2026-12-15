# FaradayMandala: task

Rule: from 2026-12-01 the dash's own thread (`Build FaradayMandala dash`) keeps this file current; each item has a "Done:" line that is yes or no.

## Gate round 1 (v19), started 2026-12-15 16:02 UTC after Orchestrator · Abstract's GATE NO on `9556b168`

The gate log is `D:\FH6\orchestrators\orch-abstract\reviews\faraday_mandala.md`. It found six items to fix before the panel (R2 to R8); DGM14 is accepted as reported (host request 9). Each fix and its measurement is in `HANDOVER.md`, `## Gate round 1 fixes (v19 …)`.

1. Line 30: the v18d and v18e notes, and the round-9 plan, on the Penpot notes board (16:25 UTC). Done: yes.
2. V-2: the opal reads as milky glass, with the band head at 3:1 or more (`899b95d0`). Done: yes.
3. OOP9: the parked and dimmed GPU time from preview-export: 0.275 ms (`899b95d0`). Done: yes.
4. DGM2: the static labels at 2.5:1 or more, with the static level at 0.20 or less (`899b95d0`, `eb0fbee2`). Done: yes.
5. DGM7: the faster-than-3 Hz area within the limit (`899b95d0`, `c3fe4ad1`). Done: yes. The strip-height line over frames 0 to 59 stays no and is reported.
6. RL16: renders at 4,500 and 12,000 rpm limiters. Done: yes. RL17 is NOT ASSESSED: no top-gear or EV flag in `Signals`.
7. Goldens on WSL lavapipe at `eb0fbee2` (`59837a9a`), the workspace gate (fmt fixed in `3225a5a1`) and the live bench (shares 0.039, 0.100 and 0.139 ms). Done: yes.
8. READY FOR GATE to Orchestrator · Abstract (R2, R3, R4, R5, R7 and R8), then the six-lead re-panel it runs, then the rule-16 merge. Done: no.

## Fix round 8 (v18), started 2026-12-10 05:38 UTC after the v17g panel held the merge

The v17g panel's confirmed findings are in `HANDOVER.md`, `## Fifth closing panel (v17g …)`. The Project Lead, 06:00 UTC: weekly usage ends about 10:00 UTC, so the plates start after the 12-15 13:00 UTC reset. The shared `ShiftLights` fix goes to `main` on its own branch first (`claude/shiftlights-release-zero`, draft PR #131).

Visible gaps (they hold the merge; they need new plates):
- V-1 The unlit lamp caps read as ball bearings (#343434). The lit caps lose their highlight.
- V-2 The opal can't be named at full frame, and the etch doesn't show under the lit band.
- V-3 The right window is flat (#282829 on the plate, #0A0A0B in the render).
- V-4 The chrome lip's upper-left catch line is a static area of 967 px, p95 0.238, over the 0.2 cap.
- V-5 Hex-nut cells. Frame 14's glint matrix reaches 1.0.
- V-6 Fragments and a closed ring at the still zone's edge (frames 02, 12 and 14).

Code findings (7–13): the `ShiftLights` release; the 120 rpm shift hysteresis; the rpm digits at 30 Hz on the held shift; the speed dimmer than the rpm under the lamps; labels at 2.0–2.3:1 and a lit lamp at 2.8:1 in a tight box; flash 0–59; the missing "7" and the silhouette echo.

Record findings: the cylinders are unverified; `RingLight` has no source; the review_panel_gate read the v16d panel (old headings now retitled); S3, S4, S5 and S14; R-V14 to R-V16, R6 to R9 and the D-L31 board ids; the cold reviewer saw v17e; render_head.txt names a commit older than the code; the 01 GPU 0.215 ms; line 39 against V1; `opal_patch_00002_`; the ledger's 0.137 against 0.138; "as on main"; RL10's frame 42; the golden log has no head line.

1. Board first: round-8 notes on the Penpot notes board (lamps, windows, lip, opal, release, hysteresis, rpm hold, readout order, still zone). Done: yes.
2. Code (`35b2f7ec`): `ShiftLights` release lands on 0 (shared; U1) with an optional zero release, used by this dash (U3); `update_split` with the tokens' 120 rpm hysteresis (U2); rpm hold 100 (Q3); speed over rpm while the lamps are lit (D7, U4); a key glint on lit lenses (D5); the still-zone ease up to 3× its width (R4, S15); reduced flash latched per flip (S3); OSD-close comments corrected. Tests: common 5, dash 50 passed. Clippy clean. Done: yes.
3. Plate v18 (`a496722c`): BACK from Tools · Asset check on the lenses (a crossed X). Plate v18b (`37839364`: lens coat 0.25, height 3.2): PASS for the whole plate (Check 3, 2026-12-15). Code v18b–v18e: smoked lens interiors with one glint (`c560992e`, `3b62e98d`), the still-zone veil (`7afc9ba8`, V-6), the key light off (`0c406184`, V-5). V-2 (the opal) is reported. Done: yes.
4. Render v18e at the committed head `0c406184` and measure (`mockups/FaradayMandala/review/v18e/`). Done: yes.
5. A cold reviewer on the final build (packet 1816) and `## Closing review (v18e …)` in the handover, with the record items fixed or reported. Done: yes.
6. A new six-lead panel and checker, run by Orchestrator · Abstract after it gates R1–R12 (READY FOR GATE posted to `D:\FH6\orchestrators\mail\orch-abstract.md`). Done: no.
7. Merge `origin/main` (`b8008173`), goldens on WSL lavapipe with the head printed, the full gate with `--no-fail-fast`, dash_gates and the live bench at the final code. Then, after the panel, the rule-16 push. Done: no.

## Fix round 7 (v17), resumed 2026-12-10 03:20 UTC on TJX's override ("Yes, use it. Use everything you can right now.")

The round was parked by the Project Lead at 2026-12-09 19:00 UTC. TJX's override resumed it at 03:20 UTC on 12-10. Each of the 13 gaps of the v16d panel, with its fix and measurement, is in `HANDOVER.md`, `## Fix round 7 (v17)`. In short:
- Closed: gaps 1–6, 8, 9 and 11.
- Gap 7 (D16) in part: the glint matrix and the bolt heads are gone; the hex outline is the research's 5° facet, reported.
- Gap 12 (DGM7) reported: the WCAG count is yes; the faster-than-3 Hz area check is no, from the dish's moving contours.
- Gaps 10 and 13 reported.

1. Board first: v17 notes on the notes board, red markup on the v16 boards 02, 03 and 04. The key-light cut (v17f/g) went onto the notes after the code, and the note says so. Done: yes.
2. Code: gaps 1, 5, 6, 8, 9 and 11, and the key cut for gap 7 (`fa01a9a6`). Tests 47 passed, 1 ignored. Clippy clean. Done: yes.
3. Plate v17: bevelled necks and pods, piano-black windows, lighter opal (`6ba3ebcb`). Tools · Asset check: PASS (Check 1, 2026-12-10). Done: yes.
4. Render v17g and measure: glance, band hue, crops, flash 0–59 and 30–41, static, stretch, cvd and the gear change (`mockups/FaradayMandala/review/v17/`). Done: yes.
5. Merge `origin/main` (`979b2515`). Goldens on WSL lavapipe: written, checked twice, rewritten byte-identical (`0a9b0114`; log at `D:\FH6\dashes\faraday_mandala\review\close17\goldens17.log`). The full workspace gate with `--no-fail-fast`, and dash_gates. Done: goldens yes; the gate passed (`wsgate17.log`).
6. Live bench at the final head, with the binary built at that head (`08dc7eda`). Done: yes.
7. Closing review v17g, with the cold reviewer's raw text saved (`review\close17\cold_reviewer_1710.md`). Then the six-lead panel and the checker (held the merge; fix round 8). Done: yes.

Reported, not changed (unchanged from v16d):
- U6: the house `ShiftLights` release (request 15).
- U10: the hood picker (request 14).
- S15: the resume guard (request 9).
- S16/T7: the recipe's hero overrides (request 11).
- KPR7: the unused prebuild files (request 4).
- D18: the silhouette, in part.
- S18: `figure_zone` takes the host's layout view by design.
- S17: the prompt's "seamless tileable" is dropped at the next etch regeneration.
- The cold reviewer's "ball bearing" read of the unlit lamps: a plate look to take to Tools · Blender with the next plate.
