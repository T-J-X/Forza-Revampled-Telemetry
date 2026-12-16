# ChronoEventHorizon: skills, tools and reuse

Root [SKILLS.md](../../../../../SKILLS.md) says how to call a skill, an agent or an MCP tool, and holds the GPU and build lock rules (section 5); the phase table is [program/phases/07-cluster-factory/SKILLS.md](../../../../../program/phases/07-cluster-factory/SKILLS.md).

## By step

| Step of CLUSTER_PROMPT.md | Load | What it means for ChronoEventHorizon |
|---|---|---|
| Start | `fh6-hmi-design-rules`, `aesthetic`, `fh6-visual-review`, [DESIGN_BAR.md](../../../../../docs/DESIGN_BAR.md) | Freeze expectations from the Sci-Fi family spec (FUI dialect), the Sci-Fi "A render must show" line and the `RetroCyber` goldens |
| 1. R&D | web search, built-in browser, `research-scout-lead` (optional) | Fetch the 12 references of RESEARCH.md §2 to `D:\FH6\dashes\chrono_event_horizon\references\`; read the James et al. §4 figures the reader could not reach; check the redshift form against Luminet 1979, the ISCO efficiency and the Page-Thorne profile against a textbook, D = 16.8 Mpc, and Beloborodov's paper itself (DGM10); keep the `GeodesicWell` sibling check (DGM11) |
| 1b. Reuse gate | `kit-and-prebuild-reuse-gate` (KPR1 to KPR5) | Inventory the kit item `accretion_shear_filaments`, the `prebuild-worktree` maps on D:, and the kit and `common/` parts below |
| 2. Penpot | `penpot` MCP (one copy via `gpu-lock take --lane penpot`), `driver-glance-and-motion-audit`, `automotive-hardware-parity` (AHP11) | Board the answers to RESEARCH.md §9 items 1 to 5 (inclination, the arch, envelope height, the pass size, gear vs the front band); the four states; m = 0.8, 1.0 and 1.15; the Einstein-ring closure and the plunge |
| 3. ComfyUI | `kit-and-prebuild-reuse-gate` (KPR1, KPR4, KPR5, KPR8, KPR9), `comfyui-hero-textures` | Vet `accretion_shear_filaments` at 1:1 for tiling; any new texture describes raw material only and never draws the figure |
| 4. Blender | `kit-and-prebuild-reuse-gate` (KPR4, KPR5), `blender-hero-assets` | The brief's optional Blender render with a matching flow map; a bespoke Blender asset is required by the asset rules (none is named yet: the board decides, for example the hardware rim round the figure) |
| 5. First build and direction check | `rust-best-practices`, `fh6-visual-review` (DC lines, `cold-reviewer` once), `automotive-hardware-parity` (AHP1 to AHP7, AHP11), `optical-oled-physics-audit` (OOP1 to OOP4, OOP11), `driver-glance-and-motion-audit` (DGM1, DGM2, DGM8, DGM10, DGM15), `design:design-critique` | Check the shadow reads at 0% scrim through the dimming pad (7:1 on the gear) |
| 6. Build | `rust-best-practices`, `rust-skills`, `rust-patterns` | α(b) and b(r, ψ) tables built once in `new()`; the disk drawn in chunks of at most 8 segments |
| 7. Verify | `rust-testing`, `fh6-visual-review` | The maths tests of AGENTS.md "Done means"; goldens on WSL lavapipe ([goldens.md](../../../../../docs/goldens.md)) |
| 8. Product page | none | `mockups/ChronoEventHorizon/index.html` |
| 9. Handover | none | Departures of RESEARCH.md §9 and every MODEL label |
| 10. Closing review and panel | `fh6-visual-review` (V1 to V26), the four quality-bar skills, `design:design-critique`, `design:accessibility-review`, `rust-review` with `rust-skills`; panel agents `hmi-design-director` (hat 3C), `hmi-ux-lead`, `research-scout-lead`, `tech-artist-lead`, `rust-systems-lead`, `qa-release-lead`, then `review-panel-checker` | [panel.md](../../../../../.claude/skills/fh6-visual-review/references/panel.md) |

## Reuse from the kit and common/

- [optics.md](../../../../../docs/specs/optics.md) §12.1 and its tested beaming law: intensity-only Doppler (MODEL exponent p = 0.512 for the brief's 60%).
- `fh6_kit::anim`: a critically damped spring for the mass scale (a shadow that bounces reads as a bug); the `fast` spring for the gear moment; the light spring for the azimuth.
- `fh6_kit::Hysteresis`: speed digits and the ring closure (close at shift, open at shift − 150 rpm).
- `fh6_kit::noise`: allowed only as a labelled input (grain, dither), never to draw the figure.
- `common::glass_plate::dimming_pad`: the feathered pad that lets the shadow read on a transparent overlay.
- `common::ShiftLights` and `common::shift` pods: the curved 15-pod strip, outside-in, 10 Hz on its own clock.
- `common::speed::TabularSpeed`, `common::hero_gear::HeroGear`, `common::gball::felt_force` (felt G for the test particle), `common::VirtualLight`, `common::label::logo_zone`.
- `common::ribbon::PathRibbon`: the lit disk arc and the photon ring as paths, chunked.
- LIBRARY GAP (RESEARCH.md §8): `schwarzschild_image_table`, a 16-bit look-up of b/r_s over disk radius 3 to 16 r_s and ψ 0 to 2π (the closed form is 8% off on the far-side arch); a Keplerian shear flow map for `accretion_shear_filaments`. Files with matching names (`schwarzschild_lensing_lut_master.png`, `keplerian_shear_flow_master.png`) are on D: under `masters\prebuild-worktree\computed\` but not on `main`: test them against RESEARCH.md §4 before use.

## Assets

- Pre-build kit (PREBUILD.md): texture `accretion_shear_filaments` (ComfyUI, seed 190001, 4096², seamless, greyscale), wrapped polar onto the disk and tinted by the dash; the lensing itself is the dash's deflection table, never this texture.
- Recipe: [chrono_event_horizon.rs](../../../../../tools/asset-forge/src/recipes/chrono_event_horizon.rs): the two SDXL grain candidates (both rejected at 1:1, RESEARCH.md §12.7) and the Blender lit-disk reference plate (`LIT_DISK`: exact Schwarzschild image meshes, Keplerian-sheared procedural grain, Page-Thorne flux, intensity-only beaming; three 4K frames: a 3x hero, and the cockpit frame at m = 1 lit and at rest).
- Build (local 3070 only, root AGENTS.md rule 15): `gpu-lock run --lane local --thread ChronoEventHorizon --job <what> -- cargo run --release -p asset-forge -- --masters chrono_event_horizon build --set chrono_event_horizon --only lit_disk` (the plate alone, no ComfyUI; `--only disk_grain` for the grain). The plate's masters go to `D:\FH6\dashes\chrono_event_horizon\masters\chrono_event_horizon_lit_disk\`.
- ComfyUI: none shipped (grain rejected, procedural instead). Blender: the lit-disk reference plate, the look the code's disk is checked against; it is not a runtime asset and never draws the figure in the dash.
- Never use `assets/scifi/plate_accretion_disk.png` (RESEARCH.md §8).
- Masters go to `D:\FH6\dashes\chrono_event_horizon\masters\`; Google Drive `FH6 WheelDash v2 - 4K Masters\chrono_event_horizon\` is the fallback.

## Penpot

Page `07 · ChronoEventHorizon` in the master file ([PENPOT.md](../../../../../docs/design/PENPOT.md)). Page and board IDs: not recorded (no board yet). Export boards to `D:\FH6\dashes\chrono_event_horizon\boards\`.

## Review commands

All from the repo root. Cargo commands go through `gpu-lock run --lane build`; renders also need `gpu.lock`.

| Command | Lock |
|---|---|
| `cargo run --release -p preview-export -- --cluster ChronoEventHorizon` (cockpit only) | build lane, then `gpu.lock` |
| `cargo test -p fh6-clusters chrono_event_horizon` | build lane; `gpu.lock` on the card; goldens written only on WSL lavapipe |
| `cargo test -p fh6-clusters --test dash_gates` | build lane only |
| `cargo run --release -p visual-review -- glance mockups/ChronoEventHorizon/02_mid_cruise_cockpit.png --anchor cockpit` (gear 7:1 over the shadow) | build lane (CPU only) |
| `cargo run --release -p visual-review -- flash mockups/ChronoEventHorizon/sequence --frames 30-41` (strip only) | build lane |
| `cargo run --release -p visual-review -- motion mockups/ChronoEventHorizon/sequence` (no shadow bounce, still at idle) | build lane |
| `cargo run --release -p visual-review -- stretch mockups/ChronoEventHorizon/02_mid_cruise.png` (stray light outside the envelope from the arch) | build lane |
| `cargo run --release -p visual-review -- cvd mockups/ChronoEventHorizon/03_redline_strobe.png` (beaming survives as luminance) | build lane |
| `visual-review static` over `mockups/ChronoEventHorizon/0[1-4]_*.png` and `mockups/ChronoEventHorizon/sequence` | build lane |
| `visual-review sheet` of `02_mid_cruise` beside the finished Sci-Fi dashes and `GeodesicWell` | build lane |
| Live bench with `mock-udp --scenario bmw_m4_cs`, a scaffold baseline and the `parked` scenario (`--bench-out mockups/ChronoEventHorizon/live_bench.md`) | `gpu.lock`; tell TJX first |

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
