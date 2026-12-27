# ChronoEventHorizon: handover

Draft. Written by the dash's build chat; finished at step 9.

## Direction check: frozen expectations (written 2026-12-16, before the first render was opened)

These lines are never edited after the renders are opened. A changed tolerance is logged below them with its reason first.

### Rank order
1. Gear, in the shadow, with the shift pods.
2. Speed (upper right).
3. The tach: the lit share of the disk, its lit edge and bead, and the numerals.
4. Secondary visuals: the unlit disk, the secondary image, the photon ring, and the G funnel (left out of the first build).
5. Labels and the logo zone.

### Feature inventory, with reference values and tolerances
The reference is board r9 (`D:\FH6\dashes\chrono_event_horizon\boards\r9_s02_mid_cruise.png`), the lit-disk plate (stage 4 passed with (a)), and RESEARCH.md §11.4 and §12.

| # | Feature | Reference | Tolerance |
|---|---|---|---|
| F1 | Hole centre | local (0, 20), 4K (1920, 1855) | ±2 px |
| F2 | Shadow diameter (photon ring) | 2 b_c r_s = 207 px at idle, 265 px at the limiter | ±3 px |
| F3 | Disk outer half-width at m = 1 | about 500 px unlensed; the lensed tips at about ±11 r_s | ±5 % |
| F4 | Arch | the computed lensed hump (not an ellipse), reaching over the shadow | shape by the tables |
| F5 | Near band | thin, in front of the shadow, cut by the gear's black copy | visible on both sides of the gear |
| F6 | Secondary image | r 3 to 6 r_s under the shadow, one band | inside the envelope (y ≤ 240) |
| F7 | Lit share | from the near band's left, round the left tip, over the arch, to the right; s ≤ rpm fraction | the 0 and 8 marks near the tips |
| F8 | Left side brighter (approaching) | intensity-only beaming, p 0.512 | left brighter than right at equal r |
| F9 | Hot core | inner edge and approaching tip near white, smooth (no combed lanes) | sat ≤ 0.35 at the inner arch |
| F10 | Rest disk | static luminance ≤ 0.20 | p99 ≤ 0.20 |
| F11 | Gear | cap 160, centred in the shadow, 12 px or more clear of the photon ring at idle | ±4 px |
| F12 | Shift pods | 15 × 34 px on the fixed m = 1.15 arch offset 37 px, 13° to 167°, chord ≥ 730 px | inside the envelope |
| F13 | Speed | upper right, 3 tabular cells, unit under it at luminance ≤ 0.20 | inside the envelope |
| F14 | Logo zone | upper left | inside the envelope |
| F15 | Envelope | cockpit (−720, −320, 1440, 560) | nothing outside |

### Key frames of the 60-frame sequence
Data at the limiter from frame 29 or 30; the strobe runs on frames 30 to 41; the gear change is at frame 42.

### Blur levels
The tokens' blur gate at 960 × 540, plus the 1:1 crops.

### TJX's rejection patterns (checked as noes)
- A flat modern widget, or anything less than "2027 future".
- A slab, or a forced background panel.
- An arc gauge that is "some bs" next to the design. The rev limiter must be built into the form, never a row of dots beside it.
- Faux-retro, with no depth and no texture.
- Procedural tells that read as sticks, combed silk or record grooves.
- A copy that is not the real look. Here the reference is physical: Gargantua and NASA SVS 13326.

## First build (step 5)

The scaffold is replaced: `lens.rs` holds the Schwarzschild tables, computed once per process, and `mod.rs` draws the disk as Keplerian-sheared filaments, plus the gear, the speed, the 15 pods on the fixed arch path, the numerals and the logo zone. The G funnel is left out of the first build. Its render and the direction check follow below.
