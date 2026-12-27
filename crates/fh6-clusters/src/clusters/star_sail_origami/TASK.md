# StarSailOrigami: task

## Now

- Stage: plates
- At work again since 2026-12-22 06:16 UTC, after the pause of 2026-12-16. The branch's head is `27440b62` (10:13 UTC, pushed): work in progress, with the lock on the kit's limiter hold and the jewel on the driver's limiter style, both with tests.
- On the branch, not on `main`: a first build as a self-check (`996325f9`, last built version `e468426f`, 2026-12-16). `main` holds only the scaffold. Render 2 measured 0.286 ms GPU at p99.
- Board R3.1 passed R0 (Lead · Design, 2026-12-16 08:46).
- The film has a new form since 2026-12-22 07:12 UTC: Lead · Design agreed that the folded sail is rendered at each fold step, after three film tiles came back. The same answer allows a mast and a tip fitting, the mirror look, film on the lock, and the panorama as the ComfyUI asset. The terms are under "Settled decisions" in [AGENTS.md](AGENTS.md).
- What exists of it: cloth runs up to v8 and CPU stand-ins up to film preview 13 (2026-12-22 10:00 UTC). On it long tension folds from the mast and the tip cross the creases, with the short crinkle between them. At the limiter the film pulls taut, at a mean of .080 to .086 against .037 to .052 while folded; p95 .153 to .185, peak under .35. On preview 11 the chat still read the lower row as rock at 3x. No Cycles render yet: look test 2 waits for the card, and the recipe is being written in Rust with 32 fold steps, which become 24 (item 1).
- Needs: the 3070 and Penpot, then a build slot, WSL goldens and a panel seat.
- These pages were rewritten on 2026-12-21 from `origin/claude/dash-star-sail-origami-2d6b46` at `a91f9edf`, and the specialist's part was added on 2026-12-22. The old ones are in `D:\FH6\dashes\star_sail_origami\archive\pages_2026-12-21\`.

## Next action

Judge look test 2, the first Cycles render of the film, as soon as the card has made it; it is queued in the local lane. Set it beside `ref_07_acs3_langley_deployment_test.jpg` at 1:1 and check Lead · Design's first two terms: long folds that cross the creases from mast to tip with the short crinkle only inside them, and near black beside the bright streak inside one facet. Look at its lower row at 3x. If the long folds are missing, pull each wing harder between its mast and its tip and run the cloth again before any step is rendered. While it waits, do item 4: it needs no lane.

## Left, in order

Each gate is asked once, with everything in it. Items 1 and 2 use different lanes, so they run side by side.

### 1. The folded sail: panorama, cloth and fold steps
Lane: the 3070, a review
Make the ComfyUI panorama first and file it, because the steps are lit by it. The seam fix is on `main` since 2026-12-22 (`c8eb8d7b`): merge `main` first. The tiles and panoramas made between 2026-11-27 and that fix are damaged, with shards where the upscaler met leftover noise. Then render the steps in Cycles: 24 a wing, not 32, equal in fold angle, with the key at −160°, −135° and −110°. The swing of the light stays on the sail, so there are three sets: the sail is the largest metal in the picture, and with a still light it reads as a print. If memory gets tight, drop to two sets before you take the light off the sail (Lead · Design, 2026-12-22, no. 137). The same pictures serve all three layouts (SKILLS.md, "The steps"). Look at idle, 90% and flat before the rest is rendered. Un-fold each step to the flat sheet, and file one row with a sheet that answers the three terms.
Done when: Asset check says PASS, and Lead · Design passes the three terms at 1:1.
- Done: no
Open (2026-12-09): RESEARCH.md section 11 has the re-checked constants, golden notes (11.3) and the sibling paragraph, but the SFU 2DSA deployment date is unconfirmed, no photo of the 2D array exists, and the Miura 1985 and Schenk and Guest reads and the aluminium optical-constants source are carried forward.

### 2. Board R3.2: everything else the driver sees, in one round
Lane: Penpot, a review
Draw cockpit, hood and the 1200 x 540 compact layout, four states each. The sail stays as on R3.1; its film is judged in item 1.
- a wide logo zone that also holds a square badge (the Porsche wordmark was about 54 x 4 px in render 2), the MPH label clear of the chip's edge, and the housing's note for the no-wheel cockpit;
- the mast with the scale on it, the tip fitting with the scale's white marker on it, and a seat with one glint for the jewel;
- the lock at a mean of 0.10 with film and fold marks, and the lower facets in a slightly cool grey;
- in the compact layout a gear cap of at least 168 px and speed of at least 84 px in its own pixels (72 and 36 px over the GT-R).

Done when: orch-apple-vision and Lead · Design say yes to all three layouts.
- Done: no

