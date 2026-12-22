# AmgOneF1: skills, plans and commands

The root [SKILLS.md](../../../../../SKILLS.md) says how to call a skill, an agent or an MCP tool and holds the lock rules (section 5). This page holds only what is special to this dash. The design is v8, "the revs light the room" ([AGENTS.md](AGENTS.md), [RESEARCH.md](RESEARCH.md) "v8").

## Skills by step, where this dash is special

| Step | Use | Here |
|---|---|---|
| Board | Penpot seat from `gpu-lock take --lane penpot`, `driver-glance-and-motion-audit`, `automotive-hardware-parity` | the room is a picture made from Blender passes; every digit, line and colour on top of it is live text and vectors in Penpot |
| ComfyUI | `comfyui-hero-textures`, `KPR8`, `KPR9` | one plate: thin stage haze on black. It is flattened, made seamless and used only to break up the light in the air. Prompt the smoke alone, never a stage or a dash |
| Blender | `film-grade-hardware`, `blender-hero-assets` | the hall, the gears and the frame; the plan is below |
| Motion | `instrument-motion` | the plan is below; one value per part per frame |
| Review | `fh6-visual-review` | put the real screen (`research\references\`, the 1920 x 1440 press photo) beside every render at one scale; look at the frame, the carbon and the gear's edges at 3x |

## Blender plan

One scene, one eye: the camera stands 800 px in front of the gear's plane with a lens shift, so the vanishing point is (0, -64) in local px and 1 px on the gear's plane is 1 px on the screen.

| Part | Built as | Finish |
|---|---|---|
| Gears R, N, 1 to 10 | chiselled solid: the glyph's exact distance field gives an even bevel to a flat face; own cell of 260 x 330 | polished aluminium bevel (roughness .13), satin light face |
| Ceiling | 60 channels between fins that run to the vanishing point; the channel is a diffuser, the fin has a chamfer that catches its light | black titanium fins, bare aluminium edges |
| Floor | plates with chamfered seams, slots that read as round dots, lacquer over anodising | dark lacquer, so it mirrors the gear and the blades |
| Blades | a rail with a light channel in its crown, along one curve per side | red anodised, brushed |
| Crescents | lens-shaped glass with a rounded edge; the light sits in the rim and the middle stays clear, so the digit stands on black | glass, index 1.52 |
| Ring and boost rods | nine glass blocks on a machined rim; two glass rods in turned collars | smoked glass, polished aluminium |
| Ledge | one swept profile: lip, land, channel with a glass pipe, console | satin, bright and dark metal side by side |
| Frame | polished roll, satin land, dark inner wall; a carbon lip (2x2 twill, light and dark tows); an arched plinth with a pocket of black glass for the logo. Ten short strips close to the edges make the hot spots; a broad light turns every edge evenly grey | dark titanium, carbon under clear coat, brushed titanium |

**Passes.** Each light is rendered alone and added in linear light: the dark hall, the floor's pool, the ceiling's 12 sections, the head at each step, blades, both crescents, ring, the gear's face. White light only; the code tints it with palette roles. Nothing baked carries a state.

**Rules learned here**
- Bevel a numeral from its distance field. Blender's curve bevel tears at the inner corners of 4, 5 and 7.
- Keep wall joints away from the figures: long panels, and a soft black pool behind the left block and inside the ring.
- Fins must not cast shadows on each other's channels, or the ceiling turns into stripes that flicker with the revs.
- The head's own light on the ceiling is cut to about a tenth; the channels already show it.
- Carbon needs light tows and dark tows of different grey, not only a bump, or it reads as brick.

## Motion plan (IM1)

| Part | Driven by | Model | Why |
|---|---|---|---|
| Lit channels, head, beam | raw rpm / `limiter_rpm` | none: light has no inertia | the revs are the message |
| Light in the room | the same rpm | the two nearest baked steps, mixed | no popping |
| Shift: whole ceiling, next gear's crescent and digit | `shift_rpm` | on the crossing frame, then steady; off 120 rpm under | RL8, RL10; no digit flashes |
| Limiter: red blades, ceiling 7% down | `limiter_held` | on the same frame; the kit holds it 0.5 s, an upshift ends it | a bouncing limiter must not flash a large area (RL13) |
| The two blade tips | `on_limiter` | `Strobe::LIMITER`, lit first, both together; reduced flash `Strobe::breath`; steady when flashing is off | RL13, RL14; the only thing that flashes |
| Numeral | gear | whole on its first frame; no other flourish than the light falling back | IM: one flourish |
| Brake, power, boost rods, ring block | value | `Smoothed` 0.10 s for power and boost; brake and G raw | |
| Depth: ceiling 2 px, housing 4 px per g against the numeral | `g_lat` | critically damped, 12 rad/s, clamped at 1.5 g | parallax, as behind real glass |
| Haze | speed, then `g_lat` | drifts across; stands still when the telemetry holds | nothing moves on a still car |

The light that moves is a moving bright mark, so it is a flash candidate: see "The rev limiter" in AGENTS.md for the two limits.

## Reuse

- Kit: `Painter::image` with `ImagePaint.uv` and `tint`, `BlendMode::Add`, `Shape::Polyline`, `Glow`, `Spring`, `StrobeClock`, `Oklch`, pools behind the figures, `CarLogo`.
- `common/`: `label::logo_zone`, `speed::TabularSpeed`, `gball::felt_force`, `housing::shown` with `bezel::level_alpha`.
- `mod.rs` (v7) already holds, with tests: `shift_point`, the limiter latch, `in_hue`, `stage_inks`. Keep them; drop the drawing.
- Pre-build kit: `carbon_twill_rim`. `antiglare_matte_grain` is not used: the glass is polished black.
- Asked of nobody yet: `shift_y` on the hero library's `Frame::persp` (KPR5, departure 1).

## Commands

`GL` is `"$USERPROFILE/Documents/Dash_Tools/bin/gpu-lock.exe"`, `VR` is `"$USERPROFILE/Documents/Dash_Tools/bin/visual-review.exe"`.

| What | Command | Lane |
|---|---|---|
| Unit tests | `cargo test -p fh6-clusters amg_one_f1`; `cargo test -p asset-forge amg_one_f1` | build |
| Dash gates | `cargo test -p fh6-clusters --test dash_gates` | build |
| Plates | `cargo run --release -p asset-forge -- --masters amg_one_f1 build --set amg_one_f1` | `GL run` |
| Renders | `cargo run --release -p preview-export -- --cluster AmgOneF1` | `GL run` |
| Goldens | `FH6_UPDATE_GOLDEN=1 cargo test -p fh6-clusters --test golden_images amg_one_f1`, on lavapipe in WSL only ([goldens.md](../../../../../docs/goldens.md)) | build |
| Glance | `VR glance <frame> --anchor cockpit --zone gear:... --zone speed:...`: draw every box round its glyph with background on all sides, or a sound figure reads as a miss | none |
| Flash | `VR flash <folder of 60 Hz frames>`: 24 frames of a held limiter, and 90 frames of upshifts, 0.5 s per gear | none |
| Without colour | `VR cvd <shift frame>` and `<limiter frame>` | none |
| Live bench | as in [CLUSTER_PROMPT.md](../../../../../program/phases/07-cluster-factory/CLUSTER_PROMPT.md) step 7, once with a scaffold dash | `GL run`; tell TJX first |
