# ArcLadderCascade: skills, tools and reuse

The root [SKILLS.md](../../../../../SKILLS.md) says how to call a skill, an agent or an MCP tool, and holds the GPU lock and build lock rules (section 5); the phase list is [program/phases/07-cluster-factory/SKILLS.md](../../../../../program/phases/07-cluster-factory/SKILLS.md).

## By step

| Step (CLUSTER_PROMPT.md) | Load | What it means for this dash |
|---|---|---|
| Start | `fh6-hmi-design-rules`, `aesthetic`, `fh6-visual-review`, [DESIGN_BAR](../../../../../docs/DESIGN_BAR.md) | Freeze expectations: a dark horseshoe ladder, a soft charge front, one cascade per upshift, gear and speed first. |
| 1. R&D | web search, built-in browser | Start from [RESEARCH.md](RESEARCH.md). Open photos 1 to 3 and confirm their descriptions and the arc colour; read Kuffel, Zaengl and Kuffel ch. 2 (efficiency, erection time, the 1.2/50 µs impulse) and Bluhm (DGM10). |
| 1b. Reuse gate | `kit-and-prebuild-reuse-gate` (KPR1 to KPR5) | No kit; `chrome_matcap` and `chrome_fresnel` (KineticLiquidMetal) or `polished_steel_matcap` (PaganiHorologerie) for the sphere and gap balls; `shift_led_32_*` only if 32 px caps fit the 36 px strip; `fuse_sparks` is not suitable. |
| 2. Penpot | `penpot` MCP; `driver-glance-and-motion-audit` | Page `07 · ArcLadderCascade`: the 220° horseshoe (radius 260, 90.8 px between gap centres), the gear electrode, the crown strip, speed, the log; stage 1 placed at the top so "top-down" is also the real trigger-first order. AHP11. |
| 3. ComfyUI | `kit-and-prebuild-reuse-gate` (KPR1, KPR4, KPR5, KPR8, KPR9), `comfyui-hero-textures` | `air_arc_core_luma` (LIBRARY GAP 3): a long-exposure spark channel, raw material only, vetted at 1:1; dressing along each jagged polyline, the geometry stays SDF. |
| 4. Blender | `kit-and-prebuild-reuse-gate` (KPR4, KPR5), `blender-hero-assets` | `marx_ball_gap_pair` (polished brass or nickel balls, about 40×20 px per pair, three light keys) and `ceramic_insulator_sheds_normal` (512×4096 glazed porcelain tile) (LIBRARY GAPS 1 and 2). |
| 5. First build and direction check | `fh6-visual-review` (DC lines, `cold-reviewer` once), `automotive-hardware-parity` (AHP1 to AHP7, AHP11), `optical-oled-physics-audit` (OOP1 to OOP4, OOP11), `driver-glance-and-motion-audit` (DGM1, DGM2, DGM8, DGM10, DGM15), `design:design-critique` | Real versus render against "Zap!"; `visual-review sheet` against every finished Sci-Fi dash. |
| 6. Build | `rust-best-practices`, `rust-skills`, `rust-patterns` | Charge from the baked 12×1024 profile table; one jagged polyline per gap generated at load and re-seeded per shift. |
| 7. Verify | `rust-testing` | Unit tests of RESEARCH.md §4.3; flash audit of the cascade; GPU about 0.1 ms. |
| 8. Product page | `preview-export` | Label the 50 ms timing as stylised and the kV readout as `MODEL`. |
| 9. Handover | [HANDOVER_TEMPLATE.md](../../../../../program/HANDOVER_TEMPLATE.md) | Departures of RESEARCH.md §9 (timing, firing order, ball gaps, row wording, shift target). |
| 10. Closing review and panel | all review skills above, `kit-and-prebuild-reuse-gate` (KPR1 to KPR9), `design:accessibility-review` (the arcs and the reduced-flash drain), `rust-review`; six panel agents and `review-panel-checker` ([panel.md](../../../../../.claude/skills/fh6-visual-review/references/panel.md)) | Hat 3C for `hmi-design-director`. |

## Reuse from the kit and common/

