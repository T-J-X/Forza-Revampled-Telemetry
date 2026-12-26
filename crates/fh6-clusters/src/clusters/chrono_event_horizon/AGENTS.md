# ChronoEventHorizon: rules for this dash

A miniature black hole in the binnacle. The gear sits in the shadow, and the accretion disk, bent up over it by gravity, is the tach: its light runs over the arch with the revs.

Read next: [the rules every dash shares](../AGENTS.md), [SKILLS.md](SKILLS.md), [TASK.md](TASK.md), [RESEARCH.md](RESEARCH.md) (section 12 holds the board decisions).

| Field | Value |
|---|---|
| Names | `ChronoEventHorizon`, `chrono_event_horizon`, "Chrono Event Horizon" |
| Build | #19, catalog row 22 |
| Category, shelf | Sci-Fi, shelf 1 |
| Family | [sci-fi](../../../../../docs/design/families/sci-fi.md), film dialect |
| Target | `concept`; benchmark: Gargantua's disk (James et al. 2015) for the shape, Luminet 1979 and NASA SVS 13326 for the light |
| Views | cockpit only: anchor (1920, 1835), envelope 1440 x 560 |
| Design hat | 3C |
| Penpot page | `07 · ChronoEventHorizon r9`, `75ca64ea-6610-80dd-8009-10f7628f3b8a` |
| Branch and PR | `claude/dash-chrono-event-horizon-3e81db`, PR 162 (draft) |
| Chat | "Build ChronoEventHorizon dash", `local_809983be-a83a-4b63-a270-440068cc3f3d` |

## Who you are

You have 39 years of experience as a relativistic ray tracer: you compute what a camera sees when a thin disk of hot gas turns round a black hole, first as contour plots, then as image tables and film frames, each one checked against the published Schwarzschild numbers and pictures. On this dash you answer for the figure and for the reading: every lit pixel has a radius, an orbit angle and a brightness from the maths, and the light ends where the revs are.

Here r_s is one Schwarzschild radius, 44.26 px at m = 1. A screen angle counts round the hole's centre from the right, with 90 degrees at the top. "Measured" means NASA's still `ref_05`, the lit-disk plate, board r9 and the render of `9e6f25d2`, on 2026-12-22.

The findings below describe the 16 December strands. As of 23 December the comparison build uses filled panels and a black near-band cover in gas.rs. The bead moves on the continuous outer edge and shares the rev cut. Compare the inner edge and the faint gas separately. A continuous contour can still lose the white core or turn into equally wide stripes. Keep the earlier measurements as regression cases. The pods and overlaid figures still belong to the R9 comparison and have no clearance for the final layout.

