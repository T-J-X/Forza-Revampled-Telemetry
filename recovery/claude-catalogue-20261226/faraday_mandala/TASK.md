# FaradayMandala: task

## Now

- Stage: verify, before a new READY FOR GATE
- On the branch, not on `main`: board r11, plate v22b and code v24 at `e4412b4b`. The four commits after it, up to `e91f7dfd` (2026-12-22 11:07 UTC), change two pages and no code. `main` holds the scaffold, its four goldens and the prebuilt studio maps.
- Both GATE YES of 2026-12-16 are withdrawn: the render exe had not been rebuilt after v22d, so v22d was compared with itself. Redone on `6da2adaa`, 150 of 161 pictures are identical to v22d, and 11 idle ones differ by one level in one or two pixels. Orchestrator · Abstract accepted that on 2026-12-22.
- Ruling of 2026-12-22 09:15 (Project Lead): the kit's limiter hold goes in first (GF5, PR 183), then one READY, one gate and one panel. PR 178 and PR 183 merge ahead of the dash.
- The hold is in (v24, `5884cee2`). GitHub's run 51031294664 is green on `e4412b4b`, all five jobs. Its pictures against the `6da2adaa` set: 97 of 176 identical, all 20 stills among them; the other 79 differ only in the metal, from the first limiter frame on, and all are named and shown in pairs (`review\r13\pairs_*.png`).
- The flash audit over a 5% bounce passes in Strobe (617 px at 8.6 Hz; 21,526 are allowed) and in Breath (nothing over 3 Hz). Asset check passed the etch on A12 (11:08 UTC), so no plate of r11 changes.
- Still to come for that head: the audit in Steady and at 8%, the measurement log, the brand crops, the bench pair and the goldens. The kit renders run one by one through the build lane; goldens and gate are planned for after 13:00 UTC (Project Lead, 2026-12-22 10:44).
- The last six-lead panel, 2026-12-15 on `f58ac408`, said not ready. Rounds 10 and 11 answered it; no panel has seen the result.
- Needs: a review, then Penpot, the 3070, a build slot, WSL goldens and a panel seat.

## Next action

Send Orchestrator · Abstract one row: the cruise crop beside the laboratory photograph, the count (0.02 against 0.6 to 0.8), and the question whether items 2 to 4 go in before the READY. The render, the measurements and the bounce audit of `e4412b4b` go on meanwhile, because board r12 needs them as its "before". Ask before the goldens start: a changed metal asks for the goldens, the bench and the READY again.

## Left, in order

Items 2 to 4 stand before the READY, because three panels have sent the metal back for one fault, and the render of 2026-12-22 still shows it. The first open question asks for that order.

### 1. The limiter hold (GF5)
Lane: a build slot
Built in v24, green on GitHub. Four points go beyond the ruling, and Orchestrator · Abstract agreed to all of them on 2026-12-22, 10:59 UTC: the held rpm and the digits only rise while the look holds; the breath and the steady light run on `limiter_held`; in Strobe the last 9 degrees are dark on held frames off the limiter; the cut starts and ends on the signal's own frame. The still pictures stay the same, so a note under board r11 is enough.
The tests on bounces of 3, 5 and 8% are in the code, the note that the digits can show the peak for up to 0.5 s after a lift is in `HANDOVER.md`, and the 79 frames are named.
Done when: the flash audit passes over a bounce in Strobe, Breath and Steady. Strobe and Breath pass at 5%; Steady and a run at 8% are queued.
- Done: no

### 2. Board r12: metal and rig in one round
Lane: Penpot, a review
The panels of v15 (finding 5), v16d (D16) and `f58ac408` (G12) each sent the metal back for hooks and nuts, and the cruise render of 2026-12-22 still shows them. One board settles every visible point, beside the laboratory photograph and a film still: the net, the line at the wall, the panel the metal mirrors, the band without speckle, the lip, the pods and necks. Show rest, cruise, shift, limiter, and 3,000 rpm with the throttle open, where the squares must read. The brim round the gear is a variant B.
Done when: P1 is posted and R0 is yes, with a yes or no on the brim.
- Done: no

