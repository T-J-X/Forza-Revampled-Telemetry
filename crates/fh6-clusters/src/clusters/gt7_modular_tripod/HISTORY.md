# Gt7ModularTripod: history

Append-only, dated, oldest first. The dash's thread adds an entry at every milestone (board version, render version, review, panel, merge, TJX's words). Nobody rewrites an entry.

## Log

### 2026-11-22 · Scaffold module
Commit `33dcc78a` ("Phase 7 setup WIP: catalog, 48 scaffolds, registry, review harness ..."): the module was scaffolded with the shared under-construction frame.

### 2026-11-23 · TJX's override
The brief records TJX's override of this date: build the real GT7 in-car multi-function meter, not the capsule and prism concept; the local reference `mockups/references/gt7_multifunction_meter.webp` is never committed ([CATALOG.md](../../../../../program/phases/07-cluster-factory/CATALOG.md), the brief).

### 2026-11-28 · Code re-cut
Commit `2d1f114a` ("Code re-cut: 72 dashes in 9 categories, 24 new scaffold modules"): the dash sits in the Motorsport category, catalog row 14, build #40, family Race Dash, cockpit and hood, target `recreation`; recipe registered empty.

### 2026-11-28 · Pre-build: no kit
PREBUILD.md on the pre-build branch (PR #18): "Gt7ModularTripod (translucent panels, thin lines) has no hardware"; no kit was made.

### 2026-11-28 · Pre-research
Commit `482aa871` ("Pre-research: GtrNismoMfd, SapphireMystery, ArNavWayfinder, NeuralCyberSynapse, SynthwaveOutrun, Gt7ModularTripod") by the thread "Research the upcoming dashes ahead": `RESEARCH.md` measures GT7's Normal View meter from the online manual's pictures, finds the dials fill a band with no needle and the strip stays dark until the alert, maps every MFD page to telemetry the game sends, proposes a separate hood layout, and lists four `LIBRARY GAP` lines. Drive references folder with `SOURCES.md` (URLs only).

### 2026-11-28 · Catalog sweep
Commit `f21404ad` added the "Checked by pre-research" line to the brief and to `spec.md`.

### 2026-11-28 · Library done
The coordinator relayed "LIBRARY DONE" at 12:42 UTC ([CLUSTER_PROMPT.md](../../../../../program/phases/07-cluster-factory/CLUSTER_PROMPT.md)).

### 2026-12-01 · Quality audit
`D:\FH6\audit\2026-12-01\findings.md` has no section for this dash. No thread, branch, pull request, board, render or TJX verdict exists for it on this date beyond the override of 2026-11-23.

### 2026-12-01 · These four files written
By the thread "Dash docs + FH6 drive": `AGENTS.md`, `SKILLS.md`, `HISTORY.md` and `TASK.md`. Local work on the PC: none found, nothing local to copy. `D:\FH6\dashes\gt7_modular_tripod\` holds `research\` (copies of `RESEARCH.md`, `README.md`, `spec.md`), `renders\goldens-main\` (copies of the eight scaffold goldens on `main`, cockpit and hood), empty `boards\` and `masters\`, and a copy of these four files.

### 2026-12-01 · Google Drive masters folder checked and copied to the FH6 drive
The Google Drive desktop app was mounted later the same day (TJX, 2026-12-01, in the thread "Dash docs + FH6 drive": "open google drive if needed", "for copy"). That thread began copying the Drive folder `FH6 WheelDash v2 - 4K Masters\gt7_modular_tripod\` to the FH6 drive at 16:25 UTC: its `references\` folder to `D:\FH6\dashes\gt7_modular_tripod\research\references\`, and everything else to `D:\FH6\dashes\gt7_modular_tripod\masters\google-drive\`. On Drive the folder held: `references`. Each file is checked by SHA-256, and no source is moved or deleted; the result is in `D:\FH6\INDEX.md` and `D:\FH6\shared\copy-manifest-drive-*.tsv`. This entry replaces the "Drive not mounted" and "unverified" notes about Google Drive in this dash's four files: look in those two `D:` folders before treating a Drive master or reference photo as missing.

### 2026-12-08 · Board r1 and r2
By the Motorsport orchestrator's thread: page `07 · Gt7ModularTripod` in Penpot, one state, a part-for-part copy of GT7's layout. First review (Lead · Design, 2026-12-09): the layout is right, the material is not ("a flat #111112 pod, thin vector rings"), the dial numerals are over the still-light cap, no hood view.

### 2026-12-15 and 12-16 · Board r3 and r4
All four rev states in both views. r3 was held for one item: the whole strip strobed red. r4 keeps the strip steady red and strobes only its last five lenses, white-hot (34 x 25 px): R0 PASS on 2026-12-16.

### 2026-12-16 · Plates v1 and v2, and this thread
Blender plates per view with the 100 lens caps; a computed anti-glare matrix in place of the pre-built one, which failed at 1:1. v2 passed Tools · Asset check and Lead · Design's look check; both noted that the metal reads weak. This thread ("Build Gt7ModularTripod dash") was opened the same day to carry the dash to its merge; draft pull request #149.

### 2026-12-16 to 12-21 · Hold
All dashes stood still while the project was sorted. TJX lifted it on 2026-12-22: "Then get to work".

### 2026-12-22 · Board r5 and r5.1
Four changes for a real recreation, each asked of Lead · Design first: white print at GT7's own light, GT7's pictograms for the lamps, a window with the car's logo, and the display's pages (TRAIL, G-G, SLIP, POWER, BRAKE, LAP). r5 was held for weight and spacing; r5.1 passed R0 at 07:09 UTC. Two additions: engine power on the boost arc of a car without a turbo, and GT7's red share at the top of the pedal bars.

### 2026-12-22 · Plate v3, five looks
Look tests on the board's geometry: smoked glass that mirrors a pit garage (ComfyUI), rings turned with a dished track, then a ring of eight soft lights so the thin metal is lit all the way round, held against a photo of a real Lexus LFA ring. Look 5 is the recipe.

### 2026-12-22 · The code
The scaffold is gone: 13 files, 35 unit tests. The first full check on GitHub (run 51014164988) found three faults, all in the tests themselves; the second (run 51019285839) is green: lint, every test, the dash gates, the release tools. The dash follows the shared limiter hold, limiter style, Face light and keyline of the same day.

### 2026-12-22 · The compact layout
A car's own binnacle shows the dash at 0.44 to 0.9 of its size, where the full layout's gear would be too small to read. So it is laid out again in a 1200 x 540 box: GT7's pod grown out into a roof over both dials, a 180 px gear, thicker fills and bigger numerals; no pages, pedal bars, fuel or odometer. Lead · Design passed its board at 10:20 UTC, asking for the driver's name one weight heavier. The plate recipe builds its hardware with trims 1.4 times as heavy. The same pass found the recipe rounding off the tick strip's rail where the board and the look tests have it square: fixed.

### 2026-12-22 · The compact layout in code, and the lenses on their caps
`compact.rs` draws the approved board: the same dials, strip, gear box and lamps as the full layout, at the compact's own sizes, so both share one set of drawing functions. Two scales needed a rule the board's one car did not show: the speed's unit moves aside when a numeral would touch it (160 mph, 240 or 320 km/h), and the revs count in fives from 14,000 rpm. Writing it found a fault in the full layout: the lit lenses turned about their top edge and the rendered caps about their centre, up to 1 px apart at the strip's ends. Both now turn about the centre, and a test holds them to the recipe's own formula.

### 2026-12-28 · Test the earlier alert against the current dials

Design message 100 gives 30, 58 and 76 whole lenses at 7,000, 7,300 and 7,500 rpm on the 8,000 rpm example. The rig compares both alert settings for one review sequence, including the upshift during the cut. The Forge test checks both nominal radial fill offsets against the slot 2 cross-section in cockpit, hood and compact. No plate or drawing changed. The three GT7 dashboards still need their common setting. Plate v3 and its visual checks remain open.
