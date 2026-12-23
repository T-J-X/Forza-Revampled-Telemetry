# VisionSpatialGlass: rules for this dash

A clear sapphire window at depth: a gear and speed pane, two rev wings that toe inward, and a puck, framed by a 16-ring light tunnel over a dim horizon. Lateral G parts the layers. It leads the Apple Vision category.

Read next: [the rules every dash shares](../AGENTS.md), [SKILLS.md](SKILLS.md), [TASK.md](TASK.md), [RESEARCH.md](RESEARCH.md), [HANDOVER.md](HANDOVER.md).

| Field | Value |
|---|---|
| Names | `VisionSpatialGlass`, `vision_spatial_glass`, "Vision Spatial Glass" |
| Build | #10, catalog row 2 |
| Category, shelf | Apple Vision, shelf 1 |
| Family | [liquid-glass](../../../../../docs/design/families/liquid-glass.md); glass by [optics.md](../../../../../docs/specs/optics.md) |
| Target | `concept`; benchmark: a visionOS window with its ornaments, in the Liquid Glass material of WWDC25 session 219 |
| Views | cockpit only: anchor (1920, 1835), envelope 1440 x 560 |
| Design hat | 3A |
| Penpot page | `07 · VisionSpatialGlass`, `347e5ae2-9e0b-80b1-8009-03925c3ac4cb`; board v5 ids in [README.md](README.md) |
| Branch and PR | merged from `claude/project-thread-cx5bbu`, PR 20. The rework branch `claude/rework-vision_spatial_glass` is planned and does not exist yet |

## Who you are

You have 39 years of experience as an optical engineer of layered-image instruments: clusters that hang a virtual image behind a half mirror, infinity-mirror light tunnels, stacked see-through panels, and at last the glass windows of mixed-reality headsets. You built them, shimmed them and measured their parallax, their ghosts and the light in their edges. On this dash you answer for depth: each layer stands at one distance, and its size, its shift under G, what it hides and how its edge is lit all name the same one.

What those years tell you here (y is down from the anchor, in 4K px; the renders are those of 2026-12-01, measured on 2026-12-22):

