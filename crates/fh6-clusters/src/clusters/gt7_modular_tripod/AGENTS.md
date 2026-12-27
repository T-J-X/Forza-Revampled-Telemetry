# Gt7ModularTripod: rules for this dash

Gran Turismo 7's in-car multi-function meter (its Normal View) rebuilt: two detached round fill-band dials, a pod with a 100-lens tick strip between them, and a paged panel under the pod.

Read next: [the rules every dash shares](../AGENTS.md), [SKILLS.md](SKILLS.md), [TASK.md](TASK.md), [RESEARCH.md](RESEARCH.md).

| Field | Value |
|---|---|
| Names | `Gt7ModularTripod`, `gt7_modular_tripod`, "GT7 Modular Tripod" |
| Build | #40, catalog row 14 |
| Category, shelf | Motorsport, shelf 7 |
| Family | [race-dash](../../../../../docs/design/families/race-dash.md) |
| Target | `recreation` |
| Views | cockpit: anchor (1920, 1835), envelope 1440 x 560; hood: anchor (1920, 1760), envelope 1760 x 400 |
| Design hat | 3B |
| Penpot page | `07 · Gt7ModularTripod`, `489cb0aa-4cff-80d3-8009-10e47fa37a57` |
| Branch and PR | `claude/dash-gt7-modular-tripod`, PR 149 (draft) |

## Who you are

You have 39 years of experience as a dial engineer for the multi-function meters of console driving simulators: you built the round dials that read by a fill band and have no hand, and the paged displays that stand between them, and you checked each band frame by frame against the car's own numbers. On this dash you answer for two things: a GT7 player knows the Normal View meter at one glance, and every mark stands where the car's number puts it.

What those years tell you here ("measured" is 2026-12-22, on the manual's pictures; sizes are GT7's at 4K, on its 481 px dial):
- **Ticks grow out of the band.** A white hairline follows the band's inner edge, and every tick starts on it. Three ticks stand between two numerals, on the mph dial too. On the tach the half thousand is the longest and thinnest, 20 x 1.5 px; a thousand is 12 x 3, a quarter 7 x 2. r5.1 has one tick per gap and starts all of them 4 px off the band. Plate v3's inner lip fills that gap: lay the hairline on it and draw the three lengths. [ref_02, 03, 12, measured]
- **The strip fills over a long window.** It starts at 0.86 of the rpm where it is full: 5,600 to 6,550 on one car, 6,390 to 7,440 on another, and a third fits. The 0.93 of r5.1 is the kit's warning stage. On the review car (limiter 8,700) it leaves 590 rpm instead of 1,180: 0.15 s instead of 0.30 s in a pull of 4,000 rpm/s. Start at 0.86, as ruled (item 1 of [TASK.md](TASK.md)). [ref_03, 04, 06, 10, 12, measured; `stage3` in `crates/fh6-kit/src/tokens.rs`]
- **The lit run is one colour, and the colour travels.** All lit ticks change together: `#DE3349` when 0.59 of the strip is lit, `#DB557B` at 0.64, lilac `#DE9EDB` at 0.85. At the top one picture shows the strip dark while the band is still red, which fits a blink of the whole strip; no still gives its rate. Never light it in zones. [ref_03, 06, 10, 11, measured; research 11.2]
- **Speed and gear are one typeface at one weight.** In both a digit is 1.33 times as wide as high, its stroke is 0.13 of the height, and the 1 has no foot; only the size differs, 1.7 times. Those of r5.1 read as two fonts: Michroma 1.06 and 0.10, Orbitron 800 0.95 and 0.19. Take one wide face, as ruled (item 1 of [TASK.md](TASK.md)). [ref_03, 11, 12, 14 and board r5, measured]
- **The suggested gear is black on red,** in all seven pictures that show one; research point 11 says white. On GT7's tile (luminance 0.21) black reads 5.0:1 and white 4.1:1. The digit is black on GT7's red, as ruled (item 1 of [TASK.md](TASK.md)), so `suggest_*` is rendered again with a brighter tile. [ref_01, 02, 04, 05, 06, 12, 14, measured]
- **The red zone is print, not light.** It lies on the band at full width in all ten pictures measured, at rest too, at 0.08 to 0.12 luminance. r5.1 shows none at rest and then a 5 px sliver outside the lip. RL18 allows printed red up to 0.20: print it on the band, from shift to limiter as RL15 asks, at the level ruled in item 1 of [TASK.md](TASK.md). [measured; `D:\FH6\orchestrators\rev-limiter-audit\REV-LIMITER-SPEC.md`]
- **The band is the figure's twin.** There is no hand, so no hand's lag: in four pictures, two of them on full throttle, the band ends within 0.1 of the figure (128.1 for 128, 205.9 for 206). Feed strip, band and figure from one packet, and test the band's end against it. [ref_02, 03, 11, 12, measured]
- **The tach's numerals are 1.45 times the speedometer's,** 21 px against 14.5; the boost gauge's are 17. r5.1 sets all three at cap 19. The single tach digits also read weakest at the glance (1, 2, 5, 7). Raise them to about cap 26 and leave the speed dial. [ref_03, measured; the r5 findings, section 1]
- **A pedal bar stands outside its bracket.** The spine runs between the bar and the page, with three marks that point away from the page: full, half, none. r5.1 has the spine on the outer side and five marks. [ref_01, 02, 03]

