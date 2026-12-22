# TwinDialCharm: task

## Now

- Stage: board
- On the branch, not on `main`: `RESEARCH.md`, the frozen parts list in `spec.md`, the board IDs. `mod.rs` is the scaffold on both. No texture, render or dash code exists.
- Passed: board r2 (Lead · Design, 2026-12-15); its charm condition is met on r2.1 (2026-12-16). orch-retro gave the go for the next step on 2026-12-16 07:45 UTC. Branch, posts and mailbox have not moved since that day (checked 2026-12-22).
- Three shared rules are newer than the board, so it needs one more round first: only 42 px may strobe, the logo zone may not be an empty box, and a dash that ships has a compact layout.
- Measured on 2026-12-22 on four photos, two of them new to `RESEARCH.md`: the tachometer's sweep, the rings, the pointer, the place of the red zone and the LCD colour on r2.1 differ from the real cluster ([AGENTS.md](AGENTS.md), "Who you are"). They go into the same round.
- Needs: Penpot, then the 3070, then a build slot, then WSL goldens, then a panel seat.
- These pages were rewritten on 2026-12-21 from `e9a96cb0` (2026-12-16 07:45 UTC). The old ones are in `D:\FH6\dashes\twin_dial_charm\archive\pages_2026-12-21\`.

## Next action

In a copy of `boards\r2_1\gen\twin_board_r2_1.py` for r3, write a second `tacho()` to the measured dial: 221 degrees, the tick circle of `speedo()`, the zone inside the tick band, the gear in the cut-out, the pointer over a flat hub. In both versions let the caution zone and the red sector hold steady on the limiter, and only the last piece of the zone, at the limiter end, strobe white-hot. The proof is a strip at 1:1 of the on frame, the off frame and their difference, with a box of 42 px at most, glow included.

## Left, in order

### 1. Board r3
Lane: Penpot, a review
One round, so that Lead · Design is asked once, with EU beside the board:
- The strobe above, checked also for a car whose shift and limiter lie far apart. At 7,000 and 8,000 on an 8,000 scale the red sector is 99 px long, and only its last 24 px may strobe, with 2 px of glow: 33 px deep, that fills the box.
- The tachometer twice, as passed and as measured. On both dials: openings without rings, the pointer over its hub, orange LCDs, no 0 on the speedometer, the red mark at 55 on the mph face. The quarter gauges inside the hood, with their blue and red blocks.
- The "BRAND / NAME" box in the speedometer becomes the Porsche logo or TJX, readable at 1:1. The box is 92 x 30 px, where the Porsche wordmark is 7 px high; at 220 x 44 it is 16 px high. The real M5 wears its badge on the mask between the dials, and Alpina prints its name there, so look for the room there, clear of the charm.
- The hood view, which has no logo today, gets one, and the same dials.
- The compact layout: 1200 x 540, gear at least 168 high, speed 84, other text 42, over the GT-R at 1:1 and the Subaru (`D:\FH6\orchestrators\scrim\compact\COMPACT-BOX.md`). Left out, it costs a second board round before the dash ships.
Done when: Lead · Design has passed r3 with an answer to each change, and its IDs are in `README.md`.
- Done: no

### 2. Textures
Lane: the 3070, a review
ABS grain for the mask and the hood, film grain for the faces, in one request. The leather of the fob goes with the charm, item 4.
Done when: each is in `masters\` with its seed and has passed Asset check.
- Done: no

### 3. Realism: the hardware
Lane: the 3070, a review
On r2.1 the hood is a flat shape with a dot pattern, the bezels are even grey rings, the needles flat wedges, the hubs balls with a white oval, the glass one hairline, and the quarter gauges float outside the hood. Render them after the Blender plan, from one scene in one session: the cockpit plate, the hood plate, the compact plate and the two pointer sprites. Send them in one request with one FG1 sheet.
Done when: the parts have passed Asset check on every light key and stand beside the real cluster and the film stills in `D:\FH6\shared\references\film-bar_2026-12-21\` with no part that reads flatter.
- Done: no

### 4. The charm's place in the shared code
Lane: none
Others owe both halves, so ask now. The coordinator owes the `CentreNotch` lane and this dash's row; both come after the limiter-style work merges. Tools · Blender builds the sprite sheets of the fob (C5) and the piston (C4): CHARM-SPEC gives it all six charms, and its mailbox holds no row about them (read 2026-12-22).
Done when: `common/charm.rs` on `main` offers a charm for this dash, and the sprites have passed Asset check.
- Done: no

### 5. First build and direction check
Lane: a build slot, the 3070, a review
Cockpit, hood and compact come from one geometry table, so that the direction check sees all three at once.
Done when: `mod.rs` has no `Scaffold::new`, the cruise renders match board r3, and orch-retro has said yes to the look.
- Done: no

### 6. Finish the build
Lane: a build slot
The two centre pages, the three fallbacks, the five colour and page options in `spec.md`, the charm.
Done when: the dash tests cover the zone at limiters from 4,500 to 20,500 rpm, each fallback, and the charm lane check.
- Done: no

### 7. Verify
Lane: a build slot, the 3070, WSL goldens
Done when: `dash_gates` passes, the flash audit passes on a held limiter, a low-rev and a high-rev car are rendered, GPU is under 0.5 ms, and the goldens of both views match twice on WSL lavapipe.
- Done: no

### 8. Handover, closing review, panel, merge
Lane: a review, a panel seat, WSL goldens
Done when: every closing line is answered, orch-retro has run the six-lead panel, each confirmed finding is fixed, and `MERGED TwinDialCharm` is posted.
- Done: no

## While you wait

- Put EU and ALP into `references\SOURCES.md` as links, and the numbers of "Who you are" into `RESEARCH.md` 2.1 with how each was measured. Correct F13 there: the M5 has its badge on the mask, not on the speedometer. Still open: the rpm at which each bar of the red zone starts, and the figure height on ALP.
- Time the real pointer from an onboard video of an E34 M5, frame by frame: how long the fall after an upshift takes, and whether it swings past. No such timing is on file, and the 0.070 s token stands beside it unproved.
- Write `zones.rs`, with no `Painter`: caution bars, red sector and the strobing piece from `shift_rpm`, `limiter_rpm` and the scale's end. Write its tests at limiters from 4,500 to 20,500 rpm and with `no_shift_cue` set.
- Write `page.rs`: the 5 x 7 letters, the ring of 120 points, the trip computer and the "NO POSITION" fallback, with their tests.
- Write the recipe body in the order of the Blender plan, with the board's numbers in one table at the top, so that a changed board changes one place.
- Lay out the FG1 sheet and the list that names one real photo for each part, which Asset check asks for (A4).

## Open questions

| Question | Who answers | Since |
|---|---|---|
| The tachometer on r3: as passed (270 degrees, gear in a box) or as measured (221 degrees, gear in the cut-out)? On the review car the end of the zone would stand about 96 px from the cut-out, against 105 px from the gear window now (RL20). | Lead · Design, on r3 | 2026-12-22 |
| May the grey rings go, the pointers lie over their hubs, and the LCDs turn from peach to orange? The passed board has all three. | Lead · Design, on r3 | 2026-12-22 |
| May copies of the web photos of the real cluster be kept on the FH6 drive? The comparison sheets need them. | TJX, asked through the desk; no answer on file | 2026-12-15 |
| Are fuel, tyre temperature, world position and the sign of lateral G right in the real game? | the coordinator, at the real-game check | 2026-12-15 |
