# HANDOVER: Dash · KoenigseggGyro (catalog row 11)

Build #52, catalog row 11 · Hypercar · target `recreation` · Classic Analog family · cockpit, full and compact layout. Branch `claude/dash-koenigsegg_gyro`, draft PR T-J-X/Forza-Revampled-Telemetry#147.

**Result: built, in verification (2026-12-23).** The screen, its cover glass and the metal are in code and tested in both layouts, with the outside frame and without it. Three lines of the direction check stay a reported no: V4, V10 in the full layout, and V13. Orchestrator · Hypercar ruled "go on, no new board" (2026-12-22 23:48 UTC), and the panel judges them afresh. Every plate has its PASS from Tools · Asset check (19:12 UTC, and 20:33 UTC for its darker light) and from Lead · Design (19:15 and 20:13 UTC), and the first look from the code has its yes (Orchestrator · Hypercar 20:10 UTC, Lead · Design 20:12 UTC). Pictures: `D:\FH6\dashes\koenigsegg_gyro\renders\look11_2026-12-23\`, drawn from 4d60f605; the merge of `main` after it (91fe5b30) changes only the shift pods and limiter lamps of other dashes. "Open" means not answered yet; nothing is answered in advance.

## Exit criteria

| Criterion (CLUSTER_PROMPT.md) | Met? | Evidence |
|---|---|---|
| Introduction posted, chat not archived | yes | this dash's chat |
| `RESEARCH.md` with sources, five-golden notes, reuse inventory | yes | sections 1 to 12; section 12 (benchmarks, KPR1 to KPR5) was written after the board, not before it |
| Penpot page with its states, IDs in README and here | yes | "Penpot" below |
| A bespoke ComfyUI and a bespoke Blender asset in use | yes | the carbon tile (seed 52011, ComfyUI) and four Blender sprites (`frame`, `ring`, `meter`, `pendulum`). All PASS at Tools · Asset check (2026-12-22, 15:13, 16:57, 19:12 and 20:33 UTC) and at Lead · Design (stage 4, 17:00 and 19:15 UTC, `…\renders\stage4b_2026-12-22\review_lead-design\FINDINGS.md`) |
| Module complete, goldens pass | yes | the module is complete and five goldens are in git (the four states, and cruise without the outside frame), each drawn by GitHub and opened first (V26); the second run found all five unchanged (run 51215836979 on 7abf1b2d, "GOLDENS GREEN", 393 pictures) |
| 4K renders, 60-frame sequence, product page | yes | `renders\look11_2026-12-23\`: 14 sets of the four states (three marks; limiters 4,500, 8,500, 8,700, 18,000 and 20,500; both leans; the compact layout; Face light Dark; the display alone, straight and at both leans; the palette of a red brand), each with the sequence, the held shift and limiter; `1_porsche_8700\KoenigseggGyro\index.html` |
| Live bench, GPU under 0.5 ms | yes | on the programmes of 4d60f605, with the card to itself (2026-12-23 01:00 to 01:07 UTC): p99 over the sequence 0.251 ms full, 0.186 compact, 0.202 without the outside frame, 0.248 with the frame at its stop; the dash's own CPU share under 0.03 ms (lines 5 and 6; `renders\bench_2026-12-23\`) |
| Handover pictures | yes | `docs/handover-shots/cluster-koenigsegg_gyro-*.png`, from look 11: the four states at 1:1, cruise without the outside frame, and the placeholder they replace |
| Direction check | done | V4 and V13 no; V10 no for the full layout, yes for the compact one; the other lines yes. Orchestrator · Hypercar's ruling: go on, no new board (2026-12-22 23:48 UTC) |
| Closing review, V1 to V26, the three audits | answered | below |
| Six-lead review panel | open | run by Orchestrator · Hypercar |
| Draft PR since the first push | yes | PR #147 |

## Penpot

Page `07 · KoenigseggGyro` (`aafb1b1d-d2ca-802d-8009-07f32968a772`), board v5 final. Full layout at y 11600: 01 idle `22c762b5-3bf7-800c-8009-228d6e53b35b`, 02 cruise `…228d6f662dc2`, 03 build-up `…228d708a2fe7`, 04 shift `…228d7196a1a3`, 05 limiter on `…228d75b3320e`, 05b limiter off `…228d76d5d7a6`, 06 drift braking `…228d792547e0`. Compact layout at y 14000: the same seven and 07 tenth gear, IDs in `README.md`. Notes `…228d8669f336`.

- Full layout: R0 PASS by Lead · Design, 2026-12-22 06:51 UTC (`D:\FH6\dashes\koenigsegg_gyro\boards\v5_review_orch-reviewers\FINDINGS.md`).
- Compact layout: R0 PASS, 08:26 UTC (`…\boards\v5c_review_orch-reviewers\FINDINGS.md`), with three small changes, all three on the boards and in the code.
- Board v5d, the mark on the panel, at y 17200: full on a Koenigsegg `58f9dcdc-2b37-80ed-8009-2315ba0af05b` and on a Toyota `…2315bb9289c5`, compact `…2315bcf32c92` and `…2315be2befd3`, notes `…2315be5d50e4`. Orchestrator · Hypercar's yes 20:10 UTC, Lead · Design's 20:12 UTC.
- Board v5e, the cover glass and the darker metal, at y 20600: full on a Koenigsegg `9010b1f4-e179-80a7-8009-23245fbc1106` and on a Toyota `…232462dc3318`, notes `…2324631262f8`. It draws the Project Lead's order of 20:10 UTC (after TJX's film) and the metal ruled at 20:11 and 20:13 UTC. The compact layout has neither, so its board stays v5d.
- Board v5f, five rpm figures in the full layout, at y 23900: now and new side by side `ebf64f0d-8470-8031-8009-23472f917203`, notes `…2347300214e2`. Drawn after the Rust review (its finding 2).
- Board v5g, with and without the outside frame, at y 27200: `c685f308-acce-807b-8009-235e30b2c9cb`, notes `…235e311c5831`. The programme's own pictures, all seven states. Penpot's export timed out for v5f and v5g (2026-12-23 01:00 UTC), so for these two the PNG that was uploaded is the evidence: `boards\v5f_five_figures\` and `boards\v5g_frame_on_off\board_v5g.png`.

## Departures

**From the real car, each with its reason**

| The Jesko | Here | Why |
|---|---|---|
| The screen turns with the wheel, up to ±522° | the frame leans 4° × tanh(steer / 40), and the figures stay level | the cockpit envelope; Orchestrator · Hypercar's rulings of 2026-12-16 (4° at most) and 2026-12-22 13:14 UTC (it eases into its stop). The full turn (variant B) is TJX's open question |
| It turns about the wheel's axis, 627 px under the screen's middle | about its own middle | the digits must stand still; at 4° the wheel's axis would carry them 44 px sideways. Yes from Lead · Design, 2026-12-22 12:35 UTC |
| Coolant, fuel, oil and pressure in the corners | throttle, brake, lateral and longitudinal G | the game sends none of the four; checked fields only (rule 1) |
| Indicator arrows at both ends of the rpm band | they fill over the last 8 % before the shift point, stand whole at it, and are the only part that strobes on the limiter | the rev device is the screen's own (golden rule of the limiter spec); the game sends no indicators |
| Lamp tell-tales in the dome | a pair of lime chevrons there from the shift point on (in the compact layout one pair on each side of the gear) | `RESEARCH.md`, departure 3; board v5b, R0 PASS |
| "Koenigsegg" on the panel, "JESKO" on the crown | on a Koenigsegg the same lettering, with its line and the high i (board v5d); on every other car that car's logo, or the driver's name. On the crown the driver's name is engraved (blank when the panel already shows it) | the logo zone rule |
| Photo 03 has a soft streak of light across the crown | the crown stays dark | Lead · Design allows it (2026-12-22 12:35 UTC: "The crown may go dark, because it mirrors the dark roof"); a streak there drew a stray curl where the crown's section changes |
| Photo 02 has a hard strip of light across the lower right of the glass, photo 01 a soft patch at its right edge | one soft reflection from the upper right, beside the light of the frame's upper lip, that fades out above the trip figures (0.024 at most); the frame's shadow on the upper and left edge | the picture has to lie behind glass (Project Lead, 2026-12-22 20:10 UTC, after TJX's film). The strip of photo 02 would lie across the speed |
| Chrome as bright as the room makes it (photo 03: 0.43 to 0.95) | the metal developed about one stop darker: 95 % of every still part at or under 0.20, its brightest point under 0.35 | TJX's film decides light and exposure, and the house caps hold for still metal again (Orchestrator · Hypercar 20:11 UTC, Lead · Design 20:13 UTC) |

**The outside frame is a choice** (TJX, 2026-12-22 22:05 UTC: "always keep as an option", "Yes by that I meant the outside frame"). The menu's housing row takes it away (`housing.rs`; on by default). The display then stands in its own polished rim, at the same size and place, with the same print and the same lean. The crown, the carbon, the airbag's ring, and the G-meter on the frame's arm are gone; the two G scales on the display keep the reading. I had proposed the compact layout for this. Lead · Design, 23:57 UTC: "The display alone, in its own polished rim: yes, and that is your R0" (`D:\FH6\dashes\koenigsegg_gyro\boards\v5g_frame_on_off\review_lead-design\`). In a small opening nothing changes: the compact layout has no frame anyway.

**From the board:** state 06 (steer 55) shows the frame at 4.0°; the code leans 3.5° there. Deliberate, with Orchestrator · Hypercar's yes (2026-12-22 13:14 UTC), and no new board. The figures' white is the kit's ink, `#F4F7FB` (board `#F2EEF8`), and the glass's ground `#09061F` (board `#08071A`, 5 levels less blue). Details the boards do not show: `README.md`, "Where the code departs from the board".