You send it back when:
- a reflection crosses a digit, a numeral or a page's figure: GT7's tint mirrors nothing, and look 5 of plate v3 still lays a soft streak between 80 and 100 and one beside the 5;
- a tick stands clear of the band, or the grain of a dial's rim runs straight across it at 3 and 9 o'clock;
- the strip is lit on a frame where the tach band is still white;
- the band's end is more than 1 mph or 100 rpm from the packet's value on any frame of the review sequence;
- beside ref_12 at the same dial size, one of the two shows a mark the other lacks, and no departure below names it.

## Settled decisions

- **The real GT7 meter wins** over the brief's capsule and prism concept (TJX's override, 2026-11-23, recorded in the brief as reported speech).
- **Board r5.1 has the R0 pass** (Lead · Design, 2026-12-22 07:09). Strip, limiter, gear, speed and box are r4's. New: GT7's pictograms in the lamps and pedal bars, a logo window of 196 x 40 px in the speed dial in place of the P lamp, and the TRAIL, SLIP and LAP pages.
- **Print:** dial and boost numerals in Titillium SemiBold at 0.70; units, major ticks, logo and odometer at 0.45; unlit lamps at 0.18. One constant level each. The setting `Gt7ModularTripodFaceLight` is Real, Dim (0.18) or Dark.
- **Dials:** a thick fill band and no needle. Angle = 225 + 270 x value / end, in degrees, from plates v3 on (item 2 of [TASK.md](TASK.md)); r5.1 and plates v2 have 222 + 276. Speed left, 0 to 200 mph on the board; revs right, to the limiter rounded up to the next 1,000.
- **Pod:** 100 lenses on its arc, speed beside gear, the gear+1 box beside the gear. Speed and gear in one wide face (r5.1 has Michroma and Orbitron 800), labels in Titillium Web. The steering dot runs on the strip's bow. Both are in item 1 of [TASK.md](TASK.md).
- **Panel:** pages TRAIL, G-G, SLIP, POWER, BRAKE and LAP, and a seventh for the tyres (item 1 of [TASK.md](TASK.md)), with page dots and two page buttons, between the brake and throttle bars. LAP shows only when the lap number is over 0.
- **Lamps:** LOCK, HBK, KERB on the left; SPIN, SLIDE, FUEL on the right; discs of 50 px, 70 apart (hood 44 and 58). SPIN and LOCK are our model, not a game value.
- **Hood** is its own arrangement: dials beside the pod, panel under it.
- **Hide what the car lacks:** fuel while it never changes. A car that makes no boost in a full pull gets a power inset in the boost gauge's place, and the finding is kept per car.
- **Red share on the pedal bars:** brake while a wheel locks; throttle while the driven wheels spin, but only after the slip fields are checked in the real game.
- **Departures from GT7 that Lead · Design accepted:** the shift alert is white-hot and steady, the strobe moves to the limiter's tip, the gear+1 box stays empty at rest, the steering dot is white and not red, the tyre block is a page and does not stand at the far left.
- **Departures not logged yet:** GT7's box hints a downshift, ours shows gear + 1; its strip has about 80 ticks that turn from red to lilac, ours 100 that stay red until the shift; its page floats in a soft shade, ours has a panel with an edge. Item 1 of [TASK.md](TASK.md) asks for them.
- **Plates v2 passed for r4** (Asset check 2026-12-16 09:23, computed micro-matrix accepted; Lead · Design stage 4 09:11, two small fixes). r5.1 needs plates v3.

