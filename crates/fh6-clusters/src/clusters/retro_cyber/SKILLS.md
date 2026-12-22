# RetroCyber: skills, tools and reuse

The root [SKILLS.md](../../../../../SKILLS.md) says how to call a skill, an agent or an MCP tool, and holds the GPU and build lock rules (section 5); the phase list is [program/phases/07-cluster-factory/SKILLS.md](../../../../../program/phases/07-cluster-factory/SKILLS.md).

## By step

| Step of CLUSTER_PROMPT.md | Load | What it means for this dash |
|---|---|---|
| Start | `fh6-hmi-design-rules`, `aesthetic`, `fh6-visual-review`, [DESIGN_BAR](../../../../../docs/DESIGN_BAR.md) | Freeze expectations first. `HANDOVER.md` "Frozen expectations" holds the first build's F1 to F15 with tolerances and two logged changes (F8, F6); the match table in `RESEARCH.md` holds the real meter's measured values, which the rework is held to. |
| 1. R&D | web search, built-in browser, `research-scout-lead` | `RESEARCH.md` is measured on four photos of lit meters. Enlarge a photo to 8x before you describe it: the first version read the lime scales as live bars. Open gaps: the JDM meter's left end from one angled photo; no phosphor wavelengths; no photo past 3,100 rpm; the lens stack from one teardown. |
| 1b. Reuse gate | `kit-and-prebuild-reuse-gate` (KPR1 to KPR5) | No pre-build kit (PREBUILD.md does not name this dash). Inventory `common/seg7.rs`, `fh6-kit` `optics.rs` and its limiter light (`Signals::limiter_held`, `LimiterStyle`, `Strobe::limiter_light`), the shared `assets/scifi/vfd_hex_mesh.png`; the list is in `RESEARCH.md`. |
| 2. Penpot | Penpot MCP (`gpu-lock take --lane penpot`), `driver-glance-and-motion-audit`, `automotive-hardware-parity` AHP11 | Boards are drawn as pages by `boards\gen\rc_board_r23.mjs` (the same numbers as `Geom` in `mod.rs`) and rendered with `render_sheet.sh`; only the reviewed final goes to page `07 · RetroCyber`. Outline the lettering from `assets/fonts/` before importing (Penpot swaps it for a serif). Every board shows the logo zone filled: the Porsche shield, a Toyota and the name TJX. |
| 3. ComfyUI | `kit-and-prebuild-reuse-gate` KPR8, KPR9, `comfyui-hero-textures` | None left. Two SDXL phosphor plates drew hatching, an edge band and round domes, so the plate is a computed powder (seed 61906: one-pixel grain at 3 % of the mean, equal bright and dark tails, seamless); a real tube's cells are even, so it must stay that faint. |
| 4. Blender | `blender-hero-assets` | The surround per view at two key azimuths, from the hero library (`Part::extrude`, `Rig::hero`, polished lip). Asset check reads each key alone: maximum at or under 0.35, p95 at or under 0.20; the lip's glints roll off under 0.34 (`KNEE_CEILING`). The outline is subdivided until no chord strays over 0.1 px. |
| 5. Direction check | `fh6-visual-review` (DC lines), `cold-reviewer`, `automotive-hardware-parity` AHP1 to AHP7 and AHP11, `optical-oled-physics-audit` OOP1 to OOP4 and OOP11, `driver-glance-and-motion-audit` DGM1, DGM2, DGM8, DGM10, DGM15, `design:design-critique` | R1 the frontal LHD bench photo, R2 the angled RHD photo in the dark, plus cars A and B on their pages. Key frames of the held sequence (`review.rs`): the shift state held on 12 to 41, the limiter on 45 to 71 (only the last segment flashes). |
| 6. Build | `rust-best-practices`, `rust-skills`, `rust-patterns` | `mod.rs`: `Geom` per view with the stepped outline, `Scale`, `RevState`, `PeakHold`, `Tube` and `Inks` (the colours and the OSD key), `Geom::ring_cover`, `Geom::mesh_zones`. Limiter state and timing come from the kit; the dash has no timer of its own for them. |
| 7. Verify | `rust-testing`, `gpu-lock` | Check, clippy and tests run on GitHub at every push; a green run on the exact head is the Windows half of rule 16 step 3 (BRIEFING, 2026-12-22). On the PC: GPU per state on the card in both views, parked and dimmed included, and the live bench. Goldens on lavapipe in WSL only ([docs/goldens.md](../../../../../docs/goldens.md)). |
| 8. Product page | `preview-export` | `mockups/RetroCyber/index.html`. |
| 9. Handover | `program/HANDOVER_TEMPLATE.md` | Append a rework section; list the OSD keys (Retro rule). |
| 10. Closing review | `fh6-visual-review` V1 to V26, the four quality-bar skills, `design:design-critique`, `design:accessibility-review`, `rust-review` with `rust-skills`; the six-lead panel (`hmi-design-director` with hat 3C, `hmi-ux-lead`, `research-scout-lead`, `tech-artist-lead`, `rust-systems-lead`, `qa-release-lead`) and `review-panel-checker`, per [panel.md](../../../../../.claude/skills/fh6-visual-review/references/panel.md) | This dash merged before the panel rule and has never had a panel (`BEFORE_THE_PANEL` in `tests/review_panel_gate.rs`). A rework runs it and takes `retro_cyber` off that list. |

## Reuse from the kit and common/