### 3. The small hardware: mast, tip fitting and jewel
Lane: the 3070, a review
After R3.2. One Blender job, all parts in one scene at twice their size on screen, one row for Asset check, one look by Lead · Design.
Done when: each part passes at 1:1 beside the film still `02-natural-aluminium-G04351.png`.
- Done: no
Open (2026-12-09): cockpit and hood boards R1_A to R1_D and R1H_A to R1H_D have ids in README.md, but no AHP11 or driver-glance-and-motion-audit board check is recorded and the reviewers' findings are not yet on disk.

### 4. Code, all of it before the next render
Lane: none
The two nearest steps folded to the live rpm and faded, the fade between the three lights, the lock with its film; mast, tip fitting and jewel; MPH on the baseline; the logo zone; the compact layout; no feed-forward for 0.15 s after a gear change; an unfold that runs once; and a gear with no steps in it. In render 2 the numerals 4 and 5 have steps where the capsule's glass bends them (SKILLS.md, capsule row).
Done when: each has its unit test, and GitHub's `check` is green on the head.
- Done: no

### 5. Render 3: the look, the limiter and top gear in one job
Lane: the 3070, a review
One `preview-export` run with its sequences, a slow sweep from idle to the limiter, a render in top gear, a low-rpm and a high-rpm car, and the parallax pair.
Done when: film, folds, MPH and logo are right at 1:1 in every view; the sweep shows no crease and no streak twice; the gear's edges are smooth at 3x from R to 10; a held limiter of 21 frames or more passes the flash audit with the jewel's box at most 42 px, and reduced flash breathes at 2 Hz; top gear shows the rest look; P6 is posted; and orch-apple-vision says yes to the look.
- Done: no

### 6. Verify
Lane: a build slot, WSL goldens, the 3070
Done when: `dash_gates` passes with the matrix row updated, GPU is under 0.5 ms active, parked and dimmed in both views, CPU is under 0.3 ms, and the eight goldens match twice on WSL lavapipe.
- Done: no

### 7. Handover, closing review, panel, merge
Lane: a panel seat, a review
Done when: every closing line is answered, orch-apple-vision has run the panel, each confirmed finding is fixed, and `MERGED StarSailOrigami` is posted.
- Done: no

## While you wait

- Prove the third term on the CPU: draw one wing halfway between two steps, once as a plain cross-fade and once with each panel folded to the live rpm, and set both tips side by side at 3x.
- Write the step picker in a file of its own beside `miura.rs`, with no `Painter`: the two nearest steps, their weights, and the panel's `Affine`. Tests: corners within 0.01 px of the live panel over the whole span, the identity at the limiter, weights that add up to 1, no jump at a step.
- Write the tests for a gear change without a dip and for the unfold that runs once. Then read GitHub's `check` on the branch head and put right what is red.
- Measure `ref_07` and `ref_09` at 1:1: how long the tension folds are, how far apart, and how many short folds lie inside a patch as large as our panel. They set the cloth's numbers; add them to [RESEARCH.md](RESEARCH.md).
- List the width and height of every dial logo in `assets/logos/`, and from that the zone that keeps the Porsche wordmark readable and the tallest badge whole.
- Make the evidence sheet for item 1: our panel, `ref_07` and the film still at one size, with p5 and p95 under each.

## Open questions

| Question | Who answers | Since |
|---|---|---|
| Which signs do the game's pitch and roll have? Felt G stands in until then | a check in the real game | 2026-12-01 |

## Recovered branch checkpoint (historical, not a new approval)

The following records the original draft branch wording at `7a7f2e25`. The current plan and gates above remain authoritative; verify any queued job, resource hold or claimed status before acting.

### Recovered passage 1

## State on 2026-12-22 (paused at 11:34 UTC until Lead · Efficiency rings after 13:00; weekly usage at 83 %)

- **Head:** b1dabd30 plus this page. GitHub run 51046450509 checks b1dabd30 and was still running at the pause. Its programs land in `C:\fh6-targets\star_sail_origami\gh`.
- **Film (`film_sail_v7`):** folds, crinkle, light and packing are settled in a CPU preview only (HISTORY.md). The recipe has never run: there are no v7 masters, and git still holds v4's two PNGs, which go when the new files exist.
- **Code:** the dash blends the film steps, has tip bars, the capsule's own studio map, and the kit's limiter hold and style. The steps are 2.6 degrees apart, every facet of both steps is folded to the live angle by its own affine map, and only the light fades. A slow sweep has still to prove that no crease shows twice.
- **Board:** R3.1 has R0 PASS. R3.2 is at draft 1 (`boards\R3_2\R3_2_draft1_sheet.png`), with the old stand-in film and not in Penpot yet. It found two layout faults, to be put right on the board first and then in `mod.rs`:
  - The speed and its unit nearly touch. Digits, a gap of 0.2 x the speed cap and the unit are centred in the chip as one group, with the unit on the digits' baseline.
  - The hood chip sits too low, so the glass edge smears the digits. New hood chip (-106, 76) to (106, 148), meter at (166, 112) with r 30, logo (-346, 92) to (-136, 132).
