# VisionPetals: task

## Now

- The first build is in `main` at `7b2a3ed1`. The old PR 58 wait has ended. Issue 111 closed during consolidation. Its 36 findings remain tracked in issue 290. The reviewed November frames came from `f7fe5aef`, despite the old `34fa3c4c` label.
- Keep the v3.1 R0 for the flower (2026-12-16) and the v3.2 R0 for the limiter (2026-12-22 at 10:59 UTC). N5 has seven re-exported sheets at 11:42. Confirm the response to that submission before repeating the work. N6 has the Breath and Steady bounce tests. N1, N7 and the petal rims still need visual proof.
- On `codex/qualify-vision-petals-7b2a3ed1`, [speed_study.rs](speed_study.rs) exercises the actual speed pieces before the glass. All 29 scoped library tests passed. The live drawings, recipes and goldens are unchanged.
- Asset check withdrew its approval for dusk v4 and the studio map on 2026-12-22 (A12). Keep the existing map as a control only. Keep fused try 5 out of the proof.

## Next action

**N7 remains blocked.** In the signed 4K held pair at 8,680 of 8,700 rpm, the cockpit composite changes across **44 × 26 px**, two pixels wider than the 42 px limit including glow. The changing pixels include the crown and a separate strip on the upper petal. Check the light that the dome samples after the corolla is drawn, then repeat both full-frame measurements. Keep the original probe and count the whole changed area. Identify the correct dusk source and find a real photo of overlapping lenses over print for N1.

## Left, in order

### 1. Speed, overlaps and crown on the signed control

The speed test checks 8, 88, 288, 118 and 152 in both units against literal tabular text, including each glyph’s position and clipping. The current review fixture reads **118 mph** in `02_mid_cruise` and **152 mph** in `03_redline_strobe`. At 4K all three digits are visible in both. Keep a separate 88 mph composite under the dome.

For N7 compare `h2_limiter_held` at 60 and 63 settled frames (61 and 64 updates). Count every pixel whose largest RGB channel change exceeds 12 of 255. The premultiplied layer and the black composite each change across 40 × 24 px. Of 632 pixels, 594 are at the crown and 38 on the petal. The original 60 × 30 probe at (1890, 1576) misses 17 on row 1606. In the cockpit, count 710 at the crown and 77 on the petal. The whole box starts at (1898, 1582) and ends just before (1942, 1608). The isolated geometry test cannot detect this second region.

Read all four states and both held controls at native size. Check each overlap at 3× for exactly one ring and no black line. Include the glow when measuring the crown against a dark phase. The signed 4K shift and limiter controls also have light below the envelope plus 40 px (F22). Trace the corolla bloom and repeat the full-frame check. The geometric bounds alone miss that tail.

Done when the separate 88 and 152 readings are clear, the overlaps pass, the moving box fits within 42 px on both axes (N7) and P6 carries the head, binary hash, inputs and actual GPU timings. The CPU controls give no live timing.
- Done: no

### 2. The studio again, and the lens proof, in one turn on the card
Lane: the 3070, a review
- **The plate and the studio map.** The signed baseline contains the seam correction. Reconcile the two dusk copies against the 1024 px base and recipe, then remake the dusk plate and studio together. The recipe has soft strip ends since `3b630388` (Lead · Design, ruling 68). File both with Asset check, with the plate's 1024 px base beside it (A12).
- **The lens proof for R0's point N1.** Two and three separate domes on levels of their own, bevelled, uncoated, over the ring scale, in both cuts of SKILLS.md, beside a photo of real lenses. Never one fused body, as in try 5.

Done when: `studio_env.png` is rebuilt, no glint ends in a straight cut and Asset check has passed plate and map; and the proof shows every ring once under two and under three petals, on a posted sheet (P4).
- Done: no

### 3. The boards as one set, and one R0 for the rest
Lane: Penpot, a review
First verify the seven N5 exports against the gear centre, the three limiter segments in neutral, first and second, the crown alone in top gear and the gap on the gears sheet. Keep the Watch benchmark and lens proof beside the board.

- Show the family’s violet shift on every car. The signed fallback still treats only white or red brand flashes specially. Keep TJX’s white pearl logo in the car-logo slot, including the brand-palette controls.
- Increase the weight or size of MPH and G before raising brightness. At the 960 × 540 glance on black the signed cruise reads 2.05:1 and 1.84:1 for those units (F4). Recheck at 4.5:1 and keep the static cap. The idle speed and G rim keys both reach 1.0 (F25).

- the petals in the chosen cut and in their order, each bevelled, each ring broken at the bevel;
- the speed dome and the G level with a still highlight of 0.35 at most;
- in the G level a ball, not a bubble, with the sign all dashes share (Lead · Design, 2026-12-22, no. 257);
- the pool as it is and, beside it, with its colour running across the flower;
- gears 1, 2, 3, 6 and 10 at the shift point, and this dash beside VernierLoupe, FaradayMandala and KineticLiquidMetal.

Done when: Orchestrator · Abstract closes N5, says yes to R0 on the whole row and closes N1 on it, and five petals can be counted at 960 x 540.
- Done: no

### 4. The glass in code
Lane: the 3070, a review
Only proceed with the petal work once item 1 confirms the rings and the direction passes review.
- **The cut** of the board. Each ring ends at the bevel's inner edge, 3 px inside the rim (`Lens::edge` in `lines.rs`). With 28 px on 10 the ring ends there by itself, at 107.7 px. With 58.5 px and no base it would run back to its own place at the rim and show no break.
- **The bevel and the order.** `above` in `lines.rs` holds the order: draw the petals by it too. Each bevel is a `Piece::arc`. The stretch of it that lies under a higher petal is an arc of its own, bent and at 0.845 of the light. That needs no new glass layer. Split the petals into three layers by group only if the crescents still seem to lie side by side, and time it first: two layers took 0.472 ms at the shift with five petals, and the limit is 0.5 ms.
- **The still domes.** Less key light on the speed dome and the G level.
- **The G level's ball** (item 3) in place of the bubble. Its sign in `update` stays as it is.

Done when: 3x crops at cruise and at the shift show at every crossing which petal is on top, each ring broken cleanly at each rim, and nothing behind the numeral; no dome reads as a drawn circle beside the lens proof; Orchestrator · Abstract has passed the direction check; and Lead · Design has said yes to the petals' rims on this render.
- Done: no

### 5. Name, brand and limiter controls
Lane: none
Test the name and brand modes at 1:1. Use the original `assets/logos/own/tjx_dial.png` in the pearl mode and omit a second TJX name beside it. Keep the family violet cue independent of the car’s flash colour. Add a control with the limiter apart from the end of the scale.

Done when the name and wordmark read clearly in their intended modes, the held limiter change stays inside 42 px including its glow and the top-gear and gear-change tests still pass.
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

### 8. Compact after the full-size merge

Give the 1200 × 540 binnacle its own board, R0 and zone table under the shared fit rule. Check the frameless pane over the GT-R and Subaru at 1:1. Keep gear at least 168 px high, speed 84 and other figures 42, with no light outside the box.
- Done: no

## While you wait

- **The rims under a higher petal.** `above` in `lines.rs` holds the order. Write the function that gives the stretches of each rim under a higher petal, without a `Painter`, with a test for 2 to 10 petals; the seam between the last petal and petal 0 has its order too.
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
