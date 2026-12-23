# SolarisWarpCore: task

## Now

- Stage: first build; before board r6, the second look test of one coil column
- On the branch, not on `main`: the whole dash in code, coil sprites v2 and the plasma striation tile v2 (`e5a7adba`, 2026-12-16 13:38 UTC). `main` has the scaffold and three older coil sprites. `main` of 2026-12-22 is merged in (`87c88ca1`), and so are the film's light and finish of Tools · Blender (`717dd221`).
- Lead · Design passed board r5 (12:41), the coil sprites and the tile (stage 4) on 2026-12-16. Tools · Asset check let the coil sprites stand on 2026-12-22; it took back the PASS of the tile the same day (A12, damage of the seam step). 23 dash tests pass with the changes of 2026-12-22; `dash_gates` and clippy passed at `e5a7adba`.
- Measured on 2026-12-22, and all of it goes on one board and into one Blender job: the hoop sprites have no opening (board r5: 12 px); the end winding is closed too and no wider than a hoop; in one column the streaks change the light by 2%; the plasma is brightest in its middle and has no skin; the lit tyre bars (0.452) outshine the plasma (0.193). Sources: [AGENTS.md](AGENTS.md), "Who you are".
- The first code render is of 2026-12-16, built from `e5a7adba`: `D:\FH6\dashes\solaris_warp_core\renders\code\2026-12-16_first_build_e5a7adba\`, four states, the hood view and the sequence. Its tyre cells are dark; that is mended (`38238448`, with a test).
- Needs: a build slot, then the 3070, then Penpot, then the 3070 again, then WSL goldens, then a panel seat.
- The striation tile v2 is damaged and is made again. The mended step (`c8eb8d7b`) is in this branch.
- These pages were rewritten on 2026-12-21 from `e5a7adba`. The old ones are in `D:\FH6\dashes\solaris_warp_core\archive\pages_2026-12-21\`.

## Next action

The second look test of one coil column is in the card's line since 2026-12-23 01:48 UTC (set `solaris_warp_core`, `--only column_look`): six columns with round satin hoops and copper windings, and the arc with the windings' shade on its ends. When it is done: pick one, lay the whole dash beside TJX's film (`whole_dash.py` and `column_sheet.py` in `D:\FH6\dashes\solaris_warp_core\look\column_2026-12-22\`), and draw board r6 with the list in item 2 and the fifteen lines of `D:\FH6\dashes\solaris_warp_core\look\film_2026-12-22\ORDER-r6.md`. While it waits: the evidence sheet and "Housing in the wheel delete" ("While you wait").

The first look test ran at 01:10 UTC: twelve columns, `twelve_columns.png` in the same folder. My pick is the hoops of no. 2 with the windings of no. 9. Whether column, ring and arc are as real as the film is asked of Lead · Design (01:56, `reviewers\requests\20261223-0156_SolarisWarpCore_look_test_1_beside_film.md`).

Change the ring, the bead or the arc? Sketch it first, half a minute without the card: `asset-forge --sketch <folder> build --set solaris_warp_core --only ground_ring` (or `ground_edge`, `machine`); the columns are seen at a slant, which the sketch cannot draw. After the look test the striation tile is made again.

## Left, in order

Each gate is asked once, with everything in it: one R0 (item 2), one plate check (item 3), one direction check (item 5), one panel (item 7).

### 1. First render, as evidence for the board
Lane: a build slot, the 3070
No gate is asked here. Beside board r5 at 1:1, answer: can the streaks be counted in both columns; is the coils' static p95 at most 0.20; how much plasma shows at idle; does the arc light from the caps inward; is the keystone the only thing that changes on the limiter.
Done when: each line has a yes or a measured no on one sheet, and each no is on the list for board r6 or fixed in code.
- Done: 2026-12-22, `D:\FH6\dashes\solaris_warp_core\renders\code\item1_first_render_vs_board_r5_five_questions.png`. Streaks: no, 2% in one band at most. Coils' p95: yes, 0.155 at idle. Plasma at idle: 31 of 380 px, the lowest gap only. The arc from the caps inward: yes. Only the keystone on the limiter: yes.

### 2. Board r6: every open change in one round
Lane: Penpot, a review
All states at full size on one R0 request, which goes to Orchestrator · Sci-Fi first. The compact layout comes after the merge. The fifteen yes or no lines are in `ORDER-r6.md` (see "Next action") and count before this list:
- hoops with the opening of r5; an end winding of twelve turns, with the plasma rising out of its bore;
- plasma with a bright skin, an even width and a top that fades, beside references 04 and 18;
- tie rods behind the hoops, because a real coil stack is held together: two or three thin dark rods, one fine glint each, never in front of the plasma (Lead · Design, 2026-12-22, no. 231);
- the plasma's light on the coils; end cheeks; a rendered keystone body;
- the arc starting at the winding's edge (x 241 instead of 260), so that its first segments show whole; tyre bars at most 0.20;
- the 1200 x 540 layout with the gear at least 72 px and the speed at least 36 px high, the binnacle housing, and the Porsche logo or the name TJX readable at 1:1.
- the frame on and off, both drawn (the outside frame is always the driver's choice, TJX, 2026-12-22 22:05): on is the bolted flange with a soft shadow on the car, off is the polished bead alone in black that fades out over the flange's place; the layout does not move. First look: `D:\FH6\dashes\solaris_warp_core\look\column_2026-12-22\frame_on_off_sketch.png`;
- the unit centred under the digits (on r5 11 px too far right), and value and unit together centred under their column (r5: 14.5 px and 12 px off); PINCH MODEL ends 24 px or more inside the opening (16 on the sketch); the ratio is ×1.23;
- the new lettering (TJX, 2026-12-22 21:39, "Way better font"; the plan `D:\FH6\orchestrators\reviewers\modern\MODERN.md`, this dash's page `dashes\solaris_warp_core.md` beside it): Albert Sans, gear 700 at cap 206, speed 600 at cap 96 to 100, centred under it; mph, Nm, hp and pinch model 600 at cap 30, lower case, no extra spacing; `set_figures()` for the speed (PR 277). One picture, old above new, to Lead · Design before the goldens;
- TJX's pearl logo from `D:\FH6\shared\logos\tjx\tjx_dial.png`, about 0.60 bright on average and 0.75 at most; no typed name and no Porsche;
- the step to the shift: at least 4,000 px change by 1.5:1 at the glance against the last frame before it, or a new form appears (RL12, 2026-12-23); `check.py board --before` measures it.
Done when: three blind readers of the crop beside reference 18 do not say "light sabre" or "bar", and Lead · Design passes r6 (R0) with a yes or no on each proposal.
- Done: no

### 3. All hardware in one Blender job
Lane: the 3070, a review
Each column as one scene with real titanium colour and lower exposure: hoops and windings in back and front halves, the tie rods behind them, lights on four sides, the second finish, and a pass lit only by the plasma. The housing and the keystone body go into the same job.
Done when: every sprite passes Asset check on every key; the hoop's opening is 10 to 11 px; round each hoop and winding the brightest 10 degrees are at least 7 times the darkest on every key, leaving out 20 degrees at each cut end (v2 on key 1: 5.0 on the front halves, 3.6 on the windings); no two hoops look alike beside `03-black-titanium`; and Lead · Design says yes to stage 4.
- Done: no

### 4. Plasma, coil light and both layouts in code
Lane: a build slot
Put in what "While you wait" prepared: skin, fading top, bow under lateral G, streak limit, coil light per hoop, start-up once, tyre bars at most 0.20. Then the new sprites as ten strips a column, and the compact layout.
Done when: the new tests and `dash_gates` pass, at idle only the lowest coils are lit, at the shift all ten are, and no row of the motion plan in [SKILLS.md](SKILLS.md) says "change" or "not built".
- Done: no

### 5. Direction check on the whole dash
Lane: the 3070, a review
One render of every state in both layouts, beside board r6 at 1:1, with the static p95 of the coils and the streaks between 0.70 and 1.0 of the plasma.
Done when: none of the five "send it back" lines of AGENTS.md applies, and Orchestrator · Sci-Fi says yes to the look.
- Done: no

### 6. Verify
Lane: a build slot, the 3070, WSL goldens
Hold the limiter for 21 frames or more, top gear with no shift cue, a car at rest, a return from a pause and from the OSD, a low-rev and a high-rev car and an electric one; parked and dimmed cost; the live bench (tell TJX first).
Done when: the flash audit passes, the idle picture does not change, the bench is inside the budget (under 0.5 ms of GPU) and the goldens match twice on WSL lavapipe.
- Done: no

### 7. Handover, closing review, panel, merge
Lane: a review, a panel seat, a build slot
List the departures from the real machine: bare round hoops for the trap's coils, a heavier end pair, the driver's colour in the core, a column squeezed by boost (the trap's own coils are steady), no fuel gauge.
Done when: every closing line is answered, the six-lead panel has run, each confirmed finding is fixed, and `MERGED SolarisWarpCore` is posted.
- Done: no

## While you wait

- Done 2026-12-22, with tests: the squeeze law, the coil light, the bow and the streak step in `model.rs`; the start-up that plays once in `mod.rs`. The drawing uses the last three from item 4 on.
- When the tile is made again: a test on its own pixels that each column's slice changes the light by 25% or more across 40 px.
- Change the recipe to the numbers in SKILLS.md, "How to build the column", with its two projection tests, ready for item 3.
- Make the evidence sheet for r6 on the CPU: the coils of r5, the runtime sprites, references 02 and 15, at one size, with each opening measured.
- Write "Housing in the wheel delete" in `RESEARCH.md`; board r6 needs it.

## Open questions

| Question | Who answers | Since |
|---|---|---|
| Does the game send tyre temperature in Fahrenheit, torque in newton metres and a running distance? | a real packet from the game, through Orchestrator · Sci-Fi | 2026-11-28 (RESEARCH.md). No recording of a real drive exists (2026-12-22): the guards and the note "unverified" stay |

Answered on 2026-12-22 (`ORDER-r6.md`): boost drives the coils, so the column is as wide as 40 ÷ √(B ÷ B₀) px with the same end values and the label PINCH MODEL; the closed arc is `#FF53A0`; the N at idle stays at 72%.
