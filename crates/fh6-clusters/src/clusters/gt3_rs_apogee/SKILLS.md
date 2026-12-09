# Gt3RsApogee: skills, tools and reuse

Root [SKILLS.md](../../../../../SKILLS.md) says how to call a skill, an agent or an MCP tool, and holds the GPU and build lock rules (section 5); the phase table is [program/phases/07-cluster-factory/SKILLS.md](../../../../../program/phases/07-cluster-factory/SKILLS.md).

## By step

| Step of CLUSTER_PROMPT.md | Load | What it means for Gt3RsApogee |
|---|---|---|
| Start | `fh6-hmi-design-rules`, `aesthetic`, `fh6-visual-review`, [DESIGN_BAR.md](../../../../../docs/DESIGN_BAR.md) | Freeze expectations from the Classic Analog spec, the Supercar "A render must show" line and the `PorscheAnalog` goldens, read with the audit's findings on that dash |
| 1. R&D | web search, built-in browser, `research-scout-lead` (optional) | Check whether a 992.2 GT3 RS has been shown (then its cluster is the better target for the turned scale); open a photo of the RS dial face (numerals, needle colour, lettering); find the shift assistant's bar shape, segments, start rpm and flash rate; read Porsche's gear ratios; fetch the 13 references of RESEARCH.md §2 to `D:\FH6\dashes\gt3_rs_apogee\references\`; study FDAI photos 1 to 3 for the ball's markings; open the Hohmann sources |
| 1b. Reuse gate | `kit-and-prebuild-reuse-gate` (KPR1 to KPR5) | The kit (ring, docking lights, foil height, star field, heat-shield coating), the shared matcaps of RESEARCH.md §8, the D: `prebuild-worktree` gold maps |
| 2. Penpot | `penpot` MCP (one copy via `gpu-lock take --lane penpot`), `driver-glance-and-motion-audit`, `automotive-hardware-parity` (AHP11) | Answer RESEARCH.md §9 items 1 to 9 on the board; the three detached parts (Ø500 ring at (0, −20), Ø260 ball left, 300 × 300 plot right), the 760 × 30 docking strip, the four states, the transfer burn |
| 3. ComfyUI | `kit-and-prebuild-reuse-gate` (KPR1, KPR4, KPR5, KPR8, KPR9), `comfyui-hero-textures` | Vet `mli_foil_crinkle_height` and `star_field_tile` at 1:1; any new texture describes raw material only (foil, ceramic tile), never gauges |
| 4. Blender | `kit-and-prebuild-reuse-gate` (KPR4, KPR5), `blender-hero-assets` | The LIBRARY GAP parts: the attitude ball (glTF about 2,000 triangles, 4096 × 2048 albedo, sprite fallback), the gimbal cage, the rim craft, safety-wired fasteners; machined titanium from the hero cookbook |
| 5. First build and direction check | `rust-best-practices`, `fh6-visual-review` (DC lines, `cold-reviewer` once), `automotive-hardware-parity` (AHP1 to AHP7, AHP11), `optical-oled-physics-audit` (OOP1 to OOP4, OOP11), `driver-glance-and-motion-audit` (DGM1, DGM2, DGM8, DGM10, DGM15), `design:design-critique` | Real-vs-render sheet against the 992.1 RS cluster photos; sibling sheet against `PorscheAnalog` and `AmgMbuxSupersport` |
| 6. Build | `rust-best-practices`, `rust-skills`, `rust-patterns` | The per-gear `[f32; 10]` speed-per-rpm table; ellipses in chunks of 8 segments |
| 7. Verify | `rust-testing`, `fh6-visual-review` | The maths tests of AGENTS.md "Done means"; goldens on WSL lavapipe ([goldens.md](../../../../../docs/goldens.md)) |
| 8. Product page | none | `mockups/Gt3RsApogee/index.html` |
| 9. Handover | none | Departures D1 to D7 and the §9 answers |
| 10. Closing review and panel | `fh6-visual-review` (V1 to V26), the four quality-bar skills, `design:design-critique`, `design:accessibility-review`, `rust-review` with `rust-skills`; panel agents `hmi-design-director` (hat 3B), `hmi-ux-lead`, `research-scout-lead`, `tech-artist-lead`, `rust-systems-lead`, `qa-release-lead`, then `review-panel-checker` | [panel.md](../../../../../.claude/skills/fh6-visual-review/references/panel.md) |

## Reuse from the kit and common/

- `fh6_kit::mesh` (the glTF mesh pass): the attitude ball, with a sprite fallback.
- `fh6_kit::anim`: the `needle` spring with `rpm_rate` feed-forward for the craft, `gBall` (T 0.168, ζ 0.9) for the ball, `fast` for the ellipse closing (about 130 ms).
- `fh6_kit::Hysteresis`: speed digits and the docking stages (120 rpm).
- `common::needle_dial` (`DialScale`, `OperatingBand`, `NeedleDial`): the turned 240° scale and the red band, without its hub.
- `common::ShiftLights` with `common::shift` pods: the 12 docking lights outside-in, strobing at 10 Hz on their own clock.
- `common::gball::felt_force`: felt force for ball pitch and roll; `common::VirtualLight` for the one moving light.
- `common::speed::TabularSpeed`, `common::hero_gear::HeroGear`, `common::label` (`micro_label`, `logo_zone` for the crest).
- `common::bezel` with `bezel::over_clear` or `bezel::level_alpha` for translucent hardware over clear pixels; `housing::shown(input.config, ClusterTheme::Gt3RsApogee)`.
- Shared files (RESEARCH.md §8): `polished_steel_matcap` (PaganiHorologerie) for fasteners and pivots, `chrome_matcap` (KineticLiquidMetal), `spun_titanium` swatch (LfaV10Nurburgring).
- LIBRARY GAP (RESEARCH.md §8): the attitude ball sphere, the gimbal cage, the rim craft, a gold matcap and Fresnel table from gold's optical constants, a safety-wired fastener sprite. A `gold_fresnel_lut_master.png` and `gold_matcap_master.png` are on D: under `masters\prebuild-worktree\computed\` but not on `main`: check them before use.

## Assets

- Pre-build kit (PREBUILD.md): texture `mli_foil_crinkle_height` (ComfyUI, seed 200001; height only, shaded with metal GOLD by the dash); texture `star_field_tile` (ComfyUI, seed 200003; reflection environment); sprite `rev_counter_ring_500` (Blender, 516 px, no hub, 22 px width proposed); sprites `docking_light_off` and `docking_light_on` (Blender, 38 px); computed `heat_shield_tile_coating` (seed 200004; the tile grid is geometry). Deferred to the thread: the attitude ball and its gimbal cage.
- Recipe: [gt3_rs_apogee.rs](../../../../../tools/asset-forge/src/recipes/gt3_rs_apogee.rs), registered and empty (11 lines).
- Build: `cargo run --release -p asset-forge -- --lane cloud --masters gt3_rs_apogee build --set gt3_rs_apogee`; kit: `cargo run --release -p asset-forge -- --lane cloud prebuild gt3_rs_apogee`; each queued with `gpu-lock run --lane cloud`.
- ComfyUI (brief): crinkled gold insulation foil for the dial's backing, a heat-shield tile surface, a faint star-field plate (the kit covers all three; vet them). Blender (brief): the ring as flight hardware (machined titanium, safety-wired fasteners, a ceramic-white index ring), the ball in its cage, the docking-light caps.
- Masters go to `D:\FH6\dashes\gt3_rs_apogee\masters\`; Google Drive `FH6 WheelDash v2 - 4K Masters\gt3_rs_apogee\` is the fallback.

## Penpot

Page `07 · Gt3RsApogee` in the master file ([PENPOT.md](../../../../../docs/design/PENPOT.md)). Page and board IDs: not recorded (no board yet). Export boards to `D:\FH6\dashes\gt3_rs_apogee\boards\`.

## Review commands

All from the repo root. Cargo commands go through `gpu-lock run --lane build`; renders also need `gpu.lock`.

| Command | Lock |
|---|---|
| `cargo run --release -p preview-export -- --cluster Gt3RsApogee` (cockpit only) | build lane, then `gpu.lock` |
| `cargo test -p fh6-clusters gt3_rs_apogee` | build lane; `gpu.lock` on the card; goldens written only on WSL lavapipe |
| `cargo test -p fh6-clusters --test dash_gates` | build lane only |
| `visual-review unwrap` and `visual-review annotate --protractor` on `mockups/Gt3RsApogee/02_mid_cruise.png` with `--anchor cockpit` and the ring's centre (0, −20) and radii from the board (the turned scale, shift at 12) | build lane (CPU only) |
| `visual-review tiles` on `mockups/Gt3RsApogee/02_mid_cruise.png` with `--anchor cockpit`, the craft's or fastener's region and `--zoom 3` (3× macro) | build lane |
| `cargo run --release -p visual-review -- flash mockups/Gt3RsApogee/sequence --frames 30-41` (docking strip only) | build lane |
| `visual-review static` over `mockups/Gt3RsApogee/0[1-4]_*.png` and `mockups/Gt3RsApogee/sequence` (titanium ring and foil ≤ 0.20) | build lane |
| `visual-review sheet` real vs render (992.1 RS cluster) and beside `PorscheAnalog`, `AmgMbuxSupersport` and the finished Supercar dashes | build lane |
| Live bench with `mock-udp --scenario bmw_m4_cs`, a scaffold baseline and the `parked` scenario (`--bench-out mockups/Gt3RsApogee/live_bench.md`) | `gpu.lock`; tell TJX first |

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
