# GtrNismoMfd: task

## Now

- Stage: plates
- Board r6 passed R0 on 2026-12-22 (Lead · Design, 08:41 UTC), its compact layout too, and replaces r5.1. Five yes, and seven small changes that need no new R0: item 1.
- No plate holds a PASS. Asset check took back its PASS for tach ring, pod ring and MFM bezel (06:35) and gave the values it will check (07:23); the R0 of 08:41 asks for lighter rings than that list. The carbon went back twice; v7 is in the recipe now, with the car's step shape: tow ends that climb to the right and differ in length.
- On the branch, not on `main`: the recipe with carbon v7 and `main` merged in (`f3edf2c4`, 2026-12-22 10:13 UTC), the old rings and carbon v4. GitHub's check of that head still ran at 10:19 UTC. The dash itself is not written: `mod.rs` is the scaffold on the branch and on `main`.
- Not committed in the worktree `dash-gtr-nismo-mfd-df812a`: the new `face_carbon.png` with the dash's own `ASSETS.md`, and four files of the shared asset ledger. Never commit those four.
- Stage 4 judges the new rings: r6 redraws them to the car, and the car wins over the ones Asset check passed before (Lead · Design, 07:40).
- Needs: nothing for the seven changes; then the 3070 for the plates, a build slot, WSL goldens and a panel seat.
- These pages were rewritten on 2026-12-22. The ones from before 2026-12-21 are in `D:\FH6\dashes\gtr_nismo_mfd\archive\pages_2026-12-21\`.

## Next action

Make the seven changes in `gtr_board_r6.mjs` (item 1), the boost dial first, and put the new ring values into the recipe before the next render. Proof: one picture in which the six numerals of the kgf/cm² face stand at -120, -60, 0, 40, 80 and 120 degrees beside `ref_03` at the same size, the digits have no mesh, and each of the seven can be pointed at. It needs no lane.

## Left, in order

### 1. The seven changes of the R0, in one picture
Lane: Penpot
From `D:\FH6\dashes\gtr_nismo_mfd\boards\r6_R0_review_orch-reviewers\FINDINGS.md`. The picture goes out with the plates; only the copy onto the Penpot page needs a seat.

- Boost dial: 0 at the top, two slopes, and the bar inside the ring of ticks. On r6 one even scale puts 0 near -28 degrees and the bar covers the ticks. The dial has both units and follows the player's: kgf/cm² with km/h, psi with mph (Lead · Design, 2026-12-22, no. 187).
- LCD digits solid, with their stepped edges and without the mesh. That also lifts the speed (5.1:1 today).
- Pod ring at 60% while `limiter_held` is on: today the rev parts give 3.85k at the shift and 4.22k on the limiter; at 60% the limiter comes to about 3.4k.
- Rings: base at least 0.15 (the board's median is 0.07), up to 0.75 in two places, lower left and right.
- Inner lip: one broad polished edge of about 5 px in place of three hairlines.
- Compact: MPH (29 local units high) and BOOST (22) at 42, or BOOST left out; the pedal bars may go to make room.
- Compact: the boost figure at 4.5:1 or more with 12 px of ground round it; it reads 4.3:1 at the shift.

In the compact pair small spots of the pod ring also change between limiter on and off (69 px). The ring stands still there.
Done when: one picture shows all seven beside `ref_01`, `ref_03` and `ref_11` at one size, and the passed board with its states is on its Penpot page.
- Done: no

### 2. Carbon face, for the OSD option
Lane: a review
It renders without the 3070, with the `asset-forge` that GitHub builds from the branch (`gh-check.sh --forge`), so it runs beside item 1. Fix list of Check 2: flat tows shaded by direction only, dark tows at about a quarter of the lit ones, broken fibre streaks of 1 to 2 px, no drape. The broad sheen is the dash's light, not the tile's. File it in item 3's row; the default red face does not wait for it.
Done when: on a 52 x 63 px patch at drawn size p95/p5 is about 9 and p75/p25 about 3.4 beside `ref_01`, and `D:\FH6\orchestrators\asset-check\VERDICTS.md` has a PASS for `face_carbon`.
- Done: no

### 3. One plate round for every part
Lane: the 3070, a review
Rings, walls, hubs, dish, red plate, MFM trim and logo plate from one scene, by the Blender plan, with one ComfyUI grain in visible use. The red plate carries no baked edge. Asset check wants the FG1 to FG12 answers and the FG1 sheet with the row; quote the R0's ring values there. Lead · Design gets the plates with the picture of item 1.
Done when: `VERDICTS.md` has a PASS for every plate of the red face, the grain shows at 1:1, and Lead · Design's stage 4 look is a yes.
- Done: no

### 4. First build
Lane: a build slot, the 3070, a review
The Face light setting (Real, Dim, Dark) needs its own OSD key: `GtrNismoMfdBacklight` is the colour of the tooth line and the LCD.
Done when: the dash draws r6 and its compact layout from live signals with all MFM pages and slots, `cargo test -p fh6-clusters gtr_nismo_mfd` and `dash_gates` pass, every tick stands in its pocket on a 6,000 and a 12,000 rpm car, and the direction check is in `HANDOVER.md`.
- Done: no

### 5. Verify
Lane: the 3070, a build slot, WSL goldens
Done when: the flash audit over at least 21 held frames finds only the limiter piece; the 6,000 rpm car and a car with no shift cue are right; the blind read passes; the live bench is in budget active, parked and dimmed; and the goldens match twice on WSL lavapipe.
- Done: no

### 6. Handover, closing review, panel, merge
Lane: a review, a panel seat, WSL goldens
Done when: every closing line is answered, the six-lead panel has run, each confirmed finding is fixed or reported, and `MERGED GtrNismoMfd` is posted.
- Done: no

## While you wait

- Write the car's numbers from SKILLS.md as constants in the dash's module, and take the recipe's sizes from the same list.
- Write the pure functions with their tests: tick and pocket angles for 5,000 to 15,000 rpm, the lamp's stages, the boost dial's two halves, the 20 s history buffer.
- Write the needle's spring with a test that 60, 120 and 144 Hz give the same path.
- Correct RESEARCH.md: the boost dial takes 120 and 80 degrees for each kgf/cm² (not 111 and 74), the needle has a tail and lies over the hub, the gear LCD holds an unlit A and M. Add the section "Housing in the wheel delete" that the shared rules ask for.
- File the 2014 cabin photo (`n15` in the r6 generator) in the references folder with its source. Then look for a sharp NISMO red tach of 2020 or 2024 and a start-up video. Nissan's Japan and New Zealand NISMO pages gave a 404, and a parts listing refused the visit.

## Open questions

| Question | Who answers | Since |
|---|---|---|
| Which numerals does the psi dial carry? `ref_03` shows only the kgf/cm² one | research: a photo of a boost page in psi | 2026-12-22 |
| Is the NISMO's red plain or woven? `ref_11` is too small to tell | research: a sharp photo of the 2020 or 2024 car | 2026-12-22 |
| Does the needle sweep at start-up? | research: a video of the car | 2026-12-22 |

## Recovered branch status (PR 169, not a completed gate)

The independent branch's earlier checklist records its introduction and scaffold
render, KPR inventory, and recorded choices in RESEARCH.md section 12.5 and
spec.md. It reports that board r6.1 holds the seven changes following r6 R0,
with pictures, generator and checks under
`D:\FH6\dashes\gtr_nismo_mfd\boards\r6_1\`. Verify this evidence against item 1
above before marking it done; the files are not verified here.

The branch reports that the carbon is drawn by the recipe after SDXL produced
knitted cord. Carbon still requires Asset check; the rings and bezel currently
in the branch are old plates, not approved replacements. Keep the recipe and
old assets until their replacement is verified. There is no completed dash
code beyond the scaffold. All main checklist item verdicts stay unchanged.
