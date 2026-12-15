# LiquidMorph: skills, tools and reuse

Root [SKILLS.md](../../../../../SKILLS.md) says how to call a skill, an agent or an MCP tool, and holds the GPU and build lock rules (section 5); the phase table is [program/phases/07-cluster-factory/SKILLS.md](../../../../../program/phases/07-cluster-factory/SKILLS.md).

## By step

| Step of CLUSTER_PROMPT.md | Load | What it means for LiquidMorph |
|---|---|---|
| Start | `fh6-hmi-design-rules`, `aesthetic`, `fh6-visual-review`, [DESIGN_BAR.md](../../../../../docs/DESIGN_BAR.md) | Freeze expectations from the Liquid Glass spec, the Abstract line and colour law, and the `LiquidGlass` goldens |
| 1. R&D | web search, built-in browser, `research-scout-lead` (optional) | Take frames of the WWDC25 323 morph (17:57 to 21:31) and the 219 Dynamics chapter; look for a satellite-drop size ratio in Eggers and Villermaux §3.3; open de Gennes et al. chapter 2 for the puddle height; fetch the 13 references to `D:\FH6\dashes\liquid_morph\references\`; write the maths pre-flight (DGM15) |
| 1b. Reuse gate | `kit-and-prebuild-reuse-gate` (KPR1 to KPR5) | No kit; the `liquid_glass` studio plate (seed 77203) and studio map; the D: `prebuild-worktree` caustic and Young–Laplace masters |
| 2. Penpot | `penpot` MCP (one copy via `gpu-lock take --lane penpot`), `driver-glance-and-motion-audit`, `automotive-hardware-parity` (AHP11) | The row as three bodies and as one; ten drops (Ø34 at 81 px pitch, y −292) and the 817 px thread; the gear drop Ø250 at (0, −30), the speed and power drops 280 × 150 at (±330, −30), the 1100 × 36 channel at y +170; answers to RESEARCH.md §9 items 1 to 9; the four states |
| 3. ComfyUI | `kit-and-prebuild-reuse-gate` (KPR1, KPR4, KPR5, KPR8, KPR9), `comfyui-hero-textures` | The bespoke studio panorama (4096 × 2048, seamless, darker with fewer practicals than the pilot's), raw scene only |
| 4. Blender | `kit-and-prebuild-reuse-gate` (KPR4, KPR5), `blender-hero-assets` | The bespoke studio environment (octahedral 4096², horizon ring, key and far strips, black within 44° of the viewer) through the pilot's recipe; not the brief's baked normal and thickness pair (a baked map cannot follow a merging outline) |
| 5. First build and direction check | `rust-best-practices`, `fh6-visual-review` (DC lines, `cold-reviewer` once), `automotive-hardware-parity` (AHP1 to AHP7, AHP11), `optical-oled-physics-audit` (OOP1 to OOP4, OOP11), `driver-glance-and-motion-audit` (DGM1, DGM2, DGM8, DGM10, DGM15), `design:design-critique` | [optics.md](../../../../../docs/specs/optics.md) §2 (smooth union, materialise, ripple slope limit), §4 (contact), §7 (studio, 44° dark cone) |
| 6. Build | `rust-best-practices`, `rust-skills`, `rust-patterns` | Thirteen pieces in blob groups; the joined/apart state with hysteresis held in `&mut self` |
| 7. Verify | `rust-testing`, `fh6-visual-review` | The tests of AGENTS.md "Done means"; goldens on WSL lavapipe ([goldens.md](../../../../../docs/goldens.md)) |
| 8. Product page | none | `mockups/LiquidMorph/index.html` |
| 9. Handover | none | The departures of RESEARCH.md §9, the braking difference from the family spec, the MODEL break-up |
| 10. Closing review and panel | `fh6-visual-review` (V1 to V26), the four quality-bar skills, `design:design-critique`, `design:accessibility-review`, `rust-review` with `rust-skills`; panel agents `hmi-design-director` (hat 3A), `hmi-ux-lead`, `research-scout-lead`, `tech-artist-lead`, `rust-systems-lead`, `qa-release-lead`, then `review-panel-checker` | [panel.md](../../../../../.claude/skills/fh6-visual-review/references/panel.md) |

## Reuse from the kit and common/

- `fh6_kit::OpticalGlass` and `tokens.optical_glass(&palette)`; `Shape::Blob` (up to 64 pieces, `MAX_BLOB_PIECES`) with the kit's `smooth_union`; `Outline::Capsule` for the thread; `blob_field` blends thickness, bevel and base between pieces.
- `fh6_kit::anim`: `snap` (T 0.102 s) for drops absorbed into the thread, `ribbon` with feed-forward for the channel light, `slow` (T 0.363 s, ζ 0.9) for the g_long low-pass, `parallax` (ω 12) for the outer drops' lean, `fast` for the incoming numeral; the tokens' easing LUTs for the square-root join and two-thirds-power pinch.
- `fh6_kit::Hysteresis`: speed (0.6) and power digits.
- `common::liquid` (`smooth_union`, `neck_half_width`) to check gaps and necks on the CPU; `common::ShiftLights` for the stage logic of the ten drops; `common::ribbon::PathRibbon` for the channel light; `common::VirtualLight` for the light swing; `common::speed::TabularSpeed`, `common::hero_gear::HeroGear`, `common::label` (`micro_label`, `logo_zone`).
- `common::glass_plate` is the legacy slab glass: do not use it.
- Shared files: `assets/clusters/liquid_glass/studio_env.png` and its ComfyUI panorama master; fonts Saira, Saira Condensed and Titillium Web in `assets/fonts`. Not `liquid_light.png`.
- LIBRARY GAP (RESEARCH.md §8): a bespoke ComfyUI studio panorama; a bespoke Blender studio environment; a ray-traced caustic tile for a sapphire dome and a flat-topped puddle at rest and ±25° (Rust on the CPU, as `liquid_glass::caustic`); optionally a Young–Laplace edge table (needs an optics.md addition first). Masters with matching names (`sapphire_caustic_dome_0`, `_m25`, `_p25`, `sapphire_caustic_puddle_0`, `young_laplace_profile`) are on D: under `masters\prebuild-worktree\computed\` but not on `main`: check them before use.

## Assets

- Pre-build kit: none. PREBUILD.md lists this dash among those that reuse the `liquid_glass` studio plate (seed 77203), and says its drops are optical glass that the kit computes from the outline.
- Recipe: [liquid_morph.rs](../../../../../tools/asset-forge/src/recipes/liquid_morph.rs), registered and empty (11 lines).
- Build: `cargo run --release -p asset-forge -- --lane cloud --masters liquid_morph build --set liquid_morph`, queued with `gpu-lock run --lane cloud`. No `prebuild` kit exists for this dash.
- ComfyUI: the studio panorama. Blender: the studio environment. CPU: the caustic tile. All are environment, caustic and normal data only: no texture inside the glass.
- Masters go to `D:\FH6\dashes\liquid_morph\masters\`; Google Drive `FH6 WheelDash v2 - 4K Masters\liquid_morph\` is the fallback.

## Penpot

Page `07 · LiquidMorph` in the master file ([PENPOT.md](../../../../../docs/design/PENPOT.md)), with the row as one body and as three (the brief asks for both). Page and board IDs: not recorded (no board yet). Export boards to `D:\FH6\dashes\liquid_morph\boards\`.

## Review commands

All from the repo root. Cargo commands go through `gpu-lock run --lane build`; renders also need `gpu.lock`.

| Command | Lock |
|---|---|
| `cargo run --release -p preview-export -- --cluster LiquidMorph` (cockpit only) | build lane, then `gpu.lock` |
| `cargo test -p fh6-clusters liquid_morph` | build lane; `gpu.lock` on the card; goldens written only on WSL lavapipe |
| `cargo test -p fh6-clusters --test dash_gates` | build lane only |
| `cargo run --release -p visual-review -- glance mockups/LiquidMorph/02_mid_cruise_cockpit.png --anchor cockpit` (numerals through the glass pass the blur gate) | build lane (CPU only) |
| `cargo run --release -p visual-review -- stretch mockups/LiquidMorph/02_mid_cruise.png --view cockpit` (no grey smudge) | build lane |
| `cargo run --release -p visual-review -- flash mockups/LiquidMorph/sequence --frames 30-41` (the thread only) | build lane |
| `cargo run --release -p visual-review -- motion mockups/LiquidMorph/sequence` (no join flicker, the break-up) | build lane |
| `visual-review sheet` with `mockups/LiquidMorph/sequence/frame_{39..50}.png` (the thread breaking at the upshift) | build lane |
| `visual-review static` over `mockups/LiquidMorph/0[1-4]_*.png` and `mockups/LiquidMorph/sequence` | build lane |
| `visual-review sheet` of `02_mid_cruise` beside `LiquidGlass`, `VisionPetals`, `KineticLiquidMetal` and the finished Abstract dashes | build lane |
| Live bench with `mock-udp --scenario bmw_m4_cs`, a scaffold baseline and the `parked` scenario (`--bench-out mockups/LiquidMorph/live_bench.md`) | `gpu.lock`; tell TJX first |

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
