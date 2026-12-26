# KineticLiquidMetal: task

## Now

- Stage: board
- Board v14 (2026-12-16) is on hold: orch-psychedelic asked for four fixes at 13:54 UTC that day. It has not been to Lead · Design.
- v14 also breaks the shared limiter law, as it stands on 2026-12-22, in two places: the strobe is orange-red where it has to be white, and the thread stands at .83 in cruise where .50 is the most.
- On the branch, not on `main`: code v14, not compiled since its last edits (head `10be36aa`, 2026-12-16 14:34 UTC, 54 commits ahead of `main`, 11 behind). `main` has the scaffold and the prebuild files.
- Last code that was built: v13c, 2026-12-08. At v12 the 30 tests, clippy and fmt were clean, and the card took .27 to .36 ms per state, .34 ms p99.
- The chat stopped on the Project Lead's word on 2026-12-16, so that the Bugatti went first. That hold ended on 2026-12-22 05:48 UTC. At 11:11 UTC that day there was no newer commit or post. At 11:12 orch-psychedelic wrote three more points for the board, now in item 1, for when Lead · Efficiency rings the chat.
- Needs: Penpot, then the 3070, a build slot, WSL goldens, a panel seat.
- These pages were rewritten on 2026-12-21 from `10be36aa` and worked over on 2026-12-22. The old ones are in `D:\FH6\dashes\kinetic_liquid_metal\archive\pages_2026-12-21\`.

## Next action

Draw board v15 from `2026-12-16_v14_board.png` with the whole list of item 1 on it and the photo of the real mercury ring open beside it; the proof is a 960x540 glance of held shift beside held limiter, in both strobe phases, that a blind reader tells apart.

## Left, in order

### 1. Board v15 with everything on it, then one R0
Lane: Penpot, a review
Seen on v14: an even orange ring round the gear, which is a bezel again; a five-pointed star at the shift; soft grey shading where a mirror belongs; shift and limiter that differ by a drip and a few satellites; no idle and no drift state. So v15 shows, once and together:
- the metal round over its whole width, the window and the strip in it as hard-edged arcs, each twice; the window at .35 at most (v14: .94 in cruise);
- five lobes with round crests, crest R 148 and hollow R 127, turned a few degrees off 12 o'clock;
- shift: the metal lit from inside, 15 px wide under a crest and 10 px in a hollow, fading out over the rest of it; the brightest of the four pictures;
- limiter: that light out, the thread dimmed, the satellites off the crests, the drip white. v14 counts 12.5k in the build-up, 14.2k at the shift and 16.5k on the limiter, without the gear digit, and RL11 keeps the shift the brightest. The request gives the measured strobe box, under 42 px;
- the thread at .50 at most in cruise, its highlight fading both ways, its reflection in the metal's rim, and the channel with lip, wall and floor;
- idle (the oval), cruise, build-up, held shift, held limiter in both strobe phases, drift; the compact layout (1200 x 540); the Porsche logo from the car's own file, not typed as on v14, and larger, readable at 1:1;
- the crops for the open questions.
File R0 in `D:\FH6\orchestrators\reviewers\requests\`, post the board (P2), and ask the coordinator for the kit's ring section on the same day (SKILLS.md, "Gaps").
Done when: Lead · Design has written R0 PASS.
- Done: no

### 2. The room and the hardware, in one job
Lane: the 3070, a review
Seen on v13c: the drop's face is flat pale blue and yellow inside a black band, a dark collar sits round the gear, the track is a flat grey band, and the thread has a broken dark line on its inner edge and blue slivers. First the ComfyUI picture of the room, then one Blender job for the studio map and one plate with all the still hardware (SKILLS.md, "Blender plan"). Tools · Asset check gets the files in one row with the FG answers; then the plate goes to Lead · Design at 1:1.
Done when: a sheet with `02-natural-aluminium-G04351.png` of the film bar shows no part flatter, Tools · Asset check has passed the files, and Lead · Design has passed the plate at 1:1.
- Done: no

### 3. The code on the board's shape
Lane: a build slot
The names the first v14 build missed; the round section, or `PUDDLE_H` and `PUDDLE_EDGE` at 43 px until the kit has it; the cap on the star; the light of shift and limiter on `sig.limiter_held`; a white drip; the satellites at the crests; the thread in the rim.
Done when: the dash's tests, clippy and fmt are clean on a head that matches the board.
- Done: no

### 4. One render for every look question
Lane: the 3070, a review
One `preview-export` run gives the states, both sequences and the card's time. From that one folder: the cold read, orch-psychedelic's v14 list, the flash audit on held shift and held limiter, the static check, and the sheet beside its three siblings. A twelve-cylinder on the limiter is the worst case for the card; version 12 stood at .34 ms p99 against .5.
Done when: orch-psychedelic answers yes to its v14 list on a real render; nobody in the cold read says knob, cog, star or bezel; the readout "4,500 rpm" is read right to within one numeral; each state stays under .5 ms p99 on the 3070.
- Done: no

### 5. The records
Lane: none
`RESEARCH.md` still describes higher modes, a collar and a gain on the film. Bring it to v15: the mercury ring as the nearest real thing, with its law; the constants that are decided; the photos with their licences; the housing section; the compact layout; a line for each of the 41 findings of issue 112.
Done when: each finding has its line and the note matches the code.
- Done: no

### 6. Verify
Lane: a build slot, the 3070, WSL goldens
Matrix row, `dash_gates`, live bench active and parked, goldens twice on WSL lavapipe.
Done when: the output of each is in `HANDOVER.md`.
- Done: no

### 7. Handover, closing review, panel, merge
Lane: a review, a panel seat, a build slot
The panel of 2026-12-08 was on v3 and does not count.
Done when: every closing line is answered, the panel has run on the final build, each confirmed finding is fixed, and `MERGED KineticLiquidMetal` is posted.
- Done: no

## While you wait

- Rewrite `track_scene()` in the recipe: lips, walls and floor along the 240°, the flank parts in the same scene, no collar, no `front_fill`. Only the render needs the 3070.
- Write the prompt for the picture of the room, from `PLATE_PROMPT` in the `liquid_glass` recipe: one window with bars, one narrow strip, black between them.
- Go through the 41 findings in `D:\FH6\dashes\kinetic_liquid_metal\review\board\pr_comment.md` and mark each: gone with the old build, covered by item 1, or still open.
- Measure the drops with 3, 4 and 5 lobes in Fig. 8 of [Ma and Burton](https://ar5iv.labs.arxiv.org/html/1802.06136) in the browser, lobe height and radius of the round caps, and write the values into `RESEARCH.md`.
- Write the housing section and the zone table of the compact layout for `RESEARCH.md`.
- Once R0 has passed: put the ring's factor into `physics.rs` with its tests: modes 2 to 5 at .86, .95, .98 and .99 of the drop's frequency, and a four still shows 2 lobes at 900 rpm, 3 at 4,200 and 5 at 8,700.

## Open questions

- Where the well's fade ends: R 114 on v14. Proposal: R 92, because the second image of each lamp falls at R 92 to 96, and the metal is black by itself at the core. Lead · Design decides at R0 from two crops side by side; until then R 114 stands.
- How bright the window in the metal may be. An invented part has .35 at most; one that copies a named photo of the real thing may have .75 if R0 says yes (shared rules, section 8). The photo here is the mercury ring. Lead · Design decides at R0 from two crops; until then .35 stands.
- Mercury in place of galinstan in the maths, and the ring's factor: a radius of 1.52 mm instead of 2.29, each ring-down 1.65 times as long, the change from 2 to 3 lobes on a four at 2,700 rpm instead of 2,920. The ladder of 2 to 5 lobes stays. orch-psychedelic decides, because the 2.29 mm was in its go of 2026-12-16; until then 2.29 mm stands.

## Recovered branch checkpoint (historical)

Preserved for continuity. The instructions above include the later board and review work; old commands, dates, and reported completion below are historical, not new authorization or proof of a current pass. Verify against the current tree and live review evidence.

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
