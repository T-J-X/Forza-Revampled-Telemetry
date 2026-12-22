# SynthwaveOutrun: task

## Now

- 2026-12-22. The inherited slat drive and reflection work was saved together at ecaa047c. The old GPU result in HANDOVER.md still needs a fresh bench on this version.
- PR 157 (draft), claude/dash-synthwave-outrun-0958a3. R4f is preserved on page 07. The reviewer held it at R0 in message 196. Its cockpit housing can proceed with a 20 px face. Source, photos, logs and proof are in D:\FH6\dashes\synthwave_outrun\boards\r4_codex, with privately archived work under archive\R4f. Keep the older branch intact and transfer only this dash to a new branch off main before ready, as agreed with the coordinator. Check that 10b28616 is absent from that branch.
- Lead Design answered 188 and 189. The bowed 1328 x 493 picture and its reflecting shroud are allowed. Magenta belongs to the sunset. The slat ends carry the stages in white, green and red independently of the brand. Count lit slats for a colour-free reading. The shift must stay brighter than the steady limiter disc. Final visual acceptance is still due.

- 8f8a041c passed GitHub, including the scan spacing, tip clearance and moving lines. The stock recipe has two unique material samples and two calculated masks. Keep the earlier build path intact while testing the new cabinet on the film rig. All glass and screens need the film comparison and explicit approval on the sheet (message 171).

- The 60564120 PNGs pass after loading as sRGB. Measured ratios are 0.95963 on the bright scans and 0.44920 on the dim scans. All three primaries have equal mean and all 96 repeats agree in each field. The comparison with photo 06 is masters/r4f/mask-proof.png. The prior files are preserved under archive/mask-first-8a8d148b.
- R4g closes the disc, steps the rev light up at shift, and places the flash above it. The limiter has a steady white gear and a double white horizon. The hood has the same 20 px face, bow and reflections as the cabinet. All studies use mph and miles. See boards/r4_codex/proof4g.
- tube.rs uses the shared film rig, the two material scans and three groups of invisible sources for the physical reflections. Eight local tests passed. Keep both the hood and compact as studies until their design rulings. The live build still uses the previous assets. No plate has passed.

## Next action

Finish the R4g R0 packet and run the 4096 px P22 and ABS sources through the local lane with `--only stock`. Check both against the bases. After the tiles pass, `--only case-look` makes a cabinet proof with nine finish samples. `--only case-light` makes separate dome, cheek and sill passes. Compare first at 1:1 beside the film. Production waits for PR 268 to land and the design ruling.

## Left, in order

### 1. Board R4g
Lane for corrections is Penpot. See proof4g, ref4g and penpot4g. The proof includes the simulated white bonnet and the compact study at 526 × 237. A single 38 px cut flashes. The earlier blind read got gear and speed in 8 of 8. The dark limiter needed a clearer difference from shift. Look again in motion in the working build.

Done when Lead Design passes R0.
- Done: no

### 2. All plates from one scene, in one Asset check request
Lane: the 3070, a review
ComfyUI first, in one session: phosphor grain and ABS stipple (this dash has no ComfyUI asset yet). Then the Blender scene of [SKILLS.md](SKILLS.md), parts 2 to 7. The cold reviewer called today's recess a generic plastic frame.
Done when: Asset check has passed every master from one request with FG1 to FG12 answered, and Lead · Design has said yes to the plates at 1:1 beside references 01 and 16 and the film stills in `D:\FH6\shared\references\film-bar_2026-12-21\`.
- Done: no

### 3. One code pass, one render
Lane: a build slot, the 3070
Board R4, the plates, one mask for the bright and one for the dim layer, shared cross lines, the gear without its repaint, the light on the shroud. Then one `preview-export` run that answers everything: both views, the held shift, the held limiter, a low-rev and a high-rev car, parked and dimmed.
Done when: the render matches board R4; every state is under 0.5 ms; `stretch` is black outside the housing; a blind reader gets gear, speed and rev zone in 8 of 8 frames (the rev zone was 3 of 8 on the first build) and calls it a picture tube; orch-retro has said yes to the look.
- Done: no

### 4. Verify
Lane: a build slot, the 3070, WSL goldens
Done when: the limiter hold passes the flash audit over a full second, the live bench is inside the budget and explains the 4.6 ms sequence p99 of fix1, `dash_gates` is green, and the GitHub goldens match on this commit.
- Done: no

### 5. Handover, closing review, panel, merge
Lane: a review, a panel seat, WSL goldens
`sci-fi.md` still lists this dash as a VFD and keeps magenta for shift and limiter, while the sun's base is magenta.
Done when: every closing line is answered, the family page describes the picture tube and the sun's colour role, orch-retro has passed its gate and run the six-lead panel, each confirmed finding is fixed, and `MERGED SynthwaveOutrun` is posted.
- Done: no

### 6. Compact layout after merge
Use the separate compact study and its results at GT-R size. Check for an explicit R0 for that layout before implementing it.

## While you wait

- The tests for the two scan weights and each slat run in scene::raster. Wire that geometry to the renderer once the drawing is approved.
- Two masks beside photo 06 passed the PNG check. Confirm the beam profile on the actual text when integrated.
- The geometry tests cover the cap, both closed layers, the three frames and the three channels of spill. Inspect the rendered returns against 01.
- Lay out the FG1 sheet: reference 01's tube, reference 16's recess, a film still, and a free place for our crop.

## Questions answered on 2026-12-22, see Now

| Question | Who answers | Since |
|---|---|---|
| May the picture shrink from 1400 x 520 to about 1328 x 493 with a bowed edge, to make room for a shroud that mirrors it? | Lead · Design | 2026-12-22, approved for board R4 |
| The sun's base is magenta, which `sci-fi.md` keeps for shift and limiter. Does this dash get a colour role of its own there? | Lead · Design | 2026-12-22, approved for board R4 |
