---
name: driver-glance-and-motion-audit
description: Audits an FH6 WheelDash cluster for driver glanceability, motion integrity, and verification discipline: 960x540 blur-gate hierarchy, zero-delay shift-point frame transitions, > 3 Hz flash isolation on limiter digits via Hysteresis and WCAG 2.3.1, colour-vision redundancy, primary-source physics constants, extreme car-spec math & sibling uniqueness, cockpit/hood view-switch memory stability, and golden discipline (written and checked on lavapipe only, on GitHub or in WSL). Use at Step 2 (board check), Step 5 (direction check), Step 7 (verify), Step 10 (closing review), and in the six-lead panel. Findings and yes/no only, never scores.
---

# Driver Glance & Motion Audit

Audits driver glance hierarchy, shift-point frame timing, `> 3 Hz` flash safety, colour-vision redundancy, physics/telemetry robustness, view-switch memory stability, and lavapipe-golden verification discipline against `docs/DESIGN_BAR.md`, `fh6-hmi-design-rules`, `data/design_tokens.json`, and `crates/fh6-clusters/src/review.rs`. Keeps `AGENTS.md` rule 12: findings and `yes` / `no` / `NOT ASSESSED` answers only — never scores, grades, severity labels, or verdict panels.

## 1. When

| Moment | Scope | Output |
|---|---|---|
| Penpot board check (`CLUSTER_PROMPT.md` step 2) | Layout hierarchy & CVD redundancy on board exports | Notes before code |
| Direction check (`CLUSTER_PROMPT.md` step 5) | Lines marked **DC** (`DGM1`, `DGM2`, `DGM8`, `DGM10`, `DGM15`) | `## Direction check` in `HANDOVER.md` |
| Verify & Closing review (`CLUSTER_PROMPT.md` steps 7, 10) | All lines (`DGM1`–`DGM15`) | `## Review findings` in `HANDOVER.md` |
| Six-lead review panel (`references/panel.md`) | Leads #2 (HMI/UX), #5 (Rust systems), #6 (QA) | `## Review panel` in `HANDOVER.md` |

## 2. Rules

1. **No scores or verdicts.** Report contrast ratios, cap heights (px), frame indices, and flash counts against fixed thresholds only — never numeric scores, grades, severity tags, or pass/fail verdicts.
2. **`NOT ASSESSED` is never `yes`.** Mark a line `NOT ASSESSED` with its exact reason if an input is unavailable; a DC line marked `NOT ASSESSED` for a missing required input blocks a `go`.
3. **12-frame sequence caveat (`fh6-visual-review` §8).** `visual-review flash --frames 30-41` covers 12 frames (`>= 6 Hz` only). Pair `flash` with `motion`, `key`, and `fh6_kit::anim::{Hysteresis,Strobe,StrobeClock}` + `ShiftLights` code inspection to verify the 3–6 Hz band and reduced-flash mode.
4. **Once per review point.** Feed findings into the fixed checklist; never rerun `cold-reviewer` or `blind` after a bad draw.

## 3. Required Inputs & Commands

```bash
VR="cargo run --release -p visual-review --"

# 1. Blur-gate glance hierarchy & per-zone WCAG contrast (use hood_<state>.png --anchor hood for hood rows)
$VR glance mockups/<Name>/02_mid_cruise_cockpit.png --anchor cockpit --zone gear:<X,Y,W,H>:7 --zone speed:<X,Y,W,H>:4.5 --zone tach:<X,Y,W,H>:3 --zone shift:<X,Y,W,H>:3 --out mockups/<Name>/review/dgm_glance_02
$VR glance mockups/<Name>/03_redline_strobe_cockpit.png --anchor cockpit --zone gear:<X,Y,W,H>:7 --zone speed:<X,Y,W,H>:4.5 --zone shift:<X,Y,W,H>:3 --out mockups/<Name>/review/dgm_glance_03

# 2. Blind glance read (8 seeded frames, logo masked; run blind first into a fresh seed dir)
$VR blind mockups/<Name> --seed <N> --anchor cockpit --mask <LOGO_X,Y,W,H>

# 3. Sequence timing key, flash audit, motion profile, and transition crops
$VR key
$VR flash mockups/<Name>/sequence --frames 30-41 --out mockups/<Name>/review/dgm_flash
$VR motion mockups/<Name>/sequence --out mockups/<Name>/review/dgm_motion
$VR tiles mockups/<Name>/sequence/frame_29.png --view cockpit --out mockups/<Name>/review/dgm_f29
$VR tiles mockups/<Name>/sequence/frame_30.png --view cockpit --out mockups/<Name>/review/dgm_f30
$VR tiles mockups/<Name>/sequence/frame_42.png --view cockpit --out mockups/<Name>/review/dgm_f42

# 4. Colour-vision deficiency & luminance-only views
$VR cvd mockups/<Name>/02_mid_cruise.png --view cockpit --out mockups/<Name>/review/dgm_cvd_02
$VR cvd mockups/<Name>/03_redline_strobe.png --view cockpit --out mockups/<Name>/review/dgm_cvd_03

# 5. Extreme car-spec math tests, view-switch memory stability & clean golden workspace
cargo test -p fh6-clusters <snake_name>
cargo test -p fh6-clusters --test dash_gates
git status --short tests/golden/images
```

