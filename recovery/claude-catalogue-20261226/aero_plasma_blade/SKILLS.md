# AeroPlasmaBlade: skills, Blender plan and motion plan

What to load at each step, and what to build with it. The steps are in [CLUSTER_PROMPT.md](../../../../../program/phases/07-cluster-factory/CLUSTER_PROMPT.md); locks, lanes and who to ask are in [the shared rules](../AGENTS.md).

## Skills by step

| Step | Load | For this dash |
|---|---|---|
| Board r4 | `fh6-hmi-design-rules`, `driver-glance-and-motion-audit`, `instrument-motion`, `penpot` MCP on one writer | Draw every state over a bright sky and over black. A vector board proves neither glass nor foil: put an early render of the wing on the same sheet |
| ComfyUI texture | `comfyui-hero-textures`, `kit-and-prebuild-reuse-gate` (KPR8, KPR9) | `dbd_filament_band_luma` only: the grain of the discharge, never its shape |
| Blender parts | `film-grade-hardware`, `blender-hero-assets` | The table below. References 07 and 08d beside every crop; 17 is another discharge |
| Code | `rust-best-practices`, `instrument-motion` | One quad per pad; coils and flow lines in short chunks of at most 8 segments; the coil from its formula |
| Verify | `fh6-visual-review`, `optical-oled-physics-audit` (daylight bonnet) | Glance over the sky and over black, static, held limiter |
| Closing review | the four audit skills, `rust-review`, then the six-lead panel (design hat 3C) | Run by orch-sci-fi |

## Blender plan

Nothing is rendered yet. The hardware is the electrode, the film, the fuselage and the chevron; the glass is live in the kit. Render at twice the size of the 1760 x 400 envelope, all still parts in one scene, with three light keys blended by lateral G. Give each metal its real colour and lower the exposure (start at -4 stops), then a knee so that no highlight passes 0.35 and each glint's p95 stays at 0.20 or under.

Scale (a proposal for r4): a glow 14 px wide stands for the 3.8 mm of reference 07. Then 1 mm is 3.7 px, a pad is 7 px wide, and foil has no thickness to see. The parts stand in the order of their layers, from the bottom.