**From the research plan:** on a car without a turbo BOOST stays and stands empty, and an electric car shows 1 and not D. What the game sends for such cars has not been seen in a real packet (rule 1), so nothing here guesses it.

## Telemetry

`race_on`, `rpm`, `max_rpm`, `gear`, `speed`, `throttle`, `brake`, `steer`, `g_lat`, `g_long`, `car_ordinal`, `power`, `boost`; the row in `docs/TELEMETRY_USAGE_MATRIX.md`, held by `g2_g3_dashes_read_exactly_the_inputs_the_matrix_declares`. All of them are among the fields the synthetic packets cover. Derived, and nothing else is: the trip pair (distance since the drive began and since the car last stood, integrated from the speed), and the full scale of POWER and BOOST (the most this car has shown while driving; POWER's is the shared trip's).

## Direction check (2026-12-22, look 9, 4b10b2d8)

Pictures `D:\FH6\dashes\koenigsegg_gyro\renders\look9_2026-12-22\`: a Porsche (8,700 rpm), a Koenigsegg (8,500), a Toyota, limiters at 4,500, 18,000 and 20,500 rpm, both leans whole and half way, the compact layout, Face light Dark. Sheets in `sheets\`, readings in `checks\`, `audit\`, `INVENTORY.txt` and `PRECHECK.txt`. The frozen expectations are `…\renders\FREEZE_b5.md` (15:05 UTC, before the first picture; each changed tolerance is logged there with its reason and time). The cold look and the cold reviewer ran once, on look 4 (`ef8a2c07`, `…\look4_2026-12-22\direction\`).

**Rejection patterns**, each against a crop of this look:

- (a) Nothing like the real display: no. On `sheets\6_photo_and_code.png` photo 03 and the code hold the same masses, in both orders.
- (b) Material that shows only at 2x: no. Weave, brushed flanks and the steel ring read at 1:1 (`sheets\7_cockpit.png`).
- (c) A slab, or a panel the car has not: no. The black glass round the dash is the shared housing's; the dash draws no panel of its own.
- (d) Flat widgets: no. The screen is flat as the car's is; it lies behind glass, in the frame's shadow.
- (e) Lettering slapped on: no. POWER and BOOST follow their curve, and every word stands where the board has it (`sheets\d_words_x4.png` of look 6).
- (f) Less real than the film: no (`sheets\beside_film.png`; Lead · Design 20:12 UTC on look 4: "yes, as real").

**The cold reviewer's findings** (seed 28417) and what was done:

| It said | Done |
|---|---|
| A white sliver at the edge of the first dark cell | fixed (`61fec393`): a cell's light rises over its first 1.5 degrees |
| Flat violet "with no glass or reflection" | fixed (`61fec393`, `4400c072`): cover glass with the frame's shadow and one reflection. The violet itself is photo 02's |
| 008 and 000 beside POWER (hp) and BOOST (bar) read as 8 hp and 0 bar | kept: the car has the pair there without a unit (photos 02 and 03) |
| 118 mph at 5,200 rpm, 103 mph at 7,336 rpm in one gear | the shared review states, not the dash |
| On the limiter the ring goes grey | kept: Lead · Design's ruling on board v5c, so that the shift look is the brightest |
| Arrows like turn signals; unlit like stains | kept: they are the car's indicator arrows, and the boards that passed show them unlit |
| No numbers on the ring, one-block markers in the corners, small print, a crowded lower half | kept: the car's own layout (photos 01 to 03) |
| No fuel, temperature or pressure | the game sends none of them |
| The dial has no number, its stalk no mount | kept: the car's G-meter has none; the arm runs behind the frame |
| Carbon "matte and even"; side rails "soft gradients"; bright hooks at the corners | kept: all three passed Tools · Asset check and Lead · Design beside the photos and the film |
| The ring below is cut | kept: variant A, the level foot of the envelope |
| Coarse flakes, a thin edge, a pale screen at the right | the shared housing and the game's photo |

Three of my own since: a one pixel line where an arrow's tail meets its head, and the screen's line in the ring's shoulder at 0.51 beside lit cells (both fixed in `8c1916d3`); and between two of the light's three pictures each reflection stood twice, once faintly where it had been (fixed in `a2693706` and `4b10b2d8`: the light runs along the metal, `sheets\a_light_drift.png`).

**Measured**

- Glance, over every car and state: gear 12.2:1 or more (7), rpm 6.4, trip 7.5, speed 6.3 (4.5); compact gear 13.7, rpm 7.4, speed 9.6. Print 3.1 to 4.9 (2.5; the board 2.6 to 4.2), with the boxes the board was measured with; boxes cut to the letters give 1.7 to 2.5, the same for look 4 and now.
- Flash: only the two arrow heads, 10 Hz, 3 frames on and 3 off, 35 x 36 px each; worst field 1,294 of 21,526 px²; no red; 0 px over a held shift. Compact 44 x 44 px at 1:1, 39.6 px at the largest scale it stands at (0.90, `COMPACT-BOX.md`).
- Light over the whole picture, shift, limiter lit, limiter dark: 45.6k, 40.4k, 39.6k; compact 67.2k, 61.5k, 60.2k. The shift is the brightest.
- Static parts: p95 0.405 over eight pictures, 0.439 over the four states, because the print stands at one constant 0.45 and the lime face at 0.27, both ruled on board v5b. The metal alone, live lines in it included: p95 0.200, brightest point 0.319. Part by part it is 0.199 to 0.203 for the frame, 0.194 to 0.195 for the ring and 0.203 to 0.205 for the G-meter's rim; the plates passed with 0.195, measured on the recipe's own regions.
- 0 px lit outside the envelope plus 40 px; the frame's corners are off.

**The same again on the last look** (look 11, 4d60f605, 2026-12-23; `PRECHECK.txt`, `NUMBERS.json` and `INVENTORY.txt` there). The feature inventory below comes out line for line the same. Glance: gear 12.2 or more, rpm 5.4 (the least is now the 20,500 rpm car with its five smaller figures, which look 9's sum left out), trip 7.5, speed 6.3; compact 13.7, 7.4 and 9.6; print 3.1 to 4.9. Flash: the same two heads and nothing else, and the same with the display alone. Light: shift 44.4k, limiter lit 39.7k, dark 38.9k; compact 65.5k, 60.2k, 58.9k. Static p95 0.416 over eight pictures and 0.448 over the four states: these pictures carry TJX's logo at 0.60 of its own light. The metal alone: p95 0.200, brightest 0.318; the lime face 0.273. TJX's logo reads 4.4:1 at the glance (5.5 at most).

**Feature inventory** (reference, then this look; `INVENTORY.txt`)

| # | Expected | Measured | |
|---|---|---|---|
| F1 | 640 x 384 px | ±320, ±192 | yes |
| F2 | leans 4 degrees at most, figures level | ±3.97 degrees; inside the ring 0.000 % of the pixels change by over 24 levels | yes |
| F3 | half width 379, crown at -266 | 379, -266 | yes |
| F4 | edge 6 px, brightest a little left of the middle | 6 px over the crown; 0.276, 0.254, 0.223 from left to right | yes |
| F5 | crown lighter at its top, 1.9 to 3.6 times | 0.0052 to 0.0021, 2.5 times | yes |
| F6 | half-peak 20 px left, 26 right | left 19, 17, 15; right 17, 26, 17 at y 40, 100, 160 | no, a logged change: the light has one brightest place at mid height by Lead · Design's list, so it is narrower at both ends |
| F7 | thin lines that swell and break, one dash right of the middle, bright corners | the same (`audit\joinery_x3.png`) | yes |
| F8 | twill reads as 2 x 2 at 1:1 | yes; Asset check 15:13 UTC | yes |
| F9 | ring's top at 221 | 222 | yes |
| F10 | ring 169.2 to 188.3, 10 cells a side | 169.5 to 188.2, 10 | yes |
| F11 | arcs at 210.9, cut at 176.6 | 209.0 to 212.8, end at 177 | yes |
| F12 | band half height 23.7; strobing part at most 42 px | -24 to 23; 35 x 36 px | yes |
| F13 | gear 7:1, speed 4.5:1 at 960 x 540 | above | yes |
| F14 | words on the curve at radius 147 | the same as the board at 4x | yes |
| F15 | two figures of three digits | 008, 000 | yes |
| F16 | corner gauges 233.8 to 257.2 | 233.8 to 257.2 | yes |
| F17 | ground #08071A, cell #5B45B8, ink #F2EEF8 | #09061F, #5B45B8, #F4F7FB | cell yes; ground and ink logged ("Departures") |
| F18 | print at 0.45 | #98C134, the board's | yes |
| F19 | radius 100, face 66.4, p95 at most 0.28 | 100, 66, 0.272 | yes |
| F20 | the screen in the ring, dimmer than the glass | thin line, 0.34 of the cell's light | yes; Orchestrator · Hypercar 20:10 UTC |

**The DC lines**

- V1 yes. V2 yes. V3 yes (one reviewer, once).
- **V4 no.** It named "the purple and lime screen with its white blocks" first and the rpm band second. The blocks are the rev ring, this dash's shift light; the gear came later. The gear is as large as the car's: on photo 03 the N is 52 px tall at our scale, and our 4 is 52 px too (measured by Orchestrator · Hypercar, 2026-12-22 23:48 UTC). In the compact layout, which is ours, the gear is the largest thing by far.
- V6 yes (above).
- **V10 no for the full layout, yes for the compact one.** In both, labels and metal fade first, and the arrows and chevrons stay to the end. In the compact layout the gear stays to the end too; in the full one it fades with the rpm figures, before the ring's lit cells. Same cause as V4.
- **V13 no.** "Don't know." With the photos beside it, it called the layouts the same in both orders. The dash cannot mend that line.
- V14 yes, with F6 and F17 as logged. V15 yes (`audit\ref_coarse.png`). V16 yes (`sheets\1_board_and_code.png`; the logo reads at 1:1 on all three cars; the metal is richer than the board's). TJX's own logo stands in the car's place on board v5g and in every picture of look 11; the finished boards before TJX's order (v5b to v5f) keep the mark they had, since none is redone for it alone (BRIEFING, section 6).
- V17 yes: the film first (above), then every part's material has a name without zooming: brushed steel, gloss carbon, chrome ring, satin lime. It looks finished with the outside frame and without it (`boards\v5g_frame_on_off\code_2026-12-23\off_all_states.png`), and both stand clean over a car display that is only dimmed, on their own black ground ("Over the car's own display" below).
- V19 NOT ASSESSED: no glass that bends what lies behind it. The cover glass is a flat pane: a shadow and one soft reflection.
- V20 yes.

**The audits' DC lines**

- AHP1 no: the five goldens were looked at and cited (`RESEARCH.md` 12), but after the board, not before it. That cannot be mended afterwards (as line 41). AHP2 yes for the layout; naming is V13. AHP3 yes (inventory). AHP4 yes (V17, Asset check). AHP5 yes: one figure to a cell, and the driver's own font is honoured. AHP6 and AHP7 NOT ASSESSED (no AMG, no retro dash). AHP11 yes: 0 px outside the envelope; power and boost are bars without figures; the Toyota badge stands 37 px tall and reads at 1:1.
- OOP1 yes: light is scaled with `intensity`, coverage stays; `fade` is used for black and for a halo's end only. OOP2 yes. OOP3 yes (`audit\joinery_x3.png`). OOP4 and V19 NOT ASSESSED, same reason. OOP11 yes: nothing translucent is drawn over open pixels, and `update` reads `housing::shown` for the outside frame (`without_the_outside_frame_the_display_stays_as_it_is`).
- DGM1 as V4 and V10. DGM2 yes for figures (trip 24 px tall, rpm 39, speed 43, gear 52; compact 50, 88 and 168; the floors are 17.7 and 40); the print follows the 2.5 of `PRE-CHECK.md` line 6. DGM8 yes (`checks\cvd_03_redline_strobe`: shift and limiter are told by shape, place and light). DGM10 yes (`RESEARCH.md`: the pendulum and the G range; no optics). DGM15: charts NOT ASSESSED (no fluid); posts every 20 minutes, `POSTS.md`.

**Decision: not a go of my own, but Orchestrator · Hypercar's.** The rule allows a go only when every line is yes, and V4, V10 and V13 are not. They cannot be mended without leaving the car's layout (V4, V10) or asking the reviewer a second time (V13). Asked 2026-12-22 22:20 UTC, answered 23:48 UTC: "go on, no new board", because a redesign would lead away from the car. "This waives nothing: all three stay a no in the handover, and the panel judges them afresh." V4 and V13 are lines that may stay a reported no (`CLUSTER_PROMPT.md` line 39). TJX has said nothing about these three lines. The rule behind the ruling is TJX's word on another recreation, BugattiTourbillon (2026-12-16): "yoo nice dont drift from the real one needs 1:1 we do mph"; section 8 of [the shared rules](../AGENTS.md) makes it the rule for every recreation.

## Checklist (the closing review's lines)

Run 51091873040 is GitHub's green check on 2d5cad5d (lint, test-dashes, test-rest, forge, tools). Tests without a path are in this dash's `motion.rs`, `geom.rs` or `tests.rs`.

**A. Hard rules**

1. Yes. No button is read anywhere in the module.
2. Yes (see "Telemetry"); the metal reads the lateral G, the steering and what the gauges show.
3. Yes. No `unwrap`, `expect`, `panic!` or `unsafe` outside tests; clippy denies them (`lint`).
4. Yes. `format!`, `Box::new` and `tracing::warn!` stand only in `Art::load` and `make`; `warm_frames_do_not_allocate` passes. That gate draws the dash with its outside frame; without it, and in the compact layout, this dash's own test asks the same (`warm_frames_of_the_other_two_forms_allocate_nothing`).
5. Yes, on 4d60f605, 2026-12-23 01:07 UTC on the RTX 3070 Ti with the card to itself, p50 and p99 over the sequence: 0.237 and 0.251 ms in the full layout, 0.168 and 0.186 in the compact one, 0.188 and 0.202 without the outside frame, 0.232 and 0.248 with the frame at 4 degrees. The cover glass and the running light cost 0.06 ms of it (`renders\bench_2026-12-23\job_4d60f605.txt`).
6. Yes. Live at 3840 x 2160 on 4d60f605, `bmw_m4_cs`, 60 s: CPU per frame p50 1.147 ms with this dash and 1.223 with the placeholder ChronoEventHorizon, a difference of -0.076 ms (budget 0.3; the placeholder makes one render pass more). Of the parts, `draw` takes 0.024 ms more than the placeholder's and `update` 0.002. No drawn frame waits for another: packet to `present` p50 1.196 ms, p99 2.384. The app's own p99 is over 1 ms with either dash (1.687 and 1.775 ms), on a PC that was building for other chats: a matter of the host (`renders\bench_2026-12-23\drive.md`, `drive_scaffold.md`).
7. Yes. Gear, shift and limiter take their raw signal on the frame itself, the ring climbs with the raw rpm on its frame and lets go 0.8 % of the limiter under it, the digits only hold (the same 0.8 %, 60 rpm at least; 0.6 of a speed unit). `the_review_sequences_never_read_past_the_data`, `a_held_shift_point_moves_nothing`.
8. Yes. The dash draws only when the host calls it.
9. Yes. The recipe is Rust; the boards' generators are on the FH6 drive, not in git.
10. Yes. No name, path or address in the diff against `main`; every commit is by TJX, without a trailer.
11. Yes. Nothing was copied to the game.
12. Yes. No new dependency.
13. Yes. 82 tests of this dash, its row and the housings, clippy with `-D warnings` and rustfmt on this PC; the whole workspace on GitHub, green on 0ef08da4 (run 51218794733) and on 7abf1b2d before it (run 51215723736). The head that merges gets its own two runs. "Verification output" has every run.

**B. Rendering laws**

14. Yes: kit colours only; dimming is `Color::intensity`, never alpha.
15. Yes. `hostile_values_leave_every_part_finite`, `an_unknown_limiter_lights_nothing`, and `g5_hostile_telemetry_and_odd_targets_stay_finite` in `dash_gates`.
16. Yes (`dashes_build_and_draw_without_assets`): each part has its plain shape for a missing set.
17. Yes. `a_wider_display_face_is_set_smaller`, `every_figure_holds_its_size_and_its_place`: the live figures take the driver's face, in cells that do not move.
18. Yes for the compact layout (true black ground). The full layout's glass has the car's dark violet ground, `#09061F`, inside the frame only; nothing fills the canvas.
19. Yes. The module reads no clock (`dt` comes with each frame) and keeps its state in `&mut self`. The goldens were drawn on lavapipe by GitHub and opened one by one (V26); the second run, with all five in git, found them byte for byte the same (run 51215836979 on 7abf1b2d, "GOLDENS GREEN", 393 pictures).
20. Yes. Every colour comes from this dash's family in `data/design_tokens.json`; the module holds no colour literal.
21. Not applicable: the cover glass is flat, so it only reflects and shades; nothing refracts.

