# VisionPetals: task

## Now

- Stage: first build
- On the branch: the code of board v3.2, in `3b630388` (2026-12-22 10:54 UTC) and `b835fc5d` (11:20 UTC), both pushed. `lines.rs` with its six tests bends each 1000 rpm ring once, by the petal on top, and dims it by every petal over it. The limiter is in as ruled: only the crown piece strobes; the broken ring, the rims and the gear's ring read `limiter_held`; the gear does not pulse. In Breath and Steady the crown holds with `limiter_held` too, tested on bounces of 3, 5 and 8% (N6). The core is opaque.
- GitHub's [run 51039336353](https://github.com/T-J-X/Forza-Revampled-Telemetry/actions/runs/51039336353) on `3b630388` failed in the lint job alone: clippy stopped at a constant assertion in the recipe, which `b835fc5d` mends. Its four other jobs passed. [Run 51044524088](https://github.com/T-J-X/Forza-Revampled-Telemetry/actions/runs/51044524088) checks `b835fc5d`: still at work at 11:28 UTC. The last green run, 51020475293, was on `3b1bd728`. PR 58 is open. The branch holds PR 176, 177 and 183, so it merges after them; `main` holds the scaffold.
- Passed: board v3.1 at R0 (2026-12-16), and board v3.2 at R0 for the limiter (Orchestrator · Abstract, 2026-12-22 10:59 UTC). Three items are due before READY FOR GATE: N5 the boards, N6 the styles Breath and Steady (in the code since `b835fc5d`), N7 the size of the strobe's box. The full table is in `D:\FH6\dashes\vision_petals\review\R0_board_v3.2.md`.
- Withdrawn: Asset check's PASS on dusk plate v4 and on the studio map (2026-12-22 10:45 UTC). asset-forge's seam step damaged the sky. The code goes on with the present map; both are made again now that the mended seam step is on `main` (`c8eb8d7b`).
- Not passed: the petals. The last render of the glass (`C:\FH6\dashes\vision_petals\renders\r1-v3.1\`) is of board v3.1's first code, older than every fix since. It showed each ring twice under two petals, with a black line at its true place.
- Needs: a build slot, the 3070, then Penpot, then WSL goldens, then a panel seat.
- The pages from before 2026-12-21 are in `D:\FH6\dashes\vision_petals\archive\pages_2026-12-21\`.

## Next action

Wait for all five jobs of run 51044524088 (`gh-check.sh`); lint has to be green this time. Answer N6 in Orchestrator · Abstract's mailbox with the commit and the names of the tests, and name the violet shift light in the same row: from the next board on it is the shift light on every car, never the brand's flash colour (shared rules, section 4). `b835fc5d` gives it only to a brand that flashes white or red, and no board shows it yet. Then item 1 on exactly that head.

## Left, in order

### 1. One render of the code
Lane: a build slot, the 3070
Add a test that draws the speeds 8, 88 and 288. Then render the four states, the held shift and the held limiter, with the exe that GitHub built for the head (`gh-check.sh --exes`). Whether a chat may download it is a question to TJX (asked in FaradayMandala's chat, 2026-12-22); until then build exactly that head in a build slot and log the head, the cargo line, the time and the SHA256 (allowed by the Project Lead, 2026-12-22 11:03 UTC). Keep the render in `C:\FH6\dashes\vision_petals\renders\` while the dash is at work, post it as P6 with its row in `POSTS.md`, and write the GPU time of each state here.
Done when: 88 is readable in `02_mid_cruise` and 152 in `03_redline_strobe`, where the last render showed "8" and "2"; a 3x crop of every overlap shows each ring once and no black line; the crown's box, lit against dark and with its glow, is 42 px at most (N7); the GPU times stand here and the post is out.
- Done: no

### 2. The studio again, and the lens proof, in one turn on the card
Lane: the 3070, a review
- **The plate and the studio map.** Merge `main`: it holds the mended seam step since 2026-12-22 (`c8eb8d7b`). Then make the dusk plate and the map again. The recipe has soft strip ends since `3b630388` (Lead · Design, ruling 68). File both with Asset check, with the plate's 1024 px base beside it (A12).
- **The lens proof for R0's point N1.** Two and three separate domes on levels of their own, bevelled, uncoated, over the ring scale, in both cuts of SKILLS.md, beside a photo of real lenses. Never one fused body, as in try 5.

Done when: `studio_env.png` is rebuilt, no glint ends in a straight cut and Asset check has passed plate and map; and the proof shows every ring once under two and under three petals, on a posted sheet (P4).
- Done: no

### 3. The boards as one set, and one R0 for the rest
Lane: Penpot, a review
First N5, then one row under it with everything else that can be seen, the Watch and the lens proof beside it:
- N5: place the gear from the ring's centre on every board, where it is 4 to 11 px off today; draw the limiter in N, 1st and 2nd (three segments) and in top gear (the crown alone); give the gears sheet the gap at the crown; export the whole set again as v3.2;
- the petals in the chosen cut and in their order, each bevelled, each ring broken at the bevel;
- the speed dome and the G level with a still highlight of 0.35 at most;
- in the G level a ball, not a bubble, with the sign all dashes share (Lead · Design, 2026-12-22, no. 257);
- the pool as it is and, beside it, with its colour running across the flower;
- the compact layout as a board of its own, drawn new in the binnacle's 1200 x 540 box on a frameless pane; if it is late, the rest does not wait for it;
- gears 1, 2, 3, 6 and 10 at the shift point, and this dash beside VernierLoupe, FaradayMandala and KineticLiquidMetal.

Done when: Orchestrator · Abstract closes N5, says yes to R0 on the whole row and closes N1 on it, and five petals can be counted at 960 x 540.
- Done: no

### 4. The glass in code
Lane: the 3070, a review
The rings are right after item 1. What is left is the petals themselves.
- **The cut** of the board. Each ring ends at the bevel's inner edge, 3 px inside the rim (`Lens::edge` in `lines.rs`). With 28 px on 10 the ring ends there by itself, at 107.7 px. With 58.5 px and no base it would run back to its own place at the rim and show no break.
- **The bevel and the order.** `above` in `lines.rs` holds the order: draw the petals by it too. Each bevel is a `Piece::arc`. The stretch of it that lies under a higher petal is an arc of its own, bent and at 0.845 of the light. That needs no new glass layer. Split the petals into three layers by group only if the crescents still seem to lie side by side, and time it first: two layers took 0.472 ms at the shift with five petals, and the limit is 0.5 ms.
- **The still domes.** Less key light on the speed dome and the G level.
- **The G level's ball** (item 3) in place of the bubble. Its sign in `update` stays as it is.

Done when: 3x crops at cruise and at the shift show at every crossing which petal is on top, each ring broken cleanly at each rim, and nothing behind the numeral; no dome reads as a drawn circle beside the lens proof; Orchestrator · Abstract has passed the direction check; and Lead · Design has said yes to the petals' rims on this render.
- Done: no

### 5. Name and compact layout in code
Lane: none
The name TJX shows under the wordmark; the last render has none. The compact layout gets a zone table of its own after its R0; the merge does not wait for it. Tests for a gear change on the limiter, for top gear and for the crown's box are in the code; add one for a limiter apart from the scale's end. GitHub runs the tests; the pictures come from item 4's render.
Done when: the on and off frames of the limiter differ only inside a box of 42 px, those tests pass, and wordmark and name each read at 1:1.
- Done: no

### 6. Verify
Lane: the 3070, WSL goldens
Done when: `dash_gates` is green on GitHub with the matrix row current; the flash audit passes on a held limiter; the live bench is inside the budget at ten petals (`sim_diesel_governed` has ten gears) and parked; the sheets of a low and a high revving car are posted; and the goldens match twice on WSL lavapipe.
- Done: no

### 7. Handover, closing review, panel, merge
Lane: a review, a panel seat
The cold reviewer did not recognise the benchmark (2026-11-29): report that as a no. Ask again on item 4's render, where the petals have an order.
Done when: every closing line is answered, the gears sheet and the siblings sheet are in `HANDOVER.md`, the panel's confirmed findings are fixed or reported, and `MERGED VisionPetals` is posted.
- Done: no

## While you wait

- **The rims under a higher petal.** `above` in `lines.rs` holds the order. Write the function that gives the stretches of each rim under a higher petal, without a `Painter`, with a test for 2 to 10 petals; the seam between the last petal and petal 0 has its order too.
- **The compact box as numbers:** 1200 x 540, gear at least 168 high, speed 84, any other figure 42.
- **The lens proof in the recipe** (item 2): `Part::lathe` from the kit's dome formula, `mat::sapphire().set("film_nm", 0.0)`, both cuts, real gaps.
- **A photo of real lenses** that overlap on a printed or ruled scale, with its source, into `research\references\`. Gate A4 and FG1 ask for one and the folder has none; one web search on 2026-12-22 found none.
- **The Watch's own turn,** frame by frame from a screen recording of a Breathe session. `RESEARCH.md` still has it as unconfirmed.

## Open questions

| Question | Who answers | Since |
|---|---|---|
| Which cut: 28 px on 10 as settled (1.04 times), or 58.5 px with no base, which gives the 1.14 times the board draws? This page suggests the second: more bend, and the outer 43 px of a petal mirror the studio, not 17. | Orchestrator · Abstract, at R0 of item 3 | 2026-12-22 |
| May the pool's colour run across the flower, as on the Watch, under glass that stays clear? | Orchestrator · Abstract, at R0 of item 3 | 2026-12-22 |

## Recovered branch checkpoint (historical)

Preserved for continuity. The instructions above include the later board and review work; old commands, dates, and reported completion below are historical, not new authorization or proof of a current pass. Verify against the current tree and live review evidence.

## State on 2026-12-22, 11:40 UTC

Paused on the Efficiency lead's word: the rest of the week's usage goes to the merges until 13:00 UTC.

- Branch `claude/dash-vision_petals` (draft PR #58), code head `b835fc5d`. It holds PR 176, 177 and 183, so it merges after them.
- Board v3.2 has its R0 yes (`D:\FH6\dashes\vision_petals\review\R0_board_v3.2.md`). Its points: N5 done (whole set exported again to `D:\FH6\dashes\vision_petals\boards\v3.2\`, gear on the ring's centre), N6 done (`b835fc5d`, bounce test at 3, 5 and 8% in Breath and Steady), N7 open (the crown's box on the runtime render, at most 42 px with its glow), N1 open (the petals' rims on the first runtime render).
- GitHub run 51044524088 on `b835fc5d`: lint, forge, tools and `test-dashes` green; `test-rest` was still running at 11:36 UTC.
- The studio rebuild and render r2 wait in the card's line as their own process and need no chat: `C:\FH6\dashes\vision_petals\scratch\r2_unattended.sh` runs `gpu_r2.sh`, log `r2-gpu.log` beside them (last line `GPU JOB EXIT n`). It gives up about 15:37 UTC; `gpu-lock.exe cancel --thread "VisionPetals" --lane local` stops it.
- Penpot page `07 · VisionPetals`, board v3.2: 01 `005c537e-0bee-80da-8009-1abf60c9394d`, 02 `005c537e-0bee-80da-8009-1abf64af37a3`, 03 `48683b57-ee84-8015-8009-229524f792e8`, 04 `005c537e-0bee-80da-8009-1ac00f5f4c64`, stages `48683b57-ee84-8015-8009-22952356e557`, gears `433b5fd7-3661-80be-8009-22a4d541a796`, limiter in N, 1st, 2nd, top gear and on a Porsche `433b5fd7-3661-80be-8009-22a4e2ebda6c`.
- Brand colours: in the game the shift colour is the car's brand's, white or red on 18 of 37 brands (458 of 693 cars). White reads as the white-hot limiter piece and red as the red stage, so `with_own_shift` keeps the family violet there.
- `main`: the scaffold, `RESEARCH.md` §1 to §10 and four scaffold goldens.

Next step, in this order:

1. `gh run view 51044524088`: fix whatever is red.
2. Read `r2-gpu.log`. If the job ran, `git checkout --` the four shared ledgers, commit `assets/clusters/vision_petals/studio_env.png`, and review r2 at 1:1 (`scratch\r2_check.py`, then `visual-review` glance, cvd, static, flash and motion, and the crown's box). The rings over the pool may pass the 0.20 static cap (RL18). Post P6 with the head, the run and the SHA-256 of `preview-export.exe`. If it did not run, start `r2_unattended.sh` again.
3. Send the first runtime render to Lead · Design (petal rims, ruling 68) and the four states to Orchestrator · Abstract for R1.
4. Carry N5, N6 and the brand rule into `README.md`, `AGENTS.md`, `HISTORY.md` and `HANDOVER.md`. Two requests for shared code go there: one guard for the shift colour in the kit's palette, and a brand palette option in `preview-export`, which always draws the family's.
5. The coordinator puts "Breath and Steady read `limiter_held`" into the shared `update_split` after PR 183. Once it is on `main`, drop the pick in `RevInstrument::update` and keep the test.
6. Once PR 194 is on `main`: make the dusk plate and the studio again (Asset check A12), update the plate hash in `gpu_r2.sh`, and file both with the plate's 1024 px base.
7. Then items 1, 2, 4 and 6 to 11 below.

### 3. Speed, rpm and G as instruments
Audit: speed and rpm are bare text; the G bead is small and far left; the cold reviewer found the rpm readout competing with the speed and the G lens without a scale. Answer it on the board first: give each readout a form within the family (a glass piece or a lit element, not a panel), or drop the rpm readout the arc already carries.
- Done when: the board shows the decision, the code follows it, and the handover records why.
- Done: yes (board v3.1: speed under its own low dome, the rpm readout dropped, G as a bubble level with 0.5 g and 1 g rings)

### 5. Finish the assets
Runpod is closed (TJX, 2026-12-08): build on the local lane, `asset-forge build --set vision_petals` under `gpu-lock run`. The cached plate failed the 1:1 check on 2026-12-16 (a gravel path drawn down the seam and dark edge columns), so the recipe was fixed and the plate and the Blender studio are rebuilt. Vet the panorama and the environment at 1:1 (`KPR8`). Commit `studio_env.png` with its `ASSETS.md`; put the masters in `D:\FH6\dashes\vision_petals\masters\`; record the cloud spend of the first build (about $0.20).
- Done when: `assets/clusters/vision_petals/ASSETS.md` lists each file with recipe, seed, licence and master, and the files are tracked.

### 7. Finish the build
Allocation-free `update()` and `draw()`; the studio environment's procedural fallback; palette roles and the user's font; gear `10` inside the lens's flat part; the new petal unfolding out of petal 0 on `snap`; the corolla dark over a new gear.
- Done when: closing-review lines A1 to A4 and B14 to B21 are yes with evidence.
