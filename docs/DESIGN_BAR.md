# Design Bar (`docs/DESIGN_BAR.md`)

Non-negotiable visual, behavioral, and reuse bar for every FH6 WheelDash cluster (`CLUSTER_PROMPT.md` & `CATALOG.md`). Every rule below is checked with findings and `yes` / `no` / `NOT ASSESSED` answers only — never numeric scores, grades, or critic loops (`AGENTS.md` rule 12).

---

## 1. Mandatory Visual Benchmark Inspection (Before Penpot)

Before drawing a single shape in Penpot (Step 2) or running any asset job, every dash thread **must** inspect:

1. **The five shipped golden benchmarks** (`tests/golden/images/<Theme>[_hood]_<state>.png`, renders at 1920×1080 cropped to the envelope plus 24 px: 768×329 for the cockpit, 928×248 for the hood; and `mockups/<Theme>/` if generated locally):
   - **`LiquidGlass`** (`tests/golden/images/LiquidGlass_01_idle.png` .. `04_drift_braking.png` and `LiquidGlass_hood_01_idle.png` .. `04_drift_braking.png`) — optical glass refraction, dark-field rim lighting, true-black separation.
   - **`PorscheAnalog`** (`tests/golden/images/PorscheAnalog_01_idle.png` .. `04_drift_braking.png`) — Blender-rendered hardware depth, anisotropic metal, dauphine needle, lume, period realism.
   - **`BoschDdu`** (`tests/golden/images/BoschDdu_01_idle.png` .. `04_drift_braking.png`) — motorsport tabular discipline, strict grid, LED lens caps, clean race-tile hierarchy.
   - **`Gt7HoodPro`** (`tests/golden/images/Gt7HoodPro_hood_01_idle.png` .. `04_drift_braking.png`) — hood-view daylight legibility (black keylines, no box; with its rework GT7's own smoked pod takes their place: Lead · Design, 2026-12-22, no. 84), dark-until-alert shift strip, compact hardware plinth.
   - **`RetroCyber`** (`tests/golden/images/RetroCyber_01_idle.png` .. `04_drift_braking.png` and `RetroCyber_hood_01_idle.png` .. `04_drift_braking.png`) — authentic period VFD hardware cavity, phosphor emission, scanlines, filament wires.
2. **Its own reference packet**: `RESEARCH.md` and Drive `<snake_name>/references/` (`G:\My Drive\FH6 WheelDash v2 - 4K Masters\<snake_name>\references\SOURCES.md` and every reference photo beside it).
3. **Reuse inventory (`kit-and-prebuild-reuse-gate`)**: `crates/fh6-kit` shaders/modules, `assets/clusters/<snake_name>/prebuild/manifest.json`, `tools/asset-forge/src/hero/`, and `crates/fh6-clusters/src/common/` (plus `housing.rs` and `review.rs`).
4. **For rendered hardware, the film stills**: `D:\FH6\shared\references\film-bar_2026-12-21\` (`README.md` there says what to look at) are the realism bar, taken from TJX's Tourbillon film. Load `film-grade-hardware` with `blender-hero-assets` before any plate; it says how to reach that bar.

---

## 2. AMG MBUX Rule

Applies to `AmgMbuxSuperscreen`, `AmgMbuxSupersport`, `AmgMbuxClassic`, `AmgMbuxTrackPace`, and `AmgOneF1` (`CATALOG.md` § "The five AMG dashes"):

- **No housing slab by default:** Float detached elements directly on `#000000` OLED black (`crates/fh6-clusters/src/housing.rs`: `housing::default_for` is `Some(false)` for the MBUX dashes; the slab is an optional OSD `Housing` toggle only), except `AmgMbuxClassic`, whose outside frame always stays as an option of the OSD (TJX, 2026-12-22) and is on by default (film page, 2026-12-22).
- **Default accent colour:** Red default across AMG MBUX dashes (`AmgMbuxSuperscreen`, `AmgMbuxClassic`, `AmgMbuxTrackPace`, `AmgOneF1`), **except `AmgMbuxSupersport`**, which defaults to **electric blue**. Palette roles remain swappable (`draw()` uses no literal colour constants), and red stays a steady ramp with only the shift strip strobing, and only on the limiter (§4).
- **Keep `AmgMbuxSuperscreen` dusk clouds:** Preserve the subtle ambient dusk clouds / horizon backdrop behind the Superscreen layout while staying honest on `#000000` OLED black (no opaque grey slab or full-canvas wash; keep ambient backdrop luminance low so rank-1..3 telemetry dominates).
- **"MBUX but better" (original data-driven ideas):** Where the real MBUX screen shows slots Forza does not send (ADAS traffic, nav, fuel, range, media, temperatures, setup), drop them — never leave dead spacers or fake numbers — and replace them with original, telemetry-driven concepts suited to the car (e.g., dusk horizon/clouds, rev-driven depth tunnel, dynamic power/torque curves).

---

## 3. Retro Rule

Applies to every dash in the **Retro** category (`CATALOG.md` § "Retro wish"):

- **Faithful, realistic period hardware:** Build the actual meters, bezels, faces, needles, hubs, acrylic/glass reflections, and period light sources (backlit film, VFD phosphor + filaments, LCD segments, dot-matrix) through `docs/specs/optics.md`, Blender, and ComfyUI. Never ship flat or stylised modern UI posing as retro.
- **Mandatory OSD customization:** Starting from the real period hardware colours as default, every Retro dash exposes OSD-customizable `config.extra` keys for:
  1. **Needle colour** (rendered as painted or edge-lit period plastic/acrylic),
  2. **Backlight / display colour** (where the dash has backlit film, VFD phosphor, or an LCD/dot-matrix display, rendered as a physical lamp/filter), and
  3. **Dial face colour** (where the dash has physical dial faces, rendered as printed stock).
- **Documentation & legibility:** List every Retro `config.extra` OSD key in the dash's `spec.md`, `mod.rs` options, and `HANDOVER.md`, and keep gear, speed, and shift lights readable across all colour choices.

---

## 4. Behavioral Fidelity Rule

Applies to **every** dash across all 9 categories:

- **Match real-world hardware state logic:** Shift strips, warning lamps, operating bands, and limiter cues follow the real hardware's activation thresholds and order (e.g., a shift strip stays completely dark below its alert threshold and switches cleanly to red across the alert band: 93% of the shift point, and 86% on the three GT7 dashes, as on GT7's own strip (Lead · Design, 2026-12-22, no. 86); Motorsport shift LEDs fill in hardware order). Discrete state transitions engage on the exact threshold frame with zero artificial lag; digital readouts hold stable at the limiter via `fh6_kit::Hysteresis`.
- **Shift and limiter are two states** (tokens `revStages.doc`; the rev-limiter law RL4–RL10 in `D:\FH6\orchestrators\rev-limiter-audit\REV-LIMITER-SPEC.md`): at `shift_rpm` the rev element shows a steady shift look (no strobe, no pulse), released 120 rpm under it (`revStages.hysteresisRpm`); only the limiter (`Signals::on_limiter`: in at 0.985 x `limiter_rpm`, out at 0.975) strobes. A dash never keys a strobe to the shift point or to time past it, and never uses a limiter constant of its own. The shared components offer the split as `update_split` (`ShiftLights`, the tachs, the liquid channel and surface), `LimiterCue::update_on_limiter` and `HeroGear::update_on_limiter`; the shipped dashes move to it in their own threads.
- **Clean free-roam fallback for race panels:** Race, lap, and sector panels fall back cleanly to verified street/free-roam telemetry (e.g., trip distance, boost, power, G, speed-derived metrics) when racing/lap context is inactive. Never show dead dash-filled boxes (`---`), stale zeroed timers, or fabricated telemetry.
- **Zero static burn-in rings on OLED:** Static chrome, bezels, tracks, and rings — especially cyan or high-luminance static outlines — must never form bright burn-in rings. `visual-review static` across all 4 states and sequence frames `10..59` must keep unchanged pixels at or below `0.20` (20%) relative luminance and visibly dimmer than live data.

