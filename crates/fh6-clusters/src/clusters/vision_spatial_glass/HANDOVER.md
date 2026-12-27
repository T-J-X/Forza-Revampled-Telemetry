# HANDOVER: Phase 7 · Vision Spatial Glass (catalog row 2, build #10)

Thread "Build VisionSpatialGlass dash", branch `claude/project-thread-cx5bbu`, PR #20. Finished: the closing review and the six-lead panel ran on the v5 build, the panel's confirmed findings are fixed or reported below, and the thread merges by rule 16.

Penpot: page `07 · VisionSpatialGlass` (id `347e5ae2-9e0b-80b1-8009-03925c3ac4cb`). The build follows board v5: 01 idle `832d0cea-d688-8052-8009-04d6a323fca1`, 02 mid cruise `…04d6bf308168`, 03 redline strobe `…04d71b33a4d1`, 04 drift braking `…04d73fdb2901`, 05 what changed from v4 `…04d86174e27c` (ids start `832d0cea-d688-8052-8009-`; exports in `mockups/VisionSpatialGlass/board/`). Earlier boards: 01 idle `…0395f8a50672`, 02 mid cruise `…0395fb624082`, 03 redline strobe `…0395fe127365`, 04 drift braking `…039600f1a577`, 05 motion notes `…03951ba3137e`, 06 ideas `…0396040b493e` (every id starts `347e5ae2-9e0b-80b1-8009-`). Exports on Drive `vision_spatial_glass/penpot_v2/`.

