# ChronoEventHorizon: history

Append-only, dated, oldest first. The dash's thread adds an entry at every milestone (board version, render version, review, panel, merge, TJX's words). Nobody rewrites an entry.

## Log

### 2026-11-22 · Phase 7 setup
Commit `33dcc78a` ("Phase 7 setup WIP: catalog, 48 scaffolds, registry, review harness, per-cluster tooling, shared helpers in progress") is the first commit on `main` that touches this dash's module. It was one of the Phase 3 catalog's 48 dashes (catalog row 22).

### 2026-11-28 · Code re-cut
Commit `2d1f114a` ("Code re-cut: 72 dashes in 9 categories, 24 new scaffold modules") placed it in the Sci-Fi category as build #19, with the scaffold `mod.rs`, `spec.md`, `README.md` and the empty recipe. The four scaffold goldens on `main` show the under-construction frame (their commit date is not in the sources).

### 2026-11-28 · Pre-build library
Commits `f8f65dde` (batch 2: manifests, READMEs, 1:1 sprites), `e59abb14` (batch 3) and `ecc75e5e` (batch 3b re-render) produced the kit in `assets/clusters/chrono_event_horizon/prebuild/`: the ComfyUI texture `accretion_shear_filaments` (seed 190001). RESEARCH.md §8 names the source as PR #18 (`claude/project-thread-ib67x9`); the merges `796a0c62` and `77339b13` into that branch appear in the module's log.

### 2026-11-28 · Pre-research
Commit `6459ac73` ("Pre-research: ChronoEventHorizon, GlyphDotMatrix, Gt7CockpitPro, ChronoMultiverse, LiquidMorph, BugattiTourbillon") wrote `RESEARCH.md` from the thread "Research the upcoming dashes ahead": benchmark Gargantua (James et al. 2015); the maths row checks (b_c 2.598076, α(100 r_s) 0.020300); 78° does not give 1100 × 190; the arch reaches 316 px at m = 1.15; the near side crosses the gear; two LIBRARY GAP lines (an image table, a shear flow map).

### 2026-11-28 · Catalog brief corrected
Commit `f21404ad` ("Cluster catalog: sweep the pre-research corrections into each brief and spec (57 dashes)") added the "Checked by pre-research" line to the brief.

### 2026-12-01 · These four files written
By the thread "Dash docs + FH6 drive", after TJX's "im saying make a thread for skills.md, agents.md history.md task.md for each dash with all research and assets we are storing all assets and work on the external fh6 hardrie i auth this" (2026-12-01, that thread). No dash thread, branch or pull request exists for this dash. Local work found on the PC: none, so nothing local to copy. `D:\FH6\dashes\chrono_event_horizon\` holds `research\` (README.md, RESEARCH.md, spec.md), `masters\prebuild-worktree\` (the kit sheet, two computed maps and a black chrome ring swatch), `renders\goldens-main\` (the four scaffold goldens) and an empty `boards\`. The audit of 2026-12-01 has no section for this dash.

