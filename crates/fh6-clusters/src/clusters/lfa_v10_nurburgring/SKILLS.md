# LfaV10Nurburgring: skills, tools and reuse

Root [SKILLS.md](../../../../../SKILLS.md) says how to call a skill, an agent or an MCP tool, and holds the GPU, cloud and build lock rules (section 5); the phase table is [phase 7 SKILLS.md](../../../../../program/phases/07-cluster-factory/SKILLS.md).

## By step

| Step | Load | What it means for this dash |
|---|---|---|
| Start | `fh6-hmi-design-rules`, `aesthetic`, `fh6-visual-review`, [DESIGN_BAR.md](../../../../../docs/DESIGN_BAR.md) | Freeze expectations: a recreation an owner recognises; the house rules that outrank the real meter (steady red, strip-only strobe) |
| 1. R&D | web search, the built-in browser | Re-read the owner's manual pages 57 to 72 directly (the note read them through a summary); frame-step an owner video at 30 fps or better for the start-up, the menu slide and the mode change; find NORMAL and WET face photos; measure the ring slots on a close photo; confirm the LFA idle rpm |
| 1b. Reuse gate | `kit-and-prebuild-reuse-gate` (KPR1 to KPR5) | Inventory `spun_titanium`, `titanium_ring_480`, the car-logo set, the kit and `common/` |
| 2. Penpot | Penpot MCP through a local copy (`gpu-lock take --lane penpot`), `driver-glance-and-motion-audit` | Board the SPORT and AUTO faces from photos 1 to 3, the centre stack, the side arcs with their replacements, the Rev Indicator stages, the red band, the ghost, the menu slide |
| 3. ComfyUI | `kit-and-prebuild-reuse-gate` (KPR1, KPR4, KPR5, KPR8, KPR9), `comfyui-hero-textures` | The brief calls everything but the ring procedural; choose at the reuse gate the bespoke ComfyUI asset the exit criteria need, or report the line with its reason |
| 4. Blender | `kit-and-prebuild-reuse-gate` (KPR4, KPR5), `blender-hero-assets` | The ring re-rendered with 12 through-slots and its slot mask; a `satin_champagne_aluminium` swatch to compare with `spun_titanium` (LIBRARY GAP lines) |
| 5. First build and direction check | `fh6-visual-review` (DC lines, `cold-reviewer`), `automotive-hardware-parity` (AHP1 to AHP7, AHP11), `optical-oled-physics-audit` (OOP1 to OOP4, OOP11), `driver-glance-and-motion-audit` (DGM1, DGM2, DGM8, DGM10, DGM15), `design:design-critique` | Real-versus-render sheets against photos 1 and 3, in both orders; the Supercar sibling sheet |
| 6. Build | `rust-best-practices`, `rust-skills`, `rust-patterns` | Two scale laws, the ghost state, the stage fills, the learned peak-power rpm, the OSD slide |
| 7. Verify | `rust-testing`, `gpu-lock` | Scale tests across rev ranges; flash audit (red band steady); goldens on WSL lavapipe |
| 8. Product page | `preview-export` | `mockups/LfaV10Nurburgring/index.html` |
| 9. Handover | [HANDOVER_TEMPLATE.md](../../../../../program/HANDOVER_TEMPLATE.md) | The feature inventory, every departure, the dropped brief inventions |
| 10. Closing review | the four quality-bar skills, `design:design-critique`, `design:accessibility-review`, `rust-review` with `rust-skills`, `requesting-code-review`, the six-lead panel and `review-panel-checker` | Panel hat 3B; the research scout checks the feature inventory against the render |

## Reuse from the kit and common/

