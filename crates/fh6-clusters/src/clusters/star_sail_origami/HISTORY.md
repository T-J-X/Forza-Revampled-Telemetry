# StarSailOrigami: history

Append-only, dated, oldest first. The dash's thread adds an entry at every milestone (board version, render version, review, panel, merge, TJX's words). Nobody rewrites an entry.

## Log

### 2026-11-22 · Phase 7 setup
Commit `33dcc78a` ("Phase 7 setup WIP: catalog, 48 scaffolds, registry, review harness, per-cluster tooling, shared helpers in progress") is in the path history of this dash's files on `main`.

### 2026-11-28 · Code re-cut: scaffold module, new category
Commit `2d1f114a` ("Code re-cut: 72 dashes in 9 categories, 24 new scaffold modules"). The category review of that day moved StarSailOrigami to Apple Vision (CATALOG.md, "How this catalog was made"); its family stays Sci-Fi. The module holds the shared scaffold `mod.rs`, `spec.md` and `README.md`; the recipe `tools/asset-forge/src/recipes/star_sail_origami.rs` is an empty stub. Eight scaffold goldens (cockpit and hood, `_01` to `_04`) exist on `main` (the commit that wrote them is not recorded here).

### 2026-11-28 · Pre-build kit
Commits `f8f65dde` ("prebuild: batch 2 outputs (manifests, READMEs, 1:1 sprites) for 29 dashes"), `e59abb14` ("prebuild: batch 3 outputs (Blender fixes, computed surfaces, AMG MBUX kits)") and `ecc75e5e` ("prebuild: batch 3b re-render (swatch exposure, lit LEDs)"), now in `main`'s history; `RESEARCH.md` read the kit on the pre-build branch `claude/project-thread-ib67x9` (PR #18), and `77339b13` ("Merge remote-tracking branch 'origin/main' into claude/project-thread-ib67x9") is also in the path history. Kit: the Blender swatch `brushed_film_hairline`; `assets/clusters/star_sail_origami/prebuild/` holds `README.md`, `manifest.json` and `sheet.png`, with three rows in `assets/ASSETS.md`.

### 2026-11-28 · Pre-research written
Commit `d6da2e8a` ("Pre-research: TreadSeismograph, EvaBioSync, MclarenSlimDisplay, HopfFibration, BionicSpaceframe, StarSailOrigami"), by the thread "Research the upcoming dashes ahead". `RESEARCH.md` names SFU's 2D Array as the benchmark, corrects the IKAROS reference, inverts the fold angle so the span stays linear, computes the facet shading and the glint, and finds the light-azimuth sign mismatch (told to the coordinator). Two LIBRARY GAP lines (film crinkle height map, aluminium Fresnel table).

### 2026-11-28 · Light azimuth fixed in the docs
Commit `4443b989` ("Docs: shift rpm is Signals.shift_rpm, the light azimuth is -135 degrees (pre-research fixes)") is on `main` (it is in ArcLadderCascade's path history, not this dash's). CATALOG "Flash and telemetry" says a brief's 135° means the same direction as −135°.

### 2026-11-28 · Corrections swept into the brief
Commit `f21404ad` ("Cluster catalog: sweep the pre-research corrections into each brief and spec (57 dashes)").

### 2026-12-01 · State
Status ☐ on `main` (origin/main `5fbe5a14`). No thread, no branch, no pull request, no board, no dash assets beyond the pre-build kit, no TJX verdict on this dash.

### 2026-12-01 · Quality audit
`D:\FH6\audit\2026-12-01\findings.md` has no section for this dash. Its "Seen across the concept dashes" findings apply as warnings (see AGENTS.md).

