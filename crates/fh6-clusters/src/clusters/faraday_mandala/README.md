# Faraday Mandala

Catalog row 73 · `ClusterTheme::FaradayMandala` (config value `"FaradayMandala"`) · Abstract category · target `concept` · Fluid / Generative family · cockpit.

A dish of liquid metal shaken by the engine: the revs set the wavelength of its Faraday standing waves through the capillary-gravity dispersion of a 5 mm galinstan layer, the throttle sets how steeply they stand, and the rev ring is the ring of lamps that lights the metal, so the pattern shows as contours of light on black. Research: [RESEARCH.md](RESEARCH.md). Physics: `physics.rs`. Rendered hardware: `hardware.rs`.

## Design board
Penpot master file "FH6 WheelDash v2 — Design System" (`e7ca6b81-c0d3-8029-8008-fd87488aab8f`), page `07 · FaradayMandala`:

| Board | ID |
|---|---|
| cockpit · 01_idle | `65dba100-933b-8017-8009-03d1c9cd86a6` |
| cockpit · 02_mid_cruise | `65dba100-933b-8017-8009-03d21cbcd26f` |
| cockpit · 03_redline_strobe | `93a2be9b-27c0-8018-8009-04d2fcfde31a` |
| cockpit · 04_drift_braking | `93a2be9b-27c0-8018-8009-04d31015e0d9` |
| notes (layout, motion, signature moments, departures, assets) | `93a2be9b-27c0-8018-8009-04d3f6ea2490` |

Exports (2026-12-08, Penpot's own PNG export) on the FH6 drive in `D:\FH6\dashes\faraday_mandala\boards\`: `board_01_idle.png`, `board_02_mid_cruise.png`, `board_03_redline_strobe.png`, `board_04_drift_braking.png` and `board_notes.png`.

## Files this dash owns
- `crates/fh6-clusters/src/clusters/faraday_mandala/`: `mod.rs` (the `Cluster` impl, the zone table and `make`), `physics.rs`, `hardware.rs`, `tests.rs`, `spec.md` (the brief), `RESEARCH.md`, this README and `HANDOVER.md`.
- `assets/clusters/faraday_mandala/` (`ASSETS.md`, the `hardware_*.png` plates, and `prebuild/`) and `tools/asset-forge/src/recipes/faraday_mandala.rs`.
- `tests/golden/images/FaradayMandala_*.png` (its goldens) and its row in `docs/TELEMETRY_USAGE_MATRIX.md`.

## Settings
- `FaradayMandalaCylinders` (`config.extra`, a number 1..16): the cylinder count when the packet's `NumCylinders` is 0 or out of range (EVs, rotaries, the synthetic golden packets). Default 4.

## Commands
```
cargo run --release -p preview-export -- --cluster FaradayMandala
cargo test -p fh6-clusters faraday_mandala
cargo run --release -p asset-forge -- --lane cloud --masters faraday_mandala build --set faraday_mandala
cargo run -p fh6-app --bin FH6_WheelDash -- --demo --cluster FaradayMandala --stats
```
