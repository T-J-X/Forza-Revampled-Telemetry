---
name: fh6-hmi-design-rules
description: Design rules for the FH6 WheelDash instrument clusters, Unified OSD and OEM dash blackout scrim on an LG C1 4K OLED. Use for any task that draws, restyles or reviews a cluster, the OSD, the OEM scrim, or exports or critiques mockups.
---

# FH6 HMI design rules

## The 7 rules
1. **Change the least that answers the problem.** Keep the anchors at `(1920, 1835)` for Cockpit and `(1920, 1760)` for Hood, and keep the working 324-byte telemetry decoder.
2. **A new element copies its nearest sibling.** Match typography, corner radii and 1 px specular borders so everything reads as one OEM motorsport design system.
3. **One thing leads.** Rank order:
   1. Hero gear plus the shift light / rev-limiter strobe
   2. Zero-jitter tabular speed (`000` / `888` ghost grid)
   3. Tach arc, light ribbon or chevron bar
   4. The visualisation under the speedo: TeslaAdas 3D traffic, the WindshieldHud road-map ribbon, Gt7HoodPro tyre slip and G
   5. Bezel, catchlights and micro-labels
4. **Things sit beside what they are about.** The road or map visual goes directly under the speedometer and gear pod.
5. **Use the lines already there.** Align to the steering-column centreline `X = 1920` and to symmetric vanishing points.
6. **The same thing looks the same.** Manufacturer colours come from `assets/car_brands/car_brands.json` (AutoBrand), across clusters, shift lights, the ego car and the OSD.
7. **LG C1 OLED first.** Use true `#000000` for off pixels (VFD cavities, 100% OEM blackout), or glass with crisp rims. New glass uses `fh6_kit::OpticalGlass` and `docs/specs/optics.md` (clear, tinted by absorption, no flat alpha); the legacy slab glass of the OSD and `common::glass_plate` keeps alpha 28..64 until they are rebuilt. Never a muddy grey or navy opaque box, and never a full-canvas fill.

## Glanceability
Hero gear, speed and shift lights must read in under 150 ms in peripheral vision at 220+ MPH.

## Views
- **Cockpit `[3]` (wheel-less):** the cluster sits in the steering-column gap, and the OEM dash is covered by the plate the driver picks (`OemDashStyle`, `OemDashOpaquePct`).
- **Hood `[4]`:** `BonnetHudStyle` (default `Gt7HoodPro`), with the scrim forced to 0%.
- **Camera ring:** RB cycles `(i + 1) % 6`.
- **OSD:** hold View `0x0020` for 400 ms by default; remappable. It is never bound to A, B, X or Y.

## OEM scrim
One blanking plate for each car, over its whole dial set, under an arched lip like the car's own hood. No factory dial ever shows beside it, on any car; a car with no fit gets one large board. The spec is `docs/design/SCRIM_FIT.md` §2b and §2c.
- **Finish:** dark forged carbon, frosted (the default) or gloss, with a machined edge and four Dzus fasteners. The driver can pick the frosted plate with a soft shadow, plain black, or a soft black shadow instead. All share one outline.
- **Light:** a static plate stays at or under 0.20 linear (p95) with sparse glints at 0.35 or less, under every position of the key. That cap belongs in the asset (`asset-forge scrim-plate`), never in a tint at draw time. The face is drawn at one texel to a device pixel.
- **The dash stands on something:** black glass 12 px past its marks, or its own case. Nothing it lights stands on bare carbon.

## Cluster briefs
Each cluster's brief is `crates/fh6-clusters/src/clusters/<snake_name>/spec.md` and its row in `program/phases/07-cluster-factory/CATALOG.md` (74 dashes in 9 categories, eight in each and nine in Retro and Abstract: Supercar, Hypercar, Motorsport, Retro, Liquid Glass, Apple Vision, Psychedelic, Sci-Fi and Abstract; the catalog as data is `crates/fh6-clusters/src/catalog.rs` and the theme list `crates/fh6-core/src/theme.rs`). The brief is a starting point: the real car's display comes first (`RESEARCH.md` in the same folder). Glass, reflective and spectral optics follow `docs/specs/optics.md`.

## Hybrid rendering
Composite the cached PNG from `assets/` when it is present, and always have a procedural fallback; never fail on a missing asset. Take colours and typography from `data/design_tokens.json`, not hardcoded hex values.

## Reviewing
To review a render, a board or the motion sequence (your own included), also load the `fh6-visual-review` skill: the fixed yes/no checklist, the procedure that keeps a self-review honest, and the `visual-review` tool (`cargo run --release -p visual-review -- --help`). Claude sees a full 4K frame at about 0.4x, so detail is judged on 1:1 tiles, never on the full frame. No scores.

## Reference images
- `assets/reference/cockpit_with_wheel.jpg`: stock in-car cockpit, the background for the in-cockpit compositor
- `assets/reference/target_wide_cockpit_fov.jpg`: the target wide FOV and low seat
