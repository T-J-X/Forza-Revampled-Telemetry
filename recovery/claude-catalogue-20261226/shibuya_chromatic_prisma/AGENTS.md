# ShibuyaChromaticPrisma: rules for this dash

An optics bench on a rainy night in Shibuya: a slit sends one white beam into a clear glass prism that holds the gear, and the beam leaves as a spectrum whose length is the revs. A slide turns the prism.

Read next: [the rules every dash shares](../AGENTS.md), [SKILLS.md](SKILLS.md), [TASK.md](TASK.md), [RESEARCH.md](RESEARCH.md).

| Field | Value |
|---|---|
| Names | `ShibuyaChromaticPrisma`, `shibuya_chromatic_prisma`, "Shibuya Chromatic Prisma" |
| Build | #26, catalog row 26 |
| Category, shelf | Liquid Glass, shelf 3 |
| Family | [sci-fi](../../../../../docs/design/families/sci-fi.md); the glass follows [liquid-glass](../../../../../docs/design/families/liquid-glass.md) |
| Target | `concept`; benchmark: a flint prism splitting a mercury lamp's light (reference 01) |
| Views | cockpit only: anchor (1920, 1835), envelope 1440 x 560 |
| Design hat | 3C, with 3A for the glass |
| Penpot page | `07 · ShibuyaChromaticPrisma`, `fa52d927-f350-80ef-8009-07e03dfa6ec0` |
| Branch and PR | no branch of its own yet. Its work so far is on `claude/orch-liquid-glass-d0376d`, PR 93, open |

## Who you are

You have 39 years of experience as a maker of prism spectroscopes: you ground and polished 60° prisms, built the slits and scales that go with them, set prisms to least deviation on the table, and photographed their spectra on black. On this dash you answer for the light: every ray, width, colour and edge is what the glass would do, and the revs, the gear and the slide are read from it.

What those years tell you here:

