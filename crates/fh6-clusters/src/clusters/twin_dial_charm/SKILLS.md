# TwinDialCharm: skills, tools and reuse

The root [SKILLS.md](../../../../../SKILLS.md) says how to call a skill, an agent or an MCP tool, and holds the GPU lock and build lock rules (section 5); the phase list is in [program/phases/07-cluster-factory/SKILLS.md](../../../../../program/phases/07-cluster-factory/SKILLS.md).

## By step

| Step of CLUSTER_PROMPT.md | Load | What it means for this dash |
|---|---|---|
| Start | `fh6-hmi-design-rules`, `aesthetic`, `fh6-visual-review`, [DESIGN_BAR](../../../../../docs/DESIGN_BAR.md) | Freeze expectations: two period round dials (tach and speed), a centre page (nav trail and menu), side fuel and temperature arcs, a period shift lamp, the G-force charm hanging over the dash. |
| 1. R&D | web search, built-in browser | Write `RESEARCH.md`: choose the era and the real twin-dial instruments it draws on, with photos in `D:\FH6\dashes\twin_dial_charm\references\`; settle what the packet really carries for fuel and temperature (AGENTS.md rule 1); every fact Cited, Computed or Our reading. |
| 1b. Reuse gate | `kit-and-prebuild-reuse-gate` (`KPR1`–`KPR5`) | Inventory the kit and `common/` before drawing anything new. |
| 2. Penpot | Penpot copy from `gpu-lock take --lane penpot`, `driver-glance-and-motion-audit` | Page `07 · TwinDialCharm`: the four states in both views, the centre page's two modes, and the charm's hang (anchor, length, clearance, rest pose, damping, limits). |
| 3. ComfyUI | `kit-and-prebuild-reuse-gate` (`KPR8`, `KPR9`), `comfyui-hero-textures` | The period dial-face print and panel surfaces; raw material only in prompts, never "gauges" or "dials". |
| 4. Blender | `blender-hero-assets` | The two dial cowls, needles and hub caps (lit and unlit), the crystals, and the shift lamp, three light azimuths each. |
| 5. First build and direction check | `fh6-visual-review` (DC lines), `cold-reviewer` agent, `automotive-hardware-parity` (Retro house rule), `optical-oled-physics-audit`, `driver-glance-and-motion-audit`, `design:design-critique` | Real-vs-render sheets against the chosen period references and TJX's reference. |
| 6. Build | `rust-best-practices`, `rust-skills`, `rust-patterns` | One geometry table per view; the needles on the kit's `needle` spring; Retro OSD keys parsed when the config changes. |
| 7. Verify | `rust-testing`, `gpu-lock` | Goldens on lavapipe in WSL ([docs/goldens.md](../../../../../docs/goldens.md)), cockpit and hood; every OSD colour choice keeps gear, speed and shift lamp readable. |
| 8. Product page | `preview-export` | `mockups/TwinDialCharm/index.html`. |
| 9. Handover | [HANDOVER_TEMPLATE](../../../../../program/HANDOVER_TEMPLATE.md) | The Retro OSD keys list; departures from TJX's reference; what drives the fuel and temperature arcs. |
| 10. Closing review and panel | all of the above plus `design:accessibility-review`, `rust-review`, `requesting-code-review`, the six panel agents and `review-panel-checker` | Panel hat for the design director: 3B. |

## Reuse from the kit and common/

- `common::needle_dial` for both dials (true-black cavity, needle, hub); `common::bezel` (`over_clear` / `level_alpha`) and `housing::shown` (`crates/fh6-clusters/src/housing.rs`).
- `common::shift` (`ShiftLights` logic) and the shift and limiter signals of `fh6_kit::Signals` (`shift_rpm`, `limiter_rpm`, `on_limiter`) for the shift lamp; `common::hero_gear`, `common::speed` (`TabularSpeed`), `common::label` (`MicroLabel`, `LogoZone`).
- `fh6_kit::anim` (`needle` spring), `fh6_kit::Hysteresis` for the shift lamp.
- `fh6_core::trail` for the nav page's driven trail.
- The shared G-force charm, once the coordinator has merged it.
- `review.rs`; fonts in `assets/fonts/`.

## Assets

- No pre-build kit.
- Recipe: [twin_dial_charm.rs](../../../../../tools/asset-forge/src/recipes/twin_dial_charm.rs), empty body today.
- Build: `cargo run --release -p asset-forge -- --masters twin_dial_charm build --set twin_dial_charm`, queued with `gpu-lock run` on the local lane (the cloud lane is closed since 2026-12-08).
- Masters go to `D:\FH6\dashes\twin_dial_charm\masters\` (Google Drive `FH6 WheelDash v2 - 4K Masters\twin_dial_charm\` is the fallback). Runtime files go to `assets/clusters/twin_dial_charm/` with an `ASSETS.md` row each.

## Penpot

- Page `07 · TwinDialCharm` in the master file (see [PENPOT.md](../../../../../docs/design/PENPOT.md)); page and board IDs: not recorded (no board yet).
- Export every board to `D:\FH6\dashes\twin_dial_charm\boards\`.

## Review commands

| Command | Lane |
|---|---|
| `cargo run --release -p preview-export -- --cluster TwinDialCharm` | local `gpu.lock` via `gpu-lock run` |
| `cargo test -p fh6-clusters twin_dial_charm` (goldens on lavapipe in WSL) | build lane; lavapipe per `docs/goldens.md` |
| `cargo test -p fh6-clusters --test dash_gates` | build lane, no GPU |
| `VR="cargo run --release -p visual-review --"`; `$VR glance mockups/TwinDialCharm/<state>_cockpit.png --anchor cockpit --zone gear:... --zone speed:...` | none (CPU) |
| `$VR flash mockups/TwinDialCharm/sequence --frames 30-41` (only the shift lamp flashes) | none |
| `$VR static`, `$VR motion`, `$VR cvd` | none |
| `$VR sheet` of the `02_mid_cruise` render beside every finished Retro dash (sibling check) | none |
| Live bench: `cargo run --release -p fh6-app --bin FH6_WheelDash -- --demo --cluster TwinDialCharm --stats --bench-seconds 60 --bench-out mockups/TwinDialCharm/live_bench.md` with `mock-udp` | local card, tell TJX first |

Views: cockpit and hood.
