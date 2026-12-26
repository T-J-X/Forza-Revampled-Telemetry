# AbyssalShearBloom: history

Append-only, dated, oldest first. The dash's thread adds an entry at every milestone (board version, render version, review, panel, merge, TJX's words). Nobody rewrites an entry.

## Log

### 2026-11-22 · Phase 7 setup
Commit `33dcc78a` ("Phase 7 setup WIP: catalog, 48 scaffolds, registry, review harness, per-cluster tooling, shared helpers in progress") is in the path history of this dash's files on `main`.

### 2026-11-28 · Code re-cut: scaffold module
Commit `2d1f114a` ("Code re-cut: 72 dashes in 9 categories, 24 new scaffold modules"). The module holds the shared scaffold `mod.rs`, `spec.md` (the brief) and `README.md`; the recipe `tools/asset-forge/src/recipes/abyssal_shear_bloom.rs` is an empty stub. Four scaffold goldens `AbyssalShearBloom_01` to `_04` exist on `main` (the commit that wrote them is not recorded here).

### 2026-11-28 · Pre-research written
Commit `e03c9cad` ("Pre-research: AbyssalShearBloom, FibreOpticCorona, ArcLadderCascade, HyperbolicTiles (all 59 written)"), by the thread "Research the upcoming dashes ahead". `RESEARCH.md` names the benchmark (Commons "Lingulodinium polyedrum bioluminescing in surf"), checks the maths row, and lists three LIBRARY GAP lines (photophore sprite, plankton sparkle grain, blue-noise map). The Drive `references\` folder with `SOURCES.md` is linked in its §2.

### 2026-11-28 · Pre-build: no kit
`PREBUILD.md` lists AbyssalShearBloom among dashes that "draw their figure from the model": nothing pre-built.

### 2026-11-28 · Corrections swept into the brief
Commit `f21404ad` ("Cluster catalog: sweep the pre-research corrections into each brief and spec (57 dashes)"): the "Checked by pre-research" line in the brief and `spec.md` (general shear form, yaw spin-up and splat fans instead of slosh and ring, τ 0.10 s, puddle is a flag, thresholds 10× low).

### 2026-12-01 · State
Status ☐ on `main` (origin/main `5fbe5a14`). No thread, no branch, no pull request, no board, no assets, no TJX verdict on this dash.

### 2026-12-01 · Quality audit
`D:\FH6\audit\2026-12-01\findings.md` has no section for this dash. Its "Seen across the concept dashes" findings apply as warnings (see AGENTS.md).

### 2026-12-01 · These four files written
By the thread "Dash docs + FH6 drive", on TJX's request of 2026-12-01 (recorded in that thread's brief): "im saying make a thread for skills.md, agents.md history.md task.md for each dash with all research and assets we are storing all assets and work on the external fh6 hardrie i auth this". Local work found on the PC: none, so nothing local to copy. `D:\FH6\dashes\abyssal_shear_bloom\` holds `research\` (copies of `RESEARCH.md`, `spec.md`, `README.md`, and `references\` with `SOURCES.md`, `FETCHED.md` and one fetched image), `renders\goldens-main\` (the four scaffold goldens), empty `boards\` and `masters\`, and a copy of these four files.

### 2026-12-01 · Google Drive masters folder checked and copied to the FH6 drive
The Google Drive desktop app was mounted later the same day (TJX, 2026-12-01, in the thread "Dash docs + FH6 drive": "open google drive if needed", "for copy"). That thread began copying the Drive folder `FH6 WheelDash v2 - 4K Masters\abyssal_shear_bloom\` to the FH6 drive at 16:25 UTC: its `references\` folder to `D:\FH6\dashes\abyssal_shear_bloom\research\references\`, and everything else to `D:\FH6\dashes\abyssal_shear_bloom\masters\google-drive\`. On Drive the folder held: `references`. Each file is checked by SHA-256, and no source is moved or deleted; the result is in `D:\FH6\INDEX.md` and `D:\FH6\shared\copy-manifest-drive-*.tsv`. This entry replaces the "Drive not mounted" and "unverified" notes about Google Drive in this dash's four files: look in those two `D:` folders before treating a Drive master or reference photo as missing.

### 2026-12-08 · Board r1 (render-svg), reviewed 2026-12-09
orch-psychedelic drew r1 (state 02 only, `D:\FH6\dashes\abyssal_shear_bloom\boards\r1_02_mid_cruise.png`). Review (`boards\R1_review_orch-reviewers\FINDINGS.md`): not passed. Its swept pale-blue wings into a round gear lens repeat the rejected Gt7HoodPro (TV2, TV5 no). The light did not read as light in a medium, the lens was a plain disc, the lagoon frame and the outline lozenges hit the "flat outline sheet" pattern, and Exo 2 had a glyph notch. Open: items 1–7.

### 2026-12-16 · Build chat opened; board r2 drawn; P1 posted; R0 requested
Build chat `Build AbyssalShearBloom dash` started by orch-psychedelic (TJX 2026-12-16 07:47 UTC: "thats fine we might aswell spank alot out").
- **Board r2** is a new composition: one long channel (the tentacle) feeding one oval cell, the silhouette of *Noctiluca scintillans*. No wings, no gear lens and no bead row.
  - Gear and speed float in the cell's zero-shear core.
  - Light is only k·max(γ̇ − γ̇₀, 0)², p = 2 (RESEARCH §9 open question decided): Poiseuille wall layers in the tentacle behind a parabolic meniscus (the apex is the rpm reading), Coanda wall jets on the membrane, and thresholded Lamb–Oseen pairs for slip at four membrane ports.
  - The light scatters in the medium at four scales, in 475 nm dinoflagellate blue.
- **Rev limiter** is the form. Tentacle 0 → 0.75·shift; membrane 0.75·shift → shift (145°) → limiter (the pole). Shift: steady, brightest, and the gear takes the hot tint. Limiter: two collision eddies, and only the pole photophore strobes 10 Hz.
- **Departures D1–D5** are in the R0 request: no lens, no lozenges, a piecewise scale, an off-centre cell, ports instead of paddles.
- **Files:** 4K frames of states 01, 02, 03a–d and 04 in `D:\FH6\dashes\abyssal_shear_bloom\boards\r2\`, and the sheet `AbyssalShearBloom_board_r2_P1.png` (P1, POSTS.md). The R0 request is `D:\FH6\orchestrators\reviewers\requests\20261216-0945_AbyssalShearBloom_board_r2_R0.md`. The Penpot import is queued on the penpot lane.

### 2026-12-16 · R0 HOLD, then r2.1 and R0 PASS (Lead · Design)
- **HOLD:** the pole photophore's glow pulsed with the strobe (03c against 03d: 7,514 px in 99×115). Everything else was yes: Q1–Q4, and D1–D5 accepted, with the "7" at the mouth at ≥2.5:1. Nit: a faint deep-blue scatter inside the tentacle.
- **r2.1:** the glow is steady per state and only the 24×30 lens body blinks. The diff is 611 px in 25×31, with 0 red. The tentacle scatter is added; the "7" is at ≥4.21:1. Diff box: `boards\r2\r2_1_strobe_diff.png` (P2).
- **PASS:** "Go to plates: Asset check, then my stage 4, with rims on a knee to ≤0.35." Carried to code: the ≥21-frame flash audit, RL17, and the fit on a cockpit backdrop.

### 2026-12-16 · Plate recipe rendered once
`2b065750` holds the recipe with its seven tests. The job got the card at 18:01 UTC and ended at 18:03 with exit 0: the wall and the lamp, each at three keys and lit, and the plankton grain (seed 66047, seam score 1.1912). Masters are in `D:\FH6\dashes\abyssal_shear_bloom\masters\`, runtime copies in the worktree, not committed. The chat stopped there on the usage limit, before it had looked at them.

### 2026-12-22 · First plates not accepted; rulings taken over; branch pushed (PR 265)
- **Plates,** looked at by the build chat at 1:1. The unlit wall is a broken hairline: its brightest pixel is 65, 150 and 100 of 255 on the three keys. The lit wall is a neon band: 58,340 of its 89,855 lit pixels are flat (0, 255, 255), with a kink at the mouth. The lit lamp is a flat cyan disc; the unlit one reads as glass. This agrees with the faults in SKILLS.md, "Blender plan". None goes to Asset check, and none is posted as P3 or P4.
- **Rulings** of Lead · Design (2026-12-22) that board r3 follows: the closed forms and no hook in shared code (55), an atlas computed from them (246), a front 12 px deep (247), the outer edge of the glass as the strong one (248), the job of the ComfyUI plate (249). Rules F and G on the shift colour leave the hot blue of r2.1 as it is.
- **Branch:** `main` merged in at `a8aa783b`, pushed, draft PR 265. GitHub's check of that head is green, the recipe's seven tests included (run 51159374679). The four shared ledgers, which the render had changed, are `main`'s again.
- **Next:** the chat rests until it is rung; then board r3 (TASK.md, "Next action").

### 2026-12-23 · Board r3 drawn and measured, handed to orch-psychedelic
- **TJX,** in the chat of Orchestrator · Psychedelic, which passed the words on, 2026-12-22 about 21:52 UTC: "start the corrected AbyssalShearBloom board now". Later the same evening, about the two photos: "yes download both photos".
- **Board r3** keeps the composition of r2.1 and corrects its drawing: water, glass, front, lamp, ports, slip pairs, print, logo. Seven states, gear 10, a drift on the limiter, the gear change, and the ground over a dimmed car display. Seven Penpot boards with live text (ids in `README.md`).
- **Measured:** the shift has 39.1k of light against 37.7k and 37.4k for the two halves of the limiter (r2.1: 53.1k against 56.9k, so its limiter was the brighter one). Strobe box 25 x 31 px, nothing else changes. Open mouth 0.02 to 0.03. Light and tick 1 to 3 px apart at 7,000, 8,000 and 8,600 rpm. Ring of a limiter whirl 8.5 times its eye. Glass ahead of the front at 7% four frames after an upshift.
- **Failed on the way, then corrected:** print at the glance (1.4 to 2.1:1, now larger and heavier, 2.5:1 or more); the front in the channel (2.8:1, now 3.1:1); the weakest slip pair (2.1:1, now 3.1:1); MPH stood in the lit layer of the wall (22 px higher now); the car's numerals showed above the black glass on the Subaru (cover widened).
- **Both open questions answered:** the filled glass is "Glass of Water" by Jorge Barrios (public domain): its strong edge takes 0.16 of the wall's width, ours 0.15. The photo of the glowing surf shows slow patches, 5.0 times from dark to bright, so the ComfyUI plate carries them (no. 249).
- **Honest no:** beside TJX's film the water holds up, the drawn glass not yet. That is the Blender plate's job.
- **Next:** orch-psychedelic looks first, then Lead · Design gets the request. The chat rests until it is rung.
