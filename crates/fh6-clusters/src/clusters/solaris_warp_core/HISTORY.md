# SolarisWarpCore: history

Append-only, dated, oldest first. The dash's thread adds an entry at every milestone (board version, render version, review, panel, merge, TJX's words). Nobody rewrites an entry.

## Log

### 2026-11-22 · Scaffold in the Phase 7 setup
The Phase 7 setup scaffolded the dash among the 48 dashes of the Phase 3 catalog (catalog row 24). Evidence: commit `33dcc78a`.

### 2026-11-27 · v1 module removed
Root AGENTS.md records that the v1 tiny-skia clusters were removed in Rust fix phase E on this date; this dash's v1 module can be read at commit `21e8a06` (`crates/fh6-clusters/src/legacy/solaris_warp_core.rs`). The catalog lists the dash as a rebuild.

### 2026-11-28 · Code re-cut
The re-cut placed the dash in the Sci-Fi category (build #46, shelf 4) and kept its scaffold module and an empty registered recipe. Evidence: commit `2d1f114a`; [mod.rs](mod.rs) draws `common::scaffold`.

### 2026-11-28 · Pre-research
The thread "Research the upcoming dashes ahead" wrote [RESEARCH.md](RESEARCH.md): the Gas Dynamic Trap as benchmark, the maths row checked (30.00°, 0.8660), the γ = 5/3 derivation of the radius law, the case for circular hoops and heavier end coils, the colour physics, the idle-is-still motion rule, and replacements for what the game cannot send. Drive references folder with `SOURCES.md`. No pre-build kit. Evidence: commit `af2f8b84`.

### 2026-11-28 · Catalog brief swept with the pre-research
The brief gained its "Checked by pre-research" line. Evidence: commit `f21404ad`.

### 2026-12-01 · Quality audit
The audit (`D:\FH6\audit\2026-12-01\findings.md`) has no section for this dash: it has no build to review.

### 2026-12-01 · These four files written
Written by the thread "Dash docs + FH6 drive" (TJX, 2026-12-01, recorded in `D:\FH6\INDEX.md`: "we are storing all assets and work on the external fh6 hardrie i auth this"). No thread, branch, board, render or review exists for this dash yet. Nothing local to copy: no local work was found on the PC. `D:\FH6\dashes\solaris_warp_core\renders\goldens-main\` holds copies of the four scaffold goldens from `origin/main`.

### 2026-12-01 · Google Drive masters folder checked and copied to the FH6 drive
The Google Drive desktop app was mounted later the same day (TJX, 2026-12-01, in the thread "Dash docs + FH6 drive": "open google drive if needed", "for copy"). That thread began copying the Drive folder `FH6 WheelDash v2 - 4K Masters\solaris_warp_core\` to the FH6 drive at 16:25 UTC: its `references\` folder to `D:\FH6\dashes\solaris_warp_core\research\references\`, and everything else to `D:\FH6\dashes\solaris_warp_core\masters\google-drive\`. On Drive the folder held: `references`. Each file is checked by SHA-256, and no source is moved or deleted; the result is in `D:\FH6\INDEX.md` and `D:\FH6\shared\copy-manifest-drive-*.tsv`. This entry replaces the "Drive not mounted" and "unverified" notes about Google Drive in this dash's four files: look in those two `D:` folders before treating a Drive master or reference photo as missing.

### 2026-12-16 · Coil sprites v2 pass the asset gate
The v1 coil sprites clipped (p95 0.55 to 0.69) and had only the rest key. v2 renders the hoop back, hoop front and end winding under a soft studio at the rest key and both G-swing keys, grades them under a 0.12 knee towards a 0.32 ceiling and dithers them before 8-bit: static p95 0.155 to 0.177, max 0.31, no pixel over 0.35. Tools · Asset check: PASS (Check 1; the titanium photo check is not assessed, no real photo in the library). Lead · Design: PASS for code, 5 of 5 yes, Q3 to be confirmed against live plasma at the direction check. Evidence: commits `557373cb`, `7208a8ee`; `D:\FH6\dashes\solaris_warp_core\review\plates_v2\`.

### 2026-12-16 · Striation tile v1 rejected, v2 queued
The SDXL striation tile v1 came out as tangled fibres running every way with an edge band, so the thread rejected it before the asset gate. v2 restyles a computed axial source (90 streaks along one axis, seamless) at denoise 0.45. The dash draws its striations procedurally until the tile passes both checks.

### 2026-12-16 · Kit build started
The scaffold is replaced by the dash: `model.rs` (the mirror field from ten loops with the end pair at 8.4009 times the current, the loss cone, the pinch law, the core level, the height and the idle-still advection, with the RESEARCH.md section 4 tests) and `mod.rs` (board r4 geometry, the coil sprites with the three-key crossfade, the filament in three layers with the trapped-fraction taper, the arc bridge, the twelve-pod strip on `update_split`, the cascade and the boot, the thermal cells, torque, power, the logo zone and the PINCH MODEL readout). The fuel tick of TASK step 7 is not drawn: board r4 has none.

### 2026-12-16 · Pod strip ruled out, board round 5

Asked early (orch-sci-fi, 10:11), Lead · Design ruled at 11:11 (`D:\FH6\dashes\solaris_warp_core\boards\r4_pod_strip_ruling_orch-reviewers\FINDINGS.md`): the 12-pod strip of board r4 is a row laid over columns that already carry the revs (RL1 no), and a 12-pod strobe across about 690 px fails RL13. The fix is option A: the strip goes, and the shift arc's 12 segments fill outside-in from both caps toward the gear on the per-car stages (0 ms attack); at the shift the arc closes and holds steady (RL20); at the limiter the arc stays steady and only the keystone over the gear (42 px or less) strobes, white-hot, never red; with the limiter off, the keystone stays as a dim ember (about 18%) that the shift picture lacks, so shift, limiter-on and limiter-off are three distinct pictures (RL4). Option B (hoop rims strobing) and option C (pods as injector ports) were ruled out. Board round 5 is drawn before the code changes.

### 2026-12-16 · Board round 5 passes, the rev arc in code
Board r5 (Penpot page `07 · SolarisWarpCore`, boards 01-04 edited in place, 05 build-up, 06 shift and 07 limiter off-frame added) passed Lead · Design's R0 at 5/5 (`D:\FH6\dashes\solaris_warp_core\boards\r5_review_orch-reviewers\FINDINGS.md`). The pod strip is gone from the code: `draw_rev_arc` draws the twelve segments on the arc's circle (10 px band, about 35.6 px each, 5 px gaps, a 36 px crown slot), lit outside-in from `ShiftLights::update_split`; from the shift point the two halves close in the shift lamp, steady; the 30 px keystone in the crown is dark titanium until the limiter, where it alone follows the strobe (white-hot on, 18% ember off, the breath with reduced flash). Carried to verification: no gear pulse while the keystone strobes (RL20), the flash audit over at least 21 frames, the rims' static p95 at or under 0.20, and no stray pixels at the caps.

### 2026-12-16 · Striation tile v2 passes, loaded in the dash
Tools · Asset check passed the v2 tile at `a0512aa9` (Check 2: axial, seamless in x and y, no cobweb; the 1 px hairlines are 0.13% and read as filaments). Lead · Design passed the 1:1 look with one term: map it as a multiplier of about 0.70 to 1.0, because the full range would cut the filament into stripes (`D:\FH6\dashes\solaris_warp_core\review\plates_v2\striation_v2_look_orch-reviewers\FINDINGS.md`). `draw_striation` replaces the three procedural knots when the file loads: one multiply pass over each filament's sheath, the tile at 1:1 (1024 px), each column on its own slice, scrolled up the column by the distance travelled and boost at a quarter of the knots' rate (idle stays still). The tint maps the tile's darkest stored value (sRGB 0.251) to 0.70 and its brightest (0.902) to 1.0, tested in `the_striation_tile_multiplies_between_0_70_and_1_0`. The knots stay as the fallback without assets. A10 and the range are checked on the direction-check render.

### 2026-12-16 · First code render
Built from `e5a7adba`, 17:19 UTC: the four states in both views, their crops and composites, and the 60-frame sequence. It lay only in the `mockups` folder of the worktree until Orchestrator · Sci-Fi copied all 187 files to `D:\FH6\dashes\solaris_warp_core\renders\code\2026-12-16_first_build_e5a7adba\` on 2026-12-22. The tyre cells are dark in it, because a fresh dash started them in the middle of their crossfade.

### 2026-12-22 · The tyre cells start at their step
A fresh dash, a change of the race flag and a resume snap the cells to their thermal step; a live change still fades over 100 ms. Test: `a_snap_shows_the_thermal_step_at_once_and_a_live_change_crossfades`. Evidence: commit `38238448`.

### 2026-12-22 · The striation tile's PASS taken back
Tools · Asset check withdrew the PASS of the striation tile v2 (check A12): the seam step of asset-forge had damaged every ComfyUI tile made since 2026-11-27. The mended step is `c8eb8d7b` on `main`; the tile is made again. The coil sprites stand.

### 2026-12-22 · `main` and the film's light merged in
`main` at `b8cab59e` (merge `87c88ca1`; this dash's AGENTS, SKILLS and TASK pages come from `main`) and `claude/tools-blender-film` at `3195aff7` (merge `717dd221`). 18 of 18 dash tests pass on the merged code.

### 2026-12-22 · Five questions on the first render
Measured on the pictures of 2026-12-16, sheet `D:\FH6\dashes\solaris_warp_core\renders\code\item1_first_render_vs_board_r5_five_questions.png`. (1) The streaks cannot be counted in either column: inside one flat band the light changes by 2% at most, by 5.6% while they move. (2) The coils' static p95 is 0.155 at idle and 0.144 at cruise, max 0.274: inside the cap of 0.20. (3) At idle 31 of 380 px of plasma show, in the lowest gap only, peak 0.149. (4) The arc lights from the caps inward, one segment a side from frame 21 of the sequence, closed at 27. (5) On the limiter only the keystone changes, 0.93 on and 0.06 off, three frames each; arc, gear, speed, power and torque stand still. Beside TJX's film the coils are a no: thin grey rings without an opening.

### 2026-12-22 · Orders and answers for board r6
TJX, about 22:09 UTC, in the chat of Orchestrator · Sci-Fi: "keep going with solaris". That chat then ordered a look test of one coil column before the board, and answered the open questions in `D:\FH6\dashes\solaris_warp_core\look\film_2026-12-22\ORDER-r6.md`: boost drives the coils (a theta pinch, the width goes as 1 ÷ √B, the end values stay), the closed arc is `#FF53A0` with the build-up at 50%, the N at idle stays at 72%, no compact layout on r6.

### 2026-12-22 · The squeeze law, the start-up and the look test's recipe
`model.rs` has the coils' squeeze (field, width, temperature), the plasma's light on a coil, the bow between the windings and the streak step, each with tests. The start-up plays once: a race frame spends it, so closing the OSD no longer hides the plasma. 22 of 22 dash tests pass. The recipe has one coil column as one scene in twelve finishes, set `solaris_warp_core` with `--only column_look`; its ten geometry tests pass, among them the 10.75 px opening of every hoop and the film's lights at the film's places on the screen. The job was put in the card's line at 23:00 UTC.

### 2026-12-22 · The steady limiter style, and what the dash stands on
GitHub's check of `dcf42b77` failed on one gate: in the steady limiter style nothing may move, and the keystone still breathed, because the dash passed the old `reduced_flash` flag. It now passes `FrameInput::limiter_style` (strobe, breath or steady). Test: `the_steady_limiter_style_has_no_dark_frame_over_a_limiter_hold`, red before the change and green after it; 23 of 23 dash tests pass. The recipe has a second file, `viewport.rs`: two grounds, the arc's body with twelve chambers of dark glass, the keystone, and the tyre lamps' blocks that hang on the tie rods. Its tests hold every word 24 px inside the ring; for that the logo zone and the squeeze readout move 23 and 40 px towards the columns.

### 2026-12-23 · The plasma's third drawing, and the ring sketched before it is rendered
The plasma drawn on the CPU has the light core of board r5 again, a thin bright skin and a top that goes out strand by strand, the core last. Orchestrator · Sci-Fi, 23:58: "both my points are met, yes"; the left skin at full boost (1.7 times its trough, asked 2) is tuned with the coils in place. `D:\FH6\dashes\solaris_warp_core\look\plasma_2026-12-22\plasma_core_and_skin.png`.

`asset-forge --sketch` (branch `claude/tools-blender-film`, merged in) showed the ring before it cost the card a turn: in black titanium it had a tenth of the film's light, in bare titanium half of it and it was brown. All scenes of the look test now stand 1.5 stops higher, where the film itself stands (`column::LIFT`), in a cool dark titanium. The ring's median then is 0.037 against the film's 0.034, its peak 0.337. Each frame scene is a job of its own as well (`--only ground_ring`, `ground_edge`, `machine`). The ring is now three finishes: a satin flange with the film's railed border and 14 bolts, a dark groove, and a polished bead round the opening. The bead is the display's own rim and always stays; the flange is the outside frame that the driver can switch off (TJX, 2026-12-22 22:05, in AmgMbuxClassic's chat: "It doesn't always need a frame"). In the sketch the ring's p95 is 0.16 and the bead's alone 0.198, under the cap of 0.20. `D:\FH6\dashes\solaris_warp_core\look\column_2026-12-22\ring_sketch_beside_film.png`.

