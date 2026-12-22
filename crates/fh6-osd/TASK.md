# OSD: what to do now

State checked on 2026-12-22 at 15:00 UTC, with `origin/main` at `c1dbc7da` and #218 ready for the merge train; on `main` this page means that it has merged. The OSD chat is at work, so look at the last rows of `mail\orch-osd.md` first. The rules are in [AGENTS.md](AGENTS.md), the how in [SKILLS.md](SKILLS.md), the past in [HISTORY.md](HISTORY.md). Whoever finishes a step updates this page in the same commit and adds a line to HISTORY.md.

## Now

| Field | Value |
|---|---|
| Stage | On `main`: the rebuild, batches 1 to 3, the revs rows, the glyph-atlas fix (#175), the Limiter light row and the new name of the lower Shift point row (#184), the Face light row (#213) and, with this page, holds you can stop (#218) |
| Branch | `claude/osd-holds` (#218) ends with its merge. The next item starts a branch of its own from `main` |
| Board at work | None. `fewer-presses` r1 (items 2, 3, 9 and 11) has passed and waits for its code |
| Installed in the game folder | `main` at `4540c821`, put there on 2026-12-10. It has batch 1 and the shipped-only carousel. It has no Charm rows, batch 2, revs rows, batch 3 or atlas fix |

## Next action

Item 2, fewer presses: the code of board `fewer-presses` r1 (`D:\FH6\osd\boards\fewer-presses\`, passed on 2026-12-22 at 14:34, five times yes; the terms are in `r1_review_orch-reviewers\FINDINGS.md`), on a branch of its own from `main`. First the test that counts the presses to every row, then the rows, then the five screens of the board from the code and one short run of LB held, for Lead · Design. Item 14, the font start, is a small branch beside it.

**Done when** item 2's own line below is met, GitHub's `check` run is green on the exact head and the coordinator has the `ready` row. A merge goes with the merge train (`D:\FH6\orchestrators\merge-train\README.md`).

## Left, in order

Every item keeps its number, because other pages and requests name it. Item 1, holds you can stop, is done (#218). Items 2 to 4 come from the measurements of 2026-12-22 (AGENTS.md, "Who you are"). The rest is what `STATUS.md`, the audit of 2026-12-01, the board specs, the defect list and the code leave open. A build slot is GitHub's `check` run since 2026-12-22, not the PC.

### 2. Fewer presses
Lane: Penpot, a review, a build slot
The board has passed. 13 of 51 settings take more than six presses, the farthest 13. The board: six tabs (Cluster, Fit, Colour, Type & logo, Camera, Controls); a cover shows only the sliders that act on it, and Fit factory dash only with a plate; the units go to Controls under a heading "Units"; the menu opens on the Cluster card, with the dash's name under the middle card and the header down to its status line; Font repeats every 0.3 s while held, and LB on the keyboard every 0.1 s after 0.4 s. Orchestrator · Scrim & dash fit has said yes to its rows. **Done when** a test counts the presses to every row from a fresh start, none is over six but one Dome slider at seven, and Lead · Design has seen the five screens from the code.

### 3. Left puts it back
Lane: Penpot, a review, a build slot
On the same board, passed. Right on Relearn this car forgets its learned revs, and Right on Re-roll loses the palette; Left does nothing on either row. Keep the old value until the OSD closes and let Left restore it, with a help line that says so. **Done when** a test undoes both with one Left and the help lines pass the blur gate.

### 4. Time from thumb to light
Lane: the 3070, a build slot
The last run that timed every state (batch 1, 2026-12-09) had three of 21 over 1.5 ms: 13 at 1.83, 14 at 1.59, 06 at 1.51. The CPU was last measured on 2026-11-28: p50 under 1 ms, p99 up to 1.25. The carousel step is timed and answers at once (#218, `docs/perf/osd.md`), but a dash seen for the first time still holds the menu for 0.2 to 1 s while its files are read and decoded, and two taps in one direction inside such a frame count as one, because the pad's presses are kept as bits (`InputShared::take_edges`). Decode on a worker thread, or count the presses. **Done when** `docs/perf/osd.md` has two timed runs of all states and the live bench on one commit, every GPU median is under 1.5 ms, the CPU p50 is under 1 ms, and no tap of eleven is lost.

### 5. Rows for a dash's own options
Lane: Penpot, a review, a build slot
TJX, 2026-11-28 (AGENTS.md); `docs/DESIGN_BAR.md` §3 asks it of every Retro dash. Three shipped dashes have options only in `config.json`: PorscheAnalog (six keys), AmgMbuxSupersport (`AmgMbuxSupersportCentre`) and BoschDdu (`BoschDduPanels`). A plan for the Retro keys is in `D:\FH6\dashes\porsche_analog\archive\rework\DIRECTION.md` §6 and §9.1; no code. The Face light row (#213) is not one of them: it is one choice for every dash in `common::face_light::supported`. BugattiTourbillon, KoenigseggGyro, LfaV10Nurburgring and T50Floodlit are on that list and none has shipped, so nobody sees the row yet: when the first of them ships, look at state `40_cluster_face_light` with it. **Done when** a dash lists its options once in `fh6-clusters`, the OSD names no dash, all three dashes change live from the menu, and the row tests cover it.

### 6. Controls that belong to the menu
Lane: Penpot, a review, a build slot, the 3070
Audit W11: thin slider with a white dot, phone switch, outlined keys; the plain hold bar is in the same style. **Done when** Lead · Design passes the board, the code matches it at 1:1, and the blur gate passes in states 07, 09, 10, 11 and 30.

### 7. Glass that reads as material and bends the paused game
Lane: a review, a build slot, the 3070
Audit W8, W9: the bars read as flat outlines and the focused row as a lit tray. Bending the game is TJX's pick of 2026-12-08, but Glass refraction is off by default and its capture covers only the cluster's area. A wider capture was taken out (`2436d312`), because starting it held the render thread for 270 to 280 ms. **Done when** Lead · Design answers TV1 and TV2 yes for the column over a real game picture and says whether the bending is on by default, the capture starts off the render thread and covers the menu's glass, opening and closing add no hitch, and item 4 still holds.

### 8. Moves that are still static
Lane: a review, a build slot
Carousel step, slider and switch knobs, key press, notice (SKILLS.md, "Motion"). **Done when** each has a token spring and a calm form, passed by Lead · Design on a prototype sequence.

### 9. Driving position
Lane: Penpot, a review; the 3070 for the later render only
The legend is a 26 px cap, under the 34 px floor: 34 px at 4.5:1 is on board `fewer-presses` r1, and its code closes this item (Lead · Design, 2026-12-22). A new render of seat, wheel and dash is wanted too, but it waits until the first eight dashes have their plates: at 1:1 the dash is a bare block with flat facets and the seat's quilting hardly shows. It starts with one look test beside a named photo of a real bucket seat and wheel, and gets an item of its own then. For that day: its ComfyUI alcantara of 2026-11-28 (seed 90101) is damaged: only the cross through its middle is suede, the rest is hatched shards (Tools · Asset check, 2026-12-22 12:24). In the sprites it is shrunk 31 times and does not show, so the seat and wheel that ship may stay. Build it again with the seam fix of #194 (delete its `.fp` file first), look at seat and wheel rim at 1:1 before and after, and send it to Tools · Asset check with its `_base.png`; no new render of the position before that. **Done when** the legend is at least 34 px and 4.5:1 in states 06, 12 and 13.

### 10. Text size row
Lane: Penpot, a review, a build slot
Round 1's spec: 100, 115 or 130 % on the Controls tab (WCAG 1.4.4). 100 % is for 1 m; 130 % brings 34 px text back to 16 arc minutes at 3 m. **Done when** the row works and the fit tests pass at each size.

### 11. Small things for the next board
Lane: Penpot, a review, a build slot
The header moves from x 160 to 192, out of the outer 5%. From the fresh reader of #184 (2026-12-22, `D:\FH6\osd\limiter-light\REVIEW.md`): the selected Shift point row at Auto shows no arrows and an empty track, so nothing says that Right does something; the heading Every car stands nearer to the row above it than to its own rows; "Cluster" and "dash" mean the same thing on one screen; "live dyno on this car's revs" is workshop language; the focused row's light has a visible horizontal step, and the fine lines in its corners look like scratches. **Done when** each is on a passed board and in the code, or answered with a reason.

### 12. Defects and old records
Lane: a build slot
`docs/PROGRESS.md`: 14 (ESC on open is judged on a packet up to 250 ms old, and a face counts as loaded even when the glyph atlas was full), 19 (Power units changes nothing on LiquidGlass and PorscheAnalog), 20 (an OSD edit in a `--cluster` run saves the forced dash); 22 is fixed in the code but not struck. `docs/design/OSD.md` has no row list for This car, still names per-car editing as a non-goal, says the scroll bar hides, and sizes the type for 2.2 m. The 18 pictures in `docs/design/osd/` are from 2026-11-28; `docs/design/PENPOT.md` does not list `09 · OSD next`. **Done when** each defect is fixed with a test or struck with the reason, and each record matches `main`.

### 13. Every newly merged dash, and Steady
Lane: the 3070
TJX, 2026-11-29 (AGENTS.md): the new dash's thumbnail fills the card, its name fits, and its logo zone shows the car's brand and a custom name. Steady joins the Limiter light row when the coordinator says all eleven shipped dashes have it and have passed (Project Lead, 2026-12-22 06:35). RetroCyber's Steady still breathes and waits for that dash's rework. **Done when** both hold on `main`.

### 14. The font start
Lane: a build slot
Every start of the app, every kit render and every test that loads the font pack first measures the letter spacing of all 175 faces (`kerning_in_parallel` in `crates/fh6-kit/src/text.rs`): 7 s on a quiet PC, 16 to 23 s on a busy one, before the first picture. Given to the OSD chat by Lead · Efficiency on 2026-12-22. Measure a face when it is first used, with the loading of its glyphs. That first use must not hold a frame back: today the kit makes a new face's letters inside `Kit::render`, before the frame goes out, which most likely is why VisionSpatialGlass and AmgMbuxSupersport show their names 83 to 244 ms late on a first visit (`docs/perf/osd.md`). **Done when** the goldens are the same byte for byte, the test that compares the tables passes, `dash_gates` finds no allocation in a warm frame, every step of the Cluster card names its dash in time, and the start time before and after is written down.

## While you wait

- Write the test of item 2 that counts the presses to every row, with a housing, a learned car and custom colours. It starts red at ten.
- Bring `docs/design/OSD.md` up to date (item 12): words only, no lane.

## Open questions

| Question | Who answers |
|---|---|
| What do the slider, switch, keys and hold bar become? Round 1 proposed the LiquidGlass rod and cabochons | Lead · Design, on the board |
| Who writes the option lists in `fh6-clusters`, the OSD or the coordinator? | The coordinator |

## Waits on TJX

These asks have no answer on file. A new ask goes through Lead · TJX desk.

1. **GO to install a newer build.** The game folder has none of the work since 2026-12-10, and no test package in `%USERPROFILE%\Documents\FH6_WheelDash_test\` has batch 2 or 3. The OSD chat told TJX on 2026-12-16 that an install needs a GO. `LEAD-STATE.md` (2026-12-15 09:28) says an earlier GO stands; install nothing on that. Say with the question that the car-aware revs of ten dashes on `main` (`08a41d8d`) still owe their R0 and panel (Project Lead, 2026-12-22 06:00).
2. **One native 4K picture of the game after the OSD has paused it** (asked 2026-12-08). Item 7 is judged on a stand-in until then: `D:\FH6\osd\standin\STAND-IN_cockpit_with_wheel_4k.png`.
3. **A yes or no to the breathing light.** TJX's "Yes to all" of 2026-12-08 was for a prototype to be shown first: `D:\FH6\osd\batch1\review\tv4_platter_v2.png`. It is already in `main`.
4. **A check in the real game:** is Forza's field-of-view number horizontal or vertical, does the pause on open work over the real pause menu, and does that menu move behind the OSD when the D-pad, LB or RB is pressed? The game reads the same pad.
5. **The six-car recording** that `CHECK-C.md` in test package `ff2237e0-carbon-plate-capped` asks for. It confirms the learned revs on real game data. No recording was found on this PC on 2026-12-21.
6. **Is the refined Cluster-tab board the bar?** (asked 2026-12-10; `09 · OSD next`, x 12600). Later boards went to Lead · Design.
