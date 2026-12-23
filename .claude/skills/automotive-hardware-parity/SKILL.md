---
name: automotive-hardware-parity
description: Audits an FH6 WheelDash cluster against real-world automotive hardware, the five shipped golden benchmarks, and Drive reference photos. Requires side-by-side reference-vs-render and before/after sheets; checks silhouette, proportions, envelope bounds, 4-digit power scaling, square emblem sizing, physical materials, typography, AMG MBUX and Retro house rules, and real-world state behavior. Use at Step 5 (direction check), Step 10 (closing review), and in the six-lead panel. Findings and yes/no only, never scores.
---

# Automotive Hardware Parity

Audits hardware fidelity of an FH6 WheelDash cluster against `docs/DESIGN_BAR.md`, `fh6-hmi-design-rules`, `fh6-visual-review/references/materials.md`, and the dash's `RESEARCH.md`. Keeps `AGENTS.md` rule 12: findings and `yes` / `no` / `NOT ASSESSED` answers only — never scores, grades, severity labels, or verdict panels.

## 1. When

| Moment | Scope | Output |
|---|---|---|
| Direction check (`CLUSTER_PROMPT.md` step 5) | Lines marked **DC** (`AHP1`–`AHP7`, `AHP11`) | `## Direction check` in `HANDOVER.md` |
| Closing review (`CLUSTER_PROMPT.md` step 10) | All lines (`AHP1`–`AHP12`) | `## Review findings` in `HANDOVER.md` |
| Six-lead review panel (`references/panel.md`) | Leads #1 (Design director), #3 (Research scout), #4 (Technical artist) | `## Review panel` in `HANDOVER.md` |

## 2. Rules

1. **No scores or verdicts.** Never output numeric scores, ratings, percent matches, letter grades, severity tags, or overall pass/fail verdicts. Measurements (degrees, px, delta-E) are evidence against a frozen tolerance, never a score.
2. **`NOT ASSESSED` is never `yes`.** Mark a line `NOT ASSESSED` with its exact reason when a dash lacks that part (e.g., `AHP6` on a non-AMG dash, `AHP7` on a non-Retro dash) or an input is missing. A DC line marked `NOT ASSESSED` for a missing required input blocks a `go`.
3. **See pixels 1:1 and check both orders.** Never judge fine materials, typography, or proportions on a downscaled 4K frame. Use `visual-review tiles` or `crop` at 1:1. Ask every side-by-side same/different comparison in both left/right orders (`R1|Render` and `Render|R1`); if the answer flips, settle it with `unwrap`, `probe`, or `--protractor`.
4. **Once per review point.** Feed findings into the fixed checklist; never rerun `cold-reviewer` or reword a prompt to chase a different answer.

## 3. Required Inputs & Commands

```bash
VR="cargo run --release -p visual-review --"

# 1. Side-by-side reference vs render (coarse blur first, then 1:1 detail; check both orders)
$VR sheet mockups/references/<Name>/R1.jpg mockups/<Name>/02_mid_cruise_crop.png --blur 4 --labels "R1|Render" --out mockups/<Name>/review/ahp_ref_coarse.png
$VR sheet mockups/references/<Name>/R1.jpg mockups/<Name>/02_mid_cruise_crop.png --labels "R1|Render" --out mockups/<Name>/review/ahp_ref_1to1.png
$VR sheet mockups/<Name>/02_mid_cruise_crop.png mockups/references/<Name>/R1.jpg --labels "Render|R1" --out mockups/<Name>/review/ahp_ref_1to1_swapped.png

# 2. Sibling distinction sheet (category & AMG siblings)
$VR sheet mockups/<Name>/02_mid_cruise_crop.png <sibling_crops...> --labels "<Name>|<Siblings>" --out mockups/<Name>/review/ahp_siblings.png

# 3. Before & after sheet + diff
$VR sheet mockups/_before/<Name>/02_mid_cruise.png mockups/<Name>/02_mid_cruise.png --labels "Before|After" --out mockups/<Name>/review/ahp_before_after.png
$VR diff mockups/_before/<Name>/02_mid_cruise.png mockups/<Name>/02_mid_cruise.png --labels "Before|After" --out mockups/<Name>/review/ahp_diff

# 4. Geometry, tick, emblem, and colour measurements
$VR tiles mockups/<Name>/02_mid_cruise.png --view cockpit --out mockups/<Name>/review/ahp_tiles
$VR unwrap mockups/<Name>/02_mid_cruise.png --center <CX,CY> --radius <IN,OUT> --anchor cockpit --out mockups/<Name>/review/ahp_unwrap.png
$VR probe mockups/<Name>/02_mid_cruise.png --view cockpit

# 5. Square fine-lettering emblem sizing & 3x macro focal hardware joinery
cargo run --release -p preview-export -- --cluster <Name> --car <TOYOTA_ORDINAL>
$VR tiles mockups/<Name>/02_mid_cruise.png --view cockpit --zoom 3 --out mockups/<Name>/review/ahp_macro_3x
```

Also collect the single `cold-reviewer` pass (`fh6-visual-review` §5 step 3) with neutral `R1..Rn` reference photos beside `A.png` (logo masked) in both left/right orders.

## 4. Fixed Checklist

