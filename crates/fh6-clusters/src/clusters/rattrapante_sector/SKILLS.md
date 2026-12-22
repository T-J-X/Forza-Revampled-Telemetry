# RattrapanteSector: skills, tools and reuse

Root [SKILLS.md](../../../../../SKILLS.md) says how to call a skill, an agent or an MCP tool, and holds the GPU and build lock rules (section 5); the per-step table of the phase is [program/phases/07-cluster-factory/SKILLS.md](../../../../../program/phases/07-cluster-factory/SKILLS.md).

## By step

| Step | Load | What it means for RattrapanteSector |
|---|---|---|
| Start | `fh6-hmi-design-rules`, `aesthetic`, `fh6-visual-review`; read [DESIGN_BAR](../../../../../docs/DESIGN_BAR.md) once | Render the scaffold (cockpit and hood) as the "before". |
| 1. R&D | web search, the built-in browser | Start from [RESEARCH.md](RESEARCH.md). Open the 13 photos of §2 at full size (none were viewed). Measure hand tails and counterweights on photo 1; time a slow-motion rattrapante snap if a video exists; research the 1930s sector gauges, the Porsche 992.2 shift-at-12, AiM/MoTeC per-gear thresholds and the horology texts (§9 item 11). |
| 1b. Reuse gate | `kit-and-prebuild-reuse-gate` (KPR1–KPR5) | Vet `spun_titanium_arc_rail` at 1:1; list the shared studies below. |
| 2. Penpot | `penpot` MCP (copy from `gpu-lock take --lane penpot`), `driver-glance-and-motion-audit` | Page `07 · RattrapanteSector`: the fan fitted to 1440×560 and to 1760×400 (R ≤ 938 or narrower), the hands passing behind the lens, the catch-up in its steps, the shot group, limiter; four states per view. AHP11 checks. |
| 3. ComfyUI | `kit-and-prebuild-reuse-gate` (KPR1, KPR4, KPR5, KPR8, KPR9), `comfyui-hero-textures` | RESEARCH.md names no ComfyUI gap; CLUSTER_PROMPT still needs one bespoke ComfyUI asset visibly used. Decide it at step 1b (for example a surface for the rail or the batons' lume fill), raw material words only. |
| 4. Blender | `kit-and-prebuild-reuse-gate` (KPR4, KPR5), `blender-hero-assets` | Lume baton sprite (polished frame, matte lume fill, unlit and lit keys), pink-gold matcap for the main hand if the board takes the metal pairing; the rail from the spun-titanium swatch; the hidden pivot cap. |
| 5. First build, direction check | `fh6-visual-review` (DC lines, `cold-reviewer` once), `automotive-hardware-parity` (AHP1–AHP7, AHP11), `optical-oled-physics-audit` (OOP1–OOP4, OOP11), `driver-glance-and-motion-audit` (DGM1, DGM2, DGM8, DGM10, DGM15), `design:design-critique` | Hold the hands and batons against the Double Split photos; sibling sheet against the finished Hypercar dashes. |
| 6. Build | `rust-best-practices`, `rust-skills`, `rust-patterns` | The scale, capture, hold, snap, [f32; 10] ratio table and [f32; 5] shot ring as plain Rust with tests. |
| 7. Verify | `rust-testing`, `fh6-visual-review` | Goldens on WSL lavapipe ([goldens.md](../../../../../docs/goldens.md)); EV, diesel and 12,000 rpm cars (DGM11). |
| 8. Product page | — | `mockups/RattrapanteSector/index.html`; read Penpot `10 · Configurator` first. |
| 9. Handover | — | [HANDOVER_TEMPLATE.md](../../../../../program/HANDOVER_TEMPLATE.md); departures of RESEARCH.md §9; clutch status from check C. |
| 10. Closing review, panel | review skills as in the phase table; agents `hmi-design-director` (hat 3B), `hmi-ux-lead`, `research-scout-lead`, `tech-artist-lead`, `rust-systems-lead`, `qa-release-lead`, `review-panel-checker` | Accessibility covers the band cue without colour (arc length, ticks at ±100 and ±300). |

## Reuse from the kit and common/

- Pre-build kit: swatch `spun_titanium_arc_rail` (Blender disc, 4096², anisotropy 0.9, roughness 0.26, `_normal`, `_rmh`).
- Shared studies (RESEARCH.md §8): `spun_titanium` and `titanium_ring_480` (LfaV10Nurburgring), `brushed_titanium` (KoenigseggGyro), `polished_steel_matcap` (PaganiHorologerie) for hand facets and the pivot cap, `brushed_steel_linear` (BugattiTourbillon) for a blued-steel base.
- `fh6_kit::OpticalGlass` and `fh6_kit::optics` for the sapphire lens (flat top over the gear; the bevel kink is the honest sign of glass).
- `common::needle_dial` (the family's horology tach: needle spring, light-driven facets) as the base for the hands; `common::VirtualLight` for the rail and hand ridges; `common::shift` for the baton chord; `common::hero_gear`; `common::speed`; `common::label` (Michroma `wide` name, `LogoZone`); `common::type_sets`.
- `fh6_kit::anim` (`needle` and `snap` springs), `fh6_kit::Hysteresis` (150 rpm on baton stages).
- `housing.rs`, `review.rs`.
- LIBRARY GAP lines (RESEARCH.md §8): blued-steel thin-film matcap (computed from optics.md §9), lume baton sprite (Blender), pink-gold polished matcap (Blender).

## Assets

- Pre-build kit: `spun_titanium_arc_rail`. Command: `cargo run --release -p asset-forge -- --lane cloud prebuild rattrapante_sector`.
- Recipe: `tools/asset-forge/src/recipes/rattrapante_sector.rs`, registered, empty body.
- Build: `cargo run --release -p asset-forge -- --lane cloud --masters rattrapante_sector build --set rattrapante_sector` under `gpu-lock run --lane cloud`.
- Blender: the baton sprite, the pink-gold matcap, the rail render from the swatch. ComfyUI: one bespoke surface to be chosen at step 1b. Each visibly used, each with an `ASSETS.md` row.
- Masters: `D:\FH6\dashes\rattrapante_sector\masters\`; Google Drive `FH6 WheelDash v2 - 4K Masters\rattrapante_sector\` is the fallback.

## Penpot

Page `07 · RattrapanteSector` in the master file ([PENPOT.md](../../../../../docs/design/PENPOT.md)). Page and board IDs: not recorded (no board yet). Export boards to `D:\FH6\dashes\rattrapante_sector\boards\`.

## Review commands

| Command | Lock lane |
|---|---|
| `cargo run --release -p preview-export -- --cluster RattrapanteSector` (cockpit and hood) | build lane to compile, then `gpu.lock` |
| `cargo test -p fh6-clusters rattrapante_sector` (goldens: WSL lavapipe only) | build lane; GPU on lavapipe |
| `cargo test -p fh6-clusters --test dash_gates` | build lane (no GPU) |
| `VR="cargo run --release -p visual-review --"`; `$VR glance` on the four cockpit and four hood states with gear and speed zones | none (CPU) |
| `$VR unwrap mockups/RattrapanteSector/02_mid_cruise.png --anchor cockpit --center 0,640 --radius <inner>,<outer> --from 215 --to 325` (12 o'clock is 270°; the pivot lies below the frame) to read the hand angles on the arc; `$VR annotate ... --protractor 0,640,<R>` | none |
| `$VR sheet mockups/RattrapanteSector/sequence/frame_{39..50}.png ...` for the split, hold and snap; `$VR flash ... --frames 30-41`; `$VR motion` | none |
| `$VR static` over the four cockpit states plus `sequence`, and the four hood states (rail, arc, unlit batons) | none |
| `$VR tiles ... --zoom 3` on the pivot root, lens rim and hand tips (AHP12); `$VR cvd`; `$VR blind ... --mask <logo zone>` | none |
| Live bench with `mock-udp` (`bmw_m4_cs`, then `parked`): `cargo run --release -p fh6-app --bin FH6_WheelDash -- --demo --cluster RattrapanteSector --stats --bench-seconds 60 --bench-out mockups/RattrapanteSector/live_bench.md` | `gpu.lock` (tell TJX first) |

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

## Motion plan (IM1, 2026-12-22)

One value per part per frame. "Token" is `data/design_tokens.json`, "spec" REV-LIMITER-SPEC section 4, "skill" the `instrument-motion` skill, "board" board v3 (R0 PASS); a constant marked *guess* has no source yet and is judged on the sequence.

| Part | Driven by | Model | Constants and their source |
|---|---|---|---|
| Main hand (`motion::MainHand`) | `rpm` | spring with feed-forward; shown value always between its last place and the data | `needle` 0.070 s, zeta 0.75 (token); rests on the peak of a bounce within 200 rpm of the limiter, 0.1 s still, then 400 rpm/s; no feed-forward for 0.15 s after a gear change (skill) |
| Split hand (`catchup::CatchUp`) | the angle it had on the last frame in the gear that was left, then the main hand | held 1.2 s to the pixel, also while the scale turns under it; the jaws open one frame before it leaves, then a snap onto the main hand, no overshoot | 1.2 s (board); `snap` 0.102 s, zeta 1.0 (token) |
| Split-seconds wheel: teeth and pins | the split hand's angle, 1:1 (hand and wheel are one piece) | none of its own; the teeth blur at speed and are sharp from the capture's own frame | 180 teeth, pitch 2 degrees (Lead · Design, 2026-12-22); blur from a quarter to half a pitch a frame, speed smoothed over 0.1 s (skill); a pair of pins every 60 degrees. The ring under the teeth stands still: turned steel looks the same at any angle |
| Clamp arms | the clamp state: shut on the capture's own frame | shut at once, open on the `snap` spring | open by 5 degrees left, 3.2 right, about 9 px of daylight at the nose (*guess*, judged on the film strip) |
| Blade springs | their arm's opening | bend with it: turned about their foot by a fixed ratio | -6.4 degrees left, 7.6 right, so the tip stays on the arm's back (computed from the two pivots) |
| Column wheel | captures and catch-ups counted | `snap` spring, one tooth a step | 360/14 degrees: 14 ratchet teeth, seven columns |
| Scale: ticks, batons, numerals, coach marks, light on the track | idle, shift point and limiter of the live car | critically damped, all on one spring; at once for another car | 0.9 s (skill) |
| Shadows of the hands, arms and blades | their part's angle and the light | drawn live, thrown away from the light | 1.28 px for each px of height (film-grade-hardware): main hand 9 px, split hand 13 px and softer on the dial and 4 px on the main hand, arms 11, blades 6 |
| Light on every metal part | `g_lat` | `VirtualLight` spring; keys cross-faded, a turning part by its own angle | -135 degrees, 25 degrees of swing at 1.5 g (token) |
| Shift light: track, lume, lens setting | rpm at or over the shift point | whole on the crossing frame, off by decay; at 0.4 while the red sector is lit, so the shift stays the brightest state (RL11) | time constant 25 ms, 0 under 1e-4 (skill; token `motion.shiftLights` wants it gone in about 50 ms); lets go 120 rpm under (token `revStages`, RL10) |
| Red sector | `on_limiter` | as above | in at 98.5 %, out at 97.5 % of the limiter (shared Signals) |
| Double baton's inlay | `on_limiter` | dark until then (Lead · Design, 2026-12-22: the limiter lights one piece that is dark at the shift point); 10 Hz, lit on its first frame, its dark half at a fifth of the light | spec, RL13, RL14 (reduced flash: a 2 Hz breath 40 % deep) |
| Start-up sweep, both hands | the race flag, once | up 0.35 s, back 0.30 s, never under the live value | token `motion.ignitionSweep` |
| Speed digits | `speed` | hysteresis | token `speedDisplay` |
| Coach marks and the split hand's verdict | the capture's distance from the shift point of the gear that was left | on from the frame that confirms the shift to the end of the catch-up | go within 100 rpm, caution within 300, warning beyond (board) |
| Ticks between the shift point and the limiter | the live car's red sector | redrawn with the scale | one per 20 rpm where that leaves 12 px, else per 50 or 100, every 100 longer (Lead · Design, 2026-12-22) |
| Shot group | each upshift's distance from the shift point | a dot lands on the frame that confirms the shift | board |

Every mover snaps on the first frame, for another car, on a change of the race flag and after a gap of 0.09 s or more.

## Review states beyond the board's car (RL15, RL16, RL22)

Held states, both views: cruise, build-up, at the shift under the limiter, on the limiter, a held catch-up.

| Car | Idle, shift, limiter (rpm) | What it must show |
|---|---|---|
| Board's car | 900, 7,760, 8,000 | the red sector's 240 rpm at 83 px for each 100, a tick per 20 |
| Low revs (a diesel) | 700, 4,200, 4,500 | five numerals with room between them, no tick closer than 12 px in the red sector |
| High revs | 2,000, 11,600, 12,500 | the red sector's 900 rpm at 22 px for each 100: a tick per 100; no numeral hangs over the envelope |
| EV or a car with no shift cue (`no_shift_cue`) | 0, none, 16,000 | no build-up, no shift light, no coach; the limiter still lights its one piece |

Rev-limiter lines that need no render:

- **RL8** yes: `lights.rs` and `catchup.rs` read the raw `rpm`, `shift_rpm`, `on_limiter` and `limiter_held`; no spring decides a stage.
- **RL9** yes: `Lights::update` puts a stage's light on whole on the frame of the crossing; the strobe's first frame is lit (tests in `lights.rs`).
- **RL10** yes: the shift stage lets go 120 rpm under its threshold and on an upshift's own frame (tests).
- **RL15** yes in code: 12 o'clock is `shift_rpm` and the stop is `limiter_rpm` of the live car, on no rounded scale end (tests in `geom.rs`).
- **RL16**: the places of the numerals are tested; whether they read is answered on the renders of the four cars above.
- **RL17** yes: with `no_shift_cue` neither the stages nor the coach run, and the limiter still lights (tests).
