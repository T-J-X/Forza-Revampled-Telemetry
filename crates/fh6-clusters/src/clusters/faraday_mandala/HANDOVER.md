# FaradayMandala handover (draft)

Build #73, catalog row 73, Abstract, target `concept`, Fluid / Generative family, cockpit. Branch `claude/project-thread-hqrmcu`, draft PR T-J-X/Forza-Revampled-Telemetry#25.

## Frozen expectations (direction check, written 2026-11-29 before the first render was opened)

**Rank order (all four states):** 1. the gear numeral (left, cap 190) and the shift-lamp row (top, 11 lamps); 2. the speed (right, cap 100); 3. the lit arc of the lamp band round the dish; 4. the liquid metal's contours inside the dish; 5. the chrome lip, the scale numerals, the response label, the unit and the logo.

**Benchmark feature inventory (a laboratory Faraday-wave photograph, RESEARCH.md §1), with tolerances:**

| # | Feature | Expected in the render | Tolerance |
|---|---|---|---|
| B1 | An axisymmetric ring of lamps round the dish, camera on axis | a continuous lit band concentric with the dish, R 222..238 | centre within 2 px of (0, 0) local; radius within 3 px |
| B2 | Reflected light, not height: bright only where the slope mirrors a lamp | the metal is black except thin contours and the key light's glints | lit share of the dish ≤ 20% in every state; 0% at idle |
| B3 | Phase-locked (frozen) pattern | the pattern is still from frame to frame except where rpm, throttle or the limiter drift change it | no frame-to-frame change in the dish at a steady state |
| B4 | A crystal of light: squares, hexagons, quasi-patterns | 02_mid_cruise reads as a hexagonal lattice; 03 and 04 read as a twelve-fold quasi-pattern (03 disordered by the drift) | symmetry recognisable at 1:1 on the dish crop |

**Geometry (Geom table, board):** dish Ø406 at (0,0) with a chrome lip to R 216; band 270° from 7:30 clockwise; numerals 0..8 at R 266; 11 lamps Ø28 pitch 70 at y −306; gear at (−500, −20); speed at (500, −10). Tolerance: 3 px against the board for every zone.

**Waves per state (RESEARCH.md §11.1):** cells across the dish 2.1 (idle, flat), 7.9, 11.3, 9.8; lit share about 0, 6.8%, 13.2%, 7.8% (the board's optics study; ±50% accepted, since the kit's shading differs from the study).

**Key frames:** the limiter is reached at sequence frame 29 or 30; the lamp strobe runs 30–41 and only the lamp row strobes; the gear change is at frame 42 (3rd → 4th): flat-mirror moment within 5 frames of it, then the new pattern regrowing from the rim over about 21 frames.

**TJX's rejection patterns to check against named crops:** (a) nothing like the benchmark (here: a Faraday-wave photograph); (b) faint textures on vector shapes, materials that show only at 2×; (c) one slab with blobs stuck on, or a backing panel; (d) flat modern widgets instead of "2027 future"; (e) murky, tinted or frosted glass (the metal must read as a clear mirror, not a grey disc).

## Direction check (build v5, head 4b130b5, rendered on the RTX 3070 Ti under gpu-lock)

### Cold description (written before opening the board, the notes or the references)
On the cockpit composite the cluster sits in the black steering-column gap. The eye goes first to the large white "4" on the left, then to the round dish in the middle, then to "118" and "MPH" on the right. The dish is a disc of dark mirror holding a hexagonal lattice of glossy domes; thin bright arcs sit on the domes' upper-left flanks, and a pale blue-white band of light runs round its rim from 7:30 to about 1 o'clock, with grey numerals 0 to 8 outside it. Above the dish, eleven small grey domed lamp caps stand in a row, unlit. Under the gear, "87 Hz · 4 CYL" in small grey type; under the speed, a grey wordmark. The dish's chrome lip and the lamp caps read as lit physical objects; the numerals and labels read as flat type. The mirror and luminance views show the same order of masses: gear and dish brightest, speed next.

### Premortem (assume TJX rejected it)
Likeliest reason: the dish reads as a decorative pattern rather than a live instrument, or the dish outshines the gear. Rejection patterns against named crops:
- (a) nothing like the benchmark: compared at step 5 against the Kudrolli & Gollub plates (R1–R3);
- (b) faint textures on vectors: the Blender lip, channel, diffuser and lamp caps are full-strength plates (`review/cold_02.png`), and the metal is the kit's live optics, not a texture;
- (c) slab or backing panel: none; gear, dish, lamps and speed float apart on black (`states_v3.png`);
- (d) flat modern widgets: the gear and speed are plain type over black, as the family asks; the dish is the hero;
- (e) murky glass: not a glass dash; the metal is a clear mirror (idle is a black mirror, `01_idle_crop.png`).