| # | Gate | Check (`yes` / `no` / `NOT ASSESSED`) | Required evidence |
|---|---|---|---|
| `AHP1` | **DC** | **Five-golden & Drive reference inspection:** Before Penpot, all five shipped golden benchmarks (`LiquidGlass`, `PorscheAnalog`, `BoschDdu`, `Gt7HoodPro`, `RetroCyber` in `tests/golden/images/<Theme>[_hood]_<state>.png`) and the dash's Drive `<snake_name>/references/` (`SOURCES.md` + photos) were inspected and cited in `RESEARCH.md`. | `RESEARCH.md` benchmark/reference notes + golden paths cited |
| `AHP2` | **DC** | **Side-by-side reference vs render parity:** Coarse-to-fine and 1:1 `visual-review sheet` comparisons against `R1..Rn` (checked in both left/right orders) match masses, layout, and visual identity; `cold-reviewer` named the target maker or benchmark unprompted with the logo masked. | `ahp_ref_coarse.png`, `ahp_ref_1to1.png`, `ahp_ref_1to1_swapped.png`, quoted `cold-reviewer` text |
| `AHP3` | **DC** | **Silhouette & proportions:** Dial diameters, bezel widths, sweep angles, shift-strip proportions, and zone spacing match the frozen feature inventory (`unwrap` / `--protractor` measurements within tolerance, or deliberate departure logged in `RESEARCH.md`). | `ahp_unwrap.png`, `annotate --protractor`, feature inventory table |
| `AHP4` | **DC** | **Real-world physical materials:** Without zooming (full frame / cockpit composite) and verified at 1:1 against `fh6-visual-review/references/materials.md`, every physical part reads as real automotive hardware (machined/brushed/sunray metal, 3K carbon weave at ~6 px/tow, leather/alcantara grain, LED lens caps, clear optical glass) — never flat vector shapes with faint overlay noise. | `ahp_tiles/`, `<state>_cockpit.png`, applicable `materials.md` checks |
| `AHP5` | **DC** | **Typography & numeral geometry:** Digit shapes (`1`, `4`, `7`, `0`), tick spacing, and scale numerals match the real display (`tabular` fixed advance on speed/RPM, zero sideways jitter, `input.fonts.display` honoured when user overrides). | 1:1 crops of speed/gear/dial numerals + `mod.rs` font/layout check |
| `AHP6` | **DC** | **AMG MBUX rule** *(AMG MBUX dashes only; else `NOT ASSESSED`)*: Housing slab is off by default (`crates/fh6-clusters/src/housing.rs`: `default_for` = `Some(false)`, detached elements float directly on `#000000` OLED black), except `AmgMbuxClassic`, whose outside frame always stays as an option of the OSD (TJX, 2026-12-22) and is on by default (film page, 2026-12-22); accent defaults to red except `AmgMbuxSupersport` electric blue; `AmgMbuxSuperscreen` keeps its dusk clouds on OLED black; unverified/missing real-display slots are replaced with original data-driven ideas ("MBUX but better") using verified telemetry rather than dead spacers or fakes. | `housing.rs`, `02_mid_cruise.png`, palette check, departures table |
| `AHP7` | **DC** | **Retro hardware & OSD customization rule** *(Retro dashes only; else `NOT ASSESSED`)*: Faithful realistic period hardware (backlit film, VFD, LCD, or dial face — never stylised modern UI) with OSD-customizable `config.extra` keys for needle colour, backlight/display colour, and dial face colour (where present), documented in `spec.md`, `mod.rs`, and `HANDOVER.md`, keeping gear/speed/shift lights legible in all choices. | `spec.md`, `mod.rs` options, `HANDOVER.md`, period reference sheet |
| `AHP8` | — | **Real-world state behavior:** Shift strips, operating bands, warning lamps, and limiter states match real hardware thresholds and sequencing (e.g., GT7 shift strip stays dark until the 93% alert threshold then switches cleanly to red; Motorsport LEDs fill in hardware order). | Sequence frames (`00..59`) + `01..04` crops + `mod.rs` state logic |
| `AHP9` | — | **Clean free-roam & missing-telemetry fallback:** Race, lap, or unverified slots fall back cleanly in free roam to verified telemetry (trip, boost, power, G, derived ratios labelled `MODEL`) — zero dash-filled dead boxes (`---`), stale zeroed timers, or hardcoded fake numbers. | `01..04` crops + `crates/fh6-clusters/tests/dash_gates.rs` / `mod.rs` audit |
| `AHP10` | — | **Before/after regression check:** Side-by-side `visual-review sheet` and `diff` against `mockups/_before/<Name>/` confirm the before render's named main failure is gone and nothing the before did better was lost. | `ahp_before_after.png`, `ahp_diff/`, named before failure |
| `AHP11` | **DC** | **Envelope bounds, 4-digit power scaling & square emblem sizing:** Every layout element stays strictly inside the actual cluster envelope before Penpot export (never overflows the `1440×560` cockpit or `1760×400` hood envelope); 4-digit power (`1000+ HP`) fits cleanly without clipping or overlapping neighbours; fine-lettering square brand emblems (e.g., Toyota) tested in the logo zone remain legible rather than collapsing to `~15 px` tall. | Penpot / `Geom` envelope unit test + `1000+ HP` readout crop + `ahp_macro_3x/` Toyota emblem crop |
| `AHP12` | — | **3× macro hardware joinery check:** A 3× macro crop (`visual-review tiles --zoom 3` / `crop`) on key focal hardware (hub caps, portholes, bezels, needle glow and pivot alignment) confirms crisp mechanical joinery, centred hubs, clean contact shadows, and zero unintended glow/alpha bleed across seams. | `ahp_macro_3x/` focal hardware crops + findings |

## 5. Output Format

Record only findings and `yes` / `no` / `NOT ASSESSED` answers in `HANDOVER.md` (never numeric scores or verdicts):

```markdown
### Automotive Hardware Parity
- `AHP1`: yes — <golden paths & Drive references inspected>
- `AHP2`: yes — <sheet paths, cold-reviewer quote>
...
- Findings:
  - <file/render crop path>: <what differs from hardware or rule, and smallest fix>
```