---

## 5. Concrete Project Failure Modes & Verification Gates

Every failure mode below was hit in real FH6 WheelDash builds and is enforced as an explicit `yes` / `no` / `NOT ASSESSED` check across the four skills and `CLUSTER_PROMPT.md`:

1. **Asset Vetting & SDXL Material Bleed (`kit-and-prebuild-reuse-gate` — `KPR8`, `KPR9`):** Never ship a prebuilt or ComfyUI texture on trust. Inspect seamless tiling, edge smoothness, and alpha fringes at 1:1 before shipping — reject defective assets (e.g., jagged ribbons like `fuse_line`, non-tiling SDXL caustics, or streaky rev textures) and replace them with procedural or ray-traced `fh6-kit` shaders (`KPR8`). When prompting ComfyUI/SDXL for surface grain or paint, describe **only the raw material** (never mention "gauges", "dials", "speedometer", or "tachometer", or SDXL hallucinates ghost numerals into the paint) and inspect raw SDXL tiles at 1:1 before passing them to Blender (`KPR9`).
2. **Envelope, Scaling, Emblem Sizing & 3× Macro Joinery (`automotive-hardware-parity` — `AHP11`, `AHP12`):** Check every layout against the actual cluster envelope before Penpot export (never overflow the `1440×560` cockpit or `1760×400` hood envelope), verify 4-digit power (`1000+ HP`) fits without clipping, and test fine-lettering square brand emblems (e.g., Toyota) in the logo zone so they stay legible rather than collapsing to `~15 px` (`AHP11`). Render a **3× macro crop** on key focal hardware (hub caps, portholes, needle glow) to verify joinery, alignment, and specular/light bleed (`AHP12`).
3. **Parked/Dimmed & Free-Roam Edge Cases (`optical-oled-physics-audit` — `OOP9`–`OOP11`):**
   - Measure GPU cost in the **parked/dimmed OLED burn-in state** (`mock-udp --scenario parked` / dimmed bench) as well as active states to catch regressions that spike past `0.5 ms` GPU (e.g., `BoschDdu` spiking past `0.5 ms` on 3–10% of frames while dimmed).
   - Guard static indicators that never drain in free roam (e.g., hide fuel rings at `fuel >= 0.995` and fall back race panels cleanly) so nothing trips the `20%` static burn-in luminance cap.
   - Require `bezel::over_clear` / `bezel::level_alpha` (never `bezel::on_screen`) for translucent parts over transparent pixels, and respect `fh6_clusters::housing::shown(input.config, ClusterTheme::<Name>)`.
