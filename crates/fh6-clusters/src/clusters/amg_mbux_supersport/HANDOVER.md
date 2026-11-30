# HANDOVER: Dash · AmgMbuxSupersport (catalog row 49)

**Thread / branch:** "Build AmgMbuxSupersport dash", `claude/project-thread-yw1el9`, draft pull request #21  **Date:** 2026-11-29  **Result:** in progress (direction check)

The AMG-only Supersport menu of the second-generation MBUX driver display (AMG GT C192, SL R232) in its blue colourway, rebuilt 1:1 from the real screen and taken further with telemetry-driven ideas. Findings and yes/no answers only; there are no scores in this file.

## What was built
- **Research:** [RESEARCH.md](RESEARCH.md): the deliberate changes, what the photos and the owner-video frames show (the tunnel, the mirrored inside-to-outside rev scales, the fire walls, the jets, the outer torque and power arcs, the orange gear with its rolling strip), the five-golden inspection, the kit and prebuild reuse gate, the sibling check and the scale pre-flight across car specs.
- **Board:** Penpot page `07 · AmgMbuxSupersport`, board v4 (4 states and the motion board; IDs in [README.md](README.md)). Its artwork is generated from the same geometry model as `geom.rs`.
- **Dash:** `geom.rs` (the zone table, the measured rev-scale map `RevScale`, torque from power, the wedge-row maths for the halftone) and `mod.rs` (the `Cluster`).
- **Asset recipe:** `tools/asset-forge/src/recipes/amg_mbux_supersport.rs`: an SDXL panorama of layered ridges screened into halftone hills (silhouette and ridge light), then a Blender relief of the tunnel through the hero library (anodised wall panels, raised ribs, polished frame rim, floor with lane rails, the arc rails) at the three key azimuths.
- **Matrix:** the dash's row in `docs/TELEMETRY_USAGE_MATRIX.md`.

## Telemetry
- **Read as they are:** rpm (current, idle, limiter), gear, speed, throttle, power, boost (engine page), the race flag, the car ordinal (resets the peaks).
- **Derived:** torque from power when the packet's torque reads 0 (τ = P·60 / (2π·max(rpm, idle, 500)), labelled `MODEL` on the dash); the horizon's roll and lift and the virtual light from the smoothed lateral and longitudinal G; the distance driven (lane dashes) from the speed.
- **Torque field:** `telemetry.torque` (main 60c99c9) is used when it is above 0; the golden packets do not carry it, so every review render shows the derived value.

## Assets and masters
See [ASSETS.md](../../../../../assets/clusters/amg_mbux_supersport/ASSETS.md). Masters on Drive `FH6 WheelDash v2 - 4K Masters\amg_mbux_supersport\`: `hills_raw.png` (6144×2560 SDXL panorama), `hero_amg_mbux_supersport_tunnel\` (beauty_0..2 at 2880×1120, normal, height, depth, AO), `board_v1..v3\`, `prebuild\`, `references\`.

Prebuilt kit: `fire_jet_band` (the jet's glow body) and `horizon_haze` (the glow at the tunnel's end) are used; `fuse_line` and `flame_front_loop` were rejected at 1:1 (RESEARCH.md, KPR5) and `fuse_sparks` is not used (the sparks are two primitives each, cheaper than a sprite atlas and as clean at their 2–4 px size); `blue_perforated_panel` is a master only.

## Performance (RTX card, `preview-export --cluster AmgMbuxSupersport`, 4K, median of the timed frames)
- First build: 1.2 to 1.9 ms GPU per state. After the first round (rect gradients for the tunnel light, one bloom layer): 0.41 to 0.64 ms, sequence p99 0.66 ms.
- Cost per part, measured by switching each part off in turn (redline state, 0.636 ms): the tunnel 0.29 (its light fill 0.068, the crossfade plate about 0.08, the top shade 0.03, the hills 0.027), the bloom layer 0.085 in every state, the four plasma ribbons 0.073, the walls 0.047, the floor 0.05, the halftone dots 0.03; scales, arcs, numerals, horizon and logo near 0.
- Cause: a polygon costs its point count on every pixel of its box, so the 58-point ribbons and 50-point walls were the dear parts, and the full-plate draws paid for empty plate.
- Fix: the ribbons and walls are chains of butt-ended tapered lines (each costs its own small box; round joins were tried first and doubled the bloom, because every draw adds its light to the bloom buffer); the plate draws cover only the relief's extent; the tunnel light skips its transparent centre; the floor has 8 points and its rim is drawn edge by edge; the upshift rings stop where they leave the top clip.
- Now: 01 idle 0.337 ms, 02 mid cruise 0.426, 03 redline 0.458, 04 drift braking 0.442; sequence p50 0.447, p99 0.465 (budget 0.5). The look is unchanged within the golden tolerance (03 against the earlier render: 0.30% of pixels over dE 3, `mockups/AmgMbuxSupersport/review/perf/03b/`).

## Changes from the real display and from the brief
- No bottom band (fuel, range, time, temperatures, telltales, the R N D P stack) and no assistance icons: no telemetry. The space goes to the logo zone.
- No maker's mark: the logo zone shows the car's brand or the driver's custom name.
- No upshift strip (TJS 09:52); the shift cue is the walls in the red gate, which burns steady. Nothing strobes.
- Speed bolder and larger than the real thin numeral (TJS 09:12).
- `M` tag in the palette's primary, not literal yellow.
- The catalog brief's round rev counter with wings is the first-generation display; the second generation (the target) is the tunnel, so the tunnel wins (CATALOG: "where the frames and this brief disagree, the frames win").
- Added (own ideas): the plasma ribbon, the sparks, the load-lit hills, the g-driven horizon, the upshift light rings, the lane dashes driven by distance.
