# Drift Glass: handover

Catalog row 5 · `ClusterTheme::DriftGlass` · Motorsport · Modern Digital 2027 family · cockpit · target `concept`. Thread: `Build DriftGlass dash`. Branch `claude/project-thread-jqvmgb`.

Status: board v8.5 is with the reviewers (2026-12-22, `TASK.md`). The direction check and the work log below belong to v3, which TJX rejected on 2026-12-09; v8 gets its own frozen expectations before its first render. The other sections are filled at the closing review.

## Direction check

### Frozen expectations (written 2026-11-29 before the first render existed)

Written before `preview-export` had ever rendered this module (the first build had compiled and passed its unit tests, nothing more). Later answers never edit this section; a changed tolerance is logged below it with its reason first.

**Rank order.** 1: the LED bar (the shift light) and the gear. 2: the live angle (the palette's primary while sliding) and the speed. 3: the judge's window (the car and its two drift lines). 4: the angle trace and the result card. 5: labels, rules, the trace's scale, the logo, the driver's name.

**Feature inventory of the real displays** (`RESEARCH.md` §15.2; references R1 to R8 and photos 22 to 41 in the Drive `references\` folder), each with the render's tolerance:

| # | Real display and feature | Reference value | Tolerance in the render |
|---|---|---|---|
| F1 | Race-dash shift lights (MoTeC C127, Mercedes-AMG F1, Haltech iC-7): a straight row of discrete LEDs in their own housing above the screen | 14 to 16 LEDs, one straight line, a separate physical part | 15 LEDs, centres on one line (±0.5 px), pitch 62, the housing rendered hardware (Blender), unlit lenses dark |
| F2 | Their per-LED steps and shift behaviour (MoTeC, AiM): green → amber → red, the whole row one colour at the shift point, the row flashing at the limiter | colour order go, caution, warning; one colour at the shift rpm; flash at the limiter | steps fill outside-in in pairs from LEDs 2/14 (3 green, 3 amber, 1 red with the tokens' stages 0.75 / 0.85 / 0.93 of a shift point at 0.97 of the limiter); hues within 10° of the tokens' go, caution and warning; the palette's `shift` at the shift point; at the limiter the inner 13 flash on equal whole frames (3 on / 3 off at 60 Hz), the outer pair steady |
| F3 | Warnings taking over the same LEDs (MoTeC SLM-C, AEM CD-7) | end LEDs as warning lamps | LED 1 SPIN and LED 15 over-rotation in `caution`, winning over the shift stages |
| F4 | The gear as the one oversized figure, no frame (R5) | the largest glyph on the screen | Saira Condensed 800 at size 300 (cap ≈ 210 px), centred on X 1920 ±2 px, nothing round it |
| F5 | DriftBox's label-bar tiles (R1): label over a rule over the value, condensed bold figures, PEAK under the angle | SPEED · ANGLE · PEAK | each tile: label, 1 px rule, value right-aligned to the tile edge ±3 px; tabular digits; the angle signed (left negative) with a degree sign; `PEAK nn°` under the angle during a slide and 1.5 s after it |
| F6 | Formula Drift 2026 judging view (R2, Race Data Labs UDSM): the car top-down with its body drift line and wheelbase drift line as bands behind it, a hatched No-Go zone | car turned by β against travel; two bands; hatch | car turned by β ±1° (protractor) with travel up the window; body band width at the car 2 × (4.5 |sin β| + 1.9 |cos β|) / 2 × 22 px ±2 px (82 px at 27°, 45 px at 1°); wheelbase line dashed inside it; the path bends to the side of the turn; a kerb hatch where a rear wheel's rumble flag is set |
| F7 | The UDSM review tool's angle trace (R2) | a thin trace over time | 6 s across 340 px, ±90° (right-hand up), the run's peak ticked, a dot at now |
| F8 | BMW M Drift Analyser's result card (R3) | Next / Best drift: angle, duration, distance (and stars) | LAST and BEST rows with peak, time, length and score (the score replaces the stars); empty until the first scored run |
| F9 | Track modes remove (R6), credible numerals (R7) | dark and sparse; steady tabular figures | white figures on black; primary only for the live angle and the line's edges; `caution` only for SPIN, over-rotation and the kerb; red only for the limiter stage; no glow except the LEDs' own |

**Layout against the board.** Every zone at the v3 board's place (`BOARD.md`) within ±3 px, read from the board's own text boxes (Penpot `07 · DriftGlass`, boards `… · v3`).

**The four review states, as the telemetry sets them** (`fh6_clusters::review::STATES`; limiter 8700, shift point 8439, the first step at 6329):

| State | Expect |
|---|---|
| `01_idle` | N, speed 0; bar dark; angle `0°` dimmed; the car still and no drift lines; flat trace; no card |
| `02_mid_cruise` | 4th, 118 mph in the shown unit; rpm 5200 under the first step, bar dark; β −1° (angle `−1°` dimmed); a straight band about 45 px wide; flat trace |
| `03_redline_strobe` | 5th, 152 mph; rpm 8680 at the limiter: the warm-up's last frame lands in the strobe's on phase, so all 15 LEDs in `shift` |
| `04_drift_braking` | 3rd, 74 mph; rpm 7100: three steps, LEDs 2 to 4 and 12 to 14 green; β −27°: angle `−27°` in primary, `PEAK 27°`; the car turned 27° nose-left; band about 82 px wide bending left; brake lights on (brake 0.62); the trace stepping down to −27° at its right end with the peak ticked; no card (no run has finished) |

**Key frames of the sequence** (`review::sequence_frame`, straight line, β 0): 0 to 9 idle and still; 10 to 29 the pull in 3rd, the steps lighting as the rpm crosses 6329, 6631, 6932, 7233, 7535, 7836 and 8138; frame 27 (8492 rpm) at the shift point, all 15 steady in `shift`; frame 28 (8628) reaches the limiter: the flash starts lit and runs to frame 41 with equal 3 / 3 phases, the outer pair steady; frame 42 the upshift to 4th with the rpm still reading 8600: the bar dark over the new gear (DGM14), the new gear legible at once, its motion done within 6 frames; frame 43 (7510) the bar back on four steps; 45 to 59 the pull in 4th refilling it.

**Blur levels.** The tokens' blur gate (960 × 540, σ 1.5) and the tool's squint view, the same at both review points.

**TJX's rejection patterns to check against named crops.** (a) nothing like the real displays it follows (DriftBox, UDSM, race-dash LED bars); (b) faint textures on vector shapes, or materials that show only at 2×; (c) one slab with blobs stuck on, or a backing panel the real displays lack; (d) flat modern widgets instead of the "2027 future" bar; (e) murky, tinted or frosted glass (the window's cover glass must stay clear); and the v2 verdict "too ai": no glossy visor, no hexagon, no neon cyan with lime at hero size, no light pipe, no symmetric everything-on layout. Then TV1 to TV6 of `tjx-verdicts.md`.

**What the review states cannot show, logged now.** The result card (F8) needs a finished run, which no review state has: it is checked on a render driven through a scored slide, or NOT ASSESSED at the direction check with that reason. The kerb hatch and the smoke need the rumble and tyre-slip fields, which the review packets leave at zero: the same.

## Work log

- 2026-11-29, paused for usage staggering (coordinator: "Pace, 3 at once"; TJX: "stagger them").
  - **Where it stopped:** first build committed (25 `drift_glass` tests pass). The release builds of `preview-export` and `visual-review` are done, copied to `E:\fh6-scratch\slot-8-drift\bin\`.
  - **Not run yet:** no render; the local GPU job was cancelled before its turn.
  - **`dash_gates`:** was still running at the pause, so its result is partial (the lines so far pass). The output is in `E:\fh6-scratch\slot-8-drift\dash_gates.txt`; rerun it to confirm the DriftGlass matrix row.
  - **Next step:** in the Group C cargo window (minutes :20–:29 and :50–:59 UTC), finish `cargo test -p fh6-clusters --test dash_gates`. Then render: `gpu-lock run --thread "Build DriftGlass dash" --job "preview-export DriftGlass first build" --minutes 20 -- E:/fh6-scratch/slot-8-drift/bin/preview-export.exe --cluster DriftGlass`. Then the direction check from the frozen expectations above (the full step list is in PR 24's description).
  - `dash_gates` finished after the pause: 9 passed, 1 failed. The failure was the matrix row: `race_progress` (distance travelled) shows only in a finished slide's LEN, and no probe finishes a slide. The row now holds the observed set; `dash_gates` must be rerun on restart to confirm it.
- 2026-11-29 ~01:10 UTC: resumed in the stagger wave, then paused again (TJX: "Back to 3").
  - Merged `origin/main` (e6c2c5e). The logo zone now follows the shared `LogoZone` setting: Name shows the name in the zone, Both keeps the brand in the zone and puts the name on the line over the card, Brand shows no name line. `BOARD.md` is updated.
  - **Not compiled since the merge:** the scheduled build, render and tests were cancelled before they started.
  - **Next step:** in the Group C window, `cargo build --release -p preview-export -p visual-review` (fix anything the merge or the `LogoZone` change broke), then `cargo test -p fh6-clusters --lib drift_glass`, `cargo test -p fh6-clusters --test dash_gates`, and the render (`gpu-lock run ... preview-export.exe --cluster DriftGlass`). Then the direction check.
