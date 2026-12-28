# TreadSeismograph: history

Append-only, dated, oldest first. The dash's thread adds an entry at every milestone (board version, render version, review, panel, merge, TJX's words). Nobody rewrites an entry.

## Log

### 2026-11-22 · Scaffold module
Phase 7 setup scaffolded catalog row 42 with the shared under-construction frame (commit `33dcc78a`).

### 2026-11-28 · Code re-cut: Apple Vision, build #63
The re-cut put TreadSeismograph in the Apple Vision category (shelf 8), ADAS & HUD family, `concept`, cockpit and hood (commit `2d1f114a`).

### 2026-11-28 · Pre-research written
The thread "Research the upcoming dashes ahead" wrote [RESEARCH.md](RESEARCH.md) (commit `d6da2e8a`, "Pre-research: TreadSeismograph, EvaBioSync, MclarenSlimDisplay, HopfFibration, BionicSpaceframe, StarSailOrigami"): benchmark the Göttingen 1906 record; the real per-wheel fields drive the traces and the quarter-car model becomes the `MODEL` fallback and test oracle; puddle is a flag; slip angle is normalised; four LIBRARY GAP lines.

### 2026-11-28 · Corrections swept into the brief
Commit `f21404ad` added the "Checked by pre-research" line to the brief and `spec.md`.

### 2026-12-01 · These four files written
The thread "Dash docs + FH6 drive" wrote `AGENTS.md`, `SKILLS.md`, `HISTORY.md` and `TASK.md` (TJX, 2026-12-01, recorded in that thread: "im saying make a thread for skills.md, agents.md history.md task.md for each dash with all research and assets we are storing all assets and work on the external fh6 hardrie i auth this"). Nothing local to copy: no local work for this dash was found on the PC. No thread, branch, pull request, board, asset, cloud spend or TJX verdict exists for this dash yet.

