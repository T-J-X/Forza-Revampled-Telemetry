# AbyssalShearBloom: skills, tools and reuse

The root [SKILLS.md](../../../../../SKILLS.md) says how to call a skill, an agent or an MCP tool, and holds the GPU lock and build lock rules (section 5); the phase list is [program/phases/07-cluster-factory/SKILLS.md](../../../../../program/phases/07-cluster-factory/SKILLS.md).

## By step

| Step (CLUSTER_PROMPT.md) | Load | What it means for this dash |
|---|---|---|
| Start | `fh6-hmi-design-rules`, `aesthetic`, `fh6-visual-review`, [DESIGN_BAR](../../../../../docs/DESIGN_BAR.md) | Freeze expectations: black sea, thin torn light, dark eddy cores, only the photophores strobe. |
| 1. R&D | web search, built-in browser | Start from [RESEARCH.md](RESEARCH.md). Open R1 (the benchmark) and R3 and confirm B1 to B5 on the images; open the "title only" rows R5 to R9; source the photophore anatomy (LIBRARY GAP 1); confirm seawater viscosity and the single-flash rise time (both unconfirmed); add the DGM15 pre-flight charts (per-car scale, emitter aliasing, GPU budget) and the five-golden notes. |
| 1b. Reuse gate | `kit-and-prebuild-reuse-gate` (KPR1 to KPR5) | Record in RESEARCH.md: no pre-build kit; kit `Fluid`; the shared `still_water_sheen` or `wet_asphalt_ripple` normals; the kit's computed clear glass for the lens. |
| 2. Penpot | `penpot` MCP (`high_level_overview`, `penpot_api_info`, `execute_code`, `export_shape`); `driver-glance-and-motion-audit` | Page `07 · AbyssalShearBloom`; two 600×180 wings, lens at (0, −80), speed at (0, +95), 13 lozenges at y −296, 900×80 lagoon, all inside the 1440×560 cockpit envelope; AHP11 (1000+ HP, square emblems in the logo zone). |
| 3. ComfyUI | `kit-and-prebuild-reuse-gate` (KPR1, KPR4, KPR5, KPR8, KPR9), `comfyui-hero-textures` | The plankton sparkle grain (LIBRARY GAP 2): prompt the raw material only (macro of a dinoflagellate bloom), never a dial word; inspect the raw tile at 1:1. |
| 4. Blender | `kit-and-prebuild-reuse-gate` (KPR4, KPR5), `blender-hero-assets` | The photophore lozenge sprite (LIBRARY GAP 1): clear lens over a silvered reflector cup with a pigment collar, unlit and lit, rest key and two G-swing keys. |
| 5. First build and direction check | `fh6-visual-review` (DC lines, `cold-reviewer` once), `automotive-hardware-parity` (AHP1 to AHP7, AHP11), `optical-oled-physics-audit` (OOP1 to OOP4, OOP11), `driver-glance-and-motion-audit` (DGM1, DGM2, DGM8, DGM10, DGM15), `design:design-critique` | Measure the render against R1: one thin band of light on black. `visual-review sheet` against every finished Psychedelic dash. |
| 6. Build | `rust-best-practices`, `rust-skills`, `rust-patterns` | Zone table at the top of `mod.rs`; the kit needs a velocity view on `Fluid` and a shear-emission source (shared code, through the coordinator, RESEARCH.md §8). |
| 7. Verify | `rust-testing`; see "Review commands" | Unit tests of RESEARCH.md §4.8; `bench-render` against the 0.3 ms flipbook trigger; parked and dimmed GPU cost (OOP9). |
| 8. Product page | `preview-export` | `mockups/AbyssalShearBloom/index.html`; read the Penpot page `10 · Configurator` first. |
| 9. Handover | [HANDOVER_TEMPLATE.md](../../../../../program/HANDOVER_TEMPLATE.md) | Every brief departure of RESEARCH.md §9 with its reason. |
| 10. Closing review and panel | all review skills above, `kit-and-prebuild-reuse-gate` (KPR1 to KPR9), `design:accessibility-review`, `rust-review`; the six panel agents and `review-panel-checker` ([panel.md](../../../../../.claude/skills/fh6-visual-review/references/panel.md)) | Hat 3C for `hmi-design-director`. Flash audit of the upshift splat burst and the limiter. |

