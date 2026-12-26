# RattrapanteSector board v3

orch-hypercar board worker, 2026-12-15. Answers the v2 HOLD (`..\v2_review_orch-reviewers\FINDINGS.md`) and REV-LIMITER-SPEC section 7 for this dash ("Remove the row. Carry the limiter on the arc's red sector and the split hand"). Board only: no plate rendered, no dash code.

## Files

- Generator: `gen3.mjs` (SVG per state), `build3.mjs` (renders the SVG with `visual-review render-svg`, then composites the real Blender prebuild swatch `masters\google-drive\prebuild\swatches\spun_titanium_arc_rail.png` onto the rail and the split-seconds wheel face, with the highlight roll-off), `png.mjs` (PNG codec). `node build3.mjs` rebuilds every state; `--sweep` writes the measurement-only gear/speed sweep to `check\sweep\`; `--film` builds the filmstrip.
- 4K frames over #000000: `full_cockpit_<state>.png` (anchor 1920,1835), `full_hood_<state>.png` (anchor 1920,1760). 1:1 crops: `crop_<view>_<state>.png`.
- States: `01_idle` (900 rpm, N), `02_mid_cruise` (4,600 rpm, 4th, 128 km/h), `03_build_up` (7,350 rpm), `04_shift` (7,800 rpm, steady shift cue), `05_limiter` (8,000 rpm, strobe lit frame), `05b_limiter_off` (strobe dark frame), `06_drift_braking` (5,600 rpm, 3rd, split hand held at 7,500, coach band caution, lateral G 1.0 swings the key light 25 degrees). Example car: idle 900, shift 7,760, limiter 8,000.
- Sheets: `sheet_cockpit_states.png`, `sheet_hood_states.png`, `sheet_rev_cockpit.png`, `sheet_rev_hood.png`, `sheet_limiter_onoff.png` (on / off at 3x, and the on/off diff map), `filmstrip_cockpit.png` (the catch-up in six 1:1 frames, with the shot-group inset).
- Checks: `check\` (glance, static, flash, cvd, stretch, siblings sheet, before/after against v2, the cold-reviewer packet answers below).

## Penpot

Page `07 · RattrapanteSector` (id `aafb1b1d-d2ca-802d-8009-07f44fed709f`) in "FH6 WheelDash v2 — Design System.", rows under the v1 boards. Each board holds the 4K render as an image fill (seat penpot-4, released after the stint).

| Board | id |
|---|---|
| cockpit 01_idle | 215a486c-8a27-80fe-8009-1a4a5b052091 |
| cockpit 02_mid_cruise | 215a486c-8a27-80fe-8009-1a4a5b2e5317 |
| cockpit 03_build_up | 215a486c-8a27-80fe-8009-1a4a5b3a1dd0 |
| cockpit 04_shift | 215a486c-8a27-80fe-8009-1a4a5b45ecb0 |
| cockpit 05_limiter | 215a486c-8a27-80fe-8009-1a4a5b52479a |
| cockpit 05b_limiter_off | 215a486c-8a27-80fe-8009-1a4a5b5d4d00 |
| cockpit 06_drift_braking | 215a486c-8a27-80fe-8009-1a4a5b673d1c |
| hood 01_idle | 215a486c-8a27-80fe-8009-1a4a5b7265df |
| hood 02_mid_cruise | 215a486c-8a27-80fe-8009-1a4a5b7bd45e |
| hood 03_build_up | 215a486c-8a27-80fe-8009-1a4a5b88bf4a |
| hood 04_shift | 215a486c-8a27-80fe-8009-1a4a5b94b26e |
| hood 05_limiter | 215a486c-8a27-80fe-8009-1a4a5b9f15a6 |
| hood 05b_limiter_off | 215a486c-8a27-80fe-8009-1a4a5ba95763 |
| hood 06_drift_braking | 215a486c-8a27-80fe-8009-1a4a5bb2dbff |
| catch-up filmstrip (cockpit) | 215a486c-8a27-80fe-8009-1a4a5bbecaf2 |
| limiter strobe on / off + diff | 215a486c-8a27-80fe-8009-1a4a5bc8b0dc |

`export_shape` timed out on these 4K boards; the PNGs in this folder are the boards' content byte for byte.

## Geometry

Hidden pivot 640 px under the cockpit anchor (644 hood), fan ±55 degrees. Cockpit rail R 878 (22 px wide, tip chord 1,438 px), hood R 844. Scale: idle to shift on −55 to 0 degrees (12 o'clock = the live shift point), shift to limiter on 0 to +20 degrees. Sapphire gear lens: a flat annular sector about the pivot, ±13 degrees, cockpit r 500–740 (gear cap 210 px), hood r 516–712 (cap 160 px).

## Rev indication (REV-LIMITER-SPEC sections 4 and 7)

The 15-baton row is gone. The chapter track carries everything:
- **Rest:** printed track only; the main hand reads the revs.
- **Build-up** (from 0.9 × shift): cream-to-amber fill from 0.9 × shift up to the main hand.
- **Shift (steady):** the fill turns amber up to 12 o'clock, the 12 o'clock double-baton inlays light amber, the lens setting lights amber (the steady cue at the gear, RL20), the hand's lume turns amber.
- **Limiter:** the red sector (0 to +20 degrees, from the live shift point to the limiter) lights steady red; only the 12 o'clock double-baton inlays strobe, white-hot #FFF6E8 on, #2A201B dark off, 10 Hz. That strobe sits beside the gear, so there is no HeroGear 2 Hz pulse (RL20: one or the other). No red flash, no face wash.
- On/off diff: cockpit 764 px in a 29 × 33 px box, hood 722 px in 27 × 31; 0 saturated red px in the changed set. Longest side 33 px (≤ 42).
- RL17: NOT ASSESSED (host flag pending).

## v2 findings, line by line

1. **Hardware, not vector.** Rail: the real Blender spun-titanium swatch, with a rounded section (dark inner edge, bright crest, falloff) and a key-light lobe that moves with lateral G. Batons: applied pink-gold, two facets that swap with the key light, a polished edge line on the lit side and a cast shadow. Main hand: faceted pink-gold lance with a day-lume insert and a cast shadow. Split hand: blued steel. Lens: polished setting all round, inner bevel line, key-light lobe on the top bevel, gear printed on the crystal underside with a black keyline (hands pass behind it). Mechanism band (cockpit): the split-seconds wheel face from the same swatch, 7-column wheel with a blued screw, angular polished clamp levers, a ruby in a pink-gold chaton with three blued screws.
2. Speed once: kept (one readout, beside the gear).
3. Catch-up signature: kept, `filmstrip_cockpit.png`.
4. **Lens rim all round:** yes (setting drawn on all four sides, the light only changes its tone). **Hood gear centring:** measured glyph centre x 1920.0 / 1920.5 / 1919.0 (01 / 02 / 06), 1920 is the lens axis (`check\gearc.mjs`).
5. **Coach labels:** removed; coach marks are unlabelled neutral-steel ticks that take their colour only while the coach band is live.
6. **Hood rim collisions:** speed at x 410 and the shot group at x 780 sit clear of the rail (rail inner edge at x ≥ 590 at that height; the shot group is outside the fan). "LAST 5 SHIFTS" label removed (the target's rings carry the meaning).
7. **DRIVER:** neutral "DRIVER" in the name zone (cockpit), test mark in the logo zone.

## Self-review (fh6-visual-review), findings and yes/no

- Glance (`check\glance_v3.txt`): gear 18.3–18.6:1 (needs 7) and speed 11.0–15.2:1 (needs 4.5), yes in all 14 frames. Lit rev track (zone at the 12 o'clock track): cockpit 3.6–7.9:1, hood 3.4–7.8:1 (needs 3), yes in 03–06. At rest (01, 02) the track is dark by design; the main hand's blade carries the read there: 9.4:1 cockpit, 9.1:1 hood (`check\glance_*_02_hand`).
- Static (`check\static_masked_<view>.txt`, 13 pictures: the 7 states plus 6 sweep states with other gears and speeds, live gear and speed boxes masked): p95 0.168 both views, max 0.344 (≤ 0.35), "structure ≤ 0.2: yes". Unmasked (`check\static_<view>.txt`) the only over-cap areas are the overlapping strokes of the live gear glyphs (N, 1–7, R) and the speed digits.
- Flash (`check\flash_<view>.txt`, 20 frames alternating 05 / 05b at 20 fps): yes. 10 Hz, 1 on / 1 off, red flash 0 px, tallest 28 px cockpit / 26 px hood (limit 42), worst 10-degree field 360 / 332 px² of 21,526.
- Stretch: 0 px not off outside the envelope plus 40 px in cockpit and hood frames; corners #000000.
- CVD (`check\cvd_03`, `cvd_04`, `cvd_05`): the stages read by position and brightness in every panel (build-up fill, amber to 12, red sector plus the white-hot inlays).
- Siblings (`check\sheet_vs_siblings.png`): reads as its own object next to T50Floodlit v4.1, PaganiHorologerie v3.1, BugattiTourbillon v2.5 and KoenigseggGyro v3.
- Cold reviewer (one run, neutral packet `A`/`B`/`C` + reference): first two things: the gear, then the speed. Recognition: "the movement of a mechanical wristwatch" (no maker named). Glance read right in both frames. Findings fixed after the run: batons flat (now faceted with edge light and shadow), rail low contrast (rounded section and key lobe), pointer thin (lance widened to 20 px with a 13 px lume insert), blued screws flat and saturated (desaturated blued steel), coach hairlines hard to read (neutral until live), shot group tiny (rings 14 / 42 px, dots 5.5–7.5 px). Not changed: the pivot is hidden below the envelope by design (the fan's centre is 640 px under the anchor), so the hands have no visible hub.

## Departures (deliberate)

- The applied baton row of v2 is removed (spec section 7); the 12 o'clock double baton stays as the shift index and the only strobe.
- The hood drops the mechanism band (column wheel, levers, wheel face) to stay inside its lower envelope.
- Hands are dimmed 50 % where they pass behind the lens; no refraction kink is drawn (radial hands meet the sector's radial edges square, so a flat crystal shows none).
- Day lume is the palette primary's place; the board shows the cream day lume.
