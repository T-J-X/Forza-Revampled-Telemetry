# McLaren 720S folding display

## Status on 23 December 2026

The corrected seats in ac18fab0 passed all nine GitHub jobs. The first lighting studies use the earlier source geometry. Transfer only the selected material and light values. See SKILLS.md for the controlled board pairs, the 0.50 pearl and the outstanding folded red check.

The first rim pass 254d5b39 is green. Use the later seated_sheets for all renders. They correct the backing visible past the outer edge of the bare bezel. Verify the fitted plate after lighting and before mounting it. The first two design archives are in the private master backup per message 394.

6502db09 passed all GitHub checks. Message 361 approved the Housing row for this dash. The working recipe adds four parallel rim sets. Switch the complete sets in place, including the open and folded faces during the turn. Keep the dial and black lip on the screen. Show both modes at full size with the plate request. The housing study lives under boards/v4_2_codex/seating361C. See TASK.md for progress on light and the folded carbon rail.

4976623b passed GitHub run 51200205929 with 58 local LCD tests. The later change to the shell restores the lower folded rail to woven carbon under the clear coat. It passed 12 local assembly tests. Keep the studio drawings of the old shell only for comparing light. Check a second render of the new face against photo 05 and the film.

Design has signed off Sport and Compact (v4.1) and Track and the narrow face (v4.2). The early Blender test on 5eaaab9a is too dark. The 3D car almost disappears behind the glass and the cowl loses its weave. Do not issue these plates. Look in masters/v42/film-5eaaab9a for the comparison to the film and in masters/v42/studio1 for the lighting trials. Paths here are relative to this dash's folder on the FH6 drive.

The new LCDs record drawing commands under tests. Their physical plates, the actual camera transition and the live installation are still open. An export of the old live theme cannot demonstrate these changes. Compact implementation follows the main merge. The new readout is shared during this change.

- The work build passed 57 scoped tests and Clippy for the cluster crate, all targets. See masters/v42/mc-lcd13.log and mc-clippy13.log. A recording device checks which groups drew. It gives no timing or picture.
- The older evidence in TASK was a 28 × 31 px flash and 0.130 to 0.214 ms on the GPU. Neither is a measurement of this assembly. Rerun on the actual release with exclusive access to the card.
- The first v4.2 blind storyboard read recovered speed, gear and shift state in 8 of 8 frames and the rev band in 5 of 8. The reader did not identify the make. Check again on rendered motion.
- Keep the original TJX pearl image and apply the shared logo gain once. No badge, text, tick, live red or lamp is part of a hardware texture. A car's logo remains selectable.

## Checks on the drawings

The earlier v4.1 folded cruise draft passed 6 out of 7 at 1.00. Mark 9 gave 2.4 against 2.5. Shift passed 7 out of 7. The comparison below held the 9 px measurement surround constant in output pixels. See masters/v42/scales/protocol/summary.txt. Each cell gives passes out of all zones, then gear and speed contrast.

| First drawings at 0.74 | Cruise | Shift |
|---|---|---|
| Cockpit | 21/24, 8.1 and 10.6 | 20/24, 17.5 and 13.4 |
| Hood | 15/17, 7.2 and 8.8 | 15/17, 13.9 and 13.0 |
| Compact | 10/10, 8.6 and 13.8 | 10/10, 18.9 and 15.3 |
| Folded | 3/7, 6.5 and 7.5 | 5/7, 11.9 and 12.4 |

The earlier failures include BEST, TRIP, the drivetrain, the folded gear and the narrow scale. The v4.2 folded cruise draft still measured 2.3 on mark 9 at 0.74. The later 0.74 study in masters/v42/letter60 gives Sport cruise 25/25, Track shift 25/26, narrow shift 15/16 and compact cruise 10/10. The two 2.8 readings were made with a box that extends into the neighbouring colours. The TJX badge was at least 4.5 in each layout. Keep these results separate from the live gate.