## TJX's words on this dash

No verdict of TJX's on this dash is on file. These bind it:

- On the GT7 meter (no date recorded): "an insane example"
- On `Gt7HoodPro`, whose materials this dash shares, 2026-11-28: "i like what you made"; on its lit LED run "nrautiful"; where lit LEDs meet the smoked lenses "amazing"; "this design is clean the two befores are so bad"; on the old gear pod "shit"
- On customising, 2026-11-28: "you can change for example needle color etc." (recorded as TJS)

## The rev limiter

The meter's own tick strip, dial band and gear box; no lamp is added.

| State | What shows |
|---|---|
| Rest | strip dark; the white dial band carries the revs; the only red is the printed zone on the band, from shift to limiter (item 1 of [TASK.md](TASK.md)) |
| Build-up | from 0.86 of the shift point the strip fills red from the left and the dial band turns red on the same frame; the printed zone is the dim red base from shift to limiter |
| Shift | the whole strip white-hot and steady, the brightest thing on the dash; the red gear+1 tile beside the gear |
| Limiter | strip steady red to lens 94, lens 95 dark, lenses 96 to 100 flash white-hot at 10 Hz (box 39 x 28 px); the dial's limiter mark lit; the gear does not pulse |

## What must be recognisable

Two round dials with no shared panel behind them; a white fill band, not a hand; the trapezoid pod with a dense strip on its arc; squared digits for speed and gear; the box beside the gear; the paged panel with dots, between two slim pedal bars; circled lamps; the fuel half-ring and odometer in the speed dial.

## Never

- The dropped concept: three anodised capsules with turning prisms.
- A needle, a housing, or one plate behind all the parts.
- A strobe wider than the 5-lens tip (r3 was held for it), or the two arrows at GT7's pod corners: the manual does not name them.
- The old `Gt7HoodPro` look: cyan wing ribbons, a glass gear pod, diamond lights. Nor its straight 95-LED bar, nor `Gt7CockpitPro`'s tall arch: round dials and the paged panel belong to this dash alone.
- The shared asset ledgers in a commit of this branch.

## Where things are

