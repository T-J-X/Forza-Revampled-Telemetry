# AMG MBUX Superscreen

Catalog row 4 · `ClusterTheme::AmgMbuxSuperscreen` (config value `"AmgMbuxSuperscreen"`) · Supercar category · target `recreation` · Modern Digital 2027 family · cockpit · build #8.

The W214 E-Class driver display in its Sporty style, "MBUX 1:1, but better" (TJX, 2026-11-29): the real display's red crescents, torque and power scales, G-Force and Engine data round TJS's sky tunnel. The dusk sky is seen through a tube whose halftone walls light from the far end towards the driver as the rev counter, and the road starts to glow near the limiter. On the limiter the gap round the tube fills with red dots, and two small white cells in it flash. Rain (Auto from the wheels' puddle flags, or the `Weather` setting) and the car's logo painted on the road. Research and the record of every round: `RESEARCH.md`; the build's state: `HANDOVER.md`.

## Design boards
- Penpot master file "FH6 WheelDash v2 — Design System", page `07 · AmgMbuxSuperscreen`.
- Board v6 (current): `v6 · 01_idle` `05a6efaa-c835-805e-8009-04d738c9b393`, `v6 · 02_mid_cruise` `05a6efaa-c835-805e-8009-04d73baf48af`, `v6 · 03_redline_strobe` `05a6efaa-c835-805e-8009-04d742c03b4a`, `v6 · 04_drift_braking` `05a6efaa-c835-805e-8009-04d74fe853f5`, `v6 · 05_rain_cruise` `05a6efaa-c835-805e-8009-04d75a11373a`. Each holds the 4K light prototype of its state (Drive `amg_mbux_superscreen\board_v6\`).
- Earlier boards (v1 to v5) stay on the page, marked superseded.

## Files this dash owns
- `crates/fh6-clusters/src/clusters/amg_mbux_superscreen/`: `mod.rs` (the `Cluster` impl and `make`), `geom.rs` (the zone table), `hardware.rs` (the plates and their fallbacks), `weather.rs` (Auto wetness, the rain source, wet-road Fresnel), `rain.rs` (the 3D rain field), `tests.rs`, `spec.md`, this README, `RESEARCH.md`, `HANDOVER.md`.
- `assets/clusters/amg_mbux_superscreen/` (with its own `ASSETS.md`) and `tools/asset-forge/src/recipes/amg_mbux_superscreen.rs` with `amg_mbux_superscreen/plates.rs`.
- `tests/golden/images/AmgMbuxSuperscreen_*.png` (its goldens) and its row in `docs/TELEMETRY_USAGE_MATRIX.md`.

## Commands
```
cargo run --release -p asset-forge -- --lane cloud build --set amg_mbux_superscreen
cargo run --release -p asset-forge -- build --set amg_mbux_superscreen --only plates
cargo run --release -p preview-export -- --cluster AmgMbuxSuperscreen
cargo test -p fh6-clusters amg_mbux_superscreen
cargo run -p fh6-app --bin FH6_WheelDash -- --demo --cluster AmgMbuxSuperscreen --stats
```
`preview-export --cluster` writes `mockups/AmgMbuxSuperscreen/`: the 4 review states plus the opt-in rain state `05_rain_cruise` at 4K (cockpit), 1:1 crops, thumbnails, a 60-frame sequence (idle → redline strobe → gear change) and an `index.html` with GPU and colour-budget badges.
