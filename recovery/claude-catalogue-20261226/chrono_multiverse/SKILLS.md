# ChronoMultiverse: skills, Blender plan and motion plan

What to load at each step, and what to build with it. The steps are in [CLUSTER_PROMPT.md](../../../../../program/phases/07-cluster-factory/CLUSTER_PROMPT.md); locks, lanes and who to ask are in [the shared rules](../AGENTS.md).

## Skills by step

| Step | Load | For this dash |
|---|---|---|
| Board | the `penpot` tools, `fh6-visual-review`, `driver-glance-and-motion-audit` | Left: the compact layout. `trace2.js` traces the crown on the CPU and `art.js` composes the frame (`boards\r6_1\src\`); then Penpot. Its export of a 4K board times out: export 1520 x 640 crops |
| Texture | `comfyui-hero-textures`, `kit-and-prebuild-reuse-gate` | One plate: the dark room that the liquid mirrors; `room.rs` on the branch makes it. CLUSTER_PROMPT line 32 asks for a bespoke ComfyUI asset that you can see, and a black mirror shows nothing but its room. Iron, bobbin board and copper stay procedural |
| Plates | `film-grade-hardware`, `blender-hero-assets` | The table below, in one scene. The crown study is a guide for the shader and never ships |
| Code | `rust-best-practices`, `instrument-motion` | The spike model in its own file without `Painter`, taken over from the recipe's `liquid.rs`, with its tests first; then the drawing |
| Verify | `fh6-visual-review`, `optical-oled-physics-audit` | Black on black: near-black stretch, glance on the crown, both views |
| Closing review | the four audit skills, `rust-review`, then the six-lead panel (design hat 3C) | Run by orch-psychedelic |

## Blender plan

Recipe `tools/asset-forge/src/recipes/chrono_multiverse.rs` (on the branch; a stub on `main`). Orthographic, 4 px per 4K px, 192 samples, three light keys. Layers from back to front. "Iron" is `[0.530, 0.513, 0.494]`, its real colour; the recipe's `[0.07, 0.07, 0.075]` goes. The branch's recipe was read at `135688ae` (2026-12-22); it grades every plate under the caps, and nothing of the new scene is rendered yet.

| Part | Material and finish | Light and edge | Texture | Status | Check at 1:1 |
|---|---|---|---|---|---|
| The room | lamps as geometry, never painted into the plate: the key on the left (az -42°, 32° up), 30° wide, brightest near its right edge; a thin strip on the right (az 84°, 30° up); a short line overhead (66° up); one small lamp in front of the live end (33° up) | each lamp ends inside the picture | one 4096 px SDXL backdrop, softened, at .08 to .30, on the cyclorama | lamps in `crown.rs`, picture in `room.rs`; no row in the Asset check inbox yet | clean lamp edges, no seam, no object you can name |
| Core rod and foot | low-carbon iron, turned: `machined_alu().color(iron)` | the foot's rim rounded 1.6 px, bright on the key side and dark on the far side | none | rendered in the old dark iron, which the recipe still has; on r6.1 the foot is at p95 .004 to .02 | iron and board tell apart |
| Bobbin cheeks | black paper-phenolic sheet, 4 px thick, `matte([0.022, 0.019, 0.017]).rough(0.55)` | a dull sawn edge; 12 px of the top face show at 9.5° | none | rendered from 0°, so no top shows | two thin discs, not two lines |
| Winding | enamelled copper wire, 3.2 px, one coil a core: 70 turns, the second layer in the grooves of the first (radius + 2.77 px), a helix that climbs one wire a turn | a warm streak down each side that breaks on every turn | none | rendered as six short coils of closed rings, and so in the recipe; beside real photos the chat reads it as stripes (10:59 UTC). Too bright: p95 .56 to .63 and peaks at 1.0, against .20 and .35 | single turns, a soft streak, no white |
| Wire ends | the two ends of each coil, in a dark sleeve, out at the foot | dull | none | to build | a coil you could connect |
| Pole face (the rail) | low-carbon iron, 12 px high and 172 px deep, ground along its length: `brushed`; its top is a dim mirror in front of and behind the pool | top edge broken by 1.5 px and bright, lower edge dark, a hairline where it sits on each rod | none | in the recipe as black-oxided, lapped steel with bare edges; not rendered | a machined bar with one slot |
| Slot of the seam | a groove 4 px high along the whole face; walls `matte(..).set("spec", 0.0)`, so it is black at rest | the light in it is live, never baked | none | in the recipe, 4.2 px high; not rendered | invisible at idle |
| Pole piece under the gear | iron disc, lapped top: `polished(iron).rough(0.25)`, no rings. At 9.5° its 150 px radius is 25 px high, so rings alias into the starburst of the master | the rim rolled over 5 px: a flat 45° chamfer mirrors the horizon and gives one white patch | none | rendered; the top is a starburst of streaks and the wall looks like leather. The recipe still spins the top (`mat::spun`) and looks from 8.5° | one even satin top, a smooth ground wall, a gleam that fades |
| Crown study | black liquid: `matte([0.0, 0.0, 0.0]).rough(0.0)`, whose default specular is index 1.5. Not `piano_black`: its coat lies over a second mirror | one closed surface from r6.1's height field, `Part::mesh`: 54 px pitch, three ranks, tips of 1.1 px radius; a wedge of light on the flank, an arc at the foot | mirrors the room | one mesh in `crown.rs`, lit on the CPU only so far; the study of 2026-12-09, separate cones on r5's shape, goes | beside `Ferrofluid_large_spikes.jpg` and the r6.1 trace: about 20% of the liquid brighter than 0.10, shared feet, no outline |

- **One scene, one camera.** The copper then shows in the iron and the rail's edge in the liquid. Ortho frames look straight down, so turn the axis of every part by `POLE_ELEV_DEG`, as `pole_axis()` does for the disc, and set it to the crown's 9.5.
- **Two exposures, no gain.** The metal at -4 stops with the knee (`film-grade-hardware` step 1), in place of the recipe's rig powers (.19 for the cores, .33 for the disc) and sky .4. The liquid returns 1/18 of what copper returns, so render the crown study about four stops higher, with the same lamps; the recipe took over the tracer's 7% (`f0` in `crown.rs`) where index 1.5 mirrors 4%, so take 4% with 1.75 times the light. A gain on the finished plate takes the iron down with the copper.
- **A real rim, not the brief's.** The catalog asks for a 1 px rim at alpha 60 or more on every cone, so that black on black stays visible; r6 drew it, and it is the outline. The low light behind the crown takes its place, with r6.1's thin blue rim, which the ruling keeps: the liquid returns 4% head-on, 9% at 60° and 38% at 80° (computed), so the last 1 to 3 px of a flank light up by themselves, and unevenly. On all three keys each spike must keep a wedge or a rim.
- **The rail's ends matter:** keep r6.1's outward lean at both ends (`splay`) in the study, because the live shader copies it.

## Motion plan

No code exists. Every line is a proposal from `RESEARCH.md` sections 3 to 7, the design tokens and the numbers in AGENTS.md. "Height spring" is 0.057 s, ζ 0.7: the free swing of the surface at this spacing, √(2·g·k) = 111 s⁻¹, with its viscous decay 2νk² = 77 s⁻¹ (computed for APG 512A; the formula is for thin fluids, so it is a guide). Under a pull of 5 g the swing takes 15 ms, so 57 ms is the slowest honest value.

| What moves | Driven by | Model and constants | Drawn how | Status |
|---|---|---|---|---|
| End of the pool: the exact revs | `rpm`, `rpm_rate` | `ribbon` spring with feed-forward and the three rules of `instrument-motion` section 3 | the liquid's rounded end; spikes stand only on liquid | proposal |
| Birth and fall of a spike | the pool's end passes its place | it stands at 43% on the frame the end reaches its place, and its target rises to full while the end moves half a pitch on (27 px, 178 rpm). It goes only when the end is 12 px back (about 80 rpm), so the limiter's bounce of 50 rpm cannot make it blink. The field's own loop: gone at 0.89 of the field it was born at | live spikes | proposal; r6.1's `edge` (14% at 8 px from the end, full at 56 px) is a slope for stills |
| Spike height | throttle, then boost | throttle on the `snap` spring with a 2% dead band gives the field; the measured curve gives the height; it moves on the height spring. Each place keeps its own fixed factor, as on r6.1 (`vary`, up to 13% up or down), never a random number per frame | live spikes | r6.1: 86 px in cruise, 100 px at the shift |
| Lean | `g_lat`, vertical G | each spike turns from its foot by atan(a_lat ÷ (g + a_vert + 5 g)), the sum held at 3 g or more and the angle at 14°; on `fluidSlosh` shortened by √6 to 0.25 s, ζ 0.35 (a wave under six times the pull is √6 faster) | live spikes | ruled: 9.5° at 1 g, 14° at 1.5 g (TASK.md, item 2). r6 draws atan(G); the 5 g is a design value |
| Collapse wave on an upshift | `gear` | one dip runs left to right in 168 ms (a design time); each spike drops to 30% and comes back on the height spring, never to flat | height factor | proposal |
| Tall spike at the limiter | `limiter_held` | the small spike at the mark (34 px, there in every state) rises on the height spring, then stands still through the whole bounce; back down when the revs release | live spike and its dip | drawn on r6.1, 150 px (hood 106) |
| Its tip | `on_limiter` | 10 Hz, half on, lit on its first frame, white-hot, at most 42 px with its glow; the dark half keeps a fifth; with reduced flash a 2 Hz breath | `Strobe::LIMITER` with a `StrobeClock` | drawn on r6.1, 37 x 37 px |
| Seam | rpm stages, then `limiter_held` | its end follows the raw revs from stage 1, with no spring; the whole rail on the shift frame; 60% of the light while the limiter is held; off by decay with 25 ms, exactly 0 under 1e-4 | kit stroke and glow over the dark slot | drawn on r6.1 |
| Slip drops | tyre slip | 0, 1, then a ring, and 7 with one in the centre (`Ferrofluid1spike.JPG`, `Ferrofluid7spike.JPG`); in steps with `Hysteresis`, never a smooth growth | live spikes | r6.1 draws 0 to 3; offsets not checked in the real game |
| Light on liquid and plates | `g_lat` | `VirtualLight`, 25° at 1.5 g, 0.150 s | the room turns for the liquid; the three keys cross-fade for the plates | proposal |

At idle the fluid is a still, flat or low surface. Nothing breathes.

## Reuse

- `common::{HeroGear, TabularSpeed, VirtualLight, LimiterCue}`, `label::logo_zone`; the kit's mesh pass (`Meshes`), `Spring`, `Hysteresis`, `Strobe`.
- The studio of `tools/asset-forge/src/recipes/liquid_glass.rs`: lamps as Blender panels, the SDXL plate on the cyclorama. SDXL does not give clean strips by prompt (`D:\FH6\orchestrators\SKILL-AGENTS-UPDATES.md`, Orchestrator · Abstract).
- `liquid_metal_studio_env` of `KineticLiquidMetal`'s prebuild is the fallback room only: with it the two dashes would shine alike.
- The rail's arcs, the lattice and the surface of r6.1 are in Rust already: `liquid.rs` of the recipe, pinned to the board's numbers. Take them over from there; `trace2.js` stays on D:.
- `common::liquid`'s tilt takes longitudinal G where vertical G belongs. Do not use it.

## Commands

Run each through its lane (shared rules).

```
cargo test -p fh6-clusters chrono_multiverse
cargo test -p fh6-clusters --test dash_gates
cargo run --release -p asset-forge -- --masters chrono_multiverse build --set chrono_multiverse
cargo run --release -p preview-export -- --cluster ChronoMultiverse --out D:\FH6\dashes\chrono_multiverse\renders\<date>_<label>
cargo run --release -p visual-review -- probe <master.png> --straight --region X,Y,W,H
```

## Gaps

- No builder for a clear black liquid in the hero library; the recipe line above is the substitute. The index lies between 1.46 (a film of magnetic fluid) and 1.50 (petroleum): 3.5 to 4.0% head-on, so the choice does not show.
- No highlight knee in the hero library on `main` (`img::cap_highlights` is in commit 2e3b1a14).
- No helix, no nested winding and no tilted ortho frame in the hero library: write them in the recipe.
- The holding pull of 5 g is a design value, not a measured one. The lean it gives is ruled (TASK.md, item 2).
