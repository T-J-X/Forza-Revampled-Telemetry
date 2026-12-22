# GtrNismoMfd: skills, tools and reuse

[Root SKILLS.md](../../../../../SKILLS.md) says how to call a skill, an agent or an MCP tool, and holds the GPU lock and build lock rules (section 5); [phase 7 SKILLS.md](../../../../../program/phases/07-cluster-factory/SKILLS.md) maps them to the steps.

## By step

| Step | Load | What it means for this dash |
|---|---|---|
| Start | `fh6-hmi-design-rules`, `aesthetic`, `fh6-visual-review`, [DESIGN_BAR](../../../../../docs/DESIGN_BAR.md) §3 | Freeze expectations from the 2024 lit cluster and the MFM pages (references 1 to 7 on D:) before opening any render. |
| 1. R&D | web search, built-in browser | Find a sharp NISMO red tach close-up (2020 or 2024), a night shot with the dimmer low and one 8-inch MFM gauge page; confirm the tach's scale end (C4) and whether the 2017+ MFM redrew the gauges (M10); compare type crops of CW-P1 and US24. Inspect the five goldens, and `PorscheAnalog`'s audit section in `D:\FH6\audit\2026-12-01\findings.md`. |
| 1b. Reuse gate | `kit-and-prebuild-reuse-gate` (KPR1 to KPR5) | Inventory the kit (`tach_ring_460`, `carbon_twill_surround`), the shared kits (`alcantara_black`, `lcd_backlight_mura`, `antiglare_matte_grain`, `shift_led_32_off/on`, `pod_crystal_170`, `spun_aluminium_chapter`), `common::needle_dial`, `seg7`, `shift`, `hero_gear`, `speed`, `housing.rs`, the hero library's carbon and machined materials. |
| 2. Penpot | `penpot` MCP (`gpu-lock --lane penpot`), `driver-glance-and-motion-audit` | Page `07 · GtrNismoMfd`: the Ø460 tach at (0, −20), the gear window or pod at its upper right, the 12-lamp row, six slots in real MFM styles, the NISMO red chapter preset; the glance test of the off-centre gear. |
| 3. ComfyUI | `kit-and-prebuild-reuse-gate` (KPR1, KPR4, KPR5, KPR8, KPR9), `comfyui-hero-textures` | The carbon-look meter surround and the fine pattern of the display face (brief), raw material words only. |
| 4. Blender | `kit-and-prebuild-reuse-gate` (KPR4, KPR5), `blender-hero-assets` | Re-run `tach_ring_460` at about 26 px wide; the LIBRARY GAP parts: the mesh-gear tooth ring with its emissive root mask, the carbon-weave face print, the amber needle and black hub cap, the thick pod ring. |
| 5. First build, direction check | `fh6-visual-review` (DC lines), `cold-reviewer`, `automotive-hardware-parity` (AHP1 to AHP7, AHP11, with the Retro rule and a 3× macro of ring and hub), `optical-oled-physics-audit` (OOP1 to OOP4, OOP11), `driver-glance-and-motion-audit` (DGM1, DGM2, DGM8, DGM10, DGM15), `design:design-critique` | Real cluster against render, both orders; `visual-review sheet` beside every finished Retro dash, `SkylineR34Mfd` and `ZNismoSport` above all. |
| 6. Build | `rust-best-practices`, `rust-skills`, `rust-patterns` | Slot choices parsed from `config.extra` when the config changes, never per frame; the 20 s histories in fixed ring buffers. |
| 7. Verify | `rust-testing`, `visual-review` | The mapping tests of RESEARCH.md section 4; goldens on lavapipe in WSL ([goldens.md](../../../../../docs/goldens.md)). |
| 8. Product page | `preview-export` | `mockups/GtrNismoMfd/index.html`; read the Penpot page `10 · Configurator` first. |
| 9. Handover | [HANDOVER_TEMPLATE.md](../../../../../program/HANDOVER_TEMPLATE.md) | Parts kept and departures; every Retro OSD key; the red-face note. |
| 10. Closing review | all four audit skills, `design:design-critique`, `design:accessibility-review`, `rust-review` with `rust-skills`, the six-lead panel ([panel.md](../../../../../.claude/skills/fh6-visual-review/references/panel.md)) | The 3B seat of `hmi-design-director`; the tech-artist seat checks the hardware reads at glance scale. |

## Reuse from the kit and common/

