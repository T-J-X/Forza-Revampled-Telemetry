# Gt7CockpitPro: task

## Now

- Stage: merged, rework
- On `main` (this folder was the same at `9353666c` and at `aa0fb3a2`, 2026-12-22): the dash (`ff2237e0`, 2026-12-09), the car-aware revs (`15520f0c`, merged in `08a41d8d`, 2026-12-16), and since 2026-12-22 the driver's limiter style (PR 177, 12:03 UTC) and the limiter look that holds through a bounce (PR 183, 12:52 UTC). No rework branch exists; the old one still ends at `ff2237e0`.
- Passed: the six-lead panel and its checker with the fixes in `ff2237e0`; Tools · Asset check on plate v11, which fails A10 as it is read today; goldens twice; GPU 0.135 to 0.328 ms.
- Two open rows of 2026-12-22 in `D:\FH6\orchestrators\mail\Gt7CockpitPro.md`:
  - Lead · Design, 06:51 UTC: every light key of the plate on `main` clips at 1.0. Take it to at most 0.35, p95 0.20, with new goldens and Asset check, not as a merge of its own.
  - orch-motorsport, 07:46 UTC: nothing to start yet, because the PC is out of memory; it rings when there is room. Then one board, one plate pass, and code and goldens once, with whatever the R0 on the car-aware revs asks for.
