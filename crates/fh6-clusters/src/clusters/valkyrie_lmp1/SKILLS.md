# ValkyrieLmp1: skills, tools and reuse

The root [SKILLS.md](../../../../../SKILLS.md) says how to call a skill, an agent or an MCP tool, and holds the GPU lock and build lane rules (section 5); the phase 7 [SKILLS.md](../../../../../program/phases/07-cluster-factory/SKILLS.md) maps the steps to skills.

## By step

| Step (CLUSTER_PROMPT.md) | Skills, agents, MCP tools | What it means for this dash |
|---|---|---|
| Start | `fh6-hmi-design-rules`, `aesthetic`, `fh6-visual-review`, [DESIGN_BAR.md](../../../../../docs/DESIGN_BAR.md) | DESIGN_BAR §1, §4, §5; the `BoschDdu` goldens are the family's benchmark for tabular discipline and LED lens caps. Freeze expectations before opening a render (the F1 to F11 inventory in HANDOVER.md is the template). |
| 1. R&D on the web | web search, the built-in browser, `research-scout-lead` | Start from [RESEARCH.md](RESEARCH.md) (six passes). Save R1 and R2 (TweakTown replica review, images 13 and 40) into a `references\` folder with `SOURCES.md` on D: or Drive. Still not established: the screen's size and typeface, how the shift lights behave at the shift point, the production screen's mode pages. |
| 1b. Reuse gate | `kit-and-prebuild-reuse-gate` (KPR1 to KPR5) | Write the inventory into RESEARCH.md before any board change (closing line 41 was no for order). |
| 2. Penpot | the `penpot` MCP, `driver-glance-and-motion-audit`, `automotive-hardware-parity` AHP11 | Page `07 · ValkyrieLmp1`. Open board items: a hood layout of its own (the brief's shoulders spread to 1760 x 400), the logo zone's size (28 px tall; a width-limited wordmark comes out about 12 px), and board v3's tyre-temperature pips and lap delta once check C confirms the fields. |
| 3. ComfyUI | `kit-and-prebuild-reuse-gate` KPR1, KPR4, KPR5, KPR8, KPR9; `comfyui-hero-textures` | The forged carbon is the computed chip layout restyled by SDXL img2img with ControlNet canny (`hero::texture::restyle_texture`, denoise about 0.35). Open: a finer, brighter marble closer to R1's silver-grey, a re-seeded tile without the SDXL marks on the left shoulder. |
| 4. Blender | `kit-and-prebuild-reuse-gate` KPR4, KPR5; `blender-hero-assets` | The wheel face through the hero library (`Scene`, `Part`, `mat::forged`, `led_cap`, gold anodise): forged-carbon yoke, cover glass, anodised partition, 10 smoked LED caps, two gold-knurled encoders, three key azimuths per view. Open asset round: supersampled plates, an integer knurl count (no seam), the spun caps' tangent, more swing keys, a coat band on the face. |
| Masters | `asset-forge --masters valkyrie_lmp1` | Masters to `D:\FH6\dashes\valkyrie_lmp1\masters\`; Google Drive is the fallback. |
| 5. First build and direction check | `fh6-visual-review` (DC lines), `cold-reviewer`, the DC lines of `automotive-hardware-parity`, `optical-oled-physics-audit`, `driver-glance-and-motion-audit`, `design:design-critique` | The direction check of 28 Nov was "go with changes". A rework runs a new one with R1 and R2. |
| 6. Build | `rust-best-practices`, `rust-skills`, `rust-patterns` | `mod.rs` holds the zone table `g`; constant layout checks as const asserts. |
| 7. Verify | `rust-testing`, `gpu-lock` | See "Review commands"; both views, face on and face off. |
| 8. Product page | `preview-export` | `mockups/ValkyrieLmp1/index.html`. |
| 9. Handover | [HANDOVER_TEMPLATE.md](../../../../../program/HANDOVER_TEMPLATE.md) | Add to [HANDOVER.md](HANDOVER.md); never rewrite its records. |
| 10. Closing review and panel | the V1 to V26 checklist, the four audit skills, `design:design-critique`, `design:accessibility-review`, `rust-review` with `rust-skills`; agents `hmi-design-director` (hat 3B), `hmi-ux-lead`, `research-scout-lead`, `tech-artist-lead`, `rust-systems-lead`, `qa-release-lead`, then `review-panel-checker` | Include a `visual-review sheet` against every finished Hypercar dash and the Race Dash siblings (`BoschDdu`). |

## Reuse from the kit and common/

Already used (HANDOVER "Review findings", KPR2 and KPR3):
- `fh6-kit`: shapes and text, `ImagePaint` for the three key plates (crossfaded with the light), `Hysteresis` (power by 5), `Smoothed` (the power share, tau 0.10 s), `Strobe` with the 2 Hz breath in reduced flash.
- `common/`: `ShiftLights` (outside-in, stage 1 at 0.75 of the shift point), `HeroGear`, `TabularSpeed`, `race::AlarmColumn` for the TC and ABS lamps, `VirtualLight`, `bezel` (`on_screen` over the window, `level_alpha` over the face or clear pixels), `label::logo_zone`, `gball` felt force for the friction circle's axes.
- `housing.rs`: the OSD's Housing row turns the wheel face off; `review.rs` for the states and sequence.
- Hero library: `mat::forged(texture, tile_px)` with `coat` and `sparkle`, and `hero::texture::restyle_texture`, both added by this dash.

What the kit and shared code lack (HANDOVER "Requests for shared code"):
- A configurable `common::gball::GBall` (full scale and reference rings): the dash re-implements its 2.5 g friction circle.
- A `common::label` chin helper (logo zone plus custom name), shared with BoschDdu.
- A per-dash entry size for `HeroGear` (its 24 px slide and 1.12 scale cross "RPM x1000" for two frames).
- `preview-export --housing on|off`, a per-dash review car, a review state in gear 10, renders that keep their alpha for `glance --over`, a hardware zone the base-hue badge leaves out; `visual-review` SVG input.
- The host keeping a car's power peak across a view-switch rebuild.
- The pre-build knurl sprites are unused: the knurl is rendered inside the face plate in the same light rig.

## Assets

- Pre-build kit ([prebuild/](../../../../../assets/clusters/valkyrie_lmp1/prebuild/)): `encoder_ring_knurled_184` (Blender sprite, 200 px, keys at −135°, −160°, −110°; not used) and `forged_carbon_marble` (computed seamless, 4096²; the source of the restyle). Deferred by the pre-build: "the 1440x420 forged-carbon yoke with angled shoulders: shape needs the Penpot board" (the dash's own recipe built it). Command: `cargo run --release -p asset-forge -- --lane cloud prebuild valkyrie_lmp1`.
- Recipe [recipes/valkyrie_lmp1.rs](../../../../../tools/asset-forge/src/recipes/valkyrie_lmp1.rs): the forged carbon (`ForgedMarble`, seed 90002, restyled, tiled at 2200 px), the wheel face for cockpit and hood at three keys, gold anodise (`GOLD_ANODISE`). It duplicates numbers from `mod.rs` because asset-forge cannot depend on fh6-clusters.
- Build: `cargo run --release -p asset-forge -- --lane cloud --masters valkyrie_lmp1 build --set valkyrie_lmp1` in a `gpu-lock run --lane cloud` job; `cloud down` after the batch.
- Masters: `comfyui\valkyrie_forged_carbon_restyled.png`, `forged_carbon_restyled_levels.png`, `hero_valkyrie_cockpit\beauty_{0,1,2}.png`, `hero_valkyrie_hood\beauty_{0,1,2}.png`, `build1\forged_carbon_marble_computed.png`, boards v1 to v3, `prebuild\` (Drive, by the handover). New masters go to `D:\FH6\dashes\valkyrie_lmp1\masters\`; Google Drive is the fallback.

## Penpot

- Page `07 · ValkyrieLmp1` (`0642f537-df59-8061-8008-fdd5a2ae4179`) in the master file ([PENPOT.md](../../../../../docs/design/PENPOT.md)).
- Board v3 (current), row at y 15600: cockpit `01_idle` `c4ded198-68a6-8085-8009-03d1de23d93b`, `02_mid_cruise` `…03d1defd6ee5`, `03_redline_strobe` `…03d1dfa1eac6`, `04_drift_braking` `…03d1e0533a3d`; hood `…03d1e0f7fc04`, `…03d1e194511c`, `…03d1e2345532`, `…03d1e2e44c0d`; "what changed and the build scope" `…03d1e38decd9` (ids start `c4ded198-68a6-8085-8009-`). Board v3.1 (the chin) `61d609ec-f984-8082-8009-04dc2f818399`. Boards v2 (y 13200) and v1 stay on the page, superseded; their ids are in [README.md](README.md).
- No board PNG was saved to disk. Export the boards to `D:\FH6\dashes\valkyrie_lmp1\boards\` (empty on 2026-12-01).

## Review commands

Run from the repo root with this thread's name in every `gpu-lock` call.

| Command | Lane |
|---|---|
| `cargo build --release -p preview-export`, then `cargo run --release -p preview-export -- --cluster ValkyrieLmp1` (cockpit and hood, four states each, sequence, `index.html`); also `--logo-zone` for the Name and Both modes; the face-off set needs a local `housing::set(&mut cfg, theme, false)` build until `--housing` exists, never committed | build lane, then `gpu.lock` |
| `cargo run --release -p visual-review -- glance` on every `<state>_cockpit.png` (`--anchor cockpit`) and `hood_<state>.png` (`--anchor hood`) with gear, speed and pod zones | build lane (CPU tool) |
| `visual-review flash mockups/ValkyrieLmp1/sequence --frames 30-41`, `motion`, `static` (four states, frames 10 to 59), `stretch`, `cvd` on `02` and `03` in both views, `tiles --zoom 3` on the knurl and the spun caps, `unwrap` on the dial, `blind`, `sheet` against R1, R2 and `BoschDdu` | build lane |
| `cargo test -p fh6-clusters valkyrie_lmp1` | build with `--no-run` under the build lane, run under `gpu.lock` (it renders the golden on the card) |
| `cargo test -p fh6-clusters --test dash_gates` | build lane (no GPU) |
| Goldens: `FH6_UPDATE_GOLDEN=1 cargo test -p fh6-clusters valkyrie_lmp1` on WSL lavapipe only ([docs/goldens.md](../../../../../docs/goldens.md)), then twice without it | build lane |
| Live bench: `mock-udp --scenario bmw_m4_cs` and `--scenario parked`, `fh6-app --bin FH6_WheelDash -- --demo --cluster ValkyrieLmp1 --stats --bench-seconds 60 --bench-out mockups/ValkyrieLmp1/live_bench.md`, and a scaffold dash for the baseline | `gpu.lock` |

Views: cockpit and hood, each with the wheel face on and off.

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
