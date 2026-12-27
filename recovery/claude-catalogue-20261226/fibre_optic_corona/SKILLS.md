# FibreOpticCorona: skills, Blender plan and motion plan

What to load at each step, and what to build with it. The steps are in [CLUSTER_PROMPT.md](../../../../../program/phases/07-cluster-factory/CLUSTER_PROMPT.md); locks, lanes and who to ask are in [the shared rules](../AGENTS.md).

## Skills by step

| Step | Load | For this dash |
|---|---|---|
| Draft of the fan | `fh6-hmi-design-rules`, `kit-and-prebuild-reuse-gate` | An SVG drawn with `visual-review.exe render-svg --guide` (CPU, no lane). Lit threads use `mix-blend-mode: screen`; check on one overlap that the light adds |
| Board v1r4 | `fh6-hmi-design-rules`, `design:design-critique`, `penpot` MCP on one writer | Everything on one sheet: item 2 of TASK.md |
| Glass study for R0 | `rust-best-practices`, `optical-oled-physics-audit` | The gear under its dome, in `OpticalGlass` |
| ComfyUI panorama | `comfyui-hero-textures`, `kit-and-prebuild-reuse-gate` | What the chrome and the dome mirror: item 5 of TASK.md. The faceplate prompt in `kits.rs` on the branch, seed 690001, is not used |
| Mouth, collar and fan | `film-grade-hardware`, `blender-hero-assets` | The table below, in one job |
| Code | `rust-best-practices`, `instrument-motion` | `fan.rs` (curves, polygons, glints) and `revs.rs` without a `Painter`, tests first |
| Verify | `fh6-visual-review`, `driver-glance-and-motion-audit`, `optical-oled-physics-audit` | Shimmer in the threads; the wave in the flash audit |
| Closing review | the four audit skills, `rust-review`, then the six-lead panel (design hat 3A) | Run by orch-liquid-glass |

## Blender plan

Nothing is rendered yet and the recipe is empty. All rows are proposals. On board v1r3 the collar is a ring with a painted grey gradient, its 37 cells are flat dots, and the fan is flat line art. The rows run from the back to the front; z is in px and 0 is the plane of the front tips and of the collar's face.

| Part | Material and finish | Light and edge | Texture | Status | Check at 1:1 |
|---|---|---|---|---|---|
| 48 back threads, z -104 | clear PMMA, round, 2 px, with a skin of n 1.40 that reflects 2.8%: `mat::glass([1.0; 3]).set("ior", 1.40)` on `geom::tube` | even light from all round (12 soft lights); one thin line each; ends on the back curve, 8 px above the front one | none | to do | no steps at 5x; no thread crosses its neighbour outside the mouth |
| 48 front threads, z -96 | the same | the same; they shade the back layer; ends on the front curve | none | to do | threads in front of threads |
| Potted root, 28 px wide | black resin between the threads: `mat::matte([0.012, 0.012, 0.014])` | the knot, an emitter of its own | none | to do | the brightest point of the fan after the tips |
| Mouth (ferrule) at (0, +104) | short drawn tube, satin chrome as on the lamp, not a mirror: `mat::brushed(metal::CHROME)`, wall 3 px | lip rolled 1.5 px so that it cannot nick a thread, darker band at the foot; its inner edge carries the knot | none | to do | reads as the ferrule crop of reference 05 |
| Collar, r 64 | `Part::lathe` in chrome: polished lip .15, dark ledge .34, bright land, matt wall | mirrors a named light and the knot's colour; peak at most 0.20 (0.332 on v1r3) | the ComfyUI panorama, mirrored | to do | reads as chrome beside reference 05's stand |
| Collar face, 37 cells | fused fibre ends: six-sided `Part::extrude`, 14 px across the flats, one polished plane, dark seams of 1 px | the light sits on the face itself, with no step below the window | none | to do | hexagons that touch, as in reference 12 |
| One tip, seen end-on, 256 px | polished end, slightly rounded, 2 px core inside a hair-thin skin | the core lit, soft edge; no halo baked in | none | to do | a point, not a disc, beside the crown crop |
| Gear dome | live `OpticalGlass`, clear sapphire | the studio only | the ComfyUI panorama, mirrored | kit | the numeral is magnified |

- **One job, both layouts.** Render the cockpit fan and the compact fan (28 threads a side at 20 px, cores 2.5 px) together, at twice their size (`Frame::envelope(&frame::COCKPIT).scaled(2.0)`, then `img::box_down`), exposure -4 stops with a knee.
- **It writes** `fan_back` and `fan_front` (unlit, with alpha), `collar` with the mouth in three light keys, the tip, and one emission pass. In that pass the threads glow red, the root green and the cells blue, so that one render splits into three layers (`film-grade-hardware`, step 6).
- **No data passes.** The kit has no paint that reads a map of fibre numbers, so the older plan of one lookup map would need new kit code. It is not needed: threads that do not cross are switched by a polygon whose edge runs between the last lit thread and the next, filled with the lit image. `draw_sky` in `amg_mbux_superscreen/hardware.rs` fills a window that way.

## Motion plan