- Ruled by Lead · Design the same day (`D:\FH6\orchestrators\reviewers\requests\20261222-0635_83-open-rulings.md`; the numbers from 84 on in `D:\FH6\orchestrators\reviewers\requests\20261222-1040_open-rulings-2.md`): on the limiter the whole arch turns pale and stays steady, and only its last two lenses flash (row 5, then no. 90 in item 1), the gear's pulse goes (row D), and no dash goes without a ComfyUI asset of its own (row B). This one has none (closing lines 30 and 32 of HANDOVER.md).
- The coordinator has two changes to this dash under review (`D:\FH6\orchestrators\mail\coordinator.md`, 07:14 UTC):
  - **The car-aware revs** merged without a board, R0 or a panel. They stay on `main` while they are reviewed (Project Lead, 2026-12-22). The before and after frames are drawn (`D:\FH6\orchestrators\reviewers\revs-adopt-r0\board\Gt7CockpitPro\`). Lead · Design's R0 judges when things light and what moves. A no is fixed or reverted on its own.
  - **`claude/limiter-style`** merges in two parts. Part 1, PR 177, is the driver's choice of Strobe, Breath or Steady; it changed this `mod.rs` and is on `main` since 2026-12-22, 12:03 UTC, merged together with PR 176 and PR 180. Part 2 is the new limiter look, PR 240 for the two GT7 dashes. On 2026-12-22 its board passed R0 (15:38 UTC), its frames passed (18:20 UTC), and one change panel looked at both dashes and at the revs too (20:48 UTC, `D:\FH6\orchestrators\reviewers\limiter-style\panel\gt7\ANSWER.md`); its fixes are in the code.
- Panel findings reported and still open: the mph label, the unused lens sprites, an EV that is offered gear 2 (it needs a shared signal), and a resting bar that differs across RB (an ink run here, a dark bar on the hood dash).
- Owed: the compact layout, whose box was frozen on 2026-12-16, and TJX's wish of 2026-12-21 for the film's realism on every cluster.
- Its chat, "Build Gt7CockpitPro dash" (`local_2aec5fd5-6baa-435c-af1d-6993530d1fba`), is idle in Finished. The dash has no `POSTS.md` yet: make it with the first PNG.
- Needs: Penpot and a review, then the 3070, then WSL goldens, then a panel seat. Tests and release tools come from GitHub; only the live bench needs a build slot here.
- These pages were rewritten on 2026-12-21 from `9cdcf267`. The old ones are in `D:\FH6\dashes\gt7_cockpit_pro\archive\pages_2026-12-21\`.

## Next action

Now, without a lane or a ring: send the two rows and correct RESEARCH.md, the first two lines of "While you wait"; board r14 is drawn from those numbers. When orch-motorsport rings, draw board r14 in Penpot, the compact layout first: 1200 x 540 over the GT-R frame at 1:1, once with today's octagon and once with the pod hung from the arch. Both show speed and gear in the wide face, the tile with its black digit, the logo zone, and the limiter as ruled in item 1: the pale arch, with lenses 94 and 95 at the full 46 local px as the piece that flashes. The PNG at 1:1 with the gear at 72 px or more proves it.

## Left, in order

### 1. One board round for both layouts
Lane: Penpot, a review, TJX
Compact: gear cap at least 168, speed at least 84, anything read at least 42, strokes at least 2.5, all light inside. What cannot hold 42 goes. Starting sizes, computed from still 01: with the gear at 168 and the speed at 84, GT7's spacing from three digits to the box takes about 950 px. 95 ticks of 9 px with gaps of 2.6 px make an arch of 1,100 px, so a pod hung from it holds that. The limiter's piece takes the full 46 px there, because the box is never drawn above 0.90. The Porsche wordmark at 42 px is 580 px wide.
Both layouts show rest, build-up, shift, limiter, top gear and an EV, with both pods, upright and fanned ticks, the dot on an arc, the black digit, the unit on black, a soft shadow under the glyphs in place of the outline, and the Porsche logo or the name TJX. Ruled for both:
- Limiter: two lenses alone are not enough. While the limiter holds, the whole strip also turns pale and stays steady (`limiter_held`), in the colour of GT7's lit run in `ref_03`; the two lenses flash at its end. The pale strip stands at 60% of the shift frame's level, so the lenses stay the brightest points and the whole frame stays under the shift frame (no. 277). The full layout has this since PR 240, with GT7's red-pink #C84F70 as the pale (Lead · Design, 2026-12-22, 15:38 UTC); draw it as it is there. In the compact layout the lenses use the full 46 local px (Lead · Design, 2026-12-22, no. 90).
- Figures: one wide face for speed and gear on all three GT7 dashes: done on 2026-12-22 with the game's own digits (`common/wide_digits.rs`, 1.28 times as wide as high, stroke 0.155 and 0.165) instead of the widened Michroma. Still to do: the tile has a black digit and chevron on GT7's red. Both shipped ones, this dash and Gt7HoodPro, change through the whole loop (Lead · Design, 2026-12-22, no. 91).
- From the change panel of PR 240 (rows 19 and 20): the tile's 5 and 6 look alike at the glance, because the chevron stands 7 to 8 px over the digit; put them 16 px apart or leave the chevron out, on both GT7 dashes. In the top gear a colour-blind driver has only the white pair to go by.
- **The steady sign on the limiter:** the gear tile turns white and stays white while the limiter holds, its digit red (Lead · Design, 2026-12-22, 21:55 UTC; sketch: `D:\FH6\orchestrators\reviewers\limiter-style\panel\gt7\cold\shift_beside_limiter.png`). In a still the pink run alone is not told apart from the shift's red: 1.10:1 at the glance (RL12, RL20). In the top gear there is no tile; there the run jumps from grey to pink, and that reads.
- **From the cold read of PR 240, older than the limiter's look:** the plate looks like a flat cut-out without thickness; the first digit of a three-digit speed crosses the plate's cut corner; `mph` is grey on grey flakes; the SLIDE lens cannot be read; the lit grey lenses look painted, not lit; ball and arch are lit from different sides. The steering dot has no mark for its middle, and the reader could not say what it shows.
- Start: the alert starts at 0.86 of the shift point on all three GT7 dashes, as one shared constant. The two shipped ones change through the whole loop (Lead · Design, 2026-12-22, no. 86).

Done when: Lead · Design gives R0 on both layouts beside GT7's still 01, with any no on the car-aware revs fixed on them; the blur gate reads the unit at 2.5:1 and the tile's digit at 4.5:1; shift and limiter differ in grey; and TJX has one PNG with both pods. Until TJX answers, the octagon stays and the work goes on.
- Done: no

### 2. One panorama, then one plate job for both frames
Lane: the 3070, a review
First the ComfyUI panorama that the chrome and glass mirror, through Asset check. Then build the Blender plan of [SKILLS.md](SKILLS.md) once and render 1440 x 560 and 1200 x 540 in the same job, three keys each. This also answers Lead · Design's order. If part 2 of `claude/limiter-style` is ready to merge first, render today's geometry again at the lower exposure and send that plate with part 2: its goldens change anyway.
Done when: Tools · Asset check passes the panorama and every key of the plate (at most 0.35, p95 0.20, no flat top), and Lead · Design passes both plates at 1:1 beside the film's forged carbon and black titanium.
- Done: no

### 3. Code: both layouts and the new plate
Lane: none
Branch from a `main` that holds PR 177 and PR 183. GitHub compiles and tests it at every push.
From the change panel of PR 240, older than the look: at a held shift the run's last lens flickers on every frame when the revs shake by 60 rpm (row 13, RL5; 186 px); on lift-off the pale run turns red again for three frames, then white, and should go straight on as at the upshift, one decision for both GT7 dashes (row 18).
Done when: the render matches the boards, the dash's tests and `dash_gates` pass, in the held limiter the strip is pale and steady and only lenses 94 and 95 flash, no frame of the gear hand-over reads 44, the dot is tested at both locks, and the copied hood code is in `common/` or its request is answered.
- Done: no

### 4. Goldens and live checks
Lane: a build slot, the 3070, WSL goldens
Done when: a low-rev, a high-rev, a top-gear and an EV picture are read; RB to the hood dash keeps the language; the live bench is inside the budget; goldens match twice on WSL lavapipe.
- Done: no

### 5. Closing review, panel, merge
Lane: a review, a panel seat, WSL goldens
Done when: RESEARCH.md holds the housing section with orch-scrim's yes, orch-motorsport has run the six-lead panel on the final build, with the car-aware revs in it if no change panel has covered them, and `MERGED Gt7CockpitPro` is posted.
- Done: no

## While you wait

- Send a row to orch-motorsport, for Lead · Design's order: no float master exists and the 16-bit one clips, so the plate has to be rendered again. The coordinator's part 2 is built (PR 240) and needs no row.
- Correct RESEARCH.md from the stills: in the Cockpit View the strip is 792 x 28 px with a rise of 28 px (K4 holds the Normal View's 803 and 22), and the ticks stand 10 px apart, not 8. Add the dot, digit, unit and box numbers of AGENTS.md.
- Write "Housing in the wheel delete" in RESEARCH.md: this dash is a frameless pane, and orch-scrim owns the plate behind it. Ask for orch-scrim's yes in its mailbox.
- Write the recipe changes with their tests, without rendering: exposure, gain and knee, the spun lip, the crowned pod, straight ends, the arc rail, the second frame.
- The limiter's logic and its tests are in the code (PR 240). Write what is left of it, to compile later: the piece at 46 local px in the compact layout, the alert starts at the shared 0.86, the dot keeps its distance to the arch at both locks, the wordmark's 966:70 fits the logo zone.
- Prepare the evidence sheets on the CPU: still 01, board and golden at one scale; film stills 01 and 03 beside our pod and lip.

## Open questions

| Question | Who answers | Since |
|---|---|---|
| Does the pod stay an octagon under the arch, or hang from the arch as GT7's does, so that the dash reads more as GT7? The Project Lead left this to TJX. Ask with the PNG of item 1. | TJX, through Lead · TJX desk | 2026-12-09 |
