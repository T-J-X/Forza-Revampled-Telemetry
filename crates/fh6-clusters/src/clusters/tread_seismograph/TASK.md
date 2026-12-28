# TreadSeismograph: task

## Now

- Stage: plates
- Lead · Design passed the board (R0) on 2026-12-16 at 09:13, and the hardware of round 3 on 2026-12-22 at 07:12 UTC; the answers are under "Settled decisions" in AGENTS.md.
- Plates: round 1 was turned down by the build chat and round 2 was never rendered. Look-dev 3 of round 3 (2026-12-22 09:05 UTC) has nine lights balanced: every plate at p95 0.20 or less and 0.30 at most at 1:1, the hood view, and a first compact layout. The recipe follows it since `8004d4fc`, with satin needle bars. No master is rendered, and nothing has gone to Asset check.
- The paper of round 3 has no ComfyUI master yet. The recipe has two new seeds, 630103 and 630104, never rendered; the look-dev takes its grain from `tread_seismograph_soot_a.png`, which was rejected for smoke clouds and hatching. ComfyUI tiles may run again: the seam fix is on `main` since 2026-12-22 (`c8eb8d7b`).
- On the branch, not on `main` (`9f8976e4`, 2026-12-22 10:08 UTC, pushed): research section 11, the records of board R2.1, the recipe of round 3, and the logic, compiled for its tests only: `record.rs`, `quarter_car.rs`, `road.rs`, `motion.rs`, `ground.rs`. `main` has only the scaffold and its eight goldens. Nothing is drawn yet.
- Do not clean up the worktree `%USERPROFILE%\Documents\FOV and Dash digtal clusters\.claude\worktrees\dash-tread-seismograph-82d52e`: its `assets/clusters/tread_seismograph/` (round 1) is not committed. The four files directly under `assets/` that a forge run rewrites are shared ledgers: never commit them.
- Needs: the 3070 now and Penpot beside it, then a review, a build slot, WSL goldens and a panel seat. Tests and clippy run on GitHub.
- These pages were rewritten on 2026-12-21 from `db9f2a48`. The old ones are in `D:\FH6\dashes\tread_seismograph\archive\pages_2026-12-21\`.

## Next action

The uncorrected R3 crop lost a row from the front left cockpit pen. In a fresh output folder, check that its 0° master spans exactly 280 × 320 and the centre stylus spans 192 × 208. Confirm the origins too. Run the recipe tests before committing to the remaining keys. Keep any previous batch separate.

Source integration note: the draft motion prototype now uses the kit's `limiter_held` for the picture and `limiter_light_on(style)` for the stop lens. Its test-only code is not the live dashboard. The rail still tapers the line; its one-width board requirement remains open. The plate and visual gates below are unchanged.

Check one light key at 1:1 against item 1 before reviewing the full set. The Forge command in SKILLS.md with `--only plates` selects the entire hardware step. It requests 35 masters per large view and 12 for compact. The plates do not wait for the soot, because the dash lays the paper's grain over them itself (`mat_smoked` in `scene.rs`). It is proved when that key stands beside the crops of references 02, 04 and 06 at one scale.

The soot half (`--only soot`, seeds 630103 and 630104) needs the seam fix, which is on `main` since 2026-12-22 (`c8eb8d7b`): merge `main` first. Then vet both tiles at 1:1 for clouds, hatching and the seam, and name the better one in `GRAIN_FROM` of the recipe.

## Left, in order

### 1. The masters
Lane: a build slot, the 3070, a review
The recipe is written: the scene in `scene.rs`, both views, three light keys, the still and the spun end faces, its own knee and caps. Render one key first and look at these points at 1:1, then all of them:
- the glass of the stylus shows by its own rim (Lead · Design's answer of 07:12 UTC names it);
- the needle bars, which look-dev 3 had too dark;
- the hood row inside its envelope;
- warmer paper: the two colours of `smoked` in `scene.rs` have red over blue of 1.15 and 1.76, the photo 2.0. Its luminance is 0.017, that of the round 3 sheet that Lead · Design passed; the warm hue has that luminance too (Lead · Design, 2026-12-22, no. 147);
- a bare margin of uneven width.

Send Asset check one row with everything: the soot, the plates on all three keys in both views, and beside them the crop of reference 04, the Weston photos (01, 02) and the Kinemetrics pen box (06). If a part goes black, give it something bright to mirror; do not paint the metal grey.
Done when: Asset check passes one soot and the plates on all three keys.
- Done: no

### 2. Board R3, asked once
Lane: Penpot, a review
R3 holds all that is still open on the picture, so that Lead · Design answers the board (R0) and the plates (stage 4) in one request:
- the passed parts at 1:1 beside references 02, 04 and 06 and film still 02;
- records drawn from `record.rs`, their far part as a band, the rpm trace in one width, the head at the stop on the limiter;
- the spin band as one solid amber band without a middle line; its edges may be a little rough, as on the 1889 record (Lead · Design, 2026-12-22, no. 148);
- driving frames with neither grain nor holes in the end faces, as `paper_blur` gives them: sheet 2 shows both at 58 mph;
- the compact 1200 x 540 layout (gear cap at least 168 px, speed at least 84 px in its own pixels), the housing for the no-wheel cockpit (a HUD is a frameless pane), a low-rpm and a high-rpm car, and top gear, where the shift look stays off;
- the Porsche wordmark readable at 1:1 in each frame (it is 16 px high in the cockpit now), and the name TJX once.

Done when: all of them are on `07 · TreadSeismograph`, `RESEARCH.md` has its housing section, and Lead · Design has passed R3 and the plates.
- Done: no

### 3. The logic, finished
Lane: none
The five files stand with their tests, and the head runs on to the stop since `28413d48`. One part is missing: the far band, the lowest and highest value of each screen row from bin 38 on (hood 34).
Done when: the quarter-car gives 1.36865 and 11.94657 Hz (within 1e-4), the far band has a test, and GitHub's `check` is green on the head.
- Done: no

### 4. The wheels in the review runs
Lane: none
`road::fill` gives a review packet its four wheels: bumps, a kerb on the left, a puddle on the right, the rear wheels a wheelbase later. Its call belongs in `review.rs`. Ask the coordinator again, this time with the call to paste.
Done when: a review render shows the kerb strike, or the coordinator's no is written here with the way round it.
- Done: no

### 5. First build, paper at speed included
Lane: a build slot, the 3070, a review
Replace the scaffold in both views and the compact box from board R3 with the passed plates, and compile the logic into the dash. Grow the row in `docs/TELEMETRY_USAGE_MATRIX.md` to the per-wheel fields. Judge 60 m/s, a lock-up and the four moving carriages in the same round.
Done when: `mod.rs` has no `Scaffold::new`, `dash_gates` passes, the trace at 60 m/s is a smeared line with no crawl, the flash audit of the 27 limiter frames and of a lock-up names only the stop lens as the strobe, and Lead · Design passes the code render against the board.
- Done: no

### 6. Verify
Lane: the 3070, WSL goldens
Done when: the blind read passes, the live bench is under 0.3 ms of CPU for the dash and 0.5 ms of GPU active, parked and dimmed, and the goldens match twice on WSL lavapipe.
- Done: no

### 7. Handover, closing review, panel, merge
Lane: a review, a panel seat, a build slot, WSL goldens
Top gear (no shift cue) and the held limiter are the two checks Lead · Design carried over from the board.
Done when: every closing line is answered, the six-lead panel has run, each confirmed finding is fixed or reported, and `MERGED TreadSeismograph` is posted.
- Done: no

## While you wait

- **The head at the stop, on the board.** `motion.rs` runs it on to the limiter's rpm. Do the same in `board_r3.mjs`, whose rpm trace also needs one width.
- **The far band,** with its test, in `record.rs`.
- **The paper of item 1:** the two colours of `smoked` and the uneven margin in `scene.rs`, so that the first render shows both.
- **The frames of R3 that need no plate:** compact box, housing, the two cars, top gear, the solid spin band, wordmark and name, in `board_r3.mjs`. Its `PAPER` is still `#121214`, the old 0.006. It writes SVG and HTML with node.
- **The evidence sheet for stage 4:** crops of references 02, 04 and 06 at 1:1 beside the look-dev.
- **`RESEARCH.md`.** Add the section "Housing in the wheel delete", and correct 11.10: reference 04 was not among the photos viewed there, and it shows a pale scratch on dark soot.