No code exists. Constants come from RESEARCH.md sections 0, 4.8 and 7, the design tokens, the motion skill or the link in the row; every row is a proposal. "Lit image" is the red layer above, drawn with `BlendMode::Add`.

| What moves | Driven by | Model and constants | Drawn how | Status |
|---|---|---|---|---|
| Lit threads | rpm between idle and `shift_rpm` | 48 per side from the ends inward, on or off, `Hysteresis` of one tip on the count, no spring | per side one `Shape::Polygon` filled with the lit image (`ImagePaint`) | proposal |
| Tips | the same count | own fixed level, 2.5 to 1 across the row; at most 0.50 with a 5 px halo before the shift | 96 tinted copies of the tip, `Add` | proposal |
| Light level | `throttle` | 60 to 100% | tint of threads, tips and knot | proposal |
| Knot | share of lit threads times the light level | half the level of the lit tips | the green layer, `Add`, under `fan_front` | proposal |
| Shift | `shift_rpm`, `no_shift_cue` | all tips steady, full level, halo 12 px, in the shift colour on their own frame; the dome's lower edge takes the colour | tint and halo size | proposal |
| Limiter | `on_limiter` | the middle pair at 10 Hz, lit first, the dark half at a fifth; 2 Hz breath with reduced flash | the two tips at x -7 and +7 | proposal |
| Leak at the turns | `limiter_held` | steady, on its frame, no ramp; the kit keeps it 0.5 s after the last limiter frame and ends it on an upshift (on `main` since 2026-12-22) | a 60 px band of the lit image under the tips, `Add` | proposal |
| Upshift wave | `gear` up | only lit threads carry it, so the innermost lit tip flashes first; front at 4,000 px/s (token `upshiftGlow`), 49 to 184 ms from the mouth; each tip up 60% for 16.7 ms, then the 25 ms lamp decay; a tail of 6.4% of its travel. The front passes at least 5 tips a side per frame at 60 Hz and 2 at 144 Hz: never write "one frame" | a polygon between two lines of equal length, filled with the lit image | proposal |
| Downshift wave | `gear` down | the same in reverse; the mouth's lip glints for 16.7 ms when it lands | the same | proposal |
| Gear numeral | `gear` | whole on its first frame; it never waits for the wave | `HeroGear` | proposal |
| G cell | `g_lat`, `g_long` | 0.5 g per ring, three rings, hysteresis at the cell's edge; a cell switches whole; six neighbours at 30% | hexagon polygons filled with the blue layer | proposal |
| Brake cue | `brake` above 0.6 | the window's rim in the caution colour, and thicker | kit stroke | proposal |
| Light over chrome and glass | `g_lat` | `VirtualLight`: -135 degrees, up to 25 more at 1.5 g, 0.150 s | 3 light keys for collar and mouth, kit glass | proposal |
| Glint on the threads | the same light angle | where the thread is square to the half-way line of lamp and eye (AGENTS.md); a table of 51 angles built at load | six nested bands filled with `fan_back` and `fan_front`, `Add`, for soft ends | proposal |
| Show | first `race_on` | a filament: dark for about 50 ms, 90% of its light at about 250 ms ([UMTRI 93-37](https://deepblue.lib.umich.edu/items/49ea61fa-9475-4e01-8873-fc194e135088/full), a brake lamp, read as a search extract); threads, tips and knot together; gear and speed readable from the first frame | level | proposal |

The wave and its flashes are left out with reduced flash.

## Reuse

- `fh6_kit::optics`: `numerical_aperture`, `bend_loss`, `bend_leak_free_ratio`, `modal_spread`, `side_glow_attenuation`, `Dispersion::PMMA`, all with tests.
- `HeroGear`, `TabularSpeed`, `VirtualLight`, `gball::felt_force`, `glass_plate::dimming_pad`, `label` for the logo zone; `ShiftLights::update_split` for its timing only.
- The studio map of the pilot, `assets/clusters/liquid_glass/studio_env.png`, until this dash has its own, and `assets/glass/blue_noise_128.png` for long dark gradients.
- `Part::lathe`, `Part::extrude`, `Part::mesh`, `mat::polished`, `mat::brushed`, `mat::glass` in the hero library.

## Commands

Run each through its lane (shared rules).

```
cargo test -p fh6-clusters fibre_optic_corona
cargo test -p fh6-clusters --test dash_gates
cargo run --release -p asset-forge -- --masters fibre_optic_corona build --set fibre_optic_corona
cargo run --release -p preview-export -- --cluster FibreOpticCorona --out D:\FH6\dashes\fibre_optic_corona\renders\<date>_<label>
cargo run --release -p visual-review -- flash <render folder>\FibreOpticCorona\sequence --frames 39-50
```

## Gaps

- The hero library has no swept tube. Add `geom::tube(path, radius, segs)` on this dash's branch, with a test: [CLUSTER_PROMPT.md](../../../../../program/phases/07-cluster-factory/CLUSTER_PROMPT.md) lets a dash add a missing part to `tools/asset-forge/src/hero/`. Name it in `HANDOVER.md`; no request is needed.
- It has no rig that lights evenly from all round either; write the 12 soft lights in the recipe.
- The kit cannot fade an image through a soft mask; the nested bands stand in for it.