### 2026-12-23 · The first look test of the coil column: twelve ways in the film's light

Twelve columns, the ring, the bead and the arc came out of one job at 01:10 UTC. The hoops are open, the windings are turns and not a block, the plasma lights the metal beside it. Chosen: the round satin hoops of no. 2 (the machined rings of 4 to 9 and 11 look like polygons at 1:1, because their flat faces mirror the lamps in pieces) and the copper windings between cheeks of no. 9.

- Studs at the winding's outer edge cut the ends of the turns into a row of bright dots. They stand further in now, or are left out; the second look test shows both.
- A column with a light of its own looks the same left and right. Both now stand in the light of the whole dash (`Rig::film(1240)`, aimed at the dash's middle).
- The arc ran bright into the winding. The windings are in the arc's scene now, there but unseen, so its ends lie in their shade.
- The plasma's skin on a squeezed column: a brighter edge alone lifts the gap beside it as well, because the wall glows inward too. A steeper wall does it (exponent 1.35 + 1.1 × (1 − width ÷ 40)): at least 2.0 times the gap on both sides from 40 to 22 px.
- Measured: ring p95 0.161, arc 0.076, column 0.206 (cap 0.20, so the finish of the final plate takes it down). `D:\FH6\dashes\solaris_warp_core\look\column_2026-12-22\`.
