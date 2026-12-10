# Rattrapante Sector (`RattrapanteSector`): spec (board v2)

Rewritten to board v2 (orch-hypercar, 2026-12-09; board `D:\FH6\dashes\rattrapante_sector\boards\v2\`, departures in `RESEARCH.md`, "Board v2 and its departures"). The catalog row (CATALOG.md, row 36) still holds the original brief; where this file differs from it, this file wins until the catalog is updated.

- **Category:** Hypercar · **Target:** `concept` · **Kind:** new · **View:** cockpit+hood
- **Family:** Classic Analog (Design Council 3B), spec [docs/design/families/classic-analog.md](../../../../../docs/design/families/classic-analog.md)

**Concept.** A split-seconds (rattrapante) chronograph opened into a 110 deg sector. Two long hands rise from a hidden pivot; a chapter rail of spun titanium spans the binnacle. No named car.

**Geometry.**
- Cockpit: pivot 640 px below the anchor (1920, 1835), rail centre R 873 (chapter arc R 878 including its width), +-54.9 deg, 8 px wide. Hood: pivot 644, rail R 839 (arc R 844), +-54.9 deg, inside 1760x400.
- Scale: idle to shift spans -55 to 0 deg; shift to the limiter opens out to +20 deg. About 11 px per 100 rpm on a 9000 rpm car (the density follows the car's range). 12 o'clock is `Signals.shift_rpm` (limiter x `ShiftPointPct`, default 0.97).
- Hands end at R 862 (cockpit), start at the envelope floor and fade in over 90 px; sweep -55 to +20 deg; 13 px wide at the widest, hairline 3 px.
- Batons: 15 on a straight chord 760 px wide (hood 700), 30 px tall (hood 18), 12 px wide (centre 24; hood 16 and 28). Nothing is clipped to fit.

**Ranks.**
1. Gear: Saira Condensed 800, cap 210 (hood 160), under an uncoated sapphire window (320x210, hood 250x150) with a flat top that follows a chord of the fan. Optical glass per `docs/specs/optics.md`: no fill (8.8/255 when drawn), no painted crescent, one 1 px rim at 0.35 opacity on the key-light side. The hands pass behind it.
2. Speed: tabular Saira Condensed 600, cap 100 (hood 80), in the right wing; unit "km/h" in Jost 500 20 px.
3. Main hand (pink-gold lance, lume insert in the palette `primary`) and the split hand (blued hairline, accent, no bloom).
4. Shot group: the last five shift deltas, dots r 8, label "LAST 5 SHIFTS" Jost 500 20 px.
5. Titanium rail, 56x56 logo zone (brand emblem, or the driver's name in Michroma 20 px) and the mechanism band.

**Signature moment: catch-up.** On an upshift the split hand freezes at the rpm where the gear changed; the clamp jaws close on the wheel and the column wheel steps (twice per shift). A 26 px band across the chapter track fills between the frozen hand and 12 o'clock: go within +-100 rpm, caution within +-300, warning beyond; its length carries the same message as its colour. After a 1.2 s hold the split hand catches up on the `snap` spring (90% in 63 ms, no overshoot), the jaws open and the delta lands as a dot in the shot group. At the limiter only the baton chord strobes and the main hand's lume burns a steady shift colour. At idle both hands sit superimposed (the hairline over a black halo so two parts read). Ruler labels -300, -100 and +100 are shown once; there is no +300 tick (unreachable above 12).

**Mechanism band.** A segment of the split-seconds wheel (R 515, hood 520; 81 teeth at 0.9 deg) above a bridge line; two clamp jaws closed on its rim when held; a seven-pillar column wheel with a blued screw (board choice, L001.1 count unconfirmed); a dark synthetic ruby in a gold chaton. Static parts stay at or below 0.20 relative luminance.

**Light.** The key light is at -135 deg plus 25 x 0.67 x lateral G (gLat 1.0 gives -118 deg). It moves the hand facets and shadow, the window rim, a 120 px tangential highlight on the rail (peak 0.45) and the baton facets. One red zone (4 px) on the chapter track from shift to the limiter; no other standing red.

**Telemetry.** rpm drives the main hand (needle spring with feed-forward) and the baton thresholds. A gear-increment edge, with the rpm from the frame before the drop, captures the split hand; the clutch byte confirms a real shift (unconfirmed in automatic: the rpm drop replaces it). Downshifts are optional (rev-match blip against a per-gear table, a fixed [f32; 10] learned live). The last five deltas live in a fixed [f32; 5] ring buffer. Lateral G drives the light. All fields are already decoded.

**Assets.** Mostly procedural (SDF hands, rail, batons, window; MSDF atlases for Saira Condensed, Jost and Michroma). Blender parts, to replace the flat fills before board v3: spun-titanium rail swatch, toothed wheel, two clamp jaws, column wheel with blued screw, ruby chaton, faceted baton, lance hand with lume insert, blued needle (list with sizes in `RESEARCH.md`).

**Type.** Saira Condensed 800 (gear), Saira Condensed 600 (speed), Jost 500 (numerals and labels, 20 px minimum), Michroma 400 (name only, 20 px). All OFL, all in `assets/fonts`.

**Risk and performance.** Hands about 900 px long: they start at the envelope floor and fade in, end inside the fan, and the split hand stays a 3 px hairline so the coach is never mistaken for the live reading. SDF only, est. 0.12 ms.
