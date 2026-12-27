# VisionSpatialGlass: skills, Blender plan and motion plan

What to load at each step of the rework, and what to build with it. The steps are in [CLUSTER_PROMPT.md](../../../../../program/phases/07-cluster-factory/CLUSTER_PROMPT.md); locks, lanes and who to ask are in [the shared rules](../AGENTS.md).

## Skills by step

| Step | Load | For this dash |
|---|---|---|
| Board v6, one round | `kit-and-prebuild-reuse-gate`, `instrument-motion` (IM1), `driver-glance-and-motion-audit`, `penpot` MCP on one writer | The reuse inventory and the notes on the five golden dashes were never written: do both first. Test label contrast at 960 x 540 |
| Cabin plate | `comfyui-hero-textures` | A new `PLATE_PROMPT` with no dashboard, gauges, screens, wheel or letters in it; the plate is used soft only |
| Studio | `film-grade-hardware` (step 3), `blender-hero-assets` | The two studio rows below. The bar for a rim is the glass dome in film still 06: lit at its two sides, a quarter of that at its top |
| Code | `rust-best-practices`, `instrument-motion` | A new `depth.rs` with no `Painter` in it, then `mod.rs`: `draw_tunnel`, `rail_at`, `draw_sky`, `draw_puck`, `wing`, `ribbon_x`, `draw_cores` |
| Verify | `fh6-visual-review`, `optical-oled-physics-audit`, `driver-glance-and-motion-audit` | A pair at -1 g and +1 g; held shift; held limiter in all three styles; an EV; the flash audit |
| Closing review | the four audit skills, `rust-review`, then the six-lead panel (design hat 3A) | Run by orch-apple-vision |

## Blender plan

Recipe `tools/asset-forge/src/recipes/vision_spatial_glass.rs`: ComfyUI cabin plate, seed 102203, on the cyclorama of a Blender studio, seed 102301, cyclorama radiance 0.3. The glass itself is drawn live by `fh6_kit::OpticalGlass`; Blender makes what it reflects. From the back to the front, then the studio:

| Part | Material and finish | Light and edge | Texture | Status | Check at 1:1 |
|---|---|---|---|---|---|
| Housing panel | black OLED under cover glass, no frame | mirrors the panes' glow at about 6%, gone in its upper third | none | concept only, owned by Orchestrator · Scrim & dash fit | the glow is there, and no digit can be read in it |
| Sky | light, no surface: horizon line, floor light, four cloud streaks | level 0.05; the line runs out before the pane | none | built; leans the wrong way | the horizon leans the way the puck's line does |
| Rings 0 to 14 | tubes of light, 2 px far to 6 px near | dimmer and finer with distance; they end at the pane's bevel and at the puck | none | built; rings 0 to 7 run on behind the digits | no stripe behind the gear or the speed |
| Ring 15, the shift and limiter light | a tube of light, 12 px at the shift, with a hot core and one dark piece above the gear, at most 42 px | the glow is drawn, inwards only; the rims of the pane and the wings mirror it (proposal: `OpticalGlass::ring`) | none | today the cue is 15 flat rounded rectangles on the blade: item 1 | a ring of light round the window, not an outline |
| Wings | clear sapphire, n 1.768, polished bevel: `section(20.0, 30.0, 8.0)` | a lit near edge, a darker far edge; tips 36 px inside ring 15 | none | built; read as flat capsule outlines cut by the rings | the inner end is visibly farther away, and 20 px higher |
| Rev scale | upright numerals on the front face, the track of light under the glass | numerals steady, the track lights | none | built twice and evenly spaced; the left one runs 8 to 1 | one scale; its steps grow from 25 px at the pane to 47 px at the tip |
| Pane | the same glass, corners r 72: `section(28.0, 24.0, 14.0)`; sides with a bow, 18 px on the long ones and 11 px on the short ones, and a second pane with 8 px, for the choice on sheet D ([TASK.md](TASK.md), item 1); a solid black core from the bevel inwards | one small sharp glint inside a wide soft glow on the shoulder; the flat middle stays off | none | built; a flat rectangle with an even double hairline, its middle at 0.0015 | the middle is `#000000`, and ring light bends at the rim |
| Puck | a clear dome, r 54: `dome(16.0, 8.0)`; its black core runs to the rim | the rim glint swings with lateral G | none | built; the pane's edge and the rings run through it | at 3x nothing behind it shows, and no stair-steps |
| Blade | a plain glass pill, `dome(22.0, 4.0)` | as the pane's rim | none | built; it goes (Lead · Design, 2026-12-22 07:40 UTC) | no glass bar above the pane |
| Studio: horizon ring | a lamp round the horizon, 0 to 9 degrees up | its even base, `RING_BASE` 0.9, is 59% of the light in the pane's top and left lines. This dash's own map may lower it ([TASK.md](TASK.md), item 1): at 0.2 a side with a bow of 18 px fades 4.5 to 1 from end to end | none | built | no side of the pane has one brightness from corner to corner |
| Studio: key strip, far strip | black studio, two long softboxes built as Blender geometry: radiance 8, and 4.2 to 5.2 | gradients across each strip, so highlights have a soft end | none | built | highlight tapers at both ends |
| Cabin on the cyclorama | dark night cabin, very soft | radiance 0.08 to 0.30; black within 44 degrees of the viewer | ComfyUI, 4096 px | built; invented lettering, a wheel emblem and two gauge screens: item 2 | no letter and no screen at 3x in the plate |