## Open questions

| Question | Who answers | Since |
|---|---|---|
| May `review.rs` give this dash its wheels with one call of `road::fill`? | the coordinator | 2026-12-01 |
| Which way does suspension travel run, what sign does slip ratio have for spin and for lock, and what is the unit of tyre temperature? Until a log from the real game shows it, temperature stays hidden or uses a learned window | a packet log from the real game, through the coordinator | 2026-12-01 |
| Line 88 of `CATALOG.md` calls this dash Motorsport | orch-github, mail row still open | 2026-12-16 |

## Recovered draft checkpoint (historical evidence, not current instructions)

These original 2026-12-22 draft documents at `c57e2a79` preserve the later build-thread checkpoint and proposed motion details. The current task and SKILLS remain the operative design gates. Earlier lane/status claims and proposals are historical, not new approvals. No renderer, plate or visual sign-off is inferred.

### Historical TASK.md (original full text)

~~~~markdown
# TreadSeismograph: task

## Now

- Stage: plates, paused on 2026-12-22 at 20:50 UTC. Lead · Efficiency rings when it is this dash's turn (group 4). Nothing of this dash waits in a line.
- Lead · Design passed the board (R0) on 2026-12-16 at 09:13, and the hardware of round 3 on 2026-12-22 at 07:12 UTC; the answers are under "Settled decisions" in AGENTS.md.
- Plates: round 1 was turned down by the build chat and round 2 was never rendered. Look-dev 3 of round 3 (2026-12-22 09:05 UTC) has nine lights balanced: every plate at p95 0.20 or less and 0.30 at most at 1:1, the hood view, and a first compact layout. The recipe follows it since `8004d4fc`, with satin needle bars. No master is rendered, and nothing has gone to Asset check. The queued render lapsed at 12:22 UTC on 2026-12-22; it would have come out too dark ("Next action", 2).
- The paper of round 3 has no ComfyUI master yet. The recipe has two new seeds, 630103 and 630104, never rendered; the look-dev takes its grain from `tread_seismograph_soot_a.png`, which was rejected for smoke clouds and hatching. ComfyUI tiles may run again: the seam fix is on `main` since 2026-12-22 (`c8eb8d7b`).
- On the branch, not on `main`: research sections 11 to 13, the records of board R2.1, the recipe of round 3, and the logic, compiled for its tests only: `record.rs`, `quarter_car.rs`, `road.rs`, `motion.rs`, `ground.rs` and `rail.rs`, the rpm scale's geometry; 48 tests. GitHub was all green on `4a4c189f` (run 51038333258); only pages changed since. `main` has only the scaffold and its eight goldens. Nothing is drawn yet.
- The worktree is `dash-tread-seismograph-82d52e`; it holds nothing uncommitted. The four files directly under `assets/` that a forge run rewrites are shared ledgers: never commit them.
- Scripts: `D:\FH6\dashes\tread_seismograph\boards\gen\round3\`. The 50 light passes of look-dev 3: `D:\FH6\archive\scratch-caches_2026-12-22\tread_seismograph\ts3\out\`. New rounds go into a new folder.
- Needs: the 3070 now and Penpot beside it, then a review, a build slot, WSL goldens and a panel seat. Tests and clippy run on GitHub.
- These pages were rewritten on 2026-12-21 from `db9f2a48`. The old ones are in `D:\FH6\dashes\tread_seismograph\archive\pages_2026-12-21\`.

## Next action

1. **Merge `origin/main` once** (364 commits behind on 2026-12-22). Take its `AGENTS.md` and `SKILLS.md`, then add from the branch's motion table what main's lacks. Read BRIEFING sections 2 to 4 and 6, `PRE-CHECK.md` and `reviewers\film-bar\README.md`: all three are newer than round 3.
2. **Two more lamps in `scene.rs`.** At the final balance the upright's front edge has a median of 0.013 at 1:1, the drum's inner end 0.013 and the pen box 0.010; the black titanium of film still 03 has 0.052. The nine lamps cannot mend that, because none stands where these faces look. In model px, with the eye at (0, -122, 820):
   - a face turned to the viewer mirrors the floor in front: from the front uprights the point (-2170, 957, 2000), and +2170 on the right. Lamp `low_front`: at (0, 850, 2000), 5200 x 700, power 0.4 to start with;
   - a drum's inner end mirrors the dark under the belts: (816, 1126, -2200) from the front left, -816 from the right. Lamp `low_back`: at (0, 850, -2200), aimed at (0, 217, -300), 2800 x 1100, power 0.4.
   The start values are computed, not rendered. The flanges and the web stay blackened; only what they mirror changes.
3. **Browner paper in the same change:** red over blue 2.0 at luminance 0.017, measured on the render. The base colours of `smoked` have 1.15 and 1.76 and come out at 1.1 to 1.3, because the neutral sheen of the coat thins the hue. A bare margin of uneven width goes in too.
4. **One look test on the 3070** with a light pass for every lamp (`groups_exr`): front row, rear row, one pen, one strip. Then `bal.py` and `regions.py` balance and measure on the processor. Wanted: a median of 0.04 or more on the faces named in 2, p95 at most 0.20, peak at most 0.30.
5. **The soot,** `--only soot`, seeds 630103 and 630104; `a` and `b` are damaged. Check both with `asset-forge tile-vet` and at 1:1 beside their 1024 px base, and name the better one in `GRAIN_FROM`.
6. **The masters,** `--only plates`: one key first, then all. `fg1_sheet.py` puts the plates beside film stills 02, 03 and 07 and references 02, 05 and 06.

## Left, in order

### 1. The masters
Lane: a build slot, the 3070, a review
The recipe is written: the scene in `scene.rs`, both views, three light keys, the still and the spun end faces, its own knee and caps. Render one key first and look at these points at 1:1, then all of them:
- the glass of the stylus shows by its own rim (Lead · Design's answer of 07:12 UTC names it);
- the needle bars, which look-dev 3 had too dark;
- the hood row inside its envelope;
- warmer paper: the two colours of `smoked` in `scene.rs` have red over blue of 1.15 and 1.76, the photo 2.0. Its luminance is 0.017, that of the round 3 sheet that Lead · Design passed; the warm hue has that luminance too (Lead · Design, 2026-12-22, no. 147);
- a bare margin of uneven width.

Send Asset check one row with everything: the soot, the plates on all three keys in both views, and beside them the crop of reference 04, the Weston photos (01, 02) and the Kinemetrics pen box (06). If a part goes black, give it something bright to mirror; do not paint the metal grey.
Done when: Asset check passes one soot and the plates on all three keys.
- Done: no

### 2. Board R3, asked once
Lane: Penpot, a review
Drawn in `board_r3.mjs` with look-dev plates: states A to G, both parallax ends, the upshift and the parked car, each in cockpit, hood and the 1200 x 540 box; `compact.sh` sets the box into the GT-R and the Subaru. Its recorders are at 0.86 and its sideways step is 0.05 m, or the uprights run into the round corners. New against R2.1, for the request: the hood row 23 px higher, the stop 4.5 px further out, the slide smear, the pen lift at a gear change, a fifth of the light in the strobe's dark half, paper that blurs at speed, satin needle bars, and "10" shifted to the right (36 px, hood 10, box 16).

R3 holds all that is still open on the picture, so that Lead · Design answers the board (R0) and the plates (stage 4) in one request:
- the passed parts at 1:1 beside references 02, 04 and 06 and film still 02;
- records drawn from `record.rs`, their far part as a band, the rpm trace in one width, the head at the stop on the limiter;
- the spin band as one solid amber band without a middle line; its edges may be a little rough, as on the 1889 record (Lead · Design, 2026-12-22, no. 148);
- driving frames with neither grain nor holes in the end faces, as `paper_blur` gives them: sheet 2 shows both at 58 mph;
- the compact 1200 x 540 layout (gear cap at least 168 px, speed at least 84 px in its own pixels), the housing for the no-wheel cockpit (a HUD is a frameless pane), a low-rpm and a high-rpm car, and top gear, where the shift look stays off;
- the Porsche wordmark readable at 1:1 in each frame (it is 16 px high in the cockpit now), and the name TJX once.

Done when: all of them are on `07 · TreadSeismograph`, `RESEARCH.md` has its housing section, and Lead · Design has passed R3 and the plates.
- Done: no

### 3. The logic, finished
Lane: none
The six files stand with their tests, and the head runs on to the stop since `28413d48`. Four parts are missing:
- the far band, the lowest and highest value of each screen row from bin 38 on (hood 34);
- the rpm trace in one width: `Rail::line` still narrows it from 5.3 to 0.7 px;
- `limiter_held`, on `main` now: `limiter_picture` in `motion.rs` returns it, with a test of 3, 5 and 8% bounces at 8 Hz;
- `limiter_style`, on `main` too: the stop's lens follows it, and stays lit in the steady style.

Done when: the quarter-car gives 1.36865 and 11.94657 Hz (within 1e-4), the far band has a test, and GitHub's `check` is green on the head.
- Done: no

### 4. The wheels in the review runs
Lane: none
`road::fill` gives a review packet its four wheels: bumps, a kerb on the left, a puddle on the right, the rear wheels a wheelbase later. Its call belongs in `review.rs`. Ask the coordinator again, this time with the call to paste.
Done when: a review render shows the kerb strike, or the coordinator's no is written here with the way round it.
- Done: no

### 5. First build, paper at speed included
Lane: a build slot, the 3070, a review
Replace the scaffold in both views and the compact box from board R3 with the passed plates, and compile the logic into the dash. Grow the row in `docs/TELEMETRY_USAGE_MATRIX.md` to the per-wheel fields. Judge 60 m/s, a lock-up and the four moving carriages in the same round.
Done when: `mod.rs` has no `Scaffold::new`, `dash_gates` passes, the trace at 60 m/s is a smeared line with no crawl, the flash audit of the 27 limiter frames and of a lock-up names only the stop lens as the strobe, and Lead · Design passes the code render against the board.
- Done: no

### 6. Verify
Lane: the 3070, WSL goldens
Done when: the blind read passes, the live bench is under 0.3 ms of CPU for the dash and 0.5 ms of GPU active, parked and dimmed, and the goldens match twice on WSL lavapipe.
- Done: no

### 7. Handover, closing review, panel, merge
Lane: a review, a panel seat, a build slot, WSL goldens
Top gear (no shift cue) and the held limiter are the two checks Lead · Design carried over from the board.
Done when: every closing line is answered, the six-lead panel has run, each confirmed finding is fixed or reported, and `MERGED TreadSeismograph` is posted.
- Done: no

## While you wait

- **The rpm trace in one width,** in `rail.rs` and in `board_r3.mjs`. The head stands at the stop in both.
- **The far band,** with its test, in `record.rs`.
- **Steps 2 and 3 of "Next action"** in `scene.rs`, so that the first render shows them.
- **The frames of R3 that need no plate:** the solid spin band, the name TJX once, a low-rpm and a high-rpm car, in `board_r3.mjs`. Its `PAPER` is still `#121214`, the old 0.006. It writes SVG and HTML with node.
- **`RESEARCH.md`:** section 13 has the housing. Correct 11.10: reference 04 was not among the photos viewed there, and it shows a pale scratch on dark soot.

