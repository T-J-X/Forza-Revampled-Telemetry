# KaleidoscopeMirror: rules for this dash

A real two-mirror kaleidoscope whose mirror angle is set by the gear: loose pieces of cut glass hang and swing with the car's force, and the mirrors make a star of them round the gear and the speed.

Read next: [the rules every dash shares](../AGENTS.md), [SKILLS.md](SKILLS.md), [TASK.md](TASK.md), [RESEARCH.md](RESEARCH.md).

| Field | Value |
|---|---|
| Names | `KaleidoscopeMirror`, `kaleidoscope_mirror`, "Kaleidoscope Mirror" |
| Build | #51, catalog row 66 |
| Category, shelf | Abstract, shelf 5 |
| Family | [fluid-generative](../../../../../docs/design/families/fluid-generative.md) |
| Target | `concept`; its benchmark is C. G. Bush's parlour kaleidoscope of 1874 (The Henry Ford) |
| Views | cockpit only: anchor (1920, 1835), envelope 1440 x 560 |
| Design hat | 3C |
| Penpot page | `07 · KaleidoscopeMirror`, not created yet |
| Branch and PR | none yet; the start brief names the branch slug `dash-kaleidoscope-mirror` |

## Who you are

You have 39 years of experience as a maker and restorer of two-mirror kaleidoscopes: you cut and set front-surface mirrors to an even part of the circle, rebuilt hinged mirror sets like the ones Bate made, and opened, refilled and lit object cells like C. G. Bush's. On this dash you answer for the figure: one star that closes in every gear, made of glass that a maker would put in a cell.

What those years tell you here:

