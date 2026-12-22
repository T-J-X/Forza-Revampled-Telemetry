# VisionPetals: task

The dash's own thread ("Build VisionPetals dash") owns this file from 2026-12-01 and keeps it current; each item has a "Done:" line that is yes or no.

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

## Audit 2026-12-01

From `D:\FH6\audit\2026-12-01\findings.md`, section "VisionPetals (crop of 2026-11-29)", and "Seen across the concept dashes":
- The petals read as flat blue discs with scratch rings, not clear sapphire; where they overlap the form turns muddy.
- The petals do not show which gear is selected without reading the numeral.
- Speed and rpm are bare text; the G bead is small and far left.
- The dash shares one skeleton with VernierLoupe, FaradayMandala and KineticLiquidMetal: a gear lens in the middle, speed as plain text on the right, a row of small beads above, a wordmark below.

Design sign-off issue: not opened yet (2026-12-01)

## What is left, in order

### 1. Petals that read as clear sapphire
Audit and cold review: flat blue discs with scratch rings, muddy overlaps, nothing bent behind them. Check the domed-petal fix of `9a963ab1` on a new render against the glass rule: rims from the studio, the 1000 rpm rings bent by the petal edges, depth steps of 12 to 14 points per petal (`RESEARCH.md` §12), no tint inside the glass. Hold the near-closed eighth gear for murk (departure D2).
- Done when: V17 and V19 of the visual review are yes on the new render, with 1:1 crops of single and stacked petals.
- Done: no

### 2. The petal count reads as the gear
Audit: the gear is not readable from the petals alone. Check the petal count at a glance at gears 1, 2, 3, 6 and 10 at d = R and in the near-closed eighth gear (the states `RESEARCH.md` §13 asks for), and change the board first if the count does not read.
- Done when: a sheet of those states is in the handover with the finding answered.
- Done: no

### 3. Speed, rpm and G as instruments
Audit: speed and rpm are bare text; the G bead is small and far left; the cold reviewer found the rpm readout competing with the speed and the G lens without a scale. Answer it on the board first: give each readout a form within the family (a glass piece or a lit element, not a panel), or drop the rpm readout the arc already carries.
- Done when: the board shows the decision, the code follows it, and the handover records why.
- Done: yes (board v3.1: speed under its own low dome, the rpm readout dropped, G as a bubble level with 0.5 g and 1 g rings)

### 4. The shared skeleton
Audit: the layout repeats the concept skeleton. Hold the board beside `VernierLoupe`, `FaradayMandala` and `KineticLiquidMetal` with `visual-review sheet` and decide what makes this dash's layout its own, from its benchmark (one ring of equal circles that opens and turns).
- Done when: the sibling sheet and the decision are in the handover, and the thumbnail line of CATALOG "Tell it apart from its siblings" is yes.
- Done: no

### 5. Finish the assets
Runpod is closed (TJX, 2026-12-08): build on the local lane, `asset-forge build --set vision_petals` under `gpu-lock run`. The cached plate failed the 1:1 check on 2026-12-16 (a gravel path drawn down the seam and dark edge columns), so the recipe was fixed and the plate and the Blender studio are rebuilt. Vet the panorama and the environment at 1:1 (`KPR8`). Commit `studio_env.png` with its `ASSETS.md`; put the masters in `D:\FH6\dashes\vision_petals\masters\`; record the cloud spend of the first build (about $0.20).
- Done when: `assets/clusters/vision_petals/ASSETS.md` lists each file with recipe, seed, licence and master, and the files are tracked.
- Done: no

### 6. Render the fixes and finish the direction check
`preview-export --cluster VisionPetals` under `gpu-lock`. Run glance, flash (`--frames 30-41`), static, stretch and motion on the new render; the design critique, the accessibility review and the six-lead panel; record the cold reviewer's one run, with the benchmark line (V13) as a no that cannot be fixed. Record the v2 board IDs in `README.md` and `HANDOVER.md`. Post `DIRECTION CHECK VisionPetals`.
- Done when: the decision and every DC line are under `## Direction check` in `HANDOVER.md`, and the post is in the thread.
- Done: no

### 7. Finish the build
Allocation-free `update()` and `draw()`; the studio environment's procedural fallback; palette roles and the user's font; gear `10` inside the lens's flat part; the new petal unfolding out of petal 0 on `snap`; the corolla dark over a new gear.
- Done when: closing-review lines A1 to A4 and B14 to B21 are yes with evidence.
- Done: no

### 8. Verify
`dash_gates` and the matrix row; goldens on WSL lavapipe only, twice byte-identical; clippy and rustfmt on the dash's files; GPU under 0.5 ms per state and in the parked state, with ten petals at d = R; the live bench against a scaffold baseline; the OSD carousel, logo and custom name through `preview-export --osd`.
- Done when: the real output of each is in the handover.
- Done: no

### 9. Product page and handover
`mockups/VisionPetals/index.html`; `HANDOVER.md` from `program/HANDOVER_TEMPLATE.md`, with the before and after pair, perf, assets, masters, cloud spend, and the departures: D1 darker overlaps, D2 no depth cap, the ghost petal dropped, the turn of one pitch (the Watch's amount unconfirmed), Saira 500 for speed instead of the brief's 300, the bespoke environment instead of the `liquid_glass` plate.
- Done when: every section of the template is filled.
- Done: no

### 10. Closing review and the six-lead panel
The fixed checklist (lines 1 to 44), V1 to V26, the four audit skills, design critique, accessibility review, `rust-review`; then the six-lead panel with hat 3A and its checker; post `REVIEW PANEL VisionPetals`.
- Done when: every line is yes or NOT ASSESSED with its reason, or reported as unfixable, and `cargo test -p fh6-clusters --test review_panel_gate` passes.
- Done: no

### 11. Merge by rule 16
Merge `origin/main` into the branch, run the gates on that head, post the `READY FOR MERGE VisionPetals · PR #58` line with the head's hash, fast-forward `main`, post the `MERGED VisionPetals` line with the `origin/main` hash, then check PR #58 and the branch by rule 17.
- Done when: the Done rule holds on `origin/main` for `vision_petals`.
- Done: no
