# BugattiTourbillon: skills, tools and reuse

Root [SKILLS.md](../../../../../SKILLS.md) says how to call a skill, an agent or an MCP tool, and holds the GPU and build lock rules (section 5); the phase table is [program/phases/07-cluster-factory/SKILLS.md](../../../../../program/phases/07-cluster-factory/SKILLS.md).

## By step

| Step of CLUSTER_PROMPT.md | Load | What it means for BugattiTourbillon |
|---|---|---|
| Start | `fh6-hmi-design-rules`, `aesthetic`, `fh6-visual-review`, [DESIGN_BAR.md](../../../../../docs/DESIGN_BAR.md) | Freeze expectations from the Classic Analog spec, the Hypercar line and the `PorscheAnalog` goldens with the audit's findings on them |
| 1. R&D | web search, built-in browser, `research-scout-lead` (optional) | Fetch the 15 images of RESEARCH.md §2 to `D:\FH6\dashes\bugatti_tourbillon\references\` and look at them (no photo has been viewed yet); find Bugatti's 'A New Era' cluster episode and the 2024 gear-train video and take frame grabs of the hands moving; settle §1.2 and §9 items 4 and 5 (second hand, window position, right dial contents, colours, numerals, typeface, red zone, start-up sweep); check the `wheel_rotation_speed_*` unit with r_eff |
| 1b. Reuse gate | `kit-and-prebuild-reuse-gate` (KPR1 to KPR5) | The kit (`brushed_steel_linear`, `jewel_lens_30`), the shared finishes of RESEARCH.md §8, the D: Fresnel LUTs |
| 2. Penpot | `penpot` MCP (one copy via `gpu-lock take --lane penpot`), `driver-glance-and-motion-audit`, `automotive-hardware-parity` (AHP11) | Decide one dial or three (RESEARCH.md §9 item 1; recommended three), real hands or the carriage, the cage or not; the jewel strip (11 jewels, 30 × 740 px); the movement at ≤ 20% luminance and ≤ 12% of lit area; the four states; the retrograde drop |
| 3. ComfyUI | `kit-and-prebuild-reuse-gate` (KPR1, KPR4, KPR5, KPR8, KPR9), `comfyui-hero-textures` | The aventurine stone if the board offers it (LIBRARY GAP), raw material only; vet at 1:1 |
| 4. Blender | `kit-and-prebuild-reuse-gate` (KPR4, KPR5), `blender-hero-assets` | The LIBRARY GAP parts: Côtes de Genève stripes (add a guilloché 'stripes' mode to the hero library first), tapisserie and engine-turned tiles, milled aluminium for the case and numeral disc, a parametric wheel, pinion and rack recipe; the cage glTF (≤ 15k triangles) only if the board keeps it |
| 5. First build and direction check | `rust-best-practices`, `fh6-visual-review` (DC lines, `cold-reviewer` once), `automotive-hardware-parity` (AHP1 to AHP7, AHP11), `optical-oled-physics-audit` (OOP1 to OOP4, OOP11), `driver-glance-and-motion-audit` (DGM1, DGM2, DGM8, DGM10, DGM15), `design:design-critique` | Real-vs-render sheet against the cluster photos in both orders; the sibling sheet |
| 6. Build | `rust-best-practices`, `rust-skills`, `rust-patterns` | Every drawn wheel and rack driven by its hand's angle times its ratio |
| 7. Verify | `rust-testing`, `fh6-visual-review` | The tests of AGENTS.md "Done means"; goldens on WSL lavapipe ([goldens.md](../../../../../docs/goldens.md)) |
| 8. Product page | none | `mockups/BugattiTourbillon/index.html` |
| 9. Handover | none | Every departure from the real cluster, and from the brief, with its reason |
| 10. Closing review and panel | `fh6-visual-review` (V1 to V26), the four quality-bar skills, `design:design-critique`, `design:accessibility-review`, `rust-review` with `rust-skills`; panel agents `hmi-design-director` (hat 3B), `hmi-ux-lead`, `research-scout-lead`, `tech-artist-lead`, `rust-systems-lead`, `qa-release-lead`, then `review-panel-checker` | [panel.md](../../../../../.claude/skills/fh6-visual-review/references/panel.md) |

## Reuse from the kit and common/

- `common::needle_dial` (`NeedleDial`, `DialScale`, `DialConfig`, `HubStyle`, `Lume`): the concentric centre hands and the satellite hands.
- `common::ShiftLights` with `common::shift` pods: the 11-jewel strip, 10 Hz on its own clock, 150 rpm hysteresis.
- `common::bezel` with `bezel::over_clear` or `bezel::level_alpha`, and `housing::shown(input.config, ClusterTheme::BugattiTourbillon)`, for the case over clear pixels.
- `common::VirtualLight` for the G-driven light on the anglage; `common::speed::TabularSpeed` for the window; `common::label::logo_zone` for the driven car's logo or the custom name.
- `fh6_kit::mesh` for a glTF cage or train if the board keeps one; `fh6_kit::Hysteresis` for the window digits.
- Kit and shared files (RESEARCH.md §8): `brushed_steel_linear`, `jewel_lens_30`; `clous_de_paris_p12`, `rose_guilloche_p24` and `polished_steel_matcap` (PaganiHorologerie kit); `brushed_titanium` (KoenigseggGyro); `spun_titanium` (LfaV10Nurburgring) and `spun_titanium_arc_rail` (RattrapanteSector); `dial_ring_480` (T50Floodlit) as a bezel study.
- LIBRARY GAP (RESEARCH.md §8 and PREBUILD.md): Côtes de Genève stripe tile (needs a guilloché 'stripes' mode); tapisserie tile; engine-turned tile; aventurine texture with a sparkle mask; milled aluminium swatch; a parametric watch wheel, pinion and rack recipe. Deferred by the kit: the Ø210 cage glTF.

## Assets

- Pre-build kit (PREBUILD.md): swatch `brushed_steel_linear` (Blender tile; the bridges' base albedo and roughness, 20% luminance at most); sprite `jewel_lens_30` (Blender, 42 px; a faceted jewel in a polished steel setting, tinted at run time). Left to the thread: Côtes de Genève stripes and the 210 px cage glTF.
- Recipe: [bugatti_tourbillon.rs](../../../../../tools/asset-forge/src/recipes/bugatti_tourbillon.rs), registered and empty (11 lines).
- Build: `cargo run --release -p asset-forge -- --lane cloud --masters bugatti_tourbillon build --set bugatti_tourbillon`; kit: `cargo run --release -p asset-forge -- --lane cloud prebuild bugatti_tourbillon`; each queued with `gpu-lock run --lane cloud`.
- Brief: a glTF cage, a 5-wheel gear train and bridges (≤ 15k triangles) with an SDF fallback; a linear-brushed steel albedo with an anglage normal map; a Côtes de Genève stripe normal map; a jewel-lens matcap tinted from the palette; the brand-crest dial variant (the logo zone shows the driven car's logo instead).
- Masters go to `D:\FH6\dashes\bugatti_tourbillon\masters\`; Google Drive `FH6 WheelDash v2 - 4K Masters\bugatti_tourbillon\` is the fallback.

## Penpot

Page `07 · BugattiTourbillon` in the master file ([PENPOT.md](../../../../../docs/design/PENPOT.md)). Page and board IDs: not recorded (no board yet). Export boards to `D:\FH6\dashes\bugatti_tourbillon\boards\`.

## Review commands

All from the repo root. Cargo commands go through `gpu-lock run --lane build`; renders also need `gpu.lock`.

| Command | Lock |
|---|---|
| `cargo run --release -p preview-export -- --cluster BugattiTourbillon` (cockpit only) | build lane, then `gpu.lock` |
| `cargo test -p fh6-clusters bugatti_tourbillon` | build lane; `gpu.lock` on the card; goldens written only on WSL lavapipe |
| `cargo test -p fh6-clusters --test dash_gates` | build lane only |
| `visual-review tiles` on `mockups/BugattiTourbillon/02_mid_cruise.png` with `--anchor cockpit`, a hub, jewel or gear-train region and `--zoom 3` (3× macro joinery) | build lane (CPU only) |
| `visual-review unwrap` on `mockups/BugattiTourbillon/02_mid_cruise.png` with the centre dial's centre and radii from the board (the concentric scales) | build lane |
| `cargo run --release -p visual-review -- flash mockups/BugattiTourbillon/sequence --frames 30-41` (jewel strip only) | build lane |
| `cargo run --release -p visual-review -- motion mockups/BugattiTourbillon/sequence` (still at idle, the retrograde drop) | build lane |
| `visual-review static` over `mockups/BugattiTourbillon/0[1-4]_*.png` and `mockups/BugattiTourbillon/sequence` (movement ≤ 0.20) | build lane |
| `visual-review sheet` real vs render (both orders) against the cluster photos, and beside `PaganiHorologerie`, `KoenigseggGyro`, `RattrapanteSector` and the finished Hypercar dashes | build lane |
| Live bench with `mock-udp --scenario bmw_m4_cs`, a scaffold baseline and the `parked` scenario (`--bench-out mockups/BugattiTourbillon/live_bench.md`) | `gpu.lock`; tell TJX first |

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
