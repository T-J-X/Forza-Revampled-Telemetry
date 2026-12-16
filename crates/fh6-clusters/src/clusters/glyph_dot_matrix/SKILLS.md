# GlyphDotMatrix: skills, tools and reuse

Root [SKILLS.md](../../../../../SKILLS.md) says how to call a skill, an agent or an MCP tool, and holds the GPU and build lock rules (section 5); the phase table is [program/phases/07-cluster-factory/SKILLS.md](../../../../../program/phases/07-cluster-factory/SKILLS.md).

## By step

| Step of CLUSTER_PROMPT.md | Load | What it means for GlyphDotMatrix |
|---|---|---|
| Start | `fh6-hmi-design-rules`, `aesthetic`, `fh6-visual-review`, [DESIGN_BAR.md](../../../../../docs/DESIGN_BAR.md) | Freeze expectations from the Modern Digital spec, the Retro wish and Retro rule (§3), and the `Gt7HoodPro` and `RetroCyber` goldens |
| 1. R&D | web search, built-in browser, `research-scout-lead` (optional) | Read the HP 1986 Optoelectronics catalogue for the HDSP-2000 dot size and pitch; the Kingbright TA07 datasheet; the Glyph Matrix diameter and pitch (B11); convert 635 nm and 583 nm to sRGB with the CIE 1931 tables; read the ghosting sources; fetch refs 6 to 17 of RESEARCH.md §2 to `D:\FH6\dashes\glyph_dot_matrix\references\`; look for a Penpot page from before 2026-11-27; read the v1 code at `21e8a06` |
| 1b. Reuse gate | `kit-and-prebuild-reuse-gate` (KPR1 to KPR5) | No kit on `main`; check `shift_led_32_off` / `shift_led_32_on` and `antiglare_matte_grain` (SimPitWall kit) and the D: `prebuild-worktree` filter and halo maps |
| 2. Penpot | `penpot` MCP (one copy via `gpu-lock take --lane penpot`), `driver-glance-and-motion-audit`, `automotive-hardware-parity` (AHP11) | Board the gear cell (5 × 7 on 30 px), speed cells (16 px), the 64 × 3 bar (18 px pitch, 1,152 px), the 11 super-dots, the dyno at ≤ 30% luminance, the filter and wells; answer RESEARCH.md §9 items 1 to 10 (dot ratio per element, super-dots 30 or 32 px, period colours against the family's violet `shift`) |
| 3. ComfyUI | `kit-and-prebuild-reuse-gate` (KPR1, KPR4, KPR5, KPR8, KPR9), `comfyui-hero-textures` | The scratch layer of the contrast filter sheet (RESEARCH.md §8), raw material only; vet at 1:1 |
| 4. Blender | `kit-and-prebuild-reuse-gate` (KPR4, KPR5), `blender-hero-assets` | The LIBRARY GAP parts: the domed LED lens in a black well (30 px and 16 / 18 px, off and on), the black module face with recessed wells, the louvred filter, one lit lens rendered and reduced to a radial halo table |
| 5. First build and direction check | `rust-best-practices`, `fh6-visual-review` (DC lines, `cold-reviewer` once), `automotive-hardware-parity` (AHP1 to AHP7, AHP11), `optical-oled-physics-audit` (OOP1 to OOP4, OOP11), `driver-glance-and-motion-audit` (DGM1, DGM2, DGM8, DGM10, DGM15), `design:design-critique` | Check moiré at 1:1 on even pitches; real-vs-render sheet against a lit 5 × 7 or 8 × 8 module photo |
| 6. Build | `rust-best-practices`, `rust-skills`, `rust-patterns` | Original 5 × 7 glyph bitmaps as Rust consts; two fixed `[f32; 64]` dyno arrays |
| 7. Verify | `rust-testing`, `fh6-visual-review` | The tests of AGENTS.md "Done means"; goldens on WSL lavapipe ([goldens.md](../../../../../docs/goldens.md)) |
| 8. Product page | none | `mockups/GlyphDotMatrix/index.html` |
| 9. Handover | none | Every Retro `config.extra` key, the departures of RESEARCH.md §9 |
| 10. Closing review and panel | `fh6-visual-review` (V1 to V26), the four quality-bar skills, `design:design-critique`, `design:accessibility-review`, `rust-review` with `rust-skills`; panel agents `hmi-design-director` (hat 3B), `hmi-ux-lead`, `research-scout-lead`, `tech-artist-lead`, `rust-systems-lead`, `qa-release-lead`, then `review-panel-checker` | [panel.md](../../../../../.claude/skills/fh6-visual-review/references/panel.md) |

## Reuse from the kit and common/

- `fh6_kit::shape` SDF circles drawn as instances (about 1,500 dots in one draw); `fh6_kit::Hysteresis` for speed (0.5 unit) and the bar (one dot); `fh6_kit::anim` for the gear re-raster timing.
- `common::ShiftLights` and `common::shift` (`PodStyle`, `draw_pod`): the 11 super-dots outside-in, 10 Hz on their own clock, with the 1 px rim lit during off frames (RESEARCH.md §7).
- `common::VirtualLight`: the sheen azimuth on every dot from lateral G.
- `common::label` (`micro_label`, `logo_zone`): Titillium Web labels and the driven car's logo or custom name.
- `common::glass_plate::dimming_pad` only if the board needs it; there is no glass slab.
- `common::hero_gear`'s gear-change timing, with the glyph itself as dot bitmaps (not the font).
- Reusable kit files (RESEARCH.md §8): `shift_led_32_off` / `shift_led_32_on` (SimPitWall and SimInputTrace kits), `antiglare_matte_grain` (SimPitWall) at 4% luminance or less.
- LIBRARY GAP (RESEARCH.md §8): LED dot lens sprite in a black well; black dot-matrix module face swatch; contrast filter sheet in four tints with its sheen map; 45° louvred filter swatch; lit LED core and halo profile table per tint. Files with matching names are on D: under `masters\prebuild-worktree\` (contrast filter tints, LED dot halos, smoked filter substrate) but not on `main`: vet them before use.

## Assets

- Pre-build kit: none on `main`. PREBUILD.md lists this dash as procedural only by its brief; the asset rules still require one bespoke ComfyUI and one bespoke Blender asset.
- Recipe: [glyph_dot_matrix.rs](../../../../../tools/asset-forge/src/recipes/glyph_dot_matrix.rs), registered and empty (11 lines).
- Build: `cargo run --release -p asset-forge -- --lane cloud --masters glyph_dot_matrix build --set glyph_dot_matrix`, queued with `gpu-lock run --lane cloud`. `prebuild glyph_dot_matrix` has no kit entry on `main`.
- ComfyUI: the filter's micro-scratch layer. Blender: the LED lens and well, the module face, the louvre, the lit-lens halo. Computed: exact filter transmission per tint.
- Masters go to `D:\FH6\dashes\glyph_dot_matrix\masters\`; Google Drive `FH6 WheelDash v2 - 4K Masters\glyph_dot_matrix\` is the fallback.

## Penpot

Page `07 · GlyphDotMatrix` in the master file ([PENPOT.md](../../../../../docs/design/PENPOT.md)). Page and board IDs: not recorded. Export boards to `D:\FH6\dashes\glyph_dot_matrix\boards\`.

## Review commands

All from the repo root. Cargo commands go through `gpu-lock run --lane build`; renders also need `gpu.lock`.

| Command | Lock |
|---|---|
| `cargo run --release -p preview-export -- --cluster GlyphDotMatrix` (cockpit only) | build lane, then `gpu.lock` |
| `cargo test -p fh6-clusters glyph_dot_matrix` | build lane; `gpu.lock` on the card; goldens written only on WSL lavapipe |
| `cargo test -p fh6-clusters --test dash_gates` | build lane only |
| `cargo run --release -p visual-review -- tiles mockups/GlyphDotMatrix/02_mid_cruise_cockpit.png` (dots, wells and moiré at 1:1) | build lane (CPU only) |
| `cargo run --release -p visual-review -- glance mockups/GlyphDotMatrix/02_mid_cruise_cockpit.png --anchor cockpit` (the gear leads; v1's rank inversion) | build lane |
| `cargo run --release -p visual-review -- flash mockups/GlyphDotMatrix/sequence --frames 30-41` (super-dots only) | build lane |
| `visual-review static` over `mockups/GlyphDotMatrix/0[1-4]_*.png` and `mockups/GlyphDotMatrix/sequence` (unlit wells ≤ 0.20) | build lane |
| `cargo run --release -p visual-review -- cvd mockups/GlyphDotMatrix/03_redline_strobe.png` (stages by count, not colour) | build lane |
| `visual-review sheet` of `02_mid_cruise` beside `RetroCyber`, `SynthwaveOutrun` and the finished Retro dashes, and real vs render against a lit LED module | build lane |
| Live bench with `mock-udp --scenario bmw_m4_cs`, a scaffold baseline and the `parked` scenario (`--bench-out mockups/GlyphDotMatrix/live_bench.md`) | `gpu.lock`; tell TJX first |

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
