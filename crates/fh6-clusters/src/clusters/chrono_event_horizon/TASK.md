# ChronoEventHorizon: task

## Now

- 28 December. The 84° contour test now covers both edges of the near band and the lower bowl at mass 1. This checks the existing projection before clipping. The 15 pods belong to the earlier comparison build. The six R10 decisions below remain open.

- R10 preflight on 23 December. All nine jobs passed for c6dfddd4 on 51302139446. Median light at the inner arch is 0.58931 versus the Blender plate at 0.61927 on 1,201 rays. The prior reading was 0.767. The old overlay remains in code.
- See boards/r10_codex/study360 and review/codex-20261223/fit362.png. The 26 private study frames passed 335 contrast zones. Minimum gear contrast 7.7, speed 9.7, printed index 2.6, unit 2.8 and G 4.6. All 26 stay in the envelope. The single white cue changed a 37 by 37 area at threshold 0.001. Fixed widths for N, R and 10 cleared 12 px at zero rpm. These are design measurements only. R0 is open.

- 23 December, third optical study. The second set at 4b7d9787 passed all nine checks in run 51295723958. The inner median rose to 0.767 against the plate at 0.619. The band test also found a narrow light from the inverted image in front of the disk. See arch-4b7d9787.png and band-4b7d9787.txt in review/codex-20261223.
- The third profile lowers the white core and resolves the underside into unequal strips. Omit the occluded parts from the bloom source before the cover is painted. Twelve focused tests, 19 dash gates and strict Clippy passed locally. Keep the overlay for comparison until the R10 layout decision.

### Earlier studies

- 23 December, second disk study. Check 51292860608 passed all nine jobs for 0a4b1141. The live crown stayed continuous on 1,201 rays. The inner median was 0.298 against the Blender 0.619 and the green bands looked too wide. The earlier overlay also runs past the right of the nominal envelope. See the 1:1 comparison in review/codex-20261223/arch-0a4b1141.png. The R10 board must resolve unit placement and protect the full numeral width.
- Keep the first run intact. The next profile puts narrow emitting regions between broad lanes of dim gas. With 38 primary lanes and eight secondary it reaches 11,102 points before a cut, and at most 11,286 including all cuts. See gas296.log. Worst sag 0.091 px and scale error 0.002998. Recheck the renders and static coverage.

