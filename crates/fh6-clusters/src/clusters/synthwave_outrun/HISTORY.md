# SynthwaveOutrun: history

Append-only, dated, oldest first. The dash's thread adds an entry at every milestone (board version, render version, review, panel, merge, TJX's words). Nobody rewrites an entry.

## Log

### 2026-11-22 · Scaffold module
Commit `33dcc78a` ("Phase 7 setup WIP: catalog, 48 scaffolds, registry, review harness ..."): the module was scaffolded with the shared under-construction frame.

### 2026-11-28 · Code re-cut
Commit `2d1f114a` ("Code re-cut: 72 dashes in 9 categories, 24 new scaffold modules"): the dash sits in the Retro category, catalog row 20, build #39, family Sci-Fi, cockpit and hood, target `concept`; recipe registered empty.

### 2026-11-28 · Retro wish
TJX, 10:53, on the `SkylineR34Mfd` research: "Yes these old school ones that look realistic is what I'm looking for", "Retro"; 10:55: "Yes and you can change for example needle color etc" ([CATALOG.md](../../../../../program/phases/07-cluster-factory/CATALOG.md), "Retro wish"). The wish binds this dash as one of the category's two concept dashes.

### 2026-11-28 · Pre-build: no kit
`kits.rs` on the pre-build branch (PR #18) lists this dash among those with nothing layout-independent to make; PREBUILD.md says its "chrome bevel follows its font atlas".

### 2026-11-28 · Pre-research
Commit `482aa871` ("Pre-research: GtrNismoMfd, SapphireMystery, ArNavWayfinder, NeuralCyberSynapse, SynthwaveOutrun, Gt7ModularTripod") by the thread "Research the upcoming dashes ahead": `RESEARCH.md` names Out Run (1986) on its raster arcade monitor as the benchmark and Toyota's Electro Multivision as the period hardware, proposes a raster CRT dialect apart from `RetroCyber`'s VFD, checks the maths row, adds a κ clamp of 0.035 per metre, and lists five `LIBRARY GAP` lines. Drive references folder with `SOURCES.md` (URLs only).

### 2026-11-28 · Catalog sweep
Commit `f21404ad` added the "Checked by pre-research" line to the brief and to `spec.md`.

### 2026-11-28 · Library done
The coordinator relayed "LIBRARY DONE" at 12:42 UTC ([CLUSTER_PROMPT.md](../../../../../program/phases/07-cluster-factory/CLUSTER_PROMPT.md)).

### 2026-12-01 · Quality audit
`D:\FH6\audit\2026-12-01\findings.md` has no section for this dash; its section on `RetroCyber`, the family's pattern-setter, finds it over the 0.5 ms GPU limit. No thread, branch, pull request, board, render or TJX verdict exists for this dash on this date.

### 2026-12-01 · These four files written
By the thread "Dash docs + FH6 drive": `AGENTS.md`, `SKILLS.md`, `HISTORY.md` and `TASK.md`. Local work on the PC: none found, nothing local to copy. `D:\FH6\dashes\synthwave_outrun\` holds `research\` (copies of `RESEARCH.md`, `README.md`, `spec.md`), `renders\goldens-main\` (copies of the eight scaffold goldens on `main`, cockpit and hood), empty `boards\` and `masters\`, and a copy of these four files.

### 2026-12-01 · Google Drive masters folder checked and copied to the FH6 drive
The Google Drive desktop app was mounted later the same day (TJX, 2026-12-01, in the thread "Dash docs + FH6 drive": "open google drive if needed", "for copy"). That thread began copying the Drive folder `FH6 WheelDash v2 - 4K Masters\synthwave_outrun\` to the FH6 drive at 16:25 UTC: its `references\` folder to `D:\FH6\dashes\synthwave_outrun\research\references\`, and everything else to `D:\FH6\dashes\synthwave_outrun\masters\google-drive\`. On Drive the folder held: `references`. Each file is checked by SHA-256, and no source is moved or deleted; the result is in `D:\FH6\INDEX.md` and `D:\FH6\shared\copy-manifest-drive-*.tsv`. This entry replaces the "Drive not mounted" and "unverified" notes about Google Drive in this dash's four files: look in those two `D:` folders before treating a Drive master or reference photo as missing.

### 2026-12-16 · Build chat started, scaffold replaced
orch-retro started the one build chat for this dash (TJX, 2026-12-16: "turn all clusters into there own chat in this seession"; the park lifted at 07:47 UTC, "thats fine we might aswell spank alot out"). The branch `claude/dash-synthwave-outrun-0958a3` is cut from `claude/orch-retro-7267b8` (board R3 and the assets: `crt_mask.png`, `crt_bezel_l160.png`, `crt_bezel_l110.png`, `crt_glass.png`) and merged `origin/main` at 26116fed for the shared rev-limiter signals. `mod.rs` now draws the dash from board R3 and `scene.rs` holds its maths, rev staging, elevation trail and the six Retro options; the rev limiter is the sun's slats and the Out Run crown on `Signals::shift_rpm`, `limiter_rpm` and `on_limiter`. Release hysteresis is the tokens' 120 rpm (the rev-limiter law), not the brief's 75.

### 2026-12-22 · R4f submitted to Lead Design
The first pass in r4_codex preserved the branch work in ecaa047c. The picture size and the sunset colour were cleared in 31 and 54. The fresh read of the earlier study gave 8/8 for speed and gear and identified a tube. It also caught the dark limiter looking like the shift, the horizon crossing the speed and soft corner type. R4f separates the shift with its last three slats, darkens the horizon behind the speed and raises the live values above their labels. In boards/r4_codex see proof4f/changes.png and the luminance sheets. All 30 exports match the submitted drawings. In 40 settings all 240 zone readings passed. Request 165 is for R0. No approval of the look or the motion is implied.

### 2026-12-22 · Scan geometry under test
The dashboard still draws the earlier layout. While R4f is in review, scene::raster checks all 14 slats in each aperture. The two scan weights sum to one and keep the centroid of a moving line in 8,193 positions. The warm-white cut cannot reach either red tip.

### 2026-12-22 · The phosphor and moulding recipe
8f8a041c passed the GitHub checks (run 51161083091). The new material study uses settled phosphor powder and moulded ABS. A pair of 12 × 12 multipliers staggers neighbouring six-pixel triads by three pixels. Integrating both neighbouring scans at the pixel centres gives 0.960 of peak on a bright line and 0.450 on a dim one. The printed mask proof compares that model with the raster. The old R3 render path stays in place while R4f is being reviewed.

### 2026-12-22 · Correct the mask export
The linear model was right, but the 8a8d148b PNGs read back at 0.910 and 0.178. The encoder writes the sRGB tag and leaves the samples unchanged. Encode the model once and check it after PNG decoding, including each colour channel. This is a material study before the live render. The submitted board is unchanged.

### 2026-12-22 · The two masks and the tube

GitHub 51165876267 built the corrected exporter at 60564120. Linear light after sRGB read-back was 0.95963 and 0.44920. The first test caught the earlier unencoded samples. Both 12 px patterns repeat 96 times exactly, with equal primary area. The tube now uses a sphere of radius 3092 px and a separate backing. Its sag across 1400 × 520 is 80.28 px at each side and 10.95 px at the top. The three returns follow the dimensions in the board submission. The housing on the hood has a shallower top section to fit the 8 px margin. Proof of the actual reflection and exposure is due after the material checks.

### 2026-12-22 · R4g, second R0 submission at 21:31 UTC

Lead Design held R4f in 196 and cleared a cockpit trial with 20 px of front face. The six changes are in the 32 R4g boards on page 07. The measured peak before shift is 0.49509 and at idle 0.19416. Across the sun and horizon the increase at shift is 2.009 for the cockpit, 1.939 for the hood. The top cap alone flashes. The gear is identical in all three lit states. The hood now has a rolled face, a 16 px bow and the same reflection treatment. The slat ends follow the order of the cells on reference 19, including red before shift. See RL21. The cabin light remains to be judged against the film after Blender.

The 32 exports were pixel exact. The six glance zones passed on 40 states and 21 more readings. The latter kept all eight frames per view and varied every number, as three leading zeros made compact look too bright on the static check. Results and pictures are in boards/r4_codex/proof4g/request.md. Sent through message 208. Code d081cebe adds the three groups of reflected light to the trial with eight local tests green.

### 2026-12-22 · R4g cockpit and hood pass, R4i compact submitted at 23:02 UTC

Message 217 approved the full views at 21:42. The warning became two 38 × 10 warm white bars, separated by 4 px, with no reflected copy. The grid gives one return per crossing. The R4i study measures 1,192 crossings in 24 drawings and a maximum gap of 0.019 px. Compact needs another 16 px of space between the warning and the disc. At 526 px the warning reads 5.7 against its surroundings and 6.233 between lit and dark at the same pixels.

R4h exposed a weak cruise signal. R4i gives the seven white tips two scan lines in the cockpit and compact. The disc, lit area and tips meet the graphic threshold at all six tested compact widths. The original pearl replaced the earlier lettering. Cockpit and compact both passed the coverage check on the dimmed cars. The cabinet still needs a moving highlight, shadow and the depth of the film.

The 32 Penpot exports match their sources exactly. The five sets of eight states passed 240 glance checks. The first supplementary sweep reused old counter text. The corrected sweep4iB verifies each new distance and lap and passed 126 more checks. Across all fifteen readings per view the static p95 values are 0.021, 0.025 and 0.125. See boards/r4_codex/proof4i/request.md. Sent in 259 and acknowledged in 263. Message 258 moved the pearl gain to 0.60. The earlier boards keep their original record.

### 2026-12-22 · R4i compact passed at 23:12 UTC and the material trials began

Lead Design approved the last layout and both earlier corrections in message 276. The pearl gain is 0.60. The steady compact limiter line is now 14 px thick with ten clear pixels below it. Full and 90 percent drive were too bright for the 526 px shift comparison. At the accepted 0.85 the dark-cap reading is 2.66 times the shift at the same spot. The 8 px lines stay in both full layouts.

The 4096 px P22 and ABS masters were generated with d081cebe. The seam tests in masters/r4f report comparable differences at and away from the joins. The ABS source has large shapes in isolation. Check its scale on the actual lip and reduce the tile span if the front looks like pebbles. The case needs its own film comparison before production.

### 2026-12-23 · R4L housing pairs and fixed type

A full-width unit below the speed and the compact counter labels lost contrast in tests at 0.195. Trials also covered wider strokes, 0.25 and 0.30. Message 360 keeps the original board levels and the shared Face light multiplier. The headless kit recorded identical live values at Real, Dim and Dark. The R4L drawings switch only the outside housing. Forty pictures retained all 240 readout rectangles. Six Penpot exports with three layers each matched the source RGB values exactly. The archive under masters/design was read back against 887 file hashes. The road test checks 33 rays at 71 bends in two windows, including crossings that return to the picture. No mounted review or production approval yet.

### 2026-12-23 · R4M to R4P, light on the tube

The drafted glass seat in lens4M follows the aperture on both housing settings. R4N checks the last slat at a fixed 133 mph in fifth. Cockpit, hood, compact and the narrow GT-R fit changed 34,080, 23,840, 53,360 and 9,040 pixels respectively, all above 4,000. All 96 readout checks passed. Message 406 sets the pearl drive to 0.47 once. Message 440 puts it on LogoPrint when the shared change lands.

R4O compares the old speed to the approved Saira 800, with the same Saira Condensed 800 gear in both. Use type420/weight-1x.png with the next design request. The ink spacing proof covered 0 to 999 and both units in all three layouts. The smallest measured clearances were 15.18 px to the speed break before the dark key and 19.41 px to a unit. Apply the shared reader only after PR 277 is on main.

R4P follows a two-pixel shift streak for 175 ms, clipped before the speed. The steady limiter suppresses it. The parked raster now dims independently of the opaque field and live readings. Sixty local dash tests and Clippy passed before the shared reader change. These light commands stay under test until the hardware passes.

### 2026-12-23 · Cabinet and closed seats

The stock Blender job completed all ten tests of the first glass and wall on d081cebe. None met the film bar. The softest glass softened the rectangle, but the inner wall remained almost black. Inspect the new studio lights before choosing a finish.

The R4 recipe uses three keys on every full and rim-only assembly. The curved deposit and glass now follow four measured boundaries. All 512 sampled points land on the seal in every view. Light from the dome, sides and foot stays separate. The two computed masks keep equal primary area. Twelve recipe tests and Clippy passed. Current runtime assets still belong to the earlier build.

## Terrain and fixed lettering, 23 December 2026

CI 51226550329 exposed a stale trip holding the skyline in place and the current speed unit bypassing Face light. Separate the 5 m samples from the trip display and use the same fixed print function on both generations. The test drives two roads with identical packet distance through the smoother. The hill changes the recorded picture in each view. The device checks also distinguish all three print levels from the same live speed. The earlier amber unit keeps its colour in Real.

## 23 December 2026, road timing and horizon light

The new tube draws cross lines at regular distances. At speed the time between frames decides how much detail can move before the line looks as if it is travelling backwards. At 60 m/s, alternating 33.3 and 16.7 ms frames produced a 20 Hz contrast change. Keep the longest recent interval for 0.10 s and ease it back down. Travel still uses the actual interval. A snap resets the history. This is covered in the R4 tests before the tube is mounted.

The lamp study on a032a072 gives one return at each horizon end. The grid stays out of the static lamp pass. The 18 maps leave the aperture clear. The three bare seats have very little surface left to catch the light. Keep the original 16-bit returns for the final comparison.

## 23 December 2026, 07:42 UTC

Production run 51270332959 at 65ea84d4 provided the six full-size tubes. Eighteen plates, 594 motion samples, all 18 unexposed lamp conversions and the 24 housing and warning studies cleared their initial checks. See masters/v42/full171. In profiles200 the narrower seat and the outer satin edge stayed even on some views. The hood roll gave 6.81 and 6.30 on two keys.

Merged the shared release into this branch at c1d50db8. After the s201 and s203 light studies, the s208 series at 320 samples gave at least 7.24 on every seat and rolled edge. The unchanged aperture carries a single studio reflection through 594 blends. Evidence is in masters/v42/trial219, with the unlit comparison in lip.png and 20 tests plus Clippy in test.log and clippy.log. Regenerate the production daylight and lamp sets before independent review.

## 23 December 2026, 08:22 UTC

Run 51278616314 on d660d3ec supplied the release build. The six 320-sample sets passed 18 individual daylight checks with 0.315 peak and 0.033 at p95. The lowest edge ratio was 7.24 on the hood. The reflected window stayed single over 594 measurements. The isolated 32 × 32 patch around the strongest hood highlight still reached 0.305 at p95. A further adjustment keeps the same exposure and starts the shoulder at 0.12. Recheck it on the new files. See `masters/v42/full228/highlights.log` and `curve252.log`.

A review of the lit drawing showed the ends of grid reflections lying on the rolled lip. Replaced the rectangular approximation with the actual mould boundary on all six versions. The 596 origins stayed fixed. End error measured under 0.005 px on the rounded contact coordinates. Beyond a one-pixel guard, the 12 drawings went from 3,644 stray pixels to zero. See `masters/v42/full228/returns.png` and `crossings.json`. The first four holds reused the same gear and speed. The 15-state test of the same drawing with the seven prescribed varying readings brought every overall stationary p95 under 0.20. The six groups and the individual warnings are in `static247.txt` and `wall/checks`. The work remains separate from the live dash.

### 2026-12-23 · Inner ABS reflection

The exposure-only change at 6a26dfe4 reduced the peak of the three daylight keys but compressed the bright return. The preflight flagged all three cockpit keys and compact key 2 in `masters/v42/full256/plate.log`. In `trial260`, taking out the key reduced the cockpit peak from 0.251 to 0.064. Changing the lip in trial259 barely moved it. Reducing the lamp power broke the outer-edge ratio in trial263. Three full-width finishes in trial266 kept the original key and tested the material instead. The gloss setting kept the narrowest edge at 7.48 in the 48-sample study. The recipe sets the smooth wall to specular level 0.22. Its roughness stays at 0.17. The light-pass test confirms the neutral conversion and identical surface parameters. See `trial268/test.log` and `trial268/clippy.log`. Recheck every 320-sample key and all emitter maps before filing.

### 2026-12-23 · Compact corner reflections

The full273 run at a9b6f103 stopped on small_k2. The long faces were at the left, top and bottom edges of the compact mould. Original and partial files are separate in before269 and before289. Trial288 moved the shortened strips. Its arc arrangement gave 6.02 to 1 on the outer rim and was rejected. Trial290 compared six more arrangements. Trial291 measured the two strongest at 320 samples over all three illumination directions. Its wide setting held 10.19 to 1 or better on each edge and 2 percent even area on each trial key. The other setting reached 11 percent on its second light. See trial291/small/trial.log, eval.txt and beam.png. Test the compact and wide studios for independent angles with an unchanged key swing. The study does not substitute for the final asset checks.

### 23 December 2026 · All six cases in one review

At 2947587c the wide and hood masters stayed the same. Both compact cuts finished after four strip lights moved. The 23 focused tests and Clippy passed locally. Production ended at 09:24 UTC. See masters/v42/full294/all.log, profiles200.log and PLATE-REVIEW-20261223.md. The 38 new pictures went to hardware review at 09:39 UTC in message 738. The assembly checks use the board graphics over these plates. The 5K diagnostic, the old goldens and live motion are separate.

### 28 December 2026 · Restart of the R4 test drawing

After off and on at 8,500 rpm the cockpit sun emitted one drawing command against 85 when settled. The scheduled rise hid all the live slats. The test drawing now restores the lit rows from the second slat onward. The review driver checks both full views through 49 steps at 60 Hz, with separate idle, shift and limiter controls. A gap of 90 ms with racing still on leaves the sun unchanged. The host can skip off packets, so this test alone cannot establish what a driver saw. R3, the hardware and the reference pictures remain unchanged.
