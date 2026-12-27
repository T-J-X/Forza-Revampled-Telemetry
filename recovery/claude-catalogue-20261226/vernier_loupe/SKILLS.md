# VernierLoupe: skills, Blender plan and motion plan

What to load at each step still ahead, and what to build with it. The steps are in [CLUSTER_PROMPT.md](../../../../../program/phases/07-cluster-factory/CLUSTER_PROMPT.md); locks, lanes and who to ask are in [the shared rules](../AGENTS.md).

## Skills by step

| Step | Load | For this dash |
|---|---|---|
| Fix board | `driver-glance-and-motion-audit`, `kit-and-prebuild-reuse-gate`, then the `penpot` MCP on one writer | One SVG, drawn offline with `render-svg` (Commands); R0 judges its PNG, and Penpot gets the final in one sitting. Print positions come from the loupe's own trace. A rim is a kit render or the mirrored ring, never paint (`D:\FH6\orchestrators\liquid-glass\GLASS_METHOD.md`) |
| Code | `rust-best-practices`, `instrument-motion` | On the branch: `lens`, `draw_print`, `vernier_line`, `step_carriage`, `draw_ring`, `draw_gear_and_speed`, `draw_glass` in `mod.rs`; `tests.rs` |
| The one render | `fh6-visual-review`, `film-grade-hardware` | Both views and both held stages, then `unwrap` on the loupe: it lays every arc out at its radius |
| Studio, only if a bevel still reads flat | `film-grade-hardware`, `blender-hero-assets` | The studio rows below. This dash has its own map, so a change touches no sibling; a new map goes to Asset check before code |
| Verify | `fh6-visual-review`, `optical-oled-physics-audit`, `automotive-hardware-parity` | Both held stages, reduced flash, gear 10, the hood over white, a render without assets |
| Closing review | the four audit skills, `rust-review`, then the six-lead panel (design hat 3A) | orch-liquid-glass walks the old `CHECKER.md` item by item before it says yes |

## Blender plan

The dash has no metal hardware. Its glass is drawn live by `fh6_kit::OpticalGlass`; Blender makes the studio that the glass mirrors. Recipe `tools/asset-forge/src/recipes/vernier_loupe.rs` on the branch: Cycles, six cube faces of 4096 px, 256 samples, seed 31301. The map passed Asset check on 2026-12-15 and lost that PASS on 2026-12-22 at 10:45 UTC, together with the bench plate: asset-forge's seam step had damaged the plate. Make both again with the seam fix, which is on `main` (`c8eb8d7b`), before the goldens, and file them with the plate's 1024 px base. The plate is only a soft reflection, so code can go on with the current map. The lamps stay as they are: they cross the digits because the loupe is half a ball, not because they stand wrong.

On a ball of radius B, a lamp at e degrees up shows at B x sin((90 - e) / 2) from the centre. Work that out before you move a lamp. Rows run from the top glass down to the print, then the studio. "Proposal" means never rendered.