## Reuse from the kit and common/

- `fh6_kit::Fluid` ([fluid.rs](../../../../../crates/fh6-kit/src/fluid.rs)): the stable-fluids solver for one wing sim (drawn mirrored) and the lagoon sim, recorded into one encoder (`Fluid::step`). Kit gap (RESEARCH.md §8): no velocity accessor (dye only) and no shear-emission source; the cheapest route folds the source into `advect_dye`. No separate dye resolution exists, so emission runs at sim resolution.
- `fh6_kit::noise` and `assets/glass/blue_noise_128.png`: per-cell threshold jitter (the 128² blue-noise tile the brief names).
- `fh6_kit::optics` / `OpticalGlass`: the clear gear lens and 1 px rims ([optics.md](../../../../../docs/specs/optics.md)).
- `fh6_kit::Hysteresis`: photophore thresholds (1.5% of max rpm) and the speed's last digit.
- `common::shift` (`ShiftLights`): outside-in fill and the limiter strobe for the 13 photophores.
- `common::speed` (`TabularSpeed`), `common::hero_gear` (`HeroGear`), `common::label` (`MicroLabel`, `LogoZone`).
- `common::type_sets`: the Psychedelic category's OFL faces (the brief names Exo 2).
- Shared parts (RESEARCH.md §8): `still_water_sheen` (SuminagashiMarble) or `wet_asphalt_ripple` (ShibuyaChromaticPrisma) as a faint lagoon surface normal.

## Assets