### Measurements (visual-review, CPU)
- `glance` (cockpit composites): gear 14.3:1 idle, 19.3:1 cruise, 19.3:1 limiter, 19.2:1 drift (needs 7:1): yes; speed 9.0, 10.5, 10.4, 9.5 (needs 4.5:1): yes; lit lamps 4.8:1 (limiter) and 5.1:1 (drift) as a graphic (needs 3:1): yes. Unlit lamps 2.0:1 are the dark state and carry no information.
- `flash --frames 30-41`: only the 11 lamps flash, 10 Hz, 3 on / 3 off on every lamp; worst 10° field 2,626 px² of 21,526: yes; tallest flashing area 28 px of 42: yes. (Build v4 showed the dish flashing at 30 Hz on the limiter bounce; fixed in v5 by a 60 rpm backlash on the surface's rpm and the shift colour on the limiter cue's ease.)
- `static` (four states): static structure p95 at or below 0.19: yes; dimmer than the live data: yes.
- `motion`: idle frames 6–9 still: yes; stalls 0; 2 spikes to check (the gear change at 42 and the 4th-gear pull).
- `stretch`: the earlier lamp bloom haze (v3) is gone with the bloom layer; corners off: yes.
- GPU (RTX 3070 Ti, 4K): 01 0.138 ms, 02 0.215 ms, 03 0.226 ms, 04 0.222 ms; sequence p50 0.222 ms, p99 0.225 ms.

### Fix rounds before the check (first build to v5)
1. v1: the gear's Exo 2 MSDF showed a notch at the "4" crossbar, and the kit loads only the variable font's 400 instance, so 800 was unreachable: the gear moved to Saira Condensed 700 (house display face). Kit request: variable-font instances.
2. v2: a key light at 72° elevation with roughness 0.05 lit the flat mirror through the GGX tail: a static grey disc at idle, brighter than the gear. v3: the key lamp is a stroboscope, armed only while waves stand (irradiance ∝ √(tilt / max tilt)) at 0.3 of the token key, roughness back to the metal's 0.03: idle is a black mirror again.
3. v4/v5: the lamp bloom layer's halo (49 px tall flashing area) replaced by a tight glow; the limiter's per-frame flips fixed (see flash above).

### Cold reviewer (once, packet `mockups/blind/7319/`, logo zone masked)
- Five-second test: noticed first the dish's pattern, second the gear "4", third the speed. **V4: yes** (the gear is among the first two), with the finding that the dish pulled the eye before the gear (rank 4 over rank 1).
- Unprompted recognition: "don't know". **V13: no** for a concept dash benchmarked against the laboratory Faraday-wave photograph: the reviewer did not name it unprompted. Reported as a line that cannot be fixed afterwards; see the fixes below for what changes the read.
- Blind glance read (seed 7319, key `mockups/FaradayMandala/review/blind_key_7319.txt`): gear 8 of 8 right; speed within 1 on 8 of 8; rpm zone 8 of 8 right; shift lights as each frame shows them (dark, partly lit, all lit on frame 35). **V5: yes.**
- Step 4 (R1–R3, both orders): "different" both ways for all three: the reviewer read them as pages of a paper, not a car display; it noted the shared round dish of light patterns on dark and R1's hexagonal lattice against A's hook-shaped cells.
- Findings and what is done:
  1. The dish is the brightest and busiest thing and reads as tiled wallpaper of hooks: accepted; the key light is lowered (elevation 66°, share 0.2) and the ring dimmed so the dish sits under the gear.
  2. Hard cut of the blobs at the bezel: noted; the lip's chamfer meets the metal at R 203 as a real wall does.
  3. Hard black rectangle at the lower right of A.png: not this dash: it lies at local x 670–760, outside the hardware plate's frame (x ±380); it is the cockpit composite's backdrop and scrim, a shared tool.
  4. The response label is small and grey: by design, rank 5 (a micro-label); kept.
  5. Flat mid-grey disc with blobs only at the rim (glances 02, 04, 05): accepted: the regrowth front leaves the centre flat, and the high key light's GGX tail lit that flat metal grey. Fixed by the lower key (point 1).
  6. Arc pink-red at about 6 (frame 45) but pale at about 7 (frame 55): accepted: the shift colour followed the limiter cue's ease, which lingers after the limiter. Fixed: the colour now follows the held rpm (60 rpm backlash) against the shift rpm, so it neither flickers on the bounce nor lingers.
  7. Shift lights fill from both ends inwards: the house's `common::ShiftLights` behaviour (tokens `motion.shiftLights`); kept.
  8. No red zone on the scale: accepted: a thin shift-coloured redline arc outside the band from the shift rpm to the max rpm.
  9. Speed digits thin next to the heavy gear: the family's light speed face (contrast 9–10.5:1 at the glance gate); kept.
  10. The lone "0" sits right of centre over "MPH": the tabular three-cell field; kept.
  11. The lip reads as a plain drawn ring at composite scale: checked with the technical artist's seat.

