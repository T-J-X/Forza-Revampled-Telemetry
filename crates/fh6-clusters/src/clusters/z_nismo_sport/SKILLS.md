# ZNismoSport: skills, tools and reuse

The root [SKILLS.md](../../../../../SKILLS.md) says how to call a skill, an agent or an MCP tool, and holds the GPU lock and build lock rules (section 5); the phase list is in [program/phases/07-cluster-factory/SKILLS.md](../../../../../program/phases/07-cluster-factory/SKILLS.md).

## By step

| Step of CLUSTER_PROMPT.md | Load | What it means for this dash |
|---|---|---|
| Start | `fh6-hmi-design-rules`, `aesthetic`, `fh6-visual-review`, [DESIGN_BAR](../../../../../docs/DESIGN_BAR.md) | Freeze expectations: the RZ34 Sport-mode TFT with the redline at noon, three cowled pods as physical gauges above it. |
| 1. R&D | web search, built-in browser | Start from [RESEARCH.md](RESEARCH.md). Frame the start-up video (PH11) and an owner NISMO start; find a sharp NISMO meter photo (outline or red face, §9 item 6); a night photo of the pods (P9); the US pod order and boost units; the shift-strip fill direction; a primary source for the 6,800 rpm redline and 14.7 psi boost; measure the pod sweep on PH1. Fetch PH1 to PH14 to `D:\FH6\dashes\z_nismo_sport\research\`. |
| 1b. Reuse gate | `kit-and-prebuild-reuse-gate` (`KPR1`–`KPR5`) | Inventory the kit: `pod_crystal_170` usable; `hooded_pod_170` needs a remake (no visor, chrome ring); `crackle_black_paint` not for this car; `dash_top_leatherette` close (check grain scale against PH1). |
| 2. Penpot | Penpot copy from `gpu-lock take --lane penpot`, `driver-glance-and-motion-audit` | Page `07 · ZNismoSport`. Decide RESEARCH.md §9 items 1 (red start at noon), 2 (idle lower right), 4 (pod order: G left, power centre, boost right), 5 (boost face units), 6 (outline or red face), 7 (strip), 8 (centre emblem). |
| 3. ComfyUI | `kit-and-prebuild-reuse-gate` (`KPR8`, `KPR9`), `comfyui-hero-textures` | The pods' face print in the RZ34 style and the dash-top surface (the brief's Phase 6 line), with fine-grain matte in place of crackle. Raw material only in prompts; never ask SDXL for "gauges" or "dials". |
| 4. Blender | `blender-hero-assets` | The visor-topped pod cowl with a dark satin bezel (replaces `hooded_pod_170`), the orange-red pod needle and hub cap (lit and unlit), and the screen's thin frame, three light azimuths each. |
| 5. First build and direction check | `fh6-visual-review` (DC lines), `cold-reviewer` agent, `automotive-hardware-parity` (`AHP1`–`AHP7`, `AHP11`, Retro house rule), `optical-oled-physics-audit` (`OOP1`–`OOP4`, `OOP11`), `driver-glance-and-motion-audit` (`DGM1`, `DGM2`, `DGM8`, `DGM10`, `DGM15`), `design:design-critique` | Real-vs-render sheets against PH1, PH2 and PH5, in both orders. |
| 6. Build | `rust-best-practices`, `rust-skills`, `rust-patterns` | One geometry table; the pods on the `needle` spring, the screen instant; Retro OSD keys parsed when the config changes. |
| 7. Verify | `rust-testing`, `gpu-lock` | Goldens on lavapipe in WSL ([docs/goldens.md](../../../../../docs/goldens.md)); every OSD colour choice keeps gear, speed and strip readable. |
| 8. Product page | `preview-export` | `mockups/ZNismoSport/index.html`. |
| 9. Handover | [HANDOVER_TEMPLATE](../../../../../program/HANDOVER_TEMPLATE.md) | The Retro OSD keys list; departures (pod contents, fixed Sport mode, dropped side gauges). |
| 10. Closing review and panel | all of the above plus `design:accessibility-review`, `rust-review`, `requesting-code-review`, the six panel agents and `review-panel-checker` | Panel hat for the design director: 3B. |

## Reuse from the kit and common/

- Pre-build kit: `pod_crystal_170` (lens reflections over the needle, usable as is); `dash_top_leatherette` (check grain scale); `hooded_pod_170` only until its remake; not `crackle_black_paint`.
- `common::needle_dial` for the three pods (true-black cavity, needle, hub) and the screen tach's needle; `common::bezel` (`over_clear` / `level_alpha`) and `housing::shown`.
- `common::shift` (`ShiftLights`) for the 10-cell strip with the green, yellow, red ramp; `common::hero_gear`, `common::speed` (`TabularSpeed`), `common::label` (`MicroLabel` for the unit legends, `LogoZone`).
- `fh6_kit::anim` (`needle` spring for the pods), `fh6_kit::Hysteresis` (red shift state on at 1.0, off below 0.97; digits).
- Shared kits: `antiglare_matte_grain` over the screen part; `lcd_backlight_mura` (SkylineR34Mfd kit) at very low strength; the NISMO and Z logos in `assets/logos/` only through `LogoZone`.
- `review.rs`; Saira Condensed 600 and 800 and Barlow Semi Condensed 500 in `assets/fonts/`.
- Library gaps named in RESEARCH.md §8: a visor-topped pod cowl (Blender); an orange-red pod needle with black hub cap (Blender); a fine-grain matte black plastic swatch (computed); a TFT cover-glass and pixel-grid swatch (computed, pitch unconfirmed).

## Assets

- Pre-build kit on `main` (sprites) and as masters (surfaces); rebuild with `cargo run --release -p asset-forge -- --lane cloud prebuild z_nismo_sport`.
- Recipe: [z_nismo_sport.rs](../../../../../tools/asset-forge/src/recipes/z_nismo_sport.rs), empty body today.
- Build: `cargo run --release -p asset-forge -- --lane cloud --masters z_nismo_sport build --set z_nismo_sport`, queued with `gpu-lock run --lane cloud`.
- ComfyUI: pod face print and the dash-top surface. Blender: the cowl, needle and hub, the screen frame. Computed: fine-grain plastic, TFT cover glass.
- Masters go to `D:\FH6\dashes\z_nismo_sport\masters\` (Google Drive `FH6 WheelDash v2 - 4K Masters\z_nismo_sport\` is the fallback). Runtime files go to `assets/clusters/z_nismo_sport/` with an `ASSETS.md` row each.

## Penpot

- Page `07 · ZNismoSport` in the master file (see [PENPOT.md](../../../../../docs/design/PENPOT.md)); page and board IDs: not recorded (no board yet).
- Export every board to `D:\FH6\dashes\z_nismo_sport\boards\`.

## Review commands

| Command | Lane |
|---|---|
| `cargo run --release -p preview-export -- --cluster ZNismoSport` | local `gpu.lock` via `gpu-lock run` |
| `cargo test -p fh6-clusters z_nismo_sport` (goldens on lavapipe in WSL) | build lane; lavapipe per `docs/goldens.md` |
| `cargo test -p fh6-clusters --test dash_gates` | build lane, no GPU |
| `VR="cargo run --release -p visual-review --"`; `$VR glance mockups/ZNismoSport/<state>_cockpit.png --anchor cockpit --zone gear:... --zone speed:...` | none (CPU) |
| `$VR unwrap mockups/ZNismoSport/02_mid_cruise.png --anchor cockpit --center 0,10 --radius 180,220` and `$VR annotate --protractor` (redline at noon, idle lower right) | none |
| `$VR tiles ... --zoom 3` on a pod's hub cap, needle and lens (`AHP12`) | none |
| `$VR sheet mockups/references/ZNismoSport/<photo> mockups/ZNismoSport/02_mid_cruise.png@cockpit --labels "real|render"` | none |
| `$VR flash mockups/ZNismoSport/sequence --frames 30-41` (only the strip flashes, nothing red flashes) | none |
| `$VR static`, `$VR motion`, `$VR cvd` | none |
| `$VR sheet` of the `02_mid_cruise` render beside every finished Retro dash (sibling check) | none |
| Live bench: `cargo run --release -p fh6-app --bin FH6_WheelDash -- --demo --cluster ZNismoSport --stats --bench-seconds 60 --bench-out mockups/ZNismoSport/live_bench.md` with `mock-udp` | local card, tell TJX first |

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