### 2026-12-01 · Google Drive masters folder checked and copied to the FH6 drive
The Google Drive desktop app was mounted later the same day (TJX, 2026-12-01, in the thread "Dash docs + FH6 drive": "open google drive if needed", "for copy"). That thread began copying the Drive folder `FH6 WheelDash v2 - 4K Masters\chrono_event_horizon\` to the FH6 drive at 16:25 UTC: its `references\` folder to `D:\FH6\dashes\chrono_event_horizon\research\references\`, and everything else to `D:\FH6\dashes\chrono_event_horizon\masters\google-drive\`. On Drive the folder held: `comfyui`, `hero_prebuild_chrono_event_horizon_black_chrome_ring_swatch`, `prebuild`, `references`. Each file is checked by SHA-256, and no source is moved or deleted; the result is in `D:\FH6\INDEX.md` and `D:\FH6\shared\copy-manifest-drive-*.tsv`. This entry replaces the "Drive not mounted" and "unverified" notes about Google Drive in this dash's four files: look in those two `D:` folders before treating a Drive master or reference photo as missing.

### 2026-12-16 · Lit-disk Blender reference plate (P4)
The build chat (one chat per dash, TJX 2026-12-16) took the dash from board r9 confirmed and the ComfyUI grain rejected (RESEARCH.md §12.7). The recipe gained `LIT_DISK`. Blender renders the disk as emissive meshes placed at the exact Schwarzschild primary and secondary images. The solver reproduces §4's table to 4 figures: ISCO top 3.3538, bottom 0.6249, secondary top 2.6336; 12 r_s top 6.7527. The plate also shows:
- the black shadow and the photon ring;
- procedural lanes sheared by Ω ∝ r^(−3/2);
- Page-Thorne flux;
- intensity-only beaming with the left side approaching;
- a deep-primary → #00F5D4 → white ramp with no hue shift.

Three 4K frames were rendered on the 3070 under gpu-lock: a 3x hero, the cockpit frame at m = 1 lit, and the same frame at rest. The masters are in `D:\FH6\dashes\chrono_event_horizon\masters\chrono_event_horizon_lit_disk\` with params and SHA-256 sums. It is a reference plate only, with no runtime file. Rest frame: p95 0.036, p99 0.074. Filed for stage 4 with Asset check (INBOX row, 09:18 UTC) and Lead · Design (`reviewers\requests\20261216-0918_ChronoEventHorizon_plate_stage4.md`). P4 is posted.

### 2026-12-16 · Stage 4 passed; Lead · Design's (a) applied (P5)
Asset check passed the plate (Check 1, `tools\asset-checks\chrono_event_horizon.md`): the rest frame's static max is 0.171. Lead · Design passed it as the code's reference with (a) taken, and the mild beaming (b) is kept. At the white-hot inner arch the lanes read "like combed silk or silver". (a) fades the lane contrast as the light goes white: `core_fade` 1.4 makes the grain fully smooth at whiteness ≥ 0.71, and the smooth level `core_level` 0.28 sits near the grain's mean, so the inner ~1.5 r_s and the approaching tip melt into one emissive core while the teal body keeps its lanes. The lit frames get a softer bloom (strength 0.7, threshold 0.8). The rest frame is unchanged because its whiteness is 0. Half-res test: tip mean 0.54 → 0.71, inner arch mean 0.19 → 0.24, background max 0.0000. No new stage 4 is needed because the anatomy did not change.

### 2026-12-23 · Saved the pending pass and reconciled the handover

Preserved the unfinished subdivision and soft light changes as 59350f7b and synced the branch with 61c273fc. The December 16 note that this pass was green is superseded. Its render ran out of points and the rounded joins added bright beads. The original stage 4 approval covers the disk reference, while the current rules require the separate panorama and funnel. Keep the R9 reference and the 300 weight speed for comparison. The next work is the point budget and true outer edge, alongside the R10 board. No new render of the partial pass.

### 2026-12-23 · Continuous lensed disk

GitHub check 51290573130 at 1702df6e failed four dashboard gates. The first high-rev top-gear frame dropped 2,700 items. Three of those gates passed after replacing the strands in mod.rs with the shared contours in gas.rs. The fourth revealed a separate issue. Steady was reaching the old lamps as the Breath setting. Send the full limiter style instead. All 19 local gates then passed. The 11 tests of this instrument include the measured sag, the rev cut, the static light level and the true outer edge at two masses. See gas278.log, dash279.log, dash280.log and 1702df6e-exes.log under review/codex-20261223. The visual comparison and R10 decision remain open.

### 2026-12-23 · Emission profile

The first complete geometry at 0a4b1141 passed all nine jobs on GitHub. At the reference inclination, probe_arch.py measured 99.934 percent of the live left arch over 0.02 but the white core had a median of 0.298. The nominal Blender disk measured 83.086 percent and 0.619. The two masses differ. See 0a4b1141-arch.json and arch-0a4b1141.png. The proof had four normal states and both holds. No timing result is claimed from the light lane.

Use distinct physical radii for the thin emission peaks and their dim surrounds. On the first try the fixed R9 lights moved to a closer contour and the span was 726.71 px, below the 730 px minimum. Restored their exact reference radius. The 11 tests pass with 684 panels, 11,102 points before clipping and a maximum of 11,286 with cuts. See gas295.log and gas296.log. The final light layout is still a design question for R10.

### 23 December 2026 · Inverted light behind the foreground

The comparison at 4b7d9787 showed a thin ghost on the foreground band. Painting a dark cover after the lower image hid the line itself but left the offscreen light source. For each lane the new tables find both crossings of the polygon, then bisect each entry and exit. A test samples five positions across every gap, including both edges, to keep visible parts of the image. The lit core was also above the plate, so the gain changes from 1.16 to 0.94. The lower image now resolves three thin filaments. See gas315.log, dash315.log and clippy315.log in the private review folder. The visual comparison is still open.

### 23 December 2026 · Envelope, glare and the tenth gear

The third live exposure at c6dfddd4 cleared all nine checks. The contour study uses the full, offset cockpit envelope from tokens.rs. The first typography pass missed 30 of 179 zones and the second missed eight. Study356 resolved the scale. Tenth at idle was still within 2.96 px of the photon ring. Study360 kept cap 160 with a narrower double digit and a small reduction in the widths of N and R. The minimum measured gap became 12.38 px across 26 frames. See fit360.txt, study360/read/glance.csv and fit362.png. Pending design and motion work is listed in TASK.md.

### 28 December 2026 · Contour check and the proposed falling point

Recovered the three mass-1 contour checks from the earlier optical study. They use the same projected boundaries as the comparison build. No colour, clipping or layout changed.

The 26 R10 registrations are static. Projecting the proposed path onto those gears hides the first core completely in four cases with the glyph fill alone and in fourteen with the 9 px outer knockout before horizontal scaling. At the second sample, idle tenth and zero-rpm tenth still hide part of the core. Check the actual motion before selecting the point or the sector. Keep the panorama, funnel and all six R0 decisions open.