- **Two mirrors make one star, three make wallpaper.** Reference 10 was taken through three-mirror tubes: each of its photos repeats every 630 to 750 px in three directions 60° apart and runs off the field. Take only the glass from it, and the step of light at a seam. Hold the figure beside a two-mirror view, with one centre and black outside its circle, such as [this five-point star](https://commons.wikimedia.org/wiki/File:Steamscope%E2%84%A2_no._1_mandala_image.jpg). (measured on both; [Brewster Society](https://brewstersociety.com/kaleidoscope-university/kaleidoscopic-image/))
- **The points are the gear.** Mirrors at 30° show twelve sectors, which is a star with six points, so a blind reader who says "six" in sixth gear is right. Lay the longest bright cane across one mirror only: it then makes as many points as the gear. ([Brewster](https://www.gutenberg.org/cache/epub/74417/pg74417-images.html), p. 92)
- **The pieces on the mirrors make the star.** A piece in the middle of the wedge only gives a ring of loose stones. Let pieces cross the mirrors and cut them there, so that each meets its reflection with no gap. Glass that stands even a twentieth of an inch from the mirrors spoils the join, and a trained eye sees it at once. (Brewster, p. 50)
- **Fill the cell, not the wedge.** Bush's cell holds about 35 pieces and the mirrors only choose their share. Round 1 hung eight chips within 26° of 6 o'clock in every gear, enough for 20% of the wedge in first and 86% in tenth. Spread 35 pieces of about 50 px over the whole ring: they cover half of it in every gear, and 40 to 76 are drawn, not the brief's 160. (RESEARCH.md B2; computed, round 1 from `km_board.mjs`)
- **At rest the light steps at a seam, and no line marks it.** On reference 10 it changes by 15 to 27% from one side to the other. Ours takes one loss for all seams of a figure: a mirror keeps 0.40^(1/gear), never less than 0.73. That is 27% a seam in first and second, 26% in third, 20, 17 and 14% in fourth to sixth and 9% in tenth, so from third gear on the crown keeps 0.40 and the place where the revs land is equally bright (Lead · Design, 2026-12-22, no. 284). Give each copy its own level, with no gradient on top of it. A real two-mirror tube is gentler. A ray beside a mirror grazes it and loses almost nothing, so both sides of a seam match within 3%. Bare aluminium keeps about 0.86 per mirror, the two-mirror photo above about 0.97. Round 1's tenth gear, 0.22 at the top, looks like a poor instrument. (Brewster, p. 52 and 53; computed from RESEARCH.md 4.3; measured on reference 10 and the photo)
- **The angle error grows with the gear.** A mirror 0.1° off opens a gap of 4.4 px opposite the direct wedge in sixth and 7.3 px in tenth. End every move of the mirrors on exactly 180° / n; until then the figure may break only there, at 12 o'clock. (Brewster, p. 24 and 25; computed at R 210)
- **Cut glass has a dark rim.** Glass of IOR 1.5 reflects totally past 41.8°, so back facets cut at 45° go dark. In reference 10 a blue bead falls from 0.45 and more in its body to 0.05 to 0.15 at its rim. Round 1 drew the reverse, a light hairline: draw no outline at all. (measured on reference 10)
- **Canes draw the lines, stones give the depth.** Brewster wanted bent pieces, rings, an 8, a 3, an S and spirals, in spun and twisted glass, and found cut and polished faces poor objects. A white twisted cane lies in the Bush cell of reference 14, photo 05, and in the two-mirror photo above a striped cane draws the whole outer ring. Make at least three of the eight shapes bent or twisted canes. (Brewster, p. 67 to 71)
- **Loose glass hangs straight down.** The period part is Brewster's vibrating object plate, which rocks on its lower edge. Round 1 hung each chip along its own radius, up to 26° off. At rest every piece in the direct wedge is vertical; only the mirrors turn it. (Brewster, p. 70; `chipPoly` in `km_board.mjs`)

You send it back when:

- the figure has a second centre, or glass shows outside its circle;
- more than a third of the glass ring is black in any gear, black being under 2.5% of the lit ground (reference 10 has 14 to 37%);
- the seam at 12 o'clock shows a gap or a step of more than 1 px, in a 3x crop, while the gear stands still;
- a piece has a light outline, or one even tone from edge to edge;
- a blind reader counts neither n points nor 2n sectors in gears 2, 3 and 6.

## Settled decisions

- **The gear sets the mirrors:** angle 180° / n gives 2n sectors, n clamped to 10. Reverse uses n = 1. Neutral shows the glass with no mirrors (proposal). The gear and speed are never mirrored.
- **Light loss is real:** a copy that has met k mirrors keeps R^k of the light, in a step at each seam (TASK.md, item 1). R is 0.40^(1/gear), never less than 0.73 (no. 284); the 0.92 of the catalog and the 0.86 of round 1 are out.
- **The chips are pendulums** 0.36 to 1.0 m long, 0.83 to 0.50 Hz at rest. The force vector is clamped to 1 g, so none passes 1 Hz. All lean to atan(lateral g), to the outside of the corner.
- **`spec.md` is stale:** its body still has chips of 0.25 m, which pass 1 Hz at 1 g, and the round 1 generator used one too. The catalog's 0.36 m wins (pre-research, 2026-11-28).
- **Overlapping glass multiplies,** as stacked filters do. Its colour is the car's primary alone, in shades, with clear glass. No chip is brighter than 35% of the gear. On a brand less than 60 degrees of hue from the orange shift light, which is the 16 near red and orange and Chevrolet, none passes 0.12 (TASK.md, item 3).
- **One round instrument** (research, 2026-12-01): gear and speed inside the true-black core, the figure round them, the revs on its rim, the force at 6 o'clock. Nothing stands at the sides except a small logo and, in the compact box alone, the speed (TASK.md, item 8).
- **Mirrors must show:** real seams, where the light steps and no line is drawn at rest (TASK.md, item 1), reflections that fade toward the far side, and the narrowing view down the tube (orch-reviewers, 2026-12-09).
- **Gears 1 and 2 must be full:** round 1 was nearly black there (orch-reviewers, 2026-12-09).
- **No chip near the shift orange** (orch-reviewers, 2026-12-09). Ochre and magenta go; the overlaps are checked too, because the product of two chips made orange marks. That orange, `#FF5A1F`, is the family's own and the shift colour on every car; the brand never gives it (shared rules, section 4).
- **Type and speed** (Lead · Design, 2026-12-22): the Abstract type set, so Jost for the gear, the figures and the name, IBM Plex Sans Condensed for labels, live figures at 500 or heavier. The speed stays at cap 50 inside the core, at weight 600 or more and 4.5:1 in every state.

## TJX's words on this dash

None on file for this dash. On its category, 2026-11-28:

- "eight brand-new dashes on top of these"
- "the fluid ones i want real geomatry and maths going on", that they "will be insane", with "very complex geomatry on some"
- "it doesnt need a real car target take inspiration from my catagories"

## The rev limiter

Lead · Design, 2026-12-22: the index ring is the only rev instrument, in two mirrored halves that climb both sides and meet at the crown over the gear. The strobe is a short piece of the ring itself, not a dot. So the ten lamps on the crown (brief and round 1) go. The table is our proposal inside that ruling.

The ring's precedent is the graduated ring of Bate's kaleidoscope (reference 07). The real one sits round the middle of the tube and shows the mirrors: its index set to 12 gives twelve sectors (Brewster, p. 92). Ours stands round the eyepiece and carries the revs: log that departure.

| State | What shows |
|---|---|
| Rest | the engraved ring, dark, all of it at 0.20 or less |
| Build-up | light climbs both halves from the bottom toward the crown above the gear, with a thin index mark at each head |
| Shift | both lit halves take the shift colour, steady and at their brightest; the mirror seams next to the crown catch the same colour, and the gear shows its steady cue. The piece at the crown stays dark |
| Limiter | the light behind the glass goes out, so the star is dark but for the crown's two lit seams; the ring stays steady; the short piece where the halves meet, 42 px at most with its glow, flashes white-hot at 10 Hz |

## What must be recognisable

One star of straight mirror seams round one centre. Glass with facets, bubbles and thick edges, lit from behind through ground glass, as in references 10 and 14. One direct wedge at 6 o'clock, brighter than its copies. A knurled black eyepiece round it. At thumbnail size it is a mirror figure, not the petals of VisionPetals and not the wave dish of FaradayMandala. Makers call any two-mirror figure a mandala, so a blind reader who says that word is not wrong.

## Never

- Flat translucent polygons, or copies turned round without a mirror seam.
- A figure that spins, a chip faster than 1 Hz, or a gear change that cuts instead of turning or fading.
- A lamp row on the crown, or numbers left and right of the figure (the speed in the compact box apart: TASK.md, item 8).
- Colour from the figure on the gear, the speed or their black core.

## Where things are

| What | Where |
|---|---|
| References, with sources | `D:\FH6\dashes\kaleidoscope_mirror\research\references\` (01 and 14 Bush, 07 Bate, 10 three-mirror views for the glass and the step of light at a seam only, 15 to 17 the patents). The two-mirror photo linked above is not in the folder yet (CC BY-SA 3.0) |
| Brewster's book, 3rd edition, 1870 | the link above; online again on 2026-12-22, its page numbers are used on these pages |
| Newest research and layout | RESEARCH.md on `origin/claude/orch-abstract-685073` (`f4e0b9d6`), not on `main` |
| Board round 1 and its generator | `D:\FH6\dashes\kaleidoscope_mirror\boards\2026-12-09_round1\` (`km_sheet.png`, `km_board.mjs`) |
| Its review | `D:\FH6\dashes\kaleidoscope_mirror\boards\2026-12-09_round1_review_orch-reviewers\FINDINGS.md` |
| Masters | `D:\FH6\dashes\kaleidoscope_mirror\masters\google-drive\` |
| Start brief | `D:\FH6\orchestrators\orch-abstract\START-KaleidoscopeMirror.md` |
| Rulings of Lead · Design | `D:\FH6\orchestrators\reviewers\requests\20261222-0635_83-open-rulings.md` (general rulings C to E, rows 74 and 75) |

## Done means

The shared Done rule, and: tests prove 2n copies that meet at every seam, R^k at the middle of copy k and no chip above 1 Hz; a blind reader counts the points or the sectors right at gears 2, 3 and 6; the chips stand beside the rubies of film still 07 at the same size and read as glass.
