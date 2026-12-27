# PorscheAnalog: task

## Now

- Stage: merged, rework
- On `main`: the build of 2026-11-27 (`7a058503`, handover `2f85973a`), with the brand logos of 2026-11-28 (`ea47b9ce`). It passed the closing review of that time. No six-lead panel ever ran on it.
- TJX rejected its look on 2026-12-01, and the sign-off board said no the same day: 35 findings, issue #96. Lead · Design's queue puts this rework ahead of every other (`D:\FH6\orchestrators\reviewers\QUEUE.md`).
- The 2026-12-08 direction now has a private axial section and test-only studies on `codex/qualify-porsche-analog-7b2a3ed1`. Retro owns the board and reviews. #290 carries all 35 findings. The running cluster and its assets are unchanged.
- On 2026-12-22 the centre dial of photo R2 was measured again. It corrects the direction in eight places: the needle's end, its lit tail, the inner satin slope, the band's level, the twins on the wall, the 500 mark, the width of the figures and the tint of the bars. The numbers are in [AGENTS.md](AGENTS.md), "Who you are", and in the Blender plan of [SKILLS.md](SKILLS.md).
- The original coordination notes called for a P1 row in `POSTS.md` before Design and Asset review. Check the current register with the coordinator. No review request or visual sign-off is recorded by this study.
- GPU on `main`: 0.396 ms p50, 0.399 ms p99 (2026-12-01).
- Lead · Design answered two questions on 2026-12-22 (07:40 UTC, rows 31 and 32 of `D:\FH6\orchestrators\reviewers\requests\20261222-0635_83-open-rulings.md`): the direction is the basis, with three changes, and parts that copy photos of the 992 may use the brighter levels. The eleven lenses in the lip go; the car's own shift display beside the rev counter comes.
- Needs the Penpot board and R0, Asset check, a native performance run, WSL goldens and the panel. The cloud CPU study covers the dial section and source tests only.
- These pages were rewritten on 2026-12-21 from `9cdcf267` (`main`). The old ones are in `D:\FH6\dashes\porsche_analog\archive\pages_2026-12-21\`.

## Next action

Check bar 0 on a second 992.1 Carrera 4S daytime photograph with the pointer clear of zero. The [registration check](RESEARCH.md#axial-section-and-photo-registration) found one miss, sensitive to the camera model. Keep the measured R2 sweep. On the next board show the speed-unit conflict with left field 6 and both extremes of the floor travel. Four bars lose the 4 px allowance across the two extremes.

Draw the centre dial of rework board R1, cruise state, on the Penpot page: rings, marks and needle at the radii of the Blender plan, which correct `DIRECTION.md` sections 2.2 and 4.3. Proof: a 1:1 export with photo R2 beside it at the same dial size, in both orders, and every ring, bar and figure within 0.01 R of its measured place. Set the dial figures in the three faces of item 1. Start `POSTS.md` with that picture as P1.

## Left, in order

### 1. One board round that asks everything
Lane: Penpot, a review
One R0 request carries all that Lead · Design has to see, so that nothing comes back for a second round:
- the four states, a held shift, a held limiter, and both scale modes;
- the dial figures in three faces beside photo R2, all at one size: Albert Sans 700 as built since 2026-12-22, the same widened to 0.88 as wide as high, and Tomorrow Bold. Lead · Design chooses there. No new font (Lead · Design, 2026-12-22, no. 172);
- the upshift strip, frames 41 to 44. The afterimage of the family spec, above 180°/s, is a fan of light: one frame, at most a tenth of the needle's light, never across gear or speed (Lead · Design, 2026-12-22, no. 174);
- one sheet with the three colour keys, by `DIRECTION.md` section 6;
- the unaltered white pearl from [the shared logo rule](../AGENTS.md) above the hub, readable at 1:1. Keep the wide car wordmark as a separate fit check and honour the driver’s logo choice in live use. The signed `ZoneArt::Image` path still tints the image and adds an offset shadow. The bare optical section cannot qualify that path.

Correct four points of the direction first: the eleven lenses become the car's own shift display beside the rev counter, from a photo named in the request; its strobe is one part of 42 px at most; the gear (cap 64) and speed (cap 36) are smaller than on `main` (96 and 66), so test them in the blur gate and use the 70 and 40 bays if they fail; and the light on the tube wall is the photo's, one short twin per mark, about 5 px, then black wall, so the long scallop goes (Lead · Design, 2026-12-22, no. 173).
Done when: R0 is a pass, and Lead · Design's choice of the dial face is on file.
- Done: no

### 2. The code that needs no picture

The [test display](shift.rs), [finish parser](finishes.rs) and [section checks](geom.rs) run only under `cfg(test)`. The scoped library run passed 65 tests, including eight RL15 limits and the review sequence through frame 56. The number and order of lit fields by bank remain a design decision. Keep this item open for the actual display, configuration integration and review.
Lane: a build slot
It may run beside items 1 and 3. The steps of the shift display in a new `shift.rs`, from `sig.rpm` and `shift_rpm`; the strobe on `on_limiter` only; the needle's hold and the limiter mark from `limiter_rpm`; the red ticks from `shift_rpm` to `limiter_rpm` (RL15; `main` starts them at `max_rpm`); `no_shift_cue` read. The three keys parsed only when the config changes, with `PorscheAnalogNumerals` readable as an old name. Details: `REV-LIMITER-SPEC.md` section 6.5, `ADOPTION-11.md` section 3.11, `DIRECTION.md` 9.3.
Done when: `cargo test -p fh6-clusters porsche_analog` passes, with a test at the eight limiters of RL15 and one that runs frames 20 to 56 through its steps.
- Done: no

### 3. All plates in one hold of the lane
Lane: the 3070, a review
What reads flat on `main` today: the dial faces are plain grey, the bezels are thin plastic rings with a few glints, no tube has a wall, the G tube is thin drawn circles, and the hub is a black dome. Render every part of the Blender plan in one session: quarter-size previews, the dusk sky, the rings and lamps, then the coloured faces, about 30 minutes by the estimate in `DIRECTION.md` 8.2. Hand the whole set in as one row with its FG1 to FG12 answers.
Done when: Asset check passes every plate on every light key, and Lead · Design passes them (stage 4) beside photo R2 and film stills 02 and 03 at the same size.
- Done: no

### 4. First full-size build with the three keys
Lane: a build slot, the 3070, a review
Floor and mouth layers with the sway, the needles with pin, lit tail and shadow, the bays, each value shown once, the shift display and the three keys. The OSD rows of the keys go through orch-osd. One render set answers the direction check for all of it.
Done when: the code render matches the board in every state, each key shows in the OSD and passes the glance check with each value, `dash_gates` passes, and the direction check is a yes from you and from orch-retro.
- Done: no

### 5. Verify
Lane: the 3070, a build slot, WSL goldens
Done when: RL1 to RL22 are answered, the flash audit passes on 21 frames or more, reduced flash included, the blind read passes, the live bench is inside the budget active, parked and dimmed, and the goldens match twice on WSL lavapipe.
- Done: no

### 6. Handover, closing review, panel, merge
Lane: a review, a panel seat, WSL goldens
Done when: issue #96 is answered line by line, the keys are in `spec.md` and `HANDOVER.md`, the six-lead panel has run, `porsche_analog` is off `BEFORE_THE_PANEL`, and `MERGED PorscheAnalog` is posted.
- Done: no

### 7. Compact layout after the full-size merge

Follow [section 6 of the shared rules](../AGENTS.md) for a separate board and R0. Draw the 1200 × 540 layout over the GT-R first, with the needle as the main instrument. Use minimum heights of 168 for gear, 84 for speed and 42 for other figures. Measure gear at 7:1 and live figures at 4.5:1 at in-car size. The 58 px gear from the 2026-12-15 wheel-delete study applied to the merged layout only.
- Done: no

## While you wait

- Write the measured dial into `RESEARCH.md`, and correct what it overturns there: the 240° sweep of the 992.1 (R2: 230°), the black hub cap (change K; R2: silver), the speed "in its own tube" (change L; R2 and R3 show it in the rev counter) and Barlow as the closest open face (change M).
- Find a sharper, square-on photo of the 992.1 rev counter at night with the engine running. R2's dial is 416 px wide, taken by day with the engine off, so its light levels are daylight ones. Time a real upshift and the switch-on from a video in the built-in browser.
- Measure the three faces of item 1 the way R2's figures were measured: width over height and ink share of 2 to 8, against 0.88 and 63 %.
- Write the recipe: one floor and one mouth profile per tube with both satin slopes, the bars, the lens and the hub (`DIRECTION.md` 8.3), and the `geom.rs` test that holds the recipe's numbers to the dash's.
- Prepare the sheets: FG1 (film still 02, R2, our crop), R2 beside the dial in both orders, and a table of the 35 findings with the item that closes each.
- Draft the R0 request, the Asset check row and the orch-osd row, so that each goes out within minutes of its picture.

## Open questions

| Question | Who answers | Since |
|---|---|---|
| Which of the three faces of item 1 for the dial figures? | Lead · Design chooses at the R0 of item 1 | 2026-12-22 |
| Does the 992.1's needle sweep at switch-on? No source found, so none is planned | your own research, from a video | 2026-12-22 |
