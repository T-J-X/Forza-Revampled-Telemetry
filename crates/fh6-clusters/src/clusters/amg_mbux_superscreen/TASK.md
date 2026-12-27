# AmgMbuxSuperscreen: task

## Now

- Stage: merged, rework
- On `main`: merged on 2026-12-01 (`421334e3`, PR 17). The car-aware shift and limiter revs (`3a2eff0b`) followed on 2026-12-16 with `08a41d8d`; no golden changed.
- Design sign-off was declined on 2026-12-01. The original [issue 99](https://github.com/T-J-X/Forza-Revampled-Telemetry/issues/99) closed during consolidation. Track its 33 findings and comments under [issue 290](https://github.com/T-J-X/Forza-Revampled-Telemetry/issues/290). The raw-rpm shift check in `mod.rs` addresses F24 in source. The visual gate is open. TJX on 2026-12-15 said "the mbux fit in so badly".
- Passed before the merge: the closing review and the six-lead panel (see [HANDOVER.md](HANDOVER.md)). GPU 0.404 ms at the median, 0.434 at p99; CPU 0.133 ms.
- Source qualification on 2026-12-27 uses `codex/qualify-amg-mbux-superscreen-7b2a3ed1` from `7b2a3ed1`. All 36 scoped library tests passed, including four in [wall_study.rs](wall_study.rs). The live layout remains v6 with later shared changes. Board v7 still needs R0.
- The signed baseline includes the PR 242 limiter look, style and bounce hold. Retain the 2026-12-22 design ruling and the 2026-12-23 change panel in [HISTORY.md](HISTORY.md). Only the two white cores may flash. No red pixel may flash.
- The car-aware revs passed Lead · Design's R0 on 2026-12-22 and were included in the PR 242 change panel. That approval covers the limiter work only.
- Needs: Penpot, the 3070, a build slot, WSL goldens, a panel seat.
- Both cited photos are available as private review inputs. [RESEARCH.md](RESEARCH.md) compares the 1600 × 1066 W214 and 720 × 405 GLC Sport images to the signed cruise control. The 57 px v7 target agrees with the 56.25 px median W214 band at R = 300. The signed frame measures 74 px.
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
- the two 18 × 42 px lamp beds, each with its 9 × 32 px white core. The proposed wall to R = 243 fills the existing gap that holds these beds. Show how the wall and front ring clear the beds in both phases and confirm the placement at R0.
- speed, rpm and scale figures in Saira 450 slanted 0.28: the digits on the W214 photo are wide and lean that far. Gear and speed must still reach 7:1 and 4.5:1 at the glance; add weight, not height, if they do not (Lead · Design, 2026-12-22, no. 156);
- five rings in the tube, as on the display. The twelve steps are told by the light and its front ring (Lead · Design, 2026-12-22, no. 157);
- the scale figures and the speed's line over the 0.20 cap, with the W214 photo named in the request: at one constant level, at most 0.70. Lead · Design confirms it with the R0 of v7 (Lead · Design, 2026-12-22, no. 158);
- the gear without its `M`;
- the visible findings F1 to F9, F13, F14 and F20. Show TJX’s white pearl logo (`assets/logos/own/tjx_dial.png`) on the road at the size of a car logo and check it at 1:1. Keep the square-emblem test as a separate control for F13.

Done when: orch-supercar and Lead · Design pass R0 on all of it, with both photos beside it; speed and gear outlast the crescents at the 960x540 glance; shift and limiter differ there and without colour; the strobing part measures 42 px or less with its glow.
- Done: no

### 2. Plates, one job
Lane: the 3070, a build slot, a review
The ComfyUI asphalt first, then the five ribs, road and dome in one Blender scene with its swing keys (F15 to F19, F23), to the level of the film stills: every highlight has a bright end, a dark end and a black horizon, and the two dials share one glass. The light plates come from `plates.rs` in the same build. File all masters in one row.
Done when: Tools · Asset check passes every master, and Lead · Design passes them at 1:1 beside the photos.
- Done: no

### 3. Code
Lane: a build slot
After R0, preserve the PR 242 limiter. The band, the tube out to the crescents, the front ring, the scales and the type of item 1; walls 0 to 10 to the shift point, wall 11 to the limiter; the limiter's two cells and its red as PR 242 has them (it answers F25: the first flash is as long as the rest); near-wall heat and road glow from the shift point; the new plates, the full layout, light that follows lateral G. With it F21, F26 and F27, and idle rpm, velocity and the puddle flags in the telemetry matrix row. F22 sits in the kit's bloom shader: ask the coordinator.
Keep the final half of wall 11 for the approach to cut. Passing the new counts straight to `ring_at(lit - 0.5)` would reach the outer radius at 11.5 walls. Test the actual reveal with its spring and the held light. In top gear and any profile with shift cues disabled, check that heat, road glow and the gear pulse give no shift instruction. Preserve the limiter warning.
Done when: `cargo test -p fh6-clusters amg_mbux_superscreen` and `dash_gates` pass.
- Done: no

### 4. One render for every check
Lane: the 3070, WSL goldens, a review
Render once with a held shift, a held limiter, gear 10, a 20,000 rpm car, an EV, rain and a car with a square emblem (F13). The glance, flash, static and blind reads and the sheet with photos, board and render all use that folder. Then the live bench (tell TJX first). The goldens come last, when nothing moves any more.
Done when: the render matches board v7, a blind reader names the shift light (none was named on 2026-12-01), the flash audit passes on a held limiter, the bench is inside the budget, and the goldens match twice on WSL lavapipe.
- Done: no

### 5. Closing review, panel, merge
Lane: a review, a panel seat, a build slot, WSL goldens
Done when: each finding from issue 99 has a commit or an answer under issue 290, every closing line is answered, the panel's confirmed findings are fixed or reported, and `MERGED AmgMbuxSuperscreen` is posted.
- Done: no

### 6. In the game
Lane: TJX
Check C of [HANDOVER.md](HANDOVER.md): the puddle flags, the weather and the fit in the wheel-less cockpit.
Done when: TJX's words on it are in `HISTORY.md`.
- Done: no

### 7. Compact layout after the full-size merge

The [shared fit rule](../AGENTS.md) gives compact its own board and R0. Test the 1200 × 540 box at 1:1 over the GT-R and Subaru in the black glass pane. Keep the gear at least 168 high, speed at least 84 and every other figure at least 42. Keep all light inside the box. No edge may show in the pane.
- Done: no

## While you wait

- Rework `plates.rs`, a recipe, so it may go on before the plates pass: `lune()` becomes two arcs with a light mask by angle, `wall_screen` takes one angle step for all rows and runs out to 243 px, a front glow and a scale haze are added.
- The isolated wall study passed with gear 10 (F26), a 20,000 rpm car and an EV (F27). Keep it behind `cfg(test)` until R0. At item 4 check the slanted selector and power digits in the signed control against v7, where the selector M goes away. The conservative M-to-10 boxes clear by only about 0.30 px at different heights.
- Port `ASSEMBLY_BPY` to the hero library as one `Scene` with five ribs, road and dome (F29), and put the recipe's records right: unused files (F30), where the masters go (F31), which asphalt went in (F32), the sky's wrap seam (F33). It renders later, in item 2.
- Find a driving video of the Sporty style (W206, X254 or W214) and note the lit ring's radius against the rpm figure, frame by frame. It sets the front ring's path, closes gap 1 of `RESEARCH.md` and the open point of the rev-limiter spec.
- Use the photo register and corrections in `RESEARCH.md` for F8 to F12 and F28. Confirm the sibling comparison with Supersport’s owner, then file the reference pair and `SOURCES.md` in the designated private store. No shared folder update is implied by the private cloud copies.
- Build the comparison sheet for R0: both photos and today's render, each scaled to R 300.

## Open questions

| Question | Who answers | Since |
|---|---|---|
| Are the scale figures and the speed's line right at their constant level beside the W214 photo (item 1)? The yes is given; the R0 confirms it | Lead · Design, in the R0 of v7 | 2026-12-22 |