## Open questions

| Question | Who answers | Since |
|---|---|---|
| May `review.rs` give this dash its wheels with one call of `road::fill`? | the coordinator | 2026-12-01 |
| Which way does suspension travel run, what sign does slip ratio have for spin and for lock, and what is the unit of tyre temperature? Until a log from the real game shows it, temperature stays hidden or uses a learned window | a packet log from the real game, through the coordinator | 2026-12-01 |
| Line 88 of `CATALOG.md` calls this dash Motorsport | orch-github, mail row still open | 2026-12-16 |
~~~~

### Historical SKILLS.md (original full text)

~~~~markdown
# TreadSeismograph: skills, tools and reuse

Root [SKILLS.md](../../../../../SKILLS.md) says how to call a skill, an agent or an MCP tool, and holds the GPU and build lock rules (section 5); the per-step table of the phase is [program/phases/07-cluster-factory/SKILLS.md](../../../../../program/phases/07-cluster-factory/SKILLS.md).

## By step

| Step | Load | What it means for TreadSeismograph |
|---|---|---|
| Start | `fh6-hmi-design-rules`, `aesthetic`, `fh6-visual-review`; read [DESIGN_BAR](../../../../../docs/DESIGN_BAR.md) once | Render the scaffold (cockpit and hood) as the "before". |
| 1. R&D | web search, the built-in browser | Start from [RESEARCH.md](RESEARCH.md). Fetch R1–R15 (R1 and R8 by direct URL); view R1 and R3 at 1:1 to settle the trace colour (B2, unconfirmed); open Gillespie ch. 5 directly. Plan the check C reads: the suspension-travel sign, the slip-ratio sign for spin against lock, the tyre-temperature unit. |
| 1b. Reuse gate | `kit-and-prebuild-reuse-gate` (KPR1–KPR5) | No kit (PREBUILD.md: procedural only by its brief). |
| 2. Penpot | `penpot` MCP (copy from `gpu-lock take --lane penpot`), `driver-glance-and-motion-audit` | Page `07 · TreadSeismograph`: the low chase view, four ribbons at depth, cruise, kerb strike, spin and lock, puddle segment, airborne gap, gear-change lift, limiter off-scale; four states per view. Rule on reverse, baseline, clip and the Motorsport-trait question (RESEARCH.md §9). AHP11 checks. |
| 3. ComfyUI | `kit-and-prebuild-reuse-gate` (KPR1, KPR4, KPR5, KPR8, KPR9), `comfyui-hero-textures` | Smoked-paper soot ground, 4096² seamless, ≤3% modulation (LIBRARY GAP); optionally the shellac sheen. Raw material words only. |
| 4. Blender | `kit-and-prebuild-reuse-gate` (KPR4, KPR5), `blender-hero-assets` | Stylus pod sprite (pen-carriage arm, polished steel, capillary tip; pen-up and pen-down keys plus G-swing) and the rpm stylus head (heated tip, emissive pinned variant). |
| 5. First build, direction check | `fh6-visual-review` (DC lines, `cold-reviewer` once), `automotive-hardware-parity` (AHP1–AHP7, AHP11), `optical-oled-physics-audit` (OOP1–OOP4, OOP11), `driver-glance-and-motion-audit` (DGM1, DGM2, DGM8, DGM10, DGM15), `design:design-critique` | Hold it against the Göttingen record; sibling sheet against `VisionSpatialGlass` and the finished Apple Vision dashes. |
| 6. Build | `rust-best-practices`, `rust-skills`, `rust-patterns` | Four 256-bin ring buffers (24,576 bytes) updated in place; per-wheel fields from `FrameInput.telemetry`; the quarter-car `MODEL` fallback. |
| 7. Verify | `rust-testing`, `fh6-visual-review` | Goldens on WSL lavapipe ([goldens.md](../../../../../docs/goldens.md)); still ribbons at a standstill; long-jump gaps. |
| 8. Product page | — | `mockups/TreadSeismograph/index.html`; read Penpot `10 · Configurator` first. |
| 9. Handover | — | [HANDOVER_TEMPLATE.md](../../../../../program/HANDOVER_TEMPLATE.md); every decoded field marked "decoded, offset confirmed at check C"; the teeth named a drawing convention. |
| 10. Closing review, panel | review skills as in the phase table; agents `hmi-design-director` (hat 3D), `hmi-ux-lead`, `research-scout-lead`, `tech-artist-lead`, `rust-systems-lead`, `qa-release-lead`, `review-panel-checker` | Accessibility covers shape cues (spin band, lock dashes, glass segment, teeth) beside colour. |

