# SynthwaveOutrun: task

## Now

- Stage: first build
- On the branch, not on `main`: the whole dash in both views (`c0d3da7c`, 2026-12-16 12:49 UTC). `main` still has the scaffold and its 8 scaffold goldens.
- Two files are changed but not committed in the worktree `.claude\worktrees\dash-synthwave-outrun-0958a3`: `mod.rs` and `HANDOVER.md` (2026-12-16 17:22 UTC). They light the slats at full from the second one up and draw only the lit corner of the glass render. Commit both with explicit paths before board R4, so that they are safe.
- Passed: board R3 (Lead · Design, 2026-12-09); `dash_gates` 15 of 15, clippy and 28 unit tests at `7def9fa4` (the chat's own run). The orchestrator has not checked the look of the code render.
- The newest render (`2026-12-16_fix2`) is from before the open files. It shows 0.48 to 0.57 ms of GPU per state, and 0.86 ms on the hood with the limiter held; the limit is 0.5.
- Measured on that render on 2026-12-22: the lit slats read 0.044 at cruise against 0.88 in the gear (the open files change this); the dark rows are the same stencil on bright and dim parts; the limiter lays 73 px of fog round the horizon; the ridge ends in a cliff on each side of the sun. What to do about each is in "Who you are" in [AGENTS.md](AGENTS.md).
- Ruled on 2026-12-22 (Lead · Design, 07:40 UTC): the crown of 16 cells folds into the sun, because the sun already shows the revs.
- Checked on 2026-12-22 at 09:41 UTC: the branch and its last post (2026-12-16 12:22 UTC) have not moved. New in the mailbox: that ruling.
- Needs: Penpot, then the 3070, then a build slot, then WSL goldens, then a panel seat.
- These pages were rewritten on 2026-12-21 from `c0d3da7c`. The old ones are in `D:\FH6\dashes\synthwave_outrun\archive\pages_2026-12-21\`.

## Next action

Commit the two open files first, with explicit paths. Then draw board R4 of the cockpit from `boards\r3\03_redline_strobe.svg`. Move every height onto the 4 px lines: the horizon on line 65 of 130, a sun of 42 lines. Take the crown out and give its stages, white, green and red, to the sun's slats. Then the limiter: the disc holds steady and one 38 px part of it strobes white-hot, shown as an on frame, an off frame and their difference box. Two checks prove it: every y, counted from the top of the screen, divides by 4, and the box is 42 px at most, glow included.

## Left, in order

### 1. Board R4: everything the eye decides, in one request
Lane: Penpot, a review
Both views in rest, build-up, shift and limiter, and the hood over a bright bonnet, still NOT ASSESSED from R3. The crown is gone and its stages stand in the sun's slats, as ruled. Also:
- the part that strobes: 38 px of the sun's top slat;
- the shroud, as a pair to choose from: walls at 20 degrees behind today's 20 px front face (picture 1306 x 470 in the middle), or behind a face of 8 px (1328 x 493). In both, the logo, ODO and LAP move inside the bowed edge.

Also on it: the ridge runs on behind the sun; the horizon has no halo; the gear's amber halo at the shift is an even band 31 px wide with a clear edge (RESEARCH.md, C8), not today's brown ellipse on the grid; the compact layout in its 1200 x 540 box (`D:\FH6\orchestrators\scrim\compact\COMPACT-BOX.md`), which no board of this dash has yet. The open questions below go out in the same request.
Done when: the strobe box is 42 px at most with its glow, every y divides by 4, reference 01 and the logo stand on the sheet at 1:1, and Lead · Design has passed R0.
- Done: no

### 2. All plates from one scene, in one Asset check request
Lane: the 3070, a review
ComfyUI first, in one session: phosphor grain and ABS stipple (this dash has no ComfyUI asset yet). Then the Blender scene of [SKILLS.md](SKILLS.md), parts 2 to 7. The cold reviewer called today's recess a generic plastic frame.
Done when: Asset check has passed every master from one request with FG1 to FG12 answered, and Lead · Design has said yes to the plates at 1:1 beside references 01 and 16 and the film stills in `D:\FH6\shared\references\film-bar_2026-12-21\`.
- Done: no

### 3. One code pass, one render
Lane: a build slot, the 3070
Board R4, the plates, one mask for the bright and one for the dim layer, shared cross lines, the gear without its repaint, the light on the shroud. Then one `preview-export` run that answers everything: both views, the compact box, the held shift, the held limiter, a low-rev and a high-rev car, parked and dimmed.
Done when: the render matches board R4; every state is under 0.5 ms; `stretch` is black outside the housing; a blind reader gets gear, speed and rev zone in 8 of 8 frames (the rev zone was 3 of 8 on the first build) and calls it a picture tube; orch-retro has said yes to the look.
- Done: no

### 4. Verify
Lane: a build slot, the 3070, WSL goldens
Done when: the limiter hold passes the flash audit over a full second, the live bench is inside the budget and explains the 4.6 ms sequence p99 of fix1, `dash_gates` is green, and the goldens match twice on WSL lavapipe.
- Done: no

### 5. Handover, closing review, panel, merge
Lane: a review, a panel seat, WSL goldens
`sci-fi.md` still lists this dash as a VFD and keeps magenta for shift and limiter, while the sun's base is magenta.
Done when: every closing line is answered, the family page describes the picture tube and the sun's colour role, orch-retro has passed its gate and run the six-lead panel, each confirmed finding is fixed, and `MERGED SynthwaveOutrun` is posted.
- Done: no

## While you wait

- Write the line helpers in `scene.rs` with their tests: a height snapped to the 4 px lines, the height of slat k in whole lines, and the two shares of a cross line, which add up to 1.
- Make `mask_tile()` return two tiles that take their dark rows from `beam_profile` (96% for the gear, 45% for the small type), with slots shaped as on reference 06. Set both beside the photo at 3x.
- Write the Blender scene into the recipe, parts 2 to 7, with a test that the faceplate falls 80 px at the sides and 11 px at top and bottom.
- Lay out the FG1 sheet: reference 01's tube, reference 16's recess, a film still, and a free place for our crop.
- Add a dated correction to the branch's RESEARCH.md: reference 16 shows a liquid crystal, not a tube.
- Write the row for `docs/design/families/sci-fi.md`, line 7, in `D:\FH6\orchestrators\SKILL-AGENTS-UPDATES.md`.

## Open questions

| Question | Who answers | Since |
|---|---|---|
| May the picture shrink from 1400 x 520 to about 1328 x 493 with a bowed edge, to make room for a shroud that mirrors it? | Lead · Design | 2026-12-22, goes out with board R4 |
| The sun's base is magenta, which `sci-fi.md` keeps for shift and limiter. Does this dash get a colour role of its own there? | Lead · Design | 2026-12-22, goes out with board R4 |
