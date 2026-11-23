# HANDOVER: Cluster · Valkyrie LMP1 (catalog row 13, Race Dash, build #16)

**Chat / branch:** cluster chat `claude/cluster-valkyrielmp1-b94680`  **Date:** 2026-11-23  **Result:** CRITIQUE_PENDING

## Exit criteria (`CLUSTER_PROMPT.md`)
| Criterion | Met? | Evidence |
|---|---|---|
| Design board has 4 states per view | ✅ | Penpot page `07 · ValkyrieLmp1` (page ID `0642f537-df59-8061-8008-fdd5a2ae4179`): four cockpit and four hood 3840×2160 boards with the envelope and anchor guides, plus a motion-notes board (IDs below). HTML board: `mockups/ValkyrieLmp1/index.html`. |
| Module complete, no TODOs, goldens pass | ✅ | `mod.rs` (zone table, `Geom`, `Faces`, arc modes, gear strip); 5 unit tests and the golden test pass |
| 4K renders + 60-frame sequence | ✅ | `cargo run --release -p preview-export -- --cluster ValkyrieLmp1` |
| Live demo, GPU under 0.5 ms | LIVE_PENDING | see "Performance" |
| Critique passed, with notes | CRITIQUE_PENDING | see "Critique" |
| Bespoke Blender + ComfyUI assets, visibly used | ✅ | see "Assets"; before / after below |
| Handover written | ✅ | this file |

Penpot boards: cockpit `01_idle` `9e0d7b3c-d7c9-803c-8008-fdde4c7c7200`, `02_mid_cruise` `…fdde659d45cd`, `03_redline_strobe` `…fdde68a718df`, `04_drift_braking` `…fdde6e270899`; hood `01_idle` `…fdde71469d0d`, `02_mid_cruise` `…fdde7650fcbd`, `03_redline_strobe` `…fdde7938daa3`, `04_drift_braking` `…fdde7c1c80aa`; motion notes `…fdde8d6a1c42`.

## The reference pass, and why this is not the catalog brief
The merged CLUSTER_PROMPT now says a cluster named after a real car must be recognisable as that car's real display, following the real car where the brief invents something. The catalog brief (a forged-carbon yoke, a 15-LED crown over a portrait gear well with a perimeter tach, a lap-delta crown, an engineer trace) is not what a Valkyrie has. Reference pass (owner and press photos of the Valkyrie road car's wheel, press photos of the Valkyrie LM / Hypercar race wheel):

- **The road car's screen** (the display owners know): a round rev dial centred on the screen, white italic numerals inside a ring of fine ticks, a red redline band on the outer edge, a short red radial pointer, a thin inner circle holding `x1000rpm`, `km/h` and a huge italic speed framed by two thin lines with red end ticks, an `R N 1` gear strip in the dial's open bottom, curved stacks of grey bars hugging the dial either side (coolant and oil temperature), hatched strips in the top corners, telltales and small values in the bottom corners.
- **The LM / Hypercar race wheel** (the "LMP1" of the name): a black carbon face, an arc of small round shift LEDs across the top above a landscape screen, columns of round push buttons down both sides, knurled black rotaries (one in a printed multicolour position ring), the Aston wings under the screen.

ValkyrieLmp1 is the road car's screen on the race wheel's face. The race wheel's screen content is not public; the road car's is the recognisable one.

## What it is
**Hardware (the Blender render).** The race wheel's face, 1424 × 550 local px: a 14 px carbon-twill slab with angled shoulders; the window cut with a 45° chamfer; fifteen round LED pockets with smoked domed lenses on a gentle arc; a raised gunmetal pod with four round push buttons (printed white rings) down each side of the window; a diamond-knurled rotary on each shoulder inside a printed ten-colour position ring; four button-head screws. The car's logo (or the custom name) sits engraved under the window (`common::label::logo_zone`, dial variant). Two key-light renders crossfade with lateral G; the face parallaxes ±3 px.

**Screen** (true black, opaque):
1. **LED arc and gear strip (rank 1).** The arc's two modes below. The gear strip in the dial's open bottom: the current gear italic at cap 80, the neighbours at cap 48 and 35%; on a change it slides one place on the `fast` spring.
2. **Speed (rank 2).** Italic Saira Condensed, tabular, cap 80, centred on its own digits inside the inner circle, `×1000RPM` and the unit above it, two thin frame lines with red end ticks.
3. **Rev dial (rank 3).** 290° from 7:30, half-thousand ticks (major every thousand), italic numerals to the first whole thousand at or above the limiter. Ticks and numerals behind the pointer show full white, ahead 42%. The red pointer runs on the needle spring with rpm feed-forward. The red band runs from the second shift stage to the top of the scale.
4. **Rank 4.** Throttle (left) and brake (right) as 14-bar stacks curving round the dial, in the road car's place for coolant and oil; boost (left) and body slip (right, `caution` past 10°) as the hatched corner strips; longitudinal G and power (hp or kW with the speed unit) in the bottom corners.
5. **Rank 5.** Labels; the handbrake (red circled P) and launch (`LC`, green) telltales, shown only while true.

