# HANDOVER: Dash · Gt7CockpitPro (catalog row 22, Motorsport)

Thread "Build Gt7CockpitPro dash", branch `claude/dash-gt7-cockpit-pro-23c7d6`, draft PR #121. Findings and yes/no answers only: there are no scores here. Full working notes are on the FH6 drive: `D:\FH6\dashes\gt7_cockpit_pro\review\closing.md` (visual review) and `review\skills.md` (the four audit skills and rust-review).

## Exit criteria (from `program/phases/07-cluster-factory/CLUSTER_PROMPT.md`)
- The introduction was posted, and the thread is not archived: **yes**.
- `RESEARCH.md` is written, with sources, the five-golden notes and the KPR1–KPR5 inventory: **yes** (§10, §11.2, §11.3).
- The Penpot page `07 · Gt7CockpitPro` has 4 states plus the held and hand-off boards, with IDs in `README.md` and below: **yes**.
- One bespoke ComfyUI asset and one bespoke Blender asset are used: **yes**. The ComfyUI forged carbon (Tools · ComfyUI's shared scrim tile v3b, restyled by SDXL at native 4096 px) is rendered into the Blender plate as GT7's pod face, with each flake's own fibre sheen, under frosted Liquid Glass (TJX, 2026-12-09, quoted below).
- `HISTORY.md` and `TASK.md` are current: **yes** at this commit.
- The module is complete with no TODOs, and the goldens pass: **yes**. Goldens r12 were written on lavapipe, checked twice and rewritten byte-identical (`958d3262`).
- The 4K renders, the 60-frame sequence and the product page are in `mockups/Gt7CockpitPro/`: **yes**.
- The live bench report and the GPU time are recorded below: **yes**.
- The direction check was posted: **yes**. orch-motorsport has not answered yet (see below).
- The closing review: below. The no lines are reported.
- The six-lead panel: pending, through orch-motorsport (`READY FOR GATE`).
- Merge: pending, by AGENTS.md rule 16.

## What was built
- **The readout.** GT7's Cockpit View readout, done as 2027 hardware: speed | divider | gear on the centre line (GT7's order and its hood dash's faces), and the suggested-gear tile right of the gear.
- **The arch.** A 95-LED arch is both the rev scale and the shift lights (TJX 2026-12-09: "built into the aesthetic instead of just dots"). It sits over a Blender plate: a black-glass carrier, a brushed-steel lip and smoked lenses.
- **Around it.**
  - the steering dot on its rail above the crest;
  - brake and throttle slots;
  - a G puck with a total-g readout;
  - a SLIDE lamp;
  - power in hp or kW;
  - a 0–60 / 0–100 run timer, shy until a run finishes;
  - the logo zone.
- **Rev limiter** (`REV-LIMITER-SPEC.md`), four states:
  - the ink run;
  - red from GT7's 93% warning stage;
  - steady red with hot cores at the live shift point;
  - the 10 Hz strobe only on `Signals::on_limiter`.
  The halo comes from one steady source at the strobe's floor.
- **Shared code.** The shared `limiter_rpm`, `on_limiter`, effective `shift_rpm` and `revStages.hysteresisRpm` are adopted.
- **Files.** `mod.rs`, `geom.rs` (the board's zone table and arch maths), `hardware.rs` (plate and tile sprites with procedural fallbacks). Recipe: `tools/asset-forge/src/recipes/gt7_cockpit_pro.rs`.

## Verification output (final head before the panel: `0da65d6c`)
- `cargo clippy -p fh6-clusters --all-targets -- -D warnings`: clean (no warnings, exit 0).
- `cargo test -p fh6-clusters --lib gt7_cockpit_pro`: `test result: ok. 14 passed; 0 failed`.
- `cargo test -p fh6-clusters --test dash_gates`: `test result: ok. 10 passed; 0 failed` (60.4 s).
- `cargo fmt --all -- --check`: 0 diffs.
- Goldens on llvmpipe (LLVM 21.1.8, Mesa 26.0.8), r12:
  - Write, Check, Check and Write again all report `test result: ok. 1 passed`.
  - `BYTE-IDENTICAL`, with no `.actual.png`.
  - SHA-256: 01 `9eb20f34…`, 02 `e0e8eb17…`, 03 `2a169b2d…`, 04 `84a6ea15…`.
- The workspace gate of rule 16 runs on the merge head.

### Perf
- **GPU, `preview-export` at 3840x2160 (17 draws):**

  | State | GPU (ms) |
  |---|---|
  | 01 | 0.148 |
  | 02 | 0.240 |
  | 03 | 0.340 |
  | 04 | 0.240 |
  | h1 shift held | 0.340 |
  | h2 limiter held | 0.341 |
  | sequence p50 / p99 | 0.241 / 0.336 |

  All are under 0.5 ms. The first build measured 0.524 / 0.630, because a `TickRing` is bounded by its whole circle; each LED is now its own butt-capped line.
- **Live bench, 60 s with `mock-udp`, RTX 3070 Ti, CPU per frame p50 / p99 / max (ms):**

  | Run | p50 | p99 | max | Other |
  |---|---|---|---|---|
  | Gt7CockpitPro, active | 0.599 | 0.986 | 1.361 | receive→present p99 2.796; 6,413 frames, 106.9 fps |
  | Scaffold ChronoEventHorizon | 0.734 | 1.255 | 3.729 | 5,837 frames |
  | Parked | 0.601 | 0.967 | 1.166 | idle-dimmed frames 0.581 p50 |

  The dash's own share is −0.135 ms p50: within noise of 0 and under 0.3. Reports: `D:\FH6\dashes\gt7_cockpit_pro\renders\final_f6210d24\live_bench*.md`. The scaffold's p99 is over 1 ms too, so that is the host, not the dash.

## Direction check
- `DIRECTION CHECK Gt7CockpitPro` was posted to orch-motorsport with the first-build renders (`D:\FH6\dashes\gt7_cockpit_pro\renders\first_build_42d2cfbc\`). There has been no answer so far, and TJX gave none.
- The self-review on the first build found and fixed:
  - the GPU budget (0.630 ms → 0.341);
  - the rim lip over the 0.20 cap (plate v2 sent back at the asset check). Tools · Blender's roughness 0.20 plus a 0.5 px chamfer → plate v3 passed: lip p95 0.058 / 0.105 / 0.050;
  - the flash audit (10 Hz, 3 on / 3 off, 32 px tall).

## Visual review (closing round, build `16c3e32e` and later)
**Frozen expectations** (written before this round's renders were opened; `closing.md` step 1):
- The rank order:
  1. gear, plus the arch at shift and limiter;
  2. speed;
  3. the arch as tach;
  4. secondary readouts;
  5. hardware and labels.
- Inventory lines K1–K9 with tolerances, and the key frames 29/30, 30–41 and 42.
- TJX's rejection patterns (a)–(e), plus "dots slapped on".
- One tolerance change was logged before re-checking: the K1 caps are compared as the speed:gear ratio 0.60 ±0.06, because board r11 scales the hood readout ×1.36.

**Cold reviewer** (once; packet `mockups/blind/8823/`, seed 8823, logo masked 1790,1985,260,68). Quoted:
- First, second, third: "the speed and gear pair, '118 | 4'", then "the segmented arc", then "the cyan dot on the line above the arc".
- Recognition: "Don't know."
- References: "different", both orders. The centre group is "alike: speed, a vertical divider, the gear, and a red box beside the gear".

**Blind read beside the key:**

| Frame | Reader | Key | Match |
|---|---|---|---|
| 01 | 3, 92, all lit, limiter | 3, 92.5, limiter | yes |
| 02 | 4, 93, mid | 4, 93.0, mid | yes |
| 03 | 3, 83, high | 3, 82.7, high | yes |
| 04 | N, 0, low | N, 0.0, low | yes |
| 05 | 4, 95, mid | 4, 95.0, mid | yes |
| 06 | 3, 92, dim red (unsure), limiter | 3, 92.5, limiter (off phase) | yes |
| 07 | 4, 102, high | 4, 102.4, high | yes |
| 08 | 3, 86, partly lit red, high | 3, 85.8, high | yes |

**The cold reviewer's findings and what was done:**
1. **0–60 "0.17 s" / 0–100 "0.75 s".** **Fixed** (`16c3e32e`): a run is dropped when the speed rises faster than 3 g. A rewind (Y), a reset or a teleport did the same in the game. New test: a jump from 0 to 80 mph records nothing.
2. **Red "^4" at frame 44 with gear 4.** Not fixed, by design: the 100 ms hand-off on boards f3/f4. It ends by frame 47 (V23).
3. **No tile at 92%.** By design: the tile shows at the live shift point (0.97 of the limiter).
4. **Faint diagonals beside the readout.** These are the GT7 pod's chamfered corners at its 1 px 8% keyline. **Reported to the panel's design seats**: a visible translucent pod (K5 "translucent grey") or no keyline.
5. **Unlabelled shift marker and steering rail.** GT7 labels neither. Kept.
6. **The dish's patch reads as a smudge.** The plate's flat-wedge reflection; also an open asset-check note and AHP4/OOP3. **Reported.**
7. **SLIDE looks like a button.** It is a lamp lit in caution while the body slips. Reported.
8. **Pedal bars dim.** They follow the board's 60% ink (rank 4). Reported.
9. **Low contrast at the arc's fill edge.** Measured at 5.2:1 (needs 3:1).

**V1–V26:**
| Line | Answer | Evidence |
|---|---|---|
| V1 | yes | `closing.md` step 1, written before the renders were opened |
| V2 | yes | step 2 cold look on `02_mid_cruise_cockpit.png`, `review/mid_cockpit_mirror.png`, `review/cvd_mid/…_luminance.png`; (a)–(e) checked against named crops |
| V3 | yes | the cold reviewer once; 9 findings recorded above |
| V4 | yes | first noticed: "the speed and gear pair, '118 \| 4'" |
| V5 | yes | 8/8 gears and zones, every speed within 1, the lights as each frame shows them (table above) |
| V6 | yes | glance (4 states, plate v8f, over the pod's frosted Liquid Glass and forged carbon): gear 9.7–12.1:1, speed 6.3–8.6:1 (before the pod, on black: 16.8–17.3:1 and 10.3–12.5:1); arch 3.7–9.2:1, power 4.6–5.4:1, g 4.7–5.5:1; tile 8.7:1 where shown (`review/glance_*`) |
| V7 | yes | squint: ink run (02), red build-up (03a), full red with cores (h1), strobe on/off (sequence 30–41) all differ from idle (`review/alert_sheet.png`, `gear_change.png`) |
| V8 | yes, with one note | speed cap 79, gear 120, tile digit 42, side readouts 27, units 24, timer 24 (geom.rs); the SLIDE lamp's letters are 13 px, but its state is carried by the 3 px caution ring, not the letters (skills.md DGM) |
| V9 | yes | the flash map marks no alternating digit: the g readout counts down once (0.62 → 0.13 g, frames 30–36; `review/gdigits.png`) and is still from held frame 56 (`gdigits_held.png`) |
| V10 | yes | glance → squint: labels, hardware and the side readouts fade first; gear and arch last. The mph unit is a label at the static cap: 1.4:1 in the glance view, as on black before the pod, so it fades first; it carries the digits' black keyline so it reads at 1:1 on the glass |
| V11 | yes | `static` over the states and the sequence: p95 0.190; g and hp units fixed (0.642 → static ink); what remains over the cap is ≤ 35 px of live strokes ("0." of the g, the steering dot at centre, 10 px) |
| V12 | yes | red only for the alert, the tile and R; cvd 02 and 03: the alert reads by LED count, hot cores and the tile's presence in every panel (`review/cvd_03/…_cvd_sheet.png`). The 93% stage changes by hue at about the same luminance; it also shows by position next to the marker (skills.md DGM8, reported) |
| V13 | **no** | "Don't know." Cannot be fixed afterwards; reported |
| V14 | yes | inventory K1–K9 measured (`closing.md` step 5): K1 and K2 matched; K3 height, K4 bow, K6 colour, K7 brightness and K8 are deliberate changes with reasons |
| V15 | yes | coarse: centre group, bow above, side satellites. Same masses as R1's centre group, both orders; the satellites and bow differ by D1/D2 |
| V16 | yes | `review/diff_board/env02_vs_r10_02_mid_cruise_blend.png`: every zone on the board; the speed digits sit about 8 px off r10 (font metrics); the render is richer (plate hardware) |
| V17 | yes | brushed-steel lip, black-glass carrier, smoked lenses, dish and lamp lenses all named at full frame; one key at -135° |
| V18 | yes, with reported notes | materials checks that apply (metal, glass caps, LED lenses): asset check 3 passed the plate. Open notes: the dish's flat-wedge reflection, the lip's square ends at the arch feet |
| V19 | NOT ASSESSED | not a glass dash |
| V20 | yes | `stretch`: 0 px outside the envelope + 40 in 01, 02, 03, 04, h1 and h2. Was 4,312 (03) and 23,440 (h1); fixed by the steady halo source at bloom 0.3 (`16c3e32e`). Corners off |
| V21 | yes | `motion`: 0 stalls, idle 6–9 still; the strip changes on the data frame (29/30) and the run releases within 0.05 s |
| V22 | yes | `flash --frames 30-41`: strip 10 Hz (3 on / 3 off), worst field 7,347 / 21,526 px², tallest 32 px; the other areas are the g countdown (V9). Held 45–71: the same strip; from 56, the strip alone |
| V23 | yes | `review/gear_change.png`: "4" on frame 42, no blank or doubled frame, the hand-off done by 47 |
| V24 | yes | changes are explained by data: digits, run, strobe, tile hand-off, g settle |
| V25 | yes | night legibility: Michroma digits open at the glance scale |
| V26 | yes | `docs/handover-shots/cluster-gt7_cockpit_pro-before_after.png`; diff in `review/diff_before/`. The before's failure (GPU cost, lip glint) is gone; the before's stronger halo was traded for V20 |

**What the review set could not show** (section 8):
- flashes from 3 to 6 Hz and the one-second WCAG count (sequences under 21 frames);
- a car with 1000+ hp or a square emblem (AHP11);
- the parked GPU time (OOP9; the parked CPU is measured);
- the view switch and an OSD close (DGM12, DGM14);
- an EV.

## Before and after pair
- Before: `D:\FH6\dashes\gt7_cockpit_pro\renders\first_build_42d2cfbc\02_mid_cruise.png`.
- After: `mockups/Gt7CockpitPro/02_mid_cruise.png`.
- Sheet: `docs/handover-shots/cluster-gt7_cockpit_pro-before_after.png`.

## Assets and masters
- Runtime: `assets/clusters/gt7_cockpit_pro/plate_{0,1,2}.png`, each 1440x560. Blender hero, recipe `gt7_cockpit_pro::plate`, Cycles 192 samples, keys -135° / -160° / -110°, MIT (asset-forge). Ledger rows are in `assets/clusters/gt7_cockpit_pro/ASSETS.md`.
- Masters: `D:\FH6\dashes\gt7_cockpit_pro\masters\hero_gt7_cockpit_pro_plate\beauty_{0,1,2}.png`.
- ComfyUI, in use: the pod's forged carbon, the scrim blanking plate's shared hero tile (Tools · ComfyUI, `D:\FH6\orchestrators\scrim\forged_carbon\forged_carbon_v3b_layout.png` and `_v3b_direction.png`, 4096²: about 60,000 broken-polygon flakes, SDXL img2img at native 4096 over wrap-around 1024 px tiles), reused as asset check 4 and the Project Lead asked. Blender reads the layout, levels-stretched and raised to the power 4 (only the brightest flakes reach full reflectance, as the matte half of the real cover), through `mat::forged` with the direction map: each flake gets an anisotropic tangent along its fibre (aniso 0.85), metal and anisotropy ramp with the fibre coverage and the resin stays at the dark level (Tools · Blender's dc4f1cf4), F0 0.003 to 0.32, with no coat of its own (the frost is the glass over it). The tile is 1800 px, so the median flake reads at about 31 px; it is wider than the 780 px pod, which sees it from 620 to 1400 px across, so no repeat or seam crosses the face. Pod over three keys (asset check 4, Check 8 gate against the matte half of a real forged-composite cover): p95/median 3.12–3.44 (gate 3.0 or more), area at or above 0.3 of p99 27.8–37.1% (40% or less), at or above 0.5 of p99 12.0–14.8% (20% or less); p5 0.012, p50 0.022–0.023.
- TJX, 2026-12-09, on the pod: "I think frosted forged carbon would look insane for the plate with mph".
- TJX, 2026-12-09, on the forged carbon: "Let's go more hq forged carbon I believe we have these similar assets" (the pipeline and chip scale are `valkyrie_lmp1`'s, the best of the forged carbons on D:), then: "Yes we're also making this Liquid Glass frosted". So the pod is a 4 px slab of frosted Liquid Glass (3.5 px rounded edge, transmission roughness 0.15, a 0.45 smoke) over the forged carbon. This departs from the Liquid Glass family rule "never a frosted panel" on TJX's word, for this Motorsport dash only.
- Rejected on the way (asset check 4 returned it five times; the masters stay on D: as the record): the anti-glare micro-matrix (dark beads on white, p95 0.81, does not tile); a free SDXL txt2img (seed 22407: cracked stone, repeated at a 480 px tile, seam at x 810); a second (seed 22411: swirled silk); the pre-build kit's `ForgedMarble` layout restyled by SDXL (seeds 22421/22431: under a 6 px frost a flat grey; then, held against a real forged-composite cover, flakes too large, swept one way and flat grey, plus a four-stripe patch); this dash's own straight-tow layout (seed 22441/22451: planks with even stripes, no flake flashing silver); the scrim's baked-sheen v3c as colour (flat under one key, Tools · Blender); the direction route with metallic from luminance (v8: a grey floor, p5 0.03); and v8c to v8e, which missed the Check 8 gate (flakes and ground in one grey band).
- Asset check 4 (Tools · Asset check, Check 9, `D:\FH6\orchestrators\tools\asset-checks\gt7_cockpit_pro\gt7_cockpit_pro.md`): **yes** on plate v8f. A4 against the matte half of the real forged-composite cover: dark ground with lighter flakes, the same two tones; A11: broken flakes, no planks, ruled patches or flat landmarks; A10: p95 0.076 or less. Its gate on all three keys: p95/median 3.12–3.46, area at or above 0.3 of p99 27.8–37.1%, at or above 0.5 of p99 11.6–14.8%.
- `prebuild/` keeps orch-motorsport's pre-built kit. Its arch lens sprites are not loaded: the lenses are in the plate.

## Changes from the real display and from the brief
- **D1, a taller composition:** the 1440 x 560 envelope.
- **D2, the arch:** rise/chord 0.15 against GT7's 0.027.
- **D3:** no round dials and no MFD.
- **D4, the hood dash's type and caps:** ×1.36.
- **D5, the steering dot:** primary colour, not red.
- **D6, 2027 hardware:** see `RESEARCH.md` §1.3.
- **Not drawn:**
  - the braking pod tint: GT7's braking suggestion is not in the telemetry;
  - surface water (K8);
  - the AT/MT tag: FH6 sends no transmission type.
- **`palette.shift_lamp()` is not used:** on Modern Digital it is lavender, which GT7 never shows. S5 is met by the core lift instead.
- **`ShiftLights::update_split` is not used:** this dash has no pod strip.
- **The lit run at cruise:** this dash lights an ink run below the warning stage, as board r11 has it. `Gt7HoodPro` stays dark until the alert, so RB between the views changes the strip's rest look. Reported (skills.md).
- **The research arc radius:** corrected from 3,711 to 3,674.7 px (an arithmetic slip).

## Shared places touched
- `docs/TELEMETRY_USAGE_MATRIX.md`: the dash's row.
- `docs/handover-shots/cluster-gt7_cockpit_pro-*.png`.
- `tests/golden/images/Gt7CockpitPro_*.png`.
- The shared ledgers (`assets/ASSETS.md` and the others) are left for the coordinator.

## Requests for shared code
- **KPR3:** `Tile` (mod.rs), `blend` / `light_weights` (hardware.rs) and `static_ink` are copies of `Gt7HoodPro`'s. They belong in `common/` with both dashes calling them.
- **An EV signal:** RESEARCH §6 suppresses the suggestion tile for an EV through `cylinders == 0`. That this means electric is unverified (AGENTS 1), so it is not done, and an EV at its shift point is offered gear 2.

## What sibling dashes must know
- A `TickRing` (or any ring shape) is shaded over the square round its whole circle. A large-radius arch of LEDs costs 0.3 ms or more; use one `Shape::Line` per LED.
- An alert bloom over an arch near the envelope's top edge leaves the envelope. Bloom a steady low source (here warning × 0.2 at intensity 0.3) and draw the fills outside the layer.
- A speed jump (rewind, reset) makes a run timer read nonsense: gate the rise rate.

## Review findings (closing review skills, once each; full answers in `D:\FH6\dashes\gt7_cockpit_pro\review\skills.md`)
- **kit-and-prebuild-reuse-gate:**
  - KPR3 **no** (the copies above; reported as a shared-code request).
  - KPR7 **no**: the unused prebuild lens sprites, a stale ledger sentence in the recipe, and two public helpers used only by tests. Reported; the prebuild kit is kept as orch-motorsport's record.
  - The other lines are yes.
- **automotive-hardware-parity:**
  - AHP2 **no** (unprompted recognition, = V13).
  - AHP4 **no** (the dish reads flat; the at-rest LED fill hides the lens rim). Reported to the panel.
  - AHP11 NOT ASSESSED.
- **optical-oled-physics-audit:**
  - OOP3 **no** (the dish, as AHP4). Reported.
  - OOP10 **no → fixed**: the run timer stayed on screen at 0.41 luminance; it now uses the static ink (`0da65d6c`). The steering dot at centre is live data (10 px).
  - OOP9 NOT ASSESSED (parked GPU).
- **driver-glance-and-motion-audit:**
  - DGM6: a 15 Hz flag on the g digit in held 45–71. Explained as the one-way settle after the limiter's g drop; none from frame 56 (V9).
  - DGM8 **no**: the 93% stage changes by hue at about the same luminance. Reported; position and count also carry it.
  - DGM12 and DGM14 NOT ASSESSED.
- **design:design-critique:**
  - Hierarchy holds.
  - Finding: GT7's pod is visible; ours floats (cold reviewer 4). Reported to the panel.
- **design:accessibility-review:** contrast, colour, flash and reduced flash (`calm` → `Strobe::breath`): yes; no issue over the thresholds.
- **rust-review:**
  - `RELEASE_*` comments fixed (`0da65d6c`).
  - Minor items reported: `tracking()` measuring with a user font each frame; the timer's rise check skips dt = 0 frames; `hysteresis_rpm` is read once at `new()`.

## Closing review (CLUSTER_PROMPT fixed checklist)
| Line | Answer | Evidence |
|---|---|---|
| 1 | yes | no `0x1000`–`0x8000` or button reads in the module (grep) |
| 2 | yes | every value is from `Signals` or telemetry; fields outside the goldens: none |
| 3 | yes | no unwrap, expect or panic outside tests; no unsafe (workspace lints, clippy clean) |
| 4 | yes | `format!`, `Box::new` and `tracing` appear only in `new()` / load and tests; `warm_frames_do_not_allocate` passes (dash_gates 10/10) |
| 5 | yes | GPU 0.148–0.341 ms, sequence p99 0.336 |
| 6 | yes | share −0.135 ms p50 (reports above) |
| 7 | yes | no own smoothing on rpm, speed or gear; the run's release only falls (0.05 s) and attacks on the same frame |
| 8 | yes | draws only in `draw()` from the host's visibility |
| 9 | yes | Rust only; bpy is in the recipe's strings |
| 10 | yes | 18 commits, all `TJX <TJX@Ngage.com>`, no trailer; no personal data (grep) |
| 11 | yes | nothing deployed |
| 12 | yes | no new dependency |
| 13 | yes, with notes | clippy, tests, dash_gates and fmt as above; `-p asset-forge` check and clippy pass in the workspace gate of the merge |
| 14 | yes | premultiplied paints from the kit |
| 15 | yes | G5 passes in dash_gates; the lens width is clamped ≥ 0.5 + 1 px strokes |
| 16 | yes | `hardware.rs` draws `fallback_plate` and the vector tile without sprites; loaded once in `new()` |
| 17 | yes | MSDF, tabular speed and power, `input.fonts.display` |
| 18 | yes | stretch: off pixels are black, no box |
| 19 | yes | no wall clock; tests pass twice; goldens byte-identical |
| 20 | yes | palette roles and tokens (`rev_stages`, `motion`) |
| 21 | yes | no new optical effect |
| 22 | yes | V10 |
| 23 | yes | `02_mid_cruise_cockpit.png` at 100% |
| 24 | yes | anchor (1920, 1835); stretch 0 px outside; cockpit is the only listed view |
| 25 | yes | RESEARCH §1–§10 with sources; inventory matched or deliberate (V14) |
| 26 | yes | separate zones in `geom.rs`; no backing panel, only GT7's pod keyline |
| 27 | yes | the plate's hardware reads at full frame (V17) |
| 28 | yes | strobe and gear change in `sequence/`; dark until the warning stage in red; the timer is shy in free roam; static ≤ 0.19 |
| 29 | yes | palette, user font and logo zone from the input; no literal colour or brand |
| 30 | yes | RESEARCH, then Penpot (r10–r12), then ComfyUI (the pod's forged carbon), then the Blender plate that uses it |
| 31 | yes | page `89e7ff4a-05a5-8099-8009-07fe88071c93`; 01 `75ca64ea-6610-80dd-8009-1143cda633a9`, 02 `89e7ff4a-05a5-8099-8009-07fe88290636`, 03 `89e7ff4a-05a5-8099-8009-08003061ffd2`, 04 `89e7ff4a-05a5-8099-8009-0800307ff851`, plus 03a, 03b and the hand-off frames |
| 32 | yes | the ComfyUI forged carbon is the pod face in the Blender plate (`plate_*.png`); the anti-glare texture stays rejected and unused |
| 33 | yes | 1440x560 at 1:1 4K; masters on D:; HISTORY and TASK current |
| 34 | yes | every render, build and golden ran through `gpu-lock` (local, build, penpot lanes); no cloud |
| 35 | yes, pending an answer | posted; self-review above |
| 36 | yes | `mockups/Gt7CockpitPro/index.html` from `preview-export` |
| 37 | yes | live bench above; the sequence shows no jitter (V9, V21) |
| 38 | yes | no scores |
| 39 | yes | V1–V26 above (V13 no, reported) |
| 40 | pending | the panel, through orch-motorsport |
| 41 | no (reported) | KPR3 and KPR7 above |
| 42 | no (reported) | AHP2 and AHP4 above |
| 43 | no (reported) | OOP3 above (OOP10 fixed) |
| 44 | no (reported) | DGM8 above |

## Review panel
Pending: `READY FOR GATE` to orch-motorsport after this handover.
