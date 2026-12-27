# HANDOVER: Dash · Gt7CockpitPro (build #22, catalog row 55, Motorsport)

- **Thread:** "Build Gt7CockpitPro dash".
- **Branch:** `claude/dash-gt7-cockpit-pro-23c7d6`; draft PR #121.
- **Content:** findings and yes/no answers only, with no scores.
- **Working notes** are on the FH6 drive:
  - `D:\FH6\dashes\gt7_cockpit_pro\review\closing.md` (visual review);
  - `review\skills.md` (the four audit skills and rust-review);
  - `review\panel\` (the six-lead panel's findings and images).

## Exit criteria (from `program/phases/07-cluster-factory/CLUSTER_PROMPT.md`)
- **Introduction:** posted, and the thread is not archived. **yes**
- **`RESEARCH.md`:** written, with sources, the five-golden notes, the KPR1–KPR5 inventory and departures D1 to D11. **yes**
- **Penpot:** the page `07 · Gt7CockpitPro` has 4 states plus the held and hand-off boards. IDs are in `README.md` and in line 31 below. Board r13 shows the final pod and LEDs. **yes**
- **One bespoke ComfyUI asset and one bespoke Blender asset:** **no for ComfyUI, reported** (closing lines 30 and 32 below).
  - The pod's forged carbon is the scrim's shared CPU-procedural tile, on the Project Lead's direction.
  - The Blender plate is bespoke.
- **`HISTORY.md` and `TASK.md`:** current at this commit. **yes**
- **Module:** complete with no TODOs. **yes**
- **Goldens:** written on lavapipe in WSL, checked twice and rewritten byte-identical (below). **yes**
- **Review set:** the 4K renders, the 60-frame sequence and the product page are in `mockups/Gt7CockpitPro/`. **yes**
- **Measurements:** the live bench and the GPU time are recorded below. **yes**
- **Direction check:** posted. **yes** (decision line below).
- **Closing review:** below. Every no is reported.
- **Six-lead panel:** run, and its findings answered (`## Review panel`). **yes**
- **Merge:** by AGENTS.md rule 16, after this handover.

## What was built
- **The readout.** GT7's Cockpit View readout, done as 2027 hardware: speed | divider | gear on the centre line, in GT7's order and its hood dash's faces. The suggested-gear tile sits right of the gear.
- **The pod.** It sits behind the readout and follows TJX's direction ("I think frosted forged carbon would look insane for the plate with mph"; "Yes we're also making this Liquid Glass frosted"): a frosted Liquid Glass slab over forged carbon, in the Blender plate.
- **The arch.** 95 LEDs make both the rev scale and the shift lights (TJX 2026-12-09: "built into the aesthetic instead of just dots"). It sits over the plate's black-glass carrier, brushed-steel lip and smoked lenses.
- **Around it:**
  - the steering dot on its rail above the crest;
  - brake and throttle slots;
  - a G puck in an anti-reflection-coated black-glass dish, with a total-g readout;
  - a SLIDE lamp, dead-front at rest;
  - power in hp or kW;
  - a 0–60 / 0–100 run timer, shy until a run finishes;
  - the logo zone, 240 × 56.
- **Rev limiter** (`REV-LIMITER-SPEC.md`), four states:
  - a dim ink run;
  - from GT7's 93% warning stage, the whole lit run at full red with warm cores;
  - steady red with hot cores at the live shift point, with the tile up;
  - the 10 Hz strobe only on `Signals::on_limiter`.

  The halo comes from one steady source at the strobe's floor. The run follows the data on its frame, both ways.
