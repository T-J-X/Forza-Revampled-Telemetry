# FaradayMandala: task

## Now

- Orchestrator · Abstract owns item 7. The rod check uses `codex/qualify-faraday-mandala-383fa6c9` on signed main `383fa6c9`, which includes the isolated tube test. PR 25 is historical. [#109](https://github.com/T-J-X/Forza-Revampled-Telemetry/issues/109) closed into [#290](https://github.com/T-J-X/Forza-Revampled-Telemetry/issues/290). Visual review stays open.
- Stage: the hardware is being rebuilt to the bar of TJX's film. v26 (board r13, plate v23) passed Orchestrator · Abstract's gate on 2026-12-22, 19:24 UTC. The panel of that evening sent back a list, and at 20:08 UTC TJX said about every dash: "keep going, make them all look like the blender renders". Both are answered in one round. The order, with its six points, is `ORDER.md` in `review\film-bar_2026-12-22\` on the drive; the panel's list is `review\panel_r3\FINDINGS.md`.
- **Numbering:** board **r14**, version B, is this hardware: one cast body, a rev arc and a thin ring round the gear as lit glass tubes, the amber and red zones as a rod of tinted glass, and a shade on the liquid. Its code is v27.
- The r14B recipe and code are present. The active set still uses r13 hardware and lacks `lamps.png`, `zone.png` and `zone_light.png`. Keep the seven changed recovery images separate until Asset check and the film comparison pass.
- The Project Lead on look render "housing 3", 2026-12-22, 22:01 UTC: "this is the step we wanted", yes to the lit tube, its light on the rim and the cells of the liquid. Three points come before the final plate: lift the two shoulders and the arms (.13 to .16, about .04 in the middle, one broad light that fades along each arm); make the zone from 7 to 9 the same glass tube; and TJX's pearl logo instead of the Porsche (`shared\logos\tjx\tjx_dial.png` on the drive).
- Beside the film, Orchestrator · Abstract said yes to the ring, the tube, its light on the rim, the liquid and the collar (22:30 UTC, last section of `ORDER.md`). The whole dash gets its yes or no on the sheet of the final plate, with no test round in between.
- Taken up in the code: the liquid mirrors the shift colour itself; the arc's hot top turns 30 degrees towards yellow and the thin tube 9, so that neither goes pink; the limiter's tube is full of white light. Lead · Design said yes to both turns and to the thin tube as the gear's sign on the limiter (RL20) on 2026-12-22, 22:45 UTC, and asked for two things more, both in: the print beside the orange arc reads 38 to 42 degrees, and the white tube lights the metal and the ticks beside it as the orange one does. No tick crosses the glass of a zone: there the ticks stand beside it on the plate, and a figure is its own mark. All of it is numbers in the code, nothing in the plate.
- The housing's shape and light are in the recipe since `2f8dfdf2` (2026-12-23): a fine rail and groove along the outline over a round shoulder, and five broad lights near the housing, the strongest over the left display. The first real render (2026-12-23, 02:16 UTC) had .239 on the left end's outer 20 px and .118 on the right, and the recipe refused it with a p95 of .203: a lamp that near is up to three times as bright in Blender as in a sketch. The lamps are weaker now, calculated on that render (`ggx_pick.py`; it meets the render within about 20%): .152 on the left and .109 on the right (the film .135 and .109), the upper edge falls from .17 to .04, the whole plate's p95 is .162. The render of 02:40 UTC has .170 and .106, and a p95 of .14. The turned plate is darker and finer since `d151e654`: the new lights stood behind the figures and took the 1 to 2.04:1. A sketch has no glass: the tubes, the rods of the zones and the scale's figures are judged on the final plate.

## Next action

1. Recover the 23 December `beside_film_final_plate.png`, original measurement boxes and native frame hashes from `review/film-bar_2026-12-22/` and its `tools/` folder. Match them to the seven r14B candidates at `64da87dc` and unchanged shade before comparing results. The 23 December 02:40 UTC render record names recipe `af368063`. Measured on it: outer 20 px .170 on the left and .106 on the right (the film .135 and .109), upper edge .18 to .04, p95 .14 on all three keys, no even face. In the program: figures 2.70:1 and more, thin tube 3.16 and more when lit, gear 13.7 and more, lit amber 3.78, lit red 3.23. The gate tool says no to `lamps.png`, `zone_light.png` and `shade.png`: these are light and shade layers, not plates.
2. **Unlit rods still need 3:1 at the glance under .20.** The December sheet reported 1.8 to 1.9:1. Repeat the [rod check](SKILLS.md#r14b-rod-check) at idle and cruise. Measure amber and red separately against the ground on both sides, with clear glass, tint and print isolated before changing `ZONE_TINT`. Check both held limiter phases. The white endpoint can move the red box across 3:1 while the rod stays unchanged. Keep the [archived probes](HISTORY.md) separate from the original sheet.
3. **Letters, ordered by Lead - Design (01:41 UTC), before the goldens and the panel.** The list is `reviewers\modern\FACES.md`. Gear Jost 600, cap 116 (N about 105, 10 about 92), 13 px of black round each. Speed Jost 500, cap 60, rpm Jost 500, cap 44, both with `set_figures()`, now on main. The words rpm and mph and the scale IBM Plex Sans Condensed 600, cap 26 to 28, 2.5:1 at the glance. Number and unit stand together in the middle of their window, the unit 12 px behind the number. A new gear stands whole and still on its first frame. One picture, old above new, with 4, 8, N and 10, goes on the next sheet to Lead - Design. Resolve `24440 RPM` in the 274 px window first. The kit’s `set_room()` uses 4000 above 1999, so check the actual five-digit width. Include KM/H and the 9/10 and 99/100 transitions.
4. Send the sheet and FG1 to FG12 answers to Tools · Asset check and put the rail on board r14B in Penpot. The equal-area RL11 test over `lamps.png` is in `light_tests.rs`. Verify the actual sweep with the reflected light and print, then the limiter endpoint in both phases and the full 3%, 5% and 8% bounce sequences.
5. The gate's yes on that sheet, the evidence of `FINDINGS.md` sections 1 and 3, new goldens, and the `pane` row in `binnacle.rs`. The ground over a dimmed car display is OLED black: the cast body is a case of its own, but the logo stands beside it, and nothing a dash lights may stand on bare carbon. The audits' answers are drafted, open lines marked `??`: `audits.md` in `review\film-bar_2026-12-22\tools\`, beside the measuring scripts.

## Left, in order

Items 1 to 6 are done. Item 7 is the round now running.

### 1. The limiter hold (GF5)
Lane: a build slot
Built in v24, green on GitHub. Four points go beyond the ruling, and Orchestrator · Abstract agreed to all of them on 2026-12-22, 10:59 UTC: the held rpm and the digits only rise while the look holds; the breath and the steady light run on `limiter_held`; in Strobe the last 9 degrees are dark on held frames off the limiter; the cut starts and ends on the signal's own frame. The still pictures stay the same, so a note under board r11 is enough.
The tests on bounces of 3, 5 and 8% are in the code, the note that the digits can show the peak for up to 0.5 s after a lift is in `HANDOVER.md`, and the 79 frames are named.
Done when: the flash audit passes over a bounce in Strobe, Breath and Steady.
- Done: yes, on `e4412b4b` (`HANDOVER.md`, "Limiter hold (v24)").

### 2. Board r13: metal and rig in one round
Lane: Penpot, a review
The panels of v15 (finding 5), v16d (D16) and `f58ac408` (G12) each sent the metal back for hooks and nuts, and v25's cruise still showed them. One board settled every visible point, beside the laboratory photograph and a film still: the net, the line at the wall, the panel the metal mirrors, the band without speckle, the lip, the pods and necks. Show rest, cruise, shift, limiter, and 3,000 rpm with the throttle open, where the squares must read. The brim round the gear is a variant B.
Done when: P1 is posted and R0 is yes, with a yes or no on the brim.
- Done: yes, 2026-12-22: Orchestrator · Abstract 14:07 UTC, Lead · Design 14:21, both with the brim. Conditions P1 to P4 and C1 to C4 are in `review\R0_board_r13.md` on the drive

### 3. Panorama and plate v23
Lane: the 3070, a review
Rendered on 2026-12-22, 15:40 to 15:41 UTC: the lamp's picture, plate v23 and the brim. The numbers are in `HANDOVER.md`, "The metal drawn anew"; the request is in `asset-check\INBOX.md`.
Done when: Tools · Asset check says PASS on both, with FG1 to FG12 answered, and Lead · Design passes stage 4.
- Done: yes, 2026-12-22: Asset check PASS on all seven pictures (Check 8), stage 4 PASS with two small code changes, both in (`ec24c719`)

### 4. The metal in code
Lane: a build slot, the 3070
Written on 2026-12-22 (v26); the measurements wait for the plate.
Done when: at cruise the largest joined piece of light holds over half of the lit area, `flash` passes on the pull and on both held stretches, the gear keeps 7:1, and the GPU stays under 0.5 ms.
- Done: yes. The largest joined piece holds 0.91 of the light at cruise. On the pull the flash area, the WCAG count and the red line pass; the strip-height line says no (61 px) for moving waves, which Lead · Design ruled no fault. Both held stretches pass. The gear is 13.9:1 or more, the GPU 0.38 ms at most

### 5. One gate on one head
Lane: the 3070, WSL goldens
The pictures come from GitHub's exe for that head (shared rules, section 10). Until TJX allows the download, a local build of exactly that head will do, with the head, the cargo line, the time and the SHA256 in the log (Orchestrator · Abstract and the Project Lead, 2026-12-22). They are compared with the `6da2adaa` set in `review\r13\`, and each change is named. With them go a flash audit over the pull, both held stretches and a bounce, the full measurement log with the parked GPU time, the goldens twice, one bench pair, and 1:1 crops of the logo zone in four states.
Done when: READY FOR GATE is in Orchestrator · Abstract's mailbox, it answers GATE YES, and the head has not moved since.
- Done: yes, 2026-12-22, 19:24 UTC, on `263659d6` (code `a759b444`); after it only .md

### 6. The panel
Lane: a panel seat
Six seats and the checker, on `263659d6`.
Done when: the result is in `review\PANEL.md` and in `HANDOVER.md` under "Review panel" with all seven names.
- Done: yes, 2026-12-22, 21:03 UTC: the list is `review\panel_r3\FINDINGS.md`, the text for the handover `HANDOVER_section.md` beside it

### 7. Answer the panel, on hardware like the film's
Lane: Penpot, the 3070, a build slot
Section 1 of the list goes with the new plate, and its numbers are shown afterwards. Section 2, the code: all twelve points are in, with tests. Sections 3 and 4 are the evidence, the handover and the research notes: 4 is done, 3 waits for the final build. After it three seats look once more, without a checker; Orchestrator · Abstract starts them.
Done when: every confirmed finding is fixed or reported, no hardware or material gap is left open, and Lead · Design or the Project Lead has said yes on the sheet beside the film.
- Done: no

### 8. Merge
Lane: GitHub
Once the panel is clean, write `ready, <sha>` in the coordinator's mailbox, with the head of the green golden run, and leave the branch alone: the merge train does the rest (`docs/merging.md`).
Done when: the steps of root `AGENTS.md` rule 16 have passed and `MERGED FaradayMandala` is posted.
- Done: no

### 9. After the merge
Lane: none
Offer the ring strobe to `common/`, and settle the lamp-release fix, PR 131, which moves `BoschDdu`'s goldens a little.
Done when: PR 131 is merged or closed with a reason, and Orchestrator · Abstract knows where the ring strobe is.
- Done: no

## While you wait

- Count the net on each new cruise render, as SKILLS.md, "Count the net", says, and write the number beside the photograph's.
- Lay out the FG1 sheet and the answers to `panel_r2\checker.md`, with an empty field for each new crop.

## Open questions

| Question | Who answers | Since |
|---|---|---|
| Ruling A took the lamps off and lets the dish be the rev counter. Is that what "Isn't the Rev counter the animation ?" meant? | TJX | 2026-12-15 |
| Is the packet's cylinder count right in the real game, and what do electric cars and rotaries send? | whoever runs the next in-game test | 2026-12-01 |
