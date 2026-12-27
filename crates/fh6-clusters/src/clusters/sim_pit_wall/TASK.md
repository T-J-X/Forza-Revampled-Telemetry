# SimPitWall: task

## Now

- Stage: plates. Board r5b, the recorder hardware in the full and the compact layout, has the R0 pass (Lead · Design, 2026-12-22, 07:48 UTC; `D:\FH6\dashes\sim_pit_wall\boards\r5b_review_orch-reviewers\FINDINGS.md`). Plates and code are made from r5c, which is r5b with Lead · Design's answers 92 to 95 of the same day.
- The code draws r5c in full, on the plates of the old design until the new ones pass. Its motion follows the recorder: one value for light, arm and figure, a power pen of one speed, new ink that stays lit for 1.5 s, a learning gate that reads the clutch. Every review picture starts after a practice lap, so its graphs are full.
- The recipe is written for both layouts, the three keys and every sprite (`50801512`). It puts no figure and no letter into the metal. The first look test ran at 22:01 UTC on 2026-12-22 and is not as real as TJX's film (`D:\FH6\dashes\sim_pit_wall\renders\film_look1_2026-12-22.png`): flat bars that mirror an empty room, and a stone that reads as gravel. No balance of its lamps mends that. The metal is built again before the full set is rendered.
- Pushed to PR 148 (draft). Kept as the fallback: board r4 and the plates of round 3, both passed on 2026-12-16 (`9ce54c96`).
- SimPitWall is not one of the eight dashes at work: normal priority on every lane, apart from a look test of up to 5 minutes and the work right before the closing review, panel and merge.
- Needs: the 3070, then Asset check and Lead · Design, then GitHub's goldens, then a panel seat. A build slot here only for the live bench.

## Next action