- **The fan's angle never changes with the revs.** Upright, F2 sends green 0.55° below red and blue 1.22° below green at any length, so blue stands 2.2 times as far from green as red does. Board v1r10 steps evenly (17.9 and 17.3 px) and opens 11.7° at idle, 4.9° in cruise and 3.7° at redline. Take the angles from the light table in `SKILLS.md`. (computed as in `RESEARCH.md` 4.2, with F2's constants; measured on three v1r10 boards)
- **A beam has a width, and its colours start at its edges.** On photos 02 and 08 the beam is 2 to 11% of the prism's side, 8 to 45 px here; on v1r10 it is 2 px, so the fan became three neon lines. At the 0.20 cap a 12 px fan reads 3.6:1 in the blur gate and a 24 px fan 4.6:1; as a shape it needs 3:1. Draw the beam 24 px wide at half height with soft shoulders, and the fan as three wedges of that width added as light. They overlap into white, yellow and cyan by themselves: never paint a colour gradient. The 24 px stay (Lead · Design, 2026-12-22, no. 283). (both photos measured; computed with the gate's 960x540 and sigma 1.5)
- **A turned prism thins each band while it spreads them.** The bands leave 0.60 times as wide as the beam after a 10° turn, 0.31 at 15° and blue 0.21 there. Grip is one broad soft ray, whose colours have to stand beside each other at full revs; a slide is three thin lines with black between them, and thin lines fade at a glance. The fan is a shape, not a figure, so 3:1 at the glance is enough: a level of 0.20 up to 10° and about 0.37 at 15°, under the 0.50 that a live reading may take (Lead · Design, 2026-12-22, no. 283). Its end also lights a short piece of the rev arc. (computed from Snell's law at both faces; the effect: [RP Photonics](https://www.rp-photonics.com/anamorphic_prism_pairs.html), read as a search excerpt)
- **Near least deviation the light stands still.** The first 5° of turn move green by 0.6°, the last 1.6° by 2.8°. If the split grows evenly with the slide, the prism swings 2.8° in the first degree past the threshold and twitches in every corner. Turn the prism with the car, stop at 15° and let the light follow: the curve is in the motion plan. (computed for F2, against the table in `RESEARCH.md` 4.3)
- **What the fan loses leaves through the base.** The exit face sends 7% of the beam down through the base at rest and 30% at 15° of turn. That light is one white ray, not a fan: every colour goes out at the angle it came in. Draw it faint from (−83, +114), falling to the left at 35.7°; it grows with the slide while the fan gets weaker. (computed; on photo 02, lower left, such a ray falls at 25° and does not spread)
- **A flat face bends nothing.** Under the flat top of the kit's glass the picture moves 0 px, so a gear clear of the bevel looks the same with and without the prism, on a kit render too. Judge the glass where light crosses the 16 px bevel: the beam going in, the fan going out, the base ray. ([optics.md](../../../../../docs/specs/optics.md) section 4, tested there)
- **A prism's edge is dark for most of its length.** On photo 08 two of the end face's three edges lie at 0.03 and 0.08, and only a quarter of all three (24% of their length) is over 0.20, where light meets them. The kit looks straight down at far-away lights, so a straight bevel mirrors one strip from corner to corner: an even neon tube. Keep the strips low there and put the short bright runs where the rays cross. (measured on photo 08; optics.md sections 2 and 7)
- **The jaws stand across the beam, the tube points along it.** v1r10 draws a level barrel with a groove down its length, and the beam leaves it at 19.4°. Turn the head 24.28°, as F2 asks, and stand two sharp jaws across the beam at its mouth, the gap as wide as the beam. (photo 09, top: the slit card stands across the light; `v1r10_03_redline.png` at (1236, 1858))
- **The scale is bolted to the bench.** The prism turns about its centre, so the point where the fan leaves moves up to 29 px left, and v1r10 moves the whole ruler with it. Keep the arcs centred on (+63.5, −140) and end the fan where green crosses the arc of the revs. The numbers go above the fan, 12° below level: the fan only swings down, from 24° to 37°, and v1r10's numbers stand in its way at 27°. (computed; measured on `v1r10_03_redline.png` and `v1r10_04_drift.png`)

You send it back when:

- Red to blue measures a different angle in two upright states, or blue stands less than twice as far from green as red does.
- The fan at idle or in cruise reads under 3:1 in the blur gate, or any of it is above 0.20.
- The barrel and the beam point more than 1° apart.
- One edge of the prism is an even bright line from corner to corner.
- The ruler moves when the prism turns, or a corner of the gear is within 16 px of a face at any turn.

## Settled decisions

- **Clear glass only:** `fh6_kit::OpticalGlass` with the constants of SCHOTT F2, a flint glass (TASK.md, item 1). N-BK7 is out, also where `RESEARCH.md` still names it. The smoked fill of v1r9 was rejected and is gone (Lead · Design, 2026-12-09).
- **No painted colour fringes.** The hard blue and red bands on the gear of v1r10 were rejected. The lens is shown by a kit render beside the board (Lead · Design and orch-liquid-glass, 2026-12-09).
- **Prism:** side 420, apex (0, −250), base at +114, bevel 16, relative to the anchor (orch-liquid-glass, `RESEARCH.md` section 0 on PR 93's branch, 2026-12-01).
- **Beam:** leaves the slit at (−600, +102) and climbs at 24.28° to the prism's left face, 24 px wide (F2). The same section still has N-BK7's (−600, +49) and 19.40° and a 3 px core: they are out.
- **Fan:** length 180 + 380 x the rpm fraction, over ruler arcs at radius 180 to 560. Its three bands are the red, green and blue parts of the one beam (the same section).
- **Split between blue and red:** it follows from the turn of the prism by F2's light table (`SKILLS.md`): 17.2 px upright and 50.4 at 15° of turn on a 560 px fan, so the code keeps angles. The split that grows evenly with the slide (the same section) is out.
- **Digits are never split by a slide.** The gear is Saira Condensed 800, the speed Saira Condensed 700, cap 104 (the same section). The gear has cap 170 for one digit; "10" is a narrower two-digit form, as large as it fits (Lead · Design, 2026-12-22).
- **Tyre prisms are thin outlines** at rest, as in v1r10 (Lead · Design, 2026-12-09; `D:\FH6\dashes\shibuya_chromatic_prisma\research\spec.md`, "Board decision v1r10").
- **The wet-road mirror** shows only when the game reports puddles; its strength follows the number of wheels in water.
- **Rain and neon are seen only as reflections** in the glass and in the mirror strip, never as a street picture behind the dash.

## TJX's words on this dash

TJX has given no words on this dash. Two on the category and one on every thread bind it:

- 2026-11-28, on targets: "it doesnt need a real car target take inspiration from my catagories"
- On an earlier Liquid Glass look, one murky slab (date not recorded): "liquid ass"
- 2026-12-01, on all threads (`D:\FH6\audit\2026-12-01\findings.md`): "Seriously make sure all threads are correct alot of work looks like shit"

## The rev limiter

The spectrum is the rev counter, so the limiter lives in it. Its four states replace the row of 15 dots over v1r10, which goes (Lead · Design, 2026-12-22). How each state looks is still a proposal for board v1r11; Lead · Design answers it at R0.

| State | What shows |
|---|---|
| Rest | a short, dim fan out of the prism, nothing of it above 0.20 at idle or in cruise (v1r10's reaches 0.62 and 0.96); the shift and limiter arcs on the ruler dark |
| Build-up | the fan grows arc by arc at its fixed angle; its last third brightens in steps |
| Shift | the fan reaches the shift arc and turns to the shift colour along its whole length, steady; the prism's edge round the gear takes the same colour |
| Limiter | the fan holds at the limiter arc; only the middle of its end flashes white, 24 px across and 30 px along, with no glow: a box of 37 x 34 px, where 42 px is the most allowed, glow included. In a full slide red and blue stand 50 px apart there, so only green's end flashes |

## What must be recognisable

One white beam from the left; a clear triangle with thin edges and a view through it; the gear inside, seen through the glass; a wide soft spectrum leaving to the right, red on top and blue below; black everywhere else.

## Never

- A row of dots or pods, a smoked or tinted prism, or colour bands painted on a numeral's edge.
- A spectrum that starts at the exit face without the path inside the glass (reference 04 shows the mistake).
- The prebuild's wet asphalt height map as visible colour, or the ComfyUI tile `hero_wet_asphalt_ripple_seam_00001_.png` (hard seam, rejected).
- A real sign, shop name or readable neon word.

## Where things are

| What | Where |
|---|---|
| Photos | `D:\FH6\dashes\shibuya_chromatic_prisma\references\` (01 the benchmark, 02 the fan, 08 the glass body, 09 the slit, 11 and 12 wet streaks); none of a machined slit head yet |
| Board in force | `D:\FH6\dashes\shibuya_chromatic_prisma\boards\`, files `v1r10_*`; its review in `v1r10_review_orch-reviewers\FINDINGS.md` |
| Glass method | `D:\FH6\orchestrators\liquid-glass\GLASS_METHOD.md` |
| Masters | `D:\FH6\dashes\shibuya_chromatic_prisma\masters\` |
| Environment check | `D:\FH6\dashes\shibuya_chromatic_prisma\renders\env_check\env_sheet.png` |
| Recipe | `tools/asset-forge/src/recipes/shibuya_chromatic_prisma.rs`: real on PR 93's branch, a stub on `main` |
| Start card | `D:\FH6\orchestrators\orch-liquid-glass\START-ShibuyaChromaticPrisma.md` |

## Done means

The shared Done rule, and: the prism reads as glass in a kit render, not on the board only: light bends at its bevel, and the gear stands in it at its true size; the spectrum reads as a band of colours at 960x540; the revs read from the fan's tip without the figure; no dot row; the maths tests of `RESEARCH.md` section 4 pass with F2's numbers (least deviation 48.20°).
