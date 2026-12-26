# CarplayIsland: handover

Dash chat "Build CarplayIsland dash", branch `claude/dash-carplay_island`, draft PR #144. Board R7 (Penpot page `07 · CarplayIsland`; PNGs and SVGs in `D:\FH6\dashes\carplay_island\boards\R7\`), the Blender sapphire preview `boards\R7\blender_preview\R7_blender_sheet.png`, and the studio plate `assets/clusters/carplay_island/studio_env.png`.

## Frozen expectations (direction check, written 2026-12-16 before render r3 was opened)

Renders r1 (`renders\2026-12-16_first\`) and r2 (`renders\2026-12-16_r2\`) were opened while building, before these lines existed. The direction check therefore runs on render r3 (`renders\2026-12-16_r3\`), which no one has opened when these lines are written. Later answers do not edit this section; a changed tolerance is logged below it first, with its reason.

**Rank order** (fh6-hmi-design-rules 3): 1 the gear (cap 160, tach centre) and the island's shift lights; 2 the speed (cap 78, speed dial centre); 3 the two bands (rev and speed) and their head dots; 4 the card (tyre temperatures, G dot, plan-view car), the TRIP / RPM / G readouts; 5 the tick rings, numerals, the glass rims, the logo.

**Feature inventory** (real display: the Aston Martin CarPlay Ultra cluster, RESEARCH.md §1.1, measured from ref 01 in §1.2; board R7 for our own parts). Reference value → tolerance:

| # | Feature | Reference | Tolerance |
|---|---|---|---|
| F1 | Number and layout of dials | two round dials, speed left, revs right, a panel between (R4, R6) | exact |
| F2 | Value drawn as a filled band, no needle (R4) | band, no needle | exact |
| F3 | Centre spacing to dial diameter | ref 01: 2.12 × Ø; board R7: 947 / 446 = 2.12 × Ø (lens) | ±0.10 × Ø |
| F4 | Gap between the dials to dial diameter | ref 01: 1.13 × Ø; board R7: (947 − 446) / 446 = 1.12 | ±0.10 × Ø |
| F5 | Numerals | white, round sans, on a ring inside the band (R4, ref 01) | white or light ink, inside the band |
| F6 | Speed scale | board R7: 0 to 200 labelled every 40 mph, top 220 | exact labels |
| F7 | Rev scale | board R7: 0 to 8 (×1000) on an 8,700 rpm engine, shift zone in the shift colour | exact labels |
| F8 | Centre panel content | a calm card (R7, R12): ours holds the plan-view car, four tyre temperatures, the G dot | content as R7 |
| F9 | Gear in the round gauge's centre (R11) | tach centre | exact |
| F10 | Speed paired with a fuel gauge (R10) | fuel arc under the speed dial | present |
| F11 | Accent colours | palette `liquidGlass`: primary #38BDF8 bands, shift #978DFC past the shift point, caution amber only for hot tyres | ΔE OK within 0.05 of the role |
| F12 | Island (our part, no counterpart on the car) | ten seats over 696 px at y −290, rest pill 200 px, full 800 px; stages light two a side per quarter, all ten at the shift point; one fused bar with a neck to the card on the limiter, steady | seat count exact, span ±8 px |
| F13 | Glass | clear sapphire n 1.768: two lenses r 223, the card, the island; thin rims only, no tint or frost | no tint or frost |
| F14 | Logo zone | (0, 222), 220 × 36, the car's brand | in the zone |

**Key frames** (the 60-frame sequence, `review::sequence_frame`): idle 0 to 9; pull in 3rd 10 to 29; the data reaches the limiter at frame 29 or 30; limiter hold 30 to 41 (this dash's limiter is a steady fused bar, so no strobe phases are expected); upshift to 4th at 42; pull in 4th 45 to 59.

**Blur levels**: the tokens' blur gate (960 × 540, sigma 1.5) and `glance`'s squint view, unchanged between rounds.

**TJX's rejection patterns** to check on named crops: (a) nothing like the real car's display; (b) faint textures on vector shapes, materials that show only at 2×; (c) one slab with blobs stuck on, or a backing panel the real display does not have; (d) flat modern widgets instead of the "2027 future" bar; (e) murky, tinted or frosted glass.

## Changed expectations for render r4 (board R8.2, written 2026-12-22 15:10 UTC, before r4 was drawn)

The no-go on r3 changed the look, so these lines of the inventory change with the board. Every other line stays as frozen. Pictures of the new code were opened while building, with small preview plates; r4 is the first `preview-export` with the final plates.

| # | New reference | Tolerance | Why |
|---|---|---|---|
| F2 | a broad ring of light, 132 to 204 px, from the dark at the scale's end through the foot to a one-pixel cut at the value; no needle, no head dot, no glow | edges within 6 px of 0.58 R and 0.95 R; cut at most 2 px | measured on ref 01; r3's 16 px arcs read as "app progress rings" |
| F5 | numerals on the ring: white ahead of the light, black in it, the one at the front split; caps 18.5 (speed) and 23 (revs) | exact | ref 01; the real speed scale is as small, so the family's 22 px label floor does not hold for it. The passed ones stay dark (Lead · Design, 2026-12-22 11:19 UTC) |
| F6 | speed 0 to 220, a numeral every 20 mph, a long tick every 10, a tick every 2 | exact | counted on ref 01 |
| F7 | revs 0 to 9 (x1000) on an 8,700 rpm engine, a long tick every 500, a tick every 100; the zone from the shift point to the limiter in violet | exact | counted on ref 01; the scale ends at the first numeral at or over the car's limiter |
| F8 | the card: the car from above, a temperature and a light under each tyre, the G figure | no G dot, no notices | board R8 |
| F9 | the gear in the tach's centre at cap 124, on one baseline with the speed at cap 80; the driven wheels under it | baselines within 1 px | the real display sets both on one line |
| F10 | the fuel arc inside the speed dial's rim with its value in the foot, or the trip there | present | r3's arc hung outside the dial without a figure |
| F11 | the scales' light white; primary only in the two accent rings and the island's build-up; the family's violet from the shift point on; orange only for hot tyres | as frozen | the real display's light is white, its only colour the thin ring |
| F12 | the island: one bar of light in one capsule, 184 px at rest, 800 px at the shift point; on the limiter the bar at half its level and only the 36 x 14 px centre piece strobes; no neck | width ±8 px | r3's ten seats read as beads and its neck as a coat hanger; Lead · Design on R8 |
| F13 | clear sapphire n 1.768: two crystals of radius 220.6, the card, the island, each with a cut edge (3.5, 4 and 4 px; until 17:50 UTC this line said 3, 15 and 10) | no tint or frost | r3's lenses read as outlines; the wide cuts of the pane and the island read as outlines too (Lead · Design, stage 4, 16:40 UTC), before r4 was drawn |

**Rank order now:** 1 the gear and the island's light; 2 the speed; 3 the two bands of light and their fronts; 4 the card and the figures in the dials' feet; 5 ticks, numerals, metal, glass edges, logo. **Key frames now:** as frozen, but the centre piece strobes at 10 Hz in the limiter hold (frames 30 to 41), lit on its first frame.

## Decisions, departures and gaps

- **Typeface:** Inter Tight for every figure and label, in place of the family's Saira and Titillium. Lead · Design on the running code (2026-12-22 16:40 UTC): "It is what makes the dials read as Apple's. Log it as the departure from the family's Saira and Titillium."
- **The passed numerals stay dark** in the lit ring, as on Apple's display (Lead · Design, 11:19 UTC). They measure 1.2 to 1.6 : 1 by design; the figure in the centre and the one in the foot carry the reading.
- **The ComfyUI asset** is the cabin scene inside the studio picture. The crystals' cut edges mirror it at half its strength, over an even light that keeps the 3.5 px line free of steps. The pane and the island mirror an even light only.
- **The Blender assets** are the two dials' bodies with their light in three positions, the channel's light masks, and the car with its brake lamps.
- **The G figure** is the length of the lateral and longitudinal G together; the fuel arc shows only while the game sends a fuel level between 0 and 0.995, else the foot shows the trip.
- **The rpm figure rests on the limiter** (`Signals::light_rpm`), so it does not flicker while the engine bounces; the scale's light rests with it.
- **The word under the gear** is the car's driven wheels. It reads FWD in the four plain review states, because their telemetry leaves `drivetrain` at 0; the race states send rear drive and read RWD. Changing the plain states would light Valkyrie LMP1's TC lamp, so `review.rs` stays as it is.
- **KIT GAP:** no shared ring scale with a ramp, an ink swap at its front and a hard head; `geom.rs` and `light.rs` hold it here.
- **KIT GAP:** the kit's glass mirrors a room without end and has no lamp near it, so a straight edge shows one level from corner to corner; `edge.rs` gives each place its share. Its cut edges need 4 px: on a narrower one the outermost facet mirrors the black under the glass and shows as dots.
- **KIT GAP:** the shared letter atlas nicks figures built from overlapping contours at large sizes; the gear's 4 is drawn from its own outline (`geom::four`).
- **Shared code this branch changes:** the dash's row in `binnacle.rs`, with `docs/design/SCRIM_FIT.md`; `dash_gates`, which draws both layouts and checks that a dash with a compact layout draws it; the race page in `review.rs`.

## Direction check (render r3, 2026-12-22): no-go on this look

**Decision: no-go. The layout, the data and the island stay; the look goes back to a new Penpot board (R8), then a new direction check.** The cold reviewer did not recognise the display (V13), nothing on the dash reads as a real material (V17, AHP4), light leaves the envelope (V20), and the GPU is over budget on the limiter. Evidence is in `D:\FH6\dashes\carplay_island\renders\2026-12-16_r3\CarplayIsland\review\` (`dc2\` for the second batch).

**Over budget, stated plainly:** at 4K on the RTX 3070 Ti the redline state and the held limiter take 0.536 ms of GPU against the 0.5 ms limit (idle 0.415, cruise 0.432, drift 0.437, held shift 0.452; the 60-frame sequence 0.449 p50, 0.534 p99).

**Order slip:** the Apple reference photos and two film stills were opened before the cold description below was written, so V2 is answered no. r3 differs from r2 only in the car's colour and formatting, and r2 had been seen while building (V1).

**Cold description of `02_mid_cruise_cockpit.png`, its mirror and its luminance view.** Two rings with blue arcs. "118 MPH" in the left ring, a large white "4" in the right. A dark rounded panel between them holds a dark teal car outline seen from above, four blue wheels, a white dot, a thin circle and "G 0.20". A small pill above it has two grey dashes. PORSCHE under the panel; "TRIP 0.0 mi" and "RPM 5,200" at the feet of the rings. The eye goes 4, 118, the arcs, the panel. The arcs glow; the rings and the panel show only hairline edges; the car, the wheels and the figures are flat shapes.

**Cold reviewer** (one run, neutral packet, logo masked). Five-second test: "the large white 4, then the two bright blue arcs with white dots at their ends, then 118 MPH". Which display: "Don't know." Same arrangement as Apple's cluster photos in all six orders. Its findings and what R8 does:

| Finding | R8 |
|---|---|
| The car is "a flat, faceted outline ... a rough placeholder"; its tail runs into the G figure | a rendered car, clear of the readout |
| The arcs are "one flat blue ... app progress rings rather than instruments"; rims and ticks almost vanish; both dials look alike | the real cluster's wide scale band with its ticks, and real edges |
| One- and two-digit speeds sit right of centre; "118" has a gap between its 1s | the figure is centred on its ink |
| The gear is twice the height of the speed and shares no baseline | closer sizes, one baseline (the gear stays the largest, TJX's glance rule) |
| "Nothing turns to a warning colour near the limit"; the rev limit is "one small, dim purple mark" | the zone from the shift point to the limiter is a wide sector of the band |
| The island is not read as shift lights when dark; its end lamps look cut to points | fixed seats of equal shape, all of them faintly visible |
| The neck makes "a T-handle or coat-hanger shape"; the island's top edge has a hump above it | the neck goes |
| The feet arcs "hang just outside the rim, show no value" | they join the dial and carry a labelled value |
| The black "fades softly into a blurred interior with no bezel or housing" | the housing section of RESEARCH.md (black glass, orch-scrim) |
| TRIP reads 0.0 at 118 mph | the review telemetry sends no distance; the race page does |
| No warning lamps, coolant or odometer | the game sends none; not faked |

Blind read (seed 4107): gear 8/8, speed 8/8 within 1 mph, rev zone 8/8, shift lights 7/8 (frame 56 has four of ten lit and was read as "all lit", because the island ends at its last lit lamp).

**Checklist lines marked DC**

| Line | Answer | Evidence |
|---|---|---|
| V1 | yes | the frozen section above predates r3 (r2 had been seen, see "Order slip") |
| V2 | no | the order slip above; the rejection patterns: (a) no, the display was not recognised; (b) no textures at all; (c) clear, separate pieces; (d) **hit**, flat modern widgets; (e) clear, no tint or frost |
| V3 | yes | one packet, one run; findings above |
| V4 | yes | the gear was named first |
| V6 | no | gear 12.7 to 17.2:1, speed 11.4 to 12.6:1, rpm 5.8 to 7.1:1, island 7.1 to 11.9:1 when lit: yes. The G figure reads 4.3:1 in a tight zone on the drift and 5.0:1 in a wider one: too close to 4.5 to pass |
| V10 | no | squint view: the four blue wheels stay the brightest thing in the panel after its figures have gone; the gear and the island fade last, as they should (`dc2\squint.png`) |
| V13 | no | "Don't know." |
| V14 | no | the table below: F5, F8, F10 and F12 |
| V15 | yes | same masses in both orders, the reviewer's words and `ref_vs_render_blur*.png` |
| V16 | no | every zone sits where board R7 puts it except the speed figure, which is right-aligned; and the render does not look richer than the board (`dc2\bvr_cruise.png`) |
| V17 | no | no part's material can be named: the glass shows as three hairlines, broken into dashes at the top of each lens (`dc2\lens_tl_4x.png`), the car as polygons (`dc2\car_3x.png`) |
| V19 | no | clear, untinted, highlights move between cruise and drift, no glass on glass: yes. But nothing lit lies under the bevels, so the glass bends nothing you can see |
| V20 | no | pixels that are not off outside the envelope plus 40 px: idle 0, cruise 2,858, limiter 70,591, drift 25,304 (`dc2\stretch_*.png`): the bloom |
| AHP1 | yes | RESEARCH.md §2 and §10 |
| AHP2 | no | as V13 |
| AHP3 | yes | centre spacing 2.12 × Ø, gap 1.12 × Ø, sweep 261° |
| AHP4 | no | as V17 |
| AHP5 | no | the speed's digit spacing and centring |
| AHP6, AHP7 | NOT ASSESSED | not an AMG MBUX dash, not a Retro dash |
| AHP11 | yes | the layout unit test; no power readout; the logo zone holds the wordmark at 220 × 36 |
| OOP1 | yes | dim parts use `Color::intensity`; cores at 0.92 |
| OOP2 | no | as V20 |
| OOP3 | no | the rim highlights are one pixel wide and alias |
| OOP4 | no | as V19 |
| OOP11 | NOT ASSESSED | the dash has no housing yet |
| DGM1 | no | as V10 |
| DGM2 | no | as V6 |
| DGM8 | yes | shift (ten lamps) and limiter (one bar) differ by shape in every `cvd` panel |
| DGM10 | yes | sapphire n_d 1.768 and the spring maths are cited in RESEARCH.md §4 |
| DGM15 | no | posts of 12-16 were further apart than 30 minutes (`POSTS.md`) |

**Feature inventory, measured on r3**

| # | Render | Matched |
|---|---|---|
| F1, F2 | two round dials, speed left, revs right, panel between; bands, no needle | yes |
| F3, F4 | 947 / 446 = 2.12 × Ø; gap 501 / 446 = 1.12 × Ø | yes |
| F5 | light ink inside the band, but at 0.62 of the ink they almost vanish at the glance | no |
| F6, F7 | 0 to 200 every 40, top 220; 0 to 8, shift zone 8,400 to 8,700 | yes |
| F8 | plan car and G dot; tyre temperatures only where the packet has them (the race page) | no |
| F9 | the gear in the tach's centre | yes |
| F10 | the fuel arc is present but empty in the four states, because the review telemetry sends no fuel | no |
| F11 | bands OKLCH hue 233°, shift 284°, both the roles' own hues; amber for tyres at 100 °C and over | yes |
| F12 | ten seats over 696 px at y −290; the neck lifts a hump in the island's top edge | no |
| F13 | three clear lenses and the island, no tint or frost | yes |
| F14 | the wordmark at 0.174 luminance, inside the zone | yes |

**Other measurements.** `flash --frames 30-41`: worst field and strip height yes; the G digits, the island's rim over the neck and the card's top at the neck's foot flicker at 30 Hz. `static`: "MPH" and "mi" at 0.735, the car at 0.284 (p95) and the rev lens's rim at 0.257 (p95) are over the 0.20 cap. `motion`: no stalls.

**`design:design-critique`, once** (findings only). The gear reads first and the speed second, as intended. The bands compete with the figures because they are one flat saturated colour from end to end. Three type styles meet in one view (condensed gear, wide speed, humanist labels). The panel holds the least important data and takes the centre. The small text sits at three grey levels with no rule behind them. What works: the symmetry, the black, the island's lit states.

## Rev limiter, RL1 to RL22 (draft of 2026-12-22, on the code of `6a2646e3`; walked again on the final build)

"Picture" means that the line waits for render r4 with the final plates. The tests stand in `motion.rs`, `light.rs`, `geom.rs` and `mod.rs`.

| Line | Answer | Evidence |
|---|---|---|
| RL1 main form | yes | the ring of light in the tach is the rev indication, as on Apple's display; the island is the category's own element (the Live Activity over the display) and one bar of light, no row of lamps |
| RL2 one instrument | yes | the island, the ring round the gear and the violet zone all read one `RevCue`; `the_stages_come_in_order_and_release_120_rpm_lower` |
| RL3 light inside its lens | picture | the bar has a core, a softer edge and a glow inside the capsule's glass; the scale's light is spread by the rendered channel. 4x crops with r4 |
| RL4 four pictures | yes | rest short and dim, build-up grows from the middle, shift full and brightest, limiter half as bright with a gap round one white piece |
| RL5 shift is steady | yes | `two_seconds_at_the_shift_point_never_show_the_limiter`; the flash audit of the held shift follows with r4 |
| RL6 the limiter implies the shift | yes | the same stage test at shift points 0.80, 0.97 and 1.00 and at every limiter of RL15 |
| RL7 no limiter from waiting | yes | two seconds between shift and limiter, 240 frames |
| RL8 raw revs | yes | `RevCue::update` reads `Signals::rpm`, `shift_rpm`, `limiter_held` and `limiter_light_on`; the dash has no limiter or shift constant of its own |
| RL9 on the crossing frame | yes | the same tests; `the_limiter_piece_follows_the_drivers_style_and_starts_lit` |
| RL10 release | yes | 120 rpm lower for the build-up and the shift; an upshift ends the limiter's look on its frame (`the_limiter_look_ends_after_the_hold_an_upshift_or_a_lift`) |
| RL11 the shift is brightest | picture | board R8.2 measured: shift 63.9k of light, limiter 59.4k, cruise 44.4k; again on r4 |
| RL12 reads at 960 x 540 | picture | the island goes from 184 to 800 px and a ring closes round the gear |
| RL13 only the limiter strobes | yes | one piece of 36 x 14 px. Drawn by the dash's code at a bounce of 8 % and 8 Hz with the light at rest: in the steady style no pixel changes, in the other two only the piece; again on r4 at 3, 5 and 8 % |
| RL14 reduced flash | yes | the breath style, 2 Hz and 40 %; the shift stays steady; drawn with r4 |
| RL15 the zone on the live car | yes | `the_rev_scale_holds_every_car`, limiters from 4,500 to above 20,000; `renders\2026-12-22_code4\rev_dial_four_cars.png` |
| RL16 marks keep their places | yes | `the_numerals_never_touch`; above 12,000 rpm a numeral every 2,000 |
| RL17 no shift cue | yes | `a_car_without_a_shift_cue_shows_only_its_limiter`: the island stays closed and only its middle speaks; the zone stays as print |
| RL18 static cap | yes, by rulings | the lit scale is the live reading and copies a photographed display: its front stands at 0.75 at every reading (Lead · Design on R8, 2026-12-22) and Face light dims it. Everything else at rest is under 0.20 (`at_rest_no_rev_part_but_the_light_is_bright`) |
| RL19 without colour | picture | shift against limiter: a full bar against a bar with a gap at half its light, and time |
| RL20 the gear takes part | yes | the scale wraps the gear; at the shift point a violet ring closes round it and stays through the limiter; the gear itself holds steady in every limiter style (Lead · Design's general rule D of 2026-12-22 07:40 UTC, orch-apple-vision 20:22 UTC) and no strobe stands beside it (the piece is in the island) |
| RL21 the reference | yes | RESEARCH.md 10.9 and 10.10: on Apple's display the 7, the 8 and the ticks round them are printed in red and nothing asks for a shift; ours is the family's violet, and the island is this dash's own part |
| RL22 the review set | picture | held shift and held limiter come with `preview-export`; the low and the high car with the viewer |
