# T50Floodlit handover (draft, in progress)

Follows `program/HANDOVER_TEMPLATE.md`; filled in as the build goes. Renders and review images of this round are on the FH6 drive, `D:\FH6\dashes\t50_floodlit\renders\2026-12-16_first_build\` (the review folder is `T50Floodlit\review\`).

## Direction check

2026-12-16, first build (worktree `claude/t50-floodlit`, after the plate fix: round 3). Expectations frozen first in `D:\FH6\dashes\t50_floodlit\renders\2026-12-16_dc_expectations.md`; cold look in `2026-12-16_dc_cold_look.md`; cold-reviewer packet `cr7716\` (seed 7716, logo zone masked at 112,-73,56,56).

| Line | Answer | Evidence |
|---|---|---|
| V1 frozen expectations | yes | `2026-12-16_dc_expectations.md`, written before round 3 was opened (rounds 1 and 2 were broken renders, logged there) |
| V2 cold look, rejection patterns | yes | `2026-12-16_dc_cold_look.md`: (a) partly, (b) yes, (d) yes are findings; (c), (e) no. Note: the references were known to this chat from earlier steps, so the look was cold only for this round's render |
| V3 one fresh reviewer, findings recorded | yes | `cold-reviewer`, once; findings below |
| V4 gear or shift light in the first two | yes | "first the gear 4, second the round dial and its needle, third the speed 118" |
| V6 glance contrast | no | gear 10.2–14.5:1 and speed 13.3–14.5:1, yes in all six states; power 9.9–11.2:1 yes; lamp crescents 3.3–12.8:1 yes; dial numerals 2.0–2.1:1 against 4.5:1, no in every state (`review\glance_*`) |
| V10 fade order | yes | squint view: the gear, 118 and 104 last; numerals and labels go first (`review\glance_02_mid_cruise\02_mid_cruise_cockpit_squint.png`) |
| V13 unprompted recognition | no | "Don't know." (V13 is not fully blind: AGENTS.md reaches the subagent) |
| V14 inventory: layout, geometry, colour | no | layout and symmetry match (F1, F7, F8); scale direction and gap match (F2); face colour does not: render face median #191616 warm grey (`probe`), the board and RESEARCH §3 are a gunmetal sunburst under a cool #D6E8FF floodlight (F3); lamps are warm grey, not cool (F4); the scale shows 0–9 for the review car's 8700 rpm limiter, the real dial 0–13 (deliberate per-car scale, spec) |
| V15 coarse arrangement, both orders | yes | cold reviewer: same for R1, R2, R3 both ways round; `review\ref_sheet_blur.png` and `_swapped` |
| V16 board against render | no | `review\board_sheet.png`: the board's blue sunburst face, Eurostile numerals with block ticks outside them, `RPM x1000`, `OIL TEMP` lens, the gear ring, the left pane's tyre status and fuel and coolant bars, and the right pane's plain G meter and kW with a peak bar are missing or replaced |
| V17 materials named at glance | no | the knurl, bezel and gear cap read as machined metal; the face, the lamp lenses and the panes' content read as flat layers |
| V19 glass | NOT ASSESSED | no glass on this dash |
| V20 black floor | yes | `stretch`: 0 px outside the envelope plus 40 px; frame corners off; no rectangle edges seen in `review\stretch\02_mid_cruise_stretch8.png` |

Also measured (closing-review lines, recorded now): `static` p95 at most 0.198 (yes); `motion` idle still, 0 stalls, 1 spike at frame 10 (the pull starts: data); `flash --frames 30-41`: the two crescents 10 Hz, 3 on / 3 off, worst 10-degree field yes, strip height no (66 px against 42); 30 Hz in 689 px at the needle tip (the needle follows the 8640/8690 rpm limiter bounce) and in 91 px at the G-ball dot (the sequence's longitudinal G) are findings.

### Cold reviewer's findings

| # | Finding | Status |
|---|---|---|
| C1 | Ticks run into or through the numerals 0–4 | not fixed yet: change of round 4 |
| C2 | Numerals mid grey on dark grey, low contrast | not fixed yet: round 4 (also V6) |
| C3 | The red-zone mark reads as a "T" or "1" | not fixed yet: round 4 |
| C4 | A dark line beside the needle reads as a second needle | not fixed yet: round 4 (shadow softness and offset) |
| C5 | The gear cap looks like a vinyl record | not fixed yet: round 4 (finer spin, darker) |
| C6 | Face flat brown-grey; the real one a blue-grey sunburst with white numerals; 0–9 against 0–13 | not fixed yet: round 4 (sunburst under the cool flood); the scale stays per car |
| C7 | The unlit speed digits ("880", "892") are bright enough to read | not fixed yet: round 4 (ghosts dimmed to the real car's faint leading zeros) |
| C8 | Unlit lamp arcs look grey, not dark; no build-up order | not fixed yet: round 4 (darker smoked lens at rest); the build-up is the lamp warmth and the flood by the board, kept |
| C9 | Side panes plain boxes; unlabelled green bar and grey line; thin G target; small PEAK | not fixed yet: round 4 (the board's pane content) |
| C10 | The cluster is small in the frame | not fixed: the size and anchor are the catalog's cockpit envelope, the same for every dash |

### Decision

**Go with changes.** The concept (one floodlit dial in a knurled tube between two hooded panes, mirror symmetric) is what the board and the real car show, and the reviewer read the same layout as the real T.50 both ways round. The noes come from the first build not yet carrying the board: V6, V13, V14, V16 and V17 are fixed by drawing the board's face, scale and panes. Changes, round 4:
1. The sunburst face (`paint::Brushed`, `Grooves::Radial`, with `assets/classic/dial_sunburst_slate` where it fits) seen only where the cool #D6E8FF flood falls; the flood colour from the palette's secondary.
2. Numerals in the board's style (white, Eurostile lineage, upright, at 0.85 R) with block ticks outside them at 0.92–1.0 R; `RPM x1000` under the cap; the red zone drawn as a band, not a mark.
3. The needle's shadows softer and further from the blade; the gear cap's spin finer.
4. The unlit lamp lenses darker; the speed's ghost digits faint.
5. The panes as the board: left, tyre status, speed in its unit, fuel and coolant bars; right, the plain G meter, power with a peak bar.
6. The strobe kept within 42 px tall (the crescent's strobing span shortened); the needle held still on the limiter.

### Round 4 (2026-12-16): what the changes did
Renders `D:\FH6\dashes\t50_floodlit\renders\2026-12-16_round4\T50Floodlit\` (built at `1bbbfa1c`; the face's sunburst then moved from an upload to `assets/clusters/t50_floodlit/sunburst.png`, the same pixels from the same generator, so that two fresh builds draw the same frame in `dash_gates`), reviews under `review\`. GPU 0.244–0.369 ms per state, sequence p50 0.348 ms, p99 0.369 ms.

| Change | Result | Evidence |
|---|---|---|
| 1. Sunburst face | Fixed: board v4.1's ray table and circular grain as a 512² multiply mask over two radial floods from the lamps (the palette's `secondary` warming to `primary`; own palette `t50Floodlit`, the board's #9CC4FF and #1D57B8), so the rays show only where light falls | `02_mid_cruise_crop.png`, `h1_shift_held_crop.png` |
| 2. Numerals, ticks, labels, red zone | Fixed: block ticks per quarter thousand outside upright Oxanium numerals (0.80 R), `RPM x1000`, `OIL TEMP` lens, the red zone as an arc from the live shift rpm to the limiter (8 px, 0.95 on the limiter) | same |
| 3. Needle shadows | Fixed: two blurred shadows per lamp (core σ 1.5, penumbra σ 5), projected by the maths row | `02_mid_cruise_crop.png` |
| 4. Lamp lenses, ghost digits | Fixed: the lenses' off phase #2A2320; the speed's leading zeros at 12% (no ghost 8s) | `03_redline_strobe_crop.png`, sequence |
| 5. Panes | Fixed: left, tell-tales, tyre map (pads by heat step, temperatures when the game sends them), speed, fuel and tyre-heat bars, brake bar; right, plain G meter, power with unit, peak bar and peak figure, throttle bar | crops |
| 6. Strobe height, needle on the limiter | Fixed: `flash --frames 30-41` and the 27-frame held limiter 45–71 flag only the two crescents, 10 Hz, 3 on / 3 off, tallest 39 px (≤ 42), worst field 1,651 of 21,526 px²; the needle and the G dot no longer flash | `review\flash\`, `review\flash_held\` |

Glance (`glance`, six states): gear 13.5–16.3:1 yes; speed 5.9–7.0:1 yes; power 5.0–6.4:1 yes; right crescent 3.1–10.2:1 (graphic, 3:1) yes; numeral 5 2.2–4.1:1 **no**; the MPH unit label 2.4–3.1:1 **no**. The numerals and unit labels are static print, held under the 0.2 relative-luminance static cap (V11, the board's #777A7F); at the blur gate's 960×540 a 26 px numeral in that grey cannot reach 4.5:1 (it would need about 0.18 after the blur, the glyph's own peak is 0.19). The numerals are the scale's reference, not a readout (the needle's position and the gear carry the rank order); kept, reported as a conflict between V6 and V11.

Static (`static`, five states): p95 0.075, dimmer than the live data, yes. Areas over the cap in round 4: the pane labels (MPH, °F, HP, PEAK, 0.57–0.60), the lights tell-tale (0.206) and the RPM label (0.201): fixed after the render (the pane labels and icons in the board's label grey #75787D, the unit labels' cap 9.4 → 12, the tell-tale at 45%); re-checked on the next render. The logo zone (0.66) is the shared `label::logo_zone` (Dial variant, ink at 215/255), drawn the same on every dash: explained, not changed here. The 0.888 specks are strokes the live digits share across frames.

Stretch: nothing lit outside the elements, corners off, yes. The shift hold's 30 Hz at the needle tip (711 px) is the needle following the review data's ±30 rpm wobble at 8,500 every frame (data, V24).

Round 4c (`68e4849f`, renders `D:\FH6\dashes\t50_floodlit\renders\2026-12-16_round4c\T50Floodlit\`): GPU 0.190–0.287 ms per state, sequence p99 0.287 ms. `static`: the pane labels, tell-tale and RPM label are now under the cap; left over the cap only the shared logo zone (explained above) and live-digit specks; p95 0.075, yes. The unit labels' glance contrast falls to 1.6:1 in the board's grey (from 2.4–3.1:1 in white): like the numerals, static print under the 0.2 cap; reported with them as the V6/V11 conflict. Gear 13.5–15.8:1, speed 6.8–7.0:1, power 5.6–6.4:1 unchanged. `dash_gates` 15/15 with the new matrix row.

### Second opinion: `design:design-critique` (once, round 4c, own context, findings only)
On `02_mid_cruise_crop.png`, `h1_shift_held_crop.png`, `03_redline_strobe_crop.png` and `02_mid_cruise_cockpit.png` of round 4c.
- D1. First look: the white gear on the spun cap is read first, then the lit face and the needle; the order matches the rank order. The face reads as lit hardware (a blue floodlit sunburst inside a knurled tube), not a flat widget.
- D2. Shift and limiter are plainly different from rest and from each other: amber flood and a closed amber ring at the shift; a red lip, red ring and two white-hot crescents on the limiter.
- D3. At rest the two lamp crescents are faint against the bezel (3.1:1); the light lives in the face's flood instead. Consistent with the board; noted, not changed.
- D4. The panes are the flattest part: plain screens with thin vector icons. True to the real car's two plain screens, but they carry none of the dial's depth. The review data sends no tyre temperatures or fuel, so the left pane shows grey pads and dark bars, which reads unfinished in the stills (the pads and bars are live, `dash_gates` G2).
- D5. The logo zone's brand wordmark at 3 o'clock is 41 × 5 px and reads as a scratch, not a mark (the shared `logo_zone` Dial variant).
- D6. Four faces (Saira Condensed gear, Oxanium numerals, Michroma labels, Jost panes), as the board sets them; the panes and labels hold together.
- D7. The scale numerals and unit labels are dim grey at glance size (the V6/V11 conflict above).

### Second opinion: `design:accessibility-review` (once, round 4c; contrast, colour, flashing, motion only)
- A1. 1.4.3 / 1.4.11: gear 13.5–16.3:1, speed 5.9–7.0:1, power 5.0–6.4:1, the lamp crescents 3.1–10.2:1 (graphic) pass at the blur gate. The scale numerals (2.2–4.1:1) and unit labels (1.6:1) fail at the blur gate; they are static print under the 0.2 static cap (the V6/V11 conflict, reported). At 1:1 on the panel they are crisp large glyphs (numeral cap 26 px, Oxanium 800).
- A2. 1.4.1: colour is never the only cue. Shift: the gear ring closes and is shut (position), the flood brightens. Limiter: two white-hot crescents strobe at fixed places and the lip ring turns on (brightness, position, count). In `review\cvd\03_redline_strobe_cockpit_cvd_sheet.png` the limiter reads in every panel, luminance-only included. The tyre pads' heat steps (blue, grey, amber) also show the temperature figure when the game sends it.
- A3. 2.3.1: only the two crescents flash, 10 Hz, 3 on / 3 off, worst 10° field 1,651 of 21,526 px² (under 25%), 39 px tall; red flash area 2,127 px, the same small area. Reduced-flash mode (`crescent_level`): the crescents follow `Strobe::breath`, a 2 Hz sine between 1 − depth and 1, under 3 Hz, so no flash; the red lip and ring are steady in both modes.
- A4. Motion: `motion` on the 60-frame sequence: idle frames 6–9 still, 0 stalls, 0 spikes; every change follows the data (the needle on its spring, the G dot smoothed 80 ms, the gear's own change).

### Second opinion: `rust-review` (once, on `mod.rs` and `tools/asset-forge/src/recipes/t50_floodlit.rs`, application code)
Clippy `-D warnings` and fmt clean on both (verify job of 2026-12-16); tests 19, then 20 with the RL15/16 test.
- Must fix: none. No `unwrap`, `expect`, `panic!` or `unsafe` outside tests. Every `as` cast is on a clamped value (`scale_top` clamps to 1..=30 before `as u32`; the speed cells are clamped to 0..=999 before `as usize`), and indexing goes through `NUMERALS.get(..)`.
- Should fix: none. Every division by a packet-driven value has a floor: `top_rpm` ≥ 1,000 (`scale_top` ≥ 1), the power scale ≥ `POWER_SCALE_MIN_W`, `clamp_to_face` checks `len > 1e-3`, the lamp ramp's span is `max(1.0)`, `dt` is `max(0.0)` before the G filter.
- Allocation: `format!`, `tracing::warn!` and `Box::new` appear only in `new()` (asset paths, a load warning) and the factory; `vec!` only in the `#[cfg(test)]` sunburst generator. `dash_gates` `warm_frames_do_not_allocate` passes.
- Consider: the test-only generators (`board_rnd`, `sunburst_rays`, `sunburst_at`, `sunburst_rgba`) sit in the module body behind `#[cfg(test)]`; they could move into `mod tests`, kept where they are so the doc comment beside the ray table stays next to `RAYS_FILE`.
- Good: the geometry table `g` with the envelope check as a `const` assertion; the rev stages from `Signals` only (`RevLatch`), with RL6, RL7, RL17 tests; the sunburst is a file asset with a test that rebuilds it, so the frame is deterministic across builds.
