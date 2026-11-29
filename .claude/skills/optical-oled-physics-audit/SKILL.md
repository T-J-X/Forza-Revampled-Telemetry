---
name: optical-oled-physics-audit
description: Audits an FH6 WheelDash cluster for LG C1 4K OLED optical physics: linear-space luminance vs encoded-alpha dimming (bezel::over_clear / bezel::level_alpha and housing::shown), studio specular softness, optical glass fidelity, cyan and static-pixel burn-in under 20% (including free-roam fuel >= 0.995 guards), parked/dimmed GPU cost <= 0.5 ms, daylight white-bonnet contrast for hood views, and premultiplied-alpha edge hygiene. Use at Step 5 (direction check), Step 7 (verify), Step 10 (closing review), and in the six-lead panel. Findings and yes/no only, never scores.
---

# Optical & OLED Physics Audit

Audits linear-light compositing, studio specular physics, optical glass, burn-in safety, parked/dimmed GPU cost, free-roam static-indicator guards, and daylight white-bonnet contrast against `docs/DESIGN_BAR.md`, `docs/specs/optics.md`, and `docs/kit/README.md` §13 on a 55" LG C1 4K OLED (`#000000` off pixels). Keeps `AGENTS.md` rule 12: findings and `yes` / `no` / `NOT ASSESSED` answers only — never scores, grades, severity labels, or verdict panels.

## 1. When

| Moment | Scope | Output |
|---|---|---|
| Direction check (`CLUSTER_PROMPT.md` step 5) | Lines marked **DC** (`OOP1`–`OOP4`, `OOP11`) | `## Direction check` in `HANDOVER.md` |
| Verify & Closing review (`CLUSTER_PROMPT.md` steps 7, 10) | All lines (`OOP1`–`OOP11`) | `## Review findings` in `HANDOVER.md` |
| Six-lead review panel (`references/panel.md`) | Leads #1 (Design director), #2 (HMI/UX), #4 (Technical artist) | `## Review panel` in `HANDOVER.md` |

## 2. Rules

1. **No scores or verdicts.** Report measurements (relative luminance, contrast ratio, non-black pixel count) against fixed thresholds only — never numeric scores, grades, severity tags, or pass/fail verdicts.
2. **`NOT ASSESSED` is never `yes`.** Mark `OOP4` `NOT ASSESSED` if the dash has no optical glass, and `OOP6` `NOT ASSESSED` if the catalog lists cockpit view only.
3. **Probe plain `<state>.png`, not only `<state>_cockpit.png`.** The kit blends in linear light inside a frame (`crates/fh6-kit/src/shaders/post.wgsl` `fs_resolve`), while DWM blends encoded sRGB coverage over desktop/game frames (`docs/kit/README.md` §13). Always inspect `<state>.png` with `visual-review probe` and `stretch`.
4. **Hood white-bonnet `--over` caveat.** `visual-review glance --over` refuses opaque black-flattened PNGs produced by `preview-export` (`fh6-visual-review` §8). Verify daylight white-bonnet (`#FFFFFF`) legibility through `crop`/`probe` + black-core / keyline / `Pool` / `dimming_pad` / `legibility_halo` geometry and `Color::contrast_on_black` math, and mark `glance --over` `NOT ASSESSED` when only opaque `preview-export` PNGs exist.

## 3. Required Inputs & Commands

