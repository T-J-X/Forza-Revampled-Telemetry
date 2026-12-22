# OSD: what to do now

State checked on 2026-12-22 at 13:30 UTC, with `origin/main` at `b80e2707`, #184 on the merge train and #213 after it; on `main` this page means that both have merged. The OSD chat is at work, so look at the last rows of `mail\orch-osd.md` first. The rules are in [AGENTS.md](AGENTS.md), the how in [SKILLS.md](SKILLS.md), the past in [HISTORY.md](HISTORY.md). Whoever finishes a step updates this page in the same commit and adds a line to HISTORY.md.

## Now

| Field | Value |
|---|---|
| Stage | On `main`: the rebuild, batches 1 to 3, the revs rows, the glyph-atlas fix (#175), the Limiter light row and the new name of the lower Shift point row (#184) and, with this page, the Face light row (#213) |
| Branch | `claude/osd-face-light` (#213) ends with its merge. The next item starts a branch of its own from `main` |
| Board at work | None. Item 1 needs a prototype sequence for Lead · Design, item 2 the next board |
| Installed in the game folder | `main` at `4540c821`, put there on 2026-12-10. It has batch 1 and the shipped-only carousel. It has no Charm rows, batch 2, revs rows, batch 3 or atlas fix |

## Next action

Item 1, holds you can stop: the tests in `nav.rs` first (the repeater takes the time as a number, so every hold is a unit test and GitHub compiles it), then the code, then a prototype sequence for Lead · Design with a request file in `D:\FH6\orchestrators\reviewers\requests\`.

**Done when** item 1's own line below is met, GitHub's `check` run is green on the exact head and the coordinator has the `ready` row. A merge goes with the merge train (`D:\FH6\orchestrators\merge-train\README.md`).

## Left, in order

Items 1 to 4 come from the measurements of 2026-12-22 (AGENTS.md, "Who you are"). The rest is what `STATUS.md`, the audit of 2026-12-01, the board specs, the defect list and the code leave open. A build slot is GitHub's `check` run since 2026-12-22, not the PC.

### 1. Holds you can stop
Lane: a build slot, a review
In `nav.rs`, a held slider crosses its range in about 2 s whatever its number of steps and rests for a moment on the default tick; the stages of 4 and 10 steps go. A held list steps every 100 ms. **Done when** tests show that letting go 250 ms after the middle lands within an eighth of the range on every slider and that the light's front edge stays within one row, and Lead · Design has passed a prototype sequence.

### 2. Fewer presses
Lane: Penpot, a review, a build slot
Open a fresh start on the Cluster row, not on Edit view. On Fit & camera, put the rows that act at once before the five camera rows; agree it with Orchestrator · Scrim & dash fit, whose PR #130 adds four rows there (the farthest would be 12 presses away). Let Font repeat while held (47 choices, up to 23 presses) and LB on the keyboard (14 presses to clear a full name). **Done when** a test counts the presses to every row from a fresh start, and Lead · Design has said how the last rows come within six: a sixth tab, or L3 and R3, which the button lock leaves free, as a jump between sections.

### 3. Left puts it back
Lane: Penpot, a review, a build slot
Right on Relearn this car forgets its learned revs, and Right on Re-roll loses the palette; Left does nothing on either row. Keep the old value until the OSD closes and let Left restore it, with a help line that says so. **Done when** a test undoes both with one Left and the help lines pass the blur gate.

### 4. Time from thumb to light
Lane: the 3070, a build slot
The last run that timed every state (batch 1, 2026-12-09) had three of 21 over 1.5 ms: 13 at 1.83, 14 at 1.59, 06 at 1.51. The CPU was last measured on 2026-11-28: p50 under 1 ms, p99 up to 1.25. Nobody has timed a carousel step, which builds the new dash and often a neighbour in that frame. If a step is longer than a frame, show the name and count at once and build when the presses rest. **Done when** `docs/perf/osd.md` has two timed runs of all states and the live bench on one commit, every GPU median is under 1.5 ms, the CPU p50 is under 1 ms, and the slowest frame of eleven steps, tapped and held, is written down.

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
Lane: Penpot, a review, the 3070
The legend is a 26 px cap, under the 34 px floor. The seat, wheel and dash hardly show their materials; the 3070 is only for a new render. Its ComfyUI alcantara of 2026-11-28 (seed 90101) is damaged: only the cross through its middle is suede, the rest is hatched shards (Tools · Asset check, 2026-12-22 12:24). In the sprites it is shrunk 31 times and does not show, so the seat and wheel that ship may stay. Build it again with the seam fix of #194 (delete its `.fp` file first), look at seat and wheel rim at 1:1 before and after, and send it to Tools · Asset check with its `_base.png`; no new render of the position before that. **Done when** the legend is at least 34 px and 4.5:1 in states 06, 12 and 13, and the render question below is answered.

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

## While you wait

- Write the test of item 2 that counts the presses to every row, with a housing, a learned car and custom colours. It starts red at ten.
- Write the pad script of item 4, eleven carousel steps tapped and then held, for `--pad-script` when the card is free.
- Bring `docs/design/OSD.md` up to date (item 12): words only, no lane.
- Lay out the next board from SKILLS.md, "Numbers": the order of the Fit & camera rows, the help lines of item 3, the header at 192.

## Open questions

| Question | Who answers |
|---|---|
| What do the slider, switch, keys and hold bar become? Round 1 proposed the LiquidGlass rod and cabochons | Lead · Design, on the board |
| Does the driving position need a new render, now that hardware is held to TJX's film ([shared dash rules](../fh6-clusters/src/clusters/AGENTS.md), section 2), or only a larger legend? | Lead · Design |
| At 1 m the header's name stands 45 degrees from the card you choose on. Does "only the header names the dash" (batch 3) still hold? Until then it does | Lead · Design |
| Who writes the option lists in `fh6-clusters`, the OSD or the coordinator? | The coordinator |
| Which lands first, item 2 or PR #130? The draft edits `model.rs`, `fit.rs`, `host.rs` and `lib.rs` and adds Blocker style, Plate margin, Shadow behind dash and Fit factory dash | Orchestrator · Scrim & dash fit |

## Waits on TJX

These asks have no answer on file. A new ask goes through Lead · TJX desk.

1. **GO to install a newer build.** The game folder has none of the work since 2026-12-10, and no test package in `%USERPROFILE%\Documents\FH6_WheelDash_test\` has batch 2 or 3. The OSD chat told TJX on 2026-12-16 that an install needs a GO. `LEAD-STATE.md` (2026-12-15 09:28) says an earlier GO stands; install nothing on that. Say with the question that the car-aware revs of ten dashes on `main` (`08a41d8d`) still owe their R0 and panel (Project Lead, 2026-12-22 06:00).
2. **One native 4K picture of the game after the OSD has paused it** (asked 2026-12-08). Item 7 is judged on a stand-in until then: `D:\FH6\osd\standin\STAND-IN_cockpit_with_wheel_4k.png`.
3. **A yes or no to the breathing light.** TJX's "Yes to all" of 2026-12-08 was for a prototype to be shown first: `D:\FH6\osd\batch1\review\tv4_platter_v2.png`. It is already in `main`.
4. **A check in the real game:** is Forza's field-of-view number horizontal or vertical, does the pause on open work over the real pause menu, and does that menu move behind the OSD when the D-pad, LB or RB is pressed? The game reads the same pad.
5. **The six-car recording** that `CHECK-C.md` in test package `ff2237e0-carbon-plate-capped` asks for. It confirms the learned revs on real game data. No recording was found on this PC on 2026-12-21.
6. **Is the refined Cluster-tab board the bar?** (asked 2026-12-10; `09 · OSD next`, x 12600). Later boards went to Lead · Design.