### 2026-12-01 · Google Drive masters folder checked and copied to the FH6 drive
The Google Drive desktop app was mounted later the same day (TJX, 2026-12-01, in the thread "Dash docs + FH6 drive": "open google drive if needed", "for copy"). That thread began copying the Drive folder `FH6 WheelDash v2 - 4K Masters\tread_seismograph\` to the FH6 drive at 16:25 UTC: its `references\` folder to `D:\FH6\dashes\tread_seismograph\research\references\`, and everything else to `D:\FH6\dashes\tread_seismograph\masters\google-drive\`. On Drive the folder held: `references`. Each file is checked by SHA-256, and no source is moved or deleted; the result is in `D:\FH6\INDEX.md` and `D:\FH6\shared\copy-manifest-drive-*.tsv`. This entry replaces the "Drive not mounted" and "unverified" notes about Google Drive in this dash's four files: look in those two `D:` folders before treating a Drive master or reference photo as missing.

### 2026-12-01 to 2026-12-08 · Research section 11 and board R1 (orch-apple-vision)
The Apple Vision orchestrator wrote RESEARCH.md section 11 (facts checked, telemetry, reference photos, five-golden inspection, reuse gate, geometry) and drew board R1 on `07 · TreadSeismograph`, cockpit and hood. Lead · Design (then orch-reviewers) reviewed R1 on 2026-12-09: not a pass (1 px wireframe ribbons, the puddle glass not drawn, the rpm stylus against its unit label, the static shift tick 0.327 and the ribbon apex 0.35 over the 0.20 cap); findings in `D:\FH6\dashes\tread_seismograph\boards\R1_review_orch-reviewers\FINDINGS.md`.

### 2026-12-16 · Build chat opened; board R2
The dash's own build chat opened (TJX, 2026-12-16, one chat per dash; usage order lifted at 07:47 UTC). Board R2 answers the R1 findings and the rev-limiter spec section 7 ("Drop the bar row. Mark shift_rpm on the scale, and let the stylus head lock and glow there"): the ten pods are gone; the rpm stylus rides a rail to a stop at the live limiter beside the gear, locks violet on the shift notch, and only the stop's lens strobes at the limiter. The records are smoked-paper strips leaving steel drums, with a steel pen bridge as the chassis footprint; the puddle is a water lens. Static print 0.181, apex 0.058. P1 posted; R0 requested from Lead · Design.

### 2026-12-16 · Board R2.1: R0 PASS, Penpot import
Lead · Design held R2 at 09:09 on one item (the stop lens strobed 27x52 px because its glow pulsed with it) and passed R2.1 at 09:13: the lens alone strobes, 8x34 px (hood 8x26), 0 red pixels, and the limiter-off frame differs from the shift frame by 54.8k px. Stage 4 will check the paper's cut edge, notches and grain at 1:1, turned-steel drums with a knee highlight, and pens readable at 1:1. Carried to code: a flash audit over at least 21 frames, and RL17. The 16 boards are in Penpot; their ids are in [README.md](README.md).

### 2026-12-16 · Plate rounds 1 and 2
Round 1 (seeds 630101 and 630102, sprite atlas of 7 parts x 3 keys) was rejected at 1:1: the soot showed smoke clouds and upscaler hatching, the drum paper was too grey and the lenses were opaque. Round 2 (commit `eeb11cef`: uniform soot prompt, seeds 630103 and 630104, clear lenses over a piano-black well) was built and tested but never rendered: the 3070 slot came up before the build had finished, and the hold of that day began.

### 2026-12-22 · Restart under the film bar; plate round 3
The restart page of 2026-12-22 raised the hardware bar to TJX's Bugatti film renders (`film-grade-hardware`, FG1 to FG12). Round 1's sprites fail it at FG2, FG4, FG6 and FG7: flat grey cards with one finish and one bevel. Round 3 starts again from the real recorders (references 02, 04, 05, 06 and 07) as one lit assembly in the board's own perspective: spoked drums with black flanges and a straw-tempered axle, machined uprights, a ground rod, and pen carriages that slide on it with a rigid arm. The board's fixed carriage would need a pen that stretches from 26 to 48 px over the 40 px clip; no real pen does that, and the Kipp & Zonen recorder (reference 07) runs its pen straight across under a 0 to 100 scale. Look-dev posted as P4 at 07:02 UTC; Lead · Design asked at 07:05 whether the drawn hardware may take this form (request `20261222-0705_TreadSeismograph_r3_hardware.md`).

### 2026-12-22 · Record logic written ahead of the drawing
`record.rs` (four records of 256 bins x 0.5 m: peak hold, fill between sparse packets, 3 s average, spin, lock, kerb, air, lift and water) and `quarter_car.rs` (the model and its fallback) with 18 tests, compiled for tests only until the plates pass. The lift is a time, not one bin: a pen needs time to rise and land, and the one-bin gap of the board cannot be seen past the first metres.

### 2026-12-22 · The movers, ahead of the drawing
`motion.rs` (12 tests, at 60, 120 and 144 Hz, for tests only until the plates pass): the stylus head with its rest over a limiter bounce, its lock on the shift notch and its run to the stop, the 1.5 s line, the two lamps, the pens' lift at a gear change, the rows' step under lateral g, and how paper and spokes blur with speed. `road.rs` writes the four wheels into a review packet from the distance still to go, so stills and the sequence show a real record.

### 2026-12-22 · Round 3 hardware: four yes (Lead · Design, 07:12 UTC)
Yes to the uprights, spoked drums and ground rod; to pen carriages that slide with the trace; to a clear glass head with its own rim, the violet inside it; and to plates in the board's own perspective (FG12 is for front-on dials). Soot and trace may take the warm hue of the real sheet at the same luminance. On the limiter the head runs on to the stop with its trace and keeps its steady glow; only the 8 x 34 px lens strobes. `motion.rs` was changed to that the same morning.

### 2026-12-22 · Round 3 recipe
The recipe renders 31 plates a view (belts, two rows in three lights, four spun wheels, twelve pens, the rail, nine stylus places, two lamps) as one lit scene in the dash's own pinhole, rolls the highlights off, measures every plate at 1:1 against the caps and packs one atlas a view with a table. The hood's front row stands 3.15 m away instead of the board's 2.89, because the modelled drums would have crossed the envelope's lower edge.

### 2026-12-22 · Light balance, the binnacle box's rail, resumable masters
The nine lights were balanced on the CPU from one render's light passes (`KNEE` 0.04, `TOP` 0.30, `RAIL_TOP` 0.195): in look-dev every plate measures p95 0.197 or less and 0.30 at most, with 83 to 100 % of it lit. The needle bars became satin aluminium, as polished they reflected black and vanished on the paper. A third view renders the larger rpm rail, stylus and stop of the binnacle box; its recorders are the cockpit's at 0.88. A master is moved into place once it is whole, so a run that the card's time limit cuts short goes on where it stopped.

### 2026-12-22 · The ground, ahead of the drawing
`ground.rs` (9 tests): the kit's `Camera25` as the board's pinhole, the shear and shifts of a sideways step, the traces as tapered pieces, smears and notches. Near the pens a trace runs through the record's bins; where a bin is lower than 3 px, it is read at rows that stand still on the screen, each the mean of the road under it, so nothing flickers or pops while the paper runs (under 1.2 px a frame at a crawl). GitHub's first run of this branch: every test green, two clippy findings, both fixed.

### 2026-12-22 · The rpm rail, ahead of the drawing
`rail.rs` (4 tests): the scale runs from 0 to the car's own limiter with the notch at its shift rpm, for limiters from 4,500 to 22,000 (RL15); numerals step by 1, 2, 5 or 10 thousand so that a digit's width stays free between any two (RL16); the stylus takes the nearest of its nine pictures; the line's 45 pieces taper and fade. On the limiter the head now stands at the stop itself, wherever the engine is cut. Only the stop's strobe reads `on_limiter`; the head, its glow and the gear go through `limiter_picture`, which becomes `Signals::limiter_held` when PR 183 is on `main`.

### 28 December 2026 · Plate coverage

A fully transparent master of the right size used to skip the static light check. The recipe now stops before packing that key and names the file. At 4× the test rejects zero and eight opaque texels out of sixteen and measures nine. The 68 studio keys and eight spun flanges use this check. The six additive lamp passes keep their own light. The R3 hardware decision stands. Paper and plate review remain open.

Blender 5.3 on the cloud CPU rendered the front left cockpit pen at 280 × 319. Its top edge landed one pixel short in Blender’s bottom-up coordinates. The recipe now supplies borders checked at master resolution. The regression covers every layout and every job, including origins. The plate rectangles, materials, camera and lights are unchanged.