Track and the folded face use their own native hood size. In masters/v42/actual60/checks.txt the red block measured 4.3 at shift and 3.2 held on Track, 3.1 and 2.3 on the strip. The folded brow and the white rail both contribute. In the diagnostic crops, isolating the brow alone raised the held block to 3.4. Lead Design measured the red against black at 4.9 and cleared this point in 313. Both screens now use Track red (#FF5445) instead of the salmon trial on the folded board. Measure against clear black in the same unmasked frame on the completed housings. All three blocks retain 60% linear drive throughout the hold.

The Sport cover test put the same opaque interior over two different dimmed cars. The 769,982 common opaque pixels agreed. Rim p95 was 0.06669 and the dark ground 0.00523. See masters/v42/pearl/ground5.txt and the dimmed proof. Repeat at the final bounds after adding the case to the layout table.

## Rev limiter evidence

A test is evidence only for the named part. The final pictures, sequence and hardware gates remain open.

| Rule | Present evidence | Check still due |
|---|---|---|
| RL1 | Sport carries revs on its orange ring. Track and the strip use the photographed three blocks, with the cut on their own scales. | Compare the actual frames to photos 05 and 09. |
| RL2 | One Signals sample supplies Stage and Scale to both panels. The LCD test changes the primary page once. | Compare crossing frames in the fold. |
| RL3 | The small warning occupies its own lens or LCD region. | Check light falloff and spill in a 4× crop. |
| RL4 | The v4.2 boards show rest, build, shift, held on and held off. | Hold the same states on the final render. |
| RL5 | Shift holds all three blocks and white gear. Alternating the lamp phase cannot change that state. | Flash audit of held shift. |
| RL6 | LimiterLatch and LimiterHold take nine engine limits at 80%, 97% and 100%. The last setting crosses both thresholds on one frame. | Check visual simultaneity on both faces. |
| RL7 | At 60 Hz the shift interval lasts two seconds without a limiter cue wherever a separate interval exists. | Hold the actual signal at shift on the bench. |
| RL8 | Stages use shift_rpm, light_rpm, on_limiter and limiter_held. The pointer has its own feed. | Inspect all final callers for duplicated thresholds. |
| RL9 | The first eligible sample sets the stage immediately, including a direct entry at 100%. | Confirm first lit frame and any skipped samples. |
| RL10 | The test releases the held look on a gear change while the engine falls. | Check the configured hysteresis and frames 42 to 44 live. |
| RL11 | The v4.2 revision60 samples give 0.602, 0.601 and 0.602 of shift light on the three blocks. | Recheck shift against the last build frame and the lamp against 4.5. Check both red blocks against their black surround. |
| RL12 | The blind read identified all eight shift states on the storyboard. The smallest step exceeded 15,000 pixels on the fixed-speed board. Paused packet tests give identical display commands for the family, Ferrari and Porsche palettes. | Blind read of actual sequence and 960 × 540 images. |
| RL13 | Only the end lamp takes the clock. The intended windows are 26 × 22 on Track and 26 × 18 folded. The ring lens follows the live cut, bounded by 42 × 42 in the geometry test. | Audit the full strobe sequence, dimensions, red pixels and exclusivity. |
| RL14 | The phase test covers strobe, steady and breath selection through the common kit. | Audit reduced flash, rate and depth from rendered motion. |
| RL15 | The last complete division lies above the cut. The live sector ends at the limiter, marked in white. The printed red continuation is fixed at 37.5% of the resting rail. The last numeral retains its own print. See ruling 277 and photo 05. | Check each layout at the cut and after a limiter change. |
| RL16 | Cuts of 4500, 7000, 7050, 8700, 9500, 12000, 18000, 22500 and 32000 are covered. Minimum tested centre spacing is 45 px folded and over 46 px on the opening arc. | Check two-digit clearance and the last numeral on lit glass. |
| RL17 | No shift cue suppresses the blocks and white gear, including during a hold. The warning remains independent. | Inspect top gear with and without a limiter. |
| RL18 | The ahead colour is at most 0.20 in the unit test. The red sector has a separate printed continuation. | Probe idle and cruise on all three face settings and audit static areas. |
| RL19 | Count, location and shape distinguish the stages on the drawings. | Read the three colour simulations on approved frames. |
| RL20 | The shared stage selects the white gear at shift and keeps it steady while held. | Inspect centre, contrast and any unwanted pulse. |
| RL21 | RESEARCH sections 11.3 and 11.15 link the display and the green, red and blue sequence to the car and handbook. | Compare the final openings and lights against the sources. |
| RL22 | Nine engine limits and separate shift and limiter samples run without a GPU. | Deliver actual held shift, limiter, low and high rev examples. |

## Next release

After plate review, join the two moving surfaces to the light and the case. Test three car fits, the 60 degree handover and 30 Hz reversals. Keep the kit approval in message 152 limited to this dash's Face light entries. Register the cased bounds under message 153 in the verified golden commit. Repeat the release bench, GitHub checks, independent reviews and final panel on the same build.