```bash
VR="cargo run --release -p visual-review --"

# 1. Plain-frame luminance, corners, and near-black floor (never cockpit composite alone)
$VR probe mockups/<Name>/01_idle.png --view cockpit
$VR probe mockups/<Name>/02_mid_cruise.png --view cockpit
$VR stretch mockups/<Name>/01_idle.png --max 8 --view cockpit --out mockups/<Name>/review/oop_stretch_01.png
$VR stretch mockups/<Name>/03_redline_strobe.png --max 8 --view cockpit --out mockups/<Name>/review/oop_stretch_03.png

# 2. Static & cyan burn-in audit across states + sequence frames 10..59 (0.20 relative luminance cap)
$VR static mockups/<Name>/01_idle.png mockups/<Name>/02_mid_cruise.png mockups/<Name>/03_redline_strobe.png mockups/<Name>/04_drift_braking.png mockups/<Name>/sequence/frame_10.png mockups/<Name>/sequence/frame_29.png mockups/<Name>/sequence/frame_45.png mockups/<Name>/sequence/frame_59.png --view cockpit --mask <LOGO_X,Y,W,H> --out mockups/<Name>/review/oop_static.png

# 3. 3x specular, glass rim, and premultiplied-edge inspection
$VR tiles mockups/<Name>/02_mid_cruise.png --view cockpit --zoom 3 --out mockups/<Name>/review/oop_tiles_3x_02
$VR tiles mockups/<Name>/04_drift_braking.png --view cockpit --zoom 3 --out mockups/<Name>/review/oop_tiles_3x_04

# 4. Hood white-bonnet legibility (when catalog lists hood / cockpit+hood / raised HUD)
$VR crop mockups/<Name>/hood_02_mid_cruise.png --view hood --anchor hood --out mockups/<Name>/review/oop_hood_crop.png
$VR probe mockups/<Name>/hood_02_mid_cruise.png --view hood --anchor hood

# 5. Parked / idle-dimmed OLED burn-in GPU & CPU bench (>30 s idle wait)
cargo run --release -p mock-udp -- --scenario parked --port 8000 --duration 90 --rate-hz 60
cargo run --release -p fh6-app --bin FH6_WheelDash -- --demo --cluster <Name> --stats --bench-seconds 60 --bench-out mockups/<Name>/parked_bench.md
```

Code paths to inspect alongside renders: `crates/fh6-kit/src/{color.rs,optics.rs,paint.rs,pool.rs,scrim.rs}`, `crates/fh6-kit/src/shaders/{shape.wgsl,post.wgsl,pool.wgsl,bloom.wgsl}`, `crates/fh6-clusters/src/common/bezel.rs` (`over_clear`, `level_alpha`), `crates/fh6-clusters/src/housing.rs` (`shown`), and the cluster's `mod.rs`.

## 4. Fixed Checklist