**Signature moments.**
- **Momentum arc.** Below the first shift stage the arc is a signed longitudinal-G meter at 40%: rightward in `go` while gaining speed, leftward in `warning` while braking, 1 LED = 0.1 g, clamped ±0.7 g, the centre LED a dim zero, dark at a standstill. In the frame the rpm reaches stage 1 it hard-switches to outside-in shift lights at full intensity (with a tight glow and a reduced bloom); it switches back only 120 rpm under the stage. The brief's lap-delta meter needs lap data the decoder does not have, so the same meter reads longitudinal G (the McLaren-style signed bar that vanishes at rest).
- **Limiter.** At the shift point all fifteen take `shift` and only the arc strobes (10 Hz, 50%, `ShiftLights`). The dial's red band ramps to a steady `shift` over 60 ms and holds it: the one never-flashing cue.
- **Gear strip slide** (above).

## Telemetry honesty
- **Decoded and golden-tested:** rpm (current, limiter, the shift point), gear, speed, longitudinal and lateral G, throttle, brake, handbrake, clutch, body slip (from velocity), power, boost.
- **Not decoded, so not shown:** the road car's coolant and oil temperatures, range, ambient temperature, TC level; the brief's lap delta, sectors, fuel, tyre temperatures and TC / ABS interventions.
- **Derived (my call):** the launch telltale (standing, in gear, throttle > 50% with the brake, handbrake or clutch held), as BoschDdu's LNCH.

## Assets (`assets/clusters/valkyrie_lmp1/`, own ledger `ASSETS.md`)
Recipe: `tools/asset-forge/src/recipes/valkyrie_lmp1.rs`. Build with `cargo run --release -p asset-forge -- build --set valkyrie_lmp1` (through Bash).

| File | Tool | What it adds |
|---|---|---|
| `carbon_twill.png` (1024², tileable data map) | **ComfyUI** (SDXL base + 4x-UltraSharp, seed 1633): a macro of a raw carbon-fibre tow | The filaments. SDXL draws fibre well but not a regular weave, so the recipe lays the macro into an exact 2×2 twill (16 tows per tile, 15 px tows on the face): R the tow height with the filaments, G the tow direction, B the filaments. Two forged-carbon attempts (SDXL swirls, then shards) were rejected: the real Valkyrie hub is twill. |
| `face_l160.png`, `face_l110.png` (2864 × 1116, 2 px per 4K px) | **Blender 5.3** Cycles (seed 1604, 192 samples) | The wheel face modelled in 3D (booleans for the window and the LED pockets). Carbon: the twill map drives the tow colour, the bump and the anisotropy direction per tow (metallic 0.6, anisotropy 0.8, mirror clear coat), so the weave flips light and dark as the key moves. Hero-rig lighting calibration (hard key 38°, dim overhead sky softbox, cool low rim strip, warm kicker). One render per key azimuth. |
| `led_on.png` (96², 3 px per px) | **Blender** | One lit shift LED: a domed lens back-lit through a white diffuser, hottest at the die; tinted live with the stage colour. |

Before / after (BEFORE_AFTER_PENDING).

## Renders
RENDERS_PENDING

## Performance (RTX 3070 Ti Laptop, 3840 × 2160)
PERF_PENDING

## Critique
CRITIQUE_PENDING

## Shared files touched
- asset-forge, one line each: `main.rs` `SETS` gains `"valkyrie_lmp1"`, `recipes/mod.rs` gains `pub mod valkyrie_lmp1;`, `sets/mod.rs` gains the `"valkyrie_lmp1"` arm.
- The forge rewrites the shared `assets/ASSETS.md` on every build; I reverted it each time. The cluster's own ledger is authoritative.
- `main` was merged into this branch (asset pipeline v2, the new CLUSTER_PROMPT rules) before the redesign.

## Shared change requests (for the conductor)
1. **Kit text:** `VAlign` has no cap-bottom alignment; labels that sit on a line use `Baseline`.
2. **Decoder (`fh6-core::telemetry`):** temperatures, lap data, fuel, slip ratios: the Valkyrie's coolant / oil stacks and the brief's lap-delta meter wait on them.
3. **Per-gear shift rpm** in `Signals` (the brief wants per-car, per-gear thresholds; the arc uses the palette stages of the shift point).
4. **asset-forge:** a `hero` part with boolean cut-outs (a window, pockets) would let face plates like this one use the hero library directly; this recipe does its own booleans at 1 Blender unit per px.

## My calls
MYCALLS_PENDING

## Known issues / debt
ISSUES_PENDING
