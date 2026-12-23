# RattrapanteSector: task

## Now

- Stage: drawing code on the branch, six small groups of the metal made again. Board v4.1 has its R0 PASS (Lead · Design, 2026-12-22, 16:00 UTC): `D:\FH6\dashes\rattrapante_sector\boards\v4.1_review_orch-reviewers\FINDINGS.md`.
- The chat "Build RattrapanteSector dash" (Orchestrator · Hypercar) is at work. Draft pull request #143.
- Board v4.1 is in `D:\FH6\dashes\rattrapante_sector\boards\v4.1\`: both views in seven states at 4K, a car each with low, high and electric revs, the housing, and v4 beside v4.1. Board v4.2 (`boards\v4.2\`, and the frames in Penpot) adds the counter's black edges and an `RPM × 1000` one pixel larger.
- Plate v2 is rendered once for good: 113 pictures in `assets/clusters/rattrapante_sector/`, 30 scenes of 16-bit masters at twice their size on D:. Beside the photos: `D:\FH6\dashes\rattrapante_sector\renders\2026-12-22_final_plates\board\P1_sheet.png` and `terms_beside_photos.png` (pins, ruby's bowl, carbon, clamp arms).
- On the branch, not on `main` (which holds the scaffold): plate v2 with its recipe, and code v2 (`mod.rs`, `geom.rs`, `art.rs`, `motion.rs`, `catchup.rs`, `lights.rs`, `tiles.rs`).
- The drawing code for the new pictures is on the branch since stage 4 (Lead · Design, 2026-12-22, 18:20 UTC). It has board v4.1's geometry, the hands' rest on the limiter and through a flutter past the shift point, the hand that fades into dark shade but covers what lies behind it (the R0's term for the hood at idle), the case of its own, a black dial of its own under the hood view, and numerals that follow the driver's font.
- The print's weight, Jost 800, comes with `main` on 2026-12-23 (commit `82d60ae4`, pull request #243); until then the tests that need it are red on the branch.
- GPU, card to itself (2026-12-22, 18:21 UTC): 0.34 to 0.45 ms in the cockpit view, 0.16 to 0.22 on the hood; code v1 took 0.67 to 0.71 and 0.41 to 0.53. Parked, dimmed and the sequence's p99 are open. The goldens have not run.
- The shared ledgers under `assets/` stay out of every commit.

## Next action

The metal comes again: light, exposure and depth as in TJX's film (Project Lead's order of 2026-12-22, 20:01 UTC, after TJX's words on the Bugatti; Lead · Design 20:06, Asset check 20:16). Shape, parts, colours, lettering, layout and the board stay as passed.

1. Lead · Design's yes or no on the third look test (row of 2026-12-22, 23:41 UTC): `D:\FH6\dashes\rattrapante_sector\renders\2026-12-22_film_look3\d_beside.png` (cockpit) and `i_beside.png` (hood), developed by `finish5.py`. The hand's gold, the ridge of its inlay and the clearer glass are in the recipe since. The blue hand's short gleam, which runs along its ridge as it turns, is drawn by the program.
2. After a yes: the recipe (`tools/asset-forge/src/recipes/rattrapante_sector.rs`, `rattrapante_sector/scene.rs`: one scene for every picture, `Rig::film`, no lift afterwards), the dial in the plate, the rim in the case, new tiles, GPU time measured early, the final plates rendered once.
3. Asset check (its row starts with the sheet of `beside_film.py`), Lead · Design's stage 4, then the direction check of `fh6-visual-review`, cold look first, and the orchestrator's look check.

## Left, in order

### 1. The shift, judged and held as a clamp does it
Lane: a build slot

The shift is judged by the point of the gear that was left, the held hand keeps its angle, the jaws shut on the capture's own frame and open one frame before the hand leaves, the teeth are sharp from the frame they are held, 2.4 degrees stay free at 12 o'clock, and `animating()` counts the light.
Done when: each has a test at 60, 120 and 144 Hz; a shift at 7,750 rpm out of a gear with a point of 7,800 into one with 7,600 reads 50 early and the held angle does not move; the shift into top gear is scored; and the dash's tests, `dash_gates` and clippy pass on the head.
- Done: yes (`2628b29f`, 2026-12-22; two picture tests wait for plate v2)

### 2. The housing, drawn
Lane: research, a review

`RESEARCH.md` section 11 has it: a black case 12 px outside the rail, with one 3 px chamfer. No compact layout: the full one fits all five tight cars in this case.
Done when: board v4 shows the opening round the fan, and Orchestrator · Scrim & dash fit says yes.
- Done: yes (on the board; orch-scrim's yes 2026-12-22, 15:20 UTC)

Then, with the look code: the dash draws its black field and its chamfer (picture `case`) when `housing::shown` says so, `housing::default_for` gets its arm (shared: a request), and the row `cased(..)` with `Shape::Polygon` goes into `crates/fh6-clusters/src/binnacle.rs` and its test list `ROWS`.
- Done: yes (`b2544cf2`, 2026-12-22): own arm in `default_for`, own row (0.36), all five tight cars hold the case

### 3. The texture
Lane: the 3070, a review

One ComfyUI texture at 4096 px: the thin-ply carbon of the main plate (the recipe's `ply.rs`, seed 50031), as Lead · Design named it on 2026-12-22.
Done when: at 1:1 it reads as its material with no repeat and no stripes, Asset check says PASS, and the recipe and seed are in the dash's `ASSETS.md`.
- Done: yes (Asset check, Check 2, 2026-12-22, 18:22 UTC)

### 4. Plate v2, to the film
Lane: the 3070, a review

Every view and the housing in one run, with the parts and checks of SKILLS.md. The recipe has the corrections: the baton is a roof with no flat, the steel wheel, its ring, teeth and pins and the ruby follow Lead · Design's answers, the arms are 26 px or more wide at the jaw, the right one has a tail, and each has its blade spring. Look at one draft at 1:1 beside the stills before the full run.
Done when: a sheet of the plate beside film stills 02, 04 and 07 and photo 03 at the same size shows no flatter part, no key passes a p95 of 0.20 or a peak of 0.35, and Asset check says PASS. The recipe now goes to 0.30 and 0.75, Lead · Design's terms of 2026-12-22 for a part that copies a photo: they hold only for parts whose photo is named in board v4.1's R0.
- Done: all but the small parts of Check 2 (Lead · Design and Asset check, 2026-12-22, 18:20 and 18:22 UTC)

### 5. Board v4: one round for everything the driver sees
Lane: Penpot, a review

Finished as v4, corrected as v4.1 after the orchestrator's and Lead · Design's findings, and sent.
Done when: board v4 shows the plate at 1:1 beside the references, the Porsche logo and the name TJX readable at 1:1 in every view, mph, the lens as glass and the housing; and Lead · Design gives R0 and passes stage 4.
- Done: yes for the board (R0 PASS, 2026-12-22, 16:00 UTC); stage 4 is step 4

### 6. Code to the board
Lane: a build slot, the 3070

Code v2 with the v2 sprites and the motion plan of SKILLS.md. The split hand needs two shadow throws, one on the gold hand and one on the dial.
Done when: every row of the motion plan is in the code with a test, the GPU cost is under 0.5 ms in both views, and the dash's tests, `dash_gates` and clippy pass on the head.
- Done: no

### 7. Verify
Lane: the 3070, WSL goldens

Done when: the render passes the visual review in both views, the flash audit passes on the held sequence (27 limiter frames) with nothing but the double baton flashing, the catch-up sequence is whole, the live bench is inside the budget active, parked and dimmed, and the goldens match twice on WSL lavapipe.
- Done: no

### 8. Handover, closing review, panel, merge
Lane: a review, a panel seat, a build slot

The shared `tools/asset-forge/src/img.rs` is as on `main` again (`8ba58e33`); keep it so.
Done when: every closing line is answered, orch-hypercar has run the six-lead panel, each confirmed finding is fixed or reported, and `MERGED RattrapanteSector` is posted.
- Done: no

## While you wait

- Prepare the packet for the cold reviewer and the glance zones of both views, so that the direction check starts on the hour the metal passes.
- Write the lines of the handover that need no last number.

## Open questions

None. Both of 2026-12-22 are answered: the hands rest on the limiter through a bounce (Lead · Design, 15:38 UTC), and no compact layout is needed (Orchestrator · Scrim & dash fit, 15:20 UTC).

## Next round

Ideas that come after a PASS. A PASS stays a PASS: only a gap against the named photo, a broken rule or TJX's words reopen a part (`DASH-PIPELINE.md`, 2026-12-22).

- Finer grain on the right post of the gear's frame (Lead · Design, 2026-12-22, 18:20 UTC).
- Light that runs across each blued screw, as on photo 03; ours are even (Lead · Design, 2026-12-22, 19:52 UTC).
- The start-up sweep of both hands, once the app tells a dash of the first race start (`SKILLS.md`, Gaps).
- The case's chamfer runs at 0.085 along its lower edge, where board v4.1 has 0.02 (my look, 2026-12-22, 19:58 UTC); only if the case is rendered again.
- The light on the sapphire's bevel runs dark in the two upper corners; only if the glass is rendered again (Asset check, 2026-12-22, 18:22 UTC).
