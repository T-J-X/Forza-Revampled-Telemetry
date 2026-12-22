# SynthwaveOutrun: task

## Now

- 2026-12-22. The inherited slat drive and reflection work was saved together at ecaa047c. The old GPU result in HANDOVER.md still needs a fresh bench on this version.
- PR 157 (draft), claude/dash-synthwave-outrun-0958a3. R0 request 165 is on the board. R4f has 24 states and six reference boards on page 07. Export matches each source. 240 of 240 readings pass. Source, photos, logs and proof are in D:\FH6\dashes\synthwave_outrun\boards\r4_codex, with privately archived work under archive\R4f. Keep the older branch intact and transfer only this dash to a new branch off main before ready, as agreed with the coordinator. Check that 10b28616 is absent from that branch.
- Lead Design answered 188 and 189. The bowed 1328 x 493 picture and its reflecting shroud are allowed. Magenta belongs to the sunset. The slat ends carry the stages in white, green and red independently of the brand. Count lit slats for a colour-free reading. The shift must stay brighter than the steady limiter disc. Final visual acceptance is still due.

- 8f8a041c passed GitHub, including the scan spacing, tip clearance and moving lines. The stock recipe has two unique material samples and two calculated masks. The earlier housing path is still present while the R4f lights are being prepared. All glass and screens need the film comparison and explicit approval on the sheet (message 171).

## Next action

Regenerate the two masks from the corrected checked binary. Compare them at 3× beside 06. Release the material job after R0. The old files in archive/mask-first-8a8d148b show a missing linear to sRGB conversion.

## Left, in order

### 1. Board R4f in review
Lane for corrections is Penpot. See proof4f, ref4f and penpot4f. The submitted sheet includes the simulated white bonnet and the compact study at 526 × 237. A single 38 px cut flashes. The earlier blind read got gear and speed in 8 of 8. The dark limiter needed a clearer difference from shift. Look again in motion in the working build.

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
- Make `mask_tile()` return two tiles that take their dark rows from `beam_profile` (96% for the gear, 45% for the small type), with slots shaped as on reference 06. Set both beside the photo at 3x.
- Write the Blender scene into the recipe, parts 2 to 7, with a test that the faceplate falls 80 px at the sides and 11 px at top and bottom.
- Lay out the FG1 sheet: reference 01's tube, reference 16's recess, a film still, and a free place for our crop.

## Questions answered on 2026-12-22, see Now

| Question | Who answers | Since |
|---|---|---|
| May the picture shrink from 1400 x 520 to about 1328 x 493 with a bowed edge, to make room for a shroud that mirrors it? | Lead · Design | 2026-12-22, approved for board R4 |
| The sun's base is magenta, which `sci-fi.md` keeps for shift and limiter. Does this dash get a colour role of its own there? | Lead · Design | 2026-12-22, approved for board R4 |
