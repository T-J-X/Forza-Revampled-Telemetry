# VisionPetals: handover (draft)

Build #15, catalog row 51, Abstract, concept, Liquid Glass family, cockpit. Thread "Build VisionPetals dash", branch `claude/dash-vision_petals`, draft PR T-J-X/Forza-Revampled-Telemetry#58.

## Direction check

### Frozen expectations (written 2026-11-29 20:10 UTC, before the first render was opened)

Rank order: (1) the gear on its black core under its lens, and the ten beads; (2) the speed at the right; (3) the limit ring round the flower; (4) the flower of petals and the G lens; (5) labels, numerals, logo zone.

Feature inventory of the benchmark (Apple Watch Breathe, `RESEARCH.md` §1 and §11) with tolerances:
- F1 One disc at rest: in `01_idle` (neutral) every petal lies on one disc of R 110 round (0, −10). Tolerance: no visible second outline.
- F2 A ring of equal circles open: in `03_redline_strobe` (5th, at the limiter) five equal discs whose rims all pass through the middle (within 1 px of the centre in the model; the core hides it), bounding radius 220 ± 2 px.
- F3 It turns as it opens: in `02_mid_cruise` (4th, 5200 rpm, d/R 0.57) petal 0 sits 0.57 × 90° = 51° anticlockwise of straight up, ± 2°.
- F4 Overlap depth reads as a change of light: where two petals overlap the pool is visibly darker than under one (stack 0.708 against 0.845 of the light under it, model); no overlap is lighter than a single petal.
- F5 Colour: the petals carry the palette's primary as light under clear glass; no tint inside the glass.
- F6 Count is the gear: 4 petals in `02`, 5 in `03`, 3 in `04`, 1 (closed) in `01`.

Key frames of the sequence: the shift point is reached at frame 29 or 30, the bead strobe runs 30 to 41 (10 Hz, starting lit), the gear changes 3 → 4 at frame 42, the new petal unfolds out of petal 0 over the following frames while the flower closes to about d = 0.72 R.

TJX's rejection patterns to check against named crops: (a) nothing like the benchmark (no flower read); (b) faint textures on vector shapes, materials only at 2x; (c) one slab with blobs, a backing panel; (d) flat modern widgets, not "2027 future"; (e) murky, tinted or frosted glass ("liquid ass").

## Work log

