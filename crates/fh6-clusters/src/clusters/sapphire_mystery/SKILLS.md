# SapphireMystery: skills, tools and reuse

Root [SKILLS.md](../../../../../SKILLS.md) says how to call a skill, an agent or an MCP tool, and its section 5 holds the GPU, Penpot and build lock rules; the phase 7 [SKILLS.md](../../../../../program/phases/07-cluster-factory/SKILLS.md) maps the steps.

## By step

| Step | Load | What it means for this dash |
|---|---|---|
| Start | `fh6-hmi-design-rules`, `aesthetic`, `fh6-visual-review`, [DESIGN_BAR](../../../../../docs/DESIGN_BAR.md) | Read [RESEARCH.md](RESEARCH.md), [optics.md](../../../../../docs/specs/optics.md) §1, §2, §4, §6 to §9 and §11, [classic-analog.md](../../../../../docs/design/families/classic-analog.md), and the `LiquidGlass` pilot's [HANDOVER.md](../liquid_glass/HANDOVER.md) for the glass conventions. |
| 1. R&D | web search, `anthropic-skills:built-in-browser` | Confirm which aBlogtoWatch and SJX photos show what (no captions), look for the disc edge in photo 7, check whether watch crystals are c-cut (patent lead in §10), the lume decay law (power law or exponentials), the 80 nm lume band width. Fetch the photo URLs into the Drive references and `D:\FH6\dashes\sapphire_mystery\research\`. |
| 1b. Reuse gate | `kit-and-prebuild-reuse-gate` (`KPR1` to `KPR5`) | No kit exists; inventory the kit's optics (`OpticalGlass`, `Profile::magnifier`, `env_gain`), `common/` and the hero library. Send the three `LIBRARY GAP` lines through the coordinator; the thin-film coating is kit code (route d), so it goes in the handover for the coordinator. |
| 2. Penpot | `penpot-<n>` tools after `gpu-lock take --lane penpot`; `driver-glance-and-motion-audit` (board checks), `automotive-hardware-parity` (`AHP11`) | Page `07 · SapphireMystery`: the floating lance and counterweight, the Ø520 disc shown only by its crescent, 48 indices on three parallax layers with quarter numerals, the cabochon (×1.15 oblate with the gear at cap about 165, or a hemisphere with the gear drawn after the glass: the board picks), the 13-dot strip, the speed on its dimming pad, the ringless G-dot, the Michroma name; 4 cockpit states and the wake, rim-light and refocus motion notes. |
| 3. ComfyUI | `kit-and-prebuild-reuse-gate` (`KPR1`, `KPR4`, `KPR5`, `KPR8`, `KPR9`), then `comfyui-hero-textures` | Glass family rule: ComfyUI adds environment, caustic or normal detail only, never a texture inside the glass. At least one bespoke ComfyUI asset, visibly used. |
| 4. Blender | `kit-and-prebuild-reuse-gate` (`KPR4`, `KPR5`), then `blender-hero-assets` | The applied-lume index sprite (24 px at 1:1, 48 px master, day colour `#E3EBC4` plus a lit pass) and the lance's metal; the horizon-ring-only studio environment is computed in `tools/asset-forge/src/prebuild/` like the liquid-metal studio. |
| 5. Direction check | `fh6-visual-review` (DC lines, `cold-reviewer` once), `automotive-hardware-parity` (`AHP1`–`AHP7`, `AHP11`), `optical-oled-physics-audit` (`OOP1`–`OOP4`, `OOP11`), `driver-glance-and-motion-audit` (`DGM1`, `DGM2`, `DGM8`, `DGM10`, `DGM15`), `design:design-critique` | Reference set: Rotonde Mysterious Hour photos 5 to 8 and the Model A photos 1 to 4 beside the render; the sibling sheet against the finished Liquid Glass dashes. |
| 6. Build | `rust-best-practices` first, `rust-skills`, `rust-patterns` | A fixed `[f32; 48]` charge array decayed by `FrameInput` dt; `config.extra` keys `SapphireMysteryLume`, `SapphireMysteryLens`, `SapphireMysteryWakeMs` and the stone and index-style options (RESEARCH §5). |
| 7. Verify | `rust-testing`, `optical-oled-physics-audit` (`OOP9`), `driver-glance-and-motion-audit` | Commands below; extreme cars (wake length at 7,000, 9,000 and 12,000 rpm per RESEARCH §4.5; an EV; max rpm 0). |
| 8. Product page | built by `preview-export` | Read the Penpot page `10 · Configurator` first. |
| 9. Handover | [HANDOVER_TEMPLATE.md](../../../../../program/HANDOVER_TEMPLATE.md) | Departures 1 to 8 of RESEARCH §9 with reasons; the family-spec drift for the lead. |
| 10. Closing review | step 5 in full, `kit-and-prebuild-reuse-gate` (`KPR1`–`KPR9`), `design:accessibility-review`, `rust-review` with `rust-skills`, then the six-lead panel (`hmi-design-director` with hat 3B and the 3A glass rules, `hmi-ux-lead`, `research-scout-lead`, `tech-artist-lead`, `rust-systems-lead`, `qa-release-lead`) and `review-panel-checker` ([panel.md](../../../../../.claude/skills/fh6-visual-review/references/panel.md)) | Findings and yes/no only. |