- Pre-build kit: none ([PREBUILD.md](../../../../../program/phases/07-cluster-factory/PREBUILD.md) lists it among dashes that "draw their figure from the model").
- Recipe: [recipes/abyssal_shear_bloom.rs](../../../../../tools/asset-forge/src/recipes/abyssal_shear_bloom.rs), an empty stub (`build` returns `Ok(())`).
- Build command: `cargo run --release -p asset-forge -- --lane cloud --masters abyssal_shear_bloom build --set abyssal_shear_bloom` (under `gpu-lock run --lane cloud`).
- ComfyUI: the plankton sparkle grain, 4096² seamless greyscale, at most 3% luminance contribution, used only to break the model's emission into sparks.
- Blender: the photophore lozenge, 12×30 at 4K (master 24×60 plus margin), unlit and lit, three light keys.
- Computed: a 128² tileable 16-bit blue-noise threshold map (void-and-cluster) in asset-forge.
- Optional: a 32-frame sparkle-and-eddy flipbook, the same model at lower resolution, as the budget fallback.
- Masters go to `D:\FH6\dashes\abyssal_shear_bloom\masters\`; the Google Drive folder `FH6 WheelDash v2 - 4K Masters\abyssal_shear_bloom\` is the fallback.

## Penpot

- Page `07 · AbyssalShearBloom` in the master file (see [PENPOT.md](../../../../../docs/design/PENPOT.md)). Page and board IDs: not recorded (no board yet).
- Board exports go to `D:\FH6\dashes\abyssal_shear_bloom\boards\`.

## Review commands

Run from the repo root. Thread name: `Build AbyssalShearBloom dash`. `GL` is `"$USERPROFILE/Documents/Dash_Tools/bin/gpu-lock.exe"`.

| Command | Lock |
|---|---|
| `$GL run --lane build --thread "Build AbyssalShearBloom dash" --job "build preview-export" -- cargo build --release -p preview-export` | build lane |
| `$GL run --thread "Build AbyssalShearBloom dash" --job "renders" -- cargo run --release -p preview-export -- --cluster AbyssalShearBloom` | `gpu.lock` |
| `cargo run --release -p visual-review -- glance` on each `mockups/AbyssalShearBloom/<state>_cockpit.png` with `--anchor cockpit` and one `--zone` box round the gear (7:1) and one round the speed (4.5:1), taken from the `Geom` table | none (CPU) |
| `cargo run --release -p visual-review -- flash mockups/AbyssalShearBloom/sequence --frames 30-41` and `motion mockups/AbyssalShearBloom/sequence` | none |
| `cargo run --release -p visual-review -- static` over the four states and `sequence` | none |
| `cargo run --release -p visual-review -- stretch mockups/AbyssalShearBloom/02_mid_cruise.png --view cockpit` (the lagoon must settle to true black) | none |
| `cargo run --release -p visual-review -- cvd mockups/AbyssalShearBloom/03_redline_strobe.png` | none |
| `$GL run --lane build --thread "Build AbyssalShearBloom dash" --job "tests" -- cargo test -p fh6-clusters abyssal_shear_bloom --no-run`, then the same `cargo test` under `$GL run` without `--lane build` | build lane, then `gpu.lock` |
| `FH6_UPDATE_GOLDEN=1 cargo test -p fh6-clusters abyssal_shear_bloom` on lavapipe in WSL ([goldens.md](../../../../../docs/goldens.md)), then `cargo test -p fh6-clusters abyssal_shear_bloom` twice without a rewrite | WSL lavapipe only |
| `$GL run --lane build --thread "Build AbyssalShearBloom dash" --job "dash gates" -- cargo test -p fh6-clusters --test dash_gates` | build lane (no GPU) |
| `$GL run --thread "Build AbyssalShearBloom dash" --job "bench-render" -- cargo run --release -p bench-render -- --frames 600` (the 0.3 ms flipbook trigger) | `gpu.lock` |
| Live bench: `mock-udp --scenario bmw_m4_cs`, then `FH6_WheelDash -- --demo --cluster AbyssalShearBloom --stats --bench-seconds 60 --bench-out mockups/AbyssalShearBloom/live_bench.md`; the same on a scaffold dash; parked with `--scenario parked` | `gpu.lock`; tell TJX first |

View: cockpit only.

## Who to ask, and the asset gate (2026-12-09)

| Problem or step | Ask |
|---|---|
| ComfyUI (127.0.0.1:8188, models, nodes, VRAM) or a stuck ComfyUI job | Tools · ComfyUI |
| Blender 5.3, the hero library, the Blender MCP bridge (127.0.0.1:9876) or a stuck Blender job | Tools · Blender |
| Penpot writers, seats or the MCP version | Tools · Penpot |
| A new 4K master or plate, before the dash uses it | Tools · Asset check (A1 to A10: PASS or BACK with crops) |
| A design call, a board review or the rev-limiter rule | Lead · Design (reviewers) |
| The ship board or this dash's row | Lead · Tracking |
| Usage, models and effort, the 3070 lane, RAM or disk | Lead · Efficiency & models |
| Anything TJX must see | Lead · TJX desk |

Session ids are in the root [AGENTS.md](../../../../../AGENTS.md), "Organisation (2026-12-09)". Send tool problems straight to the owner, never to the lead or TJX.

- **Steps 3 and 4 (ComfyUI, Blender):** a master goes to Tools · Asset check before any code or board uses it.
- **Step 10 (panel):** the six seats are parallel Agent calls, then the checker.
- **Rev limiter:** TJX's golden rule (2026-12-09): "we dont just randomly slam a rev limiter on any dash. if retro or bespoke we keep wit that. if built in like mbux we use that but better." The rev indication comes from the dash's own reference (the real display, or the concept's own idea); a generic shift-light row, strip or set of pods is never added where the reference has none. Retro or bespoke: keep that exact device and make it read better. Built in (MBUX tunnel walls, GT7 lens slots, the DDU brow lenses): use that same element, better lit, better timed and better staged. Where the real display shows no revs (Tesla): take the cue from something the reference does have. RL1 to RL22 are checked against this rule first, and the rule wins. The rev limiter also follows the rev-limiter law: RL1 to RL22, section 4 of `D:\FH6\orchestrators\rev-limiter-audit\REV-LIMITER-SPEC.md`, answered as lines 46 to 67 of the closing checklist in `CLUSTER_PROMPT.md`. In short: it is built into the dash's own form, never a separate row of dots or pods; one instrument with four states (rest, build-up, shift, limiter); only the limiter strobes; every stage reads the shared Signals values (shift_rpm, limiter_rpm, on_limiter), never a constant of the dash's own.