- Stage: first build, optical comparison pending
- 23 December. The four failures at 1702df6e are reproduced on GitHub in run 51290573130. Whole strands lost 2,700 items in the first top-gear capture, and 39 of 40 frames changed in Steady. The filled disk cleared the three capacity failures. Passing the actual limiter style cleared the fourth. Local dash_gates now has 19 passes.
- The first gas tests measure a 0.084 px maximum chord error on the dense source and a 0.001999 fraction error in the cut. Both images and the black cover use 9,348 polygon points before clipping. At most 36 lanes split once with four extra points each. The rim is 259.80 px high at m = 1 and 279.11 at m = 1.15. See review/codex-20261223 under the dash for gas278.log and dash280.log.
- On the branch, not on `main`: the first build `9e6f25d2` (2026-12-16 11:03 UTC). Its post records 7 dash tests, clippy, fmt and `dash_gates` 15 of 15 passed, and 0.20 ms GPU at p50. It is the last post, P6 at 13:05 UTC.
- Saved the unfinished filament changes in `59350f7b` on 23 December. The earlier stage 4 clearance covers only the Blender disk reference. It does not cover the proposed panorama or funnel.
- The 16 December render of that change exhausted the 16,384 point budget after 2,340 strands. It misses whole sections and contains bright joins. Its performance readings are invalid. Keep its failure record as the regression case.
- Passed: board r9 (Lead · Design, 2026-12-09); the lit-disk reference plate (Asset check and Lead · Design, 2026-12-16). The direction check has not run.
- Ruled on 2026-12-22 (Lead · Design): the fifteen pods go; one ComfyUI asset for every cluster, no exception; where the limiter strobes and in what colour; the limiter hold comes from the kit (available in `fh6-kit`).
- The build remains on the dash branch. The merge from 61c273fc brings the current top-gear rule, limiter hold, tile validation and CI.
- Needs: the 3070 (items 1, 3, 4, 5), Penpot and a review (item 2), then WSL goldens and a panel seat. Builds and tests run on GitHub, so no local build slot.
- The seam fix c8eb8d7b is present. Keep the earlier rejected grain studies as references. The panorama and funnel wait for the R10 decision.
- These pages were rewritten on 2026-12-21 from `9e6f25d2`, and on 2026-12-22 with new measurements. The old ones are in `D:\FH6\dashes\chrono_event_horizon\archive\pages_2026-12-21\`.

## Next action

Complete the six start-up and gear-change frames. Keep the idle contrast checks and the fixed zero-rpm gear widths from study360. Prepare the native Penpot layers and the six design comparisons for R0, with the sky still a proposal.

For the proposed falling point, compare the first two samples against the gear with its full black stroke. Record the visible core separately from the halo. Include tenth at zero and at idle. Recheck the MPH label against the right edge at x = 2640. The earlier comparison build spills beyond it.

## Left, in order

Items 1 and 2 run side by side. Each gate is asked once, with everything in it.

### 1. The disk as glowing gas
Lane: the 3070
In the render of 2026-12-16 the disk is a field of short sticks with black between them; the left tip shows stacked chevrons, the inner arch is a thin broken line and the underside is a polygon. Rebuild `Disk::build` and `draw_disk` by the five steps in SKILLS.md, "Reuse". It needs no board: shape and colours are those of the passed plate. The lane is needed for one still at the end.
Done when: the tests hold that no chord is more than 0.1 px off the curve at m = 1.15, that the light ends at the rpm share within 0.5 % on every lane, and that no state sends more than 12,000 points; and the still, at 1:1 beside the plate and NASA's still, shows no lane end and no facet between 30 and 150 degrees, one white inner edge without a break, and over 90 % of the left half of the lit arch above 0.02.
- Done: no

### 2. Board r10, everything open in one R0
Lane: Penpot, a review
- The four rev states without pods, with the closed loop at the shift and the strobe at the limiter mark.
- The numerals printed once on the outline of m = 1.15, outside the gas; 62 px are free over the arch there. The passed 8 measured 1.4:1 on the redline board; the rule is 2.5:1 at 960x540.
- The near band opaque; the logo and the driver's name readable at 1:1.
- In pairs, for the open questions below: the white, the underside, the strobe, the gear change in six frames.
- The start-up in six frames, and the G funnel with its sky.
- Schedule the separate 1200 × 540 compact layout after merge under the shared fit rules.
Done when: Lead · Design has answered every line of the R0, and the answers stand in a new section 13 of `RESEARCH.md`.
- Done: no

### 3. The funnel's two assets
Lane: the 3070, a review
After the R0, in one hold of the lane: the sky panorama in ComfyUI, then the funnel in Blender with three light keys. Masters go to `D:\FH6\dashes\chrono_event_horizon\masters\`.
Done when: Tools · Asset check writes PASS for both and Lead · Design has seen them.
- Done: no

### 4. The rest of the code, the first full render, the direction check
Lane: the 3070, a review
All that r10 settles, and what the first build left out, before anything is rendered: numerals, loop, strobe, gear change, funnel, boost on the photon ring, start-up, dimming pad, compact box. The pods, their path and the disk's dimming go; the gear no longer pulses on the limiter; loop and strobe follow the top-gear rule.
Done when: each is in the code with its test, or dropped with its reason in `RESEARCH.md`; F1 to F15 in `HANDOVER.md` are answered on the new render, F12 as void; GPU stays under 0.5 ms; the check is posted.
- Done: no

### 5. Verify
Lane: the 3070, WSL goldens
Done when: the live bench is in budget active, parked and dimmed; the blind read passes; the flash audit passes on the held limiter and on a sequence above 103 mph; the gear holds 7:1 with the scrim at 0%; the matrix row is updated; the goldens match twice on WSL lavapipe.
- Done: no

### 6. Handover, closing review, panel, merge
Lane: a review, a panel seat
Done when: every closing line is answered, the panel has run, each confirmed finding is fixed, the GitHub check is green on the head that merges, and `MERGED ChronoEventHorizon` is posted.
- Done: no

## While you wait

- Write the tests of item 1 before its code: chords, end of the light, number of points, numerals on the same pixel at idle and on the limiter.
- Write `motion.rs` from the motion plan without a `Painter`, with tests at 60, 120 and 144 Hz: the hold on the limiter, the loop that opens 120 rpm lower, the falling knot, the six sectors.
- Put the figures of 2026-12-22 from AGENTS.md into `RESEARCH.md`, and list there where we leave the physics: the underside at 0.55 and only to 6 r_s, the beaming exponent 0.512, no red or blue shift, a disk of fixed size.
- Make the evidence sheet: NASA's still, the plate, board r9 and the newest still at 44.26 px per r_s, cut at the arch top, the left tip and the bowl.
- Write the recipe for the panorama and the funnel, without a render: prompt, seed, profile, three light keys.
- Draft the handover lines for F12 and the two assets, and the row for `docs/TELEMETRY_USAGE_MATRIX.md`.

## Open questions

All six go into the R0 of board r10.

| Question | Who answers | Since |
|---|---|---|
| May the strobe be two mirrored hot spots beside the gear, in the black gap where the loop ends (44 px wide at full revs)? Rule D puts one piece at the limiter mark, up to 488 px right of the gear | Lead · Design | 2026-12-22 |
| Does the white run out to the left tip (F9, board r9), or stay within 6 r_s of the hole, as on NASA's still? | Lead · Design | 2026-12-22 |
| May the underside have the disk's full brightness? Lensing does not dim light: 0.32 against 0.32 on NASA's still, 0.16 against 0.62 on the passed plate | Lead · Design | 2026-12-22 |
| Gear change: a knot that falls into the hole, or the brief's step back by one sector? | Lead · Design | 2026-12-22 |
| May the G funnel be the part that mirrors the ComfyUI panorama (rule B)? The disk itself takes no texture | Lead · Design | 2026-12-22 |
| Is the flip of the bright side with the yaw rate dropped for good? It would have to reverse the orbit | Lead · Design | 2026-12-22 |
