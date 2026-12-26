# Faraday Mandala

Catalog row 73 · `ClusterTheme::FaradayMandala` (config value `"FaradayMandala"`) · Abstract category · target `concept` · Fluid / Generative family · cockpit.

A dish of liquid metal shaken by the engine: the revs set the wavelength of its Faraday standing waves through the capillary-gravity dispersion of a 5 mm galinstan layer, the throttle sets how steeply they stand, and one lamp straight above, with the rev ring round it, lights the metal, so the crests join into a net of light on black. The band of black acrylic round the dish is the rev counter: the rpm in the primary (in the family's pale blue where the brand is close to the shift orange), the family's steady orange from the shift point, white-hot on the limiter with its end strobing (v22; the crown of shift lamps came off on Lead · Design's ruling A, 2026-12-15). Research: [RESEARCH.md](RESEARCH.md). Physics: `physics.rs`. Rendered hardware: `hardware.rs`.

## Design board
Penpot master file "FH6 WheelDash v2 — Design System" (`e7ca6b81-c0d3-8029-8008-fd87488aab8f`), page `07 · FaradayMandala` (`65dba100-933b-8017-8009-03d1c9ad1b9b`). The current board is `r14b` (`5b5f8d0f-b9b4-80a1-8009-23497198d972`, 2026-12-22: one cast body, the rev arc and the ring round the gear as lit glass tubes, the zones as rods of tinted glass, TJX's logo, and the black ground over a dimmed car display), after `r14` (`e81b1198-bb3a-807f-8009-2324fc816670`, the same without the ground). Under them stand `r13` (`2eadf2da-5ce1-80cf-8009-22c2b824a493`, 2026-12-22: the metal, the band, the plate's metal parts and the brim, drawn anew), with `r13b` (`fbd3b344-0d6f-80c8-8009-22e100eb4d87`, the same day: the scale's numerals 10 px clear of the marks), `r11 · rev staging` (`516d8991-3899-8088-8009-1aba0f0597de`, 2026-12-16: rest, build-up, shift, limiter on and off, with the lamps and their crown removed) and `r12` (`1af19ecb-1215-8043-8009-22abee83f394`, 2026-12-22: the rpm readout of cars that rev to 10,000 and over). Before them the boards were v16 with the v17 markup (fix rounds 6 and 7, 2026-12-09: the v16 renders, with the v17 changes marked in red on 02 and 03 and listed on the notes board); the v14.1 boards (fix round 4, 2026-12-08: the gear in the dish's still zone, the lamps on a crown over the dish, the rpm and the speed in two pods) and the older boards are kept as history.

| Board | ID |
|---|---|
| cockpit · 01_idle (v16, v17 markup) | `fb841ab2-9a5e-8070-8009-12258a587af3` |
| cockpit · 02_mid_cruise (v16, v17 markup) | `fb841ab2-9a5e-8070-8009-12258a68f4e8` |
| cockpit · 03_redline_strobe (v16, v17 markup) | `fb841ab2-9a5e-8070-8009-12258a7884ff` |
| cockpit · 04_drift_braking (v16, v17 markup) | `fb841ab2-9a5e-8070-8009-12258a89efb4` |
| cockpit · 01_idle (v14.1) | `542f67cd-31f9-803a-8009-1152e842be58` |
| cockpit · 02_mid_cruise (v14.1) | `542f67cd-31f9-803a-8009-1152e8d523a9` |
| cockpit · 03_redline_strobe (v14.1) | `542f67cd-31f9-803a-8009-1152e99e054b` |
| cockpit · 04_drift_braking (v14.1) | `542f67cd-31f9-803a-8009-1152ea4a0eda` |
| notes (layout, motion, signature moments, departures, assets; v14 to v17 at the end) | `93a2be9b-27c0-8018-8009-04d3f6ea2490` |

Exports on the FH6 drive in `D:\FH6\dashes\faraday_mandala\boards\`: `v16_01_idle.png`, `v16_v17markup_02_mid_cruise.png`, `v16_v17markup_03_redline_strobe.png` and `v16_04_drift_braking.png` (Penpot export, 2026-12-09); `v14_<state>.png` (3840x2160, rendered from the same SVGs the boards were imported from, because Penpot's export of a 4K board timed out), and the v13 exports `board_<state>.png` and `board_notes.png` (Penpot's own PNG export).

## Files this dash owns
- `crates/fh6-clusters/src/clusters/faraday_mandala/`: `mod.rs` (the `Cluster` impl, the zone table and `make`), `metal.rs` (the light on the metal and how the waves come and go), `physics.rs`, `hardware.rs`, `tests.rs`, `light_tests.rs`, `spec.md` (the brief), `RESEARCH.md`, this README and `HANDOVER.md`.
- `assets/clusters/faraday_mandala/` (`ASSETS.md`, the `hardware_*.png` and `brim_*.png` plates, `lamp_head_env.png`, and `prebuild/`) and `tools/asset-forge/src/recipes/faraday_mandala.rs`.
- `tests/golden/images/FaradayMandala_*.png` (its goldens) and its row in `docs/TELEMETRY_USAGE_MATRIX.md`.

## Settings
- `FaradayMandalaCylinders`: a key of `config.json`'s `extra` map (a number 1..16), the cylinder count. When set it wins over the packet's `NumCylinders` (re-panel on f58ac408, G24), which is used only when the setting is absent, and then only when in 1..16. Default 4. A rotary's owner enters twice the rotor count (4 for a two-rotor), because the dish counts four-stroke cylinders; an EV has no firing frequency and keeps the setting or 4. The packet's count (`FH6TelemetryData::num_cylinders`, bytes 228..231) comes from the official field list and is not yet checked against the real game: every golden packet holds 0 there (RESEARCH.md §7).

## Commands
```
cargo run --release -p preview-export -- --cluster FaradayMandala
cargo test -p fh6-clusters faraday_mandala
cargo run --release -p asset-forge -- --masters faraday_mandala build --set faraday_mandala
cargo run -p fh6-app --bin FH6_WheelDash -- --demo --cluster FaradayMandala --stats
```