### 2026-12-01 · These four files written
By the thread "Dash docs + FH6 drive", on TJX's request of 2026-12-01 (recorded in that thread's brief): "im saying make a thread for skills.md, agents.md history.md task.md for each dash with all research and assets we are storing all assets and work on the external fh6 hardrie i auth this". Local work found on the PC: none, so nothing local to copy. `D:\FH6\dashes\star_sail_origami\` holds `research\` (copies of `RESEARCH.md`, `spec.md`, `README.md`), `renders\goldens-main\` (the eight scaffold goldens), empty `boards\` and `masters\`, and a copy of these four files.

### 2026-12-01 · Google Drive masters folder checked and copied to the FH6 drive
The Google Drive desktop app was mounted later the same day (TJX, 2026-12-01, in the thread "Dash docs + FH6 drive": "open google drive if needed", "for copy"). That thread began copying the Drive folder `FH6 WheelDash v2 - 4K Masters\star_sail_origami\` to the FH6 drive at 16:25 UTC: its `references\` folder to `D:\FH6\dashes\star_sail_origami\research\references\`, and everything else to `D:\FH6\dashes\star_sail_origami\masters\google-drive\`. On Drive the folder held: `hero_prebuild_star_sail_origami_brushed_film_hairline`, `prebuild`, `references`. Each file is checked by SHA-256, and no source is moved or deleted; the result is in `D:\FH6\INDEX.md` and `D:\FH6\shared\copy-manifest-drive-*.tsv`. This entry replaces the "Drive not mounted" and "unverified" notes about Google Drive in this dash's four files: look in those two `D:` folders before treating a Drive master or reference photo as missing.

### 2026-12-16 · Board R3.1 passes R0, first build, four films sent back
- Board: the rev-limiter redraw R3.1 (ids in README.md) got R0 PASS from Lead · Design.
- Code: commits 996325f9, 17c07f19, a147f0e7 and e468426f. Self-check renders 1 and 2 showed torn gear digits (a glass dome creases on a rounded square) and MPH cut off at the chip's edge. Both are fixed in code.
- Film: v3c passed Asset check but Lead · Design sent it back (it read as plaster). v4 went back from Asset check (ruler-straight shards). v5 was dropped before a build. The Project Lead then asked for a Blender cloth sim. The cloth prototype v6b was reported here as "reads right"; that was wrong, at 1:1 it was soft cloth and not foil.
- Paused the same day on the Project Lead's order; the work in progress is a91f9edf.

### 2026-12-22 · The film becomes a folded sail
- Lead · Design said yes to a folded sail rendered at each fold step (07:12 UTC), with three terms: long tension folds from the mast and the tip across the creases, with the short crinkle only between them; near-black beside the bright streak inside one facet; and no double image in a slow rev sweep.
- Method (`film_sail_v7` in the recipe): the long folds come from a thin-plate solver, the short crinkle from a small Blender cloth crumple (CPU only). Blender's cloth alone never buckled into long folds. Cycles renders both wings at 32 fold steps from 80 degrees to flat, and the bake packs them into one sheet. The dash blends the two steps next to the live fold angle.
- The sky that the film mirrors follows the folds, so every panel is dark with narrow bright creases at every fold angle. Near flat the film pulls taut (its wrinkles fall to 62 % of their height).
- The one ComfyUI asset is the orbit panorama that the film and the capsule mirror (Lead · Design, 07:40 UTC).
- The limiter follows the kit's new hold: the locked sail reads `limiter_held`, the apex jewel reads `on_limiter` and the driver's `limiter_style`. Branch `claude/limiter-hold` is merged here ahead of `main`.
- Tests, clippy and the tool builds run on GitHub from today. Before that day's first push, none of this code had been compiled.
- Later that day, still in the CPU preview: the thin-plate solver's folds read as wood grain at 1:1, because they run evenly and almost level. The long folds are now drawn as tension makes them: they fan out of two fittings on the mast and two at the tip, kink a little, have one steep side, and die out. Only the crinkle between them comes from Blender's cloth.
- Narrow bright bands on black made the folded sail read as dark stone. The film now mirrors a broad pane of light with a key light and a small sun in it, and the dark beside it: silver film with thin black folds, as in `ref_07`. The sail brightens gradually with the span (mean 0.055 folded, 0.083 flat) and does not switch at 85 %.
- The packed sail looked grainy, so its wrinkles stand at 55 % of their height there, and at 62 % when flat.
- The panorama comes from the shared `make_panorama` of PR 194, which repairs the seam pass that damaged earlier tiles; its branch is merged here ahead of `main`.
- Board R3.2 draft 1 found two layout faults in the code: the speed and its unit nearly touch, and the hood chip sits too low (numbers in TASK.md).
