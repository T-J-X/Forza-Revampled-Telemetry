# TJX's verdicts on past clusters: the quality TJX expects

TJX, 2026-11-29: "a review panel with all the skills it needs so i dont need to intervene, check past clusters for the quality i aexpect". This page is that check. It lists what TJX actually said about earlier renders and boards, word for word, so a reviewer can hold a dash against TJX's own bar rather than a guess at it. It sits beside the five shipped goldens of `docs/DESIGN_BAR.md` §1: the goldens show the finish, and this page shows which directions TJX loved and which TJX threw out.

Every reviewer of the six-lead panel ([panel.md](panel.md)) and the orchestra's milestone review reads this page and answers TV1 to TV6 at the end, yes, no or NOT ASSESSED (with reason), each with its evidence. Findings and yes/no only: no scores.

## Loved: build toward these

| Work | What it was | TJX's words | Look at |
|---|---|---|---|
| `Gt7HoodPro`, the rebuilt "Bonnet Line" (2026-11-28) | A Cycles plate of the static hardware: a black-glass light bar with 95 lens cells, polished black-chrome chamfers, a forged-carbon car chip made from a seamless ComfyUI texture, a polished boost arc, a red enamel suggested-gear tile. The hardware is kept dim (p95 luminance about 0.04) and the live data is drawn on top. | "i like what you made"; on the lit LED run: "nrautiful"; where the lit LEDs meet the unlit smoked lenses: "amazing"; on the before and after sheet: "this design is clean the two befores are so bad" | `tests/golden/images/Gt7HoodPro_hood_*.png`, `docs/handover-shots/cluster-gt7_hood_pro-after_02_mid_cruise.png`, `cluster-gt7_hood_pro-strip_before_after.png` |
| `AmgMbuxSuperscreen` board v4 (2026-11-28) | An SDXL dusk sky inside a tunnel whose ring ribs are the rev counter, filling back to front; a warm sky at redline; the horizon tilts with G. TJX's own idea, built from the research: "subtle clouds and horizon tunnel background and the tunnel from the back to front being the rev limiter". | "It's so close to perfect"; "Just don't lose the clouds they look sick and will animate nice" | Drive `amg_mbux_superscreen\board_v4_exports\v4_0*.png`, `runtime_v4\sky.png` |
| `VisionSpatialGlass` Penpot boards (2026-11-28) | Layered visionOS glass (wings, pane, puck, blade) at real depths, a 16-ring rev tunnel filling back to front, a dim sky and horizon tilted by lateral G, outlined-glyph lettering. | "This is on path to being insane holy! Love this how it's going" | Drive `vision_spatial_glass\penpot_v4\0*.png` |
| `LiquidGlass` pilot direction (2026-11-27) | Every piece a real lens: the gear under a dome that magnifies it, a surface ripple on upshift, pieces that fuse under braking. The direction was right; the bar is higher than "modern". | "exactly we want 2027 future not anything less just modern in all fairness" | `tests/golden/images/LiquidGlass_*.png`, `docs/handover-shots/cluster-liquid_glass-after_02_mid_cruise_cockpit.png` |
| The Blender film of the `BugattiTourbillon` cluster (2026-12-21) | Our own asset-forge recipe at double size: 80 % of the metal lit, the exposure lowered instead of the metal darkened, four soft lights, machined edges, another finish on each neighbour | "insane realistic compared to what you did"; "the dashes looked so much more realistic than what we did or atleast the bugatti" | the stills in `D:\FH6\shared\references\film-bar_2026-12-21\`; the `film-grade-hardware` skill |
| The frameless car of `DriftGlass` (2026-12-09) | The drifting car from above with its swept drift lines as the hero, the data floating round it | "if you can make it not a slab and incorperate the drifiting car cheffs kisss" | `D:\FH6\dashes\drift_glass\boards\` |
| `AmgMbuxClassic`'s film-look frame and wells (2026-12-22, its own chat) | The real display's frame as dark gunmetal with the film's light: two corners gleam, the rest falls towards black (median 0.037, brightest gleam 0.35, the brightest direction 5 times the darkest). The dials sit in wells with a polished rim, one soft reflection crosses the cover glass and fades out, the needles are thin white-hot blades that throw their red on the dial, and every figure stays sharp on top. | "It doesn't always need a frame btw this does look cool as fuck though so always keep as an option"; "Yes by that I meant the outside frame". So the frame is a choice, and the dash is finished both ways. | `D:\FH6\dashes\amg_mbux_classic\renders\posts\2026-12-22_2204_film_frame_and_wells.png` |

## Rejected: never ship these

| Work | What it was | TJX's words |
|---|---|---|
| The old `Gt7HoodPro` | Cyan swept wing ribbons, a glass gear pod, diamond lights | "shit" (pinned on the old gear pod); "the two befores are so bad" |
| `AmgMbuxSuperscreen` boards v2 and v3, and the 2026-11-23 MBUX cluster | Part-for-part copies of the real W214 display; an MBUX that loosely cited the car | "It looks nothing like how it should"; "still not 100% the same"; "looks nothing like MBUX"; on having to supply the ideas: "So many ideas you had when researching why am I doing this" |
| A `VisionSpatialGlass` flat outline sheet | Flat wireframe outlines of the glass pieces | "This is ass" |
| A murky single-slab Liquid Glass | One frosted, tinted slab instead of clear separate pieces | "liquid ass" |
| The first Liquid Glass render | Flat-faced glass pills and a disc with thin rims, in the style of today's phone widgets | "2027 future not anything less" |
| Early previews (2026-11-23) | Procedural-only dashes | looked "straight factory"; "force it to use blender and comfyui, we want the best not subpar" |
| `AmgOneF1` first build (2026-11-29, its build thread) | The real display's zones drawn flat grey on black, not in the real screen's blue, red and yellow light | "this looks nothing like the real life version" |
| The merged `PorscheAnalog` (2026-12-01, design sign-off board chat) | Overlapping dark dials, plastic bezels, flat faces; one of the five golden benchmarks | "i looked back at the porshe cluster and thats amater hour". A merged or golden dash is not proof TJX accepts it |
| The built dashes as a whole (2026-12-01, quality audit chat) | The 18 built and in-progress dashes | "Seriously make sure all threads are correct alot of work looks like shit" |
| `DriftGlass` boards v3 and v4 (2026-12-09) | A tile grid with a small window; then an angle wedge on a banded half-round gauge | "giant slab"; "okay no this is some bs" |
| `AmgOneF1` v7 (2026-12-10) | Red road edges arching over the gear as the tach: flat strokes with a glow | "looks ridiculous and nothing like any of the other dashes. It almost looks a little bit retro, but isn't. It's lacking a lot of depth and textures that the others have, but also creativity. It's rather basic." |
| The first `BugattiTourbillon` boards and renders (2026-12-16) | Labels placed by guess, straight lettering on round rings, dull grey housing, a flat movement | "alot of the text is just been slapped on not careflly placed"; "it looks like it misses alot of materials also" |
| `BugattiTourbillon` live on TJX's screen (2026-12-22), after Asset check, stage 4 and the blind read had passed it | An even light grey housing, cut-off gears on pure black, flat white hands with an outline, stones like flat discs, a teal plate among dark metal | "thsat bugatti just on my creen before this is not the insane realistic like the bolenmder redners" |
| Rev limiters added beside a design (2026-12-09) | A row of dots or pods that belongs to no part of the dash | "i want for that the rev limiter to be integated so much better than it is, some cars perfect. others bad."; "it should be built into the aesthetic instead of just dots" |

## What separates the two (our reading of the lists above)

- **Rendered physical hardware, kept dim, with live data on top.** The loved Gt7HoodPro plate is Blender and ComfyUI hardware at low luminance; the lit run against the unlit lenses is what TJX pinned. Flat vector fills and procedural-only parts read as "factory".
- **Telemetry that fills space with depth.** The rev tunnel filling back to front and the sky or horizon moving with G turned empty space into the instrument. Boxes of numbers, ornamental glow and swept ribbons did not.
- **Real glass in clear, separate pieces.** Thickness, rims and a lip, each piece its own object over OLED black; never one murky slab, never frost or tint.
- **A recreation is true to the real one; every other dash has an idea of its own.** On the dashes whose catalog target is Recreation, TJX wants the car itself: "yoo nice dont drift from the real one needs 1:1 we do mph" (2026-12-16). Proportions, finishes, colour, lettering and the real mph scale come from the named photo; light, exposure and depth come from TJX's film. Where TJX put an own idea on top (the Superscreen's sky tunnel), that idea wins. On inspired and concept dashes TJX wants several ideas built on the reference, not a traced car, and does not want to have to supply them.
- **Dark metal with light that travels.** The rejected Bugatti had the photo's shapes under one even grey light. In TJX's film the body is dark, every large face changes from edge to edge, thin edges gleam, and whole parts lie in layers with shadows on each other. Match the photo's parts, then the film's light.
- **Beyond today's products.** A layout that matches a current phone or car UI falls short; the bar is a 2027 production car or a film's hero prop.

## Lines

- **TV1.** Beside the five shipped goldens at 1:1 (`docs/DESIGN_BAR.md` §1), does the dash hold its own on its family's axis: finish, hardware depth, light, legibility?
- **TV2.** Does it avoid every rejected pattern above? Name the closest one and say why the dash is not that. A faithful copy is no rejected pattern on a recreation; a copy that misses the car is.
- **TV3.** Is its hero part rendered physical hardware (Blender, ComfyUI) or real optics (`docs/specs/optics.md`), and not flat vector fills or procedural-only? Beside TJX's film render at the dash's own size (`beside_film.py`, see panel-context.md), are its metal, glass and leather as real? A no here stops the dash.
- **TV4.** Does live telemetry drive a signature moment of the dash's own, beyond numbers in boxes, the way the rev tunnel or the lit LED run did?
- **TV5.** On a recreation: is it true to the real one on the named photo, part by part, and is each departure listed with its reason and TJX's words? On any other dash: is the core idea its own, from its research, and not a traced car? On every dash: is it no repeat of a sibling?
- **TV6.** Next to a current production phone or car UI, does it read as 2027-future rather than merely modern?
