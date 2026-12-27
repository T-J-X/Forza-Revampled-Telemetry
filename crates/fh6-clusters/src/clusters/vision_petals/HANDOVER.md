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
- 2026-12-16 ~09:20 UTC. R0 on board v3.1: yes, go to plates (`D:\FH6\dashes\vision_petals\review\R0_board_v3.1.md`). Carried items N1 to N4:
  - N2, where the blue comes from: it is the light pool under the flower, not a tint in the glass. A radial emitter (`pool`: pale secondary at the centre, palette primary toward the rim, dark at 2R + 24) sits under the domes. The sapphire stays clear, n 1.768 with no body tint (family 3A). The Cycles evidence has the same emissive pool disc under clear glass, and it reads blue there too. The board darkens each petal a little more than Cycles does (a black 0.077 per face plus the rim band). The code draws the pool with the palette's primary and lets `OpticalGlass` transmit it, so the code matches the board's hue; the per-face loss is the physical 0.923 (optics.md §8).
  - N3, the static check over the four v3.1 state boards (`visual-review static`, cockpit view): areas 1 to 5 are over the 0.20 cap at 0.920. They are live numerals that share strokes across the four pictures, not static ink:
    - areas 1, 3 and 4 (around 1907 to 1939, 1793 to 1861) are the gear numeral N, 4, 5 and 3, whose vertical stems overlap at the core;
    - areas 2 and 5 (around 1466 to 1493, 1885 to 1901) are the G value 0.0, 0.1, 0.3 and 1.0 sharing their first digit and point.

    This is the known false positive of a four-picture static check, and it clears with the sequence folder. The static structure is at or below 0.20 (p95 0.164); the wordmark and name are 0.200.
  - N4: the generator and lens scratch moved from E: (pagefile only) to `C:\FH6\dashes\vision_petals\scratch\` and are archived at `D:\FH6\dashes\vision_petals\archive\scratch-2026-12-16\` (diff-checked identical). The E: copy is removed.
  - N1: optics evidence v2 is queued on the local GPU. It uses lathe-turned domes with a flat base and a 0.05 R straight edge, smooth shading with creases at 40°, 1536 samples, clamped direct 4 and indirect 1.5, glossy blur, no caustics, and a dim overhead softbox so each dome reads as an object.
- 2026-12-16 ~13:00 UTC. Plates and optics after R0 yes.
  - Dusk plate v3 (seed 51203, seam denoise 0.55, half width 0.07) fails the 1:1 check. There is a luminance step at the left/right wrap, because the 4x upscaler pads the borders. Hikers and a bush were also drawn on the peak and in the lake. The recipe now joins the wrap over 48 columns (`join_wrap`, with a unit test) and bans people, hikers, figures, trees, bushes and islands in the negative. Plate v4 is queued.
  - N1 optics evidence v3 and v4 drop the square overhead softbox, which drew white rectangles. A horizon ring in the world, visible to rays but not the camera, gives each dome edge a thin rim. That fixed the glints. The overlapping stacked domes still showed facet shards over the black core, and G8 a swirl, so v5 fuses the drops into one body by voxel union and smoothing (the family's liquid smooth union) and has no inner faces. v5 is queued.
- 2026-12-16 ~13:10 UTC. The v3.1 board is in the code (`mod.rs`):
  - R is now 110 and the core 70. The beads, limit arc, tick numerals, rpm readout and the broken `{d7}1000` label are gone.
  - The ring scale is added over black and pool alike, so each dome bends it and the rings break at every petal edge.
  - The corolla (r 234) is the rev instrument, driven by `ShiftLights::update_split`. It is dark at rest. The build-up arc runs from 12 o'clock in the stage colours. At the shift point the whole ring takes the shift lamp, with steady rims on the petals and a steady ring round the gear, released 120 rpm under the shift rpm. Only `on_limiter` strobes, as max(3, N) segments, and `HeroGear::update_on_limiter` pulses the gear.
  - The speed sits under a low dome at (450, −18), and the G bubble level (0.5 g and 1 g rings) at (−420, −44) with its value under it. The logo zone is under the G value.
  - The pool uses the board's stops in linear light, and the throttle moves it from 0.8 to 1.0 of the board. That makes N2 hold in code: the blue is the pool under clear glass.
  - Tests cover the corolla's four states, RL11 (shift is the brightest), the 120 rpm hold, that only the limiter strobes, the envelope and clearances, and the bubble stop.
  - Departures from the board:
    - The G rings' "0.5" and "1" labels are dropped, because at 13 px they are under the dash's 22 px label minimum; the value under the level gives the number.
    - The MPH unit and the G value use the 22 px minimum cap.
    - The limiter gear pulse is the kit's `HeroGear` pulse (25% dim at 2 Hz), not the board's ×1.06 size.
    - The petals' Fresnel darkening and rims come from `OpticalGlass`, not painted, by the glass rule.
- 2026-12-22. First render of the v3.1 code, then two rulings and the v3.2 code (`3b630388`).
  - **Black dashes.** On the first render the 1000 rpm rings broke into black dashes under overlapping petals. A glass layer hands every piece the same backdrop, so k petals take a thin line away k times and give it back beside itself. The rings and the petals' shift rims are now light drawn inside the glass layer, and `lines.rs` bends each ring through the petal on top (0.6 px against `optics::view_through`; the whole flower takes 0.06 ms of CPU in fifth and 0.13 ms in tenth). optics.md §8 has the rule.
  - **The limiter, ruling 69 (Lead · Design).** One white-hot crown piece at 12 o'clock on the corolla: 8 degrees, 32.7 × 10 px, about 41 px with its glow. It alone strobes, on `on_limiter`, in the driver's limiter style. The broken ring, the petals' rims and the ring round the gear are steady and read `limiter_held`. The gear's 2 Hz pulse is gone, which also withdraws that departure from the board. In top gear only the crown piece shows (RL17). Tests drive a bounce of 3, 5 and 8% at 8 Hz through the smoother at 60, 120 and 144 Hz.
  - **The studio, ruling 68.** Both light strips fade out over the last 45% of each half, in this dash's copy of the script only.
  - The flower's opening stays a live reading on the limiter: a bounce of 3, 5 and 8% at 8 Hz moves the petals by at most 0.6, 2.7 and 6.4 px.
  - **Asset check (A12)** withdrew its PASS on dusk plate v4: its sky is mottled by asset-forge's masked seam pass. The plate and the studio are made again after PR 194.

## Requests for shared code

- **Kit, glass layers:** a mode in which a piece sees the pieces under it (a backdrop per piece, or a depth order inside one layer). Without it a thin line under overlapping pieces turns black, and a dash has to bend its lines itself, as `lines.rs` does here. One glass layer per petal would do it today, at a full-screen copy each.
- **Kit, the analytic studio** (`studio()` in `shape.wgsl`): soft ends on both strips, as in this dash's map. The fallback without assets still mirrors a strip with a hard straight end.
