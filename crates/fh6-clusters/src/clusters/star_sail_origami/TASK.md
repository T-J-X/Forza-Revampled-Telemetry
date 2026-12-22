# StarSailOrigami: task

The dash's thread keeps this file current. Each item has a "Done:" line that is yes or no.

## State on 2026-12-01

- Status on `main`: ☐ not started; `mod.rs` is the shared scaffold (`Scaffold::new`).
- Research: `RESEARCH.md` written by pre-research on 2026-11-28 (SFU benchmark, Miura maths, facet shading, two LIBRARY GAP lines, catalog corrections).
- Board: none. Assets: the pre-build swatch `brushed_film_hairline` only (master in Drive); the recipe is an empty stub.
- Goldens: eight scaffold goldens (cockpit and hood), which the real dash replaces.
- Thread, branch, pull request: none.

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

No findings recorded for this dash in `D:\FH6\audit\2026-12-01\findings.md`.

Design sign-off issue: not opened yet (2026-12-01)

## What is left, in order

### 1. Step 1: check and extend the pre-research
Read [RESEARCH.md](RESEARCH.md), `spec.md` and the Drive `references\SOURCES.md` first (TJX, 2026-11-28 10:40, CLUSTER_PROMPT.md step 1: "Make sure it links to each one and when it launches it knows to access that Info"). Find JAXA 2DSA deployment frames and settle the deployment date; read Miura 1985 and the Schenk and Guest SI (eq. 20); confirm the sail coatings and an aluminium optical-constants source (DGM10); add the five-golden notes and confirm the sibling check (`Gt3RsApogee` owns gold foil).
- Done when: `RESEARCH.md` has the benchmark frames, the confirmed constants, the golden notes and the sibling check with sources.
- Done: no
Open (2026-12-09): RESEARCH.md section 11 has the re-checked constants, golden notes (11.3) and the sibling paragraph, but the SFU 2DSA deployment date is unconfirmed, no photo of the 2D array exists, and the Miura 1985 and Schenk and Guest reads and the aluminium optical-constants source are carried forward.

### 2. Step 1b: reuse gate
KPR1 to KPR5 in `RESEARCH.md`: `brushed_film_hairline`, `OpticalGlass`, `VirtualLight`, `ShiftLights`, `gball`, `TabularSpeed`, `HeroGear`, the blue-noise tile, `star_field_tile` if used. Ask the coordinator for the aluminium entry in `optics.md` §3.
- Done when: the inventory and the request are recorded.
- Done: yes (2026-12-09: RESEARCH.md section 11.4, KPR1 to KPR5 answered and the aluminium request to the coordinator recorded (KPR5, 11.7 item 3))

### 3. Step 2: Penpot board
Create `07 · StarSailOrigami` with a cockpit board and a hood board: the 2 × 24 facet sheet at the 180 px stack, half span and the 1360 px full span (sheet height 66 to 131 px), the squircle capsule on the bus with the gear (Saira 600, cap 200), the 36 px 16-pod strip, tabular speed (Saira 300, cap 96), the sun-sensor meter; four states per view; motion notes for unfold, glint, deploy lock and retraction. Decide RESEARCH.md §9: facet size a and γ, capsule material, latch thresholds (0.985 on, 0.95 off proposed), the limiter option (glint then lock recommended). Zone table in `mod.rs`; IDs in `README.md`; exports to `D:\FH6\dashes\star_sail_origami\boards\`.
- Done when: both boards fit their envelopes, pass AHP11 and the board checks of `driver-glance-and-motion-audit`, and the IDs are in `README.md`.
- Done: no
Open (2026-12-09): cockpit and hood boards R1_A to R1_D and R1H_A to R1H_D have ids in README.md, but no AHP11 or driver-glance-and-motion-audit board check is recorded and the reviewers' findings are not yet on disk.

### 4. Step 3: ComfyUI film crinkle
Build the 4096² seamless crinkled aluminised polyimide height map on the cloud lane; raw-material prompt; vet at 1:1 (KPR8, KPR9).
- Done when: master in `D:\FH6\dashes\star_sail_origami\masters\`, runtime file and `ASSETS.md` row.
- Done: no

### 5. Step 4: Blender swatch and computed table
Downsize the kit swatch `brushed_film_hairline` in the recipe to the runtime size the board needs; compute the aluminium Fresnel table (256 entries) in the same recipe.
- Done when: both runtime files exist with `ASSETS.md` rows and the recipe rebuilds them.
- Done: no

### 6. Step 5: first build and direction check
Replace the scaffold with the 48 facets shaded by n·l, the capsule as `OpticalGlass`, the swatch and crinkle at full strength, readouts roughed in, in both views. Render, post the first-build update, run the DC review once and post `DIRECTION CHECK StarSailOrigami`. Check the category line: two or more real depths proved by parallax in both views.
- Done when: the decision and findings are in `HANDOVER.md` and the post is made.
- Done: no

### 7. Step 6: build
Span W = 180 + 1180 f, linear in the rpm fraction, on `ribbon` with feed-forward; θ from the inverse; four normals per frame; E = E₀ max(0, n·l) with fill at 0.35 E/E₀; the deploy-lock latch so the sheet never flickers on the limiter bounce; light from `VirtualLight`; parallax tilt up to 3° (pitch and roll once verified, felt G as fallback); sun-sensor spot with a 500 ms trail and difference-over-sum quadrant fills; boost on the bus crescent; boot in 200 ms then unfold. No allocation after warm-up.
- Done when: `mod.rs` has no `Scaffold::new` and no unfinished stubs, and the signature moment shows in both views' sequences.
- Done: no

### 8. Step 7: verify
Unit tests for every value in AGENTS.md "Done means"; renders under 0.5 ms GPU in both views; parked and dimmed cost; rev extremes and EVs; cockpit and hood switches (DGM12); all eight goldens on WSL lavapipe twice; `dash_gates` with the matrix row updated (g_lat, g_long, boost, and pitch and roll if used); clippy and rustfmt; live bench against a scaffold baseline.
- Done when: each command's real output is in `HANDOVER.md`.
- Done: no

### 9. Step 8 and 9: product page and handover
Generate `mockups/StarSailOrigami/index.html` with both views; write `HANDOVER.md` with the before and after pair, perf, assets, masters, cloud spend and the catalog corrections (IKAROS, fold angle, half cell, azimuth sign).
- Done when: `HANDOVER.md` has every template section.
- Done: no

### 10. Step 10: closing review, panel and merge
Walk the closing checklist, run the review skills once, the six-lead panel and the checker; fix or report each confirmed finding; merge by AGENTS.md rule 16 and post `MERGED StarSailOrigami · <sha>`.
- Done when: the Done rule holds on `origin/main`.
- Done: no

## Review loop (2026-12-09)

One chat per dash from research onwards. When any review is not happy (a no at the step-1, 2, 4 or 6 gate, a confirmed panel finding, an Asset check BACK that changes the design, or TJX's no in Forza), the fix starts on the Penpot board, never in code (TJX, 2026-12-09: "always going back to the penpot board if the review is not happy and tweaking things etc"). Only a fix with no visible change (perf, allocation, tests, unsafe, lint) goes straight to code. The full pipeline and loop are in `CLUSTER_PROMPT.md`, "The dash pipeline and the review loop".