| Part | Material and finish | Light and edge | Texture | Status | Check at 1:1 |
|---|---|---|---|---|---|
| Loupe's dome | clear synthetic sapphire, n 1.768, polished, no tint, no frost | a cap: the top of a ball of 480 px (hood 365), clipped to R 200 (hood 152); the rim leans 24.6 degrees; not rendered yet | none | built as half a ball, so four lamps lie on the print | no arc inside 175 px (hood 133); the tape runs to the rim and nothing folds |
| Loupe's step | the same glass, polished | proposal: a second piece under the cap, from `Piece::circle(c, R).section(5, 4, 0)`: 4 px wide (hood 3), leaning 45 to 52 degrees. It mirrors the ring of light at about a tenth of its level | none | missing: the rim reads 0.03 to 0.05 on the left and at most 0.004 on the right | `ref_04_cyclops_close_up_over.jpg`: one bright line with a dark one beside it on the lit side, a soft ramp opposite |
| Print | reading, tape, vernier and index, matte, in the plane under the glass | flat, no light of its own | none | built, `Painter::detail_plane` | figures at the 1,000s, ticks sharp to the rim, no colour fringe |
| Speed and gear glass | clear glass with rounded corners | a bevel no wider than its corner: speed 10 px on 10 (16.8 today), gear 26.9 on 33.6; one soft gradient along it, black body | none | flat: black boxes with grey hairlines and one clipped white corner | named as glass by a cold reader; the outline is unbroken; the mph tape bends under the edge |
| G lens | clear glass, small and round | grows from x1.25 to x2.0 with load | none | built | the dots under it grow and bow |
| Key strip | emissive card, radiance 8, 40 degrees up | on the cap only its top shows, 185 px out to the rim; its ends taper | none | passed; on the ball a hard-ended arc crosses the first digits | one soft arc at the rim, on the key's side |
| Far strip | emissive card, radiance up to 5.2, 25 degrees up | off the cap; bevels that lean about 32 degrees still see it | none | passed; on the ball it crosses the last digits and the tape | no trace on the loupe |
| Ring lamp | 48 panels, 14 degrees up, 1.5 degrees wide, falling with cos squared from the key | off the cap | none | passed; on the ball a thin circle at 0.62 of the radius | no trace on the loupe |
| Horizon ring | emissive ring, 0 to 4 degrees up, brightest on the key's side (5.0) and opposite it (2.46) | off the cap; it lights faces that lean 43 to 45 degrees, so the step and the bevels | none | passed; on the ball this is the ring that looks painted, at 0.70 of the radius | only in the step and the bevels, brighter on the key's side |
| Bench plate | the dark room on the studio's wall, radiance 0.30, below 22 degrees up | off the cap; ceiling and floor faded to black | ComfyUI panorama, seed 31019, 4096 x 2048 | PASS withdrawn on 2026-12-22, to be made again; on the ball the panel saw faint room shapes behind the print | a soft room in the bevels, nothing behind the digits |

## Motion plan

Values are those in `mod.rs` on the branch unless marked "proposal". Spring names are the tokens in `data/design_tokens.json`.

| What moves | Driven by | Model and constants | Drawn how | Status |
|---|---|---|---|---|
| Ring fill | rpm / limiter | on the data, no spring; held at the highest sample while the shift lamp or the limiter is on | kit arc, 8 px | built |
| Shift lamp | `shift_rpm`, released 120 rpm under it | steady, on its first frame | the whole ring, 8 px | built |
| Limiter | `on_limiter`; the still part of the ring on `limiter_held` | 10 Hz, 3 frames on and 3 off, starts lit; a breath in reduced flash | today the whole ring at 14 px with a 6 px core. New: only its last 8 degrees, dark until then; the ring holds steady. The step mirrors the light, so audit the flash again | to change ([TASK.md](TASK.md), item 1) |
| Swell | rpm, last 300 before the shift | smooth step from x2.5 to x3.1265 (n squared, RESEARCH.md 4) | the loupe's base thickens; on the cap its top stands 663 to 751 px over the print | built, but `print_scale` shrinks the print to 0.863, so the reading grows 10 to 16%, not 25%. On the cap the shrink goes |
| Tape | rpm | on the data in a pull; a fall of 400 rpm or more runs `ribbon`, 0.070 s, damping 0.9, never past the data | detail plane | built. New: a figure at each 1,000 |
| Tick fade | rpm moved in the frame | proposal: a quarter to half a pitch (`instrument-motion` 3): the 100s go out from 25 to 50 rpm a frame, the 500s from 125 to 250 | each tick loses light, not width; the 1,000s stay | not built: a pull resets the tape to the data each frame, so its speed reads 0 and every tick stays sharp |
| Whip smear | the tape's speed | exposure of 1/60 s, from 1.5 px up | each tick stretched | built; reads as grey boxes in frames 43 to 46, because wide smears cover each other. With the fade only the 1,000s are left to smear |
| Reading | rpm to the nearest 10 | on the data, never sprung; its light at most 0.50 in cruise and at idle, full from the shift point on | detail plane, 4 texels per pixel | built; the light is to change |
| Vernier | the tape to the nearest 10 | lines 0 and 10 together at a whole hundred. Proposal: lit once the tape has settled and moves under 10 rpm a frame, dark again over 20, so that it does not flicker | the lit line is longer and wider, not only coloured | to change: always lit, so it contradicts the digits in a whip; dark at a whole hundred |
| Gear | `gear` | `HeroGear` slide and scale on entry | glyph under the gear glass | to change: swap in place, with `HeroGear::snap` |
| Upshift ripple | upshift from a forward gear | proposal: LiquidGlass's ripple, 0.42 s from 0.90 of the radius | rim of the gear glass | not built |
| Lap of light | the same upshift | 0.42 s, a tail of 70 degrees that shortens to nothing | on the ring; off in reduced flash | built; reads as a short segment |
| G lens | lateral and longitudinal g | full travel at 1.5 g, `gBall`, 0.168 s, damping 0.9; x1.25 to x2.0 by load | `OpticalGlass` over a 20 px lattice | built |
| Slip ring | combined tyre slip, steps at 1.0 and 1.6; body slip 6 and 15 degrees as the fallback | steps down 10% lower | 3 or 6 px ring outside the lens | built; the tyre field is unverified |
| Studio light | lateral g; longitudinal g | up to 25 degrees; the key leans 6 degrees per g, `light`, 0.150 s, critical | `VirtualLight`, `aim_studio` | built, with the loupe's key at 4 degrees up. Proposal: 40, and never over 45, which keeps its glint 184 px out |

