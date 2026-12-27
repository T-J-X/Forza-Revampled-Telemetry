# AeroSmokeTunnel: history

Append-only, dated, oldest first. The dash's thread adds an entry at every milestone (board version, render version, review, panel, merge, TJX's words). Nobody rewrites an entry.

## Log

### 2026-11-22 · Scaffold module
Phase 7 setup scaffolded catalog row 35 with the shared under-construction frame (commit `33dcc78a`).

### 2026-11-28 · Code re-cut: Psychedelic, build #59
The re-cut put AeroSmokeTunnel in the Psychedelic category (shelf 8), Modern Digital 2027 family, `concept`, cockpit (commit `2d1f114a`). The catalog's Phase 3 log records the dropped concept `VortexStreetWake` as "the same smoke tunnel as `AeroSmokeTunnel`".

### 2026-11-28 · Pre-research written
The thread "Research the upcoming dashes ahead" wrote [RESEARCH.md](RESEARCH.md) (commit `017ee1a9`, "Pre-research: ZNismoSport, AeroSmokeTunnel, GoldenAngle, RattrapanteSector, LumenEtch"): benchmark Van Dyke Fig. 1; the maths row checked (1.400000 U, ψ constant to 1e-13); α = −β; rotating-frame term instead of the yaw vortex; Föppl pair as MODEL; the 900×200 window too short; three LIBRARY GAP lines.

### 2026-11-28 · Corrections swept into the brief
Commit `f21404ad` added the "Checked by pre-research" line to the brief and `spec.md`.

### 2026-12-01 · These four files written
The thread "Dash docs + FH6 drive" wrote `AGENTS.md`, `SKILLS.md`, `HISTORY.md` and `TASK.md` (TJX, 2026-12-01, recorded in that thread: "im saying make a thread for skills.md, agents.md history.md task.md for each dash with all research and assets we are storing all assets and work on the external fh6 hardrie i auth this"). Nothing local to copy: no local work for this dash was found on the PC. No thread, branch, pull request, board, asset, cloud spend or TJX verdict exists for this dash yet.