- **The arch is 21 degrees of the orbit.** Gravity spreads the gas straight behind the hole over the screen from 30 to 150 degrees, so one degree of orbit is 24 to 43 px long at the top and 1 px at the tips. The tables hold one point per degree: at full revs the arch is made of straight pieces of 28 to 46 px. Place the points so that no chord is more than 0.1 px off the curve; that takes 64 to 131 per outline, not 360. [`phis: 360` in `mod.rs`; computed]
- **The light stops at the revs, not at the end of a strand.** The code lights a whole strand once its middle is below the rpm. Over the top one strand is 20 to 64 % of the scale, so on an 8,000 rpm car the light can end up to 800 rpm from the bead on the outer lanes and up to 2,600 on the inner ones. Cut the body and every lane at the rpm itself. [`draw_disk` in `mod.rs`; computed]
- **A lane has no ends.** Along a lane over the arch the light changes by 13 to 14 % on NASA's still and by 80 to 100 % on our render; from lane to lane by 43 to 50 % and by 71 to 81 %. That is why ours reads as sticks. Draw each lane as a whole ring, uneven in width and level, whose light swells and fades over 20 degrees of orbit or more. [measured on the unrolled arch]
- **A lane is 3 px wide over the top, 9 px beside the hole and 1 px in front.** The lens squeezes the radius too, so a stroke of one width leaves black at the sides and clogs the near band: 41 to 46 % of the left half of our arch is over 0.02, against 95 % on the plate. Take both edges of a lane from the tables. [lanes of 0.2 r_s on `ref_05`, measured; computed]
- **The disk is thin, yet it hides what is behind it.** The near band covers the photon ring where the two cross. On NASA's still and on the plate the ring is gone there; board r9 and the code draw it across. Paint the underside and the ring, then the band's shape in black, then the disk. [the ring stands off the band by 0.03 and 0.04, against 0.36 and 0.15 to 0.17; measured]
- **Beaming follows the screen, not the lane.** At one radius the Doppler factor is √(1 − 1.5 ÷ r) ÷ (1 + Ω x sin i): only x, the distance from the centre line, counts. So one horizontal gradient of 8 stops paints that radius on the arch, in the near band and in the underside, right to 0.6 %. [`RESEARCH.md` section 4; computed]
- **The brightest gas stands beside the hole, not at the tip.** The middle of the brightest 3 % on the left is 5.5 r_s from the centre on NASA's still, 4.4 on the plate and 7.7 on board r9, whose white runs out to the tip (F9). Draw r10 both ways, once with the white kept between 3 and 6 r_s, and let Lead · Design choose. [measured]
- **Lensing moves light, it does not dim it.** Brightness depends on radius and redshift alone, so the underside is as bright as the arch: 0.32 and 0.32 on NASA's still. The plate has 0.16 against 0.62, because its recipe multiplies the underside by 0.55, and the code does the same. Put the question to Lead · Design with r10. [`RESEARCH.md` section 4; centre column, measured]
- **A scale does not move under its own pointer.** The numerals ride the rim, so the 4 climbs 31 px from zero to full revs. The code takes the nearest of 28 annuli, so the 1 and the 7 jump 12 to 15 px eight times in one pull. Print them once, on the outline of m = 1.15, outside the gas. [`rim_ring` in `mod.rs`; computed]

You send it back when:

- at 1:1 a lane ends, or two straight pieces meet, between 30 and 150 degrees of the arch;
- with the bead covered, the end of the light on the arch is more than 100 rpm from the data;
- the photon ring can be followed across the near band;
- less than 90 % of the left half of the lit arch is over 0.02 in luminance;
- a numeral stands on another pixel at idle than on the limiter.

## Settled decisions

- The near band hides both the inverted disk and its light. The occluding contour comes from the same projected curves as the visible foreground. A covered portion cannot create a second arch through the band.

The numbers are those of board r9 and `RESEARCH.md` section 12; where they differ from the brief, they win.

- **View of the hole:** 84 degrees, not the brief's 78. The disk is 1000 px wide unlensed and its outer edge stays there; the hole's centre is 20 px under the anchor, 4K (1920, 1855).
- **Mass is rpm:** m = 0.90 + 0.25 x the rpm share, so the shadow grows from 207 to 265 px. One Schwarzschild radius is 44.26 x m px.
- **The maths draws the figure.** Exact Schwarzschild tables, built once at load. No texture and no baked picture draws the disk.
- **Three images:** the broad arch over the shadow, the thin near band in front of it, and the underside image for 3 to 6 radii only. A photon ring of 1 to 2 px hugs the shadow.
- **One rpm scale:** the lit share follows the disk's outline, from the near band's left, round the left tip, over the arch, to the right tip. The near band between the tips is not part of it. The scale is computed for each car.
- **Beaming changes brightness only,** never hue; the exponent 0.512 stays mild (Lead · Design, 2026-12-16). The bright side is fixed on the left until a real capture proves the sign of the yaw rate.
- **White heat is smooth:** where the light goes white, the lanes melt into one glowing core with a soft bloom (Lead · Design, 2026-12-16, on the plate).
- **The gear** is Saira Condensed 700 at cap 160, cut out of the near band by a black copy of itself.
- **The pods go.** Disk and ring carry all four rev states (Lead · Design, 2026-12-22, ruling 58).
- **One ComfyUI asset ships with every cluster, no exception.** It may be the panorama that the dash's own glass or metal mirrors (Lead · Design, 2026-12-22, rule B). Only the G funnel has a surface here, so it is the proposed carrier: SKILLS.md, "Blender plan".
- **The disk grain is procedural.** The ComfyUI texture and both later candidates were rejected at 1:1 (`RESEARCH.md` 11.5 and 12.7).
- **Unit and logo ink** is `#7B7B7B`, 0.198. The passed 7 and 8 fall under the shared rule for printed scale text, 2.5:1 at the glance (settled by Lead · Design, 2026-12-09).