- **The grey in the pane's middle (F21) is not the studio:** `cabin_env.png` is black at its centre. By calculation it is the tail of the key light on a flat face: at roughness 0.07 that gives 0.0018 before the palette's tint, and the render has 0.0015. Give the `clear` glass roughness 0.02, the kit's floor (about 0.0002, half a code of 255); the glint gets smaller and sharper, and the key strip in the map keeps drawing the wide highlight.
- **The even outline is not the studio's fault either.** The kit's eye stands at infinity (optics.md), so a straight side mirrors one spot. A new bake can dim that line, not break it. A bow can: four `Piece::arc` bands, 144 px wide, with their ends on the corner centres, and a `Piece::round_rect` body inside them, all in the pane's blob (5 of its 64 pieces). Not tried yet; measure it, the dash stands at 0.418 of 0.5 ms.
- **Never draw thickness as a second line.** Seen from 0.75 m, the back edge of the 28 px pane stands 2 px inside its front edge (computed). Thickness shows in what the bevel bends, and in highlights that move.

## Motion plan

Values are those in `mod.rs` on `main` unless marked "proposal".

| What moves | Driven by | Model and constants | Drawn how | Status |
|---|---|---|---|---|
| Ring fill, wing ribbons | rpm with its rate | the token ribbon spring (0.070 s, damping 0.9) with feed-forward; a 60 rpm backlash holds it still on the limiter | kit strokes, head ring leans 0.3 to white | built |
| Wings, pane, puck, blade | felt lateral G, limit 1.5 g | critical spring, 12 rad/s; 0, 6, 12 and 18 px per g, larger than life on purpose (RESEARCH.md 5) | position | built |
| Tunnel and sky | the same spring | a point at depth z shifts by z / (D + z) of the eye's travel. Proposal: ring of scale s by -6 (1 - s) / 0.58 px per g, so ring 0 -6, ring 8 -3.3, ring 15 0, sky -10 | each ring, rail point and streak at its own depth | on `main` all by -6: item 3 |
| Horizon, the puck's line | felt lateral G | 4 degrees per g, and 8. Proposal: one angle for both, with the end on the inside of the corner down, as a car rolls. The 4 has no source yet | rotation | built; they lean opposite ways: item 3 |
| Wing toe | yaw derived from G and speed | 2 degrees at 0.6 rad/s, smoothed over 0.25 s | outer half height | built |
| Rim light | lateral G | the token light spring (0.150 s, critical); 25 degrees at 1.5 g, optics.md 7 | studio turns with the key | built |
| Puck bead | felt G | 40 px per g, reach 32 px, the token G-ball spring | glow, and a halo from body slip | built |
| Gear numeral | gear | whole on its first frame, in from 1.12 on the token fast spring (0.168 s, damping 0.9) | `common::HeroGear` | built |
| Upshift glint | gear change | 40 ms a layer, 20 ms wide, level 0.6 (the brief's values, no source); the pane recedes 6 px over 0.2 s | rim glint, from the back layer to the front one | built; off with reduced flash |
| Warp ring | gear change | from the first ring clear of the pane to ring 15 in 0.22 s | one ring | built; off with reduced flash |
| Streaks, clouds | speed | a rail in 1.3 s at 40 m/s, clouds 0.4 px/s per m/s; backwards in R; still in a pause and with reduced flash | light on the four corner rails | built; at a glance nobody can say what they mean (F8): item 1 |
| Shift | `shift_rpm` | on the exact frame, off 120 rpm below; ring 15 is 12 px wide on that frame, and the other rings dim over 0.25 s (proposal) | ring 15, but for its dark piece | built on the blade: item 1 moves it |
| Limiter light | `on_limiter` and the driver's limiter style (`FrameInput::limiter_style` on `claude/limiter-style`) | Strobe: 10 Hz, lit on its first frame. Breath: 2 Hz, 40% deep. Steady: lit | the dark piece of ring 15's top run, above the gear, now white-hot, at most 42 px with its glow; ring 15's steady look reads `sig.limiter_held` | on `main` all 15 pods strobe: item 1 |
| Floor light | throttle, brake | smoothed over 0.15 s and 0.08 s | glow under the pane | built |
| Brake arcs | brake | three steps, no fade | arcs under the puck | built |
| Showing | race on | 200 ms, back to front; hides in one frame | glass thickness | built |

## Reuse

- `common::HeroGear`, `TabularSpeed`, `ShiftLights` and `LimiterCue` (the latch), `VirtualLight`, `LogoZone`; `studio_glass`, `aim_studio` and `load_studio` from `liquid_glass`.
- `OpticalGlass::ring` (`RingLight`, optics.md 7) mirrors a ring of light in every rim. No dash module uses it by name yet; try it for ring 15 before you draw a painted rim.
- Leave the fusing cells of `liquid_glass/mod.rs` where they are: this limiter belongs to the tunnel.
- `cabin_env.png` stays in use until its new plate passes Asset check.

## Commands

Run each through its lane (shared rules).

```
cargo test -p fh6-clusters vision_spatial_glass
cargo test -p fh6-clusters --test dash_gates
cargo run --release -p asset-forge -- --masters vision_spatial_glass build --set vision_spatial_glass
cargo run --release -p preview-export -- --cluster VisionSpatialGlass --out D:\FH6\dashes\vision_spatial_glass\renders\<date>_<label>
cargo run --release -p visual-review -- flash <render folder>\VisionSpatialGlass\held_sequence --frames 45-71
```

## Gaps

- The runtime black glass panel with its live mirror is not built (Orchestrator · Scrim & dash fit).
- No eye distance in the kit's glass. With the eye at 0.75 m a straight side of 416 px would run 2.2 to 1 from end to end with the lower horizon ring, and no bow would be needed (computed). It is shared code, and every dash with straight-sided glass would gain: ask the coordinator.
- No shared depth rig: the token `parallax` is not bound, so each dash with layers writes its own shift, horizon and turned plane. `depth.rs` is written so that it can move to `common/` later.
- `asset-forge` does not see a changed refiner setting in its cache check (F31): set `job.refiner` before the fingerprint in this recipe; until then, check the output file's time.