- `common::needle_dial`: the horology-style tach (true-black cavity, needle, hub) under the rendered ring and face.
- `common::seg7`: the gear pod's segmented LCD glyph with ghost segments, if the board takes segments (RESEARCH.md section 9, item 4).
- `common::shift`: the 12-lamp row with the real AUTO and MANUAL upshift logic and the strobe on the strip's own clock.
- `common::hero_gear`, `common::speed`: the gear and tabular speed in the LCD quadrant.
- `common::label` (LogoZone): the page name and the driven car's logo or custom name.
- `housing.rs`: the meter hood (Alcantara) as an OSD-toggled housing where the real car has one.
- Shared kits named by RESEARCH.md section 8: `alcantara_black` (`MclarenSlimDisplay`), `lcd_backlight_mura` (`SkylineR34Mfd`), `antiglare_matte_grain` and `shift_led_32_off/on` (`SimInputTrace`), `pod_crystal_170` (`ZNismoSport`), `spun_aluminium_chapter` (`T50Floodlit`).
- The hero library (`tools/asset-forge/src/hero/`): machined and knurled bezels, carbon, piano black, LED caps.
- LIBRARY GAP lines from RESEARCH.md section 8: mesh-gear tooth ring (about Ø420, emissive mask at the roots), carbon-weave face print (4096²), lit amber needle and black hub cap, thick machined pod ring (about Ø180, 22 px rim), MSDF atlas of an OFL segment font (DSEG7 Classic or similar).

## Assets

- Pre-build kit ([manifest](../../../../../assets/clusters/gtr_nismo_mfd/prebuild/manifest.json), [PREBUILD.md](../../../../../program/phases/07-cluster-factory/PREBUILD.md)): swatch `carbon_twill_surround` (Blender tile, 2×2 twill, the meter surround, 4096²); sprite `tach_ring_460` (Blender, 476 px at 1:1, rest key −135° and swing keys −160° and −110°; RESEARCH.md finds the real ring about 26 px wide, not the proposed 20 px).
- Recipe: [`recipes/gtr_nismo_mfd.rs`](../../../../../tools/asset-forge/src/recipes/gtr_nismo_mfd.rs), registered and empty.
- Commands: `cargo run --release -p asset-forge -- --lane cloud --masters gtr_nismo_mfd build --set gtr_nismo_mfd`, and for the kit `cargo run --release -p asset-forge -- --lane cloud prebuild gtr_nismo_mfd`. Queue each through `gpu-lock run --lane cloud`; run `asset-forge cloud down` after the batch ([cloud-gpu.md](../../../../../docs/cloud-gpu.md)).
- ComfyUI: the carbon-look meter surround and the display face's fine pattern (brief). Blender: the tach with its machined ring and the gear window, one shared slot frame, three light azimuths (brief), plus the gap parts above.
- Masters go to `D:\FH6\dashes\gtr_nismo_mfd\masters\`; the Google Drive folder is the fallback.

## Penpot

- Page `07 · GtrNismoMfd` in the master file (see [PENPOT.md](../../../../../docs/design/PENPOT.md)).
- Page and board IDs: not recorded (no board yet).
- Export boards at 3840 × 2160 to `D:\FH6\dashes\gtr_nismo_mfd\boards\`.

## Review commands

Run from the repo root. `VR="cargo run --release -p visual-review --"`; the commands are in [commands.md](../../../../../.claude/skills/fh6-visual-review/references/commands.md).

| Command | Lane |
|---|---|
| `cargo run --release -p preview-export -- --cluster GtrNismoMfd` (cockpit) | build it under `--lane build`, run it under `gpu.lock` |
| `$VR tiles mockups/GtrNismoMfd/02_mid_cruise_cockpit.png` and a `--zoom 3` tile of the ring and hub | none |
| `$VR glance mockups/GtrNismoMfd/<state>_cockpit.png --anchor cockpit --zone gear:... --zone speed:...` (the off-centre gear must pass 7:1) | none |
| `$VR unwrap mockups/GtrNismoMfd/02_mid_cruise.png --anchor cockpit --center 0,-20 ...` (count ticks, read the needle angle against θ(rpm)) | none |
| `$VR flash mockups/GtrNismoMfd/sequence --frames 30-41` | none |
| `$VR cvd mockups/GtrNismoMfd/03_redline_strobe.png` (green, yellow, red lamps by position too) | none |
| `$VR static` over the four states and `sequence` (the printed red zone and ring stay at or under 0.20) | none |
| `cargo test -p fh6-clusters gtr_nismo_mfd` (twice, no golden rewrite) | build lane, then `gpu.lock` (it renders) |
| `FH6_UPDATE_GOLDEN=1 cargo test -p fh6-clusters gtr_nismo_mfd` | lavapipe in WSL only |
| `cargo test -p fh6-clusters --test dash_gates` | build lane (no GPU) |
| `cargo run --release -p fh6-app --bin FH6_WheelDash -- --demo --cluster GtrNismoMfd --stats --bench-seconds 60 --bench-out mockups/GtrNismoMfd/live_bench.md` with `mock-udp` streaming | `gpu.lock`; tell TJX first |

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