## 4. Fixed Checklist

| # | Gate | Check (`yes` / `no` / `NOT ASSESSED`) | Required evidence |
|---|---|---|---|
| `DGM1` | **DC** | **Glance hierarchy & blur ladder:** In `visual-review glance` (`960x540`, `sigma 1.5`) and squint view across all 4 states, elements fade in reverse rank order (bezel/labels first, rank-4 visuals next, tach, speed, gear/shift light last), and `cold-reviewer` names gear or shift light among the first two items in the 5-second test. | `dgm_glance_02/`, `dgm_glance_03/`, `cold-reviewer` 5-second recall quote |
| `DGM2` | **DC** | **Per-zone WCAG contrast & ISO 15008 sizing:** `glance --zone` prints `yes` (`>= 7:1` gear, `>= 4.5:1` speed & data labels, `>= 3:1` graphics) in all 4 states and views; dynamic readouts `>= 17.7 px` cap height, gear/shift symbol `>= 40 px` cockpit / `>= 36 px` hood, strokes `>= 1 px` at full contrast (`Geom` table verified on 1:1 crop). | `glance --zone` output for `01..04` + `Geom` table + 1:1 crop |
| `DGM3` | — | **Blind glance read accuracy:** Across all 8 neutral frames from `visual-review blind`, the reader identifies gear and RPM zone accurately, speed within `1`, and shift lights as that frame's crop shows them, with zero zoom or second look. | `blind` seed `<N>`, reader answers beside `blind_key_<N>.txt` |
| `DGM4` | — | **Zero-delay shift-point frame transition:** Comparing `visual-review key` against 1:1 sequence crops (`frame_28..31`), discrete signals (shift-stage LEDs, dark-until-alert strip activation, strobe start via `StrobeClock` from `0`) engage on the exact threshold frame with 0 ms attack lag; needles/ribbons trail by at most 1 frame with no overshoot, and `motion` shows no stalls during pulls. | `key` output, `dgm_f29/`, `dgm_f30/`, `dgm_motion/` |
| `DGM5` | — | **Gear-change legibility (`frames 39..50` at 1:1):** New gear is unambiguous on the very first frame after telemetry changes, zero blank or doubled frames, and any entry morph finishes within 6 frames (`100 ms`). | `dgm_f42/` + `39..50` gear crop inspection |
| `DGM6` | — | **`> 3 Hz` flash isolation on limiter digits:** `visual-review flash --frames 30-41` prints `yes` for worst 10-degree field (`<= 25%`) and strip height (`<= 42 px`), shows identical whole-number on/off frames with no range (e.g., `(3 on / 3 off)`), and flags zero flashing digits (`fh6_kit::anim::Hysteresis` holds raw RPM, speed, power, and boost against limiter bounce). | `dgm_flash/` output + `mod.rs` `Hysteresis` inspection |
| `DGM7` | — | **3–6 Hz band & reduced-flash coverage:** `Strobe` / `ShiftLights` / `reduced_flash` code and `motion` confirm zero un-isolated 3–6 Hz flicker across arcs, panels, or digits (compensating for the 12-frame `30-41` sequence bound), and `reduced_flash` cleanly switches the strobe to the 2 Hz breath. | `mod.rs` strobe/`reduced_flash` path + `dgm_motion/` |
| `DGM8` | **DC** | **Colour-vision redundancy:** Across all four `visual-review cvd` panels (protanopia, deuteranopia, tritanopia, luminance-only), every shift stage, limiter state, warning lamp, brake/throttle cue, and delta remains readable via brightness, position, shape, chevron, size, or sign/label — never hue alone. | `dgm_cvd_02/`, `dgm_cvd_03/` |
| `DGM9` | — | **Temporal cleanliness:** `visual-review motion` and `diff` on consecutive frames confirm every pixel change is telemetry-driven — zero shimmer, crawling aliasing, bloom popping, or lazy-font late glyphs. | `dgm_motion/` + `diff` of any flagged pair |
| `DGM10` | **DC** | **Optical & physics primary-source verification (`RESEARCH.md`):** Every optical, refractive, or physics constant (e.g., glass IORs, dispersion coefficients, mechanical/fluid equations) is verified against primary sources in `RESEARCH.md` (and `docs/specs/optics.md` when optical) before coding — zero mislabeled glass IORs or unverified textbook figures. | `RESEARCH.md` primary-source citations + `docs/specs/optics.md` & `mod.rs` constants |
| `DGM11` | — | **Extreme car-spec math & sibling uniqueness (`RESEARCH.md`):** Fluid, generative, and procedural math is unit-tested across extreme car specs (`EngineMaxRpm` / `engine_max_rpm`, `NumCylinders` / `num_cylinders`, V12 high-RPM freeze limits, EV pole pairs, rotary engines) with zero NaN/Inf/freeze/overflow; and `RESEARCH.md` includes a sibling-uniqueness check against neighbouring catalog dashes so concepts never overlap. | Unit tests in `mod.rs` + `RESEARCH.md` sibling-uniqueness section |
| `DGM12` | — | **Cockpit ↔ hood view-switch memory stability:** Repeated cockpit ↔ hood view switches keep memory usage stable with zero leaked allocations, unbounded per-switch buffers, or redundant 4K texture re-uploads. | `mod.rs` setup/asset caching inspection + view-switch test / bench notes |
| `DGM13` | — | **Lavapipe-golden discipline (Verification Gate):** Committed goldens (`tests/golden/images/*.png`) are written and checked on lavapipe only (Mesa's software Vulkan driver), on GitHub or in WSL on the PC, which draw the same bytes (`docs/goldens.md`), byte-identical twice in a row without a rewrite; none is written or overwritten with a Windows RTX card (DX12) render (which differs by `0.5–0.8%` on near-black steps; card goldens are no longer the reference), and zero `tests/golden/images/*.actual.png` files remain before staging commits. | `GOLDENS GREEN <sha>` of the golden run on GitHub, or the adapter log in WSL (`image goldens: Check on llvmpipe (LLVM 21.1.8 ...) (Vulkan, Cpu, ...)`) + `git status --short tests/golden/images` showing zero `*.actual.png` |
| `DGM14` | — | **Edge state-transition hygiene:** Closing the OSD never replays a gear-shift animation/ripple (cluster state settles cleanly on show/re-entry); shift lights stay dark over a newly shifted gear (zero stale strobe bleed across upshift frames `39..50`); and double-digit gear `10` fits its gear window without clipping or overlapping neighbours. | `mod.rs` gear-change/show state logic + `frames 39..50` shift-light crop + gear `10` unit/render check |
| `DGM15` | **DC** | **Fluid/generative pre-flight charts & 20–30 min visual progress cadence:** For fluid/generative dashes (else mark the pre-flight chart sub-check `NOT ASSESSED`), `RESEARCH.md` includes maths/optics pre-flight charts before coding (per-car zoom across 4-cyl, V8, V12, and EV; emitter aliasing; slope-law + GPU budget); and across every dash (including during research), visual progress updates were posted every 20–30 minutes (`visual-review annotate`, pre-flight plots, or boards). | `RESEARCH.md` pre-flight charts (fluid/generative) + thread progress post timestamps/screenshots |

## 5. Output Format

Record only findings and `yes` / `no` / `NOT ASSESSED` answers in `HANDOVER.md` (never numeric scores or verdicts):

```markdown
### Driver Glance & Motion Audit
- `DGM1`: yes — <glance output & cold-reviewer quote>
- `DGM2`: yes — <per-zone contrast ratios & cap heights>
...
- Findings:
  - <frame/crop/file>: <glance, timing, flash, or CVD defect observed, and smallest fix>
```