### Build v7 after the cold reviewer's fixes (head a0eb0b82, RTX 3070 Ti under gpu-lock)
- v6 (the fixes above) left the dish clipped: p95 1.0 in 02 and 04, the contours pure white hooks, and at the limiter the orange ring overexposed into yellow (`review/v6/dish_1to1.png`). Cause: the kit scales a `RingLight` by the metal's `env_gain` like the rest of the environment (`paint.rs`, `RingLight` doc; `optics.md` §7), and with the studio map that gain is 16, so `RING_RADIANCE` 0.8 ran at 12.8. Fixed in the dash: the ring's radiance is divided by the metal's own `env_gain` (no kit change).
- v7 measurements (`review/v7/`): dish p95 0.57 cruise, 0.38 limiter, 0.59 drift (gear 0.92): the dish sits under the gear; the limiter contours are in the shift colour (hues 0–60°, no yellow). `glance`: gear 14.3 / 19.3 / 19.3 / 19.2:1, speed 9.0 / 10.5 / 10.4 / 9.5:1, lit lamps 4.9 and 5.3:1: yes. `flash --frames 30-41`: only the lamps, tallest 28 px of 42: yes. `static`: p95 ≤ 0.2 and dimmer than the live data: yes. `motion`: idle still, 0 stalls, 1 spike (the 4th-gear pull). `stretch`: every non-black pixel is an intended element or its glow: yes. GPU 0.139 / 0.214 / 0.226 / 0.221 ms; sequence p99 0.225 ms.

## Work log
- **Paused (usage staggering, coordinator and design staffing).** Stopped after the cold reviewer's run at the direction check. Head ac39f6b. Nothing queued on any GPU lane; Penpot copy released; the six panel seats were stopped before answering, so the direction-check panel has not run.
- **Next step on resume:** (1) check that the `redline arc (shift rpm to max)` shape landed on the 4 Penpot boards (sent through penpot-2 under load) and add a notes line; (2) the code fixes listed under "Cold reviewer" above: key light at 66° with `KEY_SHARE` 0.2 and a dimmer ring, the arc colour from the held rpm against `shift_rpm`, the redline arc R 247; (3) re-render under gpu-lock and re-measure; (4) run the six-lead panel and its checker at the direction check and post `DIRECTION CHECK FaradayMandala`. Cargo only in Group B windows (:10–:19, :40–:49 UTC), `CARGO_BUILD_JOBS=2`, target `E:\fh6-targets\slot-3`.
- **Paused again (coordinator: TJX "Back to 3").** Done since the last pause: merged origin/main (0438ec9, logo-zone fix and weather); the redline arc is on all four Penpot boards and the notes board has the decisions; the three cold-reviewer code fixes are in `mod.rs` (key light 66° at share 0.2 with the ring at 0.8, the arc colour from the held rpm against `shift_rpm`, the redline arc R 247) but are **not built or rendered yet** (committed as work in progress).
- **Resumed 2026-12-01 (TJX "Resume 1 per merge").** Merged origin/main 421334e3; the fixes built and tested (17 passed, clippy clean); v6 and v7 rendered (above). Penpot writers answered 500 on the client connection, so the ring-gain fix (a level, not a layout change) went ahead of its board note; the note ("Light levels (direction check, 2026-12-01)") went onto the notes board once the writers connected again (penpot-1, 15:2x UTC).
- **(Earlier) next step on resume:** in a cargo window, build and run `cargo test -p fh6-clusters --lib faraday_mandala` and clippy, render on the RTX card under gpu-lock, re-measure (glance, flash, static, stretch), then the six-lead panel at the direction check. Goldens: cloud lavapipe only (PR #76); write none on the card.