- 2026-11-29 ~21:00 UTC, paused by the coordinator (usage pacing). State: step 1 committed; Penpot board v2 on `07 · VisionPetals` (v1 boards kept below as superseded); first build rendered (GPU 0.17 to 0.36 ms per state, sequence p99 0.34 ms); cold reviewer run once (seed 51291; findings in this file's next revision: flat-looking petals, numerals 4 and 5 missing, glare on the gear, petals the same blue as the arc, no benchmark recognition). Direction-check fixes are in `mod.rs` but **not yet compiled**: domed petals R 100, core 80, gear lens 86, numerals inside the ring at r 228 with ×1000, ring fill from idle on the backlashed rpm (fixes a 30 Hz flicker at the limiter), quiet bloom on beads and gear, no bloom on the edge light (fixes spill outside the envelope), lens key share 0.35, pale pool centre (secondary), the rpm readout's fixed 00 in static ink. The cloud asset build ran ComfyUI and Blender on the pod (6 cube faces back in `target/asset-forge/vision_petals`) and was cancelled during the CPU resample to octahedral; rerunning `asset-forge --lane cloud build --set vision_petals` finds the plate and faces fresh and only resamples.
- Next: `cargo test -p fh6-clusters --lib vision_petals` (Group A window :00-:09 / :30-:39 UTC, CARGO_BUILD_JOBS=2), fix any test; rerun the asset build (no GPU); `preview-export --cluster VisionPetals` under gpu-lock; then the rest of the direction check (glance, flash, static, stretch, motion on the new render; design-critique; accessibility-review; six-lead panel at the direction check), post `DIRECTION CHECK VisionPetals`.
- 2026-11-30 ~01:15 UTC, paused again by the coordinator (TJX: "Back to 3"). Since the last pause: merged origin/main (96b773b, the shared logo-zone fix); the direction-check fixes compile and the 13 unit tests pass (9a963ab); release preview-export, asset-forge and visual-review are built in `E:\fh6-targets\slot-10`. The asset rerun (resample only) was stopped mid-run and its cloud lock cancelled; `assets/clusters/vision_petals/` stays untracked until a full run writes `studio_env.png` and `ASSETS.md`.
- Next on resume: rerun `asset-forge --lane cloud build --set vision_petals` under `gpu-lock run --lane cloud` (cached plate and faces: CPU resample only), then `preview-export --cluster VisionPetals` under gpu-lock, then the direction check as in the entry above.
- 2026-12-08, still paused. TJX has closed Runpod for good (Project manager, relaying TJX: "we are no longer using runpod ... on my local gpu"). So on resume, the next step changes: rerun `asset-forge build --set vision_petals` on the local lane under `gpu-lock run` (no `--lane cloud`; the cached plate and faces mean only the CPU resample runs, and the cached ComfyUI and Blender outputs in `target/asset-forge/vision_petals` stay valid), then `preview-export --cluster VisionPetals` under gpu-lock, then the direction check.
- 2026-12-16 ~08:00 UTC, resumed by orch-abstract (TJX 07:47, usage order lifted). Merged origin/main (271 commits). Board v3 drawn on Penpot and sent for R0 (P1 in `D:\FH6\dashes\vision_petals\POSTS.md`): the ten-bead row is gone (rev-limiter spec RL1, no row of dots on a form that already shows the revs); the flower is the rev instrument (petal tips reach the lit 1000 rpm rings, the corolla ring at 2R + 14 fills from stage 1, holds steady at shift_rpm with steady shift rims, and only it strobes on `on_limiter`); the rpm text is dropped; speed under a low sapphire dome; G as a bubble level with a 0.5 / 1.0 g scale; petal R 110 and core 70 so the closed disc reads at idle. Gear-count finding (TASK item 2): the count reads alone for 1 to 3 (and 4 to 5 at d = R); from 6 up and near-closed the numeral carries the gear.
- Asset check (KPR8) on the cached dusk plate at 1:1: no. The seam repaint at denoise 0.55 drew a gravel path down the middle column, and the edge guard blended that column into both outer edges (dark noisy bands). Recipe fixed (no edge guard, denoise 0.40, narrower band, path and grain in the negative, seed 51207, masters to the FH6 drive through `lane::masters_dir`); the plate and the Blender studio must be rebuilt on the local GPU (Runpod is closed).
- 2026-12-16 ~09:50 UTC. R0 on board v3: no, 7 findings (`D:\FH6\dashes\vision_petals\review\R0_board_v3.md`). Board v3.1 drawn (Penpot `07 · VisionPetals`, y 7200: states `005c537e-0bee-80da-8009-1abf60c9394d`, `-1abf64af37a3`, `-1ac00bd3a522`, `-1ac00f5f4c64`; stage sheet `-1ac01c68b785`; gear sheet `-1ac0417bb35f`; optics evidence board at x 24000) and sent for R0. Changes:
  - one 1000 rpm ring scale centred on the flower, seen through each dome magnified x1.14 (it breaks at every petal edge), with no painted rims or sheen;
  - shift is the whole corolla ring plus a steady lens ring at the gear, the brightest stage at glance (0.305 against 0.250 build-up and 0.189 limiter lit);
  - the limiter breaks the ring into one segment per petal, with the HeroGear 2 Hz pulse;
  - speed is 64 px under a 112 px dome (gear 11.6:1 against speed 6.3:1 at glance);
  - the real brand wordmark and name in the logo zone;
  - the Fresnel band only at the rim.

  A Cycles render of clear sapphire domes (n 1.768) over the same ring scale is the optics evidence. The domes read only by the ring breaks and the studio glints, so the code follows that render, not the board's darker pool. Answers: `review\R0_board_v3.1_answers.md`.
- Render of the current (v2) code on the local GPU (preview-export, GPU p50 0.372 ms): the petals still read as opaque blue discs, and a raw `{d7}1000` format token is drawn under the flower (`mod.rs` line 809, the scale-unit label). The v3.1 code drops that label.
