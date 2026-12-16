# VernierLoupe: skills, tools and reuse

The root [SKILLS.md](../../../../../SKILLS.md) says how to call a skill, an agent or an MCP tool, and holds the GPU and build lock rules (section 5); the phase 7 [SKILLS.md](../../../../../program/phases/07-cluster-factory/SKILLS.md) maps the steps to skills.

## By step

| Step (CLUSTER_PROMPT.md) | Skills, agents, MCP | What it means for this dash |
|---|---|---|
| Start | `fh6-hmi-design-rules`, `aesthetic`, `fh6-visual-review`, [DESIGN_BAR](../../../../../docs/DESIGN_BAR.md) | Freeze expectations against the Cyclops benchmark (B1–B4) before opening a render, as the branch's `HANDOVER.md` did for the first build. |
| 1. R&D | web search, the built-in browser | Done (RESEARCH.md §1–§11). Open lead: the slide-rule magnifying cursor as an alternative benchmark (§1). |
| 1b. Reuse gate | `kit-and-prebuild-reuse-gate` (`KPR1`–`KPR5`) | Recorded in §11.4 and corrected in §12.3 (branch). |
| 2. Penpot | `penpot` MCP ([PENPOT.md](../../../../../docs/design/PENPOT.md)), `driver-glance-and-motion-audit`, `automotive-hardware-parity` (`AHP11`) | Board first, then code (fix round 1 did so). Draw both views; check the hood rail and pods against the 1760×400 envelope. |
| 3. ComfyUI | `kit-and-prebuild-reuse-gate` (`KPR8`, `KPR9`), `comfyui-hero-textures` | The family allows environment, caustic and normal maps only. The optics-bench panorama (seed 31019) has a seam at u = 0.5 (closing audit): repaint with a wider mask or cross-fade the centre band. |
| 4. Blender | `blender-hero-assets` (hero library, `hero/studio.rs` on the branch) | The loupe studio: key strip, far strip, horizon ring and a jeweller's ring lamp of 48 panels; [optics.md](../../../../../docs/specs/optics.md) §4 (contact magnifier, moving lens) and §7 (studio, ring light). |
| 5. Direction check | `fh6-visual-review` (DC lines), `cold-reviewer` once, the DC checks of the three audit skills, `design:design-critique`, the six-lead panel (optional at the check) | Done 2026-11-30: go with changes (branch `HANDOVER.md`). |
| 6. Build | `rust-best-practices`, `rust-skills`, `rust-patterns` | The carriage stands on the data; the whip runs only on a fall; dim by `Color::intensity`, never alpha. |
| 7. Verify | `rust-testing`, `gpu-lock`, `visual-review` | Goldens on lavapipe in WSL only ([goldens.md](../../../../../docs/goldens.md)); both views; parked and dimmed bench (`OOP9`: the live bench of run 1 had no dimmed frame). |
| 8. Product page | `preview-export` | `mockups/VernierLoupe/index.html`; read the Penpot page `10 · Configurator` first. |
| 9. Handover | [HANDOVER_TEMPLATE.md](../../../../../program/HANDOVER_TEMPLATE.md) | The branch's `HANDOVER.md` has the direction check and fix round 1; the closing checklist is still to write. |
| 10. Closing review | `fh6-visual-review` (V1–V26), `cold-reviewer`, the four audit skills, `design:design-critique`, `design:accessibility-review`, `rust-review` with `rust-skills`, `requesting-code-review`, then the six-lead panel (`hmi-design-director` with the 3A hat, `hmi-ux-lead`, `research-scout-lead`, `tech-artist-lead`, `rust-systems-lead`, `qa-release-lead`) and `review-panel-checker` ([panel.md](../../../../../.claude/skills/fh6-visual-review/references/panel.md)) | The four audit skills and rust-review ran once on 2026-12-01; the panel has not run at the close. Put the render beside `LiquidGlass` and every other finished Liquid Glass dash in a `visual-review sheet`. |

## Reuse from the kit and common/

From `RESEARCH.md` §11.4 and §12.3 (branch); the kit guide is [docs/kit/README.md](../../../../../docs/kit/README.md):
- `fh6_kit::OpticalGlass` with `Profile::magnifier(R, m, n)` for the loupe, the gear lens and the G-lens; `fh6_kit::optics::{contact_magnification, contact_fold_radius, moving_lens_smear, absorption_coefficient}`; `RingLight` for the ring lamp when the studio map is missing; `Environment::Map` for the studio.
- Motion: `Spring` (ribbon, light, slosh tokens), `Hysteresis` (the readout at 10 rpm), `Tween`, `Strobe`.
- `common::{ShiftLights, VirtualLight}` (the 13 pods, the light), `common::hero_gear::HeroGear`, `common::shift::LimiterCue`, `common::speed::TabularSpeed`; `liquid_glass::{aim_studio, studio_glass}` so the glass is the family's own.
- Not used, as corrected in §12.3: `common::gball::felt_force`, `liquid_glass::load_studio`, `Ripple`, `Smoothed`. New in the module: `backlash` and `held_rpm`, `dim_to`, `SlipState`, `Band`, the strip clock `Strip` (a candidate for `fh6_kit::StrobeClock`).
- Added to shared code by the branch: `tools/asset-forge/src/hero/studio.rs` and `VirtualLight::snap` in `common/`.
- No housing, no fluid, particles, mesh or pools.
- LIBRARY GAP lines: both in §8 are closed (the contact magnifier is in the kit since `1d456d2`; the moving-lens velocity and smear are in optics.md §4). The kit's refraction of far content into lens bevels (the fragment by the gear lens and under the loupe) is a kit defect the coordinator logged; merge `main` when its fix lands.

