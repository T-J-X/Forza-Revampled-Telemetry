# Synthwave Outrun

Catalog row 20 · `ClusterTheme::SynthwaveOutrun` (config value `"SynthwaveOutrun"`) · Retro category · target `concept` · Sci-Fi family · cockpit+hood.

Status: **in build** (2026-12-16). `mod.rs` draws the dash from board R3: a period colour CRT (scanlines, slot mask, faceplate) running an Out Run night horizon; the rev limiter is the sun's 14 slats and the 16-cell crown (`scene::RevStaging` on the shared `Signals`). The scene maths, rev staging, elevation trail and the six options are in `scene.rs`. Its place in the build queue is in [CATALOG.md](../../../../../program/phases/07-cluster-factory/CATALOG.md#build-order), the only place that records it.

## Files this dash owns
- `crates/fh6-clusters/src/clusters/synthwave_outrun/`: `mod.rs` (the `Cluster` impl and `make`), `spec.md` (the brief), this README, `HANDOVER.md`, and any private submodules.
- `assets/clusters/synthwave_outrun/` (with its own `ASSETS.md`) and `tools/asset-forge/src/recipes/synthwave_outrun.rs` (registered, empty until the dash needs bespoke assets).
- `tests/golden/images/SynthwaveOutrun_*.png` (its goldens) and its row in `docs/TELEMETRY_USAGE_MATRIX.md`.

Everything else (catalog, registry, theme enum, `common/`, the golden harness, the tools) is shared: ask the coordinator in your handover.

## Commands
```
cargo run --release -p preview-export -- --cluster SynthwaveOutrun
cargo test -p fh6-clusters synthwave_outrun
FH6_UPDATE_GOLDEN=1 cargo test -p fh6-clusters synthwave_outrun
cargo run -p fh6-app --bin FH6_WheelDash -- --demo --cluster SynthwaveOutrun --stats
```
`preview-export --cluster` writes `mockups/SynthwaveOutrun/`: the 4 review states at 4K (cockpit and hood), 1:1 crops, thumbnails, a 60-frame sequence (idle → redline strobe → gear change) and an `index.html` with GPU and colour-budget badges.

## Design board (drawn ahead by orch-retro, 2026-12-01)
Penpot master file, page `07 · SynthwaveOutrun` (`30cd9ce6-ec0a-8053-8009-07f2fc103565`), round 1, cockpit only: `01_idle` `30cd9ce6-ec0a-8053-8009-07f3301f3f83`, `02_mid_cruise` `30cd9ce6-ec0a-8053-8009-07f3302b41c1`, `03_redline_strobe` `30cd9ce6-ec0a-8053-8009-07f330395a9c`, `04_drift_braking` `30cd9ce6-ec0a-8053-8009-07f33045e07f`. The 4K exports, SVG sources and the real-vs-board sheet are in `D:\FH6\dashes\synthwave_outrun\boards\r1\`; the layout follows `RESEARCH.md` §11.6. Reviews come back in `D:\FH6\orchestrators\reviewers\out\SynthwaveOutrun\`.
Hood view, round 1 (2026-12-08), same page at x 8000-15840: `hood_01_idle` `1125b44b-6616-80da-8009-10e1fbb273c2`, `hood_02_mid_cruise` `1125b44b-6616-80da-8009-10e1fbcd8df1`, `hood_03_redline_strobe` `1125b44b-6616-80da-8009-10e1fbe4abc8`, `hood_04_drift_braking` `1125b44b-6616-80da-8009-10e1fbfe07e5`; exports in `D:\FH6\dashes\synthwave_outrun\boards\r1_hood\`.
Round 2 (2026-12-08: gear moved below the horizon so the whole sun shows rpm; sun slat geometry fixed), page y 4700 and below: `01_idle` `75ca64ea-6610-80dd-8009-10e5d17975dd`, `02_mid_cruise` `75ca64ea-6610-80dd-8009-10e5d193b0e9`, `03_redline_strobe` `75ca64ea-6610-80dd-8009-10e5d1aceb77`, `04_drift_braking` `75ca64ea-6610-80dd-8009-10e5d1c41db2`, hood `75ca64ea-6610-80dd-8009-10e5d1e0fb35`, `75ca64ea-6610-80dd-8009-10e5d1f8689a`, `75ca64ea-6610-80dd-8009-10e5d20f81db`, `75ca64ea-6610-80dd-8009-10e5d226df25`; exports in `D:\FH6\dashes\synthwave_outrun\boards\r2\`.

Round 3 (passed 2026-12-09, spec 490420ef): exports and SVG sources in `D:\FH6\dashes\synthwave_outrun\boards\r3\` (cockpit) and `r3\hood\`.

## Options (`config.extra`, the Retro rule)
| Key | Values (default first) | What it changes |
|---|---|---|
| `SynthwaveOutrunPhosphor` | `P22`, `P31`, `P1`, `P3` | the tube's phosphor: colour, or a green or amber mono tube at each colour's luminance |
| `SynthwaveOutrunChrome` | `chrome`, `gold`, `flat` | the speed's finish |
| `SynthwaveOutrunMask` | `slot`, `aperture`, `none` | the screen structure (scanlines stay) |
| `SynthwaveOutrunScanlines` | `0.6` (0..1) | scanline and mask depth |
| `SynthwaveOutrunGlass` | `dark`, `clear`, `none` | the faceplate's tint and reflection |
| `SynthwaveOutrunBezel` | `dash`, `cabinet` | the Blender dash recess or a flat cabinet bezel (the OSD Housing row turns it off) |