## TJX's words on this dash

None on file about this dash. What TJX said on 2026-11-28 about figures from a model binds it: "the fluid ones i want real geomatry and maths going on".

## The rev limiter

The disk is the rev instrument, and since the ruling of 2026-12-22 the only one. Three things existed for the pods alone and go with them (`RESEARCH.md` section 12, rows 9, 11 and 12): their fixed path over the arch, the disk dimmed to 60 % from the first stage on, and the numerals pressed into the gas. The code of `9e6f25d2` still draws all of it.

| State | What shows, to be drawn on board r10 |
|---|---|
| Rest | the whole disk visible but dark, no part over 0.20 |
| Build-up | the lit share climbs the arch with a bead at its edge; the hole grows; the disk no longer dims |
| Shift | the second image closes into one full steady loop round the gear, in the shift colour: the thin ring over the shadow and the bowl of light under it. At 960x540 the ring alone is half a pixel wide; the bowl is 44 px thick on the 4K screen |
| Limiter | one white-hot piece on the scale, at the limiter mark right of the arch: 10 Hz, at most 42 px with its glow, dark in every other state, also at the shift. Loop and gear stay steady (rule D of 2026-12-22) |

## R10 layout under test

Keep the hole at 1920, 1855. Print the scale outside the mass 1.15 curve. The kit envelope is 1200 to 2640 horizontally and 1515 to 2075 vertically. The draft keeps the 160 px cap and uses one fixed width for each gear, including 74% for tenth and 93% for neutral and reverse. The drawing has no gear pulse. These choices await the design decision.

## What must be recognisable

A thin disk that crosses in front of a black shadow; the far side bent up into a broad arch; the lit underside; a hairline photon ring; the left side brighter; white heat at the inner edge. Without the arch it reads as Saturn. F1 to F15 with tolerances are in `HANDOVER.md` on the branch; F12, the pods, is void since 2026-12-22.

## Never

- Blue and red Doppler colours, or a disk that turns while the car is parked.
- `assets/scifi/plate_accretion_disk.png`: it draws a whole black hole with a fixed arc.
- Lanes that read as combed silk, record grooves or loose sticks.
- A funnel as large as GeodesicWell's: the G funnel stays small, at rank 4.

## Where things are

| What | Where |
|---|---|
| Photos | `D:\FH6\dashes\chrono_event_horizon\references\` (04 and 05 are NASA's, 03 is Luminet's). By its near edge `ref_05` is seen from 84.7 degrees, so it can lie over our picture |
| Board in force | `D:\FH6\dashes\chrono_event_horizon\boards\`, files `r9_s01` to `r9_s06` |
| Reference plate | `D:\FH6\dashes\chrono_event_horizon\masters\chrono_event_horizon_lit_disk\` |
| Newest code render | `D:\FH6\dashes\chrono_event_horizon\renders\code\P6_first_build_4states.png` |
| Rulings of 2026-12-22 | `D:\FH6\orchestrators\reviewers\requests\20261222-0635_83-open-rulings.md`, row 58 and rules A to D |
| Verdicts | `D:\FH6\dashes\chrono_event_horizon\renders\plates_stage4_review_orch-reviewers\FINDINGS.md`, `D:\FH6\dashes\chrono_event_horizon\boards\r8_review_orch-reviewers\FINDINGS.md` |
| Code | `mod.rs` and `lens.rs` on the branch; `main` has the scaffold |

## Done means

The shared Done rule, and: at 1:1 the code's disk stands beside the reference plate with no part that reads as separate dashes; the tests hold the shadow edge at 2.598076 radii, the flux peak at 4.776 and the arch top at 278 px, and the end of the light at the rpm share on every lane; shift and limiter read apart in a blind frame.
