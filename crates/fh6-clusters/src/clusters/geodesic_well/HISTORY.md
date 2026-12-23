# GeodesicWell: history

Append-only, dated, oldest first. The dash's thread adds an entry at every milestone (board version, render version, review, panel, merge, TJX's words). Nobody rewrites an entry.

## Log

### 2026-11-22 · Scaffold in the Phase 7 setup
The Phase 7 setup scaffolded the dash among the 48 dashes of the Phase 3 catalog (catalog row 40). Evidence: commit `33dcc78a`.

### 2026-11-28 · Code re-cut
The re-cut placed the dash in the Apple Vision category (build #45, shelf 7), family ADAS & HUD, cockpit and hood, and kept its scaffold module and an empty registered recipe. Evidence: commit `2d1f114a`; [mod.rs](mod.rs) draws `common::scaffold`.

### 2026-11-28 · Pre-research
The thread "Research the upcoming dashes ahead" wrote [RESEARCH.md](RESEARCH.md): the GP-B concept art as benchmark, the maths row checked (K(0) right, unit and zero at ρ = s added), RK4 and Clairaut values, the κ_g correction, the comfort and moiré rules. Drive references folder with `SOURCES.md`. No pre-build kit: procedural only by its brief. Evidence: commit `c840ac0c`.

### 2026-11-28 · Catalog brief swept with the pre-research
The brief gained its "Checked by pre-research" line. Evidence: commit `f21404ad`.

### 2026-12-01 · Quality audit
The audit (`D:\FH6\audit\2026-12-01\findings.md`) has no section for this dash: it has no build to review.

### 2026-12-01 · These four files written
Written by the thread "Dash docs + FH6 drive" (TJX, 2026-12-01, recorded in `D:\FH6\INDEX.md`: "we are storing all assets and work on the external fh6 hardrie i auth this"). No thread, branch, board, render or review exists for this dash yet. Nothing local to copy: no local work was found on the PC. `D:\FH6\dashes\geodesic_well\renders\goldens-main\` holds copies of the eight scaffold goldens (cockpit and hood) from `origin/main`.

### 2026-12-01 · Google Drive masters folder checked and copied to the FH6 drive
The Google Drive desktop app was mounted later the same day (TJX, 2026-12-01, in the thread "Dash docs + FH6 drive": "open google drive if needed", "for copy"). That thread began copying the Drive folder `FH6 WheelDash v2 - 4K Masters\geodesic_well\` to the FH6 drive at 16:25 UTC: its `references\` folder to `D:\FH6\dashes\geodesic_well\research\references\`, and everything else to `D:\FH6\dashes\geodesic_well\masters\google-drive\`. On Drive the folder held: `references`. Each file is checked by SHA-256, and no source is moved or deleted; the result is in `D:\FH6\INDEX.md` and `D:\FH6\shared\copy-manifest-drive-*.tsv`. This entry replaces the "Drive not mounted" and "unverified" notes about Google Drive in this dash's four files: look in those two `D:` folders before treating a Drive master or reference photo as missing.

### 2026-12-16 · Build chat; board R2
The dash got its own build chat (orch-apple-vision, brief `D:\FH6\orchestrators\orch-apple-vision\START-GeodesicWell.md`). It pulled RESEARCH.md section 11, README ids and the Apple Vision category files from `claude/orch-apple-vision-54779c`, set the stopped R2 draft aside (it kept the shared skeleton and a 12-marble row) and drew board R2 at full 4K: the well rim is the one rev instrument (fill, whole well lit violet at the shift, rim white-hot on the limiter with one 32x20 px far-point jewel as the only strobe), the readouts round the well, a steel-ball puck, the grip-loss tear as the signature, and a parallax pair whose diff shows the ornament plane unchanged. Files `D:\FH6\dashes\geodesic_well\boards\R2_round2\`; R0 request to Lead · Design.

### 2026-12-16 · Board R2 R0 passed; R2.1; plate recipe
Lead · Design passed R2 at R0 (09:12) with one condition: the tear covered the LAP label at F. R2.1 masks the whole tear (the black rift too) under the readouts and labels, as the lattice is; LAP reads 9.1:1 (`boards\R2_round2\R2.1\`). Kept from R0: MPH at or below 0.20, and the steel-ball plate goes through Asset check and Lead · Design's stage 4 with the highlight under a knee (0.35). The recipe `tools/asset-forge/src/recipes/geodesic_well.rs` was written: a ComfyUI studio panorama, then the Blender steel ball (three key swings and a rim-reflection pass), then a knee on linear luminance in Rust.

### 2026-12-22 · Restart; board R2.2 passed; the road goes
The pause of 2026-12-16 ended (TJX through "Project folder organization": "Then get to work"). Lead · Design passed board R2.2 with five yes (07:48 UTC, `boards\R2.2_review_orch-reviewers\FINDINGS.md`): plates next, no new R0. The condition for the red cup became a rule for every dash: whatever else changes on the limiter keeps its look for 0.5 s, and the kit does it (`Signals::limiter_held`, PR 183, merged into this branch). At 09:33 Lead · Design answered the two open questions: no predicted path on the floor, and no lap time in free roam (RESEARCH.md 12.1). The path, the trail and the yaw rate left the board and the code.

### 2026-12-22 · A fault that stills hide: bright lines that stream past flash
The first moving run of the board (24 frames at 60 Hz) failed the flash audit by far: the lit lattice in the cup passed 8.8 lines a second at 136 mph. The rule that came out of it is `Flow::keep` in [motion.rs](motion.rs) and RESEARCH.md 12.2; board R2.4 draws it. Lesson: audit a moving run of a board, not only its frames.

### 2026-12-22 · Blind read, and board R2.5
A `cold-reviewer` read eight masked frames of R2.4: 8 of 8 right for gear, speed, light stage and rpm zone. Its remarks and a sweep over every load found what the review had missed: the rim ran through the speed from about 0.4 g of throttle, behind the gear under braking and into the lap time in fast bends. R2.5 lets the well ease off toward a limit per view (RESEARCH.md 12.3), and the code has the same law with a test that sweeps every load up to 3 g. R2.5 also has larger squares, a round far edge, a hollow lit cup, a ball that takes the light and has a shadow, a build-up that gathers light, figures centred on the axis and the lap's number. The table of findings is in `boards\R2_round2\R2.4\selfcheck\blind_read_71.md`.

### 2026-12-22 · Recipe and the wait for the card
The recipe [geodesic_well.rs](../../../../../tools/asset-forge/src/recipes/geodesic_well.rs) grew to 13 Blender passes: per view the ball's mirror of the panorama, of the well and of the jewel, and one layer of lamps that the dash turns about the ball's centre with the virtual light. That replaces the three-key crossfade of board R2. The release build waited 3 h 50 min for a build slot; its first test render waits in the local lane. No plate exists yet, so no visual code does either (rule "No visual code before the plates pass stage 4").

### 2026-12-22 · Board R2.6: the ring and the floor become objects
TJX wants every dash to look like the renders of the Bugatti film, so each board is laid beside a still of it at its own size. Beside it the drawn ring was a flat band with a glow. R2.6 traces it: a turned steel hoop with a glass light tube in its groove, steel clips for the scale, a glass dome for the limiter's lamp, a polished ball. The floor is thin steel wires whose gleam swings with lateral G. The board also carries Lead · Design's three rulings of 12:35 (the ball at the lowest point, the hood's eye at 296, at most 60 px to the side), the lean toward 12° (RESEARCH.md 12.3), the black ground over a dimmed car display (12.5) and TJX's pearl logo.
Lessons: a part that mirrors nothing is a black wire, so the hoop needed a light of its own; a fade has to be shaped in linear light, or thin lines end in a step; over a bright bonnet the wires must only add light; and a grip loss that flickers round the limit can flash, so a tear now stays open for at least 0.35 s (`TEAR_HOLD_S` in [motion.rs](motion.rs)).

### 2026-12-23 · R2.6 passed, and the ring in Blender
Lead · Design passed R2.6 (R0, 2026-12-22 23:32 UTC): steel wires, the lean as drawn, black ground. Its three changes are on the board and measured: the hood over a light bonnet is dark only under the ring and behind each figure (RESEARCH.md 12.7), TJX's logo stands at 0.57, and on the limiter only the lamp flashes. The well now follows a load critically damped, without overshoot.
The recipe is new: ring, clips, lens and ball in one Blender scene under the board's own lamps, so the old rig for the ball alone and the ComfyUI panorama are gone. The ring comes as pictures at a few leans that one affine map moves onto the live ring; an unrolled strip would have needed a part the kit does not have. The first small renders, put into the board's frames, fit to the pixel.
Lessons: test a scene on the processor with a few samples before it waits hours for the card (the lamp's cup lay under its seat's floor, so its light never came out); read the program's own argument parser before you queue a command (`build geodesic_well` without `--set` would have failed at its turn); and write a test with the dash's own law, not with its limits.
A small set of every part, rendered on the processor for both views (8 minutes), stood in the board's frames before the card was free. It showed two things to change: the hood's ring and the ring leaned 7 degrees away were 0.209 and 0.204 bright (95 %), over the 0.20 of the asset check, so the exposure went from 0.48 to 0.42; and the lit lens was an even white shape, so its cup now has a hot centre (`0.6 + 2.4 exp(-(q/0.48)^2)`). The light on the ring ends in a half ball on the tube's axis, a circle on the screen. A round cap laid flat in the ring's plane looked right in the cruise frame, where the light ends at the side, but like a step at 2000 rpm and like a slanted cut at 6600: look at the light's end at three engine speeds, never at one. The lit glass and what it throws on the steel are two pictures since then. The first try of that split broke in the second view, because two names in the Blender script hid two of its functions: run a changed scene on the processor in two views before it takes the card. And the tube now keeps the depth of Blender's own light, a bright core and dark flanks, where the board had an even band. Deeper light is less light: at first the hood's arms read only 2.9:1 at a glance, so the core's level went up until both views read 3.2:1. Measure a change of look, not only its colours.
