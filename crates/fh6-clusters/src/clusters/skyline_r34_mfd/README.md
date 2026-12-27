# Skyline R34 MFD

Catalog row 50 · `ClusterTheme::SkylineR34Mfd` (config value `"SkylineR34Mfd"`) · Retro category · target `inspired` · Classic Analog family · cockpit.

Status: in work, not on `main`. Board v4.2 passed its review (R0) on 2026-12-22 and the 3D parts come next; the branch's code still draws the layout before it. The steps and their state are in [TASK.md](TASK.md). Its place in the build queue is in [CATALOG.md](../../../../../program/phases/07-cluster-factory/CATALOG.md#build-order), the only place that records it.

## Files this dash owns
- `crates/fh6-clusters/src/clusters/skyline_r34_mfd/`: `mod.rs` (the `Cluster` impl and `make`), `spec.md` (the brief), this README, `HANDOVER.md`, and any private submodules.
- `assets/clusters/skyline_r34_mfd/` (with its own `ASSETS.md`) and `tools/asset-forge/src/recipes/skyline_r34_mfd.rs` (registered, empty until the dash needs bespoke assets).
- `tests/golden/images/SkylineR34Mfd_*.png` (its goldens) and its row in `docs/TELEMETRY_USAGE_MATRIX.md`.

Everything else (catalog, registry, theme enum, `common/`, the golden harness, the tools) is shared: ask the coordinator in your handover.

## Commands
```
cargo run --release -p preview-export -- --cluster SkylineR34Mfd
cargo test -p fh6-clusters skyline_r34_mfd
FH6_UPDATE_GOLDEN=1 cargo test -p fh6-clusters skyline_r34_mfd
cargo run -p fh6-app --bin FH6_WheelDash -- --demo --cluster SkylineR34Mfd --stats
```
`preview-export --cluster` writes `mockups/SkylineR34Mfd/`: the 4 review states at 4K (cockpit), 1:1 crops, thumbnails, a 60-frame sequence (idle → redline strobe → gear change) and an `index.html` with GPU and colour-budget badges.

## Board v4.1 (2026-12-16): the current design

Drawn offline (`D:\FH6\dashes\skyline_r34_mfd\boards\v4\gen4.mjs`, `visual-review render-svg`); its README there has the zone table, every answer and the departures. It replaces the floating-tile layout below, on orch-retro's findings of 2026-12-01, the design sign-off board (issue #105) and REV-LIMITER-SPEC section 4:
- The R34's two dials on one satin aluminium binnacle with an arch per dial: tachometer (20,-40) R 240 with the gear window in the oil-pressure slot (cap 136), speedometer (478,-40) R 200, 0-320 km/h, speed digits in its odometer LCD window.
- The real MFD housing on the centre-console side (x -720..-250): screen (bars by default; history + F-TORQUE and G pages by OSD key), REV. LED, PUSH ENTER/RESET, joystick, button row, and the logo zone on its lower bezel.
- No lamp row: the revs ride on the needle and on a red zone of ticks from the live shift rpm to the limiter. At the shift the REV. LED lights red and an amber frame stands round the gear. On the limiter a white mark strobes on the scale, and a steady red bow stands under the gear.
- Dropped: the 12-lamp row, the digital speed box, the mini speedometer, the floating tiles, the fuel dial.

## Design board plan, v1 to v3 (superseded by v4.1; kept for the history)

Written 2026-11-28 after LIBRARY DONE, from `RESEARCH.md` and TJX's direction (sections 17: realistic period hardware, customisable colours). The board is the design; this is the brief it is built from, in 4K frame px. Cockpit envelope 1440 × 560 from (1200, 1515), anchor (1920, 1835). Detached parts on true black, no slab; the two MFD tiles keep a thin charcoal pod bezel because the real MFD is physical hardware (8.9).

