# LfaV10Nurburgring: task

## Now

- Stage: board
- On `main` the code is still the scaffold. The branch (`737a6434`, 2026-12-22 09:12 UTC, draft PR 152) holds the board's records, sections 11 and 12 of RESEARCH.md (the real meter measured on the photos, and the housing), the recipe with the measured ring, and the logic with its tests: `scale.rs`, `revs.rs`, `motion.rs`, `readouts.rs`, and since 09:12 the choice of face (SPORT or AUTO). Nothing draws yet. Tests and release tools build on GitHub (`gh-check.sh`), not in the PC's build line.
- Board v3.3 passed R0 with orch-supercar and with Lead · Design on 2026-12-16 (11:38 UTC).
- Board v4 redraws both faces, the ring and the side gauges to those measurements. Its drawn display is finished in all 25 states, and so is the compact layout (posted 07:48 UTC: gear 15:1, speed 12:1 in the GT-R). Newest post: 09:54 UTC, `real_vs_board_photo_fixes.png`: SPORT and AUTO beside the photos, with the ring's marks lit white at rest. It is not filed.
- The ring waits for look test 3, in line for the card. Look test 2 had the right form (steps, crest, lugs with pipes) and was refused for its finish: metal too warm, steps too dark, grain that breaks the inner bevel into lines, a hard black outline round the lugs.
- The plates of 2026-12-16 are refused and archived: the ring is a flat washer, and the paper shows a wristwatch.
- Needs: the 3070, Penpot, a build slot, WSL goldens, a panel seat.
- These pages were rewritten on 2026-12-21 from `533f14de`. The old ones are in `D:\FH6\dashes\lfa_v10_nurburgring\archive\pages_2026-12-21\`.

## Next action

Run ring look test 3 on the local lane through `gpu-lock`: neutral metal, six steps at 0.10 to 0.17, no turning lines on the inner bevel, no outline round the lugs. Put it over the states with `compose_v4.py` and hold it beside `ref_13` and `ref_15` at one ring size, by the five lines of "You send it back when" in [AGENTS.md](AGENTS.md). Fix what fails together with the list of item 1, then file v4, cockpit and compact, once. The ring is a picture for the board here; the plate comes after the board has passed.

## Left, in order

### 1. Board v4: everything the eye can settle, in one round
Lane: the 3070, Penpot, a review
The rev limiter stays as on v3.3, but with a steady gear (general rule D of 2026-12-22). Drawn already: the long needle, black numerals in the bath, dots at 100 rpm, the full red sector, the car's own side gauges, the logo zone, the trip and race pages, Dim and Dark, the compact layout. Still to put on it:
- the ring of look test 3: six steps, lugs 10.8 px wide, the pipes lit in the real pattern, the face's light in the barrel;
- that ring at the levels it will ship with, a base of 0.30 and highlights of 0.75, and in the request the photo behind each bright part (general rule A);
- 9 and 10 in Dark, which vanished on the lit red at 07:32: read them again on the newest states;
- the needle 9, 12 and 3 px wide at the gear, the disc's edge and the tip (v4: 4.6, 9.2, 1.4);
- "x1000 RPM" in SPORT too: v4 prints r/min beside MPH;
- a frame of a 7,050 rpm car for the scale question, one of the menu in the maker's order, and the logo zone with a square badge and with the name TJX.
Done when: orch-supercar and then Lead · Design pass it in one request, the open questions below are answered, and glance, static and flash are measured again on the 540 px ring.
- Done: no

### 2. The plates, in one run
Lane: a build slot, the 3070, a review
The recipe has the measured form already: give it the metal and lights of look test 3. Render its three keys, the lamp plate and the screen-light plate in one session, with the ComfyUI plate that the last open question settles, and file them in one row. Post P3 and P4. Commit only the dash's own folder and recipe: the worktree also holds changed shared ledgers that stay uncommitted.
Done when: all three keys measure what R0 passed (0.30 and 0.75, or 0.20 and 0.35 without that yes), Tools · Asset check passes every plate, and then Lead · Design passes them at 1:1.
- Done: no

### 3. Time the real motions
Lane: research
Find an owner's video at 30 fps or better: the slide (the code has 0.9 s, chosen), the start-up, AUTO to SPORT. Find the NORMAL and WET faces, the idle rpm, and page 71 of the manual on Rev Peak.
Done when: each is in `RESEARCH.md` with its source, or marked not found.
- Done: no

### 4. First build, with the Face light and OLED care
Lane: a build slot, the 3070
Replace the scaffold on top of the three modules: both faces, the needle, the ghost, the four rev states, the side gauges, the slide, the logo zone, the compact layout. In the same build: Face light from `common/face_light.rs` (PR 180), with this dash in its `supported` list so that the OSD shows the row, pixel orbit, idle dim when parked, and the roots of the side gauges' fill bars faded (0.749 and static on v3.3). Tests for the mark pattern and for no shift cue in top gear.
Done when: `mod.rs` has no `Scaffold::new`, `cargo test -p fh6-clusters lfa_v10_nurburgring` passes, `02_mid_cruise` matches the board, and the static read passes in Real, Dim and Dark.
- Done: no

### 5. Verify
Lane: a build slot, the 3070, WSL goldens
Update the telemetry matrix row.
Done when: `dash_gates`, the flash audit (21 frames or more), the blind read and the live bench pass, and the goldens match twice on WSL lavapipe.
- Done: no

### 6. Handover, closing review, panel, merge
Lane: a panel seat, a review, a build slot, WSL goldens
Done when: every closing line is answered, the panel's confirmed findings are fixed or reported, and `MERGED LfaV10Nurburgring` is posted.
- Done: no

## While you wait

- Add one test to `scale.rs`: with every top numeral from 4 to 16, each printed number stands within 1 degree of a mark on the ring. By the formula only 4, 8 and 16 pass today. The result belongs in the scale question.
- Ask the coordinator for this dash in `review::RACE_PAGE`, so that its review states also run in a race. It has to be there before the goldens.
- Write the learner for the peak-power rpm, which `scale.rs` takes as an input: no `Painter`, with tests at 60, 120 and 144 Hz. The trip computer (PR 178) keeps only the peak power, not its rpm.
- Correct RESEARCH.md 4.2: the needle's lag is 16.7 ms, not 105. The kit's `T` is a full period, so the lag is 2 x 0.75 x 0.07 / (2 pi).
- Prepare the sheet for Asset check: `ref_13`, `ref_15` and the film's aluminium still at one ring size, with a place for `ring_0`.

## Open questions

| Question | Who answers | Since |
|---|---|---|
| Does v4's ring stand? It is 540 px across with 43 px of metal, the real share of its radius, and its centre moves up 40 px. v3.3 passed at 480 and 24. | Lead · Design, on board v4 | 2026-12-22 |
| May one mark stand for one step of the scale on every car: 30 degrees for 500, 1,000 or 2,000 rpm, with the knee four steps below the top numeral? Today's law stretches the scale and the numbers leave the marks. The 10,000 rpm scale is the same either way. | Lead · Design, on board v4 | 2026-12-22 |
| In the bath, black numerals with a white outline as in `ref_14`, in place of v3.3's white ones? At the glance size the black ones read 1.6 to 2.3:1 and the white ones 2.5 to 3.5:1; v4 shows both. | Lead · Design, on board v4 | 2026-12-22 |
| May the numerals of the white face keep the car's own weight? They read 1.6 to 2.0:1 at the glance size, where printed text needs 2.5:1. | Lead · Design, on board v4 | 2026-12-22 |
| The print outside the white face at 0.60, the ring's metal at 0.30 with highlights at 0.75: general rule A of 2026-12-22 allows both where a photo is named. The yes comes with the R0. | Lead · Design, on board v4 | 2026-12-22 |
| In the menu, do the side gauges go out before the ring moves, as on the real meter? v3.3 took them along. v4 leaves them lit, and the ring stops on top of the right-hand one. | Lead · Design, on board v4 | 2026-12-22 |
| General rule B of 2026-12-22 allows a surface texture only where a photo shows one, and the real face is a lit screen without grain. May the dash's ComfyUI plate then be the cabin that the ring mirrors in `ref_15`? This chat is still trying new grain seeds. | Lead · Design, on board v4 | 2026-12-22 |
