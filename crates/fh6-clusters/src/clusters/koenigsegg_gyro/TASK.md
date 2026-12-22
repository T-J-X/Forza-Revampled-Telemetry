# KoenigseggGyro: task

The dash's thread keeps this file current; each item has a "Done:" line that is yes or no.

## State on 2026-12-22

- Branch `claude/dash-koenigsegg_gyro`, draft PR #147. Board v5 final, full and compact, has its R0 (Lead · Design, 06:51 and 08:26 UTC); `README.md` lists the Penpot boards.
- Plates: the hub-v1 set of 2026-12-16 is withdrawn (it did not match the car). Set v2 (`frame`, `ring`, `meter`, `pendulum`) is in the recipe and waits for its look test, Tools · Asset check and Lead · Design's stage 4. Its carbon tile is made again once the seam pass of `texture::restyle_texture` is mended.
- Code: `motion.rs` (all movement), `geom.rs` (both layouts' geometry) and `screen.rs` (everything on the glass, full and compact) stand and are tested. `hardware.rs` still draws board v3's metal; it is replaced whole after stage 4. `draw_compact` waits for the host's flag (`layout.compact`, PR 130).
- Shared: the driver's Face light setting came from this chat and is on `main` since 81325db3 (PR 180).
- `HANDOVER.md` is drafted: what the code and the boards prove is answered, the rest says open.
- **Next step (12:35 UTC):** look test 5 stands in the graphics card's line (one Blender launch, one picture per light: the frame in black chrome and in real chrome, ring, G-meter, pendulum). Look test 4 showed what was wrong: at a roughness of 0.10 the metal smears the window's reflection, so the flank never gets ref_03's pointed start. The recipe now has mirrors (0.05 to 0.09), a window built from twelve slats, the G-meter's rim measured off ref_02 at five times its size, a needle as thin as the car's and a flat bar with dark ends. Then, in order:
  1. Sheet per sprite beside the photo, pick the mix (`LEVELS` in the recipe holds the first guess).
  2. Send Lead · Design the frame in both finishes beside ref_03 (open question 118).
  3. Move the shapes, the split light rows and the levels into the recipe; merge `main` once PR 194 is on it, delete the carbon tile's `.fp`, build the tile and the masters as two short jobs.
  4. Tools · Asset check, stage 4, then the hardware part of the code.

## State on 2026-12-16

- GO from Orchestrator · Hypercar; branch `claude/dash-koenigsegg_gyro`, draft PR #147. Plates in (`assets/clusters/koenigsegg_gyro/`), board v3 R0 PASS. Module written; build, board v4 for the corner changes, renders, goldens, gates, handover and closing review remain. GPU work is local only (the cloud lane is closed).

## Earlier state, 2026-12-01

- Status on `main`: ☐ not started. `mod.rs` draws the shared scaffold (`Scaffold::new`).
- Research: `RESEARCH.md` written by pre-research on 2026-11-28 (Jesko SmartCluster inventory); not yet checked by a dash thread.
- Assets: the pre-build kit (`carbon_twill_12`, `brushed_titanium`, `instrument_ring_540`) exists. Board and code: none. Goldens: four scaffold goldens only.
- No thread, no branch, no pull request.

## Audit 2026-12-01

No findings recorded for this dash (`D:\FH6\audit\2026-12-01\findings.md` has no section for it). The family pattern-setter `PorscheAnalog` has findings there and TJX's "amater hour"; read them before the board.

Design sign-off issue: not opened yet (2026-12-01)

## What is left, in order

### 1. Check and extend the research
Read `RESEARCH.md` in full and check each point against its source. Watch the Motor1 France video from 5 min 36 s: the counter-rotation timing, whether the corner icons turn (R13), and any start-up. Count the segment ring (R6) and read the POWER and BOOST fill (R10) on sharper frames. Capture photos 5 to 8 (Gemera, CC850, G-meter, Top Gear gallery) and fetch every photo to `D:\FH6\dashes\koenigsegg_gyro\research\`. Add the five-golden notes.
- Done when: `RESEARCH.md` has a dated step-1 section that marks each R line confirmed or corrected, and the photos are on the FH6 drive.
- Done: yes, `RESEARCH.md` section 11

### 2. Reuse gate
Run `kit-and-prebuild-reuse-gate` `KPR1`–`KPR5` and write the inventory into `RESEARCH.md`: the three kit items, `chrome_matcap`, `chrome_fresnel`, `alcantara_black`, Michroma, the Koenigsegg dial logo, `needle_dial`, `bezel`, `ShiftLights`, `HeroGear`, `TabularSpeed`, `LogoZone`.
- Done when: the inventory has a yes or no per KPR line.
- Done: yes, `RESEARCH.md` section 12 (2026-12-22, after the board)

### 3. Penpot board
Take a Penpot copy and draw page `07 · KoenigseggGyro`: 3840×2160 board, cockpit envelope 1440×560 from (1200, 1515), four states, and a steering-turned state. Decide on the board: the frame shape (480 × 288 real rectangle, or a round frame holding a polished 5:3 window), the rotation range (±522° real mapping with a 'fixed frame' toggle, or a clamp), the pendulum G-meter in place of the horizon, the shift strip (the indicator arrows), the square digit face and the colour roles (lime to `accent`). Show the level zone: segment ring, lime arcs, gear at 12, rpm band, POWER and BOOST arcs, speed stack, four corner gauges with their replacements. Check `1000+ HP` and a square emblem (`AHP11`). Write IDs into `README.md`, export to `D:\FH6\dashes\koenigsegg_gyro\boards\`, write the zone table in `mod.rs`.
- Done when: the page holds the four states, IDs are in `README.md`, exports are on the FH6 drive.
- Done: yes, board v5 final, 15 boards, R0 PASS 2026-12-22

### 4. ComfyUI asset
Make one bespoke texture the hardware wears (for example the Alcantara rim band, if the board draws it), 4096² seamless, raw-material prompt, through `--lane cloud`; vet at 1:1 (`KPR8`, `KPR9`).
- Done when: the master is in `masters\` and its row is in `assets/clusters/koenigsegg_gyro/ASSETS.md`.
- Done: no

### 5. Blender assets
Through the hero library: the polished 5:3 bezel (or the round frame), the lacquered G-meter face, the glossy cover-glass reflection map and the engraved-line strip (plain line or the custom name, never copied brand lettering).
- Done when: each is rendered at 4K, used in the build, and has an `ASSETS.md` row.
- Done: no

### 6. First build and direction check
Replace the scaffold: the Blender hardware at full strength, the turning frame and the level zone roughed in. Render with `preview-export --cluster KoenigseggGyro`, post the first-build update, then run the DC review once with real-vs-render sheets against photos 1 to 3.
- Done when: `DIRECTION CHECK KoenigseggGyro` is posted with its decision and the findings are in the handover.
- Done: no

### 7. Build and tests
Finish the `Cluster`: steer from the raw telemetry on a critically damped spring with a 720°/s slew cap, the counter-rotation from the same state, segments with 60 rpm hysteresis, power against the session peak, boost in bar (hidden for NA cars and EVs), D for single-speed EVs, the pendulum with the derived roll term until check C. Tests assert the RESEARCH.md §4 values.
- Done when: `cargo test -p fh6-clusters koenigsegg_gyro` passes with those tests.
- Done: no

### 8. Verify
Goldens on lavapipe in WSL, passing twice without a rewrite; `dash_gates` with the matrix row updated (`steer`, `g_lat`, `power`, `boost` added if read); GPU under 0.5 ms in the sequence p99 and parked state; live bench within 0.3 ms of the scaffold; `static`, `flash`, `motion`, `cvd`, the 3× macro and the sibling sheet.
- Done when: each result is in the handover with its real output.
- Done: no

### 9. Product page and handover
`preview-export` writes `mockups/KoenigseggGyro/index.html`. Write `HANDOVER.md` with every departure from the Jesko and its reason, and the roll status.
- Done when: both exist.
- Done: no

### 10. Closing review, panel, merge
Walk the closing checklist, run the six-lead panel and its checker once, fix or report each confirmed finding, then merge by AGENTS.md rule 16 and post `MERGED KoenigseggGyro · <sha>`.
- Done when: the Done rule of CATALOG.md holds on `origin/main`.
- Done: no

## Review loop (2026-12-09)

One chat per dash from research onwards. When any review is not happy (a no at the step-1, 2, 4 or 6 gate, a confirmed panel finding, an Asset check BACK that changes the design, or TJX's no in Forza), the fix starts on the Penpot board, never in code (TJX, 2026-12-09: "always going back to the penpot board if the review is not happy and tweaking things etc"). Only a fix with no visible change (perf, allocation, tests, unsafe, lint) goes straight to code. The full pipeline and loop are in `CLUSTER_PROMPT.md`, "The dash pipeline and the review loop".