## Reuse from the kit and common/

- `fh6_kit::perspective` (pinhole camera from the ADAS road) for the low chase view; `common::adas_road` for the family's camera and fade conventions.
- `fh6_kit::OpticalGlass` for the puddle segment (water n 1.333, R₀ ≈ 0.020 computed by the kit).
- `common::shift` (`ShiftLights`) for the ten stylus pods; `common::hero_gear`; `common::speed` (`TabularSpeed`); `common::tach` for the horizontal rpm scale; `common::ribbon` (`PathRibbon`) for the ribbons and the 1.5 s trace; `common::label`; `common::type_sets`.
- `fh6_kit::Hysteresis` (60 rpm on pods and digits).
- `housing.rs`, `review.rs`.
- Shared assets: `assets/glass/blue_noise_128.png` for the 40% tail fade at alpha ≤140; the Saira Condensed, Saira and Titillium Web atlases.
- LIBRARY GAP lines (RESEARCH.md §8): soot ground (ComfyUI), stylus pod sprite (Blender), rpm stylus head (Blender), shellac sheen (computed or ComfyUI).

## Assets

- Pre-build kit: none.
- Recipe: `tools/asset-forge/src/recipes/tread_seismograph.rs`, registered, empty body.
- Build: `cargo run --release -p asset-forge -- --lane cloud --masters tread_seismograph build --set tread_seismograph` under `gpu-lock run --lane cloud`.
- ComfyUI: the soot ground. Blender: the stylus pods and the rpm stylus head. Each visibly used, each with an `ASSETS.md` row.
- Masters: `D:\FH6\dashes\tread_seismograph\masters\`; Google Drive `FH6 WheelDash v2 - 4K Masters\tread_seismograph\` is the fallback.

## Penpot

Page `07 · TreadSeismograph` in the master file ([PENPOT.md](../../../../../docs/design/PENPOT.md)). Page and board IDs: not recorded (no board yet). Export boards to `D:\FH6\dashes\tread_seismograph\boards\`.

## Motion plan (2026-12-22)

One value per mechanism per frame; the movers are in `motion.rs` and `record.rs`, neither of which has a `Painter`. All of them take the live value on the first frame, when the race flag changes and after a gap of 0.09 s.

| What moves | Driven by | Model and constants | Drawn how | Status |
|---|---|---|---|---|
| The four papers, away from the pens | `speed_ms` x `dt` | Exact: 128 m of record in 256 bins of 0.5 m; stands still under 0.3 m/s | Kit: trace, notches and grain over the belts plate | logic tested |
| A pen across its paper, and its carriage | suspension travel of its wheel | Travel less its own 3 s average, 0.25 of the stroke to the stop (gap); the pen reads the newest value, so it is always on the end of its trace | Blender plate per wheel, moved along the rod | logic tested |
| Needle bars, up at a gear change | `gear` | 0.055 s up, 0.016 s rise, 0.035 s fall (gaps); a wheel in the air holds its bar up | Three Blender poses | logic tested |
| Drums and their flanges | `speed_ms` | The paper's own speed over an 11 px radius | Blender: spokes at rest, a turned blur from 0.3 to 1.5 m/s (gap) | plate in round 3 |
| Stylus head | `rpm`, `rpm_rate` | Token `needle` (0.070 s, 0.75) with the three rules of `instrument-motion`; put on the shift notch at the shift and run to the stop on the limiter (Lead · Design, 2026-12-22) | Nine Blender places, the two nearest blended | logic tested |
| The 1.5 s line | the head's place | 45 samples of 1/30 s, up to 72 px (hood 40) | Kit polyline | logic tested |
| Head lamp | the rev stage | Full on the first frame; token `shiftLights.releaseMaxMs` (25 ms) to go out | Blender lamp pass, added | logic tested |
| Stop lens | the limiter's own latch | `Strobe::LIMITER` 10 Hz, first frame lit, 0.2 in the dark half (gap); `Strobe::breath` under reduced flash | Blender lamp pass, added | logic tested; takes `limiter_style` once PR 177 is on `main` |
| The rows under lateral g | `g_lat` | Token `parallax.omegaRadS` (12 rad/s, critically damped), 0.10 m per g, at most 0.15 m (gap) | The whole picture sheared about the horizon | logic tested |
| Light on the hardware | `g_lat` | `VirtualLight` | Three Blender lights, blended | plate in round 3 |

## Review commands

| Command | Lock lane |
|---|---|
| `cargo run --release -p preview-export -- --cluster TreadSeismograph` (cockpit and hood) | build lane to compile, then `gpu.lock` |
| `cargo test -p fh6-clusters tread_seismograph` (goldens: WSL lavapipe only) | build lane; GPU on lavapipe |
| `cargo test -p fh6-clusters --test dash_gates` (the matrix row grows to the per-wheel fields) | build lane (no GPU) |
| `VR="cargo run --release -p visual-review --"`; `$VR glance` on the four cockpit and four hood states with gear and speed zones (ribbons must not outrank them) | none (CPU) |
| `$VR motion mockups/TreadSeismograph/sequence` (still at a standstill), `$VR flash ... --frames 30-41` | none |
| `$VR static` over the four cockpit states plus `sequence`, and the four hood states (footprint and scale) | none |
| `$VR cvd mockups/TreadSeismograph/04_drift_braking.png`, `$VR stretch` (the soot ground near black), `$VR blind ... --mask <logo zone>` | none |
| Live bench with `mock-udp` (`bmw_m4_cs`, then `parked`): `cargo run --release -p fh6-app --bin FH6_WheelDash -- --demo --cluster TreadSeismograph --stats --bench-seconds 60 --bench-out mockups/TreadSeismograph/live_bench.md` | `gpu.lock` (tell TJX first) |

## Who to ask, and the asset gate (2026-12-09)

| Problem or step | Ask |
|---|---|
| ComfyUI (127.0.0.1:8188, models, nodes, VRAM) or a stuck ComfyUI job | Tools · ComfyUI |
| Blender 5.3, the hero library, the Blender MCP bridge (127.0.0.1:9876) or a stuck Blender job | Tools · Blender |
| Penpot writers, seats or the MCP version | Tools · Penpot |
| A new 4K master or plate, before the dash uses it | Tools · Asset check (A1 to A10: PASS or BACK with crops) |
| A design call, a board review or the rev-limiter rule | Lead · Design (reviewers) |
| The ship board or this dash's row | Lead · Tracking |
| Usage, models and effort, the 3070 lane, RAM or disk | Lead · Efficiency & models |
| Anything TJX must see | Lead · TJX desk |

Session ids are in the root [AGENTS.md](../../../../../AGENTS.md), "Organisation (2026-12-09)". Send tool problems straight to the owner, never to the lead or TJX.

- **Steps 3 and 4 (ComfyUI, Blender):** a master goes to Tools · Asset check before any code or board uses it.
- **Step 10 (panel):** the six seats are parallel Agent calls, then the checker.
- **Rev limiter:** TJX's golden rule (2026-12-09): "we dont just randomly slam a rev limiter on any dash. if retro or bespoke we keep wit that. if built in like mbux we use that but better." The rev indication comes from the dash's own reference (the real display, or the concept's own idea); a generic shift-light row, strip or set of pods is never added where the reference has none. Retro or bespoke: keep that exact device and make it read better. Built in (MBUX tunnel walls, GT7 lens slots, the DDU brow lenses): use that same element, better lit, better timed and better staged. Where the real display shows no revs (Tesla): take the cue from something the reference does have. RL1 to RL22 are checked against this rule first, and the rule wins. The rev limiter also follows the rev-limiter law: RL1 to RL22, section 4 of `D:\FH6\orchestrators\rev-limiter-audit\REV-LIMITER-SPEC.md`, answered as lines 46 to 67 of the closing checklist in `CLUSTER_PROMPT.md`. In short: it is built into the dash's own form, never a separate row of dots or pods; one instrument with four states (rest, build-up, shift, limiter); only the limiter strobes; every stage reads the shared Signals values (shift_rpm, limiter_rpm, on_limiter), never a constant of the dash's own.
~~~~
