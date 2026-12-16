# FaradayMandala: skills, tools and reuse

The root [SKILLS.md](../../../../../SKILLS.md) says how to call a skill, an agent or an MCP tool, and holds the GPU and build lock rules (section 5); the phase 7 [SKILLS.md](../../../../../program/phases/07-cluster-factory/SKILLS.md) maps the steps to skills.

## By step

| Step (CLUSTER_PROMPT.md) | Skills, agents, MCP | What it means for this dash |
|---|---|---|
| Start | `fh6-hmi-design-rules`, `aesthetic`, `fh6-visual-review`, [DESIGN_BAR](../../../../../docs/DESIGN_BAR.md) | Freeze expectations against the Faraday-wave photograph (B1–B4 in the branch's `HANDOVER.md`) before opening a render. |
| 1. R&D | web search, the built-in browser | Done on the branch (`RESEARCH.md` §1–§13): benchmark, physics, maths check, pre-flight charts per engine kind, sibling check. Open: Faraday 1831 not read verbatim; Edwards and Fauve's apparatus figures from a summary only (§13). |
| 1b. Reuse gate | `kit-and-prebuild-reuse-gate` (`KPR1`–`KPR5`) | The prebuild kit, the kit's standing-wave metal surface and `RingLight` (§5). |
| 2. Penpot | `penpot` MCP ([PENPOT.md](../../../../../docs/design/PENPOT.md)), `driver-glance-and-motion-audit`, `automotive-hardware-parity` (`AHP11`) | Board first, then code; the light-levels note went onto the notes board on 2026-12-01. The dish is Ø406 on the board, not the brief's Ø760, to fit the envelope. |
| 3. ComfyUI | `kit-and-prebuild-reuse-gate` (`KPR8`, `KPR9`), `comfyui-hero-textures` | Colour law rule 5: no ComfyUI image draws the figure. The opal frost of the lamp band (seed 73211) is the one texture; vet it at 1:1. |
| 4. Blender | `blender-hero-assets` (hero library) | The dish hardware: chrome lip R 203–216, spun gunmetal lamp channel, frosted opal diffuser R 222–238, 11 PMMA lamp caps in black chrome collars, three key azimuths. |
| 5. Direction check | `fh6-visual-review` (DC lines), `cold-reviewer` once, the DC checks of `automotive-hardware-parity`, `optical-oled-physics-audit`, `driver-glance-and-motion-audit` (`DGM10`, `DGM15` above all), `design:design-critique`, the six-lead panel and its checker | The cold reviewer ran on v5; the fixes are in v7. The panel at the check has not run and `DIRECTION CHECK FaradayMandala` is not posted yet. |
| 6. Build | `rust-best-practices`, `rust-skills`, `rust-patterns` | `physics.rs` (no GPU), `hardware.rs`, `mod.rs`; nothing allocated per frame; k follows rpm with no smoothing of its own. |
| 7. Verify | `rust-testing`, `gpu-lock`, `visual-review` | Goldens on lavapipe in WSL only ([goldens.md](../../../../../docs/goldens.md)); the maths across 4-cylinder, V8, V12, EV and rotary (`DGM11`). |
| 8. Product page | `preview-export` | `mockups/FaradayMandala/index.html`; read the Penpot page `10 · Configurator` first. |
| 9. Handover | [HANDOVER_TEMPLATE.md](../../../../../program/HANDOVER_TEMPLATE.md) | The branch's `HANDOVER.md` is a draft with the frozen expectations, the cold reviewer and builds v5 to v7. |
| 10. Closing review | `fh6-visual-review` (V1–V26), `cold-reviewer`, the four audit skills, `design:design-critique`, `design:accessibility-review`, `rust-review` with `rust-skills`, `requesting-code-review`, then the six-lead panel (`hmi-design-director` with the 3C hat, `hmi-ux-lead`, `research-scout-lead`, `tech-artist-lead`, `rust-systems-lead`, `qa-release-lead`) and `review-panel-checker` ([panel.md](../../../../../.claude/skills/fh6-visual-review/references/panel.md)) | Put the render beside every finished Abstract dash and beside `KineticLiquidMetal`, `CymaticResonanceField` and `ChronoMultiverse` in a `visual-review sheet`. |

## Reuse from the kit and common/

From the branch's `RESEARCH.md` §5 and the brief; the kit guide is [docs/kit/README.md](../../../../../docs/kit/README.md):
- `OpticalGlass::metal(Conductor::mercury())` with `StandingWaves::symmetric(center, k, count, amplitude, turn).still(r, w)`, at most six waves; the squares, hexagons and twelve-fold set are all subsets of the six directions 30° apart, so every crossfade uses the same six waves. `StandingWaves::sample(p)` is the CPU mirror for unit tests. Requested by this dash and merged in `main` `266f471` ([optics.md](../../../../../docs/specs/optics.md) §2–3).
- `RingLight::new(angle_off_axis, width, radiance).arc(from, to)` for the lamp ring that lights the metal (`main` `295eb41`, optics.md §7). The kit scales a `RingLight` by the metal's `env_gain`, so the dash divides its radiance by that gain (build v7).
- `common::ShiftLights` for the 11 lamps (outside-in fill, the house behaviour), `common::VirtualLight` for the key light's azimuth, `common::hero_gear::HeroGear`, `common::shift::LimiterCue`, `common::speed::TabularSpeed`, `fh6_kit::logo` for the logo zone; `motion.springs.fluidSlosh` for the dish's mean-level tilt.
- No housing: Abstract asks for "clean on black", so the rim belongs to the dish.
- Kit request from build v1: the kit loads only a variable font's 400 instance, so Exo 2 800 was unreachable and the gear moved to Saira Condensed 700 (branch `HANDOVER.md`).

## Assets

- **Pre-build kit** (`assets/clusters/faraday_mandala/prebuild/manifest.json`, on `main`, all computed on the CPU): `liquid_metal_studio_env` (what the metal mirrors, gain 16), `liquid_metal_env_band` (256×1 HDR band), `mercury_matcap`, `mercury_fresnel`, `chrome_matcap`. Left to the thread: the wave field and its normals (live maths), and the rim hardware.
- **Recipe:** `tools/asset-forge/src/recipes/faraday_mandala.rs`: 11 lines (empty) on `main`; on the branch it builds the opal frost (ComfyUI) and the dish hardware plates (`faraday_mandala::hardware_scene`, Cycles 384 samples). The dash worktree has an uncommitted edit to the recipe on 2026-12-01.
- **Commands:**
  - `gpu-lock run --lane local --thread "Build FaradayMandala dash" -- cargo run --release -p asset-forge -- --masters faraday_mandala build --set faraday_mandala` (the PC's 3070 Ti; the cloud lane is closed since 2026-12-08, AGENTS.md rule 15)
  - `gpu-lock run --lane local --thread "Build FaradayMandala dash" -- cargo run --release -p asset-forge -- prebuild faraday_mandala`
- **Called for by the brief:** Blender: the dish, a machined anodised rim, the studio the metal reflects, three light azimuths; ComfyUI: none draws the figure, a fine brushed finish for the rim; MSDF atlases for Exo 2 300 and 800.
- **Masters:** `D:\FH6\dashes\faraday_mandala\masters\` first; Google Drive `FH6 WheelDash v2 - 4K Masters\faraday_mandala\` as the fallback.

## Penpot

- Page `07 · FaradayMandala` in the master file (see [PENPOT.md](../../../../../docs/design/PENPOT.md)); page ID not recorded.
- Boards: the current ids are in `README.md` (v16 with the v17 markup since 2026-12-09). The first boards recorded there were: cockpit 01_idle `65dba100-933b-8017-8009-03d1c9cd86a6`, 02_mid_cruise `65dba100-933b-8017-8009-03d21cbcd26f`, 03_redline_strobe `93a2be9b-27c0-8018-8009-04d2fcfde31a`, 04_drift_braking `93a2be9b-27c0-8018-8009-04d31015e0d9`, notes `93a2be9b-27c0-8018-8009-04d3f6ea2490`.
- Export boards to `D:\FH6\dashes\faraday_mandala\boards\` (empty on 2026-12-01).

## Review commands

Run from the repo root. `GL` stands for `"$USERPROFILE/Documents/Dash_Tools/bin/gpu-lock.exe"`; `VR` for `cargo run --release -p visual-review --`.

| Command | Lock lane |
|---|---|
| `cargo check -p fh6-clusters -p asset-forge` | build (`GL run --lane build ...`) |
| `cargo test -p fh6-clusters faraday_mandala` | build |
| `cargo test -p fh6-clusters --test dash_gates` | build (no GPU) |
| `cargo clippy -p fh6-clusters -p asset-forge --all-targets -- -D warnings` | build |
| `cargo run --release -p preview-export -- --cluster FaradayMandala` (cockpit) | `gpu.lock` (`GL run -- ...`) |
| `FH6_UPDATE_GOLDEN=1 cargo test -p fh6-clusters --test golden_images faraday_mandala` on lavapipe in WSL, then twice without the variable | build ([goldens.md](../../../../../docs/goldens.md)) |
| Live bench: `cargo run --release -p fh6-app --bin FH6_WheelDash -- --demo --cluster FaradayMandala --stats --bench-seconds 60 --bench-out mockups/FaradayMandala/live_bench.md`, with `mock-udp`, and once with `--scenario parked` | `gpu.lock`; tell TJX first |
| `$VR tiles mockups/FaradayMandala/02_mid_cruise.png --anchor cockpit --region <dish zone> --zoom 3` (the pattern's symmetry at 1:1, B4) | none |
| `$VR probe mockups/FaradayMandala/02_mid_cruise.png --anchor cockpit --region <dish zone>` (the dish's brightness under the gear's) | none |
| `$VR glance` on `<state>_cockpit.png`, zones gear and speed | none |
| `$VR flash mockups/FaradayMandala/sequence --frames 30-41` (only the lamps may flash) | none |
| `$VR motion mockups/FaradayMandala/sequence` (idle still; the gear change at frame 42) | none |
| `$VR static` on the four states plus the sequence | none |
| `$VR sheet <Faraday-wave plate> mockups/FaradayMandala/02_mid_cruise.png@cockpit --labels "real|render"` | none |
| `$VR blind mockups/FaradayMandala --seed <new n> --anchor cockpit --mask <logo zone>` | none |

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
