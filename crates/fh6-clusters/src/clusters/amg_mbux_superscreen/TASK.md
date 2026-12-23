# AmgMbuxSuperscreen: task

## Now

- Stage: merged, rework
- On `main`: merged on 2026-12-01 (`421334e3`, PR 17). The car-aware shift and limiter revs (`3a2eff0b`) followed on 2026-12-16 with `08a41d8d`; no golden changed.
- The design sign-off of 2026-12-01 says no: 33 findings, all open in [issue 99](https://github.com/T-J-X/Forza-Revampled-Telemetry/issues/99). `3a2eff0b` has answered F24 since: the strip lights from the raw rpm (read in the code, not yet seen in a render). TJX on 2026-12-15: "the mbux fit in so badly".
- Passed before the merge: the closing review and the six-lead panel (see [HANDOVER.md](HANDOVER.md)). GPU 0.404 ms at the median, 0.434 at p99; CPU 0.133 ms.
- The rework has not started, checked on 2026-12-22 at 09:35 UTC: no rework branch, no `POSTS.md`, no board after v6, no render after the car-aware revs.
- The coordinator changed the limiter in this dash's `mod.rs` on 2026-12-22. The driver's limiter style and the hold through a bounce are on `main`. The new look is on `claude/limiter-look-screen` (PR 242): its board passed Lead · Design's R0 at 16:03 UTC, and its frames, goldens and one change panel follow. Do not edit that branch.
- The car-aware revs passed Lead · Design's R0 on 2026-12-22, after a fix of the shift point and the bounce. The change panel of PR 242 covers them too. This chat does not draw that board.
- Needs: Penpot, the 3070, a build slot, WSL goldens, a panel seat.
- On 2026-12-22 the real display was measured on two photos, engine off and at 1,400 rpm. The numbers are in [AGENTS.md](AGENTS.md) and [SKILLS.md](SKILLS.md); `RESEARCH.md` still holds the old ones.
- These pages were rewritten on 2026-12-21 from `origin/main` (dash code last changed at `3a2eff0b`). The old ones are in `D:\FH6\dashes\amg_mbux_superscreen\archive\pages_2026-12-21\`.

## Next action

Draw `02_mid_cruise` of board v7 in Penpot, traced over the W214 photo at our scale and from the measured sizes in [SKILLS.md](SKILLS.md): red bands of one width, a hot ring at the front of the lit walls, red across the horizon line with black under it, five rings down the tube, a thin line at each side of the speed, a tall thousands digit, the type of item 1. A sheet with both photos, the board and today's render, each with the crescents at R 300, proves it.

## Left, in order

### 1. Board v7, one R0 for everything that shows
Lane: Penpot, a review
Draw all of it before you ask, so that the gate is asked once:
- the four states in the real light. Today the crescents look like inflated plastic, with a pale stripe that outshines the speed; the road is a flat grey wedge with black corners at its far end; the walls stop on a grey-brown band; the ribs are even grey hairlines; a dark stain sits behind "mph"; the engine dial is a flat disc beside a glass one;
- rest, build-up, shift and limiter, as the table in [AGENTS.md](AGENTS.md) asks, the limiter in its three styles;
- on the limiter the steady sign at the gear: today the red strip under it, 9 px high; it stays at 3:1 or more at the glance (RL20), and its halo loses the hard pill outline it has in the game picture;
- the limiter look, as its change panel left it (2026-12-23): the crescents' own highlight (0.28) outshines the red line on them (0.22), so halve the crescents' light while the look holds and keep their resting edge and the limiter's edge 1.5:1 apart; a cell that is dark is a smoked lens with a fine rim, not a black hole; the red dots take one angle step for all rows; the rpm figure rests while the look holds (in a bounce it changes 8.6 times a second); whatever v7 adds on the limiter is paid for in the same step (0.496 of 0.5 ms today);
- the compact layout in its 1200 x 540 box, over the GT-R and the Subaru at 1:1, inside the black glass pane: gear at least 168 high, speed at least 84, anything read at least 42, all light inside the box;
- speed, rpm and scale figures in Saira 450 slanted 0.28: the digits on the W214 photo are wide and lean that far. Gear and speed must still reach 7:1 and 4.5:1 at the glance; add weight, not height, if they do not (Lead · Design, 2026-12-22, no. 156);
- five rings in the tube, as on the display. The twelve steps are told by the light and its front ring (Lead · Design, 2026-12-22, no. 157);
- the scale figures and the speed's line over the 0.20 cap, with the W214 photo named in the request: at one constant level, at most 0.70. Lead · Design confirms it with the R0 of v7 (Lead · Design, 2026-12-22, no. 158);
- the gear without its `M`;
- the findings a board can settle: F1 to F9, F13, F14 and F20. The logo on the road needs enough size and light to read at 1:1 (PORSCHE is faint today).

Done when: orch-supercar and Lead · Design pass R0 on all of it, with both photos beside it; speed and gear outlast the crescents at the 960x540 glance; shift and limiter differ there and without colour; the strobing part measures 42 px or less with its glow; no edge of the compact layout shows inside the pane.
- Done: no

### 2. Plates, one job
Lane: the 3070, a build slot, a review
The ComfyUI asphalt first, then the five ribs, road and dome in one Blender scene with its swing keys (F15 to F19, F23), to the level of the film stills: every highlight has a bright end, a dark end and a black horizon, and the two dials share one glass. The light plates come from `plates.rs` in the same build. File all masters in one row.
Done when: Tools · Asset check passes every master, and Lead · Design passes them at 1:1 beside the photos.
- Done: no

### 3. Code
Lane: a build slot
Start from a `main` that holds PR 242. The band, the tube out to the crescents, the front ring, the scales and the type of item 1; walls 0 to 10 to the shift point, wall 11 to the limiter; the limiter's two cells and its red as PR 242 has them (it answers F25: the first flash is as long as the rest); near-wall heat and road glow from the shift point; the new plates, both layouts, light that follows lateral G. With it F21, F26 and F27, and idle rpm, velocity and the puddle flags in the telemetry matrix row. F22 sits in the kit's bloom shader: ask the coordinator.
Done when: `cargo test -p fh6-clusters amg_mbux_superscreen` and `dash_gates` pass.
- Done: no

### 4. One render for every check
Lane: the 3070, WSL goldens, a review
Render once with a held shift, a held limiter, gear 10, a 20,000 rpm car, an EV, rain and a car with a square emblem (F13). The glance, flash, static and blind reads and the sheet with photos, board and render all use that folder. Then the live bench (tell TJX first). The goldens come last, when nothing moves any more.
Done when: the render matches board v7, a blind reader names the shift light (none was named on 2026-12-01), the flash audit passes on a held limiter, the bench is inside the budget, and the goldens match twice on WSL lavapipe.
- Done: no

### 5. Closing review, panel, merge
Lane: a review, a panel seat, a build slot, WSL goldens
Done when: every box in issue 99 is ticked with its commit or answered, every closing line is answered, the panel's confirmed findings are fixed or reported, and `MERGED AmgMbuxSuperscreen` is posted.
- Done: no

### 6. In the game
Lane: TJX
Check C of [HANDOVER.md](HANDOVER.md): the puddle flags, the weather and the fit in the wheel-less cockpit.
Done when: TJX's words on it are in `HISTORY.md`.
- Done: no

## While you wait

- Rework `plates.rs`, a recipe, so it may go on before the plates pass: `lune()` becomes two arcs with a light mask by angle, `wall_screen` takes one angle step for all rows and runs out to 243 px, a front glow and a scale haze are added.
- Write the two-part map of the walls and its tests, with gear 10 (F26), a 20,000 rpm car and an EV (F27). None of it draws. Leave the limiter's lines of `mod.rs` alone until PR 242 is on `main`: it changes them.
- Port `ASSEMBLY_BPY` to the hero library as one `Scene` with five ribs, road and dome (F29), and put the recipe's records right: unused files (F30), where the masters go (F31), which asphalt went in (F32), the sky's wrap seam (F33). It renders later, in item 2.
- Find a driving video of the Sporty style (W206, X254 or W214) and note the lit ring's radius against the rpm figure, frame by frame. It sets the front ring's path, closes gap 1 of `RESEARCH.md` and the open point of the rev-limiter spec.
- Correct `RESEARCH.md` from the two photos: bands of one width, scales of 48 degrees with no ticks, a smooth disc, figures that lean 15 degrees. Answer F8 and F10 to F12 with it, find a source for water's index of 1.333 (F28), and store both photos with their links in `references\SOURCES.md`.
- Build the comparison sheet for R0: both photos and today's render, each scaled to R 300.

## Open questions

| Question | Who answers | Since |
|---|---|---|
| Are the scale figures and the speed's line right at their constant level beside the W214 photo (item 1)? The yes is given; the R0 confirms it | Lead · Design, in the R0 of v7 | 2026-12-22 |