## Reuse

- The cap needs no kit change: draw `lens` at 2.4 times the radius inside `Painter::scoped`, after `Painter::clip` with the loupe's box and radius. The kit trims a glass quad to its clip. Read in the code, not rendered; the GPU cost is unknown.
- This branch adds to shared code: `Painter::detail_plane`, `Refraction::Detail`, `Piece::chamfer`, `VirtualLight::snap`, `tools/asset-forge/src/hero/studio.rs`. With rounded bevels the chamfer has no user left: say so to the coordinator before the merge.
- From LiquidGlass: `aim_studio`, `studio_glass`, and its `Ripple` for the gear glass.
- `ShiftLights::update_split`, `LimiterCue`, `HeroGear`, `TabularSpeed`, `Profile::magnifier`, `contact_image_radius`.

## Commands

Run each through its lane (shared rules). The first and the last three use only the CPU.

```
%USERPROFILE%\Documents\Dash_Tools\bin\visual-review.exe render-svg BOARD.svg --guide --dash vernier_loupe
cargo test -p fh6-clusters --lib vernier_loupe
cargo test -p fh6-clusters --test dash_gates
cargo run --release -p asset-forge -- --masters vernier_loupe build --set vernier_loupe
cargo run --release -p preview-export -- --cluster VernierLoupe --out D:\FH6\dashes\vernier_loupe\renders\<date>_<label>
cargo run --release -p visual-review -- unwrap <render folder>\VernierLoupe\02_mid_cruise.png --center 1920,1785 --radius 60,206 --ppd 4
cargo run --release -p visual-review -- flash <render folder>\VernierLoupe\held_sequence --frames 45-71
cargo run --release -p visual-review -- flash <render folder>\VernierLoupe\held_sequence --frames 12-41
```

Without `--lib` the first test line also runs the golden test on the card, which needs the 3070's lane.

## Gaps

- `Profile::magnifier` is always half a ball; the kit has no cap. The clip works round it.
- No shared part fades ticks before they run backwards; every sliding tape and wheel needs one.
- The references folder has no photo of a domed magnifier standing on a printed scale.
- The shared reduced-flash breath fades by alpha, not by light, so every dash that uses it fails that check (`common/mod.rs`; asked by orch-liquid-glass).
- `HeroGear::draw_with` already applies the limiter pulse: a colour pulsed before the call pulses twice.
- `aim_studio` and `studio_glass` live in LiquidGlass's module, so siblings depend on a dash that is about to be reworked.
