# FaradayMandala: task

Rule: from 2026-12-01 the dash's own thread (`Build FaradayMandala dash`) keeps this file current; each item has a "Done:" line that is yes or no.

## Panel head (v24), started 2026-12-22 05:48 UTC on the Project Lead's PANEL GO
1. Merge `origin/main` and `check.yml`; the Windows gate on `6da2adaa` (GitHub run 51012980962, green). Done: yes.
2. A real `preview-export` build of `6da2adaa`, the render, and the picture comparison with v22d; HANDOVER `## Render evidence corrected`. Done: yes.
3. GF5 (the RL13 note: the limiter look holds 0.5 s through a bounce). Ruled in before the panel, 2026-12-22. Merge `claude/limiter-hold` (`bc665558`, then `e4412b4b`), code and tests (`5884cee2`), the `--bounce` review sequence. Done: yes.
4. GitHub's checks on the final head. Done: yes for `e4412b4b` (run 51031294664, all five jobs green); again if the head moves.
5. Render that head; compare with the `6da2adaa` pictures; the full measurement log; a flash audit over a bounce; the brand zone at 1:1. Done: yes on `e4412b4b` (HANDOVER, "Limiter hold (v24)").
6. v25: the five-digit rpm left its window on a car that revs past 10,000. Board r12, code and tests (`90e256ad`), then the merge of the branch ahead (`6690997c`). Done: yes. GitHub's checks on it, all picture sets again and their comparison with v24: running (`chain43.sh`).
7. Goldens twice on WSL lavapipe, and one bench pair, on the final head. Done: no.
8. READY FOR GATE, then the panel (Orchestrator · Abstract runs it). Done: no.
9. The coordinator's place in `MERGE-ORDER.md` (PR 178, PR 183 and PR 200 go first), the rule 16 merge, MERGED. Done: no.

## Car-aware revs adoption (v23), started 2026-12-16 13:41 UTC on the Coordinator's message (TJX: "make revs normal on all cars")
1. Merge `origin/main` (`702f7df8`, car-aware revs `8cf4f0a3` and the adoption `08a41d8d`). Done: yes.
2. Key the arc, ticks, numerals and redline on `limiter_rpm`; no stage mark under `no_shift_cue`; limiter hold, cut and strobe on `on_limiter`; three tests (`eb239314`). Done: yes.
3. Render and measure: void, the v22d exe drew the pictures; redone on `6da2adaa` (see above). Goldens on WSL lavapipe byte-identical; ValkyrieLmp1 passes alone. Workspace gate green. Done: yes.
4. HANDOVER `## Car-aware revs adopted`, RL15 and RL17 updated, board r11 note; READY FOR GATE. Done: yes.

## Gate round 11 (v22c to v22e, plate v22b), started 2026-12-16 10:45 UTC on Orchestrator · Abstract's GATE NO on `b4e2c496`
1. GF1 (RL5): the metal's wavenumber holds while the shift is held, so nothing in the metal flashes under the held shift (`e9fa613b`; held 12–41: 0 px). Done: yes.
2. GF2: the amber stage mark under `TICK_LUMA` (`e9fa613b`). Plate v22b rolls the chrome lip's highlights off under 0.17 (`2dd67095`), and passed Tools · Asset check Check 7. `static` over the four states now marks no area over the cap. Done: yes.
3. GF4: the build-up middle 1.8 and the shift middle 0.66 (`2dd67095`); 04 bandTop 3.0:1; every zone in every state is quoted in HANDOVER. Done: yes.
4. GF3: the dimmed share. The rerun confirmed it, and so did the same-pacing control. Fixed in v22e (`1a07ab67`): a flat, unlit metal is drawn as a black fill, the goldens are unchanged (the picture comparison was void; redone on `6da2adaa`: 150 of 161 byte-identical, 11 idle pictures one level of 255 apart in one or two pixels), and the shares are −0.060, −0.117 and −0.050 ms. Done: yes.
5. Board r11 notes for GF1, GF2 and GF4 under the board (Penpot text `d58ddb16…`, with its v22d amendment). Goldens at `2dd67095` (`19221995`), which v22e leaves byte-identical. Workspace gate green on v22e (`wsgate33.log`). Done: yes.
6. HANDOVER `## Gate round 11 fixes`, the RL18 line corrected, `## Live bench` and `## Assets and masters` updated; READY FOR GATE. Done: yes.

## Round 11 (board r11, plate v22, code v22), started 2026-12-16 08:20 UTC on Orchestrator · Abstract's ROUND 11 GO