## Assets

- **Pre-build kit:** none. PREBUILD.md lists this dash as procedural only by its brief.
- **Recipe:** `tools/asset-forge/src/recipes/vernier_loupe.rs`: 11 lines (empty) on `main`; on the branch it builds the optics-bench panorama (ComfyUI, seed 31019, radiance 0.12) on a Blender cyclorama and the loupe studio (`loupe_studio_env.png`, seed 31301).
- **Commands:**
  - `cargo run --release -p asset-forge -- --lane cloud --masters vernier_loupe build --set vernier_loupe`
  - `cargo run --release -p asset-forge -- --lane cloud prebuild vernier_loupe` (the dash has no kit; only if one is added)
- **Called for by the brief and research:** procedural rail, ticks, magnifier warp and dot lattice; an environment for the glass. The optional baked normal map is ruled out (glass rule). Not done: a grazing band for the loupe's outline (fix round 1 item 1 explains why it cannot light a dome on black).
- **Masters:** `D:\FH6\dashes\vernier_loupe\masters\` first; Google Drive `FH6 WheelDash v2 - 4K Masters\vernier_loupe\` as the fallback.

## Penpot

- Page `07 · VernierLoupe` in the master file (see [PENPOT.md](../../../../../docs/design/PENPOT.md)), page ID `93a2be9b-27c0-8018-8009-04e040aecffd` (branch `README.md`).
- Boards recorded in the branch's `README.md`: cockpit 01–04 (`10456061-031e-800e-8009-04f796be305a`, `...04f7a185823f`, `...04f7b31a9c77`, `...04f7cb4c8d98`), hood 01–04 (`...04f7e6d604a6`, `...04f801735a59`, `...04f8225218c6`, `...04f84a01b597`), the 4K frame (`e49e5e49-ddfa-80ee-8009-053a8973e91f`), motion notes (`e49e5e49-ddfa-80ee-8009-053abc568d66`), cockpit 02 fix round 1 (`07666ff2-2080-8013-8009-06467d34b230`), cockpit 03 fix round 1 (`07666ff2-2080-8013-8009-0647109fb6e1`).
- Export boards to `D:\FH6\dashes\vernier_loupe\boards\` (4 exports there on 2026-12-01).

## Review commands

Run from the repo root. `GL` stands for `"$USERPROFILE/Documents/Dash_Tools/bin/gpu-lock.exe"`; `VR` for `cargo run --release -p visual-review --`.

| Command | Lock lane |
|---|---|
| `cargo check -p fh6-clusters -p asset-forge` | build (`GL run --lane build ...`) |
| `cargo test -p fh6-clusters vernier_loupe` | build |
| `cargo test -p fh6-clusters --test dash_gates` | build (no GPU) |
| `cargo clippy -p fh6-clusters -p asset-forge --all-targets -- -D warnings` | build |
| `cargo run --release -p preview-export -- --cluster VernierLoupe` (cockpit and hood) | `gpu.lock` (`GL run -- ...`) |
| `FH6_UPDATE_GOLDEN=1 cargo test -p fh6-clusters --test golden_images vernier_loupe` on lavapipe in WSL, then twice without the variable | build ([goldens.md](../../../../../docs/goldens.md)) |
| Live bench: `cargo run --release -p fh6-app --bin FH6_WheelDash -- --demo --cluster VernierLoupe --stats --bench-seconds 60 --bench-out mockups/VernierLoupe/live_bench.md`, with `mock-udp`, and once with `--scenario parked` | `gpu.lock`; tell TJX first |
| `$VR tiles mockups/VernierLoupe/02_mid_cruise.png --anchor cockpit --region <loupe zone> --zoom 3` (the B4 step at the lens edge, the rings) | none |
| `$VR glance` on `<state>_cockpit.png` and `hood_<state>.png`, zones gear, speed, rpm | none |
| `$VR flash mockups/VernierLoupe/sequence --frames 30-41` (only the pods may flash) | none |
| `$VR static` on the four states plus the sequence, and on the four hood states | none |
| `$VR stretch mockups/VernierLoupe/03_redline_strobe.png` and the hood file (pod bloom past the envelope) | none |
| `$VR cvd mockups/VernierLoupe/04_drift_braking.png` (the G-lens slip ring, `DGM8`) | none |
| `$VR sheet <ref_03> mockups/VernierLoupe/02_mid_cruise.png@cockpit --labels "real|render"` | none |
| `$VR blind mockups/VernierLoupe --seed <new n> --anchor cockpit --mask <logo zone>` | none |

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
