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

In a copy of `boards\r2_1\gen\twin_board_r2_1.py` for r3, rewrite `tacho()` to the measured dial: 221 degrees, the tick circle of `speedo()`, the zone inside the tick band, the gear in the cut-out, the pointer over a flat hub. Let the caution zone and the red sector hold steady on the limiter, and only the last piece of the zone, at the limiter end, strobe white-hot. The proof is a strip at 1:1 of the on frame, the off frame and their difference, with a box of 42 px at most, glow included.

## Left, in order

### 1. Board r3
Lane: Penpot, a review
One round, so that Lead · Design is asked once, with EU beside the board:
- The strobe above, checked also for a car whose shift and limiter lie far apart. At 7,000 and 8,000 on an 8,000 scale the red sector is 99 px long, and only its last 24 px may strobe, with 2 px of glow: 33 px deep, that fills the box.
- The tachometer as measured: 221 degrees on every car, and the gear in the cut-out one layer down, without a box. That is what makes it this dial. On the review car the end of the zone then stands about 96 px from the cut-out, near enough for RL20 (Lead · Design, 2026-12-22, no. 193).
- On both dials no grey rings, the pointers over their hubs, and orange-red LCDs. The gear has the heavier strokes that reach 7.7:1: `#FF9A50`, 4 px wider (Lead · Design, 2026-12-22, no. 194).
- No 0 on the speedometer, and the red mark at 55 on the mph face. The quarter gauges inside the hood, with their blue and red blocks.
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
| May copies of the web photos of the real cluster be kept on the FH6 drive? The comparison sheets need them. | TJX, asked through the desk; no answer on file | 2026-12-15 |
| Are fuel, tyre temperature, world position and the sign of lateral G right in the real game? | the coordinator, at the real-game check | 2026-12-15 |

## Recovered branch checkpoint (historical, not an active ruling)

The current task and latest review rulings above govern the next action. These exact branch-side conflict sections are retained for development continuity; earlier completion claims refer only to those earlier research or board stages, and no new visual acceptance is implied.

### Recovered section 1

````markdown
### 1. Research
Choose the era and the real twin-dial instruments this dash draws on, collect photos to `D:\FH6\dashes\twin_dial_charm\references\`, inspect the five shipped goldens, and settle from the real packet what can drive the fuel and temperature arcs (AGENTS.md rule 1). Every fact Cited, Computed or Our reading.
- Done when: `RESEARCH.md` is written with a frozen feature inventory and the photos are on the FH6 drive.
- Done: no. `RESEARCH.md` and the frozen inventory are written (2026-12-15, commit f9ececd4). The photos are linked in `D:\FH6\dashes\twin_dial_charm\references\SOURCES.md`; keeping local copies waits on TJX's yes (asked through the desk).

### 2. Reuse gate
Run `kit-and-prebuild-reuse-gate` `KPR1`–`KPR5` and write the inventory into `RESEARCH.md`: `needle_dial`, `bezel`, `housing`, `ShiftLights`, `HeroGear`, `TabularSpeed`, `LogoZone`, `fh6_core::trail`, the shared charm.
- Done when: the inventory has a yes or no per KPR line.
- Done: yes (`RESEARCH.md` §8; KPR4 NOT ASSESSED until step 4)

### 3. Penpot board
Take a Penpot copy and draw page `07 · TwinDialCharm`: 3840×2160 boards, cockpit envelope 1440×560 from (1200, 1515) and hood envelope 1760×400 from (1040, 1540), four states each, the centre page in nav and menu modes, the period shift lamp, and the charm's hang (anchor, length, clearance, rest pose, damping, limits). Review it with `fh6-visual-review`, then Lead · Design. Write IDs into `README.md`, export to `D:\FH6\dashes\twin_dial_charm\boards\`.
- Done when: the board has passed Lead · Design and its IDs are in `README.md`.
- Done: yes. Lead · Design passed board r2 at R0 on 2026-12-15 (`boards\r2_review_orch-reviewers\FINDINGS.md`). Its condition, CH2 at ±28°, is met on board r2.1 (2026-12-16; ids in `README.md`), and both departures are logged in `RESEARCH.md` §4.5. Carried to code: the RL13 flash audit on the whole-track strobe, with the red-sector-only fallback (§4.5), and the fob turning with its cord (§6).
````
