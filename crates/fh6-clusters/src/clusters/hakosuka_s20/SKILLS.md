# HakosukaS20: skills, tools and reuse

Root [SKILLS.md](../../../../../SKILLS.md) says how to call a skill, an agent or an MCP tool, and holds the GPU, cloud and build lock rules (section 5); the phase table is [phase 7 SKILLS.md](../../../../../program/phases/07-cluster-factory/SKILLS.md).

## By step

| Step | Load | What it means for this dash |
|---|---|---|
| Start | `fh6-hmi-design-rules`, `aesthetic`, `fh6-visual-review`, [DESIGN_BAR.md](../../../../../docs/DESIGN_BAR.md) §3 | Freeze expectations: the Retro wish, the period hardware, the OSD colour keys |
| 1. R&D | web search, the built-in browser | Find a sharp front-on KPGC10 dial photo (Zama, the Toyota Automobile Museum, an auction gallery) for the red zone, speedometer range and odometer, needle colour and multiplier legend; confirm which side the tach sits on the KPGC10; find the tell-tale reset mechanism (RESEARCH.md §9) |
| 1b. Reuse gate | `kit-and-prebuild-reuse-gate` (KPR1 to KPR5) | Inventory the six kit items (and why `crackle_black_paint` is out), the family's Barlow atlases, the kit's glass for flat lenses, `common/` |
| 2. Penpot | Penpot MCP through a local copy (`gpu-lock take --lane penpot`), `driver-glance-and-motion-audit` | Board the cowl row, day and night lamp states, the drums, the tell-tale, the four relabelled small dials, the OSD colour choices |
| 3. ComfyUI | `kit-and-prebuild-reuse-gate` (KPR1, KPR4, KPR5, KPR8, KPR9), `comfyui-hero-textures` | Walnut console veneer and black leather-grain PVC (LIBRARY GAP lines); the dial-face print (brief); raw-material prompts only |
| 4. Blender | `kit-and-prebuild-reuse-gate` (KPR4, KPR5), `blender-hero-assets` | Baton needle with hub, tell-tale needle and knob, the figure drums (glTF plus flipbook), the matt printed face swatch; reuse the kit's rings and lamps |
| 5. First build and direction check | `fh6-visual-review` (DC lines, `cold-reviewer`), `automotive-hardware-parity` (AHP1 to AHP7, AHP11, and the Retro rule), `optical-oled-physics-audit` (OOP1 to OOP4, OOP11), `driver-glance-and-motion-audit` (DGM1, DGM2, DGM8, DGM10, DGM15), `design:design-critique` | Real-versus-render against PH1, PH2 and PH4; the Retro sibling sheet |
| 6. Build | `rust-best-practices`, `rust-skills`, `rust-patterns` | Drums through the mesh pass or flipbook, the tell-tale state, lamp falloff, the OSD keys |
| 7. Verify | `rust-testing`, `gpu-lock` | Spring and drum tests; every OSD colour choice readable; goldens on WSL lavapipe |
| 8. Product page | `preview-export` | `mockups/HakosukaS20/index.html` |
| 9. Handover | [HANDOVER_TEMPLATE.md](../../../../../program/HANDOVER_TEMPLATE.md) | Kept parts, departures, the Retro OSD keys |
| 10. Closing review | the four quality-bar skills, `design:design-critique`, `design:accessibility-review`, `rust-review` with `rust-skills`, `requesting-code-review`, the six-lead panel and `review-panel-checker` | Panel hat 3B |

## Reuse from the kit and common/

