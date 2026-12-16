# SkylineR34Mfd: skills, tools and reuse

The root [SKILLS.md](../../../../../SKILLS.md) says how to call a skill, an agent or an MCP tool, and holds the GPU and build lock rules (section 5); [the phase 7 SKILLS.md](../../../../../program/phases/07-cluster-factory/SKILLS.md) maps the steps.

## By step

| Step | Skills, agents, MCP | What it means for this dash |
|---|---|---|
| Start | `fh6-hmi-design-rules`, `aesthetic`, `fh6-visual-review`, [DESIGN_BAR](../../../../../docs/DESIGN_BAR.md) §3 | Read PR #22's description (resume notes) and `D:\FH6\dashes\skyline_r34_mfd\FINDINGS_orch-retro_2026-12-01.md` |
| 1. R&D | web search, built-in browser | Done (RESEARCH.md §1–17). Still needed (§7): a photo of the F-TORQUE page itself, the BNR34 owner's manual pages for the MFD and the meters, Speedhunters' MFD photos. For orch-retro findings 1–3: the stock 0–180 km/h speedometer with its odometer window, the silver binnacle surround, the numeral colours (§8.10, §16.4) |
| 1b. Reuse gate | `kit-and-prebuild-reuse-gate` (`KPR1`–`KPR5`) | Recorded in RESEARCH.md §19; update it to the code as built (the ring is rendered with the face, `tach_ring_440` is not used) |
| 2. Penpot | one local copy through `gpu-lock take --lane penpot`, `mcp__penpot-<n>__*`; `driver-glance-and-motion-audit`; `automotive-hardware-parity` (`AHP11`) | Page `07 · SkylineR34Mfd`; a board round on orch-retro findings 1–5 before more code |
| 3. ComfyUI | `kit-and-prebuild-reuse-gate` (`KPR8`, `KPR9`), `comfyui-hero-textures` | Dial-face print and MFD pod plastic: v1 (reptile scales, dune ridges) and v2 (fabric folds, sand patches, seam crosses) failed vetting; v3 uses the raw-material wording that gave `PorscheAnalog` a clean grain (seeds 120121, 120122). Vet v3 at 1:1 and record it; the brief also asks for the late-1990s LCD grain with backlight bleed (the prebuild `lcd_backlight_mura` covers it) |
| 4. Blender | `blender-hero-assets` | Tach face, ring with the gear-window frame, hub cap, needle at 8 angles, mini speedometer bezel and face, MFD pods, G pod, speed frame, lamp caps, three key azimuths; add the silver binnacle surround if the board takes orch-retro finding 2 |
| 5. First build and direction check | `fh6-visual-review` (DC lines), `cold-reviewer`, `automotive-hardware-parity` (`AHP1`–`AHP7`, `AHP11`; AHP7 is the Retro line), `optical-oled-physics-audit` (`OOP1`–`OOP4`, `OOP11`), `driver-glance-and-motion-audit`, `design:design-critique`, the six panel agents and `review-panel-checker` | Not done. Freeze expectations, then a sheet of the real stock meter photo, the board and the render; the panel runs at the direction check too |
| 6. Build | `rust-best-practices`, `rust-skills`, `rust-patterns` | `mod.rs`, `model.rs` (scale, ATTESA, F-TORQUE), `hardware.rs` (sprites, light cross-fade, fallbacks), `mfd.rs` (pages, start-up) |
| 7. Verify | `rust-testing`; WSL lavapipe per [goldens.md](../../../../../docs/goldens.md) | 15 unit tests pass on e5f462b9 (thread); goldens, `dash_gates`, live bench and parked bench still to run |
| 8. Product page | `preview-export` | `mockups/SkylineR34Mfd/index.html` |
| 9. Handover | `program/HANDOVER_TEMPLATE.md` | not started; departures from RESEARCH.md §5–6; the Retro OSD keys; handover shots `docs/handover-shots/cluster-skyline_r34_mfd-*.png` |
| 10. Closing review | `fh6-visual-review` (V1–V26), `kit-and-prebuild-reuse-gate`, `automotive-hardware-parity`, `optical-oled-physics-audit`, `driver-glance-and-motion-audit`, `design:design-critique`, `design:accessibility-review`, `rust-review` with `rust-skills`, `mattpocock-skills:code-review`, the six-lead panel and its checker | Every seat reads `panel-context.md` and [tjx-verdicts.md](../../../../../.claude/skills/fh6-visual-review/references/tjx-verdicts.md) first; sibling sheet beside every finished Retro dash |

Optics: the meter lens is a plain acrylic reflection, Fresnel only ([optics.md](../../../../../docs/specs/optics.md) §3); no glass optics or thin film (RESEARCH.md §19, KPR2).

## Reuse from the kit and common/

From the branch's `RESEARCH.md` §19 (KPR2, KPR3):
- `common::needle_dial` (`DialScale` for rpm to angle, `NeedleDial` for the `needle` spring with feed-forward).
- `common::shift` (`ShiftLights`, `PodStyle`, `draw_pod`, `LimiterCue`), with `anim::StrobeClock` on the strip's own clock; outer lamps steady on the limiter.
- `common::bezel` (`Bezel`, `lit_rim`, `chamfer_level`, `over_clear`), `common::label` (`logo_zone`, `micro_label`), `common::VirtualLight`, `housing::shown` (no slab; only the MFD tiles keep their real pod bezel), `review::STATES` and `sequence_frame`.
- Kit: `paint::ImagePaint` over the mura texture for the LCD windows and tiles with the pixel grid procedural; MSDF text (Saira with a synthetic slant of 0.2) held by `anim::Hysteresis`; `common::ribbon::PathRibbon` in chunks of 8 for the 600-point history line; `Color::intensity` for dimming.
- New and private to this module (nothing in `common/` draws them): the MFD tile, the PEAK-quadrant dial, the F-TORQUE non-linear scale.
- No fluid, particles, mesh pass or glass optics.

