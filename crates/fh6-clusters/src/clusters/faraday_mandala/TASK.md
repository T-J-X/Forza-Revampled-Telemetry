# FaradayMandala: task

## Now

- Stage: v26 is finished: board r13 and r13b, plate v23, the brim, the lamp's picture and the code. Tools · Asset check and Lead · Design's stage 4 have passed it (2026-12-22, 16:01 and 16:02 UTC). Orchestrator · Abstract's gate said yes to every line on 2026-12-22, 19:24 UTC. The panel comes next.
- **Numbering:** r12 is the five-digit rpm (v25). The metal, the rig and the brim are board **r13**.
- On the branch: board r13, plate v23 and code v26. `main` holds the scaffold, its four goldens and the prebuilt studio maps.
- Item 1 is closed: the flash audit over a bounce passes in Strobe (5% and 8%), Breath and Steady (`HANDOVER.md`, "Limiter hold").
- **Orchestrator · Abstract, 2026-12-22 12:32: items 2 to 4 go in before the READY, on six terms.** (1) Board r13 gets its R0, then the one of Lead · Design, before the panorama and the plate, with the PRE-CHECK output. (2) At 5,200 rpm the net holds over half of the light at 10, 42 and 100% throttle, and no grey glint makes balls of the cells: black with one small dot, as in the photograph. (3) The squares at 3,000 rpm are separate sharp marks, as in Fig. 1b, never woven cloth. (4) Over the twelve-fold the gear is still read first, shown at glance size. (5) One round: the acrylic, the brim as variant B, the family's shift colour on every car (rule F, from the kit's `with_family_shift` once it is on `main`) and every other visible change stand on this board; after R0 nothing opens again. (6) v25 needs no more proof: its pictures stay as the "before".
- Lead · Design, question 271, the same day: the acrylic is a yes (black when off, satin, no speckle), and the brim goes on the board as variant B beside the fade: 3 px of the lip's chrome, one glint on the key's side, never a closed bright ring.
- The last six-lead panel, 2026-12-15 on `f58ac408`, said not ready. Rounds 10 and 11 answered it; no panel has seen the result.

## Next action

Wait for the panel: first the two hardware seats, then all six and the checker. Until the checker is done the head stays where it is, with no commit at all. The panel's findings are fixed in one round, and the evidence for what they touch is made again.

## Left, in order

Items 1 to 5 are done. The panel is next.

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
Six seats and the checker, with the briefs in `panel_r3` and the new head put in. The checker walks `panel_r2\checker.md` item by item.
Done when: the result is in `review\PANEL.md` and in `HANDOVER.md` under "Review panel" with all seven names.
- Done: no

### 7. Answer the panel
Lane: Penpot, the 3070, a build slot
Done when: every confirmed finding is fixed or reported, and no hardware or material gap is left open.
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