- `common::needle_dial` (the family's `needleDial` tach) for both big dials and the small dials, lit by the rim-lamp falloff instead of a backlight.
- `common::shift` for the ten jewelled lamps; `common::label` for engraved labels and LogoZone; `common::bezel` rules for the chrome rims over clear pixels (`bezel::over_clear`, `bezel::level_alpha`).
- `fh6_kit::mesh` (glTF pass) for the drums, with a flipbook fallback; `fh6_kit::OpticalGlass` for the flat lenses; `fh6_kit::anim` (`needle`, `snap` for drums, `light` for the tell-tale, `parallax`); `fh6_kit::Hysteresis` for the speed units drum.
- `housing.rs`, `review.rs`.
- Kit lacks (RESEARCH.md §8, LIBRARY GAP lines): walnut console veneer; black leather-grain PVC dash skin; period baton needle with hub; tell-tale needle and reset knob; figure drum set; rim-lamp falloff masks; matt printed dial-face swatch.

## Assets

- Pre-build kit ([manifest.json](../../../../../assets/clusters/hakosuka_s20/prebuild/manifest.json), [PREBUILD.md](../../../../../program/phases/07-cluster-factory/PREBUILD.md)): `worn_steering_wood` (ComfyUI, seed 480002, wood the rings reflect; the wood that shows on this car is the console veneer), `tube_ring_420` (the big dials' chrome ring on a deep tube; step 1 measures the ring width), `small_dial_ring_150` (the small dials; the kit text still says three turned 12°), `jewel_lamp_28_off` and `_on` (the ten lamps), `crackle_black_paint` (for `ZNismoSport` only).
- Recipe: [hakosuka_s20.rs](../../../../../tools/asset-forge/src/recipes/hakosuka_s20.rs), registered and empty.
- Commands (each through `gpu-lock run --lane cloud`):
  - `cargo run --release -p asset-forge -- --lane cloud --masters hakosuka_s20 build --set hakosuka_s20`
  - `cargo run --release -p asset-forge -- --lane cloud prebuild hakosuka_s20`
- Brief's Phase 6 line: Blender for both tubes with rings, faces, needles and hub caps, the drums as real cylinders with printed numerals, the jewelled lamp caps; ComfyUI for the black panel with its wooden insert, the dial-face print and the wood the rings reflect; MSDF atlases for Barlow Semi Condensed 500 and 700.
- Masters go to `D:\FH6\dashes\hakosuka_s20\masters\`; the Drive folder is the fallback.

## Penpot

- Page `07 · HakosukaS20` in the master file; see [PENPOT.md](../../../../../docs/design/PENPOT.md).
- Page and board IDs: not recorded. Write them into [README.md](README.md) and `HANDOVER.md` when made.
- Export the boards to `D:\FH6\dashes\hakosuka_s20\boards\`.

## Review commands

Every cargo command goes through the build lane, for example `"$USERPROFILE/Documents/Dash_Tools/bin/gpu-lock.exe" run --lane build --thread "Build HakosukaS20 dash" --job "dash gates" -- cargo test -p fh6-clusters --test dash_gates`. A command that renders builds first under the build lane, then runs under `gpu.lock`.

| Command | Lock |
|---|---|
| `cargo run --release -p preview-export -- --cluster HakosukaS20` (cockpit) | build lane, then `gpu.lock` |
| `cargo test -p fh6-clusters hakosuka_s20` | build lane, then `gpu.lock` for the golden render |
| `FH6_UPDATE_GOLDEN=1 cargo test -p fh6-clusters --test golden_images hakosuka_s20` in WSL with lavapipe ([goldens.md](../../../../../docs/goldens.md)) | build lane |
| `cargo test -p fh6-clusters --test dash_gates` | build lane only |
| `cargo run --release -p visual-review -- glance mockups/HakosukaS20/02_mid_cruise_cockpit.png --anchor cockpit --zone gear:-100,-140,200,200` (gear drum window at (0, −40), cap 170; add the speed drums' zone from the board's `Geom`) | build lane |
| `cargo run --release -p visual-review -- unwrap mockups/HakosukaS20/02_mid_cruise.png --anchor cockpit --center 290,-20 --radius 150,210 --from 120 --to 420` (the tach at (+290, −20): ticks, red zone, needle and tell-tale) | build lane |
| `cargo run --release -p visual-review -- sheet mockups/HakosukaS20/sequence/frame_39.png mockups/HakosukaS20/sequence/frame_40.png mockups/HakosukaS20/sequence/frame_41.png mockups/HakosukaS20/sequence/frame_42.png --anchor cockpit --region -100,-140,200,200 --title "drum roll"` | build lane |
| `cargo run --release -p visual-review -- flash mockups/HakosukaS20/sequence --frames 30-41` | build lane |
| `cargo run --release -p visual-review -- static mockups/HakosukaS20/01_idle.png mockups/HakosukaS20/02_mid_cruise.png mockups/HakosukaS20/03_redline_strobe.png mockups/HakosukaS20/04_drift_braking.png mockups/HakosukaS20/sequence` (cowls, rims, print under 0.20) | build lane |
| `cargo run --release -p visual-review -- cvd mockups/HakosukaS20/02_mid_cruise.png` (tell-tale told apart by shape, not only colour) | build lane |
| Live bench: `mock-udp --scenario bmw_m4_cs` with `FH6_WheelDash -- --demo --cluster HakosukaS20 --stats --bench-seconds 60 --bench-out mockups/HakosukaS20/live_bench.md`, and once with `--scenario parked` | build lane, then `gpu.lock`; tell TJX first |

Worked forms of every `visual-review` command: [commands.md](../../../../../.claude/skills/fh6-visual-review/references/commands.md).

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