| Part | Material and finish | Light and edge | Texture | Status | Check at 1:1 |
|---|---|---|---|---|---|
| Wing | smoked glass, polished, thin: `fh6_kit::OpticalGlass` on one `Shape::Polygon`; only the curve in the nose needs short segments, enough to keep it within half a pixel (r3's S-curve took 21 a side) | sharp rim, one reflection that ends on the wing | none | tinted panel on r3; live in the kit | the sky is visible through it, darker. It does not bend: with `Refraction::OwnLayers`, the default, the game shows through as it is |
| Covered strip | copper under the film, one piece along the whole edge, 14 px wide, all of it on the inner side of the pads | no gleam; its outline shows through the film as a step in tone | faint brush grain | to render; missing from r3 | the tones of reference 07: dark brown where nothing lies below (sRGB 93, 35, 9), red-brown under two layers of film (116, 42, 9), gold under one (203, 157, 14) |
| Film | amber polyimide, clear gloss over a dark base, opaque, from the pads to 4 px past the covered strip | one soft reflection that ends on the part | none | to render; the hero library has no polyimide | amber only where the light falls, near black elsewhere; no sky through it |
| Pads, 20 an edge | copper foil, 7 px wide, 4 px apart, rounded ends: `Part::extrude` with `mat::brushed`, roughness about 0.34. Write each outline in scene coordinates: `Part::rotated` turns the grain with the pad | a bright hairline on both cut edges, and a dark line half as wide as the pad on the inner side; never a round bar | brush grain in one straight direction for all 40 | to render, along the edge of r4, curved in the nose and straight after it (the one straight strip in RESEARCH.md 8 does not fit) | beside reference 07: cut sheet metal, not a drawn line; the unlit pads can be counted |
| Feed holes | a plated hole of 3 px at the outer end of each pad | a ring that gleams on one side | none | to render, if r4 passes it | one per pad |
| Fuselage behind the figures | black lacquer, or black titanium (`mat::machined_alu` at .085, .086, .096), crowned so that its flat is not one value | a rolled border with a lip and a dark ledge; a shadow onto the glass | none | flat black shape on r3; to render | edge tones change along the outline; nothing brighter than 0.05 behind the figures (proposal) |
| Apex chevron | a small clear lens in a dark metal seat: `mat::led_cap`, lit from the emission pass | a glint and a lit far edge; its light falls on the copper beside it | none | two grey lines on r3; to render, lit and unlit | a lens with depth, lit part at most 42 px with its glow |
| Discharge | light, not hardware: brightest at the pad's edge, then a plateau and a soft end; on the film only | its colour lies on the pads' cut edge and on the glass rim | `dbd_filament_band_luma`, 4096 x 512, seamless. At twice the size one tile is 2048 px long, more than both edges together while each stays under 1,024 px (943 on r3), so nothing repeats | flat bars on r3; to make | uneven beads on the edge of the metal, 5 to 7 px apart, as in reference 08d |

## Motion plan

There is no code yet. Every row is a proposal from RESEARCH.md, the tokens and the motion skill.

| What moves | Driven by | Model and constants | Drawn how | Status |
|---|---|---|---|---|
| Discharge | raw `rpm` | no spring: light has no inertia, and a real one lights within one cycle of a supply of 3 to 15 kHz (RESEARCH.md 3 and 4.4). Whole pads, 20 a side, from the tips to the apex, held by one step of hysteresis | one `ImagePaint` quad of the texture per lit pad, laid on the film from the pad's inner edge and turned with `Painter::rotate_about`; check in the nose that one step leaves the curve by half a pixel at most, as on r3. Not `Painter::glow`, which spreads to all sides | proposal |
| Glow width | boost | 10 px, up to 14 px at the highest boost seen; 10 px on cars without boost; `Smoothed`, 0.10 s. A real discharge reaches further in line with its voltage (RESEARCH.md 4.4). It replaces the brief's core brightness, which would compete with the shift look | the width of the quads | proposal |
| Shift look and coils | `shift_rpm`, off when `no_shift_cue` | on the exact frame, steady; coil r = √(Γt ÷ 2πθ) with a finite core, three turns, radius 44 px, centre (1920 ± 510, 1804), the core height of 10 degrees of incidence (RESEARCH.md 11.7). It stands still: never turn it like a wheel, because the air at half the radius goes round four times as fast | kit polylines | proposal |
| Limiter | `on_limiter` only | the chevron, dark until then, at 10 Hz, lit on its first frame; 2 Hz breath with reduced flash; simply lit in Steady. On the same frame the coils burst: half as wide again, four dashes a turn, steady (sizes to settle on r4) | sprite pair; kit polylines | proposal |
| Flow lines | `Signals::slip_deg` (already smoothed over 80 ms) | screen angle atan(tan β ÷ sin 17.55°), β clamped to ±35°; hidden below 5 m/s with a 120 ms fade | kit hairlines, 1 px on a black line | proposal; drawn on r3's drift board |
| Dashes on the flow lines | distance travelled, or speed added up over time until the offset is confirmed | move at the car's speed, backwards in reverse | kit | proposal |
| Wing tips | nothing | no droop: the pads are one baked plate that cannot bend, r3 does not show it, and the packet offset of the suspension travel is not confirmed. Name it in the handover | none | left out |
| Light on copper, lacquer and glass | `g_lat` | one light, token `light` (0.150 s, critically damped) | three keys, and the glass's light direction | proposal |
| Gear, speed | `gear`, `speed` | `HeroGear`; `TabularSpeed` with 0.6 hysteresis | kit text | proposal |
| Upshift | `gear` | the discharge falls with the rpm. The chevron stays dark: it belongs to the limiter. The 80 ms re-strike of RESEARCH.md 7 is left out: it would hide the live revs | sprite | proposal |
| Start-up | first race start | sweep up in 0.35 s, back in 0.30 s, never under the live value | kit | proposal |

## Reuse

- `common::hero_gear::HeroGear`, `common::speed::TabularSpeed`, `common::VirtualLight`, `common::label::logo_zone`, `common::glass_plate::legibility_halo` for thin figures over the sky.
- `common::shift::ShiftLights` for its latch and strobe timing only, not its strip.
- The hood lesson of Gt7HoodPro: a 2 px black line is too thin round thin digits; use a soft outer ring too (RESEARCH.md 11.8).
- Not needed: the winding table and `dye_filament_luma` of RESEARCH.md 8. The coil is a formula and the flow lines are 1 px (RESEARCH.md 11.4).

## Commands

Run each through its lane (shared rules).

```
cargo test -p fh6-clusters aero_plasma_blade
cargo test -p fh6-clusters --test dash_gates
cargo run --release -p asset-forge -- --masters aero_plasma_blade build --set aero_plasma_blade
cargo run --release -p preview-export -- --cluster AeroPlasmaBlade --out D:\FH6\dashes\aero_plasma_blade\renders\<date>_<label>
cargo run --release -p visual-review -- flash <render folder>\AeroPlasmaBlade\held_sequence --frames 45-71
```

## Gaps

- The hero library has copper (`metal::COPPER`) and no polyimide film. Add it in the dash's recipe and name it in the handover.
- Nobody has tested `OpticalGlass` on a 1700 px wing, for look or for cost. A polygon costs more with each point (`docs/kit/README.md`): r3's edge has about 45, the new one needs fewer. The budget is 0.5 ms for the whole dash.
- The metal on reference 07 is not named and photographs paler than copper (sRGB 224, 197, 156). Compare `metal::COPPER` under our own light first.
- No source read so far gives the incidence at which the vortex of a 55 degree wing bursts at the rear edge; the 19 degrees are for 65 degrees of sweep.
- Which side of the car a positive `slip_deg` means is not confirmed in the real game.
