# HANDOVER: Dash · GlyphDotMatrix (catalog row 6, build #21)

Draft, written as the work goes. Branch `claude/glyph-dot-matrix-build`, draft PR #163.

## Direction check

### Frozen expectations (written 2026-12-16, after the first render ran and before the review steps)

Honest note for V1: before writing these I had opened three renders of this round to confirm the first build ran (`02_mid_cruise_crop.png`, `h1_shift_held_crop.png`, `sequence/frame_32.png`). The cockpit composite, its mirror, its luminance view and every other render were opened only after this section was written.

Rank order (spec.md, brief): 1 the gear module and the super-dots, one rev instrument; 2 the speed package; 3 the 64 × 3 rev bar with its scale; 4 the dyno; 5 boost, DRIVE, logo zone, labels and the housings.

Feature inventory. The target is `concept`; the benchmark is the 1980s LED dot-matrix part (HP HDSP-2000 family, 5 × 7 modules, scoreboards; RESEARCH.md §1), drawn to board r6. Tolerance per line:

| # | Line | Reference value | Tolerance |
|---|---|---|---|
| F1 | Gear cell | 5 × 7 lenses at 30 px pitch, 150 × 210 px, centred on X 1920 | ±2 px |
| F2 | Gear lens | d 24 px | ≥ 24 px |
| F3 | Speed | HDSP 4-character package 376 × 160 at (2036, 1700), 5 × 7 dice at 14 px pitch, die 11.5 px, up to 3 lit characters | ±2 px |
| F4 | Rev bar | 64 × 3 lenses at 18 px pitch, span 1,152 px (X 1346 to 2480), brake row under it, red from the shift column | ±2 px; red column = the column holding shift_rpm |
| F5 | Super-dots | 11 lenses, pitch 72, d 30, Y 1552 | ±2 px |
| F6 | Dyno | 64 bins, 22 rows at 8 px, dots at or under 0.30 relative luminance, no glow | ≤ 0.30 |
| F7 | LED colours | yellow sRGB (250, 197, 36), HE red (255, 42, 20) | ±8 per channel on the lit core's body |
| F8 | Unlit wells | only inside cells and tracks, no field grid | none outside |
| F9 | Static parts | ≤ 0.20 relative luminance p95 | ≤ 0.20 |
| F10 | Light | every lit dot has a hot core and a halo; unlit lenses are dark domed wells, not grey beads | — |

Key frames: the data reaches the limiter at frame 29 or 30; the strobe runs 30 to 41 (10 Hz: 3 frames on, 3 off, lit on its first frame); the gear changes 3 → 4 at frame 42 and the new glyph is there on that frame.

Blur levels: the tool's defaults (960 × 540, sigma 1.5, and its squint view), kept for the closing review.

TJX's rejection patterns, each checked on a named crop: (a) nothing like the real display (here: the period LED part); (b) faint textures on vector shapes, materials that show only at 2×; (c) one slab with blobs stuck on, or a backing panel the real part lacks; (d) flat modern widgets, not "2027 future"; (e) murky glass (no glass dash: the contrast filter is a tint over the windows only).

### Cold look (after the freeze: `02_mid_cruise_cockpit.png` at full frame, its mirror `review/02_cockpit_mirror.png` and its luminance view `review/02_mid_cruise_cockpit_luminance.png`)

The cluster sits low in the steering-column gap over black. My eye goes first to a large yellow dot-matrix "4" in a dark rectangular module at the centre, then to "118" in smaller yellow square dots in a framed package to its right with "mph" under it, then to a long three-row bar of round yellow dots, lit to just past "5" on a printed 1 to 8 scale, with three dim red columns at its right end. Above the gear runs a grey strip of eleven dark round sockets, none lit. On the left there are "BST" over a short dot column with two dots lit, a dotted baseline and the legend "POWER • TORQUE ○ LEARNED AT FULL THROTTLE"; the area above the baseline is empty. On the right there are a small grey "PORSCHE" wordmark and "DRIVE" over "FWD" in square yellow dots. The lit dots read as lit lenses with a hot centre and a glow; the gear and bar housings read as dark grey tiles, and the strip above the gear reads as a flat grey bar. In the luminance view, the gear and the speed are the brightest masses, the bar body is mid grey, and the labels are dim.