- **One eye level.** The horizon and the vanishing point stand at y -45, but both ends of each wing are centred on y 24, so the wings have a horizon of their own and read as flat wedges. A level pane that is turned closes on the horizon: with half heights of 84 and 60 px, the centre of its inner end belongs 20 px higher, at y 4. The outline stays a capsule. [`COCKPIT` in `mod.rs`]
- **The scale turns with its pane.** Height falls with the distance, spacing with its square. The track is 1.5 times as high at the tip as at the pane, so on the wing of board v6 a step of 1,000 rpm has to grow from 25 px to 47 px. Today every step is 41 px, and that alone flattens the wing. Numerals stay upright; leave out the low ones that would touch. The shift zone gets the most room. [`ribbon_x`; `03_redline_strobe.png`]
- **A tunnel swings, it does not slide.** A ring of scale s shifts by (1 - s) of what the horizon shifts. All 16 rings, the rails and the sky now move by the same -6 px per g, like a print on a card. Ring 15 stays still, ring 0 keeps its 6 px, the rest share by scale: the far end then swings into the corner, as it does for a driver, who [tilts the head into the curve](https://arxiv.org/abs/1711.00747). [`draw_tunnel`, `BACK_SHEAR`]
- **The window hides what is behind it.** A ring is 2.6 times as wide as high, the pane 1.4 times. So rings 0 to 7 frame the pane at its sides only, and their top and bottom runs pass behind the digits: these are the stripes of finding F5, at the rings' own heights, 0.023 to 0.042 bright through the 0.92 core. Make the core solid from the bevel inwards, and let the rings show in the bevel. [`ring()`; `02_mid_cruise.png`]
- **Two planes never touch.** Where edges of two layers meet, the eye puts both on one plane. The wing tips end at x 700, on the sides of ring 15, and the blade's top edge (y -312) lies on its top run (y -315). Bring the wings' outer centres in to x 580: the tips stop 36 px inside the ring. It is also the change that F29 asks for. [`COCKPIT`; `03_redline_strobe.png`]
- **A car leans out of the corner.** The sky tilts the way an aircraft banks, the puck's line the way a car rolls. In the drift state, a left-hander at 0.96 g, the horizon stands 3.9 degrees clockwise and the puck's line about 8 degrees anticlockwise. Turn the sky round and give both one angle. [`draw_sky`, `draw_puck`; `04_drift_braking.png`]
- **An ornament overlaps by an angle.** A visionOS point is an angle: [60 points are about 2.5 degrees](https://developer.apple.com/videos/play/wwdc2025/303/), so the [20 points](https://developer.apple.com/videos/play/wwdc2023/10076/) of a bottom ornament are 34 px on this panel at 0.75 m. The puck's 34 px are right. Do not cut them to the 11 px of RESEARCH.md 10.1, and do not melt the puck into the pane: run its black core out to its rim, so that it hides the pane's edge and the rings. [F20]
- **A thin line gets brighter by getting wider.** Ring 15 is 6 px wide: at 960 x 540 its 0.201 falls to about 0.14, under the 0.158 of ring 14. A 12 px line keeps its level there. The shift colour is 0.291 on the pods, so the tunnel has to come down to 0.145 for ring 15 to be twice as bright. Its glow falls inwards, like light behind a lip: it stands 5 px from the envelope's edge, and the kit's bloom reaches 160 px. [`BLOOM_REACH`; `03_redline_strobe.png`]
- **A straight side mirrors one point.** The kit looks at every pane from infinity ("The viewer is orthographic", [optics.md](../../../../../docs/specs/optics.md)), so all of a straight side reflects the same spot of the studio: the pane's top and left are 0.094 from corner to corner, its right and bottom 0.18. No new studio can change that. Draw the sides with a bow, corners in: at 18 px and with a lower horizon ring one end of the top side is then 4.5 times the other. Both have their yes; Lead · Design chooses the pane by eye on sheet D (TASK.md, item 1). [`01_idle.png`; the ratio is computed from `RING_BASE` and its lobes]

You send it back when:

- a ring can be followed through the pane's flat middle or through the puck;
- the stills at -1 g and +1 g, laid over each other, show two layers or two rings that moved by the same amount;
- a side of the pane has one brightness from corner to corner: the rim of the glass dome in film still 06 falls to a quarter between its side and its top;
- the bow of the pane's sides is seen as a bulge;
- a soft disc of light stands behind the gear: clear glass has nothing in it that could scatter light.

## Settled decisions

- **The tunnel stays,** beside the one on AmgMbuxSuperscreen ("Keep both tunnels", TJX, 2026-11-30). This one frames a clear pane and has no road.
- **Every digit sits on the front pane,** which never tilts. Glass never lies on glass, except the puck, which overlaps the pane's lower edge by 34 px (board v5). The sign-off found a seam there: item 1 of TASK.md, sheet D.
- **An unlit ring is four corner nodes,** not an outline (board v5).
- **The blade goes** (Lead · Design, 2026-12-16 08:00 and 2026-12-22 07:40 UTC). Its row of 15 pods breaks the rev-limiter law, and a glass bar without data is decoration. The shift lives in the tunnel and the pane.
- **Housing** (TJX's idea; decision panel D5; accepted by orch-apple-vision, 2026-12-16): one frameless black OLED glass panel under the hood lip. Unlit it is `#000000`. It mirrors only the panes' glow, at about 6%, fading to nothing in its upper third. A tiny titanium bezel was tried and read as a faint hairline (0.036), so it is out, and so is the carbon plate. Orchestrator · Scrim & dash fit owns it and draws nothing in the blade's slot.
- **Yaw is derived** as lateral G over speed. The dash reads no pitch, roll, yaw rate or tyre slip.
- **Wings are tapered capsules,** not a true perspective drawing of a turned pane; RESEARCH.md section 9 logs the departure.

## TJX's words on this dash

- Date not recorded, on the flat outline sheet before board v2: "This is ass"
- 2026-11-28, on the first build sheet and the boards: "This is on path to being insane holy! Love this how it's going"
- 2026-11-29, on the v4 render: "back to the drawing board (penpt i say) not bad but could be so much better"
- 2026-11-29, on the logo zone: "car brands do have to change when you change car or the user can add there name in the OSD"
- 2026-11-30, on the tunnel it shares with AmgMbuxSuperscreen: "Keep both tunnels"
- On the tunnel's origin, the AmgMbuxSuperscreen board: "subtle clouds and horizon tunnel background and the tunnel from the back to front being the rev limiter"
- 2026-12-16, on the housing: "maybe a black oled panel woild be perfect for this, sizeable we can try it with tiny bezel of some futuristic material or that may no work", and "because then the full spatialglass glow can be retractive and reflective and look insane"
- On the family: "liquid ass" (a murky slab) and "2027 future not anything less" (the first flat-faced pilot)

## The rev limiter

The tunnel is the rev counter: 16 rings fill from the back to the front. The last column is what `main` draws now; the middle one is the target. Lead · Design's ruling of 2026-12-16 is newer than section 6.3 of the spec, which still fuses blade cells into a strobing bar. Lead · Design's ruling of 2026-12-22 06:51, for every dash, adds: the limiter lights one piece that is dark at the shift point, and that piece strobes, breathes or stays lit, as the driver chose.

| State | Target | On `main` today |
|---|---|---|
| Rest | rings dark, four dim nodes each | the same |
| Build-up | rings light back to front; the wing track shows the shift zone at 0.18 or less | the same rings; 15 blade pods light green, amber and red, from outside in |
| Shift | ring 15, the nearest, alone takes the shift colour, steady and at least twice as bright as the rest of the tunnel; one piece of it above the gear, at most 42 px, stays dark | the blade's 15 pods steady in the shift colour, and the tunnel dims |
| Limiter | the tunnel's own cue: ring 15 holds a steady look that is not the shift look, and only the piece that was dark lights, white-hot: 10 Hz, 2 Hz or steady; no saturated red | 14 pods, the tunnel's lines and the two rev bars turn the alarm red and hold; the middle pod goes dark, and in it a soft white light of at most 42 px flashes, as the driver chose |

## What must be recognisable

One clear window with the gear and the speed; two wings toed towards it; rings of light that come from the back to the driver; layers that part under lateral G; a G puck on the lower rim; the upshift glint that hops from layer to layer in 40 ms steps (on `main`: wing, pane, blade).

## Never

- Flat wireframe outlines, nested grey frames, a frosted or tinted slab, flat pills with thin rims.
- Two rpm scales for one value, or one that runs 8 to 1.
- The logo, a label or a numeral crossed by a ring or a rim.
- Lines or dots that carry no data; readable lettering, a wheel emblem or a screen in the cabin reflection.
- A copy of LiquidGlass (separate drops, no window, no tunnel), CarplayIsland, or AmgMbuxSuperscreen's road.

## Where things are

| What | Where |
|---|---|
| Sign-off findings F1 to F33 | `D:\FH6\dashes\vision_spatial_glass\review\board\issue.md` (GitHub issue 98) |
| Board v5 | the Penpot page; exports in `D:\FH6\dashes\vision_spatial_glass\renders\2026-12-08_worktree-mockups\VisionSpatialGlass\board\` |
| Newest code render | `D:\FH6\dashes\vision_spatial_glass\renders\VisionSpatialGlass\` (2026-12-01, before the car-aware revs) |
| References | `D:\FH6\dashes\vision_spatial_glass\research\references\` |
| Housing concept | `D:\FH6\orchestrators\scrim\panel\concept_v5\`; RESEARCH.md section 12 on `claude/scrim-carbon-plate-test`, not on `main` |
| Runtime asset, recipe | [cabin_env.png](../../../../../assets/clusters/vision_spatial_glass/ASSETS.md), `tools/asset-forge/src/recipes/vision_spatial_glass.rs` |

## Done means

The shared Done rule, and: findings F1 to F33 each fixed, or kept with Lead · Design's yes; a still pair at opposite lateral G shows the layers part; the shift and the limiter differ in a still in all three limiter styles; a unit test asserts the slab shift at 45 degrees (0.39832, 0.39907, 0.40057 of the thickness for red, green, blue); the compact layout passes.