| Zone | Rank | Part | Box (x, y, w, h) | From the real car |
|---|---|---|---|---|
| Z1 lamps | 1 | 12 shift lamps in a straight row, outside-in; the two centre lamps are the real REV. LED's red; outer lamps steady on the limiter, centre ones strobe | (1550, 1528, 740, 28) | REV. LED (8.9, 16.4); lamp caps from the library (`shift_led_32_off`) |
| Z2 gear | 1 | Gear, Saira Condensed 800 slanted 0.2, cap 170, in a period LCD window (pale lavender backlight #D9CAE4, dark grey-violet digits) set into the lower face of the tachometer | (1830, 1880, 180, 190) | the stock odometer LCD (16.4); the real car has no gear readout (departure) |
| Z3 tach | 3 | Ø440 tachometer at (1920, 1815): stock R34 night face, black, cool-white italic numerals 0 to 10 scaled to `EngineMaxRpm`, white block ticks, deep red ticks and outer band from 80% of max, crimson needle with black hub cap; red "R" GT-R badge above the hub (logo zone, as the Nismo meter); ring = library `tach_ring_440` | (1700, 1595, 440, 440) | 8.10, 8.11, 16.4 |
| Z4 speed | 2 | Tabular speed, Saira Condensed 600 slanted, cap 96, in the same LCD window style, with "km/h" in the meter's caption style | (1300, 1600, 330, 140) | odometer LCD; 400 px left of the gear |
| Z5 left tile | 4 | MFD multi page, 3 rows in the real 7-row style (caption cell, white line pictogram, flat green bar, right-aligned value with small unit): BOOST (×100 kPa, zero line, vacuum left), THROTTLE (%), TORQUE load (% of this car's peak torque). Navy-black glass #050507, white 1 px hairlines, bold italic captions, faint pixel grid and library `diagonal_wear_streaks` + `lcd_backlight_mura` | (1220, 1790, 440, 250) | 8.2, 8.3, 16.3 |
| Z6 right tile | 4 | MFD history page: left half a 30 s boost line graph (axes, grid, "30 20 10 0 sec", time right to left), right half the real F-TORQUE dial (×10 N·m, non-linear 0 to 50 scale, cut-away PEAK quadrant with teal box, red live needle, white peak-hold needle, front-axle pictogram) | (2180, 1790, 440, 250) | 8.4, 8.5, 16.1, 16.2 |
| Z7 fuel + G | 5 | A Ø120 stock-style fuel dial (F top, E bottom, pump icon, crimson needle) and a Ø120 Nismo G page (±1 g grid, red target ring, yellow dot) | (2240, 1600, 330, 140) | 8.10, 16.5 (fuel and G are sent since 60c99c9) |
| Z8 captions | 5 | Tile captions in the MFD's own style; unit labels | in tiles | 8.2 |

**States** (the four review states): 01 idle (900 rpm, N, 0 km/h, boost vacuum −0.14 ×100 kPa, tiles just after the GT-R start logo, temperatures-style "- - -" on the history graph); 02 mid cruise (5,200, 4th, 190 km/h, boost 0.39, throttle 42%); 03 redline strobe (8,680, 5th, 245 km/h, lamp row full with centre strobing, boost 1.10 past a red-zone mark at 1.00: bar end in `warning`, ▲ by the number, caption inverted, shaded band on the graph, white peak needle); 04 drift braking (7,100, 3rd, 119 km/h, F-TORQUE high with its peak needle, G dot at −0.96 lateral, PEAK boxes holding).

**Signature moment:** the driver's red zones, as on the real MFD (M8): steady, never flashing; when the value drops back, the white peak-hold needle and a peak tick stay (16.2). **Limiter:** only the lamp row's centre lamps strobe. **Gear change:** the LCD window's digits switch with a brief LCD-style fade (the real panel's slow liquid-crystal response), under 80 ms.

**Start-up:** at `race_on` both tiles show the GT-R logo (silver "GT", red "R" on navy, 8.9), then the readouts fill in turn, "- - -" until each first value.

**Customisation (TJX 10:55):** OSD presets Stock night (default), Stock day, Nismo black, Nismo white (RESEARCH.md 17), plus needle colour, numeral and backlight colour and face colour through palette roles; MFD green is `primary`, red zones `warning`, needles a dash role defaulting to crimson.

**Dropped and replaced** (departures for the handover): injector duty → torque load; oil, water, intake and exhaust temperatures → not shown (the history graph and G page take the space); oil-pressure sub-dial → the gear window; front torque → modelled from wheel speeds (RESEARCH.md 9, 15, 16.1); 12 lamps for the single LED; floating tiles for the dash-top MFD.

## Penpot board (built 2026-11-29)

Master file `e7ca6b81-c0d3-8029-8008-fd87488aab8f`, page `07 · SkylineR34Mfd` (`3e0af569-b4a5-8015-8009-03d1b1794066`), drawn through the local writer copy penpot-3:

| Board | ID | Position |
|---|---|---|
| State 01 idle · 4K | `e49e5e49-ddfa-80ee-8009-04dc68e298aa` | (0, 0) |
| State 02 mid cruise · 4K | `e49e5e49-ddfa-80ee-8009-04dc9efb1eae` | (4000, 0) |
| State 03 redline strobe · 4K | `e49e5e49-ddfa-80ee-8009-04dcd2c9b201` | (0, 2400) |
| State 04 drift braking · 4K | `e49e5e49-ddfa-80ee-8009-04dd0707d1cf` | (4000, 2400) |
| Motion · signature · presets | `e49e5e49-ddfa-80ee-8009-04d784079796` | (8000, 0) |

Each state board is 3840 × 2160 on `#000000` with the cockpit envelope and anchor guides, and one layer group per zone (Z1 lamps, Z2 gear window, Z3 tach dial and needle, Z4 speed window, Z5 left tile, Z6 right tile and F-TORQUE dial, Z7 fuel dial and G page, Z9 logo zone). Changes from the plan above, made on the board:

- **Tachometer at (1920, 1812), R 240 (v2 of the board, same day)**: the brief's Ø440 left the gear window in the oil-pressure slot too short for a cap of 150 (the brief's risk line), so the dial grew to Ø480; the MFD tiles moved out 20 px to (1200, 1790) and (2200, 1790). 270° sweep from −135° (0) to +135° (scale end), as the stock night meter (straight photo, 27° per 1000 r/min on the 10,000 face). Scale end = ⌈max/1000⌉ + 1 thousand (8,700 → 10), red from max × 0.92 rounded to 250 (8,700 → 8,000), which gives the R34's own 10 and 8 for the review car.
- **Gear window** in the oil-pressure slot, a rounded trapezoid 184 wide at the top, 160 at the bottom, y 1856 to 2024; gear cap 150, "10" at cap 109.
- **Gear and speed windows are negative MFD-style panels** (lit numerals on the navy-black LCD), not the odometer's positive lavender LCD: a lit window background is a static bright area and would break the 0.20 static cap (`docs/DESIGN_BAR.md` §4). The lavender becomes the `SkylineR34MfdBacklight` option.
- **Printed ink at or under 0.20 luminance** (numerals #767B82, hairlines #6A7080, red print #8E1222): every static part stays under the cap, so live data (gear, speed, needles, bars) leads.
- **Logo zone** 100 × 50 above the hub, under the 5 and 6 numerals; `x1000r/min` between it and the hub.
- Fuel dial (Z7) is the stock meter's small dial; the G page is a small MFD pod (Nismo MFD G page).
