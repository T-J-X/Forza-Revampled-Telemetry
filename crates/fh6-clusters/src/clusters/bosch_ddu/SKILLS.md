# BoschDdu: skills, tools and reuse

The root [SKILLS.md](../../../../../SKILLS.md) says how to call a skill, an agent or an MCP tool, and holds the GPU and build lock rules (section 5); the phase list is [program/phases/07-cluster-factory/SKILLS.md](../../../../../program/phases/07-cluster-factory/SKILLS.md).

## By step

| Step of CLUSTER_PROMPT.md | Load | What it means for this dash |
|---|---|---|
| Start | `fh6-hmi-design-rules`, `aesthetic`, `fh6-visual-review`, [DESIGN_BAR](../../../../../docs/DESIGN_BAR.md) | Freeze expectations before opening renders. Read `HANDOVER.md` "Frozen expectations" F1 to F10 and E1 to E5: they are this dash's inventory and tolerances. |
| 1. R&D | web search, built-in browser, `research-scout-lead` (agent, for a second read) | `RESEARCH.md` exists. A rework checks its gaps first: no lit race-page photo from BMW, Ferrari or Bosch; housing material read from one press image. Find a straight-on photo of a lit DDU 10 in a car. The race page branch adds rows 8, C and E from the game's race fields. |
| 1b. Reuse gate | `kit-and-prebuild-reuse-gate` (KPR1 to KPR5) | No pre-build kit (PREBUILD.md does not name this dash). Inventory `common/shift.rs`, `common/race.rs`, `common/gball.rs`, the hero library's anodised and LED-cap materials, and the race page's `common/lap.rs` on PR #47. |
| 2. Penpot | Penpot MCP (`gpu-lock take --lane penpot`), `driver-glance-and-motion-audit`, `automotive-hardware-parity` AHP11 | Page `07 · BoschDdu`. Draw the change on the board before any code (TJX's rule). Check 4-digit power fits the ENGINE panel and the logo zone holds a square emblem. |
| 3. ComfyUI | `kit-and-prebuild-reuse-gate` KPR8, KPR9, `comfyui-hero-textures` | Raw-material prompts only (bead-blasted anodised aluminium). The existing macro is `comfyui:bosch_ddu::BEAD_BLAST`, seed 71207; its grain does not show at full frame (critique C7), so a rework needs a surface that reads at 1x. |
| 4. Blender | `blender-hero-assets` | The housing scene in the recipe: no overhead softbox and no HDRI over the black face (sibling note); lens albedo 0.014, roughness 0.22 keep unlit caps dark. The audit says the housing reads as a thin outline: bevel, wall and lens depth must read at full frame. |
| 5. Direction check | `fh6-visual-review` (DC lines), `cold-reviewer`, `automotive-hardware-parity` AHP1 to AHP7 and AHP11, `optical-oled-physics-audit` OOP1 to OOP4 and OOP11, `driver-glance-and-motion-audit` DGM1, DGM2, DGM8, DGM10, DGM15, `design:design-critique` | Reference R1 is Bosch's DDU 10 demonstration page. Key frames: limiter at 29 or 30, strobe 30 to 41, gear change at 42. |
| 6. Build | `rust-best-practices`, `rust-skills`, `rust-patterns` | `mod.rs` keeps the `Geom` zone table, `TopLeds`, the 0.35 s peak hold; `hardware.rs` keeps the procedural housing fallback. |
| 7. Verify | `rust-testing`, `gpu-lock` | Goldens on lavapipe in WSL only ([docs/goldens.md](../../../../../docs/goldens.md)); the parked and dimmed bench (`mock-udp --scenario parked`) because DESIGN_BAR §5.3 names this dash. |
| 8. Product page | `preview-export` | `mockups/BoschDdu/index.html`; the base-hue badge counts the housing's metal (handover request 8). |
| 9. Handover | `program/HANDOVER_TEMPLATE.md` | Append a rework section; keep the old sections as history. |
| 10. Closing review | `fh6-visual-review` V1 to V26, `kit-and-prebuild-reuse-gate`, `automotive-hardware-parity`, `optical-oled-physics-audit`, `driver-glance-and-motion-audit`, `design:design-critique`, `design:accessibility-review`, `rust-review` with `rust-skills`; the six-lead panel (`hmi-design-director` with hat 3B, `hmi-ux-lead`, `research-scout-lead`, `tech-artist-lead`, `rust-systems-lead`, `qa-release-lead`) and `review-panel-checker`, as [panel.md](../../../../../.claude/skills/fh6-visual-review/references/panel.md) says | This dash merged before the panel rule and has never had a panel (`BEFORE_THE_PANEL` in `tests/review_panel_gate.rs`). A rework runs it and takes `bosch_ddu` off that list. |

## Reuse from the kit and common/

- `common/shift.rs` (`ShiftLights`, the limiter strobe and reduced-flash breath): the brow's stage timing and the strobe phase; the module's `TopLeds` is a local 2-6-2 strip (handover request 10 asks for it in `common/`).
- `common/race.rs` (alarm lamps and data tiles): only for a lamp with a packet field behind it (family rule); the race page branch changes its TC and ABS thresholds to 1.0.
- `common/gball.rs` (`GBall`): the G-FORCE ring; the dash steps it locally on a snapped frame (request 1 asks for `GBall::snap`).
- `common/speed.rs` (`TabularSpeed`) and `common/hero_gear.rs` (`HeroGear`): the 0.6 hysteresis and the gear's state colours.
- `common/label.rs` (`MicroLabel`, `LogoZone`): the chin's name and logo zones, following the car's brand and the custom name.
- `housing.rs`: the OSD housing toggle (`housing::shown`).
- `review.rs`: the four review states and the 60-frame sequence; on the race page branch also `RACE_PAGE`, `RACE_STATES` and `Driver::settle_race`.
- `fh6-kit`: `anim.rs` springs, `stack_str.rs` for figures without allocation, `text.rs` tabular figures, the virtual light (request 3 asks for `REST_DEG` and `SWING_DEG` to be exported).
- Library gaps the research or handover name: a shared 2-6-2 strip, zone minimums per family that fit a 7-inch race display (request 5), bloom that honours the painter's clip (request 7), a hero rig option without the overhead softbox (request 11), one source for geometry shared by a recipe and its dash (request 13), a shared lap tracker (race page request 15).

## Assets

- Pre-build kit: none (PREBUILD.md does not name this dash).
- Recipe: [tools/asset-forge/src/recipes/bosch_ddu.rs](../../../../../tools/asset-forge/src/recipes/bosch_ddu.rs) (1203 lines): the ComfyUI bead-blast macro, the Blender housing at three key azimuths, the runtime box filter with a hard fail over the static limits, and the folder's `ASSETS.md`; 13 tests. State: housing build 3 on `main`.
- Commands:
  - `cargo run --release -p asset-forge -- --lane cloud --masters bosch_ddu build --set bosch_ddu`
  - `cargo run --release -p asset-forge -- cloud down` when the batch ends
- Work the brief and research call for: a surface that reads at full frame (the audit and critique C7); real bevel and depth on the housing (audit); lens caps with depth; the brief's carbon twill is replaced by the DDU 10's anodised body (handover, changes from the brief).
- Masters go to `D:\FH6\dashes\bosch_ddu\masters\`; the Drive folder `FH6 WheelDash v2 - 4K Masters\bosch_ddu\` is the fallback.

## Penpot

- Page `07 · BoschDdu`, `b568ed3f-64cd-806f-8008-fd94834f5850`, in the master file "FH6 WheelDash v2 — Design System" (`e7ca6b81-c0d3-8029-8008-fd87488aab8f`).
- Rebuild boards (board v2 in place): `BoschDdu_01_idle` `347e5ae2-9e0b-80b1-8009-036560d2332f`, `BoschDdu_02_mid_cruise` `347e5ae2-9e0b-80b1-8009-036560dcf7e2`, `BoschDdu_03_redline_strobe` `347e5ae2-9e0b-80b1-8009-036560e5a969`, `BoschDdu_04_drift_braking` `347e5ae2-9e0b-80b1-8009-036560ed8d1a`. The `BoschDdu · …` boards on the same page are the v2 dash's, kept for history.
- The race page (PR #47) has no board yet.
- How to write to Penpot: [docs/design/PENPOT.md](../../../../../docs/design/PENPOT.md). Export boards to `D:\FH6\dashes\bosch_ddu\boards\`.

## Review commands

Run from the repo root. `VR` is `cargo run --release -p visual-review --` (CPU, no lock).

| Command | Lock |
|---|---|
| `cargo run --release -p preview-export -- --cluster BoschDdu` (cockpit only; on the race page branch also `race_<state>`) | `gpu.lock` (`gpu-lock run`) |
| `$VR glance mockups/BoschDdu/02_mid_cruise_cockpit.png --anchor cockpit --zone ...` (zones from `Geom`: gear, speed, rpm, power, boost, G) | none |
| `$VR flash mockups/BoschDdu/sequence --frames 30-41` | none |
| `$VR motion mockups/BoschDdu/sequence` | none |
| `$VR static mockups/BoschDdu/01_idle.png ... mockups/BoschDdu/sequence` | none |
| `$VR stretch mockups/BoschDdu/02_mid_cruise.png --view cockpit` | none |
| `$VR cvd mockups/BoschDdu/04_drift_braking.png` | none |
| `$VR blind mockups/BoschDdu --seed <n> --anchor cockpit --mask <logo zone>` | none |
| `cargo test -p fh6-clusters bosch_ddu` | build lane |
| `cargo test -p fh6-clusters --test dash_gates` | build lane (no GPU) |
| `cargo test -p fh6-clusters --test review_panel_gate` | build lane |
| `FH6_UPDATE_GOLDEN=1 cargo test -p fh6-clusters bosch_ddu` on lavapipe in WSL, then twice without it | lavapipe in WSL, no card |
| live bench: `mock-udp --scenario bmw_m4_cs` and `FH6_WheelDash --demo --cluster BoschDdu --stats --bench-seconds 60 --bench-out mockups/BoschDdu/live_bench.md`, plus the same on a ☐ scaffold, plus `--scenario parked` | `gpu.lock` |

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
