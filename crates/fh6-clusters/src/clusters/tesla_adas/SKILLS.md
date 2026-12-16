# TeslaAdas: skills, tools and reuse

The root [SKILLS.md](../../../../../SKILLS.md) says how to call a skill, an agent or an MCP tool, and holds the GPU and build lock rules (section 5); the phase list is [program/phases/07-cluster-factory/SKILLS.md](../../../../../program/phases/07-cluster-factory/SKILLS.md).

## By step

| Step of CLUSTER_PROMPT.md | Load | What it means for this dash |
|---|---|---|
| Start | `fh6-hmi-design-rules`, `aesthetic`, `fh6-visual-review`, [DESIGN_BAR](../../../../../docs/DESIGN_BAR.md) | Freeze expectations first. `HANDOVER.md` "Frozen expectations" holds the 18-line feature inventory with tolerances (layout fractions from R1, path width, parked view, Japan lines). |
| 1. R&D | web search, built-in browser, `research-scout-lead` | `RESEARCH.md` exists. Open gaps: positions from two 600 × 310 manual illustrations and one press photo, no straight-on panel photo; the in-car typeface; the colours as hex. Spring 2026's studio-lit car model (2026.14) is the newest Tesla reference for the car's look. |
| 1b. Reuse gate | `kit-and-prebuild-reuse-gate` (KPR1 to KPR5) | No pre-build kit (PREBUILD.md does not name this dash). Inventory `common/adas_road.rs` (four constants used), `fh6-kit` `perspective.rs` and `mesh.rs`, `common/shift.rs`, `common/hero_gear.rs`, `common/gball.rs`. |
| 2. Penpot | Penpot MCP (`gpu-lock take --lane penpot`), `driver-glance-and-motion-audit`, `automotive-hardware-parity` AHP11 | Page `07 · TeslaAdas`. The rework's states (driving line, brake cue, kerb, puddle, grip, lap timer) are not on the board yet. Check 4-digit power and a square emblem in the left card's logo zone. |
| 3. ComfyUI | `kit-and-prebuild-reuse-gate` KPR8, KPR9, `comfyui-hero-textures` | The `night` job's plate is used as a light card in Blender, not drawn (`tunnel_lights.png` ships unused). The audit asks for a road with a surface and a horizon: a road surface or environment plate that stays under the scene's luminance cap. |
| 4. Blender | `blender-hero-assets` | The `ego`, `parked` and `traffic` jobs: the audit sees an untextured box and toy traffic. Model detail, paint and glass that read at full frame; render without a shadow catcher (sibling note). |
| 5. Direction check | `fh6-visual-review` (DC lines), `cold-reviewer`, `automotive-hardware-parity` AHP1 to AHP7 and AHP11, `optical-oled-physics-audit` OOP1 to OOP4 and OOP11, `driver-glance-and-motion-audit` DGM1, DGM2, DGM8, DGM10, DGM15, `design:design-critique` | References R1 (driving layout), R2 (parked), R3 (FSD v14 car). Judge the cockpit on `<state>_cockpit.png`, never over black (sibling note). |
| 6. Build | `rust-best-practices`, `rust-skills`, `rust-patterns` | `mod.rs` (zone tables, pills, card, column) and `scene.rs` (road, traffic, car images, the rework's features). Keep the bit-identical-at-zero property of the rework fields. |
| 7. Verify | `rust-testing`, `gpu-lock` | Goldens on lavapipe in WSL only ([docs/goldens.md](../../../../../docs/goldens.md)); a card A/B with every rework feature forced on (check C item); parked and dimmed bench. |
| 8. Product page | `preview-export` | The lede was empty because README writes "**What it is:**" and the tool looks for "## What it is" (panel finding). |
| 9. Handover | `program/HANDOVER_TEMPLATE.md` | Append a rework section; keep the rebuild and telemetry-rework sections. |
| 10. Closing review | `fh6-visual-review` V1 to V26, the four quality-bar skills, `design:design-critique`, `design:accessibility-review`, `rust-review` with `rust-skills`; the six-lead panel (`hmi-design-director` with hat 3D, `hmi-ux-lead`, `research-scout-lead`, `tech-artist-lead`, `rust-systems-lead`, `qa-release-lead`) and `review-panel-checker`, per [panel.md](../../../../../.claude/skills/fh6-visual-review/references/panel.md) | The panel ran once on the telemetry rework (8006364). A visual rework needs its own panel. |

## Reuse from the kit and common/

- `fh6-kit` `perspective.rs` (pinhole camera, road-curvature model): the fixed chase camera (3.2 m up, 7.2 m behind, 16° down) and the road.
- `fh6-kit` `mesh.rs`: the glTF mesh pass, if the rework moves from sprite atlases to real meshes; the brief named glTF cars and the family spec names them for Phase 6.
- `fh6-kit` `text.rs` `Fonts::preload_text`: added by this dash for the Japanese glyphs; keep every drawn string inside its constant.
- `common/adas_road.rs`: `EGO_Z`, `LANE_WIDTH`, `MAX_DT`, `MIN_CURVE_SPEED` (request 2: the rest is unused).
- `common/shift.rs` (`ShiftLights`, `Strobe::LIMITER`): the 16 pills and reduced-flash; request 7 asks the strobe to open on its on phase.
- `common/hero_gear.rs`, `common/speed.rs`, `common/gball.rs`, `common/label.rs` (`LogoZone`): gear pop, speed, Track Mode G-meter, logo and custom name.
- `housing.rs` and `review.rs`: the housing toggle and the review states.
- Library gaps the handover names: a perspective image paint for road text (request 3); a note on the 8-bit premultiplied resolve and dark overlays (request 4); `lights_only` moved into asset-forge `img` (request 5); an OSD label and switch for simulated traffic (request 1).

## Assets

- Pre-build kit: none (PREBUILD.md does not name this dash).
- Recipe: [tools/asset-forge/src/recipes/tesla_adas.rs](../../../../../tools/asset-forge/src/recipes/tesla_adas.rs) (1174 lines): jobs `font`, `night`, `ego` (11 yaws with glow and brake-lamp passes), `parked`, `traffic` (three bodies at four elevations and five headings), the atlases and the folder's `ASSETS.md`. State: the third cloud run's car images (neutral glass reflections).
- Commands:
  - `cargo run --release -p asset-forge -- --lane cloud --masters tesla_adas build --set tesla_adas`
  - `cargo run --release -p asset-forge -- cloud down` when the batch ends
- Work the brief, research and audit call for: car models with real detail and paint (the audit; R3 and 2026.14's studio-lit model); a road surface with depth and a horizon that stays a dim pool (the audit, the direction check's pool of light); traffic masters at the size drawn, not upscaled 1.4x (panel finding); 16-bit masters (panel finding).
- Masters go to `D:\FH6\dashes\tesla_adas\masters\`; the Drive folder `FH6 WheelDash v2 - 4K Masters\tesla_adas\` is the fallback.

## Penpot

- Page `07 · TeslaAdas`, `b568ed3f-64cd-806f-8008-fd974581b17e`, file `e7ca6b81-c0d3-8029-8008-fd87488aab8f`.
- Boards: cockpit 1 idle `347e5ae2-9e0b-80b1-8009-0355cb14872f`, cockpit 2 cruise `347e5ae2-9e0b-80b1-8009-035605af3009`, cockpit 3 redline `347e5ae2-9e0b-80b1-8009-03562540c162`, cockpit 4 drift-braking `347e5ae2-9e0b-80b1-8009-0356659edb39`, hood 1 idle `347e5ae2-9e0b-80b1-8009-035681f73b9f`, hood 2 cruise `347e5ae2-9e0b-80b1-8009-0356855632f5`, hood 3 redline `347e5ae2-9e0b-80b1-8009-03568907d954`, hood 4 drift-braking `347e5ae2-9e0b-80b1-8009-03568caa256e`.
- How to write to Penpot: [docs/design/PENPOT.md](../../../../../docs/design/PENPOT.md). Export boards to `D:\FH6\dashes\tesla_adas\boards\` (earlier exports went to Drive `tesla_adas/boards/`).

## Review commands

Run from the repo root. `VR` is `cargo run --release -p visual-review --` (CPU, no lock). Run each in both views (`hood_<state>` files for the hood).

| Command | Lock |
|---|---|
| `cargo run --release -p preview-export -- --cluster TeslaAdas` | `gpu.lock` (`gpu-lock run`) |
| `$VR glance mockups/TeslaAdas/02_mid_cruise_cockpit.png --anchor cockpit --zone ...` and `$VR glance mockups/TeslaAdas/hood_02_mid_cruise.png --anchor hood --zone ...` | none |
| `$VR flash mockups/TeslaAdas/sequence --frames 30-41` | none |
| `$VR motion mockups/TeslaAdas/sequence` | none |
| `$VR static` over the four states of each view and the sequence | none |
| `$VR stretch mockups/TeslaAdas/03_redline_strobe.png` and `04_drift_braking.png` (the panel found light outside the envelope there) | none |
| `$VR cvd mockups/TeslaAdas/04_drift_braking.png` | none |
| `$VR blind mockups/TeslaAdas --seed <n> --anchor cockpit --mask <logo zone>` (mask the logo in every glance frame) | none |
| `cargo test -p fh6-clusters tesla_adas` | build lane |
| `cargo test -p fh6-clusters --test dash_gates` (includes "wet race on the kerb") | build lane (no GPU) |
| `FH6_UPDATE_GOLDEN=1 cargo test -p fh6-clusters tesla_adas` on lavapipe in WSL, then twice without it | lavapipe in WSL, no card |
| live bench: `mock-udp --scenario bmw_m4_cs` and `FH6_WheelDash --demo --cluster TeslaAdas --stats --bench-seconds 60 --bench-out mockups/TeslaAdas/live_bench.md`, plus a ☐ scaffold, plus `--scenario parked` | `gpu.lock` |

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
