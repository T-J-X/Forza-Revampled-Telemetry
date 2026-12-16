# KineticLiquidMetal: task

Rule: from 2026-12-01 the dash's own thread ("Build KineticLiquidMetal dash") owns this file and keeps it current; each item has a "Done:" line that is yes or no.

## State on 2026-12-01

- On `main`: ◐ in progress; `mod.rs` is the scaffold, the goldens are the scaffold's, the prebuild kit is in `assets/clusters/kinetic_liquid_metal/prebuild/`.
- On the branch `claude/project-thread-nrluim` (draft PR #16, head affdf34d): `RESEARCH.md`, `physics.rs` with tests, the blob module v3, `track.png`, a draft `HANDOVER.md`.
- Penpot: blob boards v2 (4 states and the motion notes). Renders: v3 of 2026-11-29 in the branch worktree and on D:.
- Direction check v3 half done: cold look, cold reviewer and six panel seats recorded; the checker, the decision and the post are owed.
- The thread is paused by the coordinator ("Pace, 3 at once") and resumes only on its message.

## Audit 2026-12-01

From `D:\FH6\audit\2026-12-01\findings.md` (crop of 2026-11-29); each is an item below:
- The liquid-metal knob is the one strong part (keep it; item 4 makes it read as liquid).
- The rev arc is grey with a thin highlight; where the fill ends is hard to see (item 9).
- LAT G, LONG G, SLIP and speed are bare text; the BRK bar is an empty outline (item 10).
- The shared concept skeleton: a gear lens in the middle, speed as plain text on the right, beads above, a wordmark below (item 10).

Design sign-off issue: not opened yet (2026-12-01)

## What is left, in order

### 1. Run the owed panel checker
Run `review-panel-checker` once on the six v3 seats' findings (branch `HANDOVER.md`, "Review panel (direction check, v3)"), with the thread's notes for the checker. Record each finding as confirmed or not.
- Done when: `HANDOVER.md` holds the checker's answer for every seat finding.
- Done: yes (2026-12-08)

### 2. Decide and post the direction check
Write go, go with changes or no-go with each finding and what is done about it, then post `DIRECTION CHECK KineticLiquidMetal` once, with the Penpot page name and board IDs.
- Done when: the decision is in `HANDOVER.md` and the post is in the thread.
- Done: yes (2026-12-08)

### 3. Make the oil film visible
Apply the film to the lit reflection instead of multiplying the whole dark mirror, and sample the table by normal or a rim row (or report the kit gap). Keep it a pastel sheen; colour only on the drop and the thread.
- Done when: `probe` on the drop at 1:1 shows hue bands without a stretch, and `04_drift_braking` shows them running sideways down the felt G.
- Done: yes (2026-12-08, v7b `D:\FH6\dashes\kinetic_liquid_metal\renders\2026-12-08_v7b\drops_1to1.png`)
- Note (2026-12-08, v6): the lit top is in (the dash's own studio with a front fill); the bands are not. Over mercury the film moves a channel by at most about 0.2, so the true film is a faint cast. Decide on the board: the true sheen, or a labelled gain.
- Note (2026-12-08, v7b): board `Blob · v7 · limiter fingers + film gain` chose a labelled chroma gain ×3.5 (RESEARCH, deliberate changes); the crown now moves uphill, against the throw. v7b 1:1 shows the bands on 01–04, and in 04 they lie on the bulge, sideways down the felt G.

### 4. Make the drop read as liquid, not a machined knob
Shade the drop from one polar outline r(θ); keep the bevel no wider than the points' inradius so no radial seam runs along a point; let the point count follow the pull (fix `from_n` staying at idle's 3 through frames 10–28, QA V21); keep the far-side points under the lean.
- Done when: 1:1 crops show no radial creases, and the counted points match the frozen ladder (3, 9, 13, 11 in states 01–04).
- Done: no. v14 (2026-12-16, orch-psychedelic's GO) replaces the ladder: a 2.29 mm puddle and a cap of 5, so 01–04 show n 2, 3, 5, 5 on the virtual four (board v14). The 1:1 crease check runs on the v14 render.

### 5. Build the limiter as the research and board specify
Fingering with the D ≈ 1.3 outline and satellites beyond the crests (their own pass, not inside the 26 px union); drive every drop input on the limiter from held values so nothing toggles at 30 Hz; keep the drop inside `TIP_MAX` with a test on the drawn outline so it never covers numerals 2 to 8; reduced-flash mode drops the 5 Hz drip pinch.
- Done when: `flash --frames 30-41` and `motion` show no drop change from the 50 rpm bounce, and `03_redline_strobe` shows fingers and satellites with every numeral clear.
- Done: no. v14 moves every limiter input to `Signals::on_limiter` (cue, satellites, drips, gear pulse) and makes the lit tip drip the one strobe (tests `the_shift_is_steady_and_only_the_limiter_strobes_lit_first`, `no_shift_cue_keeps_only_the_limiter_and_reduced_flash_breathes`); `flash` and `motion` run on the v14 render.

### 6. Gear leads speed
Gear cap 120 sits under speed cap 132; the family spec says gear 200, speed 104. Raise the gear (and draw it in a bloom layer as `HeroGear` asks) or log the departure with its reason.
- Done when: the 03 squint keeps the gear above the speed, or the handover logs the change.
- Done: yes (2026-12-08, v9b: speed cap 104 under the gear's 120, the family's 200 does not fit the 168 px boss; glance on 02 and 03: gear 16.6:1 at 0.79, speed 10.7:1 at 0.49)

### 7. Fix the glass boss and the static parts
Make the boss `OpticalGlass` or remove its static ring and lip arc; route every static part (boss rim p95 0.597, lip arc p95 0.670, logo p95 0.71) through `static_ink`; remove the literal `Color::WHITE` mixes (mod.rs 822, 946, 1027, 1049, 1095) and use palette roles, including the family's `primary` fresnel kicker.
- Done when: `visual-review static` over the four states and frames 10–59 keeps unchanged pixels at or under 0.20, and the module has no literal colour in `draw()`.
- Done: yes (2026-12-08, v8: `visual-review static` over 01–04 and frames 10–59, every static area p95 ≤ 0.155; no literal colour in `draw()`; the lip arcs and the logo go through `static_ink`). The boss is still a black core with a rim, not `OpticalGlass` (panel V19): it goes with the flank board (item 10).

### 8. Re-make the track, collar and grain
Re-render the track and collar in Blender with a metal material, lit chamfers, a contact line and G-swing keys; stop the black core painting over the collar (core radius `BOSS_R`); replace or regenerate the SDXL grain as a raw-material prompt and vet it at 1:1; ledger rows that name the models; masters and `ASSETS.md` in step, retired thermometer masters in `retired_thermometer\`.
- Done when: the track reads as metal at full frame without zoom and the 1:1 vetting note is in `RESEARCH.md`.
- Done: no. **WIP, unverified** (commit bc4dc54f, pushed 2026-12-09 on the Project Lead's word; paused until the Lead frees a slot). (2026-12-08, v13: board `Blob · v13 · track metal and collar` c434993a; track face now hero `anodised` black, finish spun, SDXL grain retired; Blender re-render on the RTX done, `track.png` and the dash's ASSETS.md updated, masters on D:; the collar is drawn again round the boss. v13b static audit: collar p95 0.191 with the gear masked, but its polished inner wall 0.247 at `COLLAR_LEVEL` 0.7. RESUME: `COLLAR_LEVEL` is now 0.55, untested; run v13c (tests, asset-forge tests, clippy, fmt, preview-export), re-run `visual-review static` with frames 10-59, check the track reads as metal at full frame, write the 1:1 vetting note in RESEARCH, then push. The v13c run was stopped for a PC restart.) **v14 (2026-12-16):** the collar is no longer drawn round the boss and `COLLAR_LEVEL` is gone (orch-psychedelic: the bay read as a chrome bezel); what is left of this item is the track's 1:1 vetting as metal, on the v14 render.

### 9. Make the tach thread readable
Give the thread a lit meniscus tip, set the blend to Normal before the shift stretch (it draws as a dull brown patch under Multiply), and make the filled thread distinct from the empty track (tip at least 3:1 in every state).
- Done when: the glance gate passes the thread tip in all four states and the cold reviewer can read the rpm from the thread.
- Done: yes for the glance gate (2026-12-08, v11: a lit meniscus crescent on the tip, board `Blob · v11 · thread meniscus`; tip 4.9, 5.5, 9.3 and 4.6:1 in 01–04; the shift stretch has been Normal-plus-screen since v4). The cold reviewer's rpm read runs in the closing review.

### 10. Give the flanks instruments of the same liquid
Replace the bare LAT G, LONG G, SLIP and speed text and the empty BRK outline with instruments made of the drop's own physics (for example the family's Z4 tilting pool for G, BRK filled with the mirror metal), on the board first. Labels at about 0.18 luminance; LAT G signed; no "+0.00" at idle; flanks pulled in about 60 px from the scrim edge.
- Done when: board and render show each readout in an instrument, and the audit's skeleton finding no longer holds on a `visual-review sheet` beside `VernierLoupe`, `VisionPetals` and `FaradayMandala`.
- Done: board and render yes (2026-12-08, v9 board, v10b render: G pool, metal BRK column, slip bead, labels at static ink, no "+0.00" at idle, flanks 50 px in). The `visual-review sheet` beside the siblings runs in the closing review.

### 11. Fix the bead strip
Coalesced bar no taller than 42 px with its glow (it is 51 px); unlit beads visible as the smallest dark beads; bead colours follow the research (silver, no colour change) or the change is logged; `StrobeClock::update(self.lights.over_shift(), dt)` replaces `Strip`.
- Done when: `flash` passes with the bar's glowing height asserted in a test.
- Done: yes (2026-12-08, v10: `Strip` runs on `fh6_kit::anim::StrobeClock`; `flash --frames 30-41` passes, tallest flashing area 35 px; `BEAD_SAG + BAR_GLOW <= 42` asserted; the palette's shift colours are logged as a departure in RESEARCH). **Superseded by v14 (2026-12-16):** the bead row is removed; the rev limiter is built into the metal (item 17).

### 12. Bring GPU under budget
v3: `03_redline_strobe` 0.675 ms, sequence p50 0.503, p99 0.958 ms. Split the blob (satellites, thread arc, bead bar), time each pass, measure the V12 worst case (33 pieces) and the parked state.
- Done when: every per-state GPU line and the sequence p99 from `preview-export` are under 0.5 ms, and the parked bench is under 0.5 ms.
- Done: no

### 13. Correct RESEARCH.md
Add a blob benchmark section with a feature table and a measured-value column; mark the thermometer and crown sections retired (line 47 still says the dash takes the crown); fix the film-law citation and tell the coordinator about `optics.md` [S46]; label the inferences; log the departures from the maths row (film stops at 300 nm after 2.25 s; smooth-union capsules in place of the metaball skin; `SLIDE_MAX` 16 px against 0.5 R); add `FaradayMandala` and `CymaticResonanceField` to the sibling check; copy the five research figures and a `SOURCES.md` to `D:\FH6\dashes\kinetic_liquid_metal\research\`.
- Done when: the research scout's findings 1–5, 9, 13, 14 and 18 are each fixed or logged.
- Done: yes (2026-12-08: the blob benchmark table has a measured v12 column; the thermometer and crown sections are marked retired; the film law cites Mysels via Aurégan and Deike, as `optics.md` [S46] does; inferences labelled; the departures (film stops at 2.25 s, smooth union, film gain, competing fingers, shift colours, `SLIDE_MAX`) logged; `FaradayMandala` and `CymaticResonanceField` in the sibling check; five figures remade from the v12 renders and `SOURCES.md` in `D:\FH6\dashes\kinetic_liquid_metal
esearch\`). Reference stills stay owed: downloading them needs TJX's approval.

### 14. Code hygiene from the Rust and QA seats
Recipe: `const { assert!(…) }` at line 429 and rustfmt from the repo root; mark `num_cylinders` unverified in the handover and the matrix row (fallback the virtual four); `G_HOLD` about 5 hundredths; fill the film table from `physics::film_rgb` in `new()`; test gear "10" in the boss and that an OSD close never replays a gear change; fix the stale doc comments (zone table, `TRACK_LEVEL`, film and Lamb comments).
- Done when: `cargo clippy -p fh6-clusters -p asset-forge --all-targets -- -D warnings` and `rustfmt --check` on the module and recipe are clean, and the new tests pass.
- Done: yes (2026-12-08, v12: the film table is computed once in `new()` when the asset is missing; "10" at 0.72 of the gear cap, measured in Exo 2 800 by `a_two_character_gear_stays_on_the_boss`; `a_rebuilt_cluster_never_replays_a_gear_change`; `num_cylinders` unverified in the module doc and the matrix (v8); `G_HOLD` 5; the zone table and film comments current; the recipe's const assert was already in place; clippy on fh6-clusters and asset-forge and fmt clean, 30 tests)

### 15. Report shared-code items to the coordinator
The Exo 2 MSDF notch in "4" and "9"; the `common::liquid` tilt law (vertical g, not longitudinal); kit support to sample a film table by normal.
- Done when: each is named in `HANDOVER.md` and sent to the coordinator.
- Done: yes (2026-12-08: HANDOVER "Shared items reported to the coordinator", and sent)

### 17. orch-psychedelic's GO of 2026-12-16 (v6 findings and the rev-limiter law)
The lobed silhouette read as a cog and came close to ChronoMultiverse; the numeral bay read as a chrome bezel; drop the oil-film gain; build the rev limiter into the mercury form (REV-LIMITER-SPEC). Then the final build, orch-psychedelic's R1–R12, its six-lead panel, and the merge by rule 16. PNG posts P1–P6 with rows in `D:\FH6\dashes\kinetic_liquid_metal\POSTS.md`.
- Done when: the v14 render passes the glance, flash, static and cvd checks, R0 and R1–R12 pass, and the panel's confirmed findings are fixed.
- Done: no. Board v14 posted (P1, 13:51 UTC, R0 requested); code v14 on the branch (Rayleigh n 2–5, the well, the film without gain, revs in the metal: split shift and limiter, `shift_lamp`, `update_on_limiter`); render queued on the RTX. **Stopped 2026-12-16 ~14:20 UTC on the Project Lead's word (Bugatti first):** the first v14 test build failed only on name resolution (the flank constants were cut with the bead constants; restored, unbuilt). RESUME after Bugatti's MERGED or the 12-22 reset: queue the v14 job again (tests, clippy, fmt, release preview-export on the build lane, then `preview-export --cluster KineticLiquidMetal` on the 3070 into `renders\2026-12-16_v14`), fix what the build reports, then visual review (glance, flash 30-41 with the 42 px box, static 10-59, cvd), P6 post, R1-R12 with orch-psychedelic.

### 16. Re-render, then finish steps 6 to 10
After items 3–14 go on the board and through ComfyUI and Blender, render a new version, then: goldens on lavapipe in WSL written and checked twice; `dash_gates`; the live bench with a scaffold baseline; the OSD live view (carousel, brand logo on car change, custom name); the product page; handover shots and the before and after pair; the closing review V1–V26 and the four audit skills; the six-lead panel and checker; `REVIEW PANEL KineticLiquidMetal`; the merge by AGENTS.md rule 16; cloud spend recorded.
- Done when: the Done rule of CATALOG.md holds on `origin/main` and `MERGED KineticLiquidMetal · <sha>` is posted.
- Done: no
