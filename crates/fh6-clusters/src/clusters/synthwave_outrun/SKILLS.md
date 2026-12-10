# SynthwaveOutrun: skills, tools and reuse

Root [SKILLS.md](../../../../../SKILLS.md) says how to call a skill, an agent or an MCP tool, and its section 5 holds the GPU, Penpot and build lock rules; the phase 7 [SKILLS.md](../../../../../program/phases/07-cluster-factory/SKILLS.md) maps the steps.

## By step

| Step | Load | What it means for this dash |
|---|---|---|
| Start | `fh6-hmi-design-rules`, `aesthetic`, `fh6-visual-review`, [DESIGN_BAR](../../../../../docs/DESIGN_BAR.md) §3 | Read [RESEARCH.md](RESEARCH.md), [sci-fi.md](../../../../../docs/design/families/sci-fi.md), the Retro wish in [CATALOG.md](../../../../../program/phases/07-cluster-factory/CATALOG.md), and the siblings' notes [retro_cyber/RESEARCH.md](../retro_cyber/RESEARCH.md) and [glyph_dot_matrix/RESEARCH.md](../glyph_dot_matrix/RESEARCH.md). |
| 1. R&D | web search, `anthropic-skills:built-in-browser` | Find one clear photo of the Out Run screen in a cabinet (HUD position, scanline look) and one Electro Multivision screen photo (Toyota downloads); look for a 1986 19-inch arcade monitor data sheet (triad pitch, faceplate thickness, tint, C13); confirm the CRT shut-down collapse. Fetch the Commons and Toyota URLs into the Drive references and `D:\FH6\dashes\synthwave_outrun\research\`. |
| 1b. Reuse gate | `kit-and-prebuild-reuse-gate` (`KPR1` to `KPR5`) | No kit; inventory `chrome_matcap` and `chrome_fresnel`, the `assets/scifi/` masks, `common/` and the hero library; send the five `LIBRARY GAP` lines through the coordinator. |
| 2. Penpot | `penpot-<n>` tools after `gpu-lock take --lane penpot`; `driver-glance-and-motion-audit` (board checks), `automotive-hardware-parity` (`AHP11`) | Page `07 · SynthwaveOutrun`: the letterbox (1400 × 520 cockpit, 1700 × 400 hood) split by the horizon at y −40, the sliced sun (radius 170, 14 slats) behind the gear, the 16-pod crown strip, chrome speed to the right, the grid band, the ridge, the tube's bezel and glass; 4 states per view, the sunrise, beam-overdrive and raster-repaint motion notes, the boot. |
| 3. ComfyUI | `kit-and-prebuild-reuse-gate` (`KPR1`, `KPR4`, `KPR5`, `KPR8`, `KPR9`), then `comfyui-hero-textures` | The P22 phosphor screen grain (4096² seamless greyscale, a 3 to 5% modulation of lit areas only) and the grain of the moulded black ABS dash hood. Raw-material prompts only. |
| 4. Blender | `kit-and-prebuild-reuse-gate` (`KPR4`, `KPR5`), then `blender-hero-assets` | The CRT faceplate swatch (dark-tinted curved glass with an aluminised phosphor backing, three light azimuths) and the ABS dash-hood swatch with normal and roughness passes, for the `dash` bezel. |
| 5. Direction check | `fh6-visual-review` (DC lines, `cold-reviewer` once), `automotive-hardware-parity` (`AHP1`–`AHP7`, `AHP11`, Retro rule), `optical-oled-physics-audit` (`OOP1`–`OOP4`, `OOP11`), `driver-glance-and-motion-audit` (`DGM1`, `DGM2`, `DGM8`, `DGM10`, `DGM15`), `design:design-critique` | Reference set: the Out Run screen and cabinet photos and the Electro Multivision photo beside the render; the sibling sheet against the finished Retro dashes, `RetroCyber` first. |
| 6. Build | `rust-best-practices` first, `rust-skills`, `rust-patterns` | Scanlines computed analytically (width grows with √brightness); the `config.extra` keys `SynthwaveOutrunPhosphor`, `SynthwaveOutrunChrome`, `SynthwaveOutrunMask`, `SynthwaveOutrunScanlines`, `SynthwaveOutrunGlass`, `SynthwaveOutrunBezel`. |
| 7. Verify | `rust-testing`, `optical-oled-physics-audit` (`OOP9`), `driver-glance-and-motion-audit` (`DGM12`) | Commands below; both views; burn-in when parked. |
| 8. Product page | built by `preview-export` | Read the Penpot page `10 · Configurator` first. |
| 9. Handover | [HANDOVER_TEMPLATE.md](../../../../../program/HANDOVER_TEMPLATE.md) | The Retro `config.extra` keys listed; the CRT dialect and the accent-role question for the lead (RESEARCH §9). |
| 10. Closing review | step 5 in full, `kit-and-prebuild-reuse-gate` (`KPR1`–`KPR9`), `design:accessibility-review`, `rust-review` with `rust-skills`, then the six-lead panel (`hmi-design-director` with hat 3C, `hmi-ux-lead`, `research-scout-lead`, `tech-artist-lead`, `rust-systems-lead`, `qa-release-lead`) and `review-panel-checker` ([panel.md](../../../../../.claude/skills/fh6-visual-review/references/panel.md)) | Findings and yes/no only. |

## Reuse from the kit and common/

- `fh6_kit::perspective`: the pinhole camera and road-curvature model for the ground grid (f = 900 px) and its κ shift.
- `fh6_kit::optics` and `OpticalGlass`: the faceplate's reflection and rim (RESEARCH §8).
- `common::shift` (`ShiftLights`, `RevLimiterStrobe`): the 16-pod crown strip, strobing on its own clock.
- `common::hero_gear`: the gear on its feathered dimming pad and the gear-change timing.
- `common::speed` (`TabularSpeed`): three digits with leading zeros blanked, as Out Run draws them.
- `common::label` (`MicroLabel` in Chakra Petch, `LogoZone`); `housing.rs` for the tube bezel toggle.
- `fh6_kit::text` (MSDF Saira Condensed 800 from `assets/fonts/saira-condensed`, sheared 10°), `anim`, `palette` (mapped into the P22 triangle), `logo::CarLogo`.
- Other kits: `chrome_matcap` and `chrome_fresnel` (KineticLiquidMetal, FaradayMandala) for the chrome speed bands.
- `assets/scifi/`: `scanline_2px.png` and `scanline_3px.png` as fallbacks only (they cannot widen with brightness); `phosphor_triad.png` as the `aperture` mask option (it is a Trinitron grille, not a slot mask).
- What the kit lacks ([RESEARCH.md](RESEARCH.md) §8): a slot-mask phosphor screen tile (computed, 6 px triad pitch, plus a delta variant), a P22 phosphor grain (ComfyUI), a faceplate halation kernel (computed), a CRT faceplate swatch (Blender), a moulded black ABS dash-hood swatch (Blender, ComfyUI grain).

## Assets

- **Pre-build kit:** none.
- **Recipe:** [synthwave_outrun.rs](../../../../../tools/asset-forge/src/recipes/synthwave_outrun.rs), registered and empty. Replace the body of its `build`.
- **Commands:**
  - `cargo run --release -p asset-forge -- --lane cloud --masters synthwave_outrun build --set synthwave_outrun`
  - `cargo run --release -p asset-forge -- --lane cloud prebuild synthwave_outrun` only if a kit is added for it
- **Work the research calls for:** ComfyUI, the P22 phosphor grain and the ABS grain; Blender, the faceplate and dash-hood swatches; computed, the slot-mask tile and the halation kernel. The brief's "procedural only" sun, grid and ridge stay procedural; the asset rule and the Retro rule still need the bespoke ComfyUI and Blender assets. Every asset at 4K, a row in `assets/clusters/synthwave_outrun/ASSETS.md`.
- **Masters:** `D:\FH6\dashes\synthwave_outrun\masters\` (`--masters` writes there first); Google Drive `FH6 WheelDash v2 - 4K Masters\synthwave_outrun\` is the fallback.

## Penpot

- Page `07 · SynthwaveOutrun` in the master file (ID in [PENPOT.md](../../../../../docs/design/PENPOT.md)). Page and board IDs: not recorded (none in `README.md`; no `HANDOVER.md`).
- Take a copy with `gpu-lock take --lane penpot` and use only that copy's tools. Export every board to `D:\FH6\dashes\synthwave_outrun\boards\`.

## Review commands

Run from the repo root. `gpu-lock` is `"$USERPROFILE/Documents/Dash_Tools/bin/gpu-lock.exe"`; the thread name is `Build SynthwaveOutrun dash`.

| Command | Lane |
|---|---|
| `cargo run --release -p preview-export -- --cluster SynthwaveOutrun` (cockpit and hood) | GPU: `gpu-lock run` (local card) |
| `cargo run --release -p visual-review -- glance` (speed 4.5:1 through the chrome cut, the gear on its pad), `static` for both views (grid, ridge, idle slat), `flash mockups/SynthwaveOutrun/sequence --frames 30-41` (only the strip; the sun never), `motion`, `tiles --zoom 3` (scanlines and mask at 1:1 for moiré), `stretch`, `cvd`, `blind`, `sheet`, `annotate` ([commands.md](../../../../../.claude/skills/fh6-visual-review/references/commands.md)) | no GPU lock; the cargo run takes `--lane build` |
| `cargo test -p fh6-clusters synthwave_outrun` (goldens on lavapipe in WSL, [goldens.md](../../../../../docs/goldens.md)) | `--lane build`; never a card golden |
| `cargo test -p fh6-clusters --test dash_gates` | `--lane build`, no GPU |
| `cargo clippy -p fh6-clusters -p asset-forge --all-targets -- -D warnings`; `rustfmt --edition 2021 --check` on this folder and the recipe | `--lane build` (`rustfmt` needs no lock) |
| Live bench: `cargo run --release -p fh6-app --bin FH6_WheelDash -- --demo --cluster SynthwaveOutrun --stats --bench-seconds 60 --bench-out mockups/SynthwaveOutrun/live_bench.md` with `mock-udp --scenario bmw_m4_cs`, then with `--scenario parked` (the standby raster), and once on a scaffold dash; switch cockpit and hood repeatedly for `DGM12` | GPU: `gpu-lock run`; tell TJX first |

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