- `common::needle_dial` as a base for the round dial only where it fits the LFA's hubless TFT face; the LFA has no pivot or hub (RESEARCH.md R9).
- `common::shift` for the strip (the ring's lit slots or a shelf); `common::speed` for the centre stack's speed; `common::hero_gear` for the gear; `common::label` for the mode pill, the unit label and LogoZone; `common::tyre_slip` (TyreSlipQuad) as a base for the four-corner tyre figure on the real meter's car icon.
- `fh6_kit::logo` (`CarLogo`) for the start-up and shut-down logo.
- `fh6_kit::anim` (a needle spring with feed-forward from `Signals::rpm_rate`; RESEARCH.md §4.2 recommends ω 60 rad/s, ζ 0.9) and `fh6_kit::Hysteresis` for the red band (on at the red zone, off 150 rpm below).
- `housing.rs`, `review.rs`.
- Kit lacks (RESEARCH.md §8, LIBRARY GAP lines): the 480 px ring with 12 through-slots at 30° and a slot alpha mask; a `satin_champagne_aluminium` swatch.

## Assets

- Pre-build kit ([manifest.json](../../../../../assets/clusters/lfa_v10_nurburgring/prebuild/manifest.json), [PREBUILD.md](../../../../../program/phases/07-cluster-factory/PREBUILD.md)): `spun_titanium` (Blender disc, 4096², the ring's circular grain and tangential anisotropy), `titanium_ring_480` (496 px at 1:1, rest key −135° and swing keys −160° and −110°; the floating 480 px ring, 24 px wide, r_in 216, no face or pivot; RESEARCH.md finds the 24 px width matches the photos).
- Recipe: [lfa_v10_nurburgring.rs](../../../../../tools/asset-forge/src/recipes/lfa_v10_nurburgring.rs), registered and empty.
- Commands (each through `gpu-lock run --lane cloud`):
  - `cargo run --release -p asset-forge -- --lane cloud --masters lfa_v10_nurburgring build --set lfa_v10_nurburgring`
  - `cargo run --release -p asset-forge -- --lane cloud prebuild lfa_v10_nurburgring`
- Brief's Phase 6 line: circular-grain brushed titanium with a tangential anisotropy map (conic-banding fallback); MSDF atlases for Saira Condensed 500, 700 and 800, Barlow Semi Condensed, Titillium Web and Michroma; the brand crest in mono white; everything else procedural. RESEARCH.md §9 item 6 asks step 1 to compare regular-width faces against the real upright numerals.
- Masters go to `D:\FH6\dashes\lfa_v10_nurburgring\masters\`; the Drive folder is the fallback.

## Penpot

- Page `07 · LfaV10Nurburgring` in the master file; see [PENPOT.md](../../../../../docs/design/PENPOT.md).
- Page and board IDs: not recorded. Write them into [README.md](README.md) and `HANDOVER.md` when made.
- Export the boards to `D:\FH6\dashes\lfa_v10_nurburgring\boards\`.

## Review commands

Every cargo command goes through the build lane, for example `"$USERPROFILE/Documents/Dash_Tools/bin/gpu-lock.exe" run --lane build --thread "Build LfaV10Nurburgring dash" --job "dash gates" -- cargo test -p fh6-clusters --test dash_gates`. A command that renders builds first under the build lane, then runs under `gpu.lock`.

| Command | Lock |
|---|---|
| `cargo run --release -p preview-export -- --cluster LfaV10Nurburgring` (cockpit) | build lane, then `gpu.lock` |
| `cargo test -p fh6-clusters lfa_v10_nurburgring` | build lane, then `gpu.lock` for the golden render |
| `FH6_UPDATE_GOLDEN=1 cargo test -p fh6-clusters --test golden_images lfa_v10_nurburgring` in WSL with lavapipe ([goldens.md](../../../../../docs/goldens.md)) | build lane |
| `cargo test -p fh6-clusters --test dash_gates` | build lane only |
| `cargo run --release -p visual-review -- sheet` with the real photo and `mockups/LfaV10Nurburgring/02_mid_cruise.png@cockpit`, labels "real\|render", and again with `--blur 8` | build lane |
| `cargo run --release -p visual-review -- unwrap mockups/LfaV10Nurburgring/02_mid_cruise.png --anchor cockpit` with `--center` and `--radius` from the board's ring (count the 12 slots and read the scale angles) | build lane |
| `cargo run --release -p visual-review -- glance mockups/LfaV10Nurburgring/02_mid_cruise_cockpit.png --anchor cockpit` with the gear and speed zones of the centre stack from the board's `Geom` | build lane |
| `cargo run --release -p visual-review -- flash mockups/LfaV10Nurburgring/sequence --frames 30-41` (red band steady) | build lane |
| `cargo run --release -p visual-review -- static mockups/LfaV10Nurburgring/01_idle.png mockups/LfaV10Nurburgring/02_mid_cruise.png mockups/LfaV10Nurburgring/03_redline_strobe.png mockups/LfaV10Nurburgring/04_drift_braking.png mockups/LfaV10Nurburgring/sequence` | build lane |
| `cargo run --release -p visual-review -- cvd mockups/LfaV10Nurburgring/03_redline_strobe.png` (stages also shown by arc length) | build lane |
| `cargo run --release -p preview-export -- --osd` (the dash in the OSD carousel and the ring's slide) | build lane, then `gpu.lock` |
| Live bench: `mock-udp --scenario bmw_m4_cs` with `FH6_WheelDash -- --demo --cluster LfaV10Nurburgring --stats --bench-seconds 60 --bench-out mockups/LfaV10Nurburgring/live_bench.md`, and once with `--scenario parked` | build lane, then `gpu.lock`; tell TJX first |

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
