# AMG ONE F1

Catalog row 52 · `ClusterTheme::AmgOneF1` (config value `"AmgOneF1"`) · Hypercar category · target `recreation` · Race Dash family · cockpit.

Status: **built** (thread `Build AmgOneF1 dash`, branch `claude/dash-amg_one_f1`). The Mercedes-AMG ONE's driver display in its Race look on the newest customer cars (research of 2026-12-01), under the twelve shift LEDs of the yoke's carbon top bar. Design: Penpot page `07 · AmgOneF1` (page id `05a6efaa-c835-805e-8009-04e1aeb21e67`), the four state boards `AmgOneF1 · v5 after sign-off · <state>` that the code follows (`01 idle` `75ca64ea-6610-80dd-8009-10ed8c579082`, `02 mid cruise` `75ca64ea-6610-80dd-8009-10ed021ad32b`, `03 redline strobe` `75ca64ea-6610-80dd-8009-10ed8edfdb07`, `04 drift braking` `75ca64ea-6610-80dd-8009-10ed9325ba90`), the two v6 hardware boards for the wheel bar, the label sizes and the shift row (`AmgOneF1 · v6 hardware · 02 mid cruise` `75ca64ea-6610-80dd-8009-113fc1d68142`, `03 shift point (steady blue)` `75ca64ea-6610-80dd-8009-113fc5b93c39`), the board TJX accepted (`AmgOneF1 · v4 modern screen · 02 mid cruise`, `3eee7194-b75b-8003-8009-0652ab82de81`), the board TJX approved for the recode (v3, `93a2be9b-27c0-8018-8009-057ea7442ff1`) and the four state boards of the first pass (`93a2be9b-27c0-8018-8009-04f7a34e9a39`, `93a2be9b-27c0-8018-8009-04f7a65d1214`, `93a2be9b-27c0-8018-8009-04f7afc782ce`, `93a2be9b-27c0-8018-8009-04f7b3ba704b`). Research: [RESEARCH.md](RESEARCH.md); handover: [HANDOVER.md](HANDOVER.md).

What it draws (zone table in `mod.rs`): a thin ice-blue rev rail with white dots, a glowing amber fill and a red block over the zone, italic numerals and READY/OFF; a mark at the limiter; the gear between blue bracket arcs with its neighbours under an R N D selector row; thick, smoothly curved red road edges over a teal floor pool and grid on a faint navy screen cast; the speed under a blue-teal crest; a centred torque / boost (or rpm) / 0–100 stack; a segmented blue power ring on a round auto-ranging scale with a yellow arrow; brake and throttle bars with 100/50/0 scales; the logo plate with the logo zone (`LogoZone`: brand, name or both); and the rendered carbon bar with twelve LED lenses, each 40 px across in a satin seat ring, between two alcantara grips (asset-forge recipe `amg_one_f1`, three key-light azimuths cross-faded with lateral G, procedural fallback). The row is steady in the shift colour from the shift point and strobes only at the limiter; it sweeps once when a standing engine starts; a downshift's gear enters small and an upshift's large. The OSD's Housing toggle adds a thin metal frame (off by default, DESIGN_BAR §2).

## Files this dash owns
- `crates/fh6-clusters/src/clusters/amg_one_f1/`: `mod.rs` (the `Cluster` impl and `make`), `spec.md` (the brief), this README, `HANDOVER.md`, and any private submodules.
- `assets/clusters/amg_one_f1/` (with its own `ASSETS.md`) and `tools/asset-forge/src/recipes/amg_one_f1.rs` (the alcantara tile and the three wheel-bar plates).
- `tests/golden/images/AmgOneF1_*.png` (its goldens) and its row in `docs/TELEMETRY_USAGE_MATRIX.md`.

Everything else (catalog, registry, theme enum, `common/`, the golden harness, the tools) is shared: ask the coordinator in your handover.

## Commands
```
cargo run --release -p preview-export -- --cluster AmgOneF1
cargo test -p fh6-clusters amg_one_f1
FH6_UPDATE_GOLDEN=1 cargo test -p fh6-clusters amg_one_f1
cargo run -p fh6-app --bin FH6_WheelDash -- --demo --cluster AmgOneF1 --stats
```
`preview-export --cluster` writes `mockups/AmgOneF1/`: the 4 review states at 4K (cockpit), 1:1 crops, thumbnails, a 60-frame sequence (idle → redline strobe → gear change) and an `index.html` with GPU and colour-budget badges.