## Reuse from the kit and common/

- `fh6_kit::optics` and the `OpticalGlass` paint: the disc and the cabochon; `Profile::magnifier(115, m, 1.7682)` is the contact magnifier RESEARCH §4.2 recommends; `env_gain` at zero keeps light off the rims except at the limiter.
- `common::VirtualLight` (optics.md §7): the light azimuth −135° + 25° × clamp(gLat ÷ 1.5) that moves the crescent and the cabochon's highlight.
- `common::gball`: the G-dot, drawn ringless.
- `common::shift` (`ShiftLights`, `RevLimiterStrobe`): the 13-dot strip, strobing on its own clock.
- `common::hero_gear`: the gear numeral in the cabochon and its change timing.
- `common::speed` (`TabularSpeed`, hysteresis) and `common::label` (`LogoZone`, the Michroma name).
- `fh6_kit::anim` springs, `text` (MSDF), `palette` and `tokens` (`colorRoles.lume.nightGreen` `#7DFF8A` and `nightBlue` `#5FD8FF`), `logo::CarLogo`.
- Shared files: `assets/glass/blue_noise_128.png` (the brief's dither tile); the MSDF fonts for Saira, Saira Condensed, Barlow Semi Condensed and Michroma in `assets/fonts/`; `polished_steel_matcap` from the `pagani_horologerie` kit for the lance's metal edge and counterweight.
- Not reusable: the `liquid_glass` studio plate (its horizon ring breaks the "no light round the rims" rule); the brief's sapphire-dome normal pair and painted caustic crescent (the kit computes both).
- What the kit lacks ([RESEARCH.md](RESEARCH.md) §8): a horizon-ring-only studio environment; a thin-film coating field on `OpticalGlass`; an applied-lume index sprite.

## Assets

- **Pre-build kit:** none.
- **Recipe:** [sapphire_mystery.rs](../../../../../tools/asset-forge/src/recipes/sapphire_mystery.rs), registered and empty. Replace the body of its `build`.
- **Commands:**
  - `cargo run --release -p asset-forge -- --lane cloud --masters sapphire_mystery build --set sapphire_mystery`
  - `cargo run --release -p asset-forge -- --lane cloud prebuild sapphire_mystery` only if a kit is added for it
- **Work the research calls for:** the horizon-ring-only environment (octahedral, 2048² runtime, 4096² master, ring at 0° to 9° elevation only), computed; the applied-lume index sprite in Blender; at least one bespoke ComfyUI asset for the environment or a normal detail (never inside the glass). Every asset at 4K, a row in `assets/clusters/sapphire_mystery/ASSETS.md`.
- **Masters:** `D:\FH6\dashes\sapphire_mystery\masters\` (`--masters` writes there first); Google Drive `FH6 WheelDash v2 - 4K Masters\sapphire_mystery\` is the fallback.

## Penpot

- Page `07 · SapphireMystery` in the master file (ID in [PENPOT.md](../../../../../docs/design/PENPOT.md)). Page and board IDs: not recorded (none in `README.md`; no `HANDOVER.md`).
- Take a copy with `gpu-lock take --lane penpot` and use only that copy's tools. Export every board to `D:\FH6\dashes\sapphire_mystery\boards\`.

## Review commands

Run from the repo root. `gpu-lock` is `"$USERPROFILE/Documents/Dash_Tools/bin/gpu-lock.exe"`; the thread name is `Build SapphireMystery dash`.

| Command | Lane |
|---|---|
| `cargo run --release -p preview-export -- --cluster SapphireMystery` (cockpit) | GPU: `gpu-lock run` (local card) |
| `cargo run --release -p visual-review -- glance` (gear 7:1, speed 4.5:1 on the cockpit composite), `stretch` (the disc's dimming and the true-black floor), `static` (the indices at idle), `flash mockups/SapphireMystery/sequence --frames 30-41`, `motion` (the wake and idle stillness), `cvd`, `tiles --zoom 3` on the cabochon, `blind`, `sheet`, `annotate` ([commands.md](../../../../../.claude/skills/fh6-visual-review/references/commands.md)) | no GPU lock; the cargo run takes `--lane build` |
| `cargo test -p fh6-clusters sapphire_mystery` (goldens on lavapipe in WSL, [goldens.md](../../../../../docs/goldens.md)) | `--lane build`; never a card golden |
| `cargo test -p fh6-clusters --test dash_gates` | `--lane build`, no GPU |
| `cargo clippy -p fh6-clusters -p asset-forge --all-targets -- -D warnings`; `rustfmt --edition 2021 --check` on this folder and the recipe | `--lane build` (`rustfmt` needs no lock) |
| Live bench: `cargo run --release -p fh6-app --bin FH6_WheelDash -- --demo --cluster SapphireMystery --stats --bench-seconds 60 --bench-out mockups/SapphireMystery/live_bench.md` with `mock-udp --scenario bmw_m4_cs`, then with `--scenario parked`, and once on a scaffold dash | GPU: `gpu-lock run`; tell TJX first |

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