Look 3 makes the metal one milled housing in the form of a portal: the beam holds the rev recorder, the left leg the g-g recorder, the right leg the channel report; the gear stands between the legs. One opening for each recorder, near-black inlays under everything printed, a flat satin face with a crisp chamfer (a crowned face read as bent tube). Board r6's live drawing already follows it (`boards\src\r6\`: ruler figures, ticks and plot 6 px lower, words 3 px higher, gear 174 high, report rows 44.5 px apart).
**Saved on 2026-12-23 at 01:46 UTC (the week's allowance was at 95 %). Start here after the reset:**
- *Read the card job first* (log: `look3.log` in the scratchpad's `jobs` folder, or the pictures in `target/asset-forge/sim_pit_wall/look3/{still_a,move,still_b}/`). It rewrites the four shared ledgers while it runs: `git checkout -- assets/ASSETS.md assets/assets.json assets/contact-sheet.html assets/forge.lock.json` before anything else. Has it not run: `look3.cmd` and `card.txt` lie in the `look3` folder below.
- *Then:* mix with the "card gains", join (`join.py`), lay it beside the film (`beside_film.py`) and ask the film question; the yes comes from Lead · Design or the Project Lead. After it render `off` and the compact three, write R0 (all states, with and without the frame, the pre-check printed).
**Board r6 stands in all states** in `D:\FH6\dashes\sim_pit_wall\boards\r6\`: ten full states and nine compact ones, each with the frame and without it, TJX's logo, print at the film's light. Its metal is a preview from the processor. **Lead · Design said yes to both questions (2026-12-23 01:23 UTC, my mailbox):** figures and ticks 0.60 and words 0.36 on the terms of section 8 (one constant level, Face light, pixel orbit, idle dim), and this "frame off". The three corrections of that answer are drawn, no metal had to move:
- the rev scale runs from local x -664 to 664 (0 and 8 stand 12 px from the window's edge), figures cap 28 on baseline -271, ticks down to the step at -258: 9 px at a figure, 17 at the half, 7 between;
- 4 px between every figure and its tick; the small rulers' figures cap 23, ticks 8 px, the compact ticks 11 px;
- with the frame off the small rulers' print stands 6 px further out (`FRAME=off` in `states.sh`), so their ticks end 3 px before the rim.
New on this board and to be named in R0: the shift call is white, red letters gave 2.3:1 at the glance, the red stays in the mark beside it and in the base; the bar under the limiter at 0.36 instead of 0.42; the rpm flag 108 x 41 with figures cap 28; compact gear 200, speed 120.
*Pre-check so far (`boards\r6\precheck\`, `round.sh` draws and tests everything in 90 s):* glance yes on every text of every version (lowest: print 2.5, live 5.0, gear 14.4 at the GT-R's scale); `check.py board` yes on all four (step to the shift 75,504 px full, 20,608 px compact; one strobing piece, 38 x 27 px). The still parts are over 0.20 only by the print and the held figures, which have the terms above. **Not done:** the flash test over the whole held shift on this board, the static test with the live digits masked, `cvd` on the shift and the limiter, and a look at 1:1 at AHP, 04Loff and the compact states CLD, CPRE, C03, C04, C04Loff, CAHP.
Everything lies in `D:\FH6\dashes\sim_pit_wall\recipe-lookdev_2026-12-22\look3\`: the scene `look.rs` (`compact = 1`; `show` = 1 what stands still, 2 what moves, 3 frame off), `lookdev3.sh` (builds it on the film library's a7bc975c and takes everything back), `run.sh` (a sketch without the card for each `[variant]` of a tune file), `shade.py` (each lamp alone at its real place, on the processor), `mix.py` with the balance in `gains.txt`, `states.sh`, `join.py` and `joinc.py` (the live drawing of every state over the metal, moving parts in place). One card job stands in line since 00:27 UTC on 2026-12-23 (`look3.cmd` with `card.txt`: the still housing in two finishes and the moving parts, 20 lamps each, about 5 minutes); its layers land in `target/asset-forge/sim_pit_wall/look3/{still_a,move,still_b}/`. Then: mix with the "card gains", join, lay it beside the film (`beside_film.py`) and ask the question; after the yes render `off` and the compact three, then R0. The level to reach is the frame TJX called "cool as fuck" (2026-12-22, 22:05 UTC, `D:\FH6\dashes\amg_mbux_classic\renders\posts\2026-12-22_2204_film_frame_and_wells.png`):
1. sections that are round instead of flat: rolled lips round each window, a crown on the rail, the cheeks and the corner block, deeper windows; `Plate`, `EdgeSpec` and `Screen` of `hero/film.rs` (branch `claude/tools-blender-film`) before any shape of our own;
2. satin metal exposed dark, with a different finish on each neighbour, and the arm and the slide darker than the pen;
3. light from windows near the bench, as in AmgMbuxClassic's `scene.rs`: it begins somewhere on an edge, is brightest at one place and dies away; `Scene.eye` over the middle, so that flat faces are not one even grey;
4. a stone of fine, even grain: at our size the rim shows 10 px of it.
After a no: change the shapes or the windows and test again, up to 5 minutes, with merge priority. After a yes the board gets the new metal as r6, and the recipe takes it in for both layouts once the film library (PR 268) is on `main`. Until then: "While you wait".

## Left, in order

### 1. The learning logic
Lane: none
The tests of `RESEARCH.md` section 4 stand in `gg.rs`, `curve.rs` and `session.rs`: the sectors, the crash wait, a packet past 3.5 g, the car change; those of the limiter's bounce in `mod.rs`; the pen's third of a second at 60, 120 and 144 Hz in `motion.rs`.
- Done: 2026-12-22

### 2. Realism: the recorder in metal
Lane: the 3070, a review
On the r3 plate the hardware is two black rectangles with a 2 px grey outline and no glass to see. The granite and one Blender run for both layouts, the three keys and all sprites replace it, so that Asset check and stage 4 each get one request.
The first question of every look: at its own size on the screen, beside TJX's film render, is it as real? One no, and the plate is rendered again (TJX, 2026-12-22, 19:52 UTC, on the Bugatti: "this is not the insane realistic like the bolenmder redners").
Done when: Asset check passes the granite and the plates (A1 to A12, FG1 to FG12, the output of `PRE-CHECK.md` with the row), and Lead · Design passes stage 4 on a sheet beside `ref_14` and `D:\FH6\shared\references\film-bar_2026-12-21\03-black-titanium-G04621.png`.
To tell Lead · Design with that request:
- the g-g dots stay on the paper, one for each place the pen has been, all of a lap;
- the trace takes the family palette's blue, `#00B4FF`, instead of the board's `#3B8BFF`;
- frame 04 reads `+0.19 g` where the board says `+0.04 g`, with the pen on the left: the review packet is a left-hander, and the practice lap is gentler there;
- the slots of `ref_14` are scaled to our bed: 9 x 3 px at a pitch of 29.6;
- new ink is dimmer while the pen has its light of rest, so that it stays under half the pen's light;
- on the limiter two index marks point at the gear in place of the shift cursors, and the gear no longer pulses (RL20 as changed at 20:51 and 21:54 UTC; three signs compared in `boards\src\r5c\render\r5c_limiter_sign_2026-12-22.png`);
- in the compact layout the rail is 64 high instead of 52, with the full layout's face in its window, and the gear 200 instead of 208, so that a comma stays inside the window.
- Done: no

### 3. The board in code, and its check on the same render
Lane: `light`
The drawing is written. When the plates have passed: take them in with their moving parts, then one run of `preview-export` for that head gives the states and both sequences. Use it for P6, for the glance test, and for the flash audit on a limiter hold of 21 frames or more with the pen in the picture. Then check the top gear with `no_shift_cue`, a car with a low redline and one with a high redline.
Add the dash's row to `crates/fh6-clusters/src/binnacle.rs`: a `pane`, black glass. TJX, 2026-12-22 about 21:50 UTC, in KoenigseggGyro's chat: "Remember sometimes we just dim the original display or dash cluster in place of mine it might need oiled background / housing with some bevel like carbon or other material or it might flow nice without tell all chats". Here the gear, the speed and the report stand free between two machines, so a car's dimmed dials would show between them.
Done when: `dash_gates` passes; the render lies beside the board at 1:1, posted as P6; only the limiter piece strobes, at 10 Hz and inside 42 px with its spill, and no red flash is found; the shift and limiter stills differ at 960 x 540 and without colour.
- Done: no

### 4. Verify
Lane: a build slot, the whole card, GitHub's goldens
Done when: the live bench is inside the budget active, parked and dimmed, and the goldens match twice on lavapipe.
- Done: no

### 5. Handover, closing review, panel, merge
Lane: a review, a panel seat
Post `READY FOR GATE` in `mail\orch-motorsport.md`, as orch-motorsport asked. The compact layout is on the board and in the recipe; its code comes after the merge, when Orchestrator · Scrim's switch exists.
Done when: every closing line is answered, each confirmed panel finding is fixed, and `MERGED SimPitWall` is posted.
- Done: no

## While you wait

- Lay the look test's edges and shadows beside the measures of `ref_14` in [RESEARCH.md](RESEARCH.md) section 1b: joints of 1 to 2 px, one lit edge to each face, two shadows to each moving part.
- The handover is drafted: `D:\FH6\dashes\sim_pit_wall\handover-draft.md` (closing lines, motion, shared code) and `handover-draft_limiter.md` (RL1 to RL22). Fill in "later" as the evidence comes. It moves into this folder at the gate, because a `HANDOVER.md` here counts as a finished dash.
- Read `D:\FH6\orchestrators\reviewers\modern\MODERN.md` when it is there: TJX wants a modern look and lettering on every dash (2026-12-22, 21:39 and 21:42 UTC, Project Lead's chat). Until then no new font. A change to the type goes to the board first.

## Open questions

| Question | Who answers | Since |
|---|---|---|
| Do the tyre-slip and lap fields read right in the real game? Until then the tyre circles and the lap delta stay out. | a check against the real game | 2026-11-28 |
| Is packet byte 317 the clutch in the real game? Until then the learning gate believes it only once it has been seen let go. | a check against the real game | 2026-12-22 |
