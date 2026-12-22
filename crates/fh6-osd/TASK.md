# OSD: what to do now

State checked on 2026-12-22 at 10:35 UTC, with `origin/main` at `aa0fb3a2`. The OSD chat is at work, so look at #184 and the last rows of `mail\orch-osd.md` first. The rules are in [AGENTS.md](AGENTS.md), the how in [SKILLS.md](SKILLS.md), the past in [HISTORY.md](HISTORY.md). Whoever finishes a step updates this page in the same commit and adds a line to HISTORY.md.

## Now

| Field | Value |
|---|---|
| Stage | On `main`: the rebuild, batches 1 to 3, the revs rows and, since 2026-12-22 08:07 UTC, the glyph-atlas fix (#175, fix `093f90a6`, merged as `d8f9a89e`; HISTORY.md still owes its line). In code: the Limiter light row. The last OSD commit on `main` is `9cdcf267`, 2026-12-16 |
| Branch | `claude/osd-limiter-light`, draft #184, in the checkout `.claude\worktrees\orch-osd-527dee`, on top of `claude/limiter-style` (#177, `1015367c`) with `main` merged in. The Limiter light is in since `d1af2f8d`, the new name of the lower Shift point row since `254096ee` (10:24 UTC). GitHub was last green on `c8a667b9`. The head, `884b8f0f` (10:29), is red on purpose: it holds tests for what a code review found, and the fixes come next |
| Board answered by Lead · Design | 2026-12-22 09:32, `D:\FH6\osd\boards\shift-point-name\r1\sp_r1_board.png`: the lower of the two Shift point rows is called "Shift point, every car". It is in #184 and needs no new board |
| Installed in the game folder | `main` at `4540c821`, put there on 2026-12-10. It has batch 1 and the shipped-only carousel. It has no Charm rows, batch 2, revs rows, batch 3 or atlas fix |

## Next action

Fix what the code review found, so that the tests of `884b8f0f` pass; push, and read the GitHub run of that head. Then render the Limiter light states on the card and review them against board r1b, which passed on 2026-12-22 at 06:51 UTC. The behaviour is in AGENTS.md, "Settled decisions".

**Done when** the GitHub run is green on the exact head, the Limiter light states pass the blur gate and `visual-review flash`, the goldens are byte-identical twice, the P6 post is out, and the coordinator has said push. The order is in `D:\FH6\orchestrators\MERGE-ORDER.md`: #176, #177 and #180 go first, in one push.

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

### 5. Rows for a dash's own options, and Face light
Lane: Penpot, a review, a build slot
TJX, 2026-11-28 (AGENTS.md); `docs/DESIGN_BAR.md` §3 asks it of every Retro dash. Three shipped dashes have options only in `config.json`: PorscheAnalog (six keys), AmgMbuxSupersport (`AmgMbuxSupersportCentre`) and BoschDdu (`BoschDduPanels`). A plan for the Retro keys is in `D:\FH6\dashes\porsche_analog\archive\rework\DIRECTION.md` §6 and §9.1; no code. Face light (Real, Dim, Dark) comes with #180; its row shows only for a dash that has it. Lead · Design said what they mean (2026-12-22 07:20, `mail\coordinator.md`): Real is the level that passed, Dark at most 0.195 with the print still lit, Dim "the square root of the two"; live light never changes with it. **Done when** a dash lists its options once in `fh6-clusters`, the OSD names no dash, all three dashes change live from the menu, and the row tests cover it.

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
The legend is a 26 px cap, under the 34 px floor. The seat, wheel and dash hardly show their materials; the 3070 is only for a new render. Its ComfyUI alcantara of 2026-11-28 has to be held against its 1024 px base at 1:1 (BRIEFING, 2026-12-22 10:17 UTC). **Done when** the legend is at least 34 px and 4.5:1 in states 06, 12 and 13, and the render question below is answered.

### 10. Text size row
Lane: Penpot, a review, a build slot
Round 1's spec: 100, 115 or 130 % on the Controls tab (WCAG 1.4.4). 100 % is for 1 m; 130 % brings 34 px text back to 16 arc minutes at 3 m. **Done when** the row works and the fit tests pass at each size.

### 11. Small things for the next board
Lane: Penpot, a review, a build slot
The header moves from x 160 to 192, out of the outer 5%. The new name of the lower Shift point row is already in #184. **Done when** the header is on a passed board and in the code.

### 12. Defects and old records
Lane: a build slot
`docs/PROGRESS.md`: 14 (ESC on open is judged on a packet up to 250 ms old, and a face counts as loaded even when the glyph atlas was full), 19 (Power units changes nothing on LiquidGlass and PorscheAnalog), 20 (an OSD edit in a `--cluster` run saves the forced dash); 22 is fixed in the code but not struck. `docs/design/OSD.md` has no revs rows, still lists "Gentle pulse" and per-car editing as a non-goal, says the scroll bar hides, and sizes the type for 2.2 m. The 18 pictures in `docs/design/osd/` are from 2026-11-28; `docs/design/PENPOT.md` does not list `09 · OSD next`. **Done when** each defect is fixed with a test or struck with the reason, and each record matches `main`.

### 13. Every newly merged dash, and Steady
Lane: the 3070
TJX, 2026-11-29 (AGENTS.md): the new dash's thumbnail fills the card, its name fits, and its logo zone shows the car's brand and a custom name. Steady joins the Limiter light row when the coordinator says all eleven shipped dashes have it and have passed (Project Lead, 2026-12-22 06:35). **Done when** both hold on `main`, and AGENTS.md rule 6 and the spec name `LimiterStyle`.

## While you wait

- Write item 1 with its tests in `nav.rs`: the repeater takes the time as a number, so every hold is a unit test. GitHub compiles it.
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

Item 1 is of today; the older asks have no answer on file. A new ask goes through Lead · TJX desk.

1. **A yes to delete three old build folders of the OSD on `C:`** (asked 2026-12-22 09:18, because the disk fills up): `orch-osd-b2`, `wsl-orch-osd-b2` and `orch-osd-goldens-d8f9a89e` in `C:\fh6-targets\`.
2. **GO to install a newer build.** The game folder has none of the work since 2026-12-10, and no test package in `%USERPROFILE%\Documents\FH6_WheelDash_test\` has batch 2 or 3. The OSD chat told TJX on 2026-12-16 that an install needs a GO. `LEAD-STATE.md` (2026-12-15 09:28) says an earlier GO stands; install nothing on that. Say with the question that the car-aware revs of ten dashes on `main` (`08a41d8d`) still owe their R0 and panel (Project Lead, 2026-12-22 06:00).
3. **One native 4K picture of the game after the OSD has paused it** (asked 2026-12-08). Item 7 is judged on a stand-in until then: `D:\FH6\osd\standin\STAND-IN_cockpit_with_wheel_4k.png`.
4. **A yes or no to the breathing light.** TJX's "Yes to all" of 2026-12-08 was for a prototype to be shown first: `D:\FH6\osd\batch1\review\tv4_platter_v2.png`. It is already in `main`.
5. **A check in the real game:** is Forza's field-of-view number horizontal or vertical, does the pause on open work over the real pause menu, and does that menu move behind the OSD when the D-pad, LB or RB is pressed? The game reads the same pad.
6. **The six-car recording** that `CHECK-C.md` in test package `ff2237e0-carbon-plate-capped` asks for. It confirms the learned revs on real game data. No recording was found on this PC on 2026-12-21.
7. **Is the refined Cluster-tab board the bar?** (asked 2026-12-10; `09 · OSD next`, x 12600). Later boards went to Lead · Design.