- **On the card:** the look test ("film look test 2") stays in the local line and needs no chat. It writes `lt7\` in this chat's scratchpad: film y1 at steps 3, 4, 12, 13, 19, 20 and 31 with roughness 0.08, then y1 with 0.05 and the stronger film y2 at steps 12 and 31, then two orbit panoramas if memory allows. The recipe's own ticket is cancelled.
- **Next, in order:**
  1. Read the rewritten AGENTS.md, SKILLS.md and TASK.md in `D:\FH6\dashes\star_sail_origami\` before the next render. When they are on `main`, take main's copy and add this section to it.
  2. Read GitHub's result (`gh3.log`) and fix what is red.
  3. Judge the look test at 1:1 beside `ref_07` and `ref_09`, near 50, 90 and 100 % of the span. Choose the roughness, the crinkle's strength, the panorama and its deck rows, and set them in the recipe.
  4. Push, fetch the programs, check that `asset-forge.exe` holds the new recipe, and queue the full recipe on the local lane (about 10 min). Put the shared ledgers back afterwards.
  5. Board R3.2 with the rendered film: 14 pictures, Penpot, R0 at Lead · Design. Then the layout changes in `mod.rs`.
  6. Self-check A1 to A11 and FG1 to FG12 beside `ref_07`, then Asset check, then Lead · Design's stage 4. Say in that request that the long folds are modelled and only the crinkle is Blender cloth; the Project Lead had asked for a cloth simulation.
  7. Render 3, crops at 1:1, then visual-review, the flash audit, the slow sweep, goldens twice, HANDOVER.md, the panel, and the merge on the coordinator's word.
- **Commands to reuse** (`GL` is `~/Documents/Dash_Tools/bin/gpu-lock.exe`):
  - Checks and tools: `git push`, then in the background `bash ~/Documents/Dash_Tools/bin/gh-check.sh --exes C:/fh6-targets/star_sail_origami/gh`.
  - The 3070: `MSYS_NO_PATHCONV=1 $GL run --thread StarSailOrigami --job "<what, how long>" --lane local --minutes 9 --wait-minutes 240 -- <program> <arguments>`. One job per hold.

## State on 2026-12-16 (paused: Lead · Efficiency, "Bugatti finishes today"; resume at the 12-22 reset or when the Project Lead rings)

- **Board:** R3.1 has R0 PASS (Lead · Design). The Penpot ids are in README.md.
- **Code:** first build (996325f9, 17c07f19, a147f0e7, e468426f).
  - Render 2 (self-check): the gentler domes work, and the gear and speed sit inside the glass.
  - MPH was clipped at the chip's bottom edge. The fix (baseline-aligned, with a test) is in the WIP commit, **not yet built**.
- **Film crinkle:**
  - v3c passed Asset check, but Lead · Design sent it back at stage 4 (plaster).
  - v4 was sent back by Asset check (A11, A4: straight shards). v5 (curved hand-drawn tents) was dropped unbuilt.
  - The Project Lead changed the method: a Blender cloth sim. Lead · Efficiency allows CPU-only runs outside `gpu.lock` (`-b -t 4`, one at a time, commit < 72 GB, each run logged in `D:\FH6\dashes\star_sail_origami\STATUS.md`).
  - Prototype v6b (scratch run): soft tension folds fanning from 2 pinned patches, darkest diffuse 0.098, spec lit on 3 %. It was noted here as right; at 1:1 it reads as soft cloth, not foil.
  - The v6 recipe (`CLOTH_BPY` + Rust bake/seamless/shade) is in the WIP commit, **not yet built or run**.
- **Next, in order:**
  1. Build slot: `build_ss.sh fmt af run dash clippy pe` (recipe tests, the sim with the dash's own cache, the dash tests, clippy, preview-export). Fix whatever fails.
  2. Check the v6 plate at 1:1 beside `ref_07` yourself (A4, A11, no black lines, spec caps). Post P3/P5 in POSTS.md and file an Asset check INBOX row, then Lead · Design's stage 4.
  3. Render 3 on the local lane: check MPH, the film and the facets at 1:1, and send the crops to Asset check (Check 2 asks for them) and Lead · Design (beside IKAROS/ref_07).
  4. Then visual-review (flash ≥ 21 frames, RL17), WSL lavapipe goldens ×2, dash_gates, HANDOVER.md, P6, the R1–R12 request and the panel to orch-apple-vision, and the rule-16 merge.

## Audit 2026-12-01

### Recovered passage 2

### 2. Step 1b: reuse gate
KPR1 to KPR5 in `RESEARCH.md`: `brushed_film_hairline`, `OpticalGlass`, `VirtualLight`, `ShiftLights`, `gball`, `TabularSpeed`, `HeroGear`, the blue-noise tile, `star_field_tile` if used. Ask the coordinator for the aluminium entry in `optics.md` §3.
- Done when: the inventory and the request are recorded.
- Done: yes (2026-12-09: RESEARCH.md section 11.4, KPR1 to KPR5 answered and the aluminium request to the coordinator recorded (KPR5, 11.7 item 3))
