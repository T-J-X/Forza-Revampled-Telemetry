# SimPitWall: status (2026-12-22 23:41 UTC)

**2026-12-23 01:47 UTC, saved and at rest (the week's allowance is at 95 %).** Board r6 stands in all states, Lead · Design said yes to its print and its frame-off version (01:23 UTC), the three corrections are drawn, glance and board check yes. The metal is a processor preview; the real render (look test 3) waits in the card's line. As real as the film: not yet. Next step: `TASK.md`, "Next action".

Owner: the chat "Build SimPitWall dash" (1 · Motorsport), until MERGED. Directed by Orchestrator · Motorsport. Own mailbox: `orchestrators\mail\SimPitWall.md`. The plan with its next step is `TASK.md` on the branch `claude/dash-sim-pit-wall`, draft PR #148.

## Stage
At work since 20:04 UTC, on TJX's word in the dash's chat. Steps 3 and 4: granite and Blender plate, with the dash already in code.

- **Board r5c:** r5b (R0 PASS, full and compact, Lead · Design, 07:48 UTC) with Lead · Design's answers 92 to 95 in it. Sources and renders: `boards\src\r5c\`. The Penpot page `07 · SimPitWall` shows it: nine full frames and seven compact ones, each compared with its local render (only the edges of the type differ).
- **Code:** the whole full-size layout as r5c draws it, on the plates of the r4 design. The review pictures start after a practice lap, so the graphs are full. GitHub passed `11e1aa4e` (all green: black glass behind the dash, two marks that point at the gear on the limiter, the tests of the limiter law). `48a41751` is being checked: the logo's place, and an arm that stands still while the engine shakes by a few rpm.
- **Plate:** the first look test (22:01 UTC) is **not as real as TJX's film**: `renders\film_look1_2026-12-22.png`. Flat bars mirror an empty room, the arm is flat grey, the stone reads as gravel. The metal is built again as three milled bodies with rolled edges, and with near windows of light, at the level of the AmgMbuxClassic frame TJX praised at 22:05 UTC. Look test 2 stands in the card's line since 22:35 UTC.
- **Compact layout:** on the board and in the recipe. Its code comes after the merge, when Orchestrator · Scrim's switch exists.

- **Checks on the board:** the three rev states differ without colour (`boards\src\r5c\render\checks\cvd_three_states.png`); still print and rails stay at 0.197 of the 0.20 allowed; over a car display that is only dimmed the dash needs its black glass (`renders\dimmed_2026-12-22\r5c_on_alpine.png`). 
- **Flash audits** (`renders\motion_2026-12-22\`): limiter hold, top gear's limiter and breath style: yes, the end piece alone runs at 10 Hz in 39 x 20 px and there is no red flash. Held shift: no, the arm shook with the engine; mended in `48a41751`, new pictures are in the light lane. A 3,400 rpm and an 18,000 rpm engine read right.
- **Board r6 begun** (`boards\src\r6\`): r5c with TJX's pearl logo; the new metal follows after a yes.
- **Handover:** drafted in `handover-draft.md` and `handover-draft_limiter.md`.

## Next
1. Look test 2, and the same question beside the film. After a yes the full set of plates, FG1 to FG12, Asset check, Lead · Design's stage 4.
2. Plates into the code, first renders, direction check, flash audit over a limiter hold of 21 frames or more.
3. Goldens on GitHub, live bench, product page, HANDOVER.md, closing review, READY FOR GATE, panel, merge.
4. Lettering: TJX wants a modern look for every dash (21:39 and 21:42 UTC). The plan is due tonight as `reviewers\modern\MODERN.md`; until then no new font here.

What Lead · Design hears with the plates is listed in step 2 of `TASK.md`.