## Exit criteria
| Criterion (CLUSTER_PROMPT.md) | Met? | Evidence |
|---|---|---|
| Introduction posted, thread not archived | yes | the thread's introduction (28 Nov); the thread stays open |
| `RESEARCH.md` with sources | yes | sections 1 to 11, sources in section 8; panel corrections (R1, R2, R6 to R8, R10, R12) on 30 Nov |
| Penpot page with 4 states, IDs in README and here | yes | page `07 · VisionSpatialGlass`, board v5 ids above and in `README.md` |
| A bespoke ComfyUI and a bespoke Blender asset used, `ASSETS.md` row; before/after pair; masters on Drive | yes | `cabin_env.png` ("Assets and masters"); the plate is a weak one (T3, reported under "Review panel") |
| Module complete, no TODOs, goldens pass | yes | module complete; goldens written and checked twice on WSL lavapipe ("Goldens") |
| 4K renders, 60-frame sequence, product page | yes | `mockups/VisionSpatialGlass/` (on E:, behind the worktree's `mockups` junction) |
| Live bench report and GPU time < 0.5 ms | yes | "Live bench" and the closing GPU line (p99 0.438 ms) |
| Direction check posted and self-reviewed to a go | yes | "Direction check" (go with changes) |
| Every closing-review line yes, or reported | yes | "Closing review"; each no is reported there or under "Review panel" |
| Visual review V1 to V26 | yes | "Visual review" |
| Six-lead review panel before the merge | yes | "Review panel" |
| Handover written, merged by this thread, MERGED posted | yes | rule 16 gate under "Closing review" |
| Draft PR since the first push | yes | T-J-X/Forza-Revampled-Telemetry#20 |

## What was built
A frameless spatial stack in a dim visionOS sky (`mod.rs` zone table): a 16-ring rev tunnel that fills back to front, a tilting horizon with a floor glow and clouds, two toed-in glass wings carrying the rpm numerals and labels, a clear front pane with the gear and speed, a glass attitude puck and a 15-pod glass blade. What the board changed from the brief: `RESEARCH.md` section 9.

## Telemetry
`race_on`, `rpm`, `max_rpm`, `idle_rpm`, `gear`, `speed`, `throttle`, `brake`, `g_lat`, `g_long`, `velocity` (the matrix row; `dash_gates` G2/G3 pass on the merged head, "Closing review"). Pitch, roll, angular velocity and tyre slip are not read (unverified); yaw is derived as lateral G over speed.

## Direction check

### Frozen expectations (written 28 Nov 08:58 UTC, before the direction-check render round)
The first-build renders (88d171d to e794797) were opened for the first-build post and the floor fix; the direction check runs on the next round, rendered with the cabin environment, which is not yet opened.

Rank order: 1 gear (white, cap 200, centre of the front pane) and the 15-pod blade (top, frontmost); 2 speed (cap 88, under the gear on the same pane); 3 the lit rev tunnel; 4 the puck (bead, caution arcs, halo) and the wing numerals; 5 labels, logo, unlit rings, sky.

Feature inventory, benchmark (a visionOS window with ornaments, RESEARCH.md section 2) and board → tolerance:
- F1 frameless glass panes floating over black, no backing slab → no panel behind the stack; black between the pieces except the sky and tunnel
- F2 depth order back to front: sky, tunnel, wings, pane, puck, blade → each later piece drawn over the earlier; overlap of pane and wings at most 12% of the wing area
- F3 the front pane holds every digit, untilted → gear and speed inside the pane's flat middle (inset 24)
- F4 wings toed in, far (inner) edges shorter → inner half height 95 ±4, outer 120 ±8 (with yaw toe)
- F5 the blade an ornament floating above the window, 15 pods, outside-in → 15 pods on 69.3 px centres ±1, lit from the outer pods first
- F6 rev tunnel: 16 rings to a vanishing point at (0, −45) behind the pane; fill from the back → rings lit in index order; ring 15's half size 700 × 270 ±2
- F7 shift colour: rings past the shift point and the whole lit tunnel at the limiter; the wings' outer slab edges steady shift colour at the limiter → hue within 20° of `palette.shift`
- F8 sky: horizon through the vanishing point, tilting 4°/g, floor glow below, clouds above → all under 10% luminance; no hard rectangle edge
- F9 glass clear sapphire, thin rims, no tint or frost (optics.md) → black stays black through the glass; rims at most ~4 px
- F10 puck: bead moves with felt G (40 px/g, at most 40), 3 caution arcs from brake 10/40/70%, halo from body slip → bead offset in `04_drift_braking` towards the felt force; arcs lit per the state's brake
- F11 one light on every rim, swinging with lateral G → highlights move between `02_mid_cruise` and `04_drift_braking`
- F12 wing numerals: one per 1000 rpm inside its ring, red from the shift point, clear of the pane → no numeral within 30 px of the pane
- Key frames: the limiter at frame 29 or 30; blade strobe 30 to 41 with the tunnel steady; gear change at 42 with the Z-hop glints (wings 42, pane ~44, blade ~47 at 60 fps).
- TJS rejection patterns to check: (a) not like a visionOS window; (b) materials only at zoom; (c) one slab with blobs; (d) flat widgets, not the 2027 bar; (e) murky, tinted or frosted glass; and his own words on this dash: "This is ass" on the flat outline draft (flatness, no depth).

### Tolerance changes (logged before re-checking)
- 09:20 UTC, F2: "overlap of pane and wings at most 12%" became "no overlap": V19 says glass never sits on glass, and the cold reviewer saw the left wing "cut by the central box". The wings' inner tips moved from x ±250 to ±296.
- 09:20 UTC, F12: the right wing's numerals keep "RPM ×1000" (not the speed unit, which moved next to the speed): the reviewer read "MPH 6 7 8" as a nonsense speed scale.
- 29 Nov 15:04 UTC, F10: "at most 40" became "at most 32", and the slip halo grows to 0.30 of the puck radius, not 0.48: on the v5 drift render the bead's glow and halo crossed the puck's 54 px rim and read as a blob stuck on the glass.

### Cold look (09:01 UTC, `02_mid_cruise_cockpit.png` at full frame, its mirror and its luminance view; before the board or notes were opened)
A wide, low stack sits in the steering-column gap over the dark cockpit. The eye goes to the white "4" first, then "118" under it, then the blue-lit rings round the central pane, then the slim bar of grey pods along the top. The central pane is a rounded rectangle of clear glass with a bright upper rim; the two side pills are glass with rim highlights from the cabin and carry grey "8 7 6" / "6 7 8" and small grey labels. Behind everything, nested rounded rectangles recede to the centre: two near the pane are blue, the rest faint grey. A small glass ball with a blue light sits under the pane. The luminance view keeps the same order: gear, speed, the lit rings, pods, labels. The glass reads as lit objects (rims, reflections); the faint outer rings read flat. Likeliest TJS rejection: (c) the outermost unlit ring reads as a frame round a slab. Checked on `review/02_mid_cruise_cockpit_crop_1160_1475_1520x640.png`: measured at 8 of 255 at most, then faded further towards the driver (`RING_IDLE_FADE`). (a) visionOS: floating clear panes and an ornament bar, yes; (b) no textures; (d) not flat widgets: the depth tunnel; (e) the glass is clear over black (`stretch`).

### Measurements (09:01 to 09:30 UTC, lavapipe, renders at f38e0ff)
- `glance`, gear 7:1 and speed 4.5:1 over `<state>_cockpit.png`: idle 12.5 / 9.2, mid cruise 15.0 / 9.7, redline 15.0 / 6.9, drift 15.4 / 5.4, all yes. Lit pods 3.1:1 (redline, strobe on) and 9.9:1 (drift) against 3:1, yes. The wing numerals measure 2.3 to 3.3:1: they are scale labels at the static cap of 19% (tokens `staticLumaMaxPct`), which by the 0.05 offset of the contrast formula cannot reach 4.5:1 over a dark of 0.004; logged as my call, and they now light in their ring's colour once the rpm passes them.
- `flash --frames 30-41`: only the 15 pods flash, each 10 Hz, 3 on / 3 off; worst 10-degree field yes; strip height 35 px against 42, yes; 3 to 6 Hz and the one-second count NOT ASSESSED (12-frame hold).
- `motion`: no stalls, no spikes; idle frames 1 to 9 move (the 200 ms show materialise, expected).
- `static`: the wing labels, numerals and logo measured 0.21 to 0.225 (static_ink assumed glass transmission, but they are drawn over the glass); fixed to 0.19 at 1.0 transmission.
- `stretch` on `02_mid_cruise.png`: 0 px not off outside the envelope plus 40 px.

### Cold reviewer (one run, 09:12 UTC, seed 1101, logo zone masked; R1 Apple Newsroom visionOS App Store window with its tab-bar ornament, R2 Apple Newsroom WWDC25 Liquid Glass hero)
- Q1: "First: the gear "4". Second: the speed "118". Third: the nested blue tunnel of rectangles, with the glass pills close behind it." Purpose: gear and speed with shift lights; "I saw no moving pointer or bar on them, so I don't know how they show a value."
- Q2: "don't know".
- Q3 (blind read, key `review/blind_key_1101.txt`): gear right on every frame; speed within 1 on every frame (92/92.5, 75/75.4, 55/54.6, 0, 51/50.8, 0, 83/82.7, 97/96.9); shift lights right on every frame (limiter all lit; frames 22, 24, 51 partly lit; idle and early pull dark); rpm zone "don't know" on every frame but the limiter (limiter named from the lights only).
- Q4: R1 and R2 "different", both orders; "Neither photo shows a real car display."
- Q5 findings and what was done: (1) the wing pills give no reading, "MPH 6 7 8" makes no sense → fixed: numerals light as the rpm passes them, the head ring of the tunnel burns brighter and wider, both wings say "RPM ×1000", the unit moved beside the speed (f38e0ff). (2) rpm zone unreadable → same fix; to be re-checked by the closing review's blind read (V5 is not asked again at this point). (3) limiter pods violet like the glowing frame → not fixed: the shift colour is the family's limiter colour, and the tunnel holding it is the board's signature moment. (4) nested rectangles busy behind the speed → partly fixed: the unlit tunnel fades towards the driver and the core over the speed is 0.92. (5) speed thinner than the gear → not fixed: rank 2 under rank 1 by design. (6) the idle "0" low and right of the N → not fixed: three tabular cells keep the digits still; the N is the shared `HeroGear` neutral grey. (7) the dark pod bar barely visible → not fixed: unlit pods stay dark by the family rule. (8) labels small and grey → not fixed: the static cap. (9) the left pill cut by the central box → fixed (wings clear of the pane). (10) cockpit photo at the frame edges → the review composite, not the dash. (11) the ball's purpose unclear → not fixed: the attitude puck (felt G, brake arcs, slip halo); it is rank 4. (12) the cluster is small in the frame → the glance frames show the whole 4K screen, by design.

### DC answers
- V1 yes: expectations frozen at 08:58, before the cabin-environment round (rendered 09:00).
- V2 yes: the cold look above, written before opening the board and the notes; rejection patterns checked on the named crop.
- V3 yes: one fresh-context `cold-reviewer` run, findings recorded above.
- V4 yes: "First: the gear "4"."
- V6 yes: gear and speed pass in all four states; the numerals are static scale labels at the static cap (my call, above).
- V10 yes: the squint view (`review/04_drift_braking_cockpit_squint.png`) keeps the gear and the lit pods, then the tunnel and the speed; labels and unlit rings go first.
- V13 no: "don't know". Not fully blind (the agent read AGENTS.md, section 8 of the skill), and a car cluster built on a visionOS window is unlikely to be named from the image.
- V14 yes for layout, geometry and colour: the unit tests pin the zone table (envelope, toe, rings, pods, pane digits, numerals, wing gap); F1 to F12 matched except the logged F2 change.
- V15 no: blurred, R1 is one large window with a side ornament; the render is a central pane with two wings, a top ornament bar and a tunnel. Related masses (floating pane, ornament), different arrangement: the concept is a car cluster, not a copy of the window.
- V16 yes: `review/board_vs_render.png`. Every board zone is where `Geom` puts it; departures logged in RESEARCH section 9 (tapered wings for quads, labels under the numerals, wings clear of the pane). The render is richer than the board (real glass, cabin reflections, the glowing tunnel inside the pane).
- V17 yes: the reviewer named the "glass box" and "glass pills" unprompted; rims follow one light.
- V19 yes: the glass bends the tunnel and sky behind it, stays clear over black, rims crisp; highlights move between mid cruise and drift (`VirtualLight`); no glass on glass since f38e0ff.
- V20 yes: `stretch`, 0 px outside the envelope.

### Decision: **go with changes**
V13 and V15 are no for the concept itself, which the rule calls a no-go. TJS's own words on this render set win (AGENTS.md rule 12): "This is on path to being insane holy! Love this how it's going" (28 Nov 08:53 UTC, on the first-build sheet). The changes listed under Q5 are done (f38e0ff).

## Visual review

### Frozen expectations, closing round (written 29 Nov 07:35 UTC, before the closing renders at the merged head were opened)
The direction-check list above stands, with the board v4 changes and the logged tolerance changes applied:
- Rank order: 1 gear (white, cap 236, centred on the vanishing point in the pane's lower half) and the 15-pod blade; 2 speed (cap 64, in the pane's upper half, unit beside it); 3 the lit tunnel with its brighter head ring; 4 the puck and the lit wing numerals; 5 labels, logo, unlit rings, rails, sky.
- F1, F4, F5, F6, F8, F9, F10, F11 as frozen above. F2: no glass on glass between the wings and the pane (the puck meets the pane's bottom rim, 34 px, as on the board). F3: every digit inside the pane's core (inset 22). F7 as above. F12: one numeral per 1000 rpm (every 2nd, 5th or 10th when two-digit numerals would touch), none within 36 px of the pane.
- New since the direction check (board v4): F13 the gear-change warp, one ring of light running from the vanishing point to the driver over 220 ms from frame 42; F14 speed streaks on the four corner rails, flowing towards the driver with speed, backwards in R, still while `race_on` is false; F15 glass thickness by size (pane 28, wings 20, puck 16 px; the blade 22): the pane lenses most.
- Key frames: limiter at frame 29 or 30, blade strobe 30 to 41 (3 on / 3 off, 10 Hz) with the tunnel steady in the shift colour, gear 3 → 4 at frame 42 with the glints (wings 42, pane ~44, blade ~47) and the warp ring.
- TJX rejection patterns (a) to (e) as above, and "This is ass" (flat, no depth).

### Tolerance changes for board v5 (logged 29 Nov 20:30 UTC, before the closing re-check)
TJX on the v4 render, 29 Nov: "back to the drawing board (penpt i say) not bad but could be so much better". Board v5 (Penpot `v5 · 01` to `v5 · 05`, RESEARCH section 11) changed these lines of the list above. They come from the board, written before the v5 code. The v5 renders were opened before this log, for the progress post and to measure the GPU time, so this round's look at them is not a cold first look: V2 below says so.
- F4: wing half height 60 ±4 inside (tip at x ±296) and 84 ±8 outside, not 95 / 120.
- F6: the farthest ring at 0.42 of the nearest (exponent 1.25), so every ring frames the pane, not one hidden behind it; ring 15's half size stays 700 × 270 ±2. Unlit rings are four corner nodes on the rails, not grey outlines.
- F12: each wing holds an rpm ribbon under its glass (x ±330 to ±650, y 30), filling outward from the pane, shift colour past the shift point, a white bead at its head; numerals 1 to 8 over it on the same linear scale, none within 36 px of the pane; "RPM ×1000" under the left wing, the logo zone under the right.
- F10: the bead's reach at most 32 px (the 15:04 UTC log under the direction check).
- GPU: the drawn halo under the outer rings is gone (the bloom carries the glow) and the floor glow reaches 0.72 of the envelope's half width (RESEARCH section 11, the profile).

### Cold look, closing round (29 Nov 20:40 UTC, `02_mid_cruise_cockpit.png` at dc01712, its mirror and its luminance view, before the board, the references or the notes were opened this round)
A wide, low stack sits in the steering-column gap, with the cabin and the road around it. The eye goes to the white "4" first, then "118 MPH" above it, then the pale blue frames ringing the central pane, then the two glass pills at the sides with their blue bars, then the dark bar of round pods along the top. The pane is a rounded rectangle of clear glass with a bright upper rim and faint horizontal streaks inside it. Each pill is tapered glass with a bright rim, holding the numerals 1 to 8 over a bar lit blue from the pane outward to a white dot at 5, with "RPM ×1000" under the left one and "PORSCHE" under the right one. Behind them sixteen rounded rectangles recede into the pane, all lit pale blue, and thin rails run out from their corners past the stack, dotted and dashed. A small glass ball with a blue bead sits under the pane, with two dim arcs under it. A faint grey band runs across the whole width at the height of the speed, over the cabin on both sides, and ends at a straight vertical edge right of the right pill. The luminance view keeps the order gear, speed, ring frames, lit numerals and bars, puck; the pods and labels are darkest; the band shows as a darker stripe over the cabin. The glass reads as lit objects (rims, bevel highlights), the rings as lines of light, the band as flat.

Failure first. Likeliest rejection: the band, a straight-edged haze laid across the cabin (F8 "no hard rectangle edge"; line 18 of the closing checklist, no opaque box). Cause: the sky's clouds and floor glow were drawn with `intensity`, which keeps full coverage, so over the game they were a dim opaque band, and at rest cloud 1 reached x −820 against the envelope's −720, so the clip cut it. Fixed: the sky's light now lowers its coverage with its light (`fade`), and each cloud shrinks and dims to fit 24 px inside the envelope. Re-checked on the next render (below). TJX's patterns: (a) visionOS: clear floating panes and an ornament bar over the window (`review/02_mid_cruise_cockpit_crop_1160_1475_1520x640_mirrored.png`), yes; (b) no textures on vector shapes; the cabin environment shows only in the rims; (c) no backing panel: black shows between the pane, wings and tunnel lines; (d) depth: the tunnel recedes behind the pane and the pills toe in; (e) the glass is clear: re-checked with `stretch` below. "This is ass" (flat outlines): unlit rings are nodes now, lit rings are lines of light with bloom.

### Cold reviewer, closing round (one run, 29 Nov 20:55 UTC, seed 2911, logo zone masked at anchor 355,38 250x64; renders at dc01712 plus the sky fix; R1 and R2 as at the direction check)
- Q1: "First: the big gear "4". Second: the speed "118 MPH". Third: the blue nested tunnel frames, then the twin rpm pills." Purpose: "a driving display showing gear, speed, engine rpm and shift lights."
- Q2: "don't know".
- Q3 (blind read, key `review/blind_key_2911.txt`): gear right on every frame; speed within 1 on every frame (0/0, 92/92.5, 79/79.2, 93/93.0, 118/118, 55/54.6, 92/92.5, 93/93.1); rpm zone right on every frame but glance_04, where (frame 44, 74%, mid) was read "high, close to the mid/high line". Shift lights: limiter frames "all lit", idle and cruise "dark", frames 23, 44 and 46 "partly lit" (checked on crops under V5).
- Q4: R1 and R2 "different", both orders; "In common with A.png: rounded glass-like panels floating over a background. The layout is not shared."
- Q5 findings and what was done:
  1. The left scale runs 8 to 1, and two scales show one value. Not fixed: the wings mirror about the pane and fill outward from it (board v5), the tunnel's symmetry.
  2. "A thin horizontal line crosses the pane at mid-height, through the gear numeral. It reads as a seam." Fixed: it was the horizon line, whose light peaked at the pane's centre, and the floor glow, whose top edge at the horizon was brightest under the pane and showed through its black core. The line now runs out either side of the pane and fades 16 px before it, and the floor glow is dark under the pane and brightest just beyond its sides.
  3. The idle "0" sits right of centre, near the top of the "N". Not fixed: three tabular cells keep the digits still as the count changes (direction-check finding 6).
  4. The foot of the "4" seems to reach the pane's bottom in glance_04 and glance_08. Fixed: on an upshift `HeroGear`'s entry starts the new glyph below its rest place, and in frames 42 to 44 its foot ran past the pane's rim into the puck, whose lens magnified it (`review/gear_foot.png`). The gear is now clipped to the pane's core, ending 3 px above the puck, so it rises into the window from below.
  5. "RPM ×1000" is small and grey, with tunnel lines crossing it. Not fixed: a rank 5 label at the static cap.
  6. The wing numerals are small beside the gear and speed. Not fixed: rank 4 scale marks; the ribbon carries the reading.
  7. The end "8" looks clipped at the wings' outer ends on the limiter. Not fixed: at 3x it sits about 20 px inside each rim (`review/wing_ends.png`); at glance size the shift-colour edge sliver at the pill's end is what reads as a cut.
  8. "At the limiter the shift lights and the tunnel frames turn the same soft lavender ... The limiter state does not stand out from the decoration." Partly fixed: the lit pods and the ribbons sat on rings of their own hue (`glance`: pods 2.4:1, ribbon 2.7:1 on the limiter against 3:1), so a black core now sits under the blade and under each ribbon track. The hue stays the palette's shift colour (direction-check finding 3); the 10 Hz strobe is the alarm.
  9. The nested frames are the busiest thing at the limiter. Not fixed: the lit tunnel is rank 3, by design, and fades first in the squint view (V10).
  10. The unlit pods look grey in A.png and darker in glance_05. Not fixed: the same pixels at two scales (A.png is 1:1, the glance frames are shrunk to 1430 px).
  11. The puck has no meaning the reviewer could see. Not fixed: rank 4, the felt-G attitude puck (direction-check finding 11).
  12. The dashed diagonal lines look decorative. Not fixed: they are the rails whose streaks flow with the speed (F14), still in a still frame.

### Measurements, closing round (29 Nov 21:00 to 21:20 UTC, PC RTX card, renders at 719825c; review images under `mockups/VisionSpatialGlass/review/`)
- `glance` over `<state>_cockpit.png` (zones in anchor px: gear −120,−150 240x280; speed −140,−228 190x104; pods −525,−316 1050x52 as a graphic; right ribbon 320,12 350x36 as a graphic): gear 12.6 / 15.0 / 17.0 / 14.6:1 and speed 6.3 / 8.3 / 8.6 / 8.4:1 (idle, cruise, redline, drift). Lit pods 4.0:1 on the limiter and 9.7:1 in the drift; ribbon 6.9:1 cruise, 3.1:1 limiter, 7.6:1 drift. Before the cores under the blade and the ribbons (334fadb) the limiter measured pods 2.4:1 and ribbon 2.7:1. At idle and cruise no pod is lit, and at idle the ribbon is empty.
- `flash --frames 30-41`: the 15 pods flash at 10 Hz, 3 on / 3 off, each its own area; worst 10-degree field 7985 of 21526 px², yes; tallest block 35 px against 42, yes; no red flashes. One more area: 1 px on the puck's lower rim at 7.5 Hz (the puck's glass mirroring the strobing pods). 3 to 6 Hz and the one-second count NOT ASSESSED (12-frame hold).
- `motion`: no stalls; one spike, frame 10, where the sequence jumps from idle in N to the pull in 3rd (gear, rings and ribbons all change): data. Idle frames 6 to 9 still move: the 200 ms show (materialise) of a fresh dash.
- `static` (four states and frames 10 to 59): static p95 at or under 0.2, yes, after the static ink went from 0.19 to 0.17 (at 0.19, pieces of "RPM ×1000" and the logo's first letter measured 0.206 to 0.211, where the wing glass's reflection adds about 0.02). Two areas over the cap remain, neither static structure: 8 px of the speed's last cell (a stroke every value shared over the sequence) and 1 px at a pane corner.
- `stretch` on all four states: 0 px not off outside the envelope plus 40 px; the clouds taper out before the envelope's ends (no rectangle edge since the sky fix); corners off (`probe`, 0.0000).
- `cvd` on `04_drift_braking` and `03_redline_strobe`: the shift stages read by count from the outside in, the caution arcs by count, the limiter by all pods lit; the luminance view keeps every stage.
- Gear change (`review/upshift.png`, frames 39 to 50): "3" to frame 41, "4" from frame 42, no blank or doubled frame; the warp ring crosses frames 42 to 44 (F13).
- Board v5 against the render (`review/board_before_after.png`, `diff --fit`, boards saved from Penpot to `mockups/VisionSpatialGlass/board/`): every zone in place.
- Colour: lit pods OKLCH h 284 and the lit outer ring h 286 on the limiter (`probe`), the palette's shift colour.
- GPU: 0.282 / 0.398 / 0.439 / 0.425 ms per state, sequence p50 0.426 and p99 0.439 ms (under 0.5).

### Re-check after the panel fixes (30 Nov 09:30 to 09:45 UTC, PC RTX card under `gpu-lock`, renders at 093b005; images under `mockups/VisionSpatialGlass/review/final/`)
Only what the fixes touched was measured again (the fixed checklist's rule); these values replace the ones above where they differ.
- GPU: 0.279 / 0.396 / 0.435 / 0.415 ms per state, sequence p50 0.418 and p99 0.438 ms.
- `glance` (same zones as above): gear 12.6 / 15.0 / 17.4 / 14.6:1, speed 6.3 / 8.3 / 8.8 / 8.4:1, lit pods 4.6:1 on the limiter and 9.9:1 in the drift. The ribbon against the wing round it (zone 325,12 350x36): 6.9:1 cruise, 3.4:1 limiter. The ribbon band alone (325,21 330x18) is 1.9:1 on the limiter: fully lit, its only dark is its own halo. Labels (−580,52 200x40) 2.0 to 2.6:1, under 4.5:1.
- `probe` on the limiter: the head ring's peak (p95) 0.20 against the lit pods' 0.29 (before: 0.47 against 0.29); unlit pods #1B1C1E, luminance 0.012 (before #36383A, 0.039; board v5 0.0075); beside the pane at the limiter the floor glow is out (median #181D26 where the navy block was).
- `flash --frames 30-41`: the 15 pod areas only, each 3 on / 3 off at 10 Hz; worst field 7991 of 21526 px², yes; tallest 35 px against 42, yes; no red. 5 px at the pods' edges show 1 or 2 on / 3 off (antialiased edge pixels under the bloom). The rail areas (streaks, now still in calm and inside the tunnel's bloom layer) and the 1 px puck-rim area no longer flash.
- `motion`: no stalls; the idle frames settle (frame 9 1.2% changed); the spike at frame 10 is the idle-to-pull data change.
- `static` (the four crops and frames 10 to 59): static p95 0.190, yes. Over the cap: 11 px of the right wing's "1" (4K 2230,1821), lit with the rpm, which passes 1000 in every review frame; 16 px near the left wing's inner tip under its ribbon (1598,1883), not identified, reported; 8 px of a speed stroke every value shares; 1 px at a pane corner. None is static structure.
- `stretch`: 0 px not off outside the envelope plus 40 px in all four states.
- Gear change (`review/final/upshift.png`, frames 41 to 45): "4" from frame 42, no blank or doubled frame, and the warp no longer crosses the gear (it starts at the first ring whose sides clear the pane).
- Squint (`review/final/glance_03b/03_redline_strobe_cockpit_squint.png`): gear and pods last; the lit tunnel still outlasts the speed (V10, reported).

### Checklist V1 to V26 (closing review)
- V1 yes: frozen at 07:35 UTC before the closing renders; the board v5 changes logged at 20:30 UTC before the re-check (they come from the board, drawn before the v5 code).
- V2 yes, with a caveat: the description and the failure-first check above were written before the board, references and notes were opened this round, but the v5 renders had been opened earlier for the progress post and the GPU work, so this was not a first sight. Each rejection pattern was checked on a named crop.
- V3 yes: one `cold-reviewer` run on the neutral, logo-masked packet; every finding recorded as fixed or not fixed.
- V4 yes: "First: the big gear "4"."
- V5 no: gear, speed (within 1) and shift lights right on every frame (frames 23, 44 and 46 checked on `review/pods.png`: 4, 3 and 2 per side lit); the rpm zone right on every frame but glance_04 (74%, read "high, close to the mid/high line"). It cannot be asked again. The wing ribbons give the zone, but a reading 6 points from a zone boundary is within what a glance at a 1-to-8 scale resolves.
- V6 no: gear and speed pass in all four states; the lit pods and the ribbon against the wing pass wherever lit (re-check above); the labels ("MPH", "RPM ×1000") and the wing numerals stay under 4.5:1 in the blur gate (2.0 to 2.6:1), bounded by the 0.2 static cap (the panel's H5, reported).
- V7 yes: in `review/pods.png` and the squint views, idle (grey), the stages (green, amber), the strobe's bright and dim violet phases are plainly different.
- V8 yes: gear cap 236 px, speed cap 64 px (`Geom`), both over 40 and 17.7 px; wing numerals 28 px; every stroke that carries information is at least 2 px.
- V9 yes: the limiter flash map marks the pods only, no digits.
- V10 no for one pair: in the squint views (`review/<state>_cockpit_squint.png`) labels, nodes and the sky go first, and the gear and the lit pods last, but the lit tunnel (rank 3), a light about 1400 px wide, outlasts the speed (rank 2, 64 px digits); on the limiter it reads as one violet mass round the pane. The same order was found and accepted at the direction check ("then the tunnel and the speed"). The speed passes the blur gate in every state (6.3 to 8.6:1), so it reads at a glance; the order is reported, not changed, because the tunnel is the concept TJX chose.
- V11 yes: `static` above.
- V12 no: red is used only at the redline and for the caution arcs' braking, and every `cvd` panel keeps the states by count, but the product page's base-hue badges read "bad" in all four states (6, 19, 4 and 21% of the lit pixels against the tokens' 80%): the tunnel, sky and pods are the palette's primary-to-secondary blend and its shift colour, not the base hue (the panel's V12 finding, reported).
- V13 no: "don't know", as at the direction check: a car cluster built on a visionOS window is not one real display (V13 reported, not fixable afterwards).
- V14 yes: F1 no backing panel (black between the pieces, `stretch`); F2 no glass on glass between the wings and the pane (unit test `the_wing_numerals_and_ribbon_land_on_the_wings_clear_of_the_pane`), the puck overlapping the pane's lower edge by 34 px as on the board (see V19); F3 every digit in the pane's core (`every_digit_on_the_pane_sits_in_its_flat_clear_middle`, `tenth_gear_and_kmh_fit_the_pane`); F4 wings 60 / 84 (`the_wings_toe_in_their_far_edges_shorter`); F5 15 pods on 69.3 px centres (`the_pods_sit_on_the_blade_evenly`); F6 rings to (0, −45) from 0.42 (`the_rings_recede_to_the_vanishing_point`); F7 shift hue h 284 to 286; F8 the sky under 10% with no edge (`stretch`); F9 clear glass (V19); F10 bead and arcs (`the_brake_steps_the_caution_arcs`; bead inside the rim since 15:04 UTC); F11 highlights move between `02` and `04`; F12 numerals clear of the pane (`a_high_revving_cars_wing_numerals_never_touch`); F13 the warp at 42; F14 the streaks flow (the motion profile); F15 the pane lenses most. Every piece inside the envelope: `every_piece_stays_inside_the_envelope`.
- V15 no: as at the direction check, the reference is a visionOS window, not a car display; the cold reviewer: "different" in both orders, "rounded glass-like panels floating over a background" in common. A concept decision TJX confirmed ("on path to being insane", 28 Nov).
- V16 yes: `review/board_before_after.png`: every board zone in place and size; the render is clearly richer than the board and the scaffold. One departure: the board lights two pods at mid cruise; the render keeps the shared `ShiftLights` thresholds (dark at 60%). The board's red numerals past the shift point are in the code too, but the review car's shift point is above 8000 rpm, so no review state shows them. The sheet `review/board_before_after.png` is from 29 Nov 21:20 UTC (the panel's R9); the fixes since change no board zone.
- V17 yes: the pane, wings, puck and blade read as clear glass in the full frame (the cold reviewer named "glass pane" and "glass pills" unprompted); one key light at the upper left.
- V18 yes for the glass checks that apply (G1, G2, G4, G5, G11, G14, G19; metal, carbon and LED-cap checks do not apply to a glass-only dash), except G18: see V19.
- V19 no for one part: the glass bends the tunnel behind it, stays clear over black (`01_idle_crop.png`), has crisp rims by size and moving highlights, but the puck sits over the pane's lower edge (34 px), glass on glass. Kept: it is the board's ornament overlapping its window's edge, as visionOS ornaments do, and the envelope leaves no room to drop it 34 px (its caution arcs would leave the envelope). Reported.
- V20 yes: `stretch` above.
- V21 yes: the gear changes on frame 42; every pod lights on frame 27, the first frame the data reaches 98% of the limiter (the shared `ShiftLights`' limiter threshold; the frozen key frames said 29 or 30, which counted the limiter itself), and the strobe runs 3 on / 3 off from there; digits change with the data; no stalls.
- V22 yes: at 093b005 only the 15 pod areas flash, each 3 on / 3 off; the rail-streak areas the panel found (16 to 21 at 719825c) are gone (the streaks moved into the tunnel's bloom layer and rest in calm), and so is the 1 px puck-rim area; 5 edge pixels of the pods show 1 or 2 on / 3 off (antialiasing), a finding left as it is. Rates of 3 to 6 Hz and the one-second count NOT ASSESSED (12-frame hold).
- V23 yes: after the gear clip (719825c), `review/gear_foot.png`: no blank or doubled frame, the entry ends within 6 frames, and the foot stays inside the pane.
- V24 yes: the one spike is the idle-to-pull data change; no shimmer or popping in the motion profile.
- V25 yes: before, this dash's own scaffold (`git show 4912480:tests/golden/images/VisionSpatialGlass_02_mid_cruise.png`, copied to `mockups/_before/VisionSpatialGlass/own_scaffold/`; the panel's Q7). Its main failure, an under-construction placeholder with flat digits and no instrument, is gone. What it did better: a numeric rpm readout; the dash shows the rpm by the ribbons, the numerals and the tunnel instead (RESEARCH section 9).
- V26 yes: the goldens were written on WSL lavapipe, opened and checked like renders, and pass twice without rewriting ("Goldens" under "Closing review").

## Before and after pair
Before: this dash's own scaffold, `git show 4912480:tests/golden/images/VisionSpatialGlass_02_mid_cruise.png` (the golden crop of its "under construction" frame; copies in `mockups/_before/VisionSpatialGlass/own_scaffold/`). After: `mockups/VisionSpatialGlass/02_mid_cruise.png` at 093b005, and `docs/handover-shots/cluster-vision_spatial_glass-*.png` (1:1 crops). Sheet with board v5: `review/board_before_after.png` (29 Nov).

## Assets and masters
`assets/clusters/vision_spatial_glass/cabin_env.png` from `tools/asset-forge/src/recipes/vision_spatial_glass.rs` (ComfyUI cabin panorama, seed 102_203; Blender studio, seed 102_301), committed in e61bb5d; its row is in `assets/clusters/vision_spatial_glass/ASSETS.md`. Without it the dash uses the Liquid Glass studio. The raw SDXL master on Drive (`cabin_plate_master.png`) has made-up lettering on the door sill and gauges and an emblem on the wheel (KPR9); the runtime map blurs it 6 px, lights it at 0.30 and clears the 44° round the viewer, so none of it reads in the glass rims.

## Changes from the real display and from the brief
`RESEARCH.md` section 9.

## Shared places touched
`docs/TELEMETRY_USAGE_MATRIX.md` (this dash's row only).

## Requests for shared code
- `Strip` (the 15-pod strobed strip on a clock from the shift point), `static_ink` and `backlash` are copies of the Liquid Glass pilot's (`liquid_glass/mod.rs`; only `PILLS` became `PODS`). Move them to `common/` (for example `common::shift::StrobedStrip::new(count)` and `common::static_ink(ink, transmission, cap)`) so both dashes call one copy. Not done here: it edits another dash's module.
- The recipe's cube-map helpers (`PANELS`, `FACES`, `oct_dir`, `oct_uv`, `sample_cube`, `encode_env`, `environment`, `soften_plate`) copy `recipes/liquid_glass.rs`; make the family's versions `pub(crate)` and call them, so the family's tests cover both.

## What sibling dashes must know
- A tapered `Outline::Capsule` (different `radius_a` and `radius_b`) is one glass piece that reads as a toed-in pane; no quad outline is needed.
- Strokes of large rounded rectangles are drawn as four lines and four corner arcs, so each draw covers only its band.

## Review findings

### rust-review with rust-skills, and mattpocock-skills:code-review (once each, 30 Nov, one reviewer, at 719825c)
Hard rules clean: no `unwrap`, `expect`, `panic!` or `unsafe` outside tests; no allocation, logging, locking or file I/O in `update()` or `draw()`; every division guarded; no wall clock; no A/B/X/Y input. Findings and what was done:
1. A literal colour in `draw()` (`NEAR_TINT`, `#C7E9FF`, the Liquid Glass palette's secondary) ignored a custom palette. Fixed: `pal.secondary` (842b510).
2. `animating()` left out the wing toe, the slip halo, the floor glow's throttle and brake and the rim light, so on a 120 Hz panel with 60 Hz packets they stepped at packet rate. Fixed: they count while they still ease (842b510).
3. The Z-hop glints depended on the frame rate (a 20 ms window could be skipped below 50 fps). Fixed: a layer also lights on the frame that crosses its window's start (842b510).
4. After a round trip through a user font, the gear, speed and numerals came back in the role's display font, not Saira Condensed and Saira. Fixed: the dash keeps its own faces (842b510).
5. The recipe's plate cache key hashes only the first ComfyUI graph and a tag (not the size, refiner, seam job, upscaler or cross-fade), and a serialisation failure becomes a constant key. Not fixed in this round: the cloud plate is built and in git, and a change to the recipe now would force a cloud rebuild under the budget TJX fixed; reported for the next recipe change.
6. and 7. Code copied from the Liquid Glass pilot and its recipe: under "Requests for shared code".
8. The recipe copies every master to Drive on each build. Not fixed: build-time cost only.
9. The parallax spring and the four `Smoothed` constants are module consts, not tokens; none smooths rpm, speed or gear (closing line 7). Not changed.
10. to 14. Style (float equality on exactly assigned values, the 60 rpm backlash inherited from the pilot, a repeated rim-arc block, loose numbers in draw, two bloom layers, a weak recipe test, hand-copied ledger text). Not changed; the rpm backlash is named here for the panel: a 60 rpm deadband that keeps the tunnel from shimmering, not a spring (RESEARCH line 143).
Spec findings: the stale RESEARCH lines (caps, wing sizes, the homography, the numerals) and the missing `throttle` in the telemetry line are corrected; the additions beyond the brief (streaks, floor glow, warp ring) and the recede's tween are recorded in RESEARCH section 11.

### design:design-critique (once, 30 Nov, on the closing renders at 719825c)
1. The tunnel's rings show little depth falloff (one weight and brightness end to end). Not fixed: the rings already thin (2 to 6 px) and fog (to 0.55) with depth; a stronger falloff changes the tunnel TJX approved.
2. The pane looks blue-grey at cruise: the tunnel and the gear glow bent through the glass. Not fixed: it is light behind clear glass (V19), black at idle.
3. Faint horizontal lines in the pane's upper and lower bands: the tunnel's edges refracted by the bevels. Not fixed: refraction, not a texture (G5 yes).
4. Speed and gear crowded; the idle "0" sits right. Not fixed: three tabular cells keep the digits still (cold reviewer finding 3).
5. The wings toe in by outline only; the numerals and ribbon do not shrink with the taper. Not fixed: a perspective on the wing contents is a board change for a later round.
6. Mirrored double rpm scale: cold reviewer finding 1, not fixed.
7. The green and amber stages are not in the glass palette (the board lit the pods in the primary). Not fixed: the stages come from the shared `ShiftLights` and the tokens, as every dash's do.
8. The dotted rails read as a 2010s sci-fi trope. Not fixed: they carry the speed streaks (F14).
9. The logo's hollow wide face reads as broken strokes at 1:1. Not fixed: it is the brand's wordmark as the kit's logo index draws it; the custom-name option is the shared fix being scheduled.
10. The unlit pod bar reads as a loader. Not fixed: unlit pods stay dark by the family rule.
11. On the limiter the whole cluster turns one violet, the alarm and the decoration in one hue. Fixed in part: the lit tunnel now steps 35% dimmer than the pods on the limiter (842b510; pods 4.2:1, ribbon 3.2:1).
12. A thin cyan arc above the scrim's dome. Not the dash: `stretch` counts 0 px outside the envelope plus 40 px; the arc is the scrim's edge in the cockpit composite.
13. R2 is a weak reference for lensing. Noted for the research scout.

### design:accessibility-review (once, 30 Nov; contrast, colour, flashing, undriven motion)
- 1.4.3: gear and speed pass. The static labels at `STATIC_LUMA` 0.17 measured 4.4:1 on black. Fixed: 0.178, 4.56:1 on black, still at or under the 0.2 OLED cap with the wing glass's reflection (842b510; `static` yes). Over the lit tunnel the labels measure 2.0 to 2.6:1 in the blurred glance view (zone label −580,52 200x40): not fixed, they are rank 5 static marks, and the 0.2 cap does not allow more.
- 1.4.11: lit pods and the ribbon pass wherever lit. The unlit pods measure 2.2:1 at cruise: they carry no reading (dark is the state). Custom palettes are not clamped by the module: the palette engine's text-safe rules apply to every dash alike.
- 1.4.1: pass; under tritanopia the limiter's violet turns teal, and the all-lit pods and the strobe still mark it.
- 2.3.1: pass by the small-area rule (worst field 7985 of 21526 px²; 10 Hz, no red). The flash map boxes 8 of the 15 pod areas (its legend's limit); the 12 Hz line is one pixel of one pod; the labels in `review/pods.png` were mine and swapped (frame 29 lit, 30 to 32 dim, 33 lit, as `flash` measures: 3 on / 3 off).
- Reduced flash (code): a 2 Hz breath, under 3 per second; the glints, warp and recede are off. The rail streaks and the cloud drift move with speed and are not reduced in calm mode: noted, not a WCAG AA failure.

### kit-and-prebuild-reuse-gate, automotive-hardware-parity, optical-oled-physics-audit, driver-glance-and-motion-audit (once each, 30 Nov, one reviewer, on the 719825c renders; images under `mockups/VisionSpatialGlass/review/audit/`)
Answers (findings only):
- KPR1 no, KPR2 no, KPR3 no: no prebuild inventory, kit mapping or inventory list was written before the board (the dash is "procedural only by its brief" in `PREBUILD.md`); the code reuses `HeroGear`, `TabularSpeed`, `ShiftLights`, `LimiterCue`, `VirtualLight` and the family's `studio_glass`, `aim_studio` and `load_studio`. These are lines about the order of work and cannot be fixed afterwards: reported. KPR4 yes (the hero library and the family's Blender script). KPR5 no: the bespoke cabin plate was justified only in the recipe's doc comment; it is now in "Assets and masters". KPR6 yes (procedural fallback; `dash_gates` without assets). KPR7 no: helpers copied from the pilot and its recipe (under "Requests for shared code"); README brought up to date. KPR8 yes (`cabin_env.png` checked at 1:1). KPR9 no: the raw SDXL master has made-up lettering and an emblem; softened out of the runtime map (under "Assets and masters").
- AHP1 no: RESEARCH cites no five-golden benchmark notes and Drive has no `SOURCES.md` (the sources are in RESEARCH section 8). AHP2 no (a concept: V13, V15). AHP3, AHP4, AHP5, AHP8, AHP9, AHP10 yes. AHP6, AHP7 NOT ASSESSED (not AMG or Retro). AHP11 NOT ASSESSED (no power readout; no square emblem rendered in the logo zone). AHP12 no: the puck over the pane (V19), and the pane's outer bevel aliases to a stipple with single green pixels at 6x (`audit/oop_bevel_04/`): the kit's glass sampling at a steep bevel, a shared-kit finding, reported to the coordinator.
- OOP1 yes. OOP2 no at 719825c, yes at 093b005: on the limiter the floor glow under the horizon was a navy band whose top edge is the horizon itself (the panel's D7); it now goes out on the limiter. OOP3 yes. OOP4 no (the puck over the pane, V19). OOP5 yes. OOP6 NOT ASSESSED (cockpit only). OOP7, OOP8 yes. OOP9 no: the parked bench gives the dimmed frames' CPU (live bench below), but no tool here times the dimmed frame's GPU; reported. OOP10, OOP11 yes.
- DGM1 no and DGM3 no: V10 and V5. DGM2 no: the wing numerals (2.2:1 idle, 4.3:1 limiter in the blurred view) and "RPM ×1000" under 4.5:1; static ink raised to 4.56:1 on black (842b510), still under 4.5:1 over the lit tunnel; reported. DGM4 to DGM8 yes. DGM9 yes (whether the bevel stipple crawls in motion is not checked). DGM10 yes. DGM11 no: no sibling-uniqueness section in RESEARCH (VisionPetals, CarplayIsland, LiquidGlass); written below. DGM12 yes. DGM13 NOT ASSESSED (the goldens: cloud lavapipe, TJX). DGM14 no, fixed: a gear changed while the dash was hidden replayed the hop, warp and gear entry on the first visible frame; it now resumes as on its first frame after a step of 0.09 s or more or across a race edge (PorscheAnalog's `RESUME_DT`). DGM15 NOT ASSESSED (not fluid or generative).
- Sibling uniqueness (DGM11): VisionPetals and CarplayIsland are Apple Vision rows too. AmgMbuxSuperscreen (Supercar) also has a rev tunnel, clouds and a horizon: TJX, 30 Nov, "Keep both tunnels"; this one is a back-to-front rev tunnel framing a glass window, the AMG's a sky-and-road tunnel. This dash alone builds the cluster as a spatial window: a rev tunnel receding behind a clear pane, wings toed in round it and an ornament bar over it; the Liquid Glass pilot floats separate drops over black, with no window, tunnel or sky.

### Live bench (30 Nov 09:38 to 09:42 UTC, at 093b005, RTX card under `gpu-lock` (job "live bench x3 at 093b005"), 60 s each, `mock-udp` at 60 Hz; reports in `mockups/VisionSpatialGlass/live_bench*.md`, gitignored, so the numbers are copied here)
| Run | Frames | Kit passes / draws | CPU per frame p50 / p99 (ms) | of which `present` p99 | Receive → present p50 / p99 (ms) |
|---|---|---|---|---|---|
| VisionSpatialGlass, `bmw_m4_cs` (09:38:38 to 09:39:48) | 5724 | 4.0 / 18.9 | 0.673 / 0.995 | 0.360 | 0.721 / 2.797 (met) |
| Scaffold (ChronoEventHorizon), `bmw_m4_cs` (09:39:50 to 09:41:00) | 5531 | 3.0 / 11.0 | 0.633 / 1.036 | 0.394 | 0.671 / 2.107 |
| VisionSpatialGlass, `parked` (09:41:02 to 09:42:11) | 3505; 1870 dimmed | 3.0 / 8.5 | 0.636 / 1.058 (dimmed 0.633 / 1.059) | 0.419 | 0.671 / 1.102 |
The dash's own share: 0.673 − 0.633 = 0.040 ms p50, under 0.3. Its one extra kit pass is the tunnel's bloom layer (the streaks share it since 093b005; the gear's limiter bloom adds a pass only on the limiter). The first bench (01:03 to 01:07 UTC, before 842b510) ran with 12 dash threads on the PC and measured 1.246 / 13.105 ms, all of the p99 in the `present` call: the host's load, not this dash.

## Closing review
Walked line by line on 30 Nov, last at 093b005 (the panel fixes); the rule 16 gate ran on f705747, the merge of `origin/main` (b9e65d5) with this dash's lavapipe goldens; the handover commit after it changes no code. Real output on the PC (target on E:, `CARGO_BUILD_JOBS=2`, every cargo command under the gpu-lock `build` lane, the test run under `gpu.lock`):
```
preview-export --cluster VisionSpatialGlass at 093b005 (RTX 3070 Ti, gpu-lock)
  01_idle 0.279 ms GPU · 02_mid_cruise 0.396 · 03_redline_strobe 0.435 · 04_drift_braking 0.415
  sequence: 60 frames, GPU p50 0.418 ms, p99 0.438 ms
head f705747 (09:49 to 09:57 UTC)
cargo check --workspace --all-targets                        Finished `dev` profile, exit 0
cargo test --workspace (built under build, run under gpu.lock) every suite "test result: ok", 0 failed, exit 0
  incl. fh6-clusters lib 340 passed (vision_spatial_glass 12), dash_gates 10 passed,
  golden_images 75 passed (renders only on the card, PR #76), review_panel_gate passed
cargo clippy --workspace --all-targets -- -D warnings        Finished, no warnings, exit 0
cargo fmt --all -- --check                                   ok
golden_images vision_spatial_glass on WSL lavapipe            see "Goldens": written once, checked twice, byte-identical
```

### Goldens
TJX chose where goldens are made: "Cloud lavapipe only" (29 Nov), then, when no cloud session could start from the PC, "WSL lavapipe here" and "Yes, restart it" (30 Nov), and "Merge PR #76 now" (each relayed by the coordinator). None is written on the RTX card, where `golden_images` only renders. This dash's four goldens replace its scaffold set (4912480) and were made with `docs/goldens.md`'s recipe, under the gpu-lock `build` lane (job "lavapipe goldens vision_spatial_glass"), with the local Vulkan switch undone before the commit:
```
write 1 (09:43 UTC)  image goldens: Write on llvmpipe (LLVM 21.1.8, 256 bits) (Vulkan, Cpu, llvmpipe Mesa 26.0.8-1ubuntu0.3 (LLVM 21.1.8))
                     test result: ok. 1 passed; 0 failed
check 1 (09:46 UTC)  image goldens: Check on llvmpipe ...  test result: ok. 1 passed; 0 failed
check 2 (09:47 UTC)  image goldens: Check on llvmpipe ...  test result: ok. 1 passed; 0 failed
no *.actual.png left
write 2 (09:48 UTC)  sha256sum -c against write 1: all four OK (byte-identical)
```
Each golden was opened (`review/final/goldens.png`): the four states read as the renders do (idle, cruise with the ribbons, the limiter with every pod lit, the drift with the bead and caution arcs).


| Line | Answer | Evidence |
|---|---|---|
| 1 | yes | the module reads no buttons (code review) |
| 2 | yes | no placeholder; yaw derived from lateral G over speed, body slip from velocity (Telemetry); pitch, roll, angular velocity and tyre slip not read |
| 3 | yes | no `unwrap`, `expect`, `panic!` or `unsafe` outside tests (code review, clippy) |
| 4 | yes | `warm_frames_do_not_allocate` passes; the code review found no allocation, logging, locking or I/O in `update()` or `draw()` |
| 5 | yes | 0.280 to 0.438 ms per state, sequence p99 0.438 ms; cockpit is the only view |
| 6 | yes | the dash's own share 0.040 ms p50, app total 0.673 / 0.995 ms p50 / p99 ("Live bench", 093b005) |
| 7 | yes | only the kit springs and `SignalSmoother`; the 60 rpm backlash is a deadband, named under the code review |
| 8 | yes | no draw path of its own while hidden; resumes as on its first frame after a gap (DGM14 fix) |
| 9 | yes | Rust only; the recipe uses the family's Blender script |
| 10 | yes | every branch commit by TJX <TJX@Ngage.com>, no trailer; no personal names or paths in the branch's files |
| 11 | yes | nothing deployed |
| 12 | yes | no new dependency |
| 13 | yes | real output above |
| 14 | yes | kit colours throughout; the sky's light lowers its coverage (`fade`) so it never darkens the game (334fadb) |
| 15 | yes | G5 passes in `dash_gates`; divisions guarded (code review) |
| 16 | yes | `cabin_env.png` loads once in `new()`, falling back to the family studio, then the analytic one; `dashes_build_and_draw_without_assets` passes |
| 17 | yes | MTSDF text; speed through `TabularSpeed`; numerals follow `input.fonts.display`, and the dash's own faces come back after a user font (842b510) |
| 18 | yes | `stretch`: 0 px outside the envelope plus 40 px; no full-canvas fill; the black cores sit under the pane, puck, blade and ribbons only |
| 19 | yes | no wall clock (code review); the goldens are lavapipe's in WSL, written once and passing twice without a rewrite ("Goldens") |
| 20 | yes | palette roles and tokens; the last literal tint replaced by `pal.secondary` (842b510) |
| 21 | yes | `OpticalGlass` and `optics.md` only; no new optical effect |
| 22 | no, reported | gear and pods fade last, but the lit tunnel outlasts the speed in the squint view (V10, the panel's D1); the head ring and hot cores now sit under the pods on the limiter (093b005) |
| 23 | yes | V6 |
| 24 | yes | `every_piece_stays_inside_the_envelope`; anchor (1920, 1835) |
| 25 | yes | RESEARCH names the visionOS window it is benchmarked against (sections 1, 2, 8) |
| 26 | yes | separate `Geom` zones, no backing panel |
| 27 | yes | the glass reads as glass at full frame (V17); the family's assets are environment maps only |
| 28 | yes | strobe from frame 27, gear change at 42 (V21 to V23); static parts under 0.2 (V11); shift lights dark until their stage |
| 29 | yes | colours, fonts and the logo zone from the frame input; no literal colour, font or brand in `draw()` |
| 30 | no, reported | the order R&D, Penpot, ComfyUI, Blender held to board v4; board v5 changed no asset-bearing part, so no new ComfyUI or Blender pass followed it |
| 31 | yes | Penpot page and v5 board ids in README and at the top of this handover |
| 32 | yes | one asset carries both: the ComfyUI cabin panorama lit in the Blender studio (`cabin_env.png`, row in `ASSETS.md`); it shows in every glass rim |
| 33 | yes | 4K masters on Drive `vision_spatial_glass/` (`cabin_env_master.png`, `cabin_plate_master.png`, `cabin_px` to `cabin_nz.exr`); the compressed runtime map in git |
| 34 | no, reported | every local GPU job of this round ran under `gpu-lock` (named jobs); the cabin assets came from the cloud lane (e61bb5d, 28 Nov), but `Dash_Toolsoudspend.jsonl` has no line for this dash and that run's `cloud down` is not recorded (the panel's Q8) |
| 35 | yes | `## Direction check` above, with TJS's words |
| 36 | yes | `mockups/VisionSpatialGlass/index.html` from `preview-export` |
| 37 | yes | "Live bench" at 093b005: 5724 frames, receive-to-present p99 2.797 ms, the CPU per frame rows; the sequence shows no jitter (V21, V24) |
| 38 | yes | findings and yes/no only; measurements against fixed thresholds |
| 39 | yes | V1 to V26 under `## Visual review`, re-checked after the panel fixes; V5, V13 reported; V6, V10, V12, V15, V19 reported |
| 40 | yes | `## Review panel` below: six seats and the checker, each confirmed finding fixed or reported |
| 41 | no, reported | KPR1 to KPR3, KPR5, KPR7, KPR9 (review findings) |
| 42 | no, reported | AHP1, AHP2 (concept), AHP12 |
| 43 | no, reported | OOP4 (the puck over the pane); OOP9 (no GPU time for the dimmed frame); OOP2 now yes (093b005) |
| 44 | no, reported | DGM1, DGM2, DGM3, DGM11 (now written); DGM14 fixed |

## Review panel (30 Nov, on head 78c80b4, code as at 7e272d4)
Six seats at once, each a fresh project agent with the same brief: the design director (`hmi-design-director`, the 3A Liquid Glass and spatial glass hat), HMI/UX (`hmi-ux-lead`), the research scout (`research-scout-lead`), the technical artist (`tech-artist-lead`), Rust systems (`rust-systems-lead`) and QA (`qa-release-lead`); then the checker (`review-panel-checker`) once over every finding. All findings, for the checker, are in `mockups/VisionSpatialGlass/review/panel/findings.md`; the seats' crops are under `review/panel/<seat>/` and the checker's under `review/panel/checker/`. Some seats stopped on the plan's usage limit mid-review and were resumed with the same brief once it reset; none was rerun or re-briefed. Findings and yes/no only.

**The lines each seat answered no or NOT ASSESSED** (from its findings):
- Design director: 22 and V10 (D1); V19, G18, OOP4, AHP12 (D6); OOP2 (D7); OOP3 (D4).
- HMI/UX: V5 (H2); V6 and DGM2 (H5); V12 (the product page's badges); V8 (the pods' 35 px, if the shift-symbol rule covers a strip); V22 (H7).
- Research scout: TV5, DGM11 (R3); DGM10 (R2); AHP1 (R4); V14, V16 (R9).
- Technical artist: 27, V17, E1, TV1, TV6 (T1); 32, KPR4 (T3); KPR8, KPR9 (T4); 30, KPR1, KPR7.
- Rust systems: 6 (S2); KPR2, KPR3, KPR7, KPR9; DGM11; OOP9 NOT ASSESSED.
- QA: 13 and V26 (Q1); 6 (Q3); OOP9 (Q4); 34 (Q8); 19, 22, 34 and OOP9 not answered with one permitted word (Q12).

**Findings, the checker's answer, and what was done.** Fixed at 093b005 and rendered again on the PC's card unless the line says otherwise; the measurements are under "Re-check after the panel fixes".
- D1, with 22 and V10 (head ring brighter than the lit pods on the limiter): confirmed in part (the cause was the head's lean to the undimmed ink and its 2 px widening, not `HEAD_LEVEL`). **Fixed:** on the limiter the head ring keeps the tunnel's colour at its own width, and the near rings' hot cores dim by 60% (`LIMITER_CORE_DIM`): head peak 0.20 against the pods' 0.29. V10 itself stays no: the lit tunnel still outlasts the speed in the squint view (reported; the tunnel is TJX's chosen concept).
- D2, D3 and H3 (speed weak, 16 px above the gear; idle "0" on the N's shoulder): confirmed. **Not fixed:** a layout change of the pane, which by TJX's rule goes to a Penpot board first ("Penpot first, even small moves"); reported for a board v6.
- D4 with OOP3 (Z-hop glints are painted strokes): confirmed. **Not fixed:** the kit has no per-piece rim-light gain for a glint through the glass; the strokes are the stand-in, reported against the family spec.
- D5 (wing sliver drawn every frame): confirmed. **Fixed:** the slab-edge line draws only on the limiter.
- D6 and T2, with V19, G18, OOP4, AHP12 (drift bead cut at the pane's lower edge, where the puck overlaps it): confirmed. **Not fixed:** it is board v5's puck-over-pane overlap (V19); moving the puck is a board change. Reported.
- D7 and T9, with OOP2 (hard-edged navy floor block beside the pane on the limiter): confirmed. **Fixed:** the floor glow goes out on the limiter. OOP2 is now yes.
- D8, T1 and T8, with 27, V17, E1, TV1, TV6 (unlit pods a lifted grey; the dashes along the pane's top bevel are those pods seen through it): confirmed. **Fixed:** unlit pods are near-black slits by light (`POD_UNLIT` 0.012; #1B1C1E against board v5's #151515).
- D9 (lit pods have no lens of their own): confirmed. **Not fixed:** the blade's one dome lenses all 15 (board v5); reported.
- D10 (no liquid fusion; every Blob has smooth 0): confirmed. **Not fixed:** reported as a departure from the family spec; fusing pieces of different glass needs kit support for one material across a smooth union.
- D11 (no warning halo on the ribbon bead on the limiter): confirmed in part. **Fixed:** a soft shift-colour halo round the bead on the limiter.
- D12 and R11 ("RPM ×1000" crossed by tunnel rings and the wing's lower rim): confirmed. **Not fixed:** the label's place is board v5's; reported with H5.
- D13 (the logo's wordmark breaks up): confirmed in part (the letters are intact at 5x; the rings crossing it are D12's cause). Not changed.
- D14 (toe-in by outline only): confirmed. **Not fixed:** reported (RESEARCH now marks the homography superseded).
- D15 and R5 (references weak; the "wanted" frames never fetched): confirmed. **Not fixed:** reported.
- D16 (warp ring crosses the gear on frames 42 to 44): confirmed. **Fixed:** the warp starts at the first ring whose sides clear the pane (`review/final/upshift.png`).
- D17 and S7 (dimming by alpha): confirmed in part (two of the four parts sit over a black core). **Fixed:** the pods, the puck ring, the caution arcs and the rails dim by `intensity`.
- D19 (dotted rails a dated trope): confirmed in part (a taste call board v5 made on purpose). Not changed.
- H1 (the ribbon at the limiter under 3:1): confirmed. **Fixed in part:** past the shift point the ribbon leans 45% to white on the limiter; against the wing round it, 3.4:1 (yes); the fully lit band alone stays 1.9:1 against its own halo.
- H2 with V5 (the strip shows higher stages for 3 frames after an upshift): confirmed; the cause is the shared `ShiftLights` release. **Not fixed here:** a shared-code request to the coordinator. V5 stays no (it cannot be asked again).
- H4 (wing tips and ring 15 reach ±700, past the scrim core's ±640): confirmed. **Not fixed:** the envelope is board v5's; reported.
- H5 with V6 and DGM2 (labels under 4.5:1 in the blur gate): confirmed. **Not fixed:** bounded by the 0.2 static cap; V6 is now no, reported.
- H6 (two rpm scales show one value): confirmed. Not changed (board v5's symmetry).
- H7, S11 and Q5 (rail-streak flash areas missing from V22): confirmed in part (16 to 21; area 22 was explained). **Fixed:** the streaks rest in calm and share the tunnel's bloom layer; at 093b005 no rail area flashes. V22 rewritten.
- V12 (product page badges "bad"): confirmed. **Not fixed:** V12 is now no, reported.
- V8 (pods 35 px under 40): confirmed in part (the size is right; whether the shift-symbol rule covers a strip is unsettled). Not changed.
- R1 (dead wwdcnotes link): confirmed. **Fixed.** R2 with DGM10 (1.5 m and "0.8 mm"): confirmed. **Fixed** in RESEARCH and the `MIN_CAP` comment (0.317 mm per px, 0.6 to 0.9 m).
- R3 with TV5 and DGM11 (overlap with AmgMbuxSuperscreen; TJS's words from the AMG board credited to this dash): confirmed in part. TJX answered the overlap on 30 Nov: "Keep both tunnels" (this dash keeps its back-to-front rev tunnel framing the glass window; AmgMbuxSuperscreen keeps its sky-and-road tunnel). **Fixed:** RESEARCH credits those words to the AMG board and quotes TJX; the sibling note names AmgMbuxSuperscreen.
- R4 (no five-golden notes; no Drive `SOURCES.md`): confirmed. **Not fixed:** AHP1 stays no, reported.
- R6, R7, R8, R10, R12 (thickness texts, "thicker" marked cited, stale rows, the speed-above-gear swap, the Porsche years): confirmed, with the checker's additions. **Fixed** in RESEARCH and the zone table (puck dome 16, blade 1040 over a 560 pane, every core named, blade 44 px, bead 32 px, superseded rows marked, a departures row for the swap, both Porsche sources).
- R9 (V14 cites tests; V16's sheet predates the final render): confirmed. **Fixed in part:** the re-check gives measured values; V16 states the sheet's time.
- T3 with 32 and KPR4 (the cabin plate is a token; the family studio dominates): confirmed. **Not fixed:** a new plate is a cloud job under TJX's fixed budget; reported.
- T4 with KPR8, KPR9 (the SDXL master has an invented emblem and gauges): confirmed in part (the negative has "text" and "logo", not gauges or emblem). **Not fixed:** reported for the next recipe change.
- T5 and S10 (the plate's cache key is partial and can be empty): confirmed. **Not fixed:** reported (code review finding 5).
- T6 (plate row in the runtime table): confirmed. **Not fixed:** the shared ledger is the coordinator's after a `MERGED`; reported.
- T7 (bevel stipple with green pixels): confirmed; the kit's glass sampling, reported to the coordinator. T10: confirmed, no fix asked.
- S1 and Q1 with 13 and V26 (stale scaffold goldens): confirmed. **Fixed:** goldens written on WSL lavapipe and checked twice ("Goldens").
- S2, Q3 and Q13 with 6 (bench before the final code; wrong time; reports not in git): confirmed in part. **Fixed:** benched again at 093b005 with the times ("Live bench"); the reports stay in the gitignored `mockups/`, their numbers are copied here.
- S3 with KPR7 (copied helpers): confirmed. **Not fixed:** under "Requests for shared code".
- S4 (three bloom layers): confirmed. **Fixed in part:** the streaks moved into the tunnel's layer; the gear's limiter bloom stays its own (it sits inside the pane's clip).
- S5 (tests weaker than their names): confirmed in part. **Fixed:** the envelope test shears the pane, blade and puck to their limits. The km/h test is stricter than `label_cap` today, and the recipe test stays as it is (reported).
- S6 (numeral step per draw): confirmed, no allocation. Not changed.
- S8 (streaks and cloud drift ignore calm): confirmed. **Fixed.**
- S9 (ring clamp 0.5 px): confirmed in part. **Fixed:** 1 px.
- KPR8 doubt (notch at `cabin_env.png` 790,2040): not confirmed (the family studio has the same notch at the octahedral fold).
- Q2 (the goldens rule against CLUSTER_PROMPT line 133 and DGM13): confirmed. TJX settled it: "Cloud lavapipe only" (29 Nov), then "WSL lavapipe here" and "Yes, restart it" (30 Nov), and "Merge PR #76 now" (relayed by the coordinator); `docs/goldens.md` is the recipe. The prompt line is the coordinator's to update.
- Q4 with OOP9 (no parked GPU number): confirmed. **Not fixed:** no tool here times the GPU of the host's idle-dimmed frame (the live bench times the CPU; `preview-export` has no dimmed state). The parked bench's CPU numbers are under "Live bench"; OOP9 answers no, reported.
- Q6, Q11, Q12 (stale e794797; "Draft in progress"; empty Exit criteria; answers that are not one word): confirmed. **Fixed.**
- Q7 (V25 used another dash's scaffold): confirmed. **Fixed:** V25 uses this dash's own.
- Q8 with 34 (cloud spend not recorded): confirmed. **Fixed:** line 34 answers no, reported.
- Q9 (behind main): confirmed. **Fixed:** main merged before the gate.
- Q10 (no resume test): confirmed. **Fixed:** `a_hidden_gap_resumes_and_a_slow_frame_does_not`.

## Car-aware revs adoption (2026-12-15)

Branch `claude/revs-adopt-11` (the coordinator, relaying TJX's order: the shipped dashes adopt car-aware revs, merged at 8cf4f0a3). The dash's marks now follow `Signals::shift_rpm`, `limiter_rpm`, `on_limiter`, `top_gear` and `no_shift_cue` (the rev-limiter spec, `D:\FH6\orchestrators\rev-limiter-audit\REV-LIMITER-SPEC.md`); the form is unchanged (the golden rule: no device the reference lacks).

- The blade strip: steady in the dash's own shift colour from `sig.shift_rpm` (120 rpm release), the strobe only on `sig.on_limiter` (its clock starts at the limiter), no shift light under `no_shift_cue`. The rev scale, its span and the numerals run to `limiter_rpm` (`EngineMaxRpm` when none is known); the limiter cue and the hero gear's pulse key on the limiter itself.
- Form unchanged. Goldens: none rewritten (lavapipe check passes; the changes are at noise level).
- Shared code in the same pass (commit 374b7f35 and the fmt pass after it): a learned or limiter-only shift point is capped at `0.985 x limiter - 120 rpm` (`fh6_kit::auto_shift_cap`), so a steady shift state always comes before the limiter state; a profile or OSD Manual shift point keeps the driver's number (0.985 clamp only), and the 0.97 fallback is unchanged. `ShiftLights::update_split` shows no stage and no shift lamp under `Signals::no_shift_cue` (RL17) but still strobes on the limiter; `LimiterCue` is not gated by it (the limiter still shows).
- Owed, not done in this pass: the Penpot before/after board (step 2 of the Project Lead's order) and Lead · Design's R0 on the adopted dash; the six-lead review panel did not run on this change. PorscheAnalog's adoption belongs to its rework branch `claude/rework-porsche_analog`.
- The telemetry matrix row is unchanged: the gate probes packet inputs, and the dash reads the same ones (`limiter_rpm`, `shift_rpm` and `on_limiter` come from `max_rpm`, `rpm`, the car's profile and what was learned); `dash_gates` is green.

## Limiter style (2026-12-22)

Branch `claude/limiter-style` (Project Lead's ruling of 2026-12-22 06:35 UTC). The blade's 15 pods take the driver's limiter style (`FrameInput::limiter_style`) instead of `reduced_flash`: Strobe (the default, 10 Hz), Breath (the old reduced flash, 2 Hz) or Steady (lit at full level through the whole limiter hold). The gear's 2 Hz limiter pulse is off in Steady. Strobe and Breath take the same path as before, so the goldens are not meant to change. New test: `the_steady_limiter_style_has_no_dark_frame_over_a_limiter_hold`. **Steady is unfinished:** it can only be reached by editing `config.json` (the OSD offers Strobe and Breath), and in Steady the pods look the same at the shift point and on the limiter; the difference is mostly colour in the tunnel and the ribbons. The Project Lead split the work on 2026-12-22 (07:14 UTC): this part is the setting only; the limiter's new look comes in part 2, with its board, Lead · Design's R0 and this dash's change panel. This part goes without an R0 only if every held limiter frame in Strobe and Breath equals `main`'s.

## Limiter look (2026-12-22)

Branch `claude/limiter-look-strip` (PR 231), by the coordinator. Until now the shift and the limiter looked the same, and Lead · Design's R0 of the car-aware revs asked for a picture of its own for each. What changed in the code is the last entry of `HISTORY.md`.

- **Shift:** all 15 pods in the paler shift lamp, steady. **Limiter:** 14 pods, the tunnel's lines, the light round the gear and the rev bars turn red on the same frame and hold, and the wings' edges come up in the same red within a quarter of a second; in the pod over the gear a white core flashes, as the driver chose: strobe, breath or steady. The gear stands still.
- **What flashes:** the one white core, 39 x 28 px, light included. Lit against dark it reads 12.1:1 at the glance gate, and 4.0:1 against the red beside it. The red is 0.60 of the alarm red and reads 3.3:1 on its ground at the glance.
- **Flash audit, 192 frames at 60 Hz:** 3,021 px change often on the held limiter, against 26,168 before: the white core, and the streaks that run along the tunnel's rails at the car's speed, as before. Breath and Steady leave the streaks out, and there nothing changes at all. In bounces of 3, 5 and 8% it is 3,576, 3,946 and 4,283 px, against 26,771, 27,156 and 27,601; the ends of the two rev bars move with the revs, and they are red now. The fall from the limiter keeps its old no (4,174 px, before 3,947).
- **Light of the whole frame:** rest 52.9k, build-up 75.8k, shift 78.5k, limiter 42.5k lit and 42.0k dark. The shift is the brightest (before: 73.5k, darker than the build-up).
- **Glance gate:** gear 11.5:1 at the shift and 15.3:1 on the limiter, speed 7.2:1 and 7.9:1. The two rev bars in the pods read 5.6:1 and 5.9:1 at the shift and 3.0 to 3.3:1 on the limiter (3:1 is needed), each as one red bar without a seam at the shift point.
- **GPU at 3840x2160**, release build, whole card, highest of three runs (on `ad94828e`; the fixes after it change only colours here): idle 0.307, cruise 0.430, redline 0.477, drift 0.437, held shift 0.455, held limiter 0.477 ms; 60-frame sequence p50 0.437, p99 0.480 ms. Limit 0.5 ms.
- **R0:** the drawing passed on 2026-12-22 at 14:24 UTC, with five terms for the code, all met here. They are in `D:\FH6\orchestrators\reviewers\limiter-style\board\strip_review_lead-design\FINDINGS.md`.
- **Frames:** the final code in `D:\FH6\archive\limiter-look\_strips_b\VisionSpatialGlass\` (stills, `revs_motion`), audits beside it in `_audit\`; the reviewed ones, with `_breath`, `_steady` and `_frames.png` as one sheet, in `D:\FH6\archive\limiter-look\VisionSpatialGlass\`.
- **Goldens:** drawn again on lavapipe from `2649660e`, with Lead · Design's yes (22 December 2026, 22:55 UTC): `VisionSpatialGlass_03_redline_strobe`, the other pictures unchanged.

## Change panel: limiter look

Change panel for PR 231 (limiter look) on ad94828e, 2026-12-22: three seats once for all five strips (hmi-design-director, hmi-ux-lead, rust-systems-lead), no separate checker (the Project Lead's rule for a change); orch-motorsport opened the evidence of each finding. A blind reader named 25 mixed pictures: every state of this dash named right. Answers and findings: `D:\FH6\orchestrators\reviewers\limiter-style\panel\strips\ANSWER.md`.

- **Fixed before the merge:** the red is 0.60 of the alarm red instead of 0.45 (row 7); in the top gear no stage light comes on for two frames after the limiter (row 2), and the tunnel, the rev bars and their numerals no longer say shift (row 3); the test asks every pod in every phase (row 5); `RESEARCH.md` and this page tell the new look (row 6). Commit 1e5158a1.
- **Lead · Design on the three questions** (22:55 UTC): yes to a share of the red for each dash; yes to the Valkyrie's lamps in the family's colours on every car; the Valkyrie's weaker build-up and the steady sign at the gear come first on its next board.
- **Reported, for the next board:** rows 15 and 17, now in `TASK.md`.
