# T50Floodlit: skills, tools and reuse

Root [SKILLS.md](../../../../../SKILLS.md) says how to call a skill, an agent or an MCP tool, and holds the GPU, cloud and build lock rules (section 5); the phase table is [phase 7 SKILLS.md](../../../../../program/phases/07-cluster-factory/SKILLS.md).

## By step

| Step | Load | What it means for this dash |
|---|---|---|
| Start | `fh6-hmi-design-rules`, `aesthetic`, `fh6-visual-review`, [DESIGN_BAR.md](../../../../../docs/DESIGN_BAR.md) | Freeze expectations: the Hypercar line (machined, seen working), the family's one-light rule, the shadow maths |
| 1. R&D | web search, the built-in browser | Open photo 1 of RESEARCH.md §2 (Top Gear's rev-counter close-up) first, then photos 2 to 9, and record the face, numerals, end numeral, red zone, needle colour, lamp count and place; find a night drive and a start-up video; check the T.33 as a second GMA reference |
| 1b. Reuse gate | `kit-and-prebuild-reuse-gate` (KPR1 to KPR5) | Inventory the five kit items, the shared `jewel_lamp_28_*`, `polished_steel_matcap`, `brushed_steel_linear`, the kit and `common/` |
| 2. Penpot | Penpot MCP through a local copy (`gpu-lock take --lane penpot`), `driver-glance-and-motion-audit` | Board the mirrored layout, the lamp height trade (RESEARCH.md §4: H 80, 160, 240 px), the strip placement (hood brow or straight strip, §7), the pane pages, the four states and the shadow motion notes |
| 3. ComfyUI | `kit-and-prebuild-reuse-gate` (KPR1, KPR4, KPR5, KPR8, KPR9), `comfyui-hero-textures` | The kit has no ComfyUI texture: make the black alcantara or suede for the hood underside (LIBRARY GAP) and vet it at 1:1 |
| 4. Blender | `kit-and-prebuild-reuse-gate` (KPR4, KPR5), `blender-hero-assets` | The dial lit by each flood lamp alone, the hooded lamps, the milled needle and its shadow mask, the orange lens (LIBRARY GAP lines) |
| 5. First build and direction check | `fh6-visual-review` (DC lines, `cold-reviewer`), `automotive-hardware-parity` (AHP1 to AHP7, AHP11), `optical-oled-physics-audit` (OOP1 to OOP4, OOP11), `driver-glance-and-motion-audit` (DGM1, DGM2, DGM8, DGM10, DGM15), `design:design-critique` | Real-versus-render sheets against photo 1; the sibling sheet of finished Hypercar dashes |
| 6. Build | `rust-best-practices`, `rust-skills`, `rust-patterns` | Shadow projection per lamp, lamp-mix of the two light plates, needle feed-forward from `rpm_rate` |
| 7. Verify | `rust-testing`, `gpu-lock` | Maths tests; contrast gate at 6 o'clock with the lamps at their dimmest; goldens on WSL lavapipe; parked GPU cost |
| 8. Product page | `preview-export` | `mockups/T50Floodlit/index.html` |
| 9. Handover | [HANDOVER_TEMPLATE.md](../../../../../program/HANDOVER_TEMPLATE.md) | Kept parts, departures, the needle-colour and lamp OSD keys |
| 10. Closing review | the four quality-bar skills, `design:design-critique`, `design:accessibility-review`, `rust-review` with `rust-skills`, `requesting-code-review`, the six-lead panel and `review-panel-checker` | Panel hat 3B |

## Reuse from the kit and common/

- `common::needle_dial` (the Classic Analog `needleDial` tach: true-black cavity, needle) as the base of the rev counter, with the floodlit lighting replacing its own light.
- `common::shift` for the ten-lamp strip and its strobe; `common::hero_gear` for the gear on the cap; `common::speed` for the tabular speed in the open sector; `common::gball` for the G-ball pane; `common::label` for MicroLabel and LogoZone (the maker's plate zone); `common::bezel` for the thin polished bezel rules (`bezel::over_clear` or `bezel::level_alpha` over transparent pixels).
- `fh6_kit::anim` (`needle` spring with feed-forward, `gBall` spring), `fh6_kit::shape` for the two shadow shapes of at most 8 segments each.
- `housing.rs` (the OSD housing toggle, `housing::shown`), `review.rs` (states and sequence).
- Kit lacks (RESEARCH.md §8, LIBRARY GAP lines): per-lamp lit renders of the dial, ring and cap; the hooded flood lamp; the milled aluminium needle with its silhouette mask; the orange warning lens; a bespoke ComfyUI texture; optionally the aluminium rotary switch. The kit's sprites are lit by the hero rig's key light, not by the two lamps.

## Assets

- Pre-build kit ([manifest.json](../../../../../assets/clusters/t50_floodlit/prebuild/manifest.json), [PREBUILD.md](../../../../../program/phases/07-cluster-factory/PREBUILD.md)): `spun_aluminium_chapter` (Blender disc, the chapter ring's brushing), `carbon_twill_pane_frame` (Blender tile, the pane frames), `dial_ring_480` (496 px, the thin polished bezel over a satin spun chapter blank, no numerals), `centre_cap_200` (212 px, the spun-turned cap), `leather_binnacle_black` (computed, the binnacle surround).
- Shared: `jewel_lamp_28_off` and `_on` (HakosukaS20) for the strip lamps; `polished_steel_matcap` (PaganiHorologerie); `brushed_steel_linear` (BugattiTourbillon).
- Recipe: [t50_floodlit.rs](../../../../../tools/asset-forge/src/recipes/t50_floodlit.rs), registered and empty.
- Commands (each through `gpu-lock run --lane cloud`):
  - `cargo run --release -p asset-forge -- --lane cloud --masters t50_floodlit build --set t50_floodlit`
  - `cargo run --release -p asset-forge -- --lane cloud prebuild t50_floodlit`
- Blender (brief): the dial as real parts (satin aluminium chapter ring with engraved, paint-filled numerals; matt centre; needle and cap machined from solid; two hooded lamps; thin polished bezel), rendered once per lamp so the app can mix each lamp's brightness and colour. ComfyUI (brief): fine circular brushing, a leather-wrapped binnacle surround, the carbon weave of the pane frames; the kit covers these with Blender and computed surfaces, so the bespoke ComfyUI asset is the hood-underside suede.
- Masters go to `D:\FH6\dashes\t50_floodlit\masters\`; the Drive folder is the fallback.

## Penpot

- Page `07 · T50Floodlit` in the master file; see [PENPOT.md](../../../../../docs/design/PENPOT.md).
- Page and board IDs: not recorded. Write them into [README.md](README.md) and `HANDOVER.md` when made.
- Export the boards to `D:\FH6\dashes\t50_floodlit\boards\`.

## Review commands

Every cargo command goes through the build lane, for example `"$USERPROFILE/Documents/Dash_Tools/bin/gpu-lock.exe" run --lane build --thread "Build T50Floodlit dash" --job "dash gates" -- cargo test -p fh6-clusters --test dash_gates`. A command that renders builds first under the build lane, then runs under `gpu.lock`.

| Command | Lock |
|---|---|
| `cargo run --release -p preview-export -- --cluster T50Floodlit` (cockpit) | build lane, then `gpu.lock` |
| `cargo test -p fh6-clusters t50_floodlit` | build lane, then `gpu.lock` for the golden render |
| `FH6_UPDATE_GOLDEN=1 cargo test -p fh6-clusters --test golden_images t50_floodlit` in WSL with lavapipe ([goldens.md](../../../../../docs/goldens.md)) | build lane |
| `cargo test -p fh6-clusters --test dash_gates` | build lane only |
| `cargo run --release -p visual-review -- glance mockups/T50Floodlit/02_mid_cruise_cockpit.png --anchor cockpit --zone gear:-100,-110,200,200` (the Ø200 cap at (0, −10); add the speed zone from the board's `Geom`) | build lane |
| `cargo run --release -p visual-review -- unwrap mockups/T50Floodlit/02_mid_cruise.png --anchor cockpit --center 0,-10 --radius 180,240 --from 120 --to 420` (ticks, numerals, needle and shadows on the ring) | build lane |
| `cargo run --release -p visual-review -- stretch mockups/T50Floodlit/01_idle.png --view cockpit` (the dark lower dial at idle) | build lane |
| `cargo run --release -p visual-review -- flash mockups/T50Floodlit/sequence --frames 30-41` | build lane |
| `cargo run --release -p visual-review -- static mockups/T50Floodlit/01_idle.png mockups/T50Floodlit/02_mid_cruise.png mockups/T50Floodlit/03_redline_strobe.png mockups/T50Floodlit/04_drift_braking.png mockups/T50Floodlit/sequence` | build lane |
| `cargo run --release -p visual-review -- cvd mockups/T50Floodlit/03_redline_strobe.png` (shift cue by strip length and needle, not lamp colour alone) | build lane |
| Live bench: `mock-udp --scenario bmw_m4_cs` with `FH6_WheelDash -- --demo --cluster T50Floodlit --stats --bench-seconds 60 --bench-out mockups/T50Floodlit/live_bench.md`, and once with `--scenario parked` | build lane, then `gpu.lock`; tell TJX first |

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
