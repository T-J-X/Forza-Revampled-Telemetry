# SimPitWall: task

## Now

- Stage: plates. Board r5b, the recorder hardware in the full and the compact layout, has the R0 pass (Lead · Design, 2026-12-22, 07:48 UTC; `D:\FH6\dashes\sim_pit_wall\boards\r5b_review_orch-reviewers\FINDINGS.md`). Plates and code are made from r5c, which is r5b with Lead · Design's answers 92 to 95 of the same day.
- The code draws r5c in full, on the plates of the old design until the new ones pass. Its motion follows the recorder: one value for light, arm and figure, a power pen of one speed, new ink that stays lit for 1.5 s, a learning gate that reads the clutch. Every review picture starts after a practice lap, so its graphs are full.
- The recipe is written for both layouts, the three keys and every sprite (`50801512`). It puts no figure and no letter into the metal. Nothing of it has been seen yet: the first look test (granite and the full bench lamp by lamp, half size, one key, and the same bench in the light of `Rig::film` from the branch `claude/tools-blender-film`) is in the local lane with merge priority since 21:00 UTC (Lead · Efficiency, 20:41 UTC). The full set follows at normal priority once the look is fixed.
- Pushed to PR 148 (draft). Kept as the fallback: board r4 and the plates of round 3, both passed on 2026-12-16 (`9ce54c96`).
- SimPitWall is not one of the eight dashes at work: normal priority on every lane, apart from a look test of up to 5 minutes and the work right before the closing review, panel and merge.
- Needs: the 3070, then Asset check and Lead · Design, then GitHub's goldens, then a panel seat. A build slot here only for the live bench.

## Next action

When the look test has run, read `target/asset-forge/sim_pit_wall/mix/proof/` in the dash's worktree: is the granite a stone, does each metal read as metal? Balance the lamps on the processor (`SPW_FROM=proof SPW_GAINS="key=1.2 sky=0.5" SPW_TAG=a`, with the look-dev program of `D:\FH6\dashes\sim_pit_wall\recipe-lookdev_2026-12-22\`). Put our crop into the FG1 sheet and lay the whole dash beside TJX's film (`D:\FH6\orchestrators\reviewers\film-bar\beside_film.py`): as real, yes or no? The same pictures in the shared film light lie in `mix/film/`: take that rig if it beats ours. Until then: "While you wait".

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
- Draft for `HANDOVER.md` the answers to RL1 to RL22 that the board and the tests settle.

- Read `D:\FH6\orchestrators\reviewers\modern\MODERN.md` when it is there: TJX wants a modern look and lettering on every dash (2026-12-22, 21:39 and 21:42 UTC, Project Lead's chat). Until then no new font. A change to the type goes to the board first.

## Open questions

| Question | Who answers | Since |
|---|---|---|
| Do the tyre-slip and lap fields read right in the real game? Until then the tyre circles and the lap delta stay out. | a check against the real game | 2026-11-28 |
| Is packet byte 317 the clutch in the real game? Until then the learning gate believes it only once it has been seen let go. | a check against the real game | 2026-12-22 |