### 3. Panorama and plate v23
Lane: the 3070, a review
The ComfyUI panorama first, then one plate with every change of the Blender plan. The etch leaves the band.
Done when: Tools · Asset check says PASS on both, with FG1 to FG12 answered, and Lead · Design passes stage 4.
- Done: no

### 4. The metal in code
Lane: a build slot, the 3070
The changes are the rows marked "r12" in the motion plan. Board r12 settles the numbers.
Done when: at cruise the largest joined piece of light holds over half of the lit area, `flash` passes on the pull and on both held stretches, the gear keeps 7:1, and the GPU stays under 0.5 ms.
- Done: no

### 5. One gate on one head
Lane: the 3070, WSL goldens
The pictures come from GitHub's exe for that head (shared rules, section 10). Until TJX allows the download, a local build of exactly that head will do, with the head, the cargo line, the time and the SHA256 in the log (Orchestrator · Abstract and the Project Lead, 2026-12-22). They are compared with the `6da2adaa` set in `review\r13\`, and each change is named. With them go a flash audit over the pull, both held stretches and a bounce, the full measurement log with the parked GPU time, the goldens twice, one bench pair, and 1:1 crops of the logo zone in four states.
Done when: READY FOR GATE is in Orchestrator · Abstract's mailbox, it answers GATE YES, and the head has not moved since.
- Done: no

### 6. The panel
Lane: a panel seat
Six seats and the checker, with the briefs in `panel_r3` and the new head put in. The checker walks `panel_r2\checker.md` item by item.
Done when: the result is in `review\PANEL.md` and in `HANDOVER.md` under "Review panel" with all seven names.
- Done: no

### 7. Answer the panel
Lane: Penpot, the 3070, a build slot
Done when: every confirmed finding is fixed or reported, and no hardware or material gap is left open.
- Done: no

### 8. Merge
Lane: WSL goldens
Ask the coordinator for the place in the line once the panel is clean. `main` will hold these new pages and the branch the old ones: keep `main`'s three pages, then add what is newer.
Done when: the steps of root `AGENTS.md` rule 16 have passed and `MERGED FaradayMandala` is posted.
- Done: no

### 9. After the merge
Lane: none
Offer the ring strobe to `common/`, and settle the lamp-release fix, PR 131, which moves `BoschDdu`'s goldens a little.
Done when: PR 131 is merged or closed with a reason, and Orchestrator · Abstract knows where the ring strobe is.
- Done: no

## While you wait

- Count the net on each new cruise render, as SKILLS.md, "Count the net", says, and write the number beside the photograph's.
- Write the test for the ring: sample the waves with `StandingWaves::sample` and the light with `RingLight::radiance_toward`, and hold the lit share at 10, 42 and 100% throttle.
- Write the lathe profile of the lip and the crowned pod faces into the recipe, without a render.
- Write the prompt and the mapping of the panorama: which circle of the octahedral map lies within 24 degrees of the zenith.
- Correct `RESEARCH.md`: 0.534 N/m is a measured value (section 2.2, departure 14), and departure 22 (thin lines instead of the photograph's web) can go, because the web lights 0.24 of the metal at cruise against 0.18 today (computed).
- Lay out the FG1 sheet and the answers to `panel_r2\checker.md`, with an empty field for each new crop.

## Open questions

| Question | Who answers | Since |
|---|---|---|
| May items 2 to 4 go in before the READY, so that gate and panel are asked once? If not, items 5 and 6 come first. | Orchestrator · Abstract with the Project Lead | 2026-12-22 |
| May a thin polished brim stand at the edge of the still middle, where board r11 has a soft black fade, and may the band's opal become black-and-white acrylic, black when off? | Lead · Design, at R0 of board r12 | 2026-12-22 |
| Ruling A took the lamps off and lets the dish be the rev counter. Is that what "Isn't the Rev counter the animation ?" meant? | TJX | 2026-12-15 |
| May the dash's chat download the `preview-export.exe` that GitHub builds for its head? Until then it builds the same head on the PC. | TJX, asked in the dash's chat | 2026-12-22 |
| Is the packet's cylinder count right in the real game, and what do electric cars and rotaries send? | whoever runs the next in-game test | 2026-12-01 |