Premortem (the likeliest reason TJX rejects it): "the shift strip is a grey plastic bar with empty rings, the housings are flat tiles, and half the left side is empty until you have done a pull."

Rejection patterns:
- (a) Nothing like the real part: no. The speed package matches the lit HDSP photos (R1, R2) and the cold reviewer said so. Crop: `review/02_cockpit_mirror.png`.
- (b) Faint textures, materials only at 2×: yes for the lamp strip. At 3× it is a flat grey bar with plain round sockets: no dome, no lens dye, no specular (`review/lamps_unlit_3x.png`). The gear housing's texture also shows only on zoom.
- (c) One slab with blobs stuck on: no. These are separate period parts on black with no backing panel.
- (d) Flat modern widgets: no for the lit light (lenses with cores and halos); yes for the unlit lamp strip (see b).
- (e) Murky glass: does not apply; there is no glass. The filter is a tint over the windows only.

### Cold reviewer (one run on 2026-12-16 before 10:30 UTC, seed 2161, logo zone masked; R1 `ref_07_hdsp2010_display_lit`, R2 `ref_26_ia_yellowhpdisplay`, R3 `ref_30_nothing_phone3_glyph_matrix_1`)

- Five-second test: first the "4", second the "118", third the three-row rev bar. Purpose: "a driver's instrument cluster that shows gear, speed and rpm on a bar, with boost, brake and drivetrain readouts and a power/torque trace."
- Unprompted recognition: "don't know."
- Blind read against `mockups/GlyphDotMatrix/review/blind_key_2161.txt`: gear right on 8 of 8 frames; speed within 1 on 8 of 8; rpm zone right on 7 of 8 (frame 52 at 79% read as high); shift lights as shown on every frame (frame 31 is the strobe's off phase, read as dark).
- References: the layout differs from R1 to R3 both ways round (they are single parts, not clusters). The speed module is "close to R1" and "like R2".

Findings, and what happens to each:
1. The red gear numeral at the shift point and on the limiter is harder to read. **Fixing (fix 1).** The glance gate confirms it: 4.0:1 in `03_redline_strobe` against the 7:1 needed. The gear now keeps the display colour in every state, and the RL20 cue at the gear is its window rim lit steady in the shift colour (`draw_gear_rim`). Re-render pending: `renders/2026-12-16_dc_fix1/`.
2. The unlit shift strip is "a flat grey bar with plain round sockets". **Fixing (fix 2, assets).** It needs a lamp-strip v2 render in Blender with domed lenses in HE-red dye, a darker body and a specular from the studio key. This goes to orch-retro, then Tools · Blender and Tools · Asset check.
3. The gear housing is "a plain lighter-grey rounded slab with only a faint texture". **Fixing (fix 2, same asset round):** a deeper bevel and an epoxy face that reads without zoom.
4. Mixed dot shapes (round gear and bar lenses, square speed dice and DRIVE cells). **Not fixed, deliberate.** These are different period parts: discrete 5 × 7 lens modules and scoreboard lamps against the HDSP's square dice under a magnifier (R1, R2). `GlyphDotMatrixDie round` gives one family for those who want it.
5. The speed is right-aligned with an empty first cell. **Not fixed, deliberate.** The HDSP shows leading blanks, and fixed digit places keep a digit from jumping.
6. Small static labels, and a long legend. **Not fixed at this point.** The sizes are static print under the 0.20 cap (rank 5); this is answered at the closing review against V8.
7. The dyno is the same colour as the gear and leaves an empty area before the first pull. **Not fixed, concept.** The self-drawing dyno is the signature; its dots sit at 0.28 luminance with no glow. The empty sheet with its baseline is the honest state for a car not yet learned. A placeholder curve would be fake data.
8. The red columns past "8" have no numeral. **Not fixed.** 9 is above the 8,700 limiter, and the red dye marks the zone.
9. The outside-in lamp fill did not read as converging in one still. **Not fixed.** The four held states show it (`h1_shift_held`). Checked again at the closing review against RL4.
10, 11. Cluster size in the frame, and the photo backdrop. These are properties of the review composite, not findings about the dash.

### Measurements (2026-12-16, after the freeze; outputs in `review/`)

- `glance` (cockpit composites): gear 8.8:1, 8.7:1, **4.0:1 (no, fix 1)** and 8.0:1; speed 5.9, 6.9, 6.8 and 6.6:1 (all yes). The lamps pass at 4.5:1 and 9.0:1 when lit, and the bar passes at 3.4 to 3.8:1 when lit. Both read 1.2 to 1.3:1 when unlit, because they carry no information then.
- `flash --frames 30-41`: 11 lamp areas, each 10.0 Hz at 3 on / 3 off with no range; the worst 10° field holds 7,980 of 21,526 px² (yes); the strip height is 42 px (yes); nothing else flashes. Rates from 3 to 6 Hz and the one-second count: NOT ASSESSED (the hold is 12 frames).
- `motion`: idle frames 6 to 9 are still (yes). There are 5 spikes and 1 stall (frame 57) to explain at the closing review (bar columns and dyno bins stepping; the speed hysteresis holding at 57).
- `static` (4 states, logo masked): p95 at or under 0.2 (yes), and the static parts are dimmer than the live data (yes); the brightest static areas are the labels at 0.171.
- `stretch` (02 full frame): 0 px not off outside the envelope plus 40 px (yes).
- `cvd`: the luminance view keeps gear, speed and bar order. The red zone reads by position (the columns past the shift point).
- Before and after: `review/before_after_02.png` (before = main's scaffold golden from `D:\FH6\dashes\glyph_dot_matrix\renders\goldens-main\`, since this chat started on a fresh branch).
- GPU: p99 0.262 ms over the 60-frame sequence (budget 0.5 ms).

### DC answers

- V1: **no**. Three renders were opened before the freeze (said above). The composite, the mirror, the luminance view and every measurement came after it.
- V2: yes (above).
- V3: yes. One run; each finding is recorded with what happens to it.
- V4: yes. The gear was first.
- V6: **no** in `03_redline_strobe` (gear 4.0:1). Fix 1 is in code and the re-render is pending.
- V10: yes. In the squint view (`review/glance_02_mid_cruise/…_squint.png`) the labels go first, then the bar; the gear and the speed are the last masses.
- V13: **no**. "Don't know." The reviewer did describe "yellow dot-matrix" modules and matched the speed package to R1 and R2 once shown. For a concept dash with a period part as its benchmark, I read this as the technology recognised but the part not named. It does not reject the concept.
- V14: layout, geometry and colour. F1 to F5 sit at the board r6 / `geom.rs` values, checked by the unit tests (`geom::tests`, gear cell 150 × 210 centred on X 1920, bar 1,152 px). F6 ≤ 0.30 by code (`DYNO_LUM` 0.28). F7 to F10 are measured with `probe` at the closing review.
- V15: NOT ASSESSED against a frontal reference cluster: the benchmark is a single part, not a cluster layout. At part level, the speed package against R1 and R2 is the same arrangement (cold reviewer, step 4).
- V16: NOT ASSESSED: no 3840 × 2160 board PNG was saved in this chat. Board r6 is orch-retro's (`D:\FH6\orchestrators\orch-retro\board-generators\glyph_board_r6.mjs`). The render is richer than the scaffold before.
- V17: **no** for the lamp strip and the gear housing (fix 2). The speed package reads as ceramic with pads, and the bar strip as dark housings.
- V19: does not apply (no glass).
- V20: yes.

### Decision: go with changes

The concept holds: the gear is read first, the blind read is correct, the period part is recognised once shown, and flash, static and black floor are clean. The changes:
1. The gear stays in the display colour, and the RL20 cue is a lit window rim (code done, re-render pending; the board change is requested from orch-retro, because the review loop starts fixes on the board).
2. Lamp strip v2 and gear housing v2 in Blender (domed HE-red-dyed lenses, darker body, specular; a deeper bevel and an epoxy face), through Tools · Asset check before use.

design:design-critique and the AHP / OOP / DGM direction-check lines run once on the render after fix 1, so they judge the look that will carry on.

## R8 board, 23 December 2026

R0 requested on the existing page `07 · GlyphDotMatrix`, ID `b568ed3f-64cd-806f-8008-fd9fe6b662c9`. The pitch, flush discs and palette still await a verdict. The physical plate comes next. R7 stays in the branch. The three-mode limiter fix at c9b2488e passed [the branch checks](https://github.com/T-J-X/Forza-Revampled-Telemetry/actions/runs/51270949718).

The archive under `boards/r8_codex` contains the drawing in `board250.mjs`, 28 originals in `proof250` and saved Penpot exports in `penpot215/optics250`. Each exported frame agreed at every pixel. The 301 layers reuse 88 distinct media items. Six comparison layers sit in `270fe0da-cd70-80ca-8009-23c19d99c710`. See `review/R0.md` there for the printed checks. The two cruise speeds read 6.0 and 5.5. Lowest across 26 lit frames were 7.4 for gear and 4.7 for speed. The weakest legend was POWER at 2.5. The white warning is confined to a single 36 × 18 px region on both palettes. A car with no shift cue keeps the end bank dark.

The independent look led to cooler unlit silicon, darker contacts and separate ink samples. In the earlier blind read, eight of eight gear, speed and unit readings were correct. The braking frame was called mid, so the rev score was seven. Recheck the end zone on the new physical build. The five jumps and single repeat in the first animation and the three jumps and four repeats in R7 are documented in `review/codex-20261223/r7-diagnostics/REPORT.md`. In particular the removed lamp strip caused the jumps at 51 and 56. The steady frames at 29, 46, 47 and 57 in R7 retained the displayed speed, lit columns, gear and plotted cell. Those images predate the limiter fix.

| State | Penpot board | Layers |
|---|---|---:|
| `yellow_01_rest` | `270fe0da-cd70-80ca-8009-23b98ab8ce96` | 10 |
| `yellow_02_mid_cruise` | `270fe0da-cd70-80ca-8009-23b9c49fa100` | 11 |
| `yellow_03_build_up` | `270fe0da-cd70-80ca-8009-23b9d9fd6587` | 11 |
| `yellow_03b_last_before` | `270fe0da-cd70-80ca-8009-23b9efd85466` | 11 |
| `yellow_04_shift` | `270fe0da-cd70-80ca-8009-23ba0477702b` | 11 |
| `yellow_05_limiter` | `270fe0da-cd70-80ca-8009-23ba193551bd` | 11 |
| `yellow_05b_limiter_off` | `270fe0da-cd70-80ca-8009-23ba2e27fdc9` | 11 |
| `yellow_06_drift` | `270fe0da-cd70-80ca-8009-23ba445cb12f` | 10 |
| `yellow_07_eighth` | `270fe0da-cd70-80ca-8009-23ba5be9afd3` | 11 |
| `yellow_08_no_cue` | `270fe0da-cd70-80ca-8009-23ba6eb5cb3e` | 11 |
| `yellow_09_unlit` | `270fe0da-cd70-80ca-8009-23ba8124c433` | 10 |
| `amber_01_rest` | `270fe0da-cd70-80ca-8009-23ba944d3960` | 10 |
| `amber_02_mid_cruise` | `270fe0da-cd70-80ca-8009-23baa7f69eb0` | 11 |
| `amber_03_build_up` | `270fe0da-cd70-80ca-8009-23babab509bf` | 11 |
| `amber_03b_last_before` | `270fe0da-cd70-80ca-8009-23bacd7c58a6` | 11 |
| `amber_04_shift` | `270fe0da-cd70-80ca-8009-23bae1e699fe` | 11 |
| `amber_05_limiter` | `270fe0da-cd70-80ca-8009-23baf6384ec3` | 11 |
| `amber_05b_limiter_off` | `270fe0da-cd70-80ca-8009-23bb08d548e4` | 11 |
| `amber_06_drift` | `270fe0da-cd70-80ca-8009-23bb1ab97317` | 10 |
| `amber_07_eighth` | `270fe0da-cd70-80ca-8009-23bb2df9aff4` | 11 |
| `amber_08_no_cue` | `270fe0da-cd70-80ca-8009-23bb4100c9a5` | 11 |
| `amber_09_unlit` | `270fe0da-cd70-80ca-8009-23bb53511407` | 10 |
| `review_00` | `270fe0da-cd70-80ca-8009-23bb650f039c` | 10 |
| `review_18` | `270fe0da-cd70-80ca-8009-23bb77930e64` | 11 |
| `review_22` | `270fe0da-cd70-80ca-8009-23bb8b63a2e7` | 11 |
| `review_44` | `270fe0da-cd70-80ca-8009-23bb9e628448` | 11 |
| `review_45` | `270fe0da-cd70-80ca-8009-23bbb14ae250` | 11 |
| `review_59` | `270fe0da-cd70-80ca-8009-23bbc4081917` | 11 |
