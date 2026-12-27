# Review request: IsochromaticLoadPath board r2 (Build IsochromaticLoadPath dash, 2026-12-16)

TJX 2026-12-16 07:47 UTC: "thats fine we might aswell spank alot out". r1 (render-svg, state 02 only) did not pass: `boards\R1_review_orch-reviewers\FINDINGS.md`, open items 1-6. r2 answers each. POSTS.md has the P1 row.

Board: `D:\FH6\dashes\isochromatic_load_path\boards\`
- **Sheet:** `r2_sheet.png`: the four states at 1:1 (envelope 1440 x 560 round the anchor 1920,1835), the benchmark (two real polariscope photos and the same maths on a disc loaded across a diameter), 4x zooms, notes.
- **Full frames (3840 x 2160, 1:1 renders):** `r2\r2_01_idle.png`, `r2_02_mid_cruise.png`, `r2_03_redline_strobe.png`, `r2_04_drift_braking.png`; envelope crops `*_env.png`; the computed field alone `*_field_plate.png`.
- **Plate:** `src\r2\plate\plate_neutral.png`, `plate_gswing.png`: Blender 5.3 Cycles board proof, the car as one laser-cut polycarbonate plate (n 1.585, 6 mm, 2.2 mm polished bevel), orthographic top view, dark field with four grazing strip lights and nothing overhead. The master comes from the asset-forge recipe after R0.
- **Penpot:** page `07 · IsochromaticLoadPath` (ids in the dash README).
- **Sources:** `src\r2\geom.py` (car plan, loads, lens cells), `render.py` (field and composite), `blender_plate.py`, `sheet.py`. Scratch tools, not in the repo.

## R1 open items
1. **Car body with a named material:** the whole car is one clear polycarbonate plate (nose, three-element front wing with endplates, tub with cockpit opening and halo pylon, sidepods with inlets, front and rear wishbones, engine cover, rear wing). Only the polished bevels catch light; the plate is scaled so its brightest glint is 0.19 relative luminance (static cap 0.20).
2. **Shaded fringe field, not stroked arcs:** every lit pixel is the dark-field intensity I = sin²(πN) of Flamant line loads, N = d1·|cos φ| / r, so the isochromatics are circles through the contact (tangent to the edge for a normal load, turned by the contact-force angle ψ otherwise). Fringes thinner than 3 px fade to their mean; N is capped at 8. The disc tile on the sheet is the same code on the benchmark.
3. **Wing numerals:** cap 21 px, #6F7D8C (relative luminance 0.199, 4.98:1 on black), above the leading edge, clear of the tub and nose.
4. **Lens-cell pills:** 13 domed lens cells cut into the wing's flap (part of the wing, not a separate row); lit cells are an emission core with fall-off spilling onto the flap (RL3).
5. **States 01, 03 and 04:** drawn, with 02.
6. **A Blender plate:** in every state; 04 uses the variant with the light rig turned 28° (lateral G swings the light along the rims).

## Rev limiter in the form
- Rest: the puck and its fan only; the flap's lenses dark.
- Build-up: lens pairs light outside-in at 0.70, 0.75, 0.80, 0.85, 0.90 and 0.95 × shift_rpm (four primary pairs, then two white), converging on the centre lens over the nose that leads to the gear.
- Shift: at shift_rpm all 13 lenses, the wing fan and the cockpit rim round the gear (the halo cue, RL20) go steady in the `shift` tint; the fan freezes at its cap.
- Limiter: only the 13 lenses strobe (10 Hz, lit on the first frame; 2 Hz breath with reduced flash). 03 shows the on-phase.
- The red zone runs shift_rpm to limiter_rpm on the leading edge, with the limiter mark at EngineMaxRpm (RL15).
- Doubt for you (RL1): the cells are a straight row, but inside the wing's own flap, which is the tach. Is that "in the form", or should the stages live only in the fan (for example the fan's colour steps) with the flap cells kept for the limiter alone?

## Physics and model
- Loads are RESEARCH §4.4 (MODEL, normalised to mg/4, clamped at 0): 04 gives FL 0.93, FR 1.59, RL 0.47, RR 1.01. The outside front shows about 6 loops, the inside rear a dim knot.
- Contact force tilt ψ from braking (60/40) or traction (driven axle), capped at atan 1.2.
- Isoclinic sweep by turning both quarter-wave plates, ε = 45° × g_lat ÷ 1.2: the background stays exactly black. In 04, ε = −36°, so dark rays cross every patch.
- Wing: load P ∝ rpm ÷ shift_rpm, with d1 = 6 × chord at shift (order 6 at the trailing edge under the puck).

## Questions
1. Is the car plate's proportion (a stylised wide plan, wing 1,096 px across, wheelbase 233 px) acceptable, or does it read as a toy?
2. Are the tyre patches (each a clear block loaded at its outer edge) too even and bright at idle? The lamp is 0.55 (rank 4) against 0.75 for the wing.
3. Is monochrome primary the default, with white-light Michel-Lévy colour as a setting (RESEARCH §9 item 3)? The sheet shows a white-light reference photo for comparison only.
