# StarSailOrigami: skills, tools and reuse

The root [SKILLS.md](../../../../../SKILLS.md) says how to call a skill, an agent or an MCP tool, and holds the GPU lock and build lock rules (section 5); the phase list is [program/phases/07-cluster-factory/SKILLS.md](../../../../../program/phases/07-cluster-factory/SKILLS.md).

## By step

| Step (CLUSTER_PROMPT.md) | Load | What it means for this dash |
|---|---|---|
| Start | `fh6-hmi-design-rules`, `aesthetic`, `fh6-visual-review`, [DESIGN_BAR](../../../../../docs/DESIGN_BAR.md) | Freeze expectations: filled facets at real depth, parallax in both views, clear capsule, only the strip strobes. |
| 1. R&D | web search, built-in browser | Start from [RESEARCH.md](RESEARCH.md). Find JAXA 2DSA deployment frames and settle the 1995 or 1996 date; open Miura 1985 (ISAS Tech. Report 618) and the Schenk and Guest SI (eq. 20, graded cells); find the IKAROS and ACS3 coatings, an aluminium optical-constants table and a source for sail billow. |
| 1b. Reuse gate | `kit-and-prebuild-reuse-gate` (KPR1 to KPR5) | The kit's `brushed_film_hairline`; `star_field_tile` (Gt3RsApogee) only if the reflection shows space; the blue-noise tile; `OpticalGlass` for the capsule. |
| 2. Penpot | `penpot` MCP; `driver-glance-and-motion-audit` | Page `07 · StarSailOrigami` with cockpit and hood boards: the sheet at stack, mid and full span (the sheet grows from 66 to 131 px tall as it opens), the capsule, strip, speed and sun sensor; AHP11 in both envelopes. |
| 3. ComfyUI | `kit-and-prebuild-reuse-gate` (KPR1, KPR4, KPR5, KPR8, KPR9), `comfyui-hero-textures` | Crinkled aluminised polyimide height map (LIBRARY GAP 1), raw material only, vetted at 1:1; not the coarser gold `mli_foil_crinkle_height`. |
| 4. Blender | `kit-and-prebuild-reuse-gate` (KPR4, KPR5), `blender-hero-assets` | The kit swatch `brushed_film_hairline` (optional facet sheen, use its normal), downsized by the recipe to the size the board needs. |
| 5. First build and direction check | `fh6-visual-review` (DC lines, `cold-reviewer` once), `automotive-hardware-parity` (AHP1 to AHP7, AHP11), `optical-oled-physics-audit` (OOP1 to OOP4, OOP11), `driver-glance-and-motion-audit` (DGM1, DGM2, DGM8, DGM10, DGM15), `design:design-critique` | Both views; `visual-review sheet` against every finished Apple Vision dash. |
| 6. Build | `rust-best-practices`, `rust-skills`, `rust-patterns` | 48 quads with four analytic normals per frame (one θ); the capsule as `OpticalGlass`. |
| 7. Verify | `rust-testing` | Unit tests of RESEARCH.md §4; GPU about 0.1 ms in each view. |
| 8. Product page | `preview-export` | Both views on the page. |
| 9. Handover | [HANDOVER_TEMPLATE.md](../../../../../program/HANDOVER_TEMPLATE.md) | The catalog corrections of RESEARCH.md §9 and the drawn-effect label if the crossing sheet is kept. |
| 10. Closing review and panel | all review skills above, `kit-and-prebuild-reuse-gate` (KPR1 to KPR9), `design:accessibility-review`, `rust-review`; six panel agents and `review-panel-checker` ([panel.md](../../../../../.claude/skills/fh6-visual-review/references/panel.md)) | Hat 3C for `hmi-design-director`; glass checked against optics.md. |

## Reuse from the kit and common/

- `fh6_kit::OpticalGlass` and [optics.md](../../../../../docs/specs/optics.md) for the capsule (fused silica or sapphire, RESEARCH.md §9 item 6); materialise by thickness over 200 ms. Kit gap (RESEARCH.md §8): `optics.md` §3 has mercury only, so an aluminium Fresnel table (256 entries, computed) and an aluminium entry go there first.
- `fh6_kit::math` and `fh6_kit::perspective` for facet vertices, normals and the 3° parallax tilt (shift = H sin δ).
- `fh6_kit::anim`: `ribbon` with feed-forward for the span, `light` for the light, `parallax` from felt G as the fallback for pitch and roll.
- `common::VirtualLight`: azimuth −135° + 25° × clamp(g_lat ÷ 1.5), elevation 40°.
- `common::shift` (`ShiftLights`) for the 16 pods; `common::gball` as the base for the four-quadrant sun-sensor meter; `common::speed`, `common::hero_gear`, `common::label`, `common::type_sets`.
- `assets/glass/blue_noise_128.png` to dither the dark facets on OLED black.

