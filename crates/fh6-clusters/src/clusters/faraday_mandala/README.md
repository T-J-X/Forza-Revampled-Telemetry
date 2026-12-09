# Faraday Mandala

Catalog row 73 · `ClusterTheme::FaradayMandala` (config value `"FaradayMandala"`) · Abstract category · target `concept` · Fluid / Generative family · cockpit.

A dish of liquid metal shaken by the engine: the revs set the wavelength of its Faraday standing waves through the capillary-gravity dispersion of a 5 mm galinstan layer, the throttle sets how steeply they stand, and the rev ring is the ring of lamps that lights the metal, so the pattern shows as contours of light on black. Research: [RESEARCH.md](RESEARCH.md). Physics: `physics.rs`. Rendered hardware: `hardware.rs`.

## Design board
Penpot master file "FH6 WheelDash v2 — Design System" (`e7ca6b81-c0d3-8029-8008-fd87488aab8f`), page `07 · FaradayMandala` (`65dba100-933b-8017-8009-03d1c9ad1b9b`). The current boards are v14.1 (fix round 4, 2026-12-08: the gear in the dish's still zone, the lamps on a crown over the dish, the rpm and the speed in two pods); the older boards above them on the page are kept as history.

| Board | ID |
|---|---|
| cockpit · 01_idle (v14.1) | `542f67cd-31f9-803a-8009-1152e842be58` |
| cockpit · 02_mid_cruise (v14.1) | `542f67cd-31f9-803a-8009-1152e8d523a9` |
| cockpit · 03_redline_strobe (v14.1) | `542f67cd-31f9-803a-8009-1152e99e054b` |
| cockpit · 04_drift_braking (v14.1) | `542f67cd-31f9-803a-8009-1152ea4a0eda` |
| notes (layout, motion, signature moments, departures, assets; v14 and v14.1 at the end) | `93a2be9b-27c0-8018-8009-04d3f6ea2490` |

Exports on the FH6 drive in `D:\FH6\dashes\faraday_mandala\boards\`: `v14_<state>.png` (3840x2160, rendered from the same SVGs the boards were imported from, because Penpot's export of a 4K board timed out), and the v13 exports `board_<state>.png` and `board_notes.png` (Penpot's own PNG export).

## Files this dash owns
- `crates/fh6-clusters/src/clusters/faraday_mandala/`: `mod.rs` (the `Cluster` impl, the zone table and `make`), `physics.rs`, `hardware.rs`, `tests.rs`, `spec.md` (the brief), `RESEARCH.md`, this README and `HANDOVER.md`.
- `assets/clusters/faraday_mandala/` (`ASSETS.md`, the `hardware_*.png` plates, and `prebuild/`) and `tools/asset-forge/src/recipes/faraday_mandala.rs`.
- `tests/golden/images/FaradayMandala_*.png` (its goldens) and its row in `docs/TELEMETRY_USAGE_MATRIX.md`.

## Settings
- `FaradayMandalaCylinders`: a key of `config.json`'s `extra` map (a number 1..16), the cylinder count when the packet's `NumCylinders` is 0 or out of range (EVs, rotaries, the synthetic golden packets). Default 4. The packet's count (`FH6TelemetryData::num_cylinders`, bytes 228..231) comes from the official field list and is not yet checked against the real game: every golden packet holds 0 there (RESEARCH.md §7).

## Commands
```
cargo run --release -p preview-export -- --cluster FaradayMandala
cargo test -p fh6-clusters faraday_mandala
cargo run --release -p asset-forge -- --masters faraday_mandala build --set faraday_mandala
cargo run -p fh6-app --bin FH6_WheelDash -- --demo --cluster FaradayMandala --stats
```
