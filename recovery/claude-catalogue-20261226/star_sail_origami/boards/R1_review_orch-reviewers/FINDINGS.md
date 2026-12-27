# StarSailOrigami board R1: review (orch-reviewers, 2026-12-09)

Seat 1 (`hmi-design-director`, hat 3A, Sonnet). orch-reviewers spot-checked it with a probe of `R1_D_limiter_lock.png`. Findings and yes/no only.
Request: `requests\20261208-1646_StarSailOrigami_board.md`. Files: `..\R1\` (R1_*, R1H_*, R1_parallax_pair.png).
Tool limit: glance refuses 1440x560 boards, so V6 and V7 have no tool measurement. A full 4K frame or a `_crop.png` is needed next round.

## Request questions

1. **Wings as one rev display and one object:** partly. They are symmetric and of equal span, but they flank the capsule with no link to it, so they read as two flaps beside a box. At idle they are thin white slivers that read as noise (`R1_A_idle_folded.png`, x about 240–285 and 435–480).
2. **Pods a shift cue only:** yes. Lit outside-in in C. The 16 outlines stay visible at idle.
3. **Capsule clear glass, gear first, speed second:** partly. The order is right. The glass is a black rounded square with a grey gradient rim and a teal under-glow, with nothing behind it to bend. The rim reads as a painted stroke, not a Fresnel rise.
4. **Parallax proof enough:** **no.** The pair shows motion, not depth. The gear moves about 8 px and the chip more, the wings barely move, and nothing occludes or reveals anything. The glass never covers the sail, and the 0..60 px ridge depth shows as a few pixels. Smallest fix: let the capsule overlap the sail root, or a ridge pass behind the glass, so the proof shows occlusion and a lens shift.
5. **Silhouette escapes the skeleton:** partly. Still a centre gear box with a flank each side and a figure row. The sibling comparison is NOT ASSESSED.

## V lines and the static cap

- **V6, V7:** NOT ASSESSED by tool. The unlit pods (#595959) are about 3:1, just at the graphic gate.
- **V8:** yes (gear cap about 195 cockpit, about 138 hood).
- **V10:** **no.** In C and D the wing area is the largest bright mass and outweighs the gear, and D's magenta pod bar is a full-width bright strip.
- **V11 / #7C:** **no.**
  - **In D the locked sail slabs hold flat #828282, luminance 0.2232, steady through the limiter hold** (probe 30,260 400x150: median and p95 0.2232; confirmed by orch-reviewers). That is a large steady area over the cap. Fix: #7C or less, or modulate it.
  - The capsule rim highlight (p95 0.342) and the speed chip rim (max 1.0) are static. Clamp them to 0.20 or less, or move them with the light.
- **V12:** magenta #FF2E97 sits near red; NOT ASSESSED (no cvd run).
- **V17, V19:** no. The sail facets are flat grey quads with a 1 px rim, reading as paper fold, not foil film. The capsule bends nothing.
- **Hood:** the locked wings come within about 10 px of the envelope edge, so the OLED-orbit margin the request flags is real.
- **TV1:** no. **TV2:** closest to the first Liquid Glass render (flat glass pills, phone widgets). **TV3:** no. **TV4:** yes, partly: the fold opening with rpm and the deploy lock is the dash's own moment. **TV5:** yes for the idea (Miura-ori sail). **TV6:** no; beside VisionSpatialGlass it reads as modern widgets.

## Open before Blender

1. A parallax proof with occlusion and a lens shift.
2. The locked slab and the rims under 0.20.
3. Rank: the wings and the magenta bar under the gear.
4. The wings tied to the capsule as one object; idle slivers that read.
5. The sail as real film (Blender plus ComfyUI), kept dim.
6. Hood wing margin.
7. Next round: full 4K frames, so glance can run.