## Assets

- Pre-build kit (PREBUILD.md #70): swatch `brushed_film_hairline` (Blender tile, seamless, 16-bit sRGB, with `_normal` and `_rmh`, 4096²; metal colour (0.913, 0.922, 0.924), aniso 0.85, roughness 0.3): "optional facet sheen (use its normal); the fold is the dash's Miura-ori maths". Master in Drive `star_sail_origami/prebuild/`; no runtime copy yet.
- Recipe: [recipes/star_sail_origami.rs](../../../../../tools/asset-forge/src/recipes/star_sail_origami.rs), an empty stub.
- Commands: `cargo run --release -p asset-forge -- --lane cloud --masters star_sail_origami build --set star_sail_origami`, and `cargo run --release -p asset-forge -- --lane cloud prebuild star_sail_origami` for the kit (both under `gpu-lock run --lane cloud`).
- ComfyUI: the crinkled aluminised film height map, 4096² seamless, height only, its own seed (the dash's bespoke ComfyUI asset).
- Blender: the kit swatch is the dash's bespoke Blender asset (RESEARCH.md §8).
- Computed: the aluminium Fresnel table over cos θ.
- Masters go to `D:\FH6\dashes\star_sail_origami\masters\`; the Google Drive folder is the fallback.

## Penpot

- Page `07 · StarSailOrigami` in the master file ([PENPOT.md](../../../../../docs/design/PENPOT.md)), with a cockpit board and a hood board. Page and board IDs: not recorded (no board yet).
- Board exports go to `D:\FH6\dashes\star_sail_origami\boards\`.

## Review commands

Thread name: `Build StarSailOrigami dash`. `GL` is `"$USERPROFILE/Documents/Dash_Tools/bin/gpu-lock.exe"`.

| Command | Lock |
|---|---|
| `$GL run --lane build --thread "Build StarSailOrigami dash" --job "build preview-export" -- cargo build --release -p preview-export` | build lane |
| `$GL run --thread "Build StarSailOrigami dash" --job "renders" -- cargo run --release -p preview-export -- --cluster StarSailOrigami` (both views) | `gpu.lock` |
| `cargo run --release -p visual-review -- tiles mockups/StarSailOrigami/02_mid_cruise_cockpit.png` and `tiles mockups/StarSailOrigami/hood_02_mid_cruise.png` | none (CPU) |
| `cargo run --release -p visual-review -- glance` on each cockpit state with `--anchor cockpit` and on `hood_02_mid_cruise.png` with `--anchor hood`, `--zone` boxes round the gear and the speed from the `Geom` table | none |
| `cargo run --release -p visual-review -- flash mockups/StarSailOrigami/sequence --frames 30-41` (the deploy lock must not flicker on the limiter bounce) and `motion mockups/StarSailOrigami/sequence` | none |
| `cargo run --release -p visual-review -- static` over the four cockpit states and `sequence`, and over the four `hood_*` states | none |
| `cargo run --release -p visual-review -- stretch mockups/StarSailOrigami/02_mid_cruise.png --view cockpit` (dark facets near black) | none |
| `cargo run --release -p visual-review -- cvd mockups/StarSailOrigami/03_redline_strobe.png` | none |
| `$GL run --lane build --thread "Build StarSailOrigami dash" --job "tests" -- cargo test -p fh6-clusters star_sail_origami --no-run`, then the same `cargo test` under `$GL run` | build lane, then `gpu.lock` |
| `FH6_UPDATE_GOLDEN=1 cargo test -p fh6-clusters star_sail_origami` on WSL lavapipe ([goldens.md](../../../../../docs/goldens.md)), all eight goldens, then twice without a rewrite | WSL lavapipe only |
| `$GL run --lane build --thread "Build StarSailOrigami dash" --job "dash gates" -- cargo test -p fh6-clusters --test dash_gates` | build lane (no GPU) |
| Live bench with `mock-udp --scenario bmw_m4_cs` and `--bench-out mockups/StarSailOrigami/live_bench.md`; scaffold baseline; parked scenario; cockpit and hood switches for DGM12 | `gpu.lock`; tell TJX first |

Views: cockpit and hood.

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