- **Shared signals.** The shared `limiter_rpm`, `on_limiter`, effective `shift_rpm` and `revStages.hysteresisRpm` are adopted.
- **Files:**
  - `mod.rs`;
  - `geom.rs` (the board's zone table and arch maths);
  - `hardware.rs` (plate and tile sprites, with procedural fallbacks);
  - the recipe `tools/asset-forge/src/recipes/gt7_cockpit_pro.rs`.

## Verification output (final build: plate v11 and the code of this commit)
- **Clippy:** `cargo clippy -p fh6-clusters -p asset-forge --all-targets -- -D warnings` is clean (no warnings, exit 0).
- **Dash tests:** `cargo test -p fh6-clusters --lib gt7_cockpit_pro` gives `test result: ok. 14 passed; 0 failed`.
- **Asset-forge tests:**
  - `cargo test -p asset-forge gt7_cockpit_pro`: `ok. 4 passed`.
  - `cargo test -p asset-forge hero`: `ok. 22 passed`.
- **Dash gates:** `cargo test -p fh6-clusters --test dash_gates` gives `test result: ok. 10 passed; 0 failed`.
- **Format:** `cargo fmt --all -- --check` reports 0 diffs.
- **Goldens,** on llvmpipe (LLVM 21.1.8, 256 bits), Vulkan, Mesa 26.0.8-1ubuntu0.3, in WSL:
  - Write, Check, Check and Write again each report `test result: ok. 1 passed`, then `== BYTE-IDENTICAL` and `== no actual.png`.
  - SHA-256: 01 `59b83652…`, 02 `245d1b78…`, 03 `4d062943…`, 04 `b98628ad…`.
  - Log: `D:\FH6\dashes\gt7_cockpit_pro\review\goldens_v11_llvmpipe.log`.
- **Workspace gate:** the gate of rule 16 runs on the merge head.

### Perf
- **GPU, `preview-export` at 3840x2160, RTX 3070 Ti, plate v11:**

  | State | GPU (ms) | Draws |
  |---|---|---|
  | 01 | 0.135 | 4 |
  | 02 | 0.226 | 5 |
  | 03 | 0.327 | 17 |
  | 04 | 0.226 | 5 |
  | h1 shift held | 0.328 | 17 |
  | h2 limiter held | 0.328 | 17 |
  | sequence p50 / p99 | 0.226 / 0.323 | |

  All are under 0.5 ms.
- **Live bench, 60 s each:** `mock-udp` at 60 Hz, the same scenario (`bmw_m4_cs`) for the dash and the scaffold, back to back on the stand-in. CPU per frame in ms.

  | Run | p50 | p99 | max | Other |
  |---|---|---|---|---|
  | Gt7CockpitPro, `bmw_m4_cs` | 0.624 | 1.572 | 2.229 | receive→present p99 2.043; 5,858 frames; 57.1 new packets/s |
  | Scaffold AeroPlasmaBlade, `bmw_m4_cs` | 0.640 | 1.528 | 2.354 | receive→present p99 2.117; 6,265 frames; 56.8 new packets/s |
  | Gt7CockpitPro, `parked` | 0.549 | 1.103 | 2.080 | idle-dimmed frames 0.537 p50 (1,849 frames) |

  - **The dash's own share:** −0.016 ms p50, within noise of 0 and under 0.3.
  - **The p99 over 1 ms:** both runs are over 1 ms, the scaffold as much as the dash, so it is the host's load during this bench, not the dash. The first bench of this build had the dash at 0.986 ms p99.
  - **Receive to present:** under one display frame in every run.
  - **Reports:** `D:\FH6\dashes\gt7_cockpit_pro\renders\final_v11\live_bench_{dash,scaffold,parked}.md`.

- **Parked GPU time:** NOT ASSESSED. The live bench measures CPU, and `preview-export` has no parked state (OOP9).

## Direction check
- `DIRECTION CHECK Gt7CockpitPro` was posted to orch-motorsport with the first-build renders (`D:\FH6\dashes\gt7_cockpit_pro\renders\first_build_42d2cfbc\`).
- **Decision:** no answer came from orch-motorsport or TJX. Under rule 12 (hands-off), the thread went on with its own self-review. TJX's own words on the pod (2026-12-09) are the one direction given, and they are built.
- The self-review on the first build found and fixed:
  - the GPU budget (0.630 ms → 0.341);
  - the rim lip over the 0.20 cap (plate v3);
  - the flash audit (10 Hz, 3 on / 3 off).

## Visual review (closing round; re-measured on the final build, plate v11)
**Frozen expectations** (written before the closing round's renders were opened; `closing.md` step 1):
- The rank order:
  1. gear, plus the arch at shift and limiter;
  2. speed;
  3. the arch as tach;
  4. secondary readouts;
  5. hardware and labels.
- Inventory lines K1–K9 with tolerances, and the key frames:
  - 25: the warning stage, 7,985 rpm;
  - 27: the shift point, 8,492 rpm;
  - 29/30: the limiter;
  - 30–41: the strobe;
  - 42: the upshift.
- TJX's rejection patterns (a)–(e), plus "dots slapped on".
- One tolerance change was logged before re-checking: K1's caps are compared as the speed:gear ratio 0.60 ±0.06, because board r11 scales the hood readout ×1.36.

**Cold reviewer** (once; packet `mockups/blind/8823/`, seed 8823). It ran on build `0da65d6c`, before the pod and before the panel. Its logo mask (1790,1985,260,68) did not cover the wordmark in every frame (panel, HMI/UX). V4, V5 and V13 are its one answer at this review point and are not asked again.
- **Quoted, first, second and third:**
  1. "the speed and gear pair, '118 | 4'";
  2. "the segmented arc";
  3. "the cyan dot on the line above the arc".
- **Recognition:** "Don't know."
- **References:** "different", in both orders.

**Blind read beside the key** (build `0da65d6c`):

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
1. **0–60 "0.17 s" / 0–100 "0.75 s".** **Fixed** (`16c3e32e`): a run whose speed rises faster than 3 g is dropped. New test: a jump from 0 to 80 mph records nothing.
2. **Red "^4" at frame 44 with gear 4.** By design: the 100 ms hand-off on boards f3/f4, done by frame 47 (V23).
3. **No tile at 92%.** By design: the tile shows at the live shift point (0.97 of the limiter).
4. **Faint diagonals beside the readout** (the pod's keyline). **Fixed:** the vector keyline is gone, and the pod is the plate's frosted glass over forged carbon.
5. **Unlabelled shift marker and steering rail.** GT7 labels neither. Kept.
6. **The dish reads as a smudge.** **Fixed:** satin, AR-coated black glass (asset check 4, Check 11).
7. **SLIDE looks like a button.** **Fixed:** the legend is dead-front at rest.
8. **Pedal bars dim.** They follow the board's 60% ink (rank 4). Kept.
9. **Low contrast at the arc's fill edge.** Measured at 3.1:1 or more where lit (V6).

**V1–V26:**
| Line | Answer | Evidence |
|---|---|---|
| V1 | yes | `closing.md` step 1, written before the renders were opened |
| V2 | yes | step 2's cold look on `02_mid_cruise_cockpit.png`, the mirror and the luminance view; (a)–(e) checked against named crops |
| V3 | yes | the cold reviewer ran once; 9 findings, recorded above |
| V4 | yes | first noticed: "the speed and gear pair, '118 \| 4'" (build `0da65d6c`) |
| V5 | yes | 8/8 gears and zones, every speed within 1, the lights as each frame shows them (build `0da65d6c`; not asked again) |
| V6 | yes | `glance` on the four cockpit composites. Gear 9.7–12.2:1; speed 6.3–8.6:1; lit run 3.1–4.1:1 (02, 03, 04; in 01 nine LEDs are lit and the zone is unlit); tile 3.4:1 (03, the only state that shows it); g 4.9–5.3:1; power 5.2–5.6:1 (`review/*_glance_zones.png`) |
| V7 | yes | in the squint view, the ink run (02), the warning stage at full red (frame 25), hot cores at shift (h1) and the strobe's on and off frames (30–41) each differ from idle and from each other; at the gate the red run is 0.211 against the cruise run's 0.158 (`docs/handover-shots/cluster-gt7_cockpit_pro-alert_states.png`) |
| V8 | yes, with one note | caps from `geom.rs`: speed 79, gear 120, tile digit 42, side readouts 27, units 24, timer 24. The SLIDE lamp's letters are 13 px; its state is carried by the 3 px caution ring, not the letters |
| V9 | yes | `review/v11_gdigits_28_47.png`: the g readout counts down once (0.61 → 0.14 g, frames 29–40) and holds each value 1 to 6 frames, with no alternation; the 4 centi-g hold (`G_HOLD`) replaced the per-frame step |
| V10 | yes | from glance to squint, labels, hardware and the side readouts fade first, and the gear and the arch last. The mph unit is a static label at the static cap and fades first; it carries the digits' black keyline |
| V11 | yes | `static` over 54 pictures (the four states and 50 sequence frames): static structure p95 within the cap, and static parts dimmer than live data. The areas over the cap are 74 px of live digit strokes that happen to be the same in every picture ("0." of the g, one stroke of the power) |
| V12 | yes | red only for the alert, the tile and R. In every `cvd` panel the alert reads by count, by brightness (the full-red run is brighter than the ink run at the gate) and by the tile's presence (`docs/handover-shots/cluster-gt7_cockpit_pro-cvd_03.png`) |
| V13 | **no** | "Don't know." It cannot be fixed afterwards; reported |
| V14 | yes | inventory K1–K9 measured (`closing.md` step 5). K1 is matched. K2 (D8), K3 (D9), K4 (D2), K5 (D10), K6 (D5), K7 and K8 (D11) are logged departures with reasons |
| V15 | yes | coarse: the centre group, the bow above, and side satellites. These are the same masses as R1's centre group, in both orders; the satellites and the bow differ by D1/D2 |
| V16 | yes | board r13 against the render (`boards\r13_02_mid_cruise.png`, `mockups/Gt7CockpitPro/02_mid_cruise_crop.png`): every zone is where the board puts it. The pod's top corners at x 420/1020, the red cores and the dead-front SLIDE are on both. The render is richer (plate hardware) |
| V17 | yes | brushed-steel lip, black-glass carrier, smoked lenses, frosted glass over forged carbon, the AR black-glass dish and the lamp lens can all be named at full frame; one key at -135° |
| V18 | yes | asset check 4, Check 11: yes on plate v11 (pod A4/A10/A11, the dish A10, the arch feet and the pod edge) |
| V19 | NOT ASSESSED | not a glass dash; the pod's frosted slab is TJX's exception, judged under V17/V18 |
| V20 | yes | `stretch`: 0 px outside the envelope plus 40 in 01, 02, 03, 04, h1 and h2; corners off |
| V21 | yes | `motion`: 0 stalls, idle 6–9 still. The flagged frames are intended events on their data frames: 1 (start-up settle), 10 (the pull begins), 25 (warning stage, 7,985 rpm) and 27 (shift point, 8,492 rpm, the tile up). The run follows the data on its frame both ways |
| V22 | yes | `flash --frames 30-41`: the strip at 10 Hz (3 on / 3 off) in 19,129 px; worst 10-degree field 5,019 of 21,526 px²; tallest 28 px. The other areas are the g countdown (V9) |
| V23 | yes | `review/v11_gear_change.png`: "4" on frame 42, no blank or doubled frame, the gear clipped to the pod, and the hand-off done by 47 |
| V24 | yes | every change is explained by data: digits, run, strobe, tile hand-off, g settle |
| V25 | yes | goldens: the four states written, checked twice and rewritten byte-identical on llvmpipe (above) |
| V26 | yes | `docs/handover-shots/cluster-gt7_cockpit_pro-before_after.png`: the scaffold golden from `main`, the first build `42d2cfbc` and the final build. The first build's failures (GPU cost, lip glint, the floating readout) are gone |

**What the review set could not show** (section 8):
- flashes from 3 to 6 Hz and the one-second WCAG count (sequences under 21 frames);
- a car with 1000+ hp or a square emblem (AHP11; the logo zone is 56 px tall for it);
- the parked GPU time (OOP9);
- the view switch and an OSD close (DGM12, DGM14; the resume rule `RESUME_DT` is tested in code, not in a render);
- an EV.

## Before and after pair
- **Before:** the scaffold golden on `main` (`tests/golden/images/Gt7CockpitPro_02_mid_cruise.png` at `origin/main`), and the first build `D:\FH6\dashes\gt7_cockpit_pro\renders\first_build_42d2cfbc\02_mid_cruise_crop.png`.
- **After:** `mockups/Gt7CockpitPro/02_mid_cruise_crop.png`.
- **Sheet:** `docs/handover-shots/cluster-gt7_cockpit_pro-before_after.png`.
- **Sibling sheet** (this dash against `Gt7HoodPro`, from the goldens): `docs/handover-shots/cluster-gt7_cockpit_pro-sibling.png`.

## Assets and masters
- **Runtime:** `assets/clusters/gt7_cockpit_pro/plate_{0,1,2}.png`, each 1440x560.
  - Blender hero, recipe `gt7_cockpit_pro::plate`, Cycles 192 samples.
  - Keys -135° / -160° / -110°.
  - MIT (asset-forge).
  - Ledger rows: `assets/clusters/gt7_cockpit_pro/ASSETS.md`.
- **Masters:**
  - `D:\FH6\dashes\gt7_cockpit_pro\masters\hero_gt7_cockpit_pro_plate\beauty_{0,1,2}.png`;
  - the carbon's v3b layout and direction maps, copied from the scrim: `masters\forged_carbon_scrim_v3b\`.
- **The pod's forged carbon:**
  - **Source:** the scrim blanking plate's shared tile v3b, made by Tools · ComfyUI on the CPU. It is procedural (`fc3.py`, seed 93001, about 60,000 broken-polygon flakes, 4096²), **not SDXL** (`D:\FH6\orchestrators\scrim\forged_carbon\README.md`).
  - **Why reused:** the Project Lead directed it, because four SDXL/ComfyUI rounds of this dash failed A4/A11 against the real photo and the procedural set is the one that passed.
  - **Not in the repo:** `fc3.py` stays out (rule 11). Porting it into asset-forge in Rust is a follow-up after the reset (the Project Lead).
  - **How Blender reads it:**
    - the layout is levels-stretched and raised to the power 4, so only the brightest flakes reach full reflectance, as on the matte half of the real cover;
    - it goes through `mat::forged` with the direction map: each flake gets an anisotropic tangent along its fibre (aniso 0.85);
    - metal and anisotropy ramp with the fibre coverage, and the resin stays at the dark level (Tools · Blender's dc4f1cf4);
    - F0 is 0.003 to 0.32, with no coat of its own: the frost is the glass over it.
  - **Scale:** the tile is 1800 px, so the median flake reads at about 31 px. The pod sees it from 620 to 1400 px across, so no repeat or seam crosses the face.
- **TJX, 2026-12-09:**
  - on the pod: "I think frosted forged carbon would look insane for the plate with mph";
  - on the carbon: "Let's go more hq forged carbon I believe we have these similar assets";
  - then: "Yes we're also making this Liquid Glass frosted".

  So the pod is a 4 px slab of frosted Liquid Glass (a 2.5 px rounded edge, transmission roughness 0.15, a 0.45 smoke) over the forged carbon. This departs from the Liquid Glass family rule "never a frosted panel" on TJX's word, for this Motorsport dash only.
- **Asset check 4** (Tools · Asset check, `D:\FH6\orchestrators\tools\asset-checks\gt7_cockpit_pro.md`, Checks 9, 10 and 11): **yes on plate v11**.
  - Pod, against the matte half of the real forged-composite cover:
    - A4: dark ground with lighter flakes, the same two tones;
    - A11: broken flakes, with no planks, ruled patches or flat landmarks;
    - A10: yes.
  - The Check 8 gate on all three keys:
    - p95/median 3.12–3.44 (3.0 or more);
    - area at or above 0.3 of p99: 27.8–37.0% (40% or less);
    - area at or above 0.5 of p99: 12.0–14.9% (20% or less).
  - Dish: p95 0.120 / 0.159 / 0.095 (cap 0.20). No key clips. The swing key's peak of about 0.6 is accepted.
  - Arch feet and the pod edge: yes.
- **Rejected on the way** (the masters stay on D: as the record):
  - the anti-glare micro-matrix;
  - four SDXL rounds (seeds 22407, 22411, 22421/22431, 22441/22451): cracked stone, swirled silk, flakes too large and flat grey, planks;
  - the scrim's baked-sheen v3c;
  - v8 to v8e, which missed the Check 8 gate;
  - v10's coated dish, whose spot clipped at 1.0.
- **`prebuild/`** keeps orch-motorsport's pre-built kit. Its arch lens sprites are not loaded: the lenses are in the plate.

## Changes from the real display and from the brief
RESEARCH.md §1.3 has the reasons for each.
- **D1, a taller composition:** the 1440 x 560 envelope.
- **D2, the arch:** rise/chord 0.15 against GT7's 0.027.
- **D3:** no round dials and no MFD.
- **D4, the hood dash's type:** Michroma and Orbitron, not the brief's Saira.
- **D5, the steering dot:** the primary colour, not red.
- **D6:** 2027 hardware.
- **D7, the strip's staging:**
  - an ink run from 0 rpm (the arch is the dash's only rev scale; the arch spans the car's limiter);
  - the whole lit run red at 93% of the shift point, with warm cores;
  - hot cores at the shift point.

  GT7's strip is dark until its alert and fills red from the left.
- **D8, the caps:** ×1.36 the hood dash's.
- **D9, the tile:** it shows gear + 1 in a white digit, because FH6 sends no suggested gear.
- **D10, the pod:** TJX's frosted Liquid Glass over forged carbon, an octagon of 780 x 150 whose top edge runs from x 420 to 1020.
- **D11, parts left out:** each needs a field that is unverified or that FH6 does not send:
  - the tyre chip, the fuel arc, the odometer, LOCK/SPIN, torque, the lap line, the kerb half-moons, the horizon and K7's red share;
  - the pod's braking tint (`normalized_ai_brake_difference`, in the telemetry but unverified);
  - surface water (`WheelInPuddle*` is a flag, not a depth);
  - the AT/MT tag (no transmission type).
- **`palette.shift_lamp()` is not used:** on Modern Digital it is lavender, which GT7 never shows. S5 is met by the hot cores.
- **`ShiftLights::update_split` is not used:** this dash has no pod strip.
- **The lit run at cruise:** `Gt7HoodPro` stays dark until the alert, so RB between the views changes the strip's rest look. Reported (DD14).
- **The research arc radius:** corrected from 3,711 to 3,674.7 px (an arithmetic slip).

## Shared places touched
- `docs/TELEMETRY_USAGE_MATRIX.md`: the dash's row.
- `docs/handover-shots/cluster-gt7_cockpit_pro-*.png`.
- `tests/golden/images/Gt7CockpitPro_*.png`.
- `tools/asset-forge/src/hero/bpy.rs` and `hero/mat.rs`:
  - the `direction` key of `mat_forged` and `origin_px`, copied from Tools · Blender's dc4f1cf4 (PR #127, not yet on `main`);
  - an optional `spec` key (Specular IOR Level) in `mat_dielectric`.

  Existing materials are unchanged. If PR #127 merges first, its version of `mat_forged` wins and the copy here is dropped in the merge.
- The shared ledgers (`assets/ASSETS.md` and the others) are left for the coordinator.

## Requests for shared code
- **KPR3,** copies of `Gt7HoodPro`'s that belong in `common/`, with both dashes calling them:
  - `Tile`, `blend`, `light_weights` and `static_ink`;
  - the release and keyline helpers;
  - `W_PER_HP`;
  - the tracking stretch.
- **An EV signal** (QA9): RESEARCH §6 suppresses the suggestion tile for an EV through `cylinders == 0`. That this means electric is unverified (AGENTS 1), so it is not done, and an EV at its shift point is offered gear 2.
- **The review states** (DD11): no review state sets a steer value, so the steering dot never moves in a golden.
- **The family spec** (DD13): `docs/design/families/modern-digital.md` still describes the old Gt7HoodPro.
- **The prebuild kit** (TA9): `prebuild/kits.rs` writes the arch lens sprites this dash does not load.

## What sibling dashes must know
- A `TickRing` (or any ring shape) is shaded over the square round its whole circle. A large-radius arch of LEDs costs 0.3 ms or more; use one `Shape::Line` per LED.
- A filled `Shape::Polyline` with width 0 draws a hairline. Use `Shape::Polygon` for a fill.
- An alert bloom over an arch near the envelope's top edge leaves the envelope. Bloom a steady low source (here warning × 0.2 at intensity 0.3), and draw the fills outside the layer.
- A speed jump (rewind, reset) makes a run timer read nonsense: gate the rise rate.
- A lit LED drawn as ink with a thin red frame reads white. Keep the body the alert colour and lift only an inset core.
- A clear-coated black dish clips the key's spot. Leave the coat off and lower the specular level.

## Review findings (closing review skills, once each; full answers in `D:\FH6\dashes\gt7_cockpit_pro\review\skills.md`; walked again on the final build)
- **kit-and-prebuild-reuse-gate:**
  - KPR3 **no**: the copies above, reported as a shared-code request.
  - KPR7 **no**: the unused prebuild lens sprites (shared kit). The stale ledger sentence and the test-only public helpers are fixed. Reported.
  - The other lines are yes.
- **automotive-hardware-parity:**
  - AHP2 **no**: unprompted recognition, the same as V13.
  - AHP4 **yes**: the dish now reads as a concave AR black-glass dish with one soft highlight that moves with the key (Check 11), and the lit LEDs show their red bodies over the smoked lenses.
  - AHP11 NOT ASSESSED.
- **optical-oled-physics-audit:**
  - OOP3 **yes**: the dish's spot no longer clips (p95 0.095–0.159).
  - OOP10 **yes**: the run timer uses the static ink (`0da65d6c`).
  - OOP9 NOT ASSESSED (parked GPU).
- **driver-glance-and-motion-audit:**
  - DGM6 **yes**: the g readout holds a 4 centi-g band, a one-way countdown (V9).
  - DGM8 **yes**: the warning stage is brighter than the ink run at the gate as well as redder.
  - DGM12 and DGM14 NOT ASSESSED.
- **design:design-critique:** the hierarchy holds. The pod is now a real part (TJX's frosted glass over forged carbon); the earlier note "GT7's pod is visible; ours floats" is closed.
- **design:accessibility-review:** contrast, colour, flash and reduced flash (`calm` → `Strobe::breath`) are yes, with no issue over the thresholds.
- **rust-review:**
  - Fixed: the private `finite` now uses `fh6_kit::math::finite_or`; the test-only helpers are `#[cfg(test)]`; the release smoothing is removed.
  - Minor items reported: `tracking()` measures with a user font each frame; `hysteresis_rpm` is read once at `new()`.

## Closing review (CLUSTER_PROMPT fixed checklist)
| Line | Answer | Evidence |
|---|---|---|
| 1 | yes | no `0x1000`–`0x8000` or button reads in the module (grep) |
| 2 | yes | every value is from `Signals` or telemetry; no field outside the goldens is used |
| 3 | yes | no unwrap, expect or panic outside tests; no unsafe (workspace lints, clippy clean) |
| 4 | yes | `format!`, `Box::new` and `tracing` appear only in `new()`, the load path and tests; `warm_frames_do_not_allocate` passes (dash_gates 10/10) |
| 5 | yes | GPU 0.135–0.328 ms; sequence p99 0.323 |
| 6 | yes | the dash's share is −0.016 ms p50 (live bench above) |
| 7 | yes | no smoothing of our own on rpm, speed, gear or the run; the run follows the data on its frame both ways |
| 8 | yes | draws only in `draw()`, from the host's visibility; a gap of 0.09 s or more snaps the state on re-show |
| 9 | yes | Rust only; bpy is in the recipe's strings; `fc3.py` stays on D: |
| 10 | yes | every commit is `TJX <TJX@Ngage.com>` with no trailer; no personal data (grep) |
| 11 | yes | nothing deployed |
| 12 | yes | no new dependency |
| 13 | yes | clippy, tests, dash_gates and fmt as above; the workspace gate on the merge head |
| 14 | yes | premultiplied paints from the kit |
| 15 | yes | G5 passes in dash_gates; the NaN guard is `finite_or` |
| 16 | yes | `hardware.rs` draws `fallback_plate` (a filled polygon pod) and the vector tile without sprites; loaded once in `new()` |
| 17 | yes | MSDF, tabular speed and power, `input.fonts.display` |
| 18 | yes | stretch: off pixels are black, no box |
| 19 | yes | no wall clock; tests pass twice; goldens byte-identical |
| 20 | yes | palette roles and tokens (`rev_stages`, `motion`) |
| 21 | yes | no new optical effect in the kit |
| 22 | yes | V10 |
| 23 | yes | `02_mid_cruise_cockpit.png` at 100% |
| 24 | yes | anchor (1920, 1835); stretch 0 px outside; cockpit is the only listed view |
| 25 | yes | RESEARCH §1–§11 with sources; inventory matched or a logged departure (V14) |
| 26 | yes | separate zones in `geom.rs`; the one backing part is the pod, on TJX's word |
| 27 | yes | the plate's hardware reads at full frame (V17) |
| 28 | yes | strobe and gear change in `sequence/`; red only from the warning stage; the timer is shy in free roam; static parts within the cap |
| 29 | yes | palette, user font and logo zone come from the input; no literal colour or brand |
| 30 | **no** | the order was RESEARCH, then Penpot (r10–r13), then the Blender plate, but the ComfyUI step did not produce the asset in use. The Project Lead directed reuse of the shared scrim carbon (CPU procedural, `fc3.py`, seed 93001, made by Tools · ComfyUI), because four SDXL/ComfyUI rounds failed A4/A11 against the real photo and the procedural set is the one that passed (Check 9) |
| 31 | yes | page `89e7ff4a-05a5-8099-8009-07fe88071c93`: 01 `75ca64ea-6610-80dd-8009-1143cda633a9`, 02 `89e7ff4a-05a5-8099-8009-07fe88290636`, 03 `89e7ff4a-05a5-8099-8009-08003061ffd2`, 04 `89e7ff4a-05a5-8099-8009-0800307ff851`, plus 03a, 03b and the hand-off frames; r13 exports in `boards\` |
| 32 | **no** | no bespoke ComfyUI asset is in use; the same reason and direction as line 30. The Blender plate is bespoke |
| 33 | yes | 1440x560 at 1:1 4K; masters on D:; HISTORY and TASK current |
| 34 | yes | every render, build, bench and golden ran through `gpu-lock` (local, build and penpot lanes); no cloud |
| 35 | yes | posted; the decision is recorded above |
| 36 | yes | `mockups/Gt7CockpitPro/index.html` from `preview-export` |
| 37 | yes | live bench above; the sequence shows no jitter (V9, V21) |
| 38 | yes | no scores |
| 39 | yes | V1–V26 above (V13 no, reported) |
| 40 | yes | the six-lead panel below |
| 41 | no (reported) | KPR3 and KPR7 above |
| 42 | no (reported) | AHP2 above |
| 43 | yes | OOP3 and OOP10 are yes on the final build |
| 44 | yes | DGM6 and DGM8 are yes on the final build |

## Review panel
The six-lead panel ran once on the final pre-fix build (head `fc75342c`, plate v8f): six fresh reviewers, one per lead of `program/phases/07-cluster-factory/AGENTS.md`, and one checker. Every seat read `panel-context.md` and `tjx-verdicts.md` first. Findings and yes/no only. The reviewers' working images are on the FH6 drive under `review\panel\`; the full list of findings checked is `review\panel\findings.md`. `REVIEW PANEL Gt7CockpitPro` was posted to the Project Lead.

**The seats:**
1. Design director, hat 3B: `hmi-design-director`.
2. HMI/UX lead: `hmi-ux-lead`.
3. Research scout lead: `research-scout-lead`.
4. Technical artist lead (TA): `tech-artist-lead`.
5. Rust systems lead: `rust-systems-lead`.
6. QA release lead (QA): `qa-release-lead`.
7. Checker: `review-panel-checker`, which opened the evidence again for every finding.

**The checker's verdicts:**
- Not confirmed: UX8 (the arch feet past the scrim core), UX10 (the logo as bright as the side data), UX11 (the hand-off barely slides) and RU7 (the local Vulkan switch, which was the golden job's temporary edit and is restored after every run).
- Confirmed in part: DD7, UX2, RS1, RS3, RS6, RS9, RU8, RU9, KPR3, QA5, QA7 and DGM13.
- Confirmed: every other finding.

**What was done with each confirmed finding:**

| Finding | What it said | Done |
|---|---|---|
| DD1, UX1 | Lit alert LEDs read white with a thin red frame | **fixed**: the body is the `warning` red at full light; only a small inset core is lifted toward ink (warm 0.25 at the warning stage, hot 0.45 at shift and on the limiter) |
| DD2 | The strobe's off phase reads as a grey run | **fixed**: the off phase is the red body at the strobe floor with no core |
| DD3, TA4 | The puck dish mirrors the studio's cards and blows out | **fixed**: the dish is satin black glass (roughness 0.28) |
| DD4, TA5 | Lip ends stick out past the carrier at the arch feet; specks by the left foot | **fixed**: the plinth runs under the lip to 2 px inside the rim |
| DD5 | The pod's top corners nearly touch the arch rim | **fixed**: top corners moved to x 420 / 1020, about 40 px clear |
| DD6 | The upshift gear spills below the pod (frames 42–43) | **fixed**: the gear is clipped to the pod |
| DD7 | The busy carbon sits behind the hero digits | **kept, on TJX's word** ("frosted forged carbon would look insane for the plate with mph"); the digits carry the black keyline and pass the gate (V6) |
| DD8, TA6 | The frost does not read as glass: a uniform 1 px vector outline | **fixed**: the vector outline is gone; the plate's glass slab has a 2.5 px rounded edge that catches the key |
| DD9 | SLIDE reads as a push button with an always-on legend | **fixed**: the legend is dead-front at rest (0.035) and lights only while the body slips |
| DD10, RU1 | The shift marker is a hairline outline | **fixed**: `Shape::Polygon`, a filled triangle as on the board |
| RU2 | The fallback pod is a hairline | **fixed**: `Shape::Polygon` |
| DD11 | The steering dot never moves in a review state | **reported**: the review states are shared (`review.rs`); a steer value there changes every dash's goldens |
| DD12, RS10, TA8, RU12 | Stale documents | **fixed**: mod.rs, geom.rs, the recipe, README, the dash's AGENTS.md, RESEARCH, TASK and this handover |
| DD13 | The family spec describes the old Gt7HoodPro | **reported**: the family spec is shared; the arch-to-limiter mapping is logged as departure D7 here |
| DD14 | The strip's rest look differs across RB from Gt7HoodPro | **reported**: board r11's lit run is this dash's; the hood dash is merged and not this thread's |
| DD15 | No board shows the forged-carbon pod | **fixed**: board r13 (`boards\r13_*.png`) |
| UX2 | The cruise run under 3:1 at the gate | **fixed**: `RUN_LIGHT` 0.28, head 0.5 (V6) |
| UX3 | The 93% stage is hue only | **fixed**: the warning-stage run is at full red with a warm core, brighter than the 0.28 run (V12) |
| UX4 | The tile digit against its red face is under 3:1 at the gate | **fixed in part**: the digit carries the black keyline (V6 gives the measured figure) |
| UX5 | "mph" is 1.5:1 at the gate | **not fixed**: the unit is a static label held at the static cap (0.20); it carries the keyline and reads at 1:1 |
| UX6 | The carbon halves the digits' contrast | **kept, on TJX's word**, as DD7; gear and speed still pass the gate (V6) |
| UX7 | The blind and cold packet predates the build, and its logo mask failed | **reported, cannot be fixed afterwards**: V4, V5 and V13 are answered once per review point and never asked again |
| UX9 | Logo zone 48 px leaves a square emblem about 21 px | **fixed**: the zone is 240 × 56 |
| RS1 | The strip staging is not GT7's and not logged | **fixed**: departure D7 in RESEARCH §1.3 and below |
| RS2 | K2 marked matched against ×1.36 caps | **fixed**: D4 corrected, D8 logged |
| RS3 | The tile's meaning and digit changed, not logged | **fixed**: D9 |
| RS4 | The pod's shape and material not logged | **fixed**: D10 |
| RS5 | Unverified offsets called "confirmed" | **fixed**: "decoded, unverified" |
| RS6, RS7, RS8 | Puddle is a flag; braking tint is unverified telemetry; dropped parts have no reasons | **fixed**: D11 in RESEARCH and below |
| RS9 | The sibling side-by-side sheet is missing | **fixed**: `docs/handover-shots/cluster-gt7_cockpit_pro-sibling.png` |
| RS11, RU6, QA1, QA4 | Evidence predates the build | **fixed**: every figure in this handover is from the final build |
| TA1, RU3 | The carbon's provenance is misstated | **fixed**: CPU procedural `fc3.py`, seed 93001, no SDXL; closing lines 30 and 32 are **no**, with the Project Lead's direction |
| TA2, RU4 | The carbon cannot be rebuilt from the repo | **reported**: `fc3.py` stays out of the repo (rule 11); porting it into asset-forge in Rust is a follow-up (the Project Lead) |
| TA3 | The v3b masters are not in the dash's folder | **fixed**: `masters\forged_carbon_scrim_v3b\` |
| TA7 | Lit LEDs are flat fills | **fixed in part**: the inset core gives each lit LED a lighter centre over the plate's smoked lens; a highlight on top is not drawn |
| TA9 | Unused prebuild lens sprites in git | **reported**: they are written by the shared prebuild kit (`prebuild/kits.rs`) |
| TA10 | The shared `assets/ASSETS.md` is modified in the tree | **by rule**: the coordinator regenerates the shared ledgers after `MERGED` |
| RU5 | hero/ edits copy dc4f1cf4 and are not listed | **fixed**: listed under "Shared places touched" |
| RU8 | The g digits flicker on the limiter | **fixed**: the g readout waits for a 4 centi-g change (V9) |
| RU9 | An OSD close may replay a gear change | **fixed**: a gap of 0.09 s or more snaps the state (`RESUME_DT`, as `BoschDdu`) |
| RU10 | The private `finite` hides NaN from G5 | **fixed**: `fh6_kit::math::finite_or` |
| RU11 | The falling arch smooths over 3 frames | **fixed**: the run follows the data on its frame both ways |
| RU13 | `W_PER_HP` and g have no source | **fixed**: NIST SP 811 in RESEARCH §4 |
| KPR3 | Copies of Gt7HoodPro beyond the four listed | **reported**, with the full list below |
| Asset-check path | Wrong path | **fixed** |
| QA2 | Bench not like for like; no parked GPU | **fixed** (the same scenario and rate for all runs); parked GPU reported as not measurable |
| QA3 | V25 and V26 numbering | **fixed** |
| QA5 | Stale AHP4 and OOP3 answers | **fixed**: walked again on the final build |
| QA6 | Row 22 should be 55 | **fixed** |
| QA7 | The direction-check decision line is missing | **fixed** |
| QA8 | The before render is the first build | **fixed**: the before/after sheet adds the scaffold golden from `main` |
| QA9 | EV tile gap | **reported** (shared signal request) |
| DGM13 | No llvmpipe log or SHA list on record | **fixed**: the log and SHAs are below |

## Car-aware revs adoption (2026-12-15)

Branch `claude/revs-adopt-11` (the coordinator, relaying TJX's order: the shipped dashes adopt car-aware revs, merged at 8cf4f0a3). The dash's marks now follow `Signals::shift_rpm`, `limiter_rpm`, `on_limiter`, `top_gear` and `no_shift_cue` (the rev-limiter spec, `D:\FH6\orchestrators\rev-limiter-audit\REV-LIMITER-SPEC.md`); the form is unchanged (the golden rule: no device the reference lacks).

- The rev arch's shift warning and alert follow `sig.shift_rpm` and are off under `sig.no_shift_cue` (top gear: no next-gear cue); the limiter still sets the over state. The shift tile hides under `no_shift_cue`. The hero gear pulses at 2 Hz after 0.5 s on the limiter itself (`HeroGear::update_on_limiter`, S4), not on time past the shift point.
- Form unchanged. Goldens: none rewritten (lavapipe check passes; the changes are under one grey level).
- Shared code in the same pass (commit 374b7f35 and the fmt pass after it): a learned or limiter-only shift point is capped at `0.985 x limiter - 120 rpm` (`fh6_kit::auto_shift_cap`), so a steady shift state always comes before the limiter state; a profile or OSD Manual shift point keeps the driver's number (0.985 clamp only), and the 0.97 fallback is unchanged. `ShiftLights::update_split` shows no stage and no shift lamp under `Signals::no_shift_cue` (RL17) but still strobes on the limiter; `LimiterCue` is not gated by it (the limiter still shows).
- Owed, not done in this pass: the Penpot before/after board (step 2 of the Project Lead's order) and Lead · Design's R0 on the adopted dash; the six-lead review panel did not run on this change. PorscheAnalog's adoption belongs to its rework branch `claude/rework-porsche_analog`.
- The telemetry matrix row is unchanged: the gate probes packet inputs, and the dash reads the same ones (`limiter_rpm`, `shift_rpm` and `on_limiter` come from `max_rpm`, `rpm`, the car's profile and what was learned); `dash_gates` is green.

## Limiter style (2026-12-22)

Branch `claude/limiter-style` (Project Lead's ruling of 2026-12-22 06:35 UTC). The rev arch takes the driver's limiter style (`FrameInput::limiter_style`) instead of `reduced_flash`: Strobe (the default, 10 Hz), Breath (the old reduced flash, 2 Hz) or Steady (lit at full level through the whole limiter hold). The gear's 2 Hz limiter pulse is off in Steady. Strobe and Breath take the same path as before, so the goldens are not meant to change. New test: `the_steady_limiter_style_has_no_dark_frame_over_a_limiter_hold`. **Steady is unfinished:** it can only be reached by editing `config.json` (the OSD offers Strobe and Breath), and in Steady the arch differs from the shift point only by its last few LEDs. The Project Lead split the work on 2026-12-22 (07:14 UTC): this part is the setting only; the limiter's new look comes in part 2, with its board, Lead · Design's R0 and this dash's change panel. This part goes without an R0 only if every held limiter frame in Strobe and Breath equals `main`'s.

## Limiter look (2026-12-22)

Branch `claude/limiter-look-gt7` (PR 240), by the coordinator. Until now the shift and the limiter looked the same, and Lead · Design's R0 of the car-aware revs asked for a picture of its own for each. What changed in the code is the last entry of `HISTORY.md`.

- **Shift:** as before: the red run with its bright cores, steady, and the tile for the next gear.
- **Limiter:** the run turns GT7's own pale red-pink and holds, also while the engine bounces. The last two lenses burn white and are the one light that flashes, as the driver chose: strobe, breath or steady. The gear stands still. In the top gear there is no tile.
- **What flashes:** the two white lenses, 39 x 40 px together, light included. Lit against dark they read 4.7:1 at the glance gate (4.5 is needed), and 3.4:1 against the pink beside them. The pink lens is brightest at its middle, 0.235 on its mean, and has 0.65 of the shift's light (Lead · Design, 20:55 UTC).
- **Flash audit, 192 frames at 60 Hz:** 708 px flash on the held limiter and up to 1,632 px in the bounces, none of them red, against 17,050 px (18,506 red) before. In Breath and Steady nothing flashes on the held limiter, and up to 924 px of rolling figures in the bounces. The fall from the limiter keeps its old no from the rolling digits (4,004 px, 4,186 before).
- **Light of the whole frame:** rest 24.3k, build-up 27.0k, shift 31.3k, limiter 28.8k lit and 28.4k dark. The shift is the brightest.
- **Glance gate:** gear 12.5:1 at the shift and on the limiter, 11.1:1 in the top gear; speed 8.1:1 or more.
- **Up to the shift point** the pictures are the ones of `main`: the largest step is 4 of 255, on at most 394 px, and comes from the newer shader compiler the new frames were drawn with.
- **R0:** the drawing passed on 2026-12-22 at 15:38 UTC, four yes, with two terms for the code, both met here. They are in `D:\FH6\orchestrators\reviewers\limiter-style\board\gt7\review_lead-design\FINDINGS.md`.
- **Frames:** `D:\FH6\archive\limiter-look\Gt7CockpitPro\` (stills, `revs_motion`, `_breath`, `_steady`, and `_frames.png` as one sheet), the printed checks in `_audit\print_Gt7CockpitPro.txt`.
- **Goldens:** the ones with a shift or a limiter in them are drawn again after Lead · Design's yes to the frames.

## Change panel: car-aware revs (2026-12-22)

Two changes in one sitting: the car-aware revs (merged 2026-12-16) and the limiter look. Three seats looked at 51f2e195 once, at both GT7 dashes together: hmi-design-director, hmi-ux-lead and rust-systems-lead; no separate checker (Project Lead, 19:30 UTC), orch-motorsport opened the evidence of every row. Their answers and findings are in `D:\FH6\orchestrators\reviewers\limiter-style\panel\gt7\ANSWER.md`. The panel does not run again.

- **Fixed before the merge, in 479a6d99:** rows 1 to 6 (on this dash 4 to 6: a test that the run rests through every bounce with the tile on its frame, the two pages that told the old look, and the sentence about GT7's pink).
- **Lead · Design on rows 7 to 9** (20:55 UTC): the pink run right over the gear as the steady limiter sign was a yes, and a no since the cold read below; the falloff in the pink lens, built here
- **Cold read on the final frames** (21:50 UTC, `ANSWER.md`, section 3a): one fresh reader, on the frames of 479a6d99, logos masked: gear and speed right on every frame, the gear seen first. **RL12 is a no:** in a still the pink run is not told apart from the shift's red (1.10:1 at the glance); the reader took the shift frame for the limiter. Lead · Design, 21:55 UTC: "**PR 240, the two GT7 dashes: yes, it merges as it is, once goldens and checks are green.** The cold read is right and I was wrong: the pink run is not told apart from the shift's red in a still. The steady sign comes with boards r14 and v4: the gear tile turns white on the limiter and stays white. Until then the flash tells it, and the change makes nothing worse." V13 is a no too: the reader named no maker.
- **Reported, older than this change:** rows 13 to 22, now in `TASK.md`.
- **GPU at 3840x2160** (RTX 3070 Ti Laptop, DX12, whole card, `--release`): idle 0.148, cruise 0.252, redline 0.343, drift 0.251, shift held 0.340, limiter held 0.343 ms; 60-frame sequence p50 0.252, p99 0.338 ms. The highest of three runs on 479a6d99, the code of this change; the budget is 0.5 ms.
- **CPU:** owed; the ten dashes with the new revs are benched together.