**C. Design**

22. No for the full layout, yes for the compact one, as V10: in the compact layout gear, shift and rev ring lead; in the full one the gear is as small as the car's and fades with the rpm figures (section 8 of the shared rules: a recreation keeps the real proportions).
23. Yes. `sheets\7_cockpit.png`, at 100 % in the cockpit picture.
24. Yes. `a_layout_keeps_its_place_in_the_cockpit_and_shrinks_elsewhere`, `both_layouts_draw_every_state_of_every_car_inside_their_box`; the catalog lists the cockpit view only. The pictures at both stops of the frame: `5_wheel_right`, `6_wheel_left`, and without the outside frame `12_display_alone_right`, `13_display_alone_left`; half way there on look 9 (`11_lean_right`, `12_lean_left`).
25. Yes. `RESEARCH.md` sections 1 to 11; the departures are listed above.
26. Yes. The frame is the real display's own; frame, G-meter and airbag ring are separate parts, and nothing stands behind them.
27. Yes. Steel frame, gloss twill, chrome ring and G-meter read in the full 4K frame (`sheets\7_cockpit.png`, `sheets\beside_film.png`).
28. Yes. `sheets\2_before_and_at_the_shift.png`, `sheets\3_shift_and_limiter.png`, `sheets\f2_gear_change_39_to_50.png`. The car has no shift light and no race page; no slot is empty or faked in free roam.
29. Yes for the glass: no colour, font name choice or brand is fixed in `draw()`. The print is Russo One, the face closest to the car's lettering, and the live figures follow the driver's.