4. **Physics, Telemetry, Edge Transitions, Pre-Flight Charts & Sibling Checks (`driver-glance-and-motion-audit` — `DGM10`–`DGM12`, `DGM14`–`DGM15` + `RESEARCH.md`):**
   - Verify optical and physics constants against primary sources in `RESEARCH.md` (and `docs/specs/optics.md`) before coding — no mislabeled glass IORs or unverified textbook figures (`DGM10`).
   - Test fluid/generative math across extreme car specs (`EngineMaxRpm`, `NumCylinders`, V12 high-RPM freeze limits, EV pole pairs, rotary) and run a sibling-uniqueness check against neighbouring catalog dashes in `RESEARCH.md` so concepts never overlap (`DGM11`).
   - Verify memory stability across repeated cockpit ↔ hood view switches (no leaks or redundant 4K texture re-uploads; `DGM12`).
   - Verify edge state transitions: OSD close never replays a gear shift, shift lights stay dark over a newly shifted gear, and double-digit gear `10` fits its window without clipping (`DGM14`).
   - For fluid/generative dashes, require maths/optics pre-flight charts in `RESEARCH.md` (per-car zoom across 4-cyl/V8/V12/EV, emitter aliasing, slope-law + GPU budget) before coding, and post visual progress updates every 20–30 minutes even during research (`DGM15`).
5. **Lavapipe-Golden Discipline (Verification Gate — `DGM13` & `CLUSTER_PROMPT.md` Step 7):**
   - Goldens (`tests/golden/images/*.png`) are written and checked on lavapipe (Mesa's software Vulkan driver) only, on GitHub or in WSL on the PC, which draw the same bytes (`docs/goldens.md`). Card goldens are no longer the reference: never write or overwrite a golden with a Windows RTX card (DX12) render, which differs from lavapipe by `0.5–0.8%` on near-black steps. On the card `golden_images` renders without comparing and refuses `FH6_UPDATE_GOLDEN` (unless `FH6_GOLDEN_STRICT=1`).
   - Always delete `tests/golden/images/*.actual.png` before staging commits.

---

## 6. Quality-Bar Gate & Audit Skills

All four skills live in `%USERPROFILE%\.agents\skills\` (mirrored in `.claude/skills/`) and return **findings and `yes` / `no` / `NOT ASSESSED` answers only** — never scores:

| Skill | When | Audits |
|---|---|---|
| `kit-and-prebuild-reuse-gate` | Before Step 2 (Penpot), before Step 3/4 (ComfyUI/Blender), Step 10 | Mandatory inventory of `fh6-kit` shaders/modules, `assets/clusters/<snake>/prebuild/`, `asset-forge/src/hero/`, `fh6-clusters::common` / `housing` / `review`, 1:1 asset vetting, and raw-material SDXL bleed prevention (`KPR1`–`KPR9`) |
| `automotive-hardware-parity` | Step 5 (DC), Step 10, Panel (#1, #3, #4) | Side-by-side reference-vs-render (`R1..Rn` both orders) & before/after sheets; silhouette, materials, typography, AMG MBUX & Retro rules, real-world state logic, envelope bounds, `1000+ HP` scaling, square emblem sizing, and 3× macro hardware joinery (`AHP1`–`AHP12`) |
| `optical-oled-physics-audit` | Step 5 (DC), Step 7, Step 10, Panel (#1, #2, #4) | Linear luminance vs encoded-alpha dimming (`bezel::over_clear` / `bezel::level_alpha` + `housing::shown`), studio specular softness, cyan/static burn-in `< 20%` (including free-roam `fuel >= 0.995` guards), parked/dimmed GPU cost `<= 0.5 ms`, and daylight white-bonnet hood contrast (`OOP1`–`OOP11`) |
| `driver-glance-and-motion-audit` | Step 2, Step 5 (DC), Step 7, Step 10, Panel (#2, #5, #6) | Glance hierarchy (`960x540` blur gate + 5-sec/blind read), zero-delay shift-point frame transition, `> 3 Hz` flash isolation on limiter digits, CVD redundancy, primary-source physics constants, extreme car-spec math & sibling uniqueness, view-switch memory stability, Windows RTX card-golden discipline, edge state transitions (OSD close, post-shift lights, gear `10`), and fluid/generative pre-flight charts + 20–30 min progress cadence (`DGM1`–`DGM15`) |