The order: Lead · Design's lamp-row ruling A (`D:\FH6\dashes\faraday_mandala\review\close21\LEAD-DESIGN-RULINGS.md`): the lamps go; the shift colour on the dish's own ring, white-hot at the cut; the limiter is the metal's cut (the flat mirror, as built); any strobe is a rim segment of at most 42 px at the limiter end, white-hot on, dark off, no saturated red. Then a limiter hold of at least 21 frames (the held sequence, frames 45 to 71), the checklist re-walk and READY FOR GATE with every number pointing at its log. TJX's own words so far: "Isn't the Rev counter the animation ?"; no other answer from TJX in this chat.

1. Board r11 (`516d8991-3899-8088-8009-1aba0f0597de`, export `D:\FH6\dashes\faraday_mandala\boards\r11_board.png`): rest, build-up, shift, limiter on and off. P1 posted, R0 row to Orchestrator · Abstract 08:05. Done: yes.
2. Plate v22 (`945a3550`): the crown, lenses and bezels removed from the recipe; static p95 0.040 / 0.048 / 0.046, max 0.342. P4 posted; Asset check row 08:32. Done: yes; Asset check PASS (`faraday_mandala.md` Check 6: crown, lenses and bezels cleanly removed, max 0.342, static max 0.234).
3. Code v22: the lamps, the fallback's crown and their tests removed; `band_light` (build-up held under the shift colour's light, shift at the full shift colour, limiter white-hot), `draw_strobe` (the band's last 9 degrees at the limiter end, white, no glow), new tests for the strobe's size and colour and for RL11. Done: no (building).
4. Render and measure (glance on the states and held frames, flash on held frames 45 to 71, motion, static, stretch, cvd), P6 post. Done: yes. v22 (`c610483d`) flashed in the held shift (22,841 px² over a 10-degree field, `review\r11\rm24.log`); v22b (`e06a7480`) put back the ring's 0.7 and 0.40 steps: held 12 to 41 18,030 px², yes; held 45 to 71 only the strobe (617 px, 10 Hz, 27 px, no red); the one-second count on held 12 to 71 yes (`rm24b.log`, `flash_held1271.log`, `held_shift_split.log`). P6 posted (`p6b_v22b_rl4.png`).
5. Goldens on WSL lavapipe twice, workspace gate, dash_gates, live bench. Goldens done (`36a8ee72`: written at `e06a7480`, checked twice with 0 actual files, rewritten byte-identical; the all-dash run fails only ValkyrieLmp1, as on main; `goldens24.log`). The workspace test was red on `36a8ee72` (the recipe test still counted the crown: 13 parts, not 14; `wstest24_red.log`), fixed in `74266e44`; fmt, check, clippy and dash_gates (14 passed) were green. The gate ran again on `74266e44`: green (`wsgate25.log`, `wstest25.log`). Live bench at `74266e44`: shares 0.098 ms driving and 0.160 ms parked; 0.365 ms on dimmed frames alone on a busy host, reported (`live_bench_*.md`). Done: yes.
6. Checklist re-walk in HANDOVER (`## Closing review (round 11 …)`), the f58ac408 checker items answered, READY FOR GATE. Done: yes.

## Round 10 (plate v19, code v20), started 2026-12-15 17:40 UTC after REVIEW PANEL NOT READY on `f58ac408`

The Project Lead's order (12-15 18:10): plates only overnight, no panel or gate until TJX is back; a new ETA once the plates pass Tools · Asset check. Board: Penpot page `07 · FaradayMandala`, round-10 notes.

Done (in the working tree, measured on the v20d renders; logs in `D:\FH6\dashes\faraday_mandala\review\close20\`):
1. Plate v19 (G13–G18, G33): the hero sky moved off the mirror direction, so flat gloss no longer mirrors grey; windows are AR black glass (spec 0.06, no coat) with fixed strips, so every key carries a band (rest windows #0D0D0F to #2E2E30, spread 0.04–0.05 rest and swing, `probe20d.log`); flat smoked lenses (h 1.2); lighter cool opal, SSS 0.9, coat 0.6; new etch (sandblasted opal, seed 73527, colour SD 0.35); the neck joint is an arc on the channel wall; lip strip 0.016. Static p95 0.098 / 0.110 / 0.105 on the three masters. Filed with Asset check (INBOX 12-15 18:40): open.
2. Code paint-overs gone: no window smoke, no lens smoke, no unlit glint, no painted milk; channel smoke 0.25.
3. Dish (G11, G12): a broad key (GGX 0.14, 42°, share 0.16) shades key-facing flanks and leaves flat metal black; a meniscus crescent at the rim on the key side (0.17) carries the G-driven specular at idle; a quarter of the twelve-fold set under the hexagons (QUASI) breaks the perfect lattice; ring radiance 0.6.
4. Limiter (G2, RL4): the cut flattens the metal to a black mirror, held 0.4 s past the last limiter frame; shift and limiter stills now differ.
5. Slew (G3, G4): crest rate 4 Hz, no snap at the shift point, half rate under reduced flash. Departures 25–28 in RESEARCH §6; spec line and the family spec (G36) updated.
6. G23 (entry in the gear test; still zone R 94), G24 (the user's cylinder count wins), G25 (fallback under the static cap, no-assets static p95 0.149), G26 (stale module docs), G52 (recipe comments).
7. Measured on v20d: glance gear, speed, rpm yes in all states; labels 3.0–3.1:1 (Update 11 ruling 1, 2.5:1); static p95 0.194 and static seq area 3 0.194 (the lip; G1); flash 30–41 yes; flash 0–59 area and count yes, strip height no (115 px: the band head and contour pixels during the pulls, reported); motion spikes at 10, 27, 56 are N→3, the shift point and a lamp stage; GPU 0.236–0.343 ms per state, parked dimmed 0.273, sequence p50 0.265 (`render20d.log`).

To do, in order, once Asset check passes:
8. Goldens on WSL lavapipe (twice, byte-identical), workspace gate, live bench, all teed to logs.
9. Re-walk lines 1–44 and V1–V26; the cold reviewer and blind read once on the final build.
10. HANDOVER: `## Review panel` from PANEL.md and panel_r2 (six seats and the checker), each finding fixed or reported; G5–G9, G57, G58 records.
11. READY FOR GATE to Orchestrator · Abstract only when the Project Lead lifts the hold (TJX back); a new panel follows.

**Verification run on the final head `79272e39` (12-15 18:32 UTC, the Project Lead's "run it once"; logs in `D:\FH6\dashes\faraday_mandala\review\close21\`):**
- Done: plate v19b PASS (Asset check Check 5). Render (`render_measure21.log`): GPU 0.237 / 0.259 / 0.257 / 0.342 ms per state, parked dimmed 0.273 ms, sequence p50 0.265, p99 0.272; glance gear, speed and rpm yes in all four states, labels 3.0–3.1:1; static p95 0.194, yes; stretch 0 px; flash 30–41 yes; flash 0–59 area and count yes, strip height no (115 px); motion idle still, 0 stalls, spikes at 10, 27, 56 (N→3, the shift point, a lamp stage; `motion21.log`); no-assets static p95 0.149. Cold reviewer and blind read once (seed 2115, `close21\\blind2115\\`): gear 8/8, speed 8/8, lights 8/8, rpm zone 7/8 (glance_02, 76%, read high: the reader took the limiter as about 8,000 from the scale).
- **Failed, stopped here (no retry, as the Project Lead asked): the limiter cut kills the pull after the upshift.** `cut` holds the metal flat 0.4 s (`CUT_HOLD_S`) past the last limiter frame and nothing clears it on the gear change, so frames 42–65 (the whole pull in 4th) draw a flat black mirror: the pattern does not climb with the revs after a limiter shift (signature; cold reviewer: "the ring is plain black in glance_02 to 06 and 08"; `blind2115\\lamps_49_54_59_30.png`). Fix for the morning: clear `cut` on a gear change (the upshift ends the limiter), with a test that the pull in 4th stands within GROW_S of the shift; board note first; then re-render, re-measure, goldens (states unaffected, re-check), workspace gate and bench on the new head.
- Cold reviewer findings to answer in the morning: (a) the lamp row reads as "a separate row of dots on its own arc, two rev indications" (the rev-limiter law: route to Lead · Design); (b) the dish ring "repeats like a tiled sticker or bubble wrap" next to the gear at cruise, and the limiter frame's red C-shapes read as noise; (c) thin pill digits beside the heavy gear; (d) the dumbbell silhouette (as G35, TV6); (e) no "7" (departure 20); (f) small grey scale numerals (Update 11 ruling 1); (g) dark hardware at glance size; (h) recognition "don't know"; references different both ways (R1–R3, as at v18e).
- Not run (they follow the fix): workspace gate, live bench, READY FOR GATE.

**Fix pass on `a8137658` (12-15 21:40 UTC, the Project Lead's "Go ... finish verification once, no retries beyond this one pass"):**
- Done: board note on the notes board (v21 lines). Code `a8137658`: a gear change cleared the cut; test passed (`build21.log`). Lamp-row finding posted as a row in `mail\lead-design.md` with TJX's words in the dash thread: "Isn't the Rev counter the animation ?"
- Render and measure on `a8137658` (`render_measure22.log`, `mockups/FaradayMandala/review/v22/`): every number as on `79272e39` (GPU 0.237 / 0.260 / 0.257 / 0.342 ms, parked dimmed 0.274 ms, sequence p50 0.265, p99 0.272; glance yes in all states; static p95 0.194; flash 30–41 yes; motion 0 stalls).
- **Failed, stopped here (no retry): the fix did not reach the sequence.** The review sequence changes gear on a limiter frame (frame 42: 4th at 8,600 rpm, 99%), so the same frame's limiter branch re-armed the 0.4 s hold and frames 43–66 stayed flat (`sequence/frame_50.png`: a black dish at 6,691 rpm). The unit test shifted at 6,600 rpm, off the limiter, so it passed.
- Corrected in the working tree after the failure (no render): the hold belongs to the gear the limiter was hit in (`cut_gear`): off the limiter in any other gear it ends at once; the same-gear bounce still holds. The test now copies the sequence (shift frame at 8,600, then 7,510 and 6,420; not run against `a8137658`'s logic). Build, 52 tests and clippy: yes (`build21b.log`).
- Not run (they follow a go for one more render): render and measure on the corrected head, goldens twice, workspace gate, live bench, READY FOR GATE.

**Second pass on `7bc2f6b4` (12-15 21:45 UTC, the Project Lead's "one more pass ... no third pass"; logs in `D:\FH6\dashes\faraday_mandala\review\close21\`):**
- Render and measure (`render_measure23.log`, `mockups/FaradayMandala/review/v23/`): GPU per state 0.237–0.342 ms, parked dimmed 0.273 ms, sequence p50 0.268, p99 0.273; no-assets sequence p50 0.231; glance, static (p95 0.194), stretch and flash 30–41 yes as before; flash 0–59 area yes (worst field 10,949 of 21,526 px², up from 6,824 because the pull in 4th now moves), count yes, strip height no (115 px, reported as before); motion idle still, 0 stalls, the pull in 4th changes 2.3–2.8% a frame (0.1–0.7% on `a8137658`).
- **The fix, checked at 1:1 (frames 44, 50 and 59 full crops; sheet `pull4_7bc2f6b4.png` for 41–59):** 41 (limiter) and 42 (the shift frame, still on the limiter at 8,600 rpm) flat; 43–45 the waves regrow from the rim; 46–59 the pattern stands in 4th through 6,434–7,350 rpm. The sequence ends at frame 59, so 60–66 are not drawn. Over this pull (6,434 to 7,350 rpm) the cells shrink only a little, as the maths gives: about 8% in wavelength (λ ∝ f^-2/3 in the capillary range).
- Goldens on WSL lavapipe (`goldens23.log`): written, checked twice with 0 `.actual` files, rewritten byte-identical; the FaradayMandala goldens did not change (the four states never pass the upshift). The all-dash check fails only ValkyrieLmp1, as on `main` (its `.actual` files moved to `valkyrie_actual23\`).
- Workspace gate (`wsgate23.log`, `wstest23.log`): fmt, check, clippy `-D warnings` and `cargo test --workspace --no-fail-fast` exit 0 (50 suites ok); dash_gates 14 passed.
- Live bench (`bench23\`): CPU per frame p50 0.659 ms with the dash, 0.616 ms with the scaffold (share 0.043 ms); parked 0.653 against 0.587 (share 0.066 ms); packet to present p99 2.653 ms. The app's CPU p99 is 1.065 ms with the dash and 0.974 ms with the scaffold (the host's total over 1 ms at p99 tonight; the dash's share is under 0.3 ms).
- READY FOR GATE posted as a row in `mail\orch-abstract.md` (no message, no panel); the closing review section of HANDOVER and the panel follow when TJX is back.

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

## Where it stands (2026-12-22 12:20 UTC)
Code head `6690997c`: v25 on top of the branch that merges ahead (`7bd1ee4c`). Both GATE YES of 2026-12-16 were withdrawn on 2026-12-22. The next step is the first open item under "Panel head (v24)". The scripts of the last round are `chain42c.sh` (v24: renders, measurements, bench) and `chain43.sh` (v25: build, every picture set, comparison with v24); they and their logs are in `D:\FH6\dashes\faraday_mandala\review\r13\`; the pictures of `6da2adaa`, the baseline, are in `review\r13\baseline_6da2adaa\`.