- `fh6_kit::Painter` SDF shapes and `Shape::Polyline` for plates, gaps and arcs; `fh6_kit::noise` (seeded) for the jagged arc polylines; bloom on charge, gear and strip only.
- `fh6_kit::images` for the baked `marx_charge_profile_lut` (12×1024, 16-bit linear).
- `common::VirtualLight` for the light azimuth on the electrode sphere and plates.
- `common::shift` (`ShiftLights`) for the 15-pod crown strip (outside-in, 0 ms attack, 150 rpm hysteresis on stages).
- `common::speed` (`TabularSpeed`, hysteresis 0.6), `common::hero_gear` (two-digit gear at 0.8 scale inside the 90 px clearance), `common::label`, `common::type_sets` (Saira Condensed).
- `Signals.shift_rpm` from `fh6_kit::cluster` for the log target.
- Shared code the dash may need: a per-car or per-gear shift rpm needs a new profile field (shared, through the coordinator; RESEARCH.md §5).

## Assets

- Pre-build kit: none ([PREBUILD.md](../../../../../program/phases/07-cluster-factory/PREBUILD.md): its insulators are "optional profile strips", the brief's analytic bevel is the default).
- Recipe: [recipes/arc_ladder_cascade.rs](../../../../../tools/asset-forge/src/recipes/arc_ladder_cascade.rs), an empty stub.
- Build command: `cargo run --release -p asset-forge -- --lane cloud --masters arc_ladder_cascade build --set arc_ladder_cascade` (under `gpu-lock run --lane cloud`).
- The brief says "Procedural only", which fails the bespoke-asset rule; RESEARCH.md §8 lists the assets that meet it.
- ComfyUI: `air_arc_core_luma`, 2048×128 seamless greyscale, white core with violet-edged filaments, tinted by the palette in the kit.
- Blender: `marx_ball_gap_pair` sprite set; `ceramic_insulator_sheds_normal` tile with normal and roughness passes.
- Computed: `marx_charge_profile_lut`, tested against the §4.3 values.
- Masters go to `D:\FH6\dashes\arc_ladder_cascade\masters\`; the Google Drive folder is the fallback.

## Penpot

- Page `07 · ArcLadderCascade` in the master file ([PENPOT.md](../../../../../docs/design/PENPOT.md)). Page and board IDs: not recorded (no board yet).
- Board exports go to `D:\FH6\dashes\arc_ladder_cascade\boards\`.

## Review commands

Thread name: `Build ArcLadderCascade dash`. `GL` is `"$USERPROFILE/Documents/Dash_Tools/bin/gpu-lock.exe"`.

| Command | Lock |
|---|---|
| `$GL run --lane build --thread "Build ArcLadderCascade dash" --job "build preview-export" -- cargo build --release -p preview-export` | build lane |
| `$GL run --thread "Build ArcLadderCascade dash" --job "renders" -- cargo run --release -p preview-export -- --cluster ArcLadderCascade` | `gpu.lock` |
| `cargo run --release -p visual-review -- tiles mockups/ArcLadderCascade/02_mid_cruise_cockpit.png` and a `--zoom 3` region on the electrode sphere and one gap (AHP12) | none (CPU) |
| `cargo run --release -p visual-review -- glance` on each state's `_cockpit.png` with `--anchor cockpit` and `--zone` boxes round the gear and the speed from the `Geom` table | none |
| `cargo run --release -p visual-review -- flash mockups/ArcLadderCascade/sequence --frames 30-41` (limiter) and a `flash` over the gear-change frames (the cascade) | none |
| `cargo run --release -p visual-review -- motion mockups/ArcLadderCascade/sequence` and a `sheet` of the gear-change frames on the horseshoe | none |
| `cargo run --release -p visual-review -- static` over the four states and `sequence` | none |
| `cargo run --release -p visual-review -- cvd mockups/ArcLadderCascade/03_redline_strobe.png` (log ticks differ by shape and position, not colour only) | none |
| `$GL run --lane build --thread "Build ArcLadderCascade dash" --job "tests" -- cargo test -p fh6-clusters arc_ladder_cascade --no-run`, then the same `cargo test` under `$GL run` | build lane, then `gpu.lock` |
| `FH6_UPDATE_GOLDEN=1 cargo test -p fh6-clusters arc_ladder_cascade` on WSL lavapipe ([goldens.md](../../../../../docs/goldens.md)), then twice without a rewrite | WSL lavapipe only |
| `$GL run --lane build --thread "Build ArcLadderCascade dash" --job "dash gates" -- cargo test -p fh6-clusters --test dash_gates` | build lane (no GPU) |
| Live bench with `mock-udp --scenario bmw_m4_cs` and `--bench-out mockups/ArcLadderCascade/live_bench.md`; scaffold baseline; parked scenario | `gpu.lock`; tell TJX first |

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