## Assets

- Pre-build kit ([manifest](../../../../../assets/clusters/skyline_r34_mfd/prebuild/manifest.json)): `tach_ring_440` (Blender sprite, 456 px, three keys; not used because the board's dial is 480 px and the ring is rendered with the face), `lcd_backlight_mura` (computed: the LCD windows' and tiles' modulation, the pixel grid procedural), `diagonal_wear_streaks` (computed, optional: faint wear over the MFD glass). Deferred to the thread: the MFD tile housings and the dial-face print.
- Recipe: [skyline_r34_mfd.rs](../../../../../tools/asset-forge/src/recipes/skyline_r34_mfd.rs) is empty on `main`; the branch's recipe (ce421d86, v3 prompts in e5f462b9) makes the two ComfyUI textures and the Blender sprites (`tach_face`, `tach_bezel`, `hub`, `needle_0..7`, `mini_face`, `mini_bezel`, `pod_tile`, `pod_g`, `speed_frame`, `lamp_cap`) and writes `assets/clusters/skyline_r34_mfd/ASSETS.md`.
- Commands: `cargo run --release -p asset-forge -- --lane cloud --masters skyline_r34_mfd build --set skyline_r34_mfd`; the kit: `cargo run --release -p asset-forge -- --lane cloud prebuild skyline_r34_mfd`. Queue each with `gpu-lock run --lane cloud`.
- Masters go to `D:\FH6\dashes\skyline_r34_mfd\masters\`; Google Drive `FH6 WheelDash v2 - 4K Masters\skyline_r34_mfd\` is the fallback (the thread reported its Blender masters on Drive on 2026-11-29).
- Cloud spend: not recorded yet; add `asset-forge cloud spend` and `cloud down` to the handover.

## Penpot

Page `07 · SkylineR34Mfd` (`3e0af569-b4a5-8015-8009-03d1b1794066`) in the master file `e7ca6b81-c0d3-8029-8008-fd87488aab8f`, per the branch's `README.md`:

| Board | ID |
|---|---|
| State 01 idle · 4K | `e49e5e49-ddfa-80ee-8009-04dc68e298aa` |
| State 02 mid cruise · 4K | `e49e5e49-ddfa-80ee-8009-04dc9efb1eae` |
| State 03 redline strobe · 4K | `e49e5e49-ddfa-80ee-8009-04dcd2c9b201` |
| State 04 drift braking · 4K | `e49e5e49-ddfa-80ee-8009-04dd0707d1cf` |
| Motion · signature · presets | `e49e5e49-ddfa-80ee-8009-04d784079796` |

The v3 redraw of 2026-11-29 (the fuel dial swapped for the mini 0–180 speedometer) was made on these state boards; its exports for states 2–4 exist, state 1 timed out. How to write: [PENPOT.md](../../../../../docs/design/PENPOT.md). Export boards to `D:\FH6\dashes\skyline_r34_mfd\boards\`.

## Review commands

Run from the repo root of the branch worktree. `VR="cargo run --release -p visual-review --"`. The thread renders with `--out E:/fh6-scratch/slot-5-r34/mockups`; adjust the paths below to match.

| Command | Lock lane |
|---|---|
| `cargo run --release -p preview-export -- --cluster SkylineR34Mfd` | `gpu.lock` (local card) through `gpu-lock run`; the build through `--lane build` |
| `$VR sheet <stock R34 meter photo> mockups/SkylineR34Mfd/02_mid_cruise.png@cockpit --labels "real\|render"`, both orders and `--blur 8`; and board against render | none (CPU) |
| `$VR tiles … --zoom 3` on the hub cap, needle and gear window (`AHP12` macro); `$VR unwrap` and `$VR annotate --protractor` on the tach scale | none |
| `$VR glance mockups/SkylineR34Mfd/<state>_cockpit.png --anchor cockpit` with zones for gear, speed, lamp row, tile values | none |
| `$VR flash mockups/SkylineR34Mfd/sequence --frames 30-41` and `$VR motion mockups/SkylineR34Mfd/sequence` (strobe on the lamp row only, red zones steady) | none |
| `$VR static` over the four states and the sequence (printed ink, tile frames); `$VR stretch`; `$VR cvd` (red zones never colour-only: the ▲ and inverted caption) | none |
| `$VR blind mockups/SkylineR34Mfd --seed <n> --anchor cockpit --mask <logo zone>` | none |
| `$VR sheet` beside every finished Retro dash (`PorscheAnalog`, `RetroCyber`) | none |
| `cargo test -p fh6-clusters skyline_r34_mfd` (twice, no golden rewrite) | `--lane build` |
| `FH6_UPDATE_GOLDEN=1 cargo test -p fh6-clusters skyline_r34_mfd` on lavapipe in WSL | the WSL run; never on the card |
| `cargo test -p fh6-clusters --test dash_gates` | `--lane build`, no GPU |
| live bench: `mock-udp --scenario bmw_m4_cs` + `FH6_WheelDash --demo --cluster SkylineR34Mfd --stats --bench-seconds 60 --bench-out mockups/SkylineR34Mfd/live_bench.md`, a scaffold baseline, and the `parked` scenario | `gpu.lock`; tell TJX first, it draws on the main display |
| `preview-export --osd` (carousel, brand logo on car change, custom name, the Retro presets and colour keys) | `gpu.lock` |

View: cockpit only.