### 2026-12-01 · Google Drive masters folder checked and copied to the FH6 drive
The Google Drive desktop app was mounted later the same day (TJX, 2026-12-01, in the thread "Dash docs + FH6 drive": "open google drive if needed", "for copy"). That thread began copying the Drive folder `FH6 WheelDash v2 - 4K Masters\aero_smoke_tunnel\` to the FH6 drive at 16:25 UTC: its `references\` folder to `D:\FH6\dashes\aero_smoke_tunnel\research\references\`, and everything else to `D:\FH6\dashes\aero_smoke_tunnel\masters\google-drive\`. On Drive the folder held: `references`. Each file is checked by SHA-256, and no source is moved or deleted; the result is in `D:\FH6\INDEX.md` and `D:\FH6\shared\copy-manifest-drive-*.tsv`. This entry replaces the "Drive not mounted" and "unverified" notes about Google Drive in this dash's four files: look in those two `D:` folders before treating a Drive master or reference photo as missing.

### 2026-12-16 · Build chat opened; board r2 drawn, R0 requested
The chat `Build AeroSmokeTunnel dash` opened on branch `claude/dash-aero-smoke-tunnel-d67de8` (orch-psychedelic's GO, TJX 2026-12-16 07:47 UTC: "thats fine we might aswell spank alot out"). Board r2 answers the r1 review (`D:\FH6\dashes\aero_smoke_tunnel\boards\R1_review_orch-reviewers\FINDINGS.md`, items 1-7):
- The window plate is computed from the exact stream function (scratch generators in `D:\FH6\dashes\aero_smoke_tunnel\boards\gen\`; `flow.mjs` reproduces RESEARCH.md §4.2 to six decimals): 11 lit-smoke ribbons seeded at the rake nozzles, width from 1/|u|, timelines with the 120 px drift cap, ink capped at 0.220; drift uses the rotating-frame term and the Föppl pair (MODEL); braking shows the amber stagnation fan.
- One graphite frame: gear and speed on the right console, turntable yaw and peak |u| (MODEL) on the left; the crown ribbon runs along the header and down the gear console's jamb.
- Rev limiter in the form: the 11 rake-nozzle tips are the stage lights; only they strobe on the limiter; the smoke never reacts to rpm.
- Glance reads: gear 18.2:1, speed 13.6:1, smoke 3.0:1 (cruise) and 3.4:1 (drift), ribbon 5.7:1, shift ribbon head 8.8:1, shift nozzles 6.1:1.
P1 posted (`D:\FH6\dashes\aero_smoke_tunnel\POSTS.md`); R0 request `D:\FH6\orchestrators\reviewers\requests\20261216-0903_AeroSmokeTunnel_board_r2_R0.md`; Penpot page import queued on the penpot lane.

### 2026-12-22 · Board r2: HOLD, narrow; the smoke's own code
Lead · Design's R0 on board r2 (07:40 UTC, `D:\FH6\dashes\aero_smoke_tunnel\boards\r2_review_orch-reviewers\FINDINGS.md`): the tube round to the gear is the rev limiter's form, yes. To change: smoke as 3 to 4 px threads that widen to 10 to 14 px and roll up in a slide; the strobe as the tube's last piece, one lamp, with the eleven tips dark; a real clay car of about 240 px with no outline; PEAK, FLOW · MODEL and TURNTABLE out; the brand's real logo; larger print; the frame 36 px up. The fan at the nose goes too ("amber belongs to the shift"). Plates for the car, the nozzles and the frame may start before r3 passes.
- `flow.rs` holds the smoke: parcels on the exact stream of RESEARCH.md §4.1 and §4.4, and a guided vortex street in a slide (MODEL, §4.5). 13 tests: every value of §4.2, the outline as a streamline with wake and turn, the same picture at every frame rate, no smoke inside the car for 1,500 frames of wild input, still at rest. Timed on the busy PC: 13 µs a frame straight on, 30 to 45 µs in a slide.
- The generators of board r3 and the first Blender scenes are written; no render has finished yet.
- The recipe is in Rust: `layout.rs`, `car.rs`, `solid.rs`, `scene.rs`, 10 tests, compared vertex by vertex with the scratch scene. A quick CPU view of the queued scenes found the compact car cut off at the nose and tail before it cost a graphics slot; fixed.
- Reference photos R12 to R15 (clay model, tunnel smoke, fittings, milled aluminium) are named in RESEARCH.md, with the reuse gate's answers.

### 2026-12-22 · Look test 1 and what it changed
Blender rendered the first plates of both layouts (`D:\FH6\dashes\aero_smoke_tunnel\renders\2026-12-22_look\out\`, posted as P4 at 10:57 UTC). Judged by this thread at 1:1: the car lit too flat, the nuts in one tone, the glass speckled like a black hose, the plug a noisy blob, the clamps like tape, the recess grey, a step in the frame's top line. The pass with only the smoke's light was clean.
- The light is now two long soft panels, a small key, a faint sky and two thin cool strips. The surfaces behind the live parts are pure black, the plug is a dark dome, the clamps have rounded edges, and the car stands on a dark spun disc.
- The clay's colour comes from Porsche's own two photos (R12), and the car keeps its own brightness limits as a recreated part (Lead · Design's ruling A). The strobe has its own picture.
- Ruling B (every dash has a ComfyUI asset): a wind tunnel's ceiling seen from below, which the car's glass mirrors. The recipe works out the mirrored ray itself, so Blender's shared library stays as it is. No ComfyUI picture has been made yet; the preview used drawn rows of lamps.
- The scene was tuned with a small CPU path tracer that reads the recipe's own parts, because the graphics line was 35 jobs deep. By that preview the hardware stays inside its caps (p95 0.18 of 0.20, highlights 0.35) at the resting light. Blender has not confirmed it.
- Paused at 11:35 UTC on Lead · Efficiency's request (usage reset at 13:00 UTC); the waiting graphics job was taken out of the line.
