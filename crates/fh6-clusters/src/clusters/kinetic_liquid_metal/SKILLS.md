# KineticLiquidMetal: skills, Blender plan and motion plan

Use the [cloud tools inventory](../../../../../SKILLS.md#cloud-dashboard-tools) and [review gates](../../../../../program/phases/07-cluster-factory/CLUSTER_PROMPT.md). At the 2026-12-28 checkpoint v15 still needs R0. Read the plans below as board targets unless the status names an existing part. No Penpot writer or ComfyUI model service was verified for this pass.

## Skills by step

| Step | Load | For this dash |
|---|---|---|
| Board | the `penpot` tools, `instrument-motion` (IM1), `fh6-visual-review`, `driver-glance-and-motion-audit` | Board v15 with all of item 1 in [TASK.md](TASK.md) on it, the photo of the mercury ring open beside it, then one R0 |
| Texture, before the plates | `comfyui-hero-textures`, `kit-and-prebuild-reuse-gate` | The ComfyUI part of this dash is the room in the mirror: a panorama of a dark studio, made as `studio_plate` makes it in `tools/asset-forge/src/recipes/liquid_glass.rs` |
| Plates | `film-grade-hardware`, `blender-hero-assets` | The table below in one session: the studio round that panorama, the channel, the flanks. Nothing that draws the drop |
| Code | `rust-best-practices`, `rust-testing`, `instrument-motion` | `mod.rs`, `physics.rs`. The integrated source has the restored flank constants. Keep pre-R0 checks separate from changes to the drawing. |
| Verify | `fh6-visual-review`, `optical-oled-physics-audit` | Held shift against held limiter; film and metal at 1:1; the card's time with a V12 |
| Closing review | the four audit skills, `rust-review`, then the six-lead panel (design hat 3C) | Run by orch-psychedelic |

## Blender plan

The drop, thread, drip and satellites are live metal computed in the shader. Blender supplies the channels and reflected room. Colours are linear and dimensions are in 4K pixels.

| Part | Material and finish | Light and edge | Texture | Status | Check at 1:1 |
|---|---|---|---|---|---|
| Channel floor | black anodised aluminium, turned: `mat::spun` [.085, .086, .092] at .42, rings 1.5 px apart | 8 px under the lips and 18 px wide; darkest under the thread | `track.png`, 504² runtime. See [master identity](RESEARCH.md#master-identity) before sizing a new master. | to model: the recipe extrudes a solid band, 28 px wide and 6 px high, with no channel in it. Its face tint is .018: raise the metal, lower `sc.rig.exposure` | rings that follow the arc |
| Channel walls and the two round end walls | the same metal, matte [.012, .012, .014] | upright; black on the lamp's side, faintly lit opposite | in `track.png` | new; `Part::mesh` swept over the 240°, because a lathe gives a closed ring with no ends | a wall with height, also at both ends |
| Channel lips, outer and inner | polished, `metal::ALUMINIUM` at .15 | rolled over 2 px, 4 px wide; the brightest 10° at least 7 times the darkest | in `track.png` | new | bright on the light's side, gone on the other |
| Flank hardware: G dish (R 86), brake tube, slip channel | the metal of the channel; the dish spun, the tube glass | the same lip and wall; one key-side highlight each | one sprite, same render scale as the track | drawn in code as outlines | same light and finish as the channel |
| Contact in the channel and the dish | the metal's own shadow and mirror image on the floor | test the proposed non-wetting curl. The 140° value is an inference for this surface. | `ao.png` and `height.png` of the new channel | not started | a thin dark line along both edges, darkest under the thread |
| The metal (live) | mercury, n 1.485 and k 4.546: .78 head-on, 1 at grazing; roughness .03 | a round section from the core to the outline (see Gaps); it dives at the core at 50° and stands upright at the outline | mirrors `studio_env.png` | built as a flat sheet with a 22 px edge | the window's hard edge on the upper left, its twin on the inner slope at the lower right |
| Oil film (live) | n 1.47, 900 down to 300 nm | follows the slope, thickest on the low side | computed film table | built, at its physical strength | a faint tint that never hides the window's edge |
| Studio, over everything | one window 30° x 60°, its centre about 40° up on the key's side; one narrow strip low on the other side; black straight above and below the horizon | no lamp covers the camera's axis; the window ends in a hard edge, with bars in it; in the frame it stands at .35 at most (v14: .94 in cruise), or .75 if R0 grants it | ComfyUI panorama on the cyclorama, then `studio_env.png`, 2048 px, octahedral | to redo: `front_fill` gave the flat top its one pale value, and on round metal it closes into a ring | you can name the window in the drop, in the thread and in the G drop |

The well is blackness, not a part: no ring, collar or glass boss. The recipe still lathes the collar of v13 (`collar_profile`): take it out.

After R0, test a single `Scene` in cockpit coordinates with every part at its true height, four soft lights round the plate, `sc.rig.exposure` about −4.5 and the existing [`img::cap_highlights`](../../../../../tools/asset-forge/src/img.rs) knee. Use [film-grade-hardware](../../../../../.claude/skills/film-grade-hardware/SKILL.md) steps 1–5. Sweep one `Part::mesh` with a material slot per band (`Mesh.mats`). The current `Part::extrude` gives one bevel and one material. Resolve master dimensions before rendering. Preserve the original plate.

## Motion plan

The comparison uses the [signed source](mod.rs) at `383fa6c9`. Proposed changes to the well, limiter and drop wait for R0.

For a cylinder count outside 1…16, [`star_mode`](physics.rs) uses c = 225 × `MODE_K` × (rpm / idle)². Substitute 800 rpm if idle is below 100 or nonfinite. See the [model comparison](RESEARCH.md#ring-model) for the measured and proposed bounds.

| What moves | Driven by | Model and constants | Drawn how | Status |
|---|---|---|---|---|
| Star shape | rpm, cylinders | nearest mode to half the firing frequency, 120 rpm hysteresis, 0.25 s morph. Keep the inner edge circular. | polar outline | free-drop selector in [physics.rs](physics.rs). The proposed ring factor needs Psychedelic review. |
| Size of the star | throttle, limiter | .06 at rest, + .08 on throttle, + .14 on the limiter; `ribbon` spring. To cap at crest R 148 and hollow R 127, so that count times height is .38 and the area stays within 5 % | outline | built, too deep (crest R 165) |
| Ring-down after an upshift | `gear` | kick .07, at most .12; Lamb's decay, at most 1.5 s. With mercury's 1e-7 m²/s (an open question in TASK.md): 4.6, 1.7, .86 and .53 s for modes 2 to 5 | outline | built with galinstan's times (2.8, 1.0, .52, .32 s) |
| Lean and slide | `g_lat`, vertical G | surface angle atan(a_lat ÷ (g + a_vert)) on `fluidSlosh`, slide at most 16 px | outline and offset | built |
| Flattening | braking | .3 per g, up to 2 g, on `fluidSlosh` | outline | built |
| Oil film | time since a throttle stab | thins with one over the square root of time from .25 s to 2.25 s, then stops; a rise of .3 in .2 s renews it | film over metal | built |
| Thread | rpm | `ribbon` spring with feed-forward behind a 60 rpm backlash; its highlight at most .50 in cruise, full from the shift zone on, and gone where the thread runs towards the light | arc of metal | built. Cruise p95 is 1.000 in the CPU control and 0.826 on v14. See [the readings](RESEARCH.md) |
| Thread mirrored in the drop's rim | the thread's end and colour | no motion of its own: it takes the thread's value of the frame | screened line, 5 to 6 px inside the outline | new, on board v15 first |
| Satellites | .12 s sustained cut before growth | Trial radius 1.89 times neck (Rayleigh–Plateau). Each shedding crest must lose the volume of its satellite. Grow over .12 s, retract over .30 s. | small drops | v14 selects hollows 0 and 2 in mode five. The archived board shows five. Resolve count and recoil together. |
| Drip | limiter | nominal 5 releases/s while supplied, .22 s flight. Only the tip light strobes. | drop and strobe | shift lamp colour in source. Check a white light on the board and prove the released drops reach the moving ring. |
| Light in the metal at the shift | `shift_rpm`, `limiter_held`, `no_shift_cue` | on its exact frame, steady, no spring; out on the first limiter frame and for as long as `sig.limiter_held` is set; an upshift clears the hold timer | `env_gain` per channel for the whole metal, no extra draw, and a screened band on the slope at the gear, 15 px wide under a crest and 10 px in a hollow | built as an even band at R 100 (`LIP_R`, `LIP_HALF`) that stays lit on the limiter |
| Gear | `gear`, `shift_rpm`, limiter | changes on its frame; a steady cue at the shift; a 2 Hz pulse once the limiter has held for .5 s; neither with `no_shift_cue` | `HeroGear` | built |
| Studio light in the metal | `g_lat` | `VirtualLight`: 25° at 1.5 g, 0.150 s, critically damped; the studio turns with it, so both images of the window run 25° round the ring, about 53 px outside and 41 px inside | studio angle | built |
| Flank drops | G, brake, slip | 48 px per g; column; 0 to 30° | metal drops | integrated. Check slip caution above 8° and label contrast. |

### Limiter signals

Trace [`Signals`](../../../../fh6-kit/src/cluster.rs), [`ShiftLights`](../../common/mod.rs) and [`LimiterCue`](../../common/shift.rs) separately. Here “raw” means the kit's `on_limiter` latch, which enters at 98.5% and clears below 97.5%. The kit holds the look for up to 0.5 s after a cut. A gear change or a drop more than 10% below the limiter clears that tail. If the raw cut is still active, the look remains held until it releases. The integrated lights read the live palette and `shift_lamp()`. The family-orange requirement belongs to the v15 board.

| Effect | Integrated v14 | Demonstrate for v15 |
|---|---|---|
| Shape | `LimiterCue::update_on_limiter` already reads `on_limiter || limiter_held`. Its 80 ms ramp feeds amplitude and finger mix. RPM still passes through the 60 rpm backlash to the mode ladder and thread. | Check mode, lean and silhouette through troughs. Keep the physical pointer separate from light governed by `light_rpm()`. |
| Shift stretch and lip | `update_split` can keep the shift latch true via `shift_look_holds()`. `shift_lit()` still lights both at the cut. | Retain threshold and latch behaviour. Show the lip light out and the thread dim throughout the held limiter. |
| Satellites and falling drops | Raw cut drives `limiter_s`, growth, `Drips::step` emission and the gear pulse input. A trough resets the delay and neck. Drops already in flight continue. | Keep non-flashing motion continuous through bounce. Suppress the pulse for Steady and `no_shift_cue`. |
| Tip light | `Revs::since`, `drip_level` and `tip_drip` gate directly on raw cut, even when shared lights hold. | Use `limiter_light_on(style)` for the light alone. Strobe at 10 Hz from a lit first frame. Breath at 2 Hz and Steady must survive troughs without restarting. |

Compare held shift, both cut phases, 3/5/8% dips, same-gear lift, upshift, top gear and explicit veto. Record signal values alongside the visible response. A held shift latch does not prove that the lip went dark.

Every one must land: `animating()` has to turn false at a steady cruise.

## Reuse

- `common::{HeroGear, ShiftLights, VirtualLight, LimiterCue}`, `label::logo_zone`; the kit's `Hysteresis` for the digits.
- `Outline::Polar`, added to the kit for this drop; one smooth curve, no creases. Its second mode takes a negative height: (10, -.012) widens a crest's radius from 53 to 90 px at the same reach. Use it only if R0 still calls the crests pointed, and log it: the photo has none (.0005).
- `prebuild/` in the asset folder: eight computed files (mercury, chrome, oil films).
- Do not use `common::liquid`'s tilt: it takes longitudinal G where vertical G belongs. This dash has its own `physics::surface_tilt`.

## Commands

Run source checks from the workspace root in an available cloud build slot. Record the exact head and count the tests that ran.

```
cargo test --locked --offline -p fh6-clusters --lib kinetic_liquid_metal
cargo clippy --locked --offline -p fh6-clusters --lib --tests -- -D warnings
cargo test --locked --offline -p fh6-clusters --test dash_gates --test review_panel_gate
```

These desktop examples are historical. For later review, match the executable to the candidate and preserve earlier outputs. Check `sequence` 30–41 for the original symptom, `held_sequence` 12–41 for shift, 45–71 for limiter and 72–74 for upshift. Use a longer hold for the one-second count and 3–6 Hz audit.

```
cargo run --release -p asset-forge -- --masters kinetic_liquid_metal build --set kinetic_liquid_metal
cargo run --release -p preview-export -- --cluster KineticLiquidMetal --out D:\FH6\dashes\kinetic_liquid_metal\renders\<date>_<label>
cargo run --release -p visual-review -- flash <render folder>\KineticLiquidMetal\held_sequence --frames 45-71
```

## Gaps

- KIT GAP: a section for `Outline::Polar` that runs from an inner radius to the outline. With u the share of the way, the slope is sin ψ = 1.766 u - .766: 50° down into the core, level at u .43, upright at the outline. It has no ridge, because it does not use the distance to the edge. Ask the coordinator. Until then `PUDDLE_H` and `PUDDLE_EDGE` at 43 px round the outer slope; v4's ridge stays away while the crests keep a radius over 43 px (53 px on the calmer star).
- The kit cannot look up a thin film by the metal's slope; only its head-on colour is used. Logged with the coordinator.
- Earlier reports flagged `common::liquid`'s tilt law and notches in Exo 2 “4” and “9”. Recheck the active kit and actual typeface before carrying either report forward.
- Photos: the three links in AGENTS.md. No photo of oil on mercury is on file. TJX said "yes do all" to reference photos (2026-12-08); take freely licensed ones and list each in `research\SOURCES.md`.
