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