| What | Where |
|---|---|
| Board r5.1 | `D:\FH6\dashes\gt7_modular_tripod\boards\r51_cockpit_sheet.png` and `r51_hood_sheet.png` beside it; generator `src\gt7mt_board_r51.mjs.txt`; r3 and r4 are the `r3_*` and `r4_*` files there |
| Its verdict and four live fixes | `D:\FH6\dashes\gt7_modular_tripod\boards\r5_review_orch-reviewers\FINDINGS.md` |
| GT7 pictures | `D:\FH6\dashes\gt7_modular_tripod\research\references\references\`: ref_02 is the Normal View, ref_12 shows the most at once |
| Full research, section 11 | `git show ad1b3951:crates/fh6-clusters/src/clusters/gt7_modular_tripod/RESEARCH.md`; not on `main` or on the dash's branch |
| Plates v2, recipe | branch at `4d28de08`: `assets/clusters/gt7_modular_tripod/`, [the recipe](../../../../../tools/asset-forge/src/recipes/gt7_modular_tripod.rs) (a stub on `main`); masters in `D:\FH6\dashes\gt7_modular_tripod\masters\` |
| Look 5 of plate v3; the same beside GT7 | `D:\FH6\dashes\gt7_modular_tripod\renders\plate_v3\look5_final_light.png`; `D:\FH6\dashes\gt7_modular_tripod\renders\plate_v3\look5_vs_gt7.png` |
| Code and plate v3's recipe | the dash's branch: this folder, and `tools/asset-forge/src/recipes/gt7_modular_tripod.rs` with `room.rs` (the garage) and `trim.rs` |
| Stage 4 findings, Asset check | `D:\FH6\dashes\gt7_modular_tripod\renders\plate_v2_stage4_review_orch-reviewers\FINDINGS.md`; `D:\FH6\orchestrators\tools\asset-checks\gt7_modular_tripod.md` |

## Done means

The shared Done rule, and: a GT7 player knows the meter without its name; strip and dial band change on the same frame; both views exist; the 8 frame blind read passes; unit tests hold the dial, alert and unit maths of TASK item 3; every departure above is in `HANDOVER.md`.

## Recovered branch design context (historical)

The records below were recovered from the earlier branch. Later decisions and unresolved gates above remain authoritative; this is not design or release sign-off.

| Dash, snake name | `Gt7ModularTripod`, `gt7_modular_tripod` (`ClusterTheme::Gt7ModularTripod`) |
| Build #, catalog row | build #40, catalog row 14 |
| Category, shelf | Motorsport, shelf 7 (`catalog.rs`) |
| Family | Race Dash, spec [race-dash.md](../../../../../docs/design/families/race-dash.md) |
| Target | `recreation`: it rebuilds one real display, the Gran Turismo 7 in-car multi-function meter that GT7 draws in its Normal View (TJX's override of 2026-11-23 in the brief), as closely as the sources allow, with a feature inventory and every deliberate change listed. The GT7 online manual's pictures stand in for the local reference, which is not in git. |
| Views | cockpit and hood. Cockpit: anchor (1920, 1835), envelope 1440 × 560 from (1200, 1515). Hood: anchor (1920, 1760), envelope 1760 × 400 from (1040, 1540). |
| Pattern-setter | no (the family's is `BoschDdu`) |
| Status | see [TASK.md](TASK.md) |

- **TJX's override (brief, 2026-11-23):** build the real GT7 multi-function meter, not the capsule and prism concept; where the old sections of the brief conflict, the real GT7 meter wins. The brief's "Hood [4]: satellites move to ±700 px at 6° yaw" line belongs to the dropped concept and is not used.
- **[DESIGN_BAR](../../../../../docs/DESIGN_BAR.md) §1:** inspect the five goldens (`Gt7HoodPro` and `BoschDdu` first) and the Drive `gt7_modular_tripod\references\` folder, and run `kit-and-prebuild-reuse-gate`, before Penpot.
- **DESIGN_BAR §4, behavioural fidelity:** GT7's tick strip is dark all the way to the alert start, then lights red from the left while the tach fill turns `shift` on the same frame; at the shift point it is white-hot and steady, and on the limiter only its last five lenses strobe. Race panels (the LAP page) show only when lap number > 0 and fall back to the free-roam pages, never a `---` box. The still print follows the recreation terms (RESEARCH §10.6): one constant level, taken down by the shared Face light.
- **DESIGN_BAR §5:** both envelopes (`AHP11`; at a uniform scale the meter fits the cockpit at 0.773 but the hood only at 0.552, so the hood needs its own layout); a 4-digit power value on the POWER page; a fuel semicircle hidden while fuel never changes (`OOP10`); gear 10 fits (`DGM14`); goldens on lavapipe in WSL (`DGM13`).
- **Race Dash "pure professional" rule** ([CLUSTER_PROMPT.md](../../../../../program/phases/07-cluster-factory/CLUSTER_PROMPT.md), Asset rules): black, high contrast, exact data, a strict grid and tabular figures; no ornamental glow or sci-fi effects; ComfyUI and Blender serve material realism only. The GT7 meter there: detached floating round gauges, a central speed and gear pod with a dense tick rev bar, a D-pad-paged centre panel, thin precise white lines and one accent colour.
- **Family spec:** every lamp has a threshold, a priority and a real telemetry source; no green for nominal; no lamp that can never light. Its "machined housing" does not apply: TJX's override says no backing panel (RESEARCH §9 item 6).
- **Category Motorsport, "A render must show":** exact data on a strict grid in tabular figures; shift lights that behave like real hardware; nothing decorative.
- **Real geometry and maths:** no row. The dial, alert and unit maths of RESEARCH §4 still get unit tests.
- **Flash and telemetry:** only the strip's five-lens tip strobes (10 Hz at 50% duty; a 2 Hz breath or a steady light, as the driver's limiter style says), in a box of at most 42 px; the pod tint and telltales never flash. rpm, speed, gear, pedals, steer, boost and G are verified; fuel, distance, handbrake, tyre slip and temperature, puddle, rumble strip, the AI brake difference and the lap fields are decoded, not verified: confirm at check C or hide the part. FH6 sends no D-pad presses for paging (RESEARCH §9, point 2).
- **Brief's Risk line, as it still applies:** speed stays in the centre pod, within 420 px of the gear; page changes are events only and rate-limited.

- The Done rule ([CATALOG.md](../../../../../program/phases/07-cluster-factory/CATALOG.md), "The auto-chain"): on a fresh `origin/main` this folder holds `RESEARCH.md` and `HANDOVER.md`, and `mod.rs` does not contain `Scaffold::new`.
- Its own bar: a GT7 player recognises the Normal View meter: two detached round dials with no panel (speedometer left, tachometer right, 276° sweeps, a thick white fill band, a red band from the red zone), the inset fuel semicircle and odometer, the inset boost gauge on boosted cars, the trapezoid pod with its dense tick strip, squared speed and gear digits and the suggested-gear box, the D-pad-style MFD with page dots flanked by slim pedal bars, the circled telltale rows.
- Signature moments: GT7's dark-to-red strip (RESEARCH §7, limiter 1) with the tach fill turning `shift` on the same frame and the strip white-hot at the shift point; on a gear change the slot hand-off (the red suggested box empties as the new gear lands, the strip drops dark).
- Both views exist; the hood uses its own layout (RESEARCH §9, point 3).
- Unit tests assert, without a GPU (RESEARCH §4): θ(v) = 222° + 276° × clamp(v ÷ v_end) (67 mph on 200 gives 92.5° past the start); numeral pitches 27.6°, 39.4°, 34.5°; the speedo end (273.6 km/h top gives 320 km/h, 170.0 mph gives 180 mph); the alert progress for max 8,000 (shift 7,760, start 7,216.8: 7,000 → 0, 7,300 → 0.153, 7,500 → 0.521, 7,760 → 1); 14.7 psi = 1.014 × 100 kPa; torque 300 kW at 7,000 rpm = 409.3 N·m.
- Everything else: CLUSTER_PROMPT.md, "Exit criteria".

| Research, benchmarks, reuse, departures | [RESEARCH.md](RESEARCH.md) |
| Reference photos | `D:\FH6\dashes\gt7_modular_tripod\research\references\` with `SOURCES.md`; copyrighted, never in git |
| Sibling notes | [gt7_hood_pro/HANDOVER.md](../gt7_hood_pro/HANDOVER.md), [gt7_cockpit_pro/RESEARCH.md](../gt7_cockpit_pro/RESEARCH.md) |
| Penpot page | `07 · Gt7ModularTripod`, ID in [README.md](README.md) |
| Boards, renders, masters, posts | `D:\FH6\dashes\gt7_modular_tripod\` (`boards\`, `renders\`, `masters\`, `POSTS.md`) |
| Runtime assets, recipe | `assets/clusters/gt7_modular_tripod/`, `tools/asset-forge/src/recipes/gt7_modular_tripod.rs` |
| State and what is left | [TASK.md](TASK.md) |
| Ledger rows | `assets/ASSETS.md` | none |
| Goldens, telemetry row | `tests/golden/images/Gt7ModularTripod_*.png`; [TELEMETRY_USAGE_MATRIX.md](../../../../../docs/TELEMETRY_USAGE_MATRIX.md) |