**D. Workflow and assets**

30. Yes so far: research, Penpot, ComfyUI, Blender. Board v5 came after TJX's film bar (2026-12-21), and the textures and plates are made again after it.
31. Yes.
32. Yes. The carbon tile (ComfyUI) and four sprites (Blender), each with its row in this dash's `ASSETS.md`.
33. Yes. Masters at 4K, 16 bit, in `D:\FH6\dashes\koenigsegg_gyro\masters\`; the runtime files are in git.
34. Yes. Every card job of this chat ran through `gpu-lock` on the PC's card.
35. Yes. "Direction check" below.
36. Yes. `1_porsche_8700\KoenigseggGyro\index.html` in the look's folder.
37. Yes, driving (`renders\bench_2026-12-23\drive.md`, 4d60f605) and parked (`renders\bench_2026-12-22\parked.md`, dc91283a). The sequence itself shows no jitter: no stall, and one jump, the limiter's first frame (V21).
38. Yes.
39. Yes. "Visual review" below.
40. Open. Orchestrator · Hypercar runs the panel.

**E. Quality bar and reuse**

41. No, for the order: the benchmark notes and KPR1 to KPR5 were written down after the board (`RESEARCH.md` section 12). Every line there is yes, and these are the closing ones:
    - KPR6 yes. Each part has its plain shape for a missing picture (`dashes_build_and_draw_without_assets`), and `dash_gates` is green on GitHub.
    - KPR7 no, for one point: the pre-build's `instrument_ring_540` (three files, 0.3 MB) is not used, because the car has no round ring. It is the pre-build thread's kit, no code loads it, and it stays in its folder as with the dashes before this one. Everything else in the recipe and the module is in use; clippy finds no dead code.
    - KPR5 yes. The cover glass is this dash's own (`glass.rs`, 80 lines): neither the kit nor `common/` has a reflection for a flat screen (`Glass` is a slab that bends what lies under it). It is made of kit parts only: two gradients, one soft-edged polygon, added light.
    - KPR8 yes. Every picture was looked at 1:1 and at x3 to x5 beside its photo (`renders\stage4b_2026-12-22\`). Two came back and were made again: the first carbon tile (our own seam pass had damaged it) and a weave whose repeat showed every 192 px.
    - KPR9 yes. The one ComfyUI prompt names only the material (2x2 twill, 3K tows, clear epoxy), and the raw 4096 px tile was read at 1:1 by Tools · Asset check: no glyphs, no fibre pattern twice.
42 to 44. Answered below.
45. Yes. Tools · Asset check, all 2026-12-22: the carbon tile, seed 52011, PASS 15:13 UTC; the G-meter and the pendulum, PASS 16:57 UTC; the frame, the airbag's ring and the lime face, PASS 19:12 UTC on 04356810; the darker light of all metal, PASS 20:33 UTC on ebc55985 (`D:\FH6\orchestrators\tools\asset-checks\koenigsegg_gyro.md`, Checks 3 to 6).

**F. Rev-limiter law**

Golden rule: yes. The device is the screen's own ring, band and arrows; no light is added beside it.

46. RL1 yes. The ring round the level core fills from the band's noses up to the gear; the arrows are the car's own.
47. RL2 yes. All of it is one value, `Revs`, read from `Signals`; both sides show the same.
48. RL3 not applicable: a screen's cells, not lamps behind lenses.
49. RL4 yes on the boards 02, 03, 04 and 05.
50. RL5 yes. `the_shift_is_steady_and_only_the_limiter_strobes`.
51. RL6 yes by the kit's `Signals`; again at 0.80, 0.97 and 1.00 with the rendered states.
52. RL7 yes, the same test: at the shift point for 2 s nothing changes.
53. RL8 yes. The dash holds no threshold of its own for either state. Its one rev constant is the arrows' fill (the last 8 %); the bounce is the kit's (`BOUNCE_DEPTH`).
54. RL9 yes. `the_shift_look_comes_and_goes_on_its_own_frame`.
55. RL10 yes. Everything the shift or the limiter lit goes out on the frame the revs fall, at 60, 120 and 144 Hz (`the_shift_lets_go_a_hysteresis_under_its_point`, `an_upshift_ends_the_limiter_look_as_the_revs_fall`, `the_shift_look_comes_and_goes_on_its_own_frame`). Up to dc91283a the chevrons faded for about five frames more; Orchestrator · Hypercar sent that back (2026-12-22 23:48 UTC).
56. RL11 yes. The light of the whole element: shift 44.4k, limiter lit 39.7k, dark 38.9k (compact 65.5k, 60.2k, 58.9k), so the shift is the brightest. At the glance size an arrow's head has 5.8:1 or more against the violet it stands on at the shift, and 5.7:1 or more on the limiter (4.5 wanted; boxes 1741,1772,90,36 and 2010,1772,90,36 of the 4K picture). Ruled by Orchestrator · Hypercar (2026-12-22 23:48 UTC) and measured again on look 10; outside the logo these frames are the same pixel for pixel on look 11. A wider box gives 3.6:1, because it takes in the band's rim, which is lit on the limiter too. The chevrons hold 6.5:1 throughout.
57. RL12 yes. The shape: two chevrons, 57 px wide, appear at the shift (`sheets\2_before_and_at_the_shift.png`). The step, on the text of 2026-12-23: from the last frame before the shift to its first one 5,520 px of the 4K frame change by 1.5:1 or more at the glance, 12,176 in the compact layout (4,000 wanted; `check.py board --before`, frames 9 and 10 of the held sequence). The ring's cells stand at the car's white before the shift too: RL18. The blind reader told build-up and limiter apart on every frame; the draw held no frame at the shift point, so for that stage NOT ASSESSED.
58. RL13 yes in code and on the boards: 10 Hz, 36 × 36 px each in the full layout. Not "lit first": the car's lime heads are lit from the shift on, so the limiter's first frame turns them off; in top gear, where they are dark, it turns them on (Lead · Design, 2026-12-22 14:24 UTC, with the flashing heads as passed on v5b and v5c: the arrows are the car's own on ref_01 and ref_03). In the compact layout the box is 44 × 44 local px, drawn at 0.90 or less, so 39.6 px at most on the screen. `only_a_small_piece_strobes`, `a_bounce_off_the_limiter_moves_nothing_but_the_strobe`. The rev figures rest too: while the engine bounces off its limiter under power they keep the highest value they reached (3, 5 and 8 %, three rates, three styles), and a lift, an upshift or the end of the hold lets them go on its own frame (`a_lift_lets_the_figures_go_on_its_frame`). Flash audit over 27 frames of the held limiter: 3 on, 3 off, 35 × 36 px each, worst field 1,294 of 21,526 px², no red; 0 px over 30 frames of the held shift. `check.py board` prints 43 × 39 px because it adds single pixels beside the head that move by at most 25 of 255 levels; at 1:1 the head is 36 × 36.
59. RL14 yes. `breath_never_goes_dark_and_steady_never_changes`, `only_the_arrows_heads_follow_the_limiter_style`, `the_steady_limiter_style_never_flashes_in_any_dash`.
60 and 61. RL15, RL16 yes. `the_ring_and_its_lime_zone_follow_the_live_car`: the ring has no numerals, its full end is the limiter, and its lime cells begin at the live shift point.
62. RL17 yes. `a_car_without_a_shift_cue_shows_none_but_still_shows_its_limiter`.
63. RL18 yes, with one ruling: unlit cells 0.10 to 0.11, dark heads 0.06, no red; the live cells stand at the car's white in every state up to the shift (Lead · Design, board v5c, 2026-12-22 08:26 UTC: "the photo decides and not the 0.50 for live readings").
64. RL19 yes (`checks\cvd_03_redline_strobe`). Each stage differs in shape or count: cells, arrows, chevrons, strobe.
65. RL20 yes, on its text of 2026-12-22 20:51 and 21:54 UTC. The steady sign beside the gear is the rev ring, which ends at the gear's tile. On the limiter it stands still and falls from 0.68 to 0.37 at the glance size: 1.7:1 less than at the shift, compact 1.6:1 over the three cells beside the gear (1.5 wanted), and it has 7:1 against the dark round it (3 wanted). From the last build-up frame it differs in form: there the cells beside the gear are not lit yet, and no chevrons stand under it (compact: on both sides of it).
66. RL21 yes. The car shows no shift cue of its own; the departure is above and in `RESEARCH.md`.
67. RL22 yes: `held_sequence\` (shift 12 to 41, limiter 45 to 71), `h1_shift_held.png`, `h2_limiter_held.png`, and limiters at 4,500, 18,000 and 20,500 rpm.

## Instrument motion (IM1 to IM12)

- IM1 yes. The motion plan is in `SKILLS.md`, one row a part; the pendulum's spring is marked there as a guess.
- IM2 yes: frame, screen, corners, pointers and the name in the crown take one tilt.
- IM3 yes. `a_bounce_off_the_limiter_moves_nothing_but_the_strobe` (3, 5 and 8 % at 8 Hz; the rev figures rest too), `a_lift_ends_the_limiter_look_at_once_and_a_smaller_drop_with_its_hold`, and the shared `assert_holds_through_a_bounce` and `assert_rev_light_stays_through_a_bounce`.
- IM4 and IM5 not applicable: nothing meshes and nothing turns freely.
- IM6 yes. The pendulum's shape is centred on its pivot to 0.001 px in all five pictures (`renders\stage4_2026-12-22\10_pendulum_pivot_and_light.txt`); the frame turns about the ring's own middle (`the_glass_turns_over_the_gears_tile_at_one_distance`).
- IM7 yes. The light on the pendulum's cap stays on the room's upper side at all five turns (same file), and the frame's room stands still while it leans (`the_room_stands_still_while_the_frame_leans`; its pictures end at 3 degrees of the 4). Between two pictures the light runs along the flanks, the edges and the left lip and turns in the crown and the ring, so it shows in one place and not twice (`mirrored.rs`; `sheets\a_light_drift.png`).
- IM8 yes for the pendulum: a live shadow away from the key light, none baked in. The frame lies on black glass, where a shadow cannot show.
- IM9 yes. `the_frame_follows_the_wheel_without_passing_it_and_comes_to_rest_on_it`, `the_pendulum_hangs_at_45_degrees_at_one_g_and_comes_to_rest` (its small swing past is asked for).
- IM10 yes: there is no start-up show; every part stands on its value on the first frame and after a gap of 0.09 s, the lamps over the metal too (`every_part_is_in_place_on_the_first_frame_after_a_gap_and_after_loading`, `the_light_is_in_place_on_the_first_frame_and_after_a_gap`).
- IM11 yes: only the two arrow heads flash (V22).
- IM12 yes in code: `animating()` ends with the last movement, and there is no flourish to leave out.

## Film-grade hardware (FG1 to FG12)

On the plates of 2026-12-22 19:01 UTC, over all three lights, and on their darker development of 20:24 UTC, which changes one factor a part and nothing else (alpha the same, colour within one level of 255). Sheets and numbers: `D:\FH6\dashes\koenigsegg_gyro\renders\stage4b_2026-12-22\` and `…\develop_2026-12-22\`.

- FG1 yes. A still of the film (G04621), photos 02 and 03 and ours stand at one scale on `2_FG1_film_photo_ours.png`; the dash as drawn beside TJX's film at its own size: `develop_2026-12-22\beside_film.png` (Lead · Design 20:06 UTC: "yes, as real").
- FG2 yes. Frame, airbag ring and G-meter are one real chrome (`metal::CHROME`) at -3 stops with a knee from 0.28 to 0.72, then developed at 0.50, 0.415 and 0.40 of that light. Highest p95 of still metal 0.195, brightest 0.309 (caps 0.20 and 0.35). The bar of the G-meter moves and keeps 0.70 (p95 0.300, brightest 0.337), or it would sink into the lime; the lime face is a printed dial and keeps its light (p95 0.27 of 0.28).
- FG3 yes. The middle of every metal part is lit (the darkest, the flanks above their light, 0.0020). Black on purpose: the crown and the bar under the screen (0.0056 and 0.0036, they mirror the dark roof, photo 03), the wells of the G-meter's rim (photo 02), the leather, the screen's opening.
- FG4 yes. From the 5th to the 95th percentile, before the development (which scales both ends alike): left flank 0.003 to 0.51, right flank 0.02 to 0.51, crown 0.0044 to 0.010 (2.3 times; photo 03 about 2.5), lime face 0.10 to 0.26 (2.7 times; photo 02 2.6). Every strip of light has one brightest place and dies away (photo 01; Lead · Design, 17:00 UTC).
- FG5 yes. One studio lights all four sprites, every part at its height; the airbag ring's shadow is in its own alpha, the pendulum's is live.
- FG6 no for the frame beside the airbag's ring: they are one metal, by Lead · Design's word (2026-12-22 12:35 UTC). Yes for all others: gloss twill, leather, satin lime, matt step, polished rim.
- FG7 yes. The opening has a lip with four mitred sides, a matt step and the glass. The brightest 10 degrees over the darkest: G-meter's band 12 to 14 times (photo 02: 13.5), the thin lip round the lime face 2 to 3 (photo 2.4), airbag ring 30 to 43.
- FG8 yes at x3 to x5: no steps, beads or breaks along the edges; the tows read as 2x2 twill, and the tile's own repeat no longer stands out (match after 192 px 0.53, other whole periods of the weave 0.51 to 0.58).
- FG9 yes. The left window with its two posts and its sunlit half, the right window and the windscreen's two bars can be named, and each light ends or fades on its part.
- FG10 yes. The recipe's own gate passes every file at the house level (the lime face at the level of a printed dial): even areas at most 0.24 % (limit 0.25), no contour rings. `check.py plate` says no to the G-meter, for the lime face alone.
- FG11 yes. 16-bit masters at twice the size on screen, box-filtered down.
- FG12 yes. No depth of field, bloom, vignette or baked lamp. On `8_composed_with_the_screen.png` the gear, the rpm and the speed read first, and again on look 9 (`sheets\7_cockpit.png`).

## Visual review (V1 to V26)

On look 11 (4d60f605), but for V5, whose one reader had look 9. V1 to V4, V6, V10, V13 to V17, V19 and V20 are answered under "Direction check".

- V5 yes. Seed 28417, one reader: gear, rpm zone and lights right on all eight frames; 75, 86, 92 and 103 mph against 75.4, 85.8, 92.5 and 103.0.
- V7 yes (`sheets\e_stages_glance_squint.png` of look 9). The shift against the last frame before it: RL12; the same in the palette of a red brand. In the squint view too: a violet ring at idle, partly white in cruise and build-up, whole and white with chevrons at the shift, grey on the limiter, and the arrow heads lit or dark.
- V8 yes. Trip 24 px, rpm 38.8 (35 with five figures), speed 43, gear 52; compact 50, 88 and 168 (floors 17.7 and 40). The thinnest stroke is 2.9 px.
- V9 yes. The limiter's flash map holds the two arrow heads and no digit.
- V11 no by the letter, by rulings: `static` joins all still parts into one area, p95 0.448 (cap 0.20). In it are the print at its one constant 0.45 (board v5b, R0 PASS), TJX's logo at 0.60 (Lead · Design's level for it), the lime face at 0.27 (0.28 allowed, a printed dial) and figures that are the same in all four states. The metal alone: p95 0.200, brightest 0.318; what never changes in it 0.095. Static is dimmer than live (p95 0.927). Face light Dim and Dark take the print to 0.30 and 0.195.
- V12 yes. No red; white 4 to 7 % of the picture (`index.html`); every stage reads without its colour (`checks\cvd_03_redline_strobe`). The brand's colour enters nowhere: with the palette of a red brand all 186 pictures of the set are the same byte for byte (`14_red_brand`).
- V18 yes for each part the dash has (`audit\cruise_drift_1to1.png`, `audit\joinery_x3.png`):
  - Light: L1 to L3 yes, one room for all parts, each light once since a2693706 (L3 was a no before). L5 yes. L4 not applicable, no needle; the pendulum's bar keeps its light on the room's upper side.
  - Shadow and edge: S1 to S4 yes: the frame's shadow on the glass, the ring's in the recess, the pendulum's own that moves with it; no fringes.
  - Metal: M1 to M8 yes. Carbon: C1 to C3 yes, tows 5 to 6 px. T1 yes, the crown. T2 not assessed: only a near black strip of the airbag's leather is in the picture.
  - E4 yes: the cover glass adds 0.024 at most. N1 skipped, as its own text says (the sequence holds the lateral G). N2 yes. W1 to W3 yes.
  - Not applicable, no such part: G1 to G23, E1 to E3, T3, N3 to N5.
- V21 yes. No stall. One jump, at frame 28: the limiter's first frame, on which the ring's lit cells calm to 0.50. Gear, cells, arrows and strobe change on the frame the data does.
- V22 yes. 10 Hz, 3 frames on and 3 off, 35 × 36 px each; worst field 1,294 of 21,526 px²; no red; 0 px over the held shift. Slower flashing is not in the pictures: the code has one strobe (10 Hz) and one breath (2 Hz).
- V23 yes (`sheets\f2_gear_change_39_to_50.png`, all twelve frames at 1:1). The 4 stands on frame 42, the first one of the new gear; its tile brightens for that frame. On frame 43, on which the revs fall, arrows and chevrons are dark. Nothing blank, nothing double.
- V24 yes. Every change follows the data; at idle frames 6 to 9 stand still (under 0.1 %).
- V25 yes, with one thing said openly. Before is `main`'s placeholder (`docs/handover-shots/cluster-koenigsegg_gyro-before_02_mid_cruise.png`; all goldens beside it: `renders\goldens_4d60f605\before_after.png`). It was no dash yet ("UNDER CONSTRUCTION", a bar, a row of dots). Its gear was nearly three times as tall and stood in the middle; ours is the car's (V4).
- V26 yes. GitHub drew all five on lavapipe, and each was opened before it went into git: 01 to 04 in run 51183052569 (5014d6ac); 02, 03 and 04 once more in run 51197433222 (dc91283a), after the Rust review moved the POWER gauge (891, 434 and 857 px differ, all in that gauge but for 9 px at most of 1 to 3 levels); the fifth, cruise without the outside frame, in run 51209128398 (4d60f605), where it is the one new picture of 393 and no other one moved. On the glass it is the framed cruise again (19 px differ, by 2 levels at most). Each was laid over the card's picture of the same state: outside the logo zone about 1 % of the pixels differ by more than 24 levels, all of them on edges, no patch. The test bench has no car logo, so the panel shows the driver's name and the crown is blank.

**Automotive hardware parity.** AHP1 to AHP7 and AHP11: "Direction check".

- AHP8 yes. The ring's lime cells begin at the live car's own shift point, the arrows fill over the last 8 % before it, the heads strobe on its limiter; drawn at 4,500, 8,500, 8,700, 18,000 and 20,500 rpm. The real car has no shift light to copy (`RESEARCH.md` section 3).
- AHP9 yes. No race or lap slot; every value is checked telemetry, and before the car has moved the trips read 000.
- AHP10 as V25. AHP12 yes (`audit\joinery_x3.png`): corners, feet, the ring over the recess, the G-meter's hub.

**Optical and OLED physics.** OOP1 to OOP4 and OOP11: "Direction check".

- OOP5 as V11. OOP6 not assessed: the catalog lists the cockpit view only.
- OOP7 yes, no dark or pale fringe at x3. OOP8 yes: no bloom; the chevrons' halo (4 px, 0.02 of their light) is the only glow and ends in black.
- OOP9 yes for the parked look: `01_idle` takes 0.172 ms of the card in the full layout, 0.168 in the compact one, 0.155 without the outside frame and 0.209 with the frame at its stop (budget 0.5). The frames the app dims after 30 s take 1.262 ms of CPU at p50, the same as the placeholder's (`renders\bench_2026-12-22\parked.md`, `parked_scaffold.md`). The card's time for a dimmed frame by itself: NOT ASSESSED, no tool times it; the app lays one dark layer over the same picture. OOP10 yes: no fuel, no race page.

**Driver glance and motion.** DGM1, DGM2, DGM8, DGM10 and DGM15: "Direction check".

- DGM3 as V5, DGM4 as V21, DGM5 as V23, DGM6 as V9 and V22, DGM9 as V24.
- DGM7 yes. `only_the_arrows_heads_follow_the_limiter_style`, `breath_never_goes_dark_and_steady_never_changes`; nothing else alternates.
- DGM11 yes. Limiters from 4,500 to 20,500 drawn; `hostile_values_leave_every_part_finite`; siblings in `RESEARCH.md` section 9, point 9.
- DGM12 yes. One view, so no switch between two; the pictures load once in `make`, and `warm_frames_do_not_allocate` passes.
- DGM13 yes. All five written on lavapipe by GitHub, opened (V26) and found unchanged by the second run (run 51215836979 on 7abf1b2d, "GOLDENS GREEN", 393 pictures); no `*.actual.png` in the folder, none ever written by the card.
- DGM14 yes. Nothing replays after a gap (`every_part_is_in_place_on_the_first_frame_after_a_gap_and_after_loading`), and gear 10 fits (board 07, `every_figure_holds_its_size_and_its_place`). Over the new gear nothing of the shift or limiter look is left once the revs have fallen: no strobe, no arrow, no chevron (RL10).

## Second opinions (once each, on look 9)

**`design:design-critique`**

- Holds: gear, rpm and speed stand on one axis; the rev ring's stages differ even at a squint; cells, lime line and violet tile are one family; the metal frames the screen and does not outshine it.
- The lime G-meter is the largest area of one colour and stands alone at the left, so in cruise it catches the eye before the gear. Kept: it is the car's, and its face is held at 0.28 (board v5b).
- 008 and 000 have no word beside them. Kept: the car has none.
- In the compact layout POWER and BOOST stand outside the ring and not on the arcs they name. Kept: board v5c, R0 PASS.

**`design:accessibility-review`**, for contrast, use of colour, flashing and motion only

- 1.4.3 yes for every live figure (4.5:1 or more in the glance view). Print is 9.5:1 on the glass at 1:1 and 3.1 to 4.9:1 in the glance view, where the project asks for 2.5.
- 1.4.11 yes for what carries a value: a lit ring cell is 18.5:1 on the glass and 6.6:1 against an unlit one (3.7:1 on the limiter), a lit arrow head 7.0:1 on its band. Parts that wait are weaker: an unlit cell 2.8:1, an unlit head as bright as its band.
- 1.4.1 yes: every stage reads in the luminance-only view (`checks\cvd_03_redline_strobe`).
- 2.3.1 yes: the figures are under V22. The driver can also choose a 2 Hz breath or a steady light instead of the strobe.
- Motion that no data drives: none in the dash. The app's own pixel orbit against burn-in moves every dash alike.

## Rust review (one fresh reader, read only, on eec14cc7, 2026-12-22 23:04 UTC)

The `rust-review` skill with `rust-skills`, over the module and its recipe. Each of the 16 findings was checked in the code before anything changed; every fix in the dash that a test can hold has one that failed before it.

| # | Finding | Outcome |
|---|---|---|
| 1 | POWER filled against a peak the dash kept itself: after a change of camera 150 kW filled the row, and the menu's sample engine (450 kW) stayed in it. BOOST kept the sample engine too | fixed: POWER's full scale is the shared trip's peak, and only driving moves either (`a_gauge_is_full_at_the_most_the_car_has_shown_while_driving`). POWER now reads 0.17, 0.69 and 0.17 in states 02 to 04, nearer to the board (0.3, 0.85, 0.2), so those three goldens were drawn again |
| 2 | Five rpm figures overlapped in the full layout, by up to 3.4 px | fixed, on board v5f first: 35 px tall, 31.9 px apart. The test now holds Russo One's widest digit, 0.886 of the cap |
| 3 | BOOST is not hidden on a car without a turbo, though three pages said so | the pages say what is built; "Departures" above, and "Next round" in `TASK.md` |
| 4 | The lamps over the metal swept in for 0.15 s when the dash came on in a bend, and `animating()` did not know them | fixed (`the_light_is_in_place_on_the_first_frame_and_after_a_gap`) |
| 5 | The recipe wrote its runtime files before the plate gate had decided | fixed: nothing is written before the whole run has passed, and a look test writes to the scratch folder |
| 6 | A new weave under the old name was taken from the render cache | fixed: the material carries the fingerprint of both textures |
| 7 | The test that the core stays level drew the core alone, so a core that leaned with the frame would have passed | fixed: it compares the whole screen piece by piece. With the core moved into the frame's turn it fails |
| 8 | The second trip figure could count from the place where the previous car stood | fixed (`the_stint_never_counts_from_another_cars_place`) |
| 9 | A `levels.txt` that cannot be read, or holds a word for a number, counted as none | fixed: an error |
| 10 | A typing error in `--only` built nothing and reported success | fixed: an error |
| 11 | Two lamps of the G-meter's window lie in one plane | next round, with the next render of the G-meter; its plate has passed as it is |
| 12 | The rpm hold kept up to 67 rpm on the figures and the ring when the engine stood still | fixed (`an_engine_that_stands_reads_nothing`) |
| 13 | One missing picture dropped its whole set without a word in the log | fixed: a warning with the set's name |
| 14 | Four comments and two test names here were out of date | fixed |
| 15 | Second copies of shared code | fixed: `fh6_kit::math::smoothstep`, `fh6_core::trip::MOVING_MS` and `common::SpeedReadout` in their place |
| 16 | Three small things in the recipe | two fixed: the procedural weave that only a test used is gone, and the ledger names the models that are installed. The limit on lamps stays where it is, after a room is built and before Blender starts, because every loop that adds a lamp counts in whole numbers |

## Verification output

- 2026-12-23: dc91283a, GitHub's check 51197312992 all green; goldens 51197433222 drew 02, 03 and 04 again (the POWER gauge). 4d60f605: check 51209091110, all jobs green but one test of the menu, which took this dash as its example of one without a housing; it takes LfaV10Nurburgring now (808527ba, the Coordinator's yes 00:50 UTC). Goldens 51209128398 on 4d60f605: one new picture, no other one moved.
- 2026-12-23, 7abf1b2d (all five goldens and `main` bacb8453 in it): GitHub's check 51215723736 all green; goldens 51215836979 "GOLDENS GREEN 7abf1b2d", 393 pictures compared with `main`'s code, "5 change with this branch and are in git as they are drawn".
- 2026-12-23, 0ef08da4 (pages, handover pictures and one more test of this dash): GitHub's check 51218794733 "ALL GREEN 0ef08da4".
- On this PC, with the test of the two other forms: "67 passed; 0 failed" for this dash, clippy over `fh6-clusters` exit 0.
- On this PC, `main` 91fe5b30 merged in (9894f858): "81 passed; 0 failed" for this dash, its row and the housings; clippy over `fh6-clusters` and `fh6-osd` exit 0. That merge changes only the shift pods and limiter lamps of `common/`, which this dash does not draw, so the pictures and the bench of 4d60f605 stand.
- The recipe proves itself: run once more from the start (2026-12-23 00:37 to 00:46 UTC) it gives the airbag's ring, the G-meter and the pendulum byte for byte, and the frame's three pictures with the same alpha and at most 1 level of 255 apart in 745 to 781 of 201,334 px, the card's rounding. The pictures in git are the ones that passed the asset check.
- GitHub, 2d5cad5d, run 51091873040: `forge`, `test-rest`, `test-dashes`, `lint`, `tools` all success. This dash's 42 tests in `test-dashes` and 18 in `test-rest` (the recipe's among them) are all `ok`; `dash_gates`: "19 passed; 0 failed".
- On this PC, 4b10b2d8: clippy exit 0; "60 passed; 0 failed" for this dash. With `main` 4dcb523b merged in (eec14cc7): clippy exit 0; "75 passed; 0 failed" for this dash, its row and the housings. GitHub's check, all jobs green: 04356810 (run 51144797091), 8c1916d3 (51172028169), 5014d6ac (51182883217); eec14cc7 (51192771609). Goldens: run 51183052569 on 5014d6ac drew the four, and run 51192892185 on eec14cc7 found them unchanged ("GOLDENS GREEN eec14cc7 … 4 change with this branch and are in git as they are drawn"). The Rust review's fixes move the POWER gauge, so 02, 03 and 04 are drawn again.
- Least scale in a binnacle, on the code's own pictures: full 0.82, compact 0.42 (gear 7:1, live figures 4.5:1, each on its own ground; `D:\FH6\dashes\koenigsegg_gyro\renders\least_scale_2026-12-22.txt`).
- The code against the boards, drawn as SVG at 4K: 0.09 to 0.81 % of the pixels of the full layout and 0.16 to 0.36 % of the compact one differ by more than 24 levels (font edges).

## Over the car's own display, only dimmed

TJX, 2026-12-22 21:50 UTC: "sometimes we just dim the original display or dash cluster in place of mine it might need oiled background / housing with some bevel like carbon or other material or it might flow nice without".

**Black, the ground of its own row** (`binnacle.rs`, `pane(rect(-608, -315, 608, 240), 0.82)`). Tested with Lead · Design's tool over an Alpine and a Subaru dimmed to 73 %, 1:1 (`renders\dimmed_2026-12-22\nothing_or_black.png`):

| | On nothing | On its row's black |
|---|---|---|
| 1. Nothing of the car's display to be read through, between or beside ours | Alpine yes; Subaru **no**, its fuel gauge stands beside the screen on the right | yes on both |
| 2. The glance values hold | yes; the case and the screen are solid | yes |
| 3. The ground has a finished edge | the case brings its own bevel | the shared pane's edge (Orchestrator · Scrim & dash fit) |
| 4. The dash stays the hero, the ground at most 0.20 | yes | yes, the ground is off |

**Without the outside frame** the answer is the same (2026-12-23 01:20 UTC, `renders\dimmed_2026-12-23\off_on_its_row_73.png`): on nothing the Subaru's temperature and fuel gauges stand beside the display; on the row's black both cars are clean, and the display's polished rim ends it.

My first answer, 22:00 UTC, was "nothing more", from a look at the dash alone; the Subaru says otherwise. The ground is as wide on the right as on the left, where the G-meter hangs, and so covers that gauge. Below 100 % the shared code does not draw it yet: Orchestrator · Scrim & dash fit is at work on that (`claude/scrim-dimmed-stand`). In this dash nothing changes. Since `main` 4dcb523b the same row also brings black glass over the whole binnacle at full cover (`own_cover`).

## Known limits

- The speed gives each figure a cell of one width, so 118 shows a gap between its 1s. `TextStyle::set_figures()` (pull request 277, a draft) sets figures by their ink; this dash takes it over once it is on `main`.
- The shared review states carry no steering. The leaning pictures come from a scratch switch that is not in git; a state with steering is asked of the coordinator.
- The second trip figure, the distance since the last stop, starts again when the host builds the dash anew after a camera change. The first one does not.
- On an upshift whose first frame still has the revs on the limiter, the kit keeps the limiter look for that one frame.
- The end of the ring's light and the rpm figures hold within 0.8 % of the limiter, so that nothing flickers while the revs stand at the shift point. When the revs fall, the light may stand up to 0.8 % (2 px) over them. It climbs without a delay.
- The logo on the panel is the shared dial art of `assets/logos/`: a word mark 206 px long as on board v5b, a badge 37 px tall. The strokes of that art are bolder than the lettering on the board. All dashes share it, so it was not changed here. On a Koenigsegg the maker's lettering is cut out of the same art and the car's line and high i are drawn to it; should that picture ever change its size, the dash shows it whole until the letters are measured again (a test says so).
- On the upper lip, the right lip and the G-meter the light still fades from one picture to the next. It is too soft there to show twice.
- The metal's light follows the lean only up to 3 degrees, while the frame leans up to 4: the plates have three keys and end there.

## Review panel

Open. It runs once, on the final build, and Orchestrator · Hypercar runs it.