| # | Gate | Check (`yes` / `no` / `NOT ASSESSED`) | Required evidence |
|---|---|---|---|
| `OOP1` | **DC** | **Linear-space luminance vs encoded-alpha dimming:** Dim labels, ticks, and lights over transparent `#000000` scale light via `Color::intensity` (keeping coverage) rather than low `alpha`/`fade` (which collapses under DWM encoded blending); opaque cores use `0.9+` alpha (`docs/kit/README.md` §13, `shaders/post.wgsl`); `probe` on plain `<state>.png` matches target luminance. | `probe` output on `<state>.png` + `mod.rs` colour/alpha calls |
| `OOP2` | **DC** | **True-black OLED floor & zero stray light:** `visual-review stretch` shows `#000000` (0) outside envelope + 40 px, `probe` reports frame corners off, dark gradients show zero banding or `p.glow` 3-sigma box edges, and there is no grey/navy wash or unrequested full-canvas slab. | `oop_stretch_01.png`, `oop_stretch_03.png`, `probe` corner check |
| `OOP3` | **DC** | **Studio specular softness & GGX roll-off:** Specular highlights (`OpticalGlass`, `optics::ggx_specular`/`ggx_specular_aniso`, `RingLight`, `softbox`/`studio` in `shaders/shape.wgsl`, Blender plates) roll off smoothly from hot core to shadow with zero flat `#FFFFFF` plateaus, zero knife-edge vector strokes, and consistent key-light azimuth (`-135°` at rest, shifting together between `02` and `04`). | `oop_tiles_3x_02/`, `oop_tiles_3x_04/`, `materials.md` L1–L5, M5–M7 |
| `OOP4` | **DC** | **Optical glass fidelity** *(glass dashes only; else `NOT ASSESSED`)*: Clear over `#000000` with thin crisp rims scaled to piece size/curvature, bends underlying geometry (`optic_glass` / `docs/specs/optics.md`), no flat alpha frost/tint inside the body, no glass stacked on glass (`materials.md` G1–G23). | `oop_tiles_3x_02/`, `04_drift_braking_crop.png`, `materials.md` G-checks |
| `OOP5` | — | **Cyan & static-pixel burn-in `< 20%`:** `visual-review static` across all 4 states and sequence frames `10..59` keeps every unchanged pixel (especially cyan/blue bezels, static rings, dividers, and gauge tracks) at or below `0.20` relative luminance and dimmer than live data; zero bright static burn-in rings exist. | `oop_static.png` + `static` area list |
| `OOP6` | — | **Daylight white-bonnet hood contrast** *(hood / cockpit+hood / raised HUD dashes only; else `NOT ASSESSED`)*: Glyphs, needles, dividers, and logos carry black cores, black keylines, or `Pool` (`shaders/pool.wgsl`) / `dimming_pad` / `legibility_halo` backing sized so text meets `4.5:1` (gear `7:1`, graphics `3:1`) over a `#FFFFFF` bonnet without opaque boxes; mark `glance --over` `NOT ASSESSED` if only opaque `preview-export` PNGs exist. | `oop_hood_crop.png`, `probe`, `mod.rs` keyline/`Pool` backing geometry |
| `OOP7` | — | **Premultiplied-alpha edge hygiene:** 3x `tiles` / `crop` along sprite, plate, and SDF edges show zero dark double-premultiplied fringes and zero pale straight-alpha rings (`materials.md` S4). | `oop_tiles_3x_02/` edge inspection |
| `OOP8` | — | **Bloom & emissive containment:** Bloom (`shaders/bloom.wgsl`) is scoped to rank 1–3 lights, rank 4 backgrounds/wings never bloom, and glow tails decay cleanly to zero without layer-bound clipping. | `03_redline_strobe_crop.png`, `oop_stretch_03.png`, `mod.rs` layer tree |
| `OOP9` | — | **Parked/dimmed OLED burn-in GPU cost (`<= 0.5 ms`):** GPU cost is measured in the **parked/dimmed burn-in state** (`mock-udp --scenario parked` / dimmed frame bench) as well as active states, confirming zero regressions spiking past `0.5 ms` GPU (e.g., catching `BoschDdu`-style spikes past `0.5 ms` on 3–10% of frames while dimmed). | `parked_bench.md` / dimmed GPU p50 & p99 numbers alongside active `preview-export` timings |
| `OOP10` | — | **Free-roam static-indicator burn-in guards:** Static indicators that never drain in free roam are explicitly guarded (e.g., hide fuel rings at `fuel >= 0.995` and fall back race panels cleanly to live telemetry) so nothing trips the `20%` static burn-in luminance cap. | `mod.rs` fuel/free-roam guard lines + `oop_static.png` |
| `OOP11` | **DC** | **Transparent-pixel opacity & housing-toggle compliance:** Translucent parts drawn over transparent pixels use `bezel::over_clear` or `bezel::level_alpha` (never `bezel::on_screen`), and every dash with an optional housing reads and respects `fh6_clusters::housing::shown(input.config, ClusterTheme::<Name>)`. | `mod.rs` `bezel::over_clear`/`level_alpha` & `housing::shown` calls + `02_mid_cruise.png` `probe` |

## 5. Output Format

Record only findings and `yes` / `no` / `NOT ASSESSED` answers in `HANDOVER.md` (never numeric scores or verdicts):

```markdown
### Optical & OLED Physics Audit
- `OOP1`: yes — <probe output & mod.rs evidence>
- `OOP2`: yes — <stretch path & corner/stray-pixel count>
...
- Findings:
  - <file/render path>: <optical/OLED defect observed, and smallest fix>
```
