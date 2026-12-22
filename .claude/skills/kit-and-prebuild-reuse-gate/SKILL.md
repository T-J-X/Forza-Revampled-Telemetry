---
name: kit-and-prebuild-reuse-gate
description: Mandatory inventory before Penpot and before asset-forge, and asset-vetting gate for FH6 WheelDash clusters. Inventories existing crates/fh6-kit shaders and modules, assets/clusters/<snake_name>/prebuild/ maps and sprites, tools/asset-forge/src/hero/ parts and materials, and shared fh6-clusters components (common/, housing.rs, review.rs including RACE_PAGE/LapTracker when present on main), and vets prebuilt/ComfyUI textures at 1:1 for tiling, edges, and alpha fringes before shipping. Findings and yes/no only, never scores.
---

# Kit & Prebuild Reuse Gate

Mandatory reuse inventory gate run **before** Penpot design (Step 2) and **before** ComfyUI / Blender jobs (`asset-forge`, Steps 3–4), then verified against final code at Closing Review (Step 10) and in the six-lead panel (#4 Technical artist, #5 Rust systems). Keeps `AGENTS.md` rule 12: findings and `yes` / `no` / `NOT ASSESSED` answers only — never scores, grades, severity labels, or verdict panels.

## 1. When

| Moment | Gate | Output |
|---|---|---|
| Pre-Penpot (`CLUSTER_PROMPT.md` step 2, after `RESEARCH.md` & 5-golden inspection) | `KPR1`–`KPR5` | Reuse inventory section in `RESEARCH.md` |
| Pre-forge (`CLUSTER_PROMPT.md` steps 3–4, before `asset-forge`) | `KPR1`, `KPR4`, `KPR5`, `KPR8`, `KPR9` | `ASSETS.md` plan & `recipes/<snake_name>.rs` |
| Closing review (`CLUSTER_PROMPT.md` step 10) & Panel (#4, #5) | `KPR1`–`KPR9` | `## Review findings` / `## Review panel` in `HANDOVER.md` |

## 2. Rules

1. **No Penpot board and no asset-forge job until inventoried.** A thread must check every table below and record what applies before drawing boards or queuing a job on the PC's card (`gpu-lock --lane local`; the rented cloud lane is closed).
2. **Reuse before building.** Never hand-roll WGSL approximations, duplicate `common/` widgets, or re-render prebuilt hardware/computed maps when the kit, `hero/`, or `prebuild/` already provides them. Any custom replacement requires a written technical justification (`KPR5`).
3. **Never ship an asset on trust (`KPR8`, `KPR9`).** Inspect every prebuilt or ComfyUI texture/sprite at 1:1 for seamless tiling, edge smoothness, and alpha fringes before shipping. Reject defective assets (e.g., jagged ribbons like `fuse_line`, non-tiling SDXL caustics, or streaky rev textures) and replace them with procedural or ray-traced `fh6-kit` shaders. When prompting ComfyUI/SDXL for surface grain or paint, describe **only the raw material** (never mention "gauges", "dials", "speedometer", or "tachometer", or SDXL hallucinates ghost numerals into the paint) and inspect raw SDXL tiles at 1:1 before passing them to Blender.
4. **No scores or verdicts.** Answer each line `yes`, `no`, or `NOT ASSESSED` with exact file/module citations.

## 3. Canonical Repo Inventory

### 3.1 `crates/fh6-kit` Shaders & Modules
Check `crates/fh6-kit/src/lib.rs` and `crates/fh6-kit/src/shaders/` before proposing custom rendering:

| Surface | Path | Key Capabilities |
|---|---|---|
| SDF & optical glass shader | `crates/fh6-kit/src/shaders/shape.wgsl` | `optic_glass`, `glass_frame`, `glass_delta`, `glass_field`, `fresnel3`, `fresnel_metal3`, `brushed_dg`, `softbox`, `studio`, `ring_light`, `oct_uv`, `world_uv`, `eval_paint`, `blob_field`, `sd_seven`, `sd_hex_segment`, `sd_bar`, `sd_chevron`, `sd_polyline`, `sd_polygon` |
| Post & resolve | `crates/fh6-kit/src/shaders/post.wgsl` | `fs_down`, `fs_blur`, `fs_composite`, `encode`, `fs_resolve` |
| Bloom pyramid | `crates/fh6-kit/src/shaders/bloom.wgsl` | `cs_down`, `cs_up` (dual-filter Kawase) |
| Legibility pools | `crates/fh6-kit/src/shaders/pool.wgsl` | `Pool` / `MAX_POOLS = 6` soft black legibility backing (`pool.rs`) |
| Fluid solver | `crates/fh6-kit/src/shaders/fluid.wgsl` | Compute Navier-Stokes (`splat_velocity`, `splat_dye`, `curl`, `vorticity`, `advect_*`, `fluid.rs`) |
| 3D glTF mesh pass | `crates/fh6-kit/src/shaders/mesh.wgsl` | `vs_mesh`, `fs_mesh` (`mesh.rs`: `Meshes`, `MeshId`, `MeshDraw`) |
| Kit Rust modules | `crates/fh6-kit/src/` | `optics.rs` (`Dispersion`, `Profile`, `Sight`, `Conductor`, `Metal`, `Layer`, `ggx_specular*`, `thin_film_reflectance`, `multilayer*`), `paint.rs` (`OpticalGlass`, `Environment`, `Refraction`, `Ripple`, `PlaneWave`, `StandingWaves`, `Grooves`, `Brushed`, `RingLight`, `Gradient`, `ImagePaint`), `scrim.rs` (`dome`, `draw_scrim`, `Wash`), `particles.rs` (`Emitter`, `CurlNoise`), `noise.rs` (`simplex2/3`, `fbm2`, `curl2`), `perspective.rs` (`Camera25`, `RoadCurve`), `shape.rs` (`TickRing`, `SegmentedBar`, `Dome`, `Outline`, `Piece`), `anim.rs` (`Spring`, `Smoothed`, `Hysteresis`, `Strobe`, `StrobeClock`, `Tween`), `color.rs` (`Color`, `Oklab`, `Oklch`), `logo.rs` (`LogoIndex`, `CarLogo`, `DialLoader`) |

### 3.2 `assets/clusters/<snake_name>/prebuild/` & `tools/asset-forge`
- Inspect `assets/clusters/<snake_name>/prebuild/manifest.json` (plus `README.md`, `sheet.png`, `computed/`, `sprites/`) and `program/phases/07-cluster-factory/PREBUILD.md`.
- Check shared prebuilt assets before generating new ones: `kinetic_liquid_metal/prebuild/computed/` (octahedral studio env, env band, chrome/mercury matcaps & Fresnel LUTs, thin-film LUTs) and `liquid_glass` studio plate.
- Inspect `tools/asset-forge/src/prebuild/kits.rs` (prebuild source) and `tools/asset-forge/src/hero/` (`bpy.rs`, `frame.rs`, `geom.rs`, `mat.rs`, `part.rs`, `rig.rs`, `sdxl.rs`, `texture.rs`) — recipes must call the hero library rather than hand-rolling bpy strings or ad-hoc ComfyUI graphs.

### 3.3 `crates/fh6-clusters` Shared Components, Housing & Review Harness
- **Housing (`crates/fh6-clusters/src/housing.rs`):** `default_for`, `has_housing`, `shown`, `set` (mandatory for AMG MBUX `Some(false)` and any optional housing).
- **Review harness (`crates/fh6-clusters/src/review.rs`):** `ReviewState`, `STATES`, `sequence_frame`, `DriveContext`, `Driver` — plus `review::RACE_PAGE` / `RaceState` / `Driver::settle_race` when present on `main` (introduced by PR #47 / `BoschDdu` race page; check `crates/fh6-clusters/src/review.rs` and `common/race.rs` or `clusters/bosch_ddu/race.rs`).
- **Shared components (`crates/fh6-clusters/src/common/`):**
  - `mod.rs` (`ShiftLights`, `GearGlyph`, `SpeedReadout`, `VirtualLight`)
  - `shift.rs` (`PodShape`, `PodStyle`, `draw_pod`, `LimiterCue`, `draw_rail`)
  - `hero_gear.rs` (`HeroGear`), `speed.rs` (`TabularSpeed`), `label.rs` (`micro_label`, `shy`, `logo_zone`, `metric`)
  - `tach.rs` (`TachArc`, `TachBar`, `TachChevron`, `LimiterCue`, `ChevronZones`)
  - `needle_dial.rs` (`NeedleDial`, `DialConfig`, `DialScale`, `DialMode`, `Afterimage`, `Lume`, `OperatingBand`)
  - `bezel.rs` (`Bezel`, `BezelForm`, `BezelVariant`, `lit_rim`, `chamfer_level`, `on_screen`, `over_clear`, `level_alpha`, `octagon`)
  - `glass_plate.rs` (`GlassPlate`, `GlassVariant`, `squircle`, `dimming_pad`, `legibility_halo`)
  - `ribbon.rs` (`PathRibbon`, `RibbonStyle`, `arch_270`)
  - `seg7.rs` (`Seg7Digit`, `Seg7Number`, `Seg7Geometry`, `draw_speed`, `draw_scanlines`)
  - `race.rs` (`AlarmLamp`, `AlarmColumn`, `DataTile`, `TileFormat`, `draw_fixed`, `tc_condition`, `abs_condition`, `rev_condition`, `tyre_condition`; plus `LapTracker` when promoted to `common/race.rs` from PR #47 `clusters/bosch_ddu/race.rs`)
  - `adas_road.rs` (`AdasRoad`, `AdasInput`, `Underglow`, `curvature`, `ego_yaw`, `braking_distance`)
  - `gball.rs` (`GBall`, `felt_force`), `tyre_slip.rs` (`TyreSlipQuad`, `Corner`), `signed_bar.rs` (`SignedBar`, `SignedSource`, `AccelTone`)
  - `liquid.rs` (`LiquidMetal`, `LiquidSurface`, `LiquidChannel`, `Droplets`, `Underlay`), `scaffold.rs` (`Scaffold`)

## 4. Fixed Checklist

| # | Stage | Check (`yes` / `no` / `NOT ASSESSED`) | Required evidence |
|---|---|---|---|
| `KPR1` | Pre-Penpot / Pre-Forge | **Prebuild manifest inspected:** `assets/clusters/<snake_name>/prebuild/manifest.json` (or `PREBUILD.md` no-prebuild note) and Drive `<snake_name>/prebuild/` are read and listed in `RESEARCH.md` before drawing boards or queuing `asset-forge`. | `RESEARCH.md` prebuild section + `manifest.json` path |
| `KPR2` | Pre-Penpot | **`fh6-kit` primitive inventory:** Every optical, fluid, particle, mesh, pool, scrim, spring/hysteresis, and logo requirement is mapped to existing `crates/fh6-kit` shaders and modules before board design. | `RESEARCH.md` / `spec.md` kit-mapping list |
| `KPR3` | Pre-Penpot | **`fh6-clusters` shared-component inventory:** Applicable `common/` widgets, `housing.rs`, and `review.rs` (`RACE_PAGE` / `LapTracker` when present on `main`) are listed and reused instead of duplicated. | `RESEARCH.md` / `mod.rs` imports |
| `KPR4` | Pre-Forge | **`hero/` & shared-asset reuse:** `tools/asset-forge/src/hero/` (`Scene`, `Rig`, `Mat`, `Part`, `geom`, `sdxl`, `texture`) and shared prebuilds (`kinetic_liquid_metal/prebuild/computed/`, `liquid_glass` plate) are reused; zero hand-rolled bpy scripts or redundant ComfyUI/Blender renders queued. | `recipes/<snake_name>.rs` + `ASSETS.md` |
| `KPR5` | Both | **Justified departures only:** Any new hero part/material, custom helper, or optical effect outside the existing inventory has a written technical justification in `RESEARCH.md` / `HANDOVER.md` (and new optical effects added to `docs/specs/optics.md` with source first). | `HANDOVER.md` + `docs/specs/optics.md` diff if touched |
| `KPR6` | Closing | **Procedural fallback intact:** Every prebuild/recipe asset loaded in `mod.rs` has a clean fallback when `setup.assets` is `None`, and `cargo test -p fh6-clusters --test dash_gates` passes. | `mod.rs` fallback branches + `dash_gates` output |
| `KPR7` | Closing | **Final code matches reuse plan:** Final `mod.rs` and `recipes/<snake_name>.rs` match the recorded inventory with zero orphaned helpers or unused prebuild files. | `mod.rs`, `recipes/<snake_name>.rs`, `ASSETS.md` |
| `KPR8` | Pre-Forge / Closing | **Asset quality vetting (never ship on trust):** Every prebuilt or ComfyUI texture/sprite is inspected at 1:1 for seamless tiling, edge smoothness, and alpha fringes before shipping; defective assets (e.g., jagged ribbons like `fuse_line`, non-tiling SDXL caustics, or streaky rev textures) are rejected and replaced with procedural or ray-traced `fh6-kit` shaders. | 1:1 asset tiles/inspection notes + `ASSETS.md` / `mod.rs` shader replacement |
| `KPR9` | Pre-Forge / Closing | **SDXL material-bleed hygiene (raw material prompts + 1:1 tile check):** ComfyUI/SDXL surface-grain and paint prompts describe **only the raw material** (never mentioning "gauges", "dials", "speedometer", or "tachometer", which cause SDXL to hallucinate ghost numerals/ticks into the paint), and raw SDXL tiles are inspected at 1:1 for zero ghost glyphs or artifacts before passing them to Blender. | `recipes/<snake_name>.rs` SDXL prompts + 1:1 raw tile inspection notes |

## 5. Output Format

Record only findings and `yes` / `no` / `NOT ASSESSED` answers in `RESEARCH.md` / `HANDOVER.md` (never numeric scores or verdicts):

```markdown
### Kit & Prebuild Reuse Gate
- `KPR1`: yes — <manifest.json / PREBUILD.md status>
- `KPR2`: yes — <fh6-kit modules & shaders used>
...
- Findings:
  - <file/asset>: <duplicate helper or unused prebuild found, and smallest fix>
```