- `common/seg7.rs` (`Seg7Digit`, `Emission::Halo`, `Emission::SoftHalo`, `draw_scanlines`): every seven-segment figure and the local glow with no bloom pass. Shared with other dashes: do not change it for this one. Request 3 asks for a scanline origin argument so the dash's copy of the period rule can go.
- `fh6-kit`'s limiter light (`Signals::on_limiter`, `Signals::limiter_held`, `LimiterStyle`, `Strobe::LIMITER.limiter_light`): the flashing segment follows `on_limiter` in the driver's style, everything else `limiter_held`.
- `common/label.rs` (`LogoZone`) and `fh6-kit` `logo`: the logo zone (`logo::draw`, `logo::split_both`).
- `fh6-kit` `optics.rs` and `paint.rs` (`OpticalGlass`): the lens, drawn only along its edge, with the studio key swinging with lateral G. A whole lens costs about 0.13 ms more than none, the edge alone about 0.06.
- `fh6-kit` `anim.rs`, `stack_str.rs`, `text.rs`: springs, figures without allocation, Inter labels (the closest open face to the real print).
- `housing.rs` and `review.rs`: the housing toggle and the review states.
- Library gaps the handover names: glass trimmed under a clip, and the single-frame glass spikes of about 0.3 ms (request 1); an emissive target only when something blooms (request 2); the scanline origin (request 3); named arguments in recipe ledger rows (request 4).

## Assets

- Pre-build kit: none (PREBUILD.md does not name this dash).
- Recipe: [tools/asset-forge/src/recipes/retro_cyber.rs](../../../../../tools/asset-forge/src/recipes/retro_cyber.rs): the computed phosphor powder, the Blender surround per view and key light, and the folder's `ASSETS.md`. State: plates v2 (2026-12-16) are in the repo; Asset check sent them back on the glints, one corner and the grain, and the recipe has the three fixes (2026-12-22), not yet rendered. The recipe's outline is copied by hand from the dash's `Geom` (the lens's bounds, `LENS_BLEND`, `HUMP_OVERLAP`, the ring's width): change both together.
- Commands:
  - `cargo run --release -p asset-forge -- --masters retro_cyber build --set retro_cyber` (the PC's card, through `gpu-lock run --lane local`)
- What the plates must do: a surround that reads as metal at 1x without a glint brighter than the print; powder that shows at 1:1 without mottling a cell; unlit cells that read as cells.
- Masters go to `D:\FH6\dashes\retro_cyber\masters\`; the Drive folder `FH6 WheelDash v2 - 4K Masters\retro_cyber\` is the fallback.

## Penpot

- Page `07 · RetroCyber`, `6fe75c5e-bb22-8084-8008-fd924684ddca`, file `e7ca6b81-c0d3-8029-8008-fd87488aab8f`.
- Boards of the first build (3840 × 2160): cockpit 01 idle `347e5ae2-9e0b-80b1-8009-03889f3834ca`, 02 mid cruise `347e5ae2-9e0b-80b1-8009-038896a7afaf`, 03 redline strobe `347e5ae2-9e0b-80b1-8009-03889ff4af02`, 04 drift braking `347e5ae2-9e0b-80b1-8009-0388a0e0841c`; hood 01 `347e5ae2-9e0b-80b1-8009-0388a19f0a16`, 02 `347e5ae2-9e0b-80b1-8009-0388a8b4027a`, 03 `347e5ae2-9e0b-80b1-8009-0388a9a8f9e2`, 04 `347e5ae2-9e0b-80b1-8009-0388aaa292ab`; motion notes `347e5ae2-9e0b-80b1-8009-03890a6cdf00`. The first design's boards stay on the page as "superseded · ...".
- How to write to Penpot: [docs/design/PENPOT.md](../../../../../docs/design/PENPOT.md). The rework's boards are in `D:\FH6\dashes\retro_cyber\boards\`; the reviewed final is drawn on this page last.

## Review commands

Run from the repo root. `VR` is `cargo run --release -p visual-review --` (CPU, no lock). Run each in both views (`hood_<state>` files for the hood).

| Command | Lock |
|---|---|
| `cargo run --release -p preview-export -- --cluster RetroCyber` (read the GPU time of every state against 0.5 ms) | `gpu.lock` (`gpu-lock run`) |
| `$VR glance mockups/RetroCyber/02_mid_cruise_cockpit.png --anchor cockpit --zone ...` (gear, speed, G) and the hood equivalent | none |
| `$VR flash` over the held shift and at least 21 frames of the held limiter (RL13) | none |
| `$VR motion mockups/RetroCyber/sequence` (stalls, the boot frames) | none |
| `$VR static` over the four states of each view and the sequence (the frames at 0.50 and the print at 0.25 are allowed: `RESEARCH.md` change K) | none |
| `$VR stretch mockups/RetroCyber/02_mid_cruise.png --view cockpit` (the lens face at 0/255) | none |
| `$VR tiles mockups/RetroCyber/02_mid_cruise.png --anchor cockpit --region ... --zoom 3` (the 3x macro of phosphor, mesh and ring) | none |
| `$VR cvd mockups/RetroCyber/03_redline_strobe.png` | none |
| `$VR blind mockups/RetroCyber --seed <n> --anchor cockpit --mask <logo zone>` | none |
| `cargo test -p fh6-clusters retro_cyber` | build lane |
| `cargo test -p fh6-clusters --test dash_gates` | build lane (no GPU) |
| `cargo test -p fh6-clusters --test review_panel_gate` | build lane |
| `FH6_UPDATE_GOLDEN=1 cargo test -p fh6-clusters retro_cyber` on lavapipe in WSL, then twice without it | lavapipe in WSL, no card |
| live bench: `mock-udp --scenario bmw_m4_cs` and `FH6_WheelDash --demo --cluster RetroCyber --stats --bench-seconds 60 --bench-out mockups/RetroCyber/live_bench.md`, plus a ☐ scaffold, plus `--scenario parked` | `gpu.lock` |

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
