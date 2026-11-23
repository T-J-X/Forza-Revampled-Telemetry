# HANDOVER: Cluster · Kinetic Liquid Metal (catalog row 27, ★ Fluid / Generative pattern-setter, cockpit)

**Chat / branch:** cluster chat KineticLiquidMetal, `claude/cluster-kineticliquidmetal-951af0`  **Date:** 2026-11-23  **Result:** ✅ built and verified. The critique passed cleanly in round 3, with the gate verdict "physical and rendered".

## Exit criteria (`CLUSTER_PROMPT.md`)
| Criterion | Met? | Evidence |
|---|---|---|
| Design board: 4 states plus notes | ✅ | Penpot page `07 · KineticLiquidMetal` (page `b568ed3f-64cd-806f-8008-fd9c036d02eb`): four 3840×2160 cockpit state boards with the binnacle guides (envelope 1440×560 from (1200, 1515), anchor (1920, 1835)), plus a "Motion + material notes" board. The HTML board is `mockups/KineticLiquidMetal/index.html` |
| Materials dominate (TJX's rule, `CLUSTER_PROMPT` at main 2179a66) | ✅ | Every physical part is a full-strength Blender render: the housing, the glass, the mercury column, the pool lens and the beads. ComfyUI provides the brushed-titanium grain and the tube liquids. Only live data is vector. The before / after pair below is full-frame and obvious without zooming |
| Bespoke Blender + ComfyUI assets, visibly used | ✅ | 3 Blender layers and 2 ComfyUI plates; see `assets/clusters/kinetic_liquid_metal/ASSETS.md` and the recipe `tools/asset-forge/src/recipes/kinetic_liquid_metal.rs` |
| Real 3D + real fluid (conductor note) | ✅ | The Blender-modelled instrument plus the kit's live GPU fluid (`fh6_kit::fluid`, 128×64) inside the pool, driven by telemetry (see "Fluid") |
| Module complete: zone table, no allocation in `update` / `draw`, `make` kept | ✅ | `mod.rs`: zone table in the header, fixed arrays only, and stack-formatted strings (`digits_str`, `deg_str`, `fixed2`, `gear_str`) |
| Goldens | ✅ | `FH6_UPDATE_GOLDEN=1 cargo test -p fh6-clusters --test golden_images kinetic_liquid_metal`, then the same command without the variable: ok (4 images) |
| Clippy, fmt | ✅ | `cargo clippy -p fh6-clusters -p asset-forge --all-targets -- -D warnings`: clean. `rustfmt --edition 2021 --check` on my two files: clean |
| Under 0.5 ms GPU at 4K | ✅ | preview-export sequence: GPU p50 0.351 ms, p99 0.366 ms with the GPU otherwise quiet; 0.268 / 0.275 ms while other chats held it at full clocks |
| Live demo, 60 s | ✅ | `FH6_WheelDash --demo --cluster KineticLiquidMetal --stats --bench-seconds 60`: 3651 frames (61.1 fps), stable. Numbers below |
| Critique: clean pass that beats the references | ✅ | 3 rounds with an independent `ui-ux-designer` reviewer: FAIL → FAIL → **PASS**. Gate answer in round 3: "physical and rendered". "Beats the family hero frames: yes" |
| Handover | ✅ | this file. Shots are in `docs/handover-shots/cluster-kinetic_liquid_metal-*.png` |

## What it is
A sealed laboratory instrument seen face-on. A machined, brushed-titanium housing holds:
- a 240° borosilicate channel around a domed glass ampoule;
- a capillary joining the channel's shift point to the ampoule;
- a rail of eleven dark-glass bead lamps;
- three glass vials on the wings.

The mercury is the instrument:
- **Rank 1:**
  - The beads light outside-in (`ShiftLights`). Only they strobe at the limiter: 10 Hz, 100 ms held first, 25% floor.
  - The gear (Saira Semi Condensed 800, cap 168) floats on the mercury pool over a feathered dark pad.
- **Rank 2:** the speed (Saira Semi Condensed 600, cap 104) in a fixed three-cell tabular field under the ampoule.
- **Rank 3:** the mercury column is the tach. The Blender-rendered column is revealed along the arc to `rpm / max rpm`, and its round meniscus with a glint is the reading. Ticks every 500 rpm are etched inside the channel, Titillium numerals sit inside, and the span from the shift point is in `shift`.
- **Rank 4:**
  - THR / BRK test tubes, filled with the ComfyUI liquid-chrome plate tinted `go` / `warning`.
  - The G spirit-level vial: a chrome slug whose position is the felt lateral G and whose length is the longitudinal G.
  - The G readout, and the slip readout (`caution` above 8°).
  - The logo crest (dial variant, 72 × 32).

Signature moments:
- **Limiter:**
  - The meniscus warms to `shift` steadily and never flashes.
  - Droplets pinch off at 5 Hz, run down the capillary in 0.4 s and land in the pool as GPU-fluid splats.
  - The pool rises 16 px over 2 s of hold and drains in 0.3 s.
  - Shot: `cluster-kinetic_liquid_metal-limiter_frame41.png`.
- **Upshift:**
  - The old glyph shrinks to 0.92, dims and sinks under the surface in 50 ms.
  - The new one enters from 1.12 with the 24 px slide (`HeroGear`).
  - The surface bobs once: my under-damped oscillator, T 0.62 s, ζ 0.35 (the tokens' `fluidSlosh`).
  - The fluid takes an impulse.
  - Shot: `cluster-kinetic_liquid_metal-upshift_frame43.png`.
- **Drift / braking:** the pool tilts on `fluidSlosh` (≤ 22°, `LiquidSurface`) and the vial slug slides and lengthens.
- **Idle is still:** no splats, the fluid stops stepping after 3 s, and the springs settle.

## What was built
- `crates/fh6-clusters/src/clusters/kinetic_liquid_metal/mod.rs`: the cluster, with 5 unit tests:
  - envelope
  - hood fallback
  - speed / gear / pool clearances (const-asserted) and the ≤ 42 px strobe strip
  - formatting helpers
  - bob settling
- Also in the module folder: `README.md` (status) and this `HANDOVER.md`.
- `tools/asset-forge/src/recipes/kinetic_liquid_metal.rs`: the `INSTRUMENT` bpy scene (one model, three layers), two ComfyUI plates, and the post-processing:
  - the wing fade
  - glass alpha from brightness
  - seamless luminance plates
- Shared one-liners, so the set builds: `recipes/mod.rs` (`pub mod`), `sets/mod.rs` (the arm), and `main.rs` (the `SETS` list and both help strings).
- `assets/clusters/kinetic_liquid_metal/`:
  - `housing.png`, `mercury.png`, `glass_body.png` (Blender)
  - `housing_metal.png`, `column_reflection.png` (ComfyUI)
  - `ASSETS.md`
- `tests/golden/images/KineticLiquidMetal_0{1..4}_*.png`
- `docs/handover-shots/cluster-kinetic_liquid_metal-*.png`
- `program/phases/07-cluster-factory/CATALOG.md`: my two status cells set to ✅, and the Penpot ID added in the design-board cell.

## Verification output
```
cargo test -p fh6-clusters
test result: ok. 176 passed; 0 failed   (lib, incl. 5 kinetic_liquid_metal tests)
test result: ok. 49 passed; 0 failed    (golden_images, incl. kinetic_liquid_metal)
... every other test binary: ok
cargo clippy -p fh6-clusters -p asset-forge --all-targets -- -D warnings
    Finished `dev` profile [unoptimized + debuginfo] target(s)
rustfmt --edition 2021 --check (my two files): clean

cargo run --release -p preview-export -- --cluster KineticLiquidMetal   (GPU otherwise quiet)
  01_idle                   0.455 ms GPU   22 draws    88 instances
  02_mid_cruise             0.362 ms GPU   26 draws    94 instances
  03_redline_strobe         0.372 ms GPU   33 draws   133 instances
  04_drift_braking          0.396 ms GPU   33 draws   110 instances
  sequence: 60 frames, GPU p50 0.355 ms, p99 0.366 ms
(state 01 includes first-use glyph rasterisation; while other chats held the GPU at full clocks the same build read p50 0.268 / p99 0.275 ms)

FH6_WheelDash --demo --cluster KineticLiquidMetal --stats --bench-seconds 60 (release, 3840x2160, 120 Hz)
  Frames presented 3651 (61.1 fps)
  CPU per frame                 p50 1.874  p99 3.559 ms
    build the quad batch        p50 0.639  p99 1.097 ms
    upload + record + submit    p50 0.838  p99 1.641 ms
    present call                p50 0.391  p99 0.733 ms
```
On the CPU numbers:
- The upload / record / submit and present shares are the shared host cost that the pilot, GT7 Hood Pro and RetroCyber report too. The 1 ms CPU target is a host item.
- During this run other chats held the GPU at 94–97% (sampled before and after). A first run that overlapped my own Blender render read p50 2.20 / p99 9.01 ms, and I discarded it.
- The demo synthesises telemetry in-process, so the packet series is empty.

## Visuals
- **Before / after, full frame:**
  - `cluster-kinetic_liquid_metal-assets-before.png`: the same cluster with `assets/clusters/kinetic_liquid_metal/` removed, i.e. the procedural fallback. It is vectors on black.
  - `cluster-kinetic_liquid_metal-assets-after.png`: the rendered instrument.
  - Both are the redline state over the cockpit backdrop, and the difference is obvious without zoom.
- **Board vs render:** `cluster-kinetic_liquid_metal-penpot_04_drift_braking.png` (Penpot) against `cluster-kinetic_liquid_metal-04_drift_braking.png`.
- **States:** `cluster-kinetic_liquid_metal-0{1..4}_*.png`.
- **Moments:** `…-limiter_frame41.png`, `…-upshift_frame43.png`.
- Full set: `mockups/KineticLiquidMetal/` (gitignored).

## Critique (independent `ui-ux-designer`, 3 rounds)
1. **FAIL.**
   - The housing was a grey slab.
   - The mercury read as an outline, identical to the empty glass.
   - The gear lost to the dome sheen and a mirror ghost.
   - The speed re-centred.
   - The beads read as rivets.
   - The pool read as a line.
2. **FAIL**, close. Remaining:
   - the pool surface was still a slash;
   - a notch in the "4";
   - rivet beads;
   - a uniform white bezel ring;
   - a stray-looking capillary.
3. **PASS.**
   - "It looks physical and rendered."
   - It beats the hero frames on materiality and matches them on hierarchy.
   - No rank inversions.
   - The housing is OLED-safe.
   - Polish notes, none blocking:
     - the idle pool lens is the largest lit fill (keep its peak ≤ 60%);
     - the fluid's blue wisps lean towards water;
     - the speed digits sit about 8 px from the bezel.

## My calls
- **One Blender scene, three aligned layers** (housing straight alpha → live liquid → glass straight alpha → live data), not separate renders. Everything registers 1:1 at 2 px per local px with no fitting.
- **The column is the render, revealed by an arc fill.** `Shape::arc` with a round cap, filled with an `ImagePaint` of the full mercury render. The round cap is the meniscus, which is correct for mercury (it's convex). I don't use `LiquidChannel::draw`; I use its spring, limiter latch and angle mapping.
- **The pool lens comes from the same render**, revealed under my own live surface polygon (level, tilt from `LiquidSurface`, rise, bob). I don't use `LiquidSurface::draw`.
- **No pool flipbook.**
  - A dark-studio mercury flipbook was rendered twice and posterised both times: hard emitters mirrored through steep ripples, denoised at 48 spp.
  - The Phase 6 `mercury_pool` flipbook reads as satin aluminium.
  - The rendered lens plus the live GPU fluid reads better and costs nothing per frame. I removed the recipe rather than ship a bad asset.
- **The ComfyUI chrome plate goes in the tubes, not on the pool surface.** On a 26 px band it read as "broken glass shards" (critique round 2). The surface is now a soft gradient meniscus.
- **Numerals: Saira Semi Condensed, not the spec's Exo 2.** Exo 2 ships only as a variable font, and the kit's MSDF notches its overlapping contours (a visible notch in "4", in both the gear and the speed).
- **No ghost 8s**, same reason as GT7: low-alpha text renders far brighter than its alpha.
- **Layout:**
  - Ampoule at (0, −40), not the spec's (0, −20), so the speed fits in the bottom gap.
  - G vial on the right wing, not a 520 × 28 vial under the speed: there's no vertical room under a cap-104 speed.
  - Numerals inside the channel: outside, at r 256, they collided with the bead rail.
- **Beads Ø26 on a ≤ 14 px sag, 40 px band in all.** Off beads are dark satin glass, with glossy-only "blinds" hiding the overhead sky in their reflection (otherwise each one read as a stud with a centred dot).
- **The housing wings fade to 30% at the tips**, a post-process on colour only, so the instrument floats out of OLED black instead of ending on a lit slab edge.
- **Hood view:** the cockpit layout scaled 0.7 into the hood envelope. This is a cockpit cluster; the hood default is `Gt7HoodPro`.

## `common::liquid` review (first real user, as the conductor asked)
Defects, and the API gaps I hit:
1. **`Underlay` can't be a full-strength material.** Its tint is clamped:
   - Screen = `falloff.lerp(lower)`
   - Multiply = `ink`

   It's a modulation layer by design. Under TJX's "materials dominate" rule a rendered liquid has to replace the procedural bands, not tint them. Needed: an `UnderlayBlend::Replace` (Normal, full opacity) and arc-length UVs along the tube. Today the image is mapped in screen space, so reflections don't follow the tube.
2. **The surface geometry isn't readable**, so a cluster drawing its own surface can't match `LiquidSurface`. The heave (`tilt.velocity() * WAVE`) and the tilt velocity are private. I difference `tilt()` per frame to get the velocity. Needed: `pub fn surface_y(&self, geom, x)` and `tilt_velocity()`.
3. **Hidden droplets you can't switch off or read.**
   - `LiquidSurface` spawns hop droplets whenever its latch is on, even if the cluster never calls `draw`. They keep `animating()` true, and there's no `droplets()` accessor (unlike `LiquidChannel`).
   - Each struct runs its own `LimiterLatch`, so a cluster using both has two latches that can disagree for a frame.
   - Needed: `with_droplets(false)`, a `droplets()` accessor, and a shared latch.
4. **Channel droplets fly straight across the gear well.** That's the spec's own risk, so I didn't use them. The brief wants them to run down a capillary: a path option (`droplets_along(&[Vec2])`) would make the family moment reusable.
5. **The tube draw isn't optional.** `draw_tube` and the hot glow always run inside `LiquidChannel::draw`. A cluster with a rendered tube can't use the column shading alone.
6. **Performance:**
   - The 86-point underlay polygon and the softbox polylines are costed over their whole bounding box.
   - Large-radius `Shape::arc` evaluates its whole box.
   - I kept polygons to 25 + 2 points over a 280 px box. My cost stayed at 0.27–0.36 ms.

## Kit and tool requests (frozen code; for the conductor)
1. **A per-frame GPU hook on `Cluster`.**
   - The cluster clones `wgpu::Device` / `wgpu::Queue` at setup (wgpu 30: both are `Clone`) and calls `Fluid::step_submit` inside `update()`, a separate submission each frame the fluid is live.
   - A `prepare(&mut self, device, queue, encoder)` hook would let it record into the frame's encoder.
2. **MSDF: resolve overlapping contours** (variable fonts: Exo 2, Saira[wdth,wght], Orbitron, Oxanium, Teko, Noto Sans). They currently notch at the overlaps.
3. **Low-alpha text is far brighter than its alpha.** It's probably coverage blended in sRGB, or premultiplied twice. It blocks ghost 8s in every family.
4. **Additive blend writes coverage.**
   - `BlendMode::Add` with an opaque source writes alpha 1, so a black-background "light" image showed as an opaque black box over the game.
   - Either document "additive images need alpha = brightness" or add a light-only blend that leaves destination alpha alone.
   - I converted the glass layer to straight alpha taken from its brightness.
5. **Clips are rounded rects only.** A polygon or arc clip would let a tilted liquid surface clip the glyph exactly. I derive tilt-aware rect clips.
6. **asset-forge:**
   - `build --only` rewrites the shared ledger from a partial run, so it went stale: removed jobs stay listed and the instrument layers were missing until a full-set run.
   - A large `json!` literal hits the macro recursion limit (my params are split into two objects).
   - Cycles mirror flipbooks posterise under OIDN at 48 spp with hard emitters. Use gradient worlds and ≥ 128 spp for mirrors.

## Known issues / debt
- **Polish notes from critique round 3** (non-blocking):
  - Cap the idle pool lens peak at about 60%.
  - Steer the fluid's dye towards one or two broad soft shapes; it currently leans towards water bubbles.
  - Add a few px more between the speed and the bezel.
- **Burn-in:** the static lit pixels are the numerals, the labels and the tick marks. The `fh6-core` OLED-care pixel orbit must stay on for this cluster.
- **The shared ledger is not updated.** `assets/ASSETS.md`, `assets.json`, `contact-sheet.html` and `forge.lock.json` were reverted as instructed, along with the forge's `_thumbs`. Re-running `asset-forge build --set kinetic_liquid_metal` on main regenerates my rows. All jobs are fingerprinted, so it only re-renders if inputs differ.
- **Penpot:** the boards use Saira Semi Condensed. The notes board records why the spec's Exo 2 isn't used.

## What the next phases must know
- **Rendered liquid inside rendered glass works with this layer order:**
  1. housing (straight alpha)
  2. liquid revealed by live shapes
  3. glass (straight alpha from brightness)
  4. live data

  The `INSTRUMENT` scene's `vis()` helper hides parts from camera, transmission or render per layer while keeping them in reflections. Copy that pattern for any glass-over-liquid cluster.
- **Mirror metals need a gradient world**, not emitters. Top-down metal reflects the zenith, so give the zenith a soft grey (here 0.55) or the metal reads as an outline.
- **Glossy-only "blinds"** (`visible_camera = False`, diffuse / shadow / transmission off) kill unwanted sky reflections in small spheres.
- **Penpot:** page `07 · KineticLiquidMetal` `b568ed3f-64cd-806f-8008-fd9c036d02eb`. Boards:
  - 01 `9e0d7b3c-d7c9-803c-8008-fdde19985111`
  - 02 `…fdde1b0d582c`
  - 03 `…fdde1d6948ae`
  - 04 `…fdde21005c45`
  - notes `…fdde5915ae61`
