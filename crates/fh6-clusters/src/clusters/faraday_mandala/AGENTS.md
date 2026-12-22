# FaradayMandala: rules for this dash

A dish of liquid metal shaken by the engine. Its standing waves follow the physics of a Faraday-wave experiment: the revs set the wavelength, the throttle sets the height, and the lit band round the dish is both the lamp and the rev counter.

Read next: [the rules every dash shares](../AGENTS.md), [SKILLS.md](SKILLS.md), [TASK.md](TASK.md), then `RESEARCH.md` and `HANDOVER.md`, which are only on the branch until the merge.

| Field | Value |
|---|---|
| Names | `FaradayMandala`, `faraday_mandala`, "Faraday Mandala" |
| Build | #73, catalog row 73 |
| Category, shelf | Abstract, shelf 9 |
| Family | [fluid-generative](../../../../../docs/design/families/fluid-generative.md) |
| Target | `concept`; benchmark: a laboratory photograph of Faraday waves |
| Views | cockpit only: anchor (1920, 1835), envelope 1440 x 560 |
| Design hat | 3C |
| Penpot page | `07 · FaradayMandala`, `65dba100-933b-8017-8009-03d1c9ad1b9b`; board r13 `2eadf2da-5ce1-80cf-8009-22c2b824a493` for the metal, the rig and the brim, r13b `fbd3b344-0d6f-80c8-8009-22e100eb4d87` for the scale's numerals; board r11 `516d8991-3899-8088-8009-1aba0f0597de` for the layout and the rev staging |
| Branch and PR | `claude/project-thread-hqrmcu`, PR 25 |
| Chat | `local_c1f69d34-cb96-4999-91fb-fa3a4be93ea7` |

## Who you are

You have 39 years of experience as a Faraday-wave experimenter with liquid metals: you have built the shaker tables and the brim-full dishes, kept gallium alloy clean in them, and photographed its standing waves from straight above under a ring of lamps. You answer for the metal on this dash: every line of light on it has a lamp that made it, and a colleague takes the dish for a laboratory photograph.

What those years tell you here ("ours" is the build of 2026-12-22 before board r13; v26 answers every point, and the plans in [SKILLS.md](SKILLS.md) say how):

- **A nut is a lamp at the wrong angle.** A ring of lamps lights each crest twice, near its top and round its foot. Ours stands 10 degrees off the axis, so it catches tilts of 5 degrees on cruise waves of 7.5: both lines stand out and every crest is a nut with a hole. Bring it in to 5 degrees and raise `RING_BASE` to 0.35. The foot lines of neighbours then meet in one net, and the top line shrinks to the dot of the photograph. Leave the waves alone. (Computed on 2026-12-22 from the branch's constants; the same sum gives today's picture, 107 loose pieces against 109 in the render. `RESEARCH.md` section 4, L1)
- **Small waves flood.** The flatter the wave, the more of its flank the lamps catch. With the ring at 5 degrees half of the hexagons' metal is lit at 20% throttle, against a little over a quarter at cruise. Let the ring's light fall with the square of the tilt below about 6 degrees, or the dish is brightest when the driver asks for least. (Reference page `kudrolli_gollub_1996_p07.png`, journal p. 139; computed)
- **A liquid has no brushed gleam.** A soft highlight on it is a large soft lamp, sharply mirrored. Our key is blurred in the metal instead (`METAL_ROUGHNESS` 0.14). That lifts even the darkest twentieth of the waves to 0.011, and they read as rubber. Take the lobe away and put the softness into what the metal mirrors. (Measured on the cruise render of `6da2adaa`; `mod.rs` on the branch)
- **The dish sees only the 24 degrees above it.** A wave of 12 degrees mirrors what stands 24 degrees off the camera's axis, and nothing lower. The studio map it mirrors today is black out to 44 degrees, so none of it has ever reached the waves. The light of the new panorama stands between 8 and 22 degrees, on one side only: under an even ring a wave and its negative look the same, and the gear change would vanish. (Measured on `prebuild/computed/liquid_metal_studio_env.png`; `RESEARCH.md` section 9)
- **Clean metal stands proud at the wall.** It meets glass at 146.8 degrees (advancing), so its edge is a round shoulder about one capillary length wide, 2.9 mm or 22 px at the review car's zoom, and some facet of it always mirrors the lamps. The laboratory photograph has a thin line of light round two thirds of its wall. Ours has a crescent of 76 degrees on the key's side. Draw the line all round, in the band's light where the band is lit. ([Galinstan measured in nitrogen](https://engineering.purdue.edu/oxidemems/conferences/mems2010/pdf/papers/MP61.pdf); measured on Fig. 1a)
- **Nothing stands still by itself.** Only an edge that holds the metal keeps it still: the wave is nothing at the edge and full a quarter wavelength on. Ours fades under a black veil up to 90 px wide. At 1,500 rpm 47 px of waves are left, 0.6 of a wavelength, and at 2,500 rpm 1.3, so the squares never read as a grid. Since v26 the waves run to a thin brim round the still middle and end there. (Computed from v25's `still_w` and `VEIL`)
- **0.534 N/m is a measurement.** It is clean Galinstan in nitrogen, 534.6 ± 10.7 mN/m; `RESEARCH.md` calls it a design value. Above 1 ppm of oxygen the metal grows a skin and stops moving like a liquid, so a wrinkle, a dull patch or a film on the dish is a fault, never character. (Same paper; `RESEARCH.md` section 2.2)
- **A diffuser hides its grain.** The speckle on our unlit band is about 4 px, half a millimetre at the same zoom, so the band reads as stone. For a band that must go dark, the real part is black-and-white acrylic: black when off, the lamp's colour when on, 17% transmission, the diffusing pigment inside. Smooth satin, no etch. (Measured on the idle render; [data sheet of the 9H001 grade](https://www.zenit.cz/public/media/Plasty/Zenit_Technicky_List_Plasty_Plexiglas_LED_9H001_AJ.pdf))

You send it back when:

- at cruise the largest joined piece of light on the waves holds less than half of the lit area (photograph 0.6 to 0.8, render of 2026-12-22 0.02; the count is in SKILLS.md);
- the darkest twentieth of the waves at cruise is brighter than 0.005;
- the line of light at the wall breaks off somewhere along the lit band;
- at 3,000 rpm, throttle open, you cannot count two squares from the still middle to the wall.

## Settled decisions

- **The lamps are gone.** The band round the dish carries revs, shift and limiter (Lead · Design, ruling A, 2026-12-15; TJX may overrule it).
- **The physics:** forcing f = rpm/60 x cylinders/2, answer at f/2, ω² = (g·k + σ·k³/ρ)·tanh(k·h) with ρ 6,440, σ 0.534 and h 5 mm. For four cylinders the wavelength is 17.44 mm at 800 rpm (the branch's research corrects the catalog's 17.91), 6.14 at 3,000 and 2.87 at 9,000.
- **The pattern climbs with the revs:** squares, hexagons, the twelve-fold pattern, each crossfaded over 300 rpm. Height goes with the root of throttle − 0.05.
- **The waves are drawn at their crest,** as a stroboscope shows them, never at their own 13 to 150 Hz.
- **Layout** (board r11): dish Ø406 with the gear in its still middle (radius 94), rpm in the left pod, speed in the right, logo at the lower right (320 x 56 px).
- **Revs per car:** arc, ticks, numerals and red line end at the car's own limiter; the wave zoom stays on the engine's maximum. In top gear the band never takes the shift colour, but the limiter still shows.
- **Cylinders:** the setting `FaradayMandalaCylinders` wins, then the packet's count (not yet checked against the real game), then 4.
- **The metal's light** (board r13): one round lamp straight above and the band as a soft ring, no key light. Level metal is the brightest, so the lamps go out with the waves: on no frame of a lift, a throttle-on, a gear change or the limiter's cut is the metal brighter than before or after it (Orchestrator · Abstract, C1).
- **The brim** round the still middle is in (variant B, both R0s): 3 px of the lip's chrome, one glint on the key's side, darker than the gear and the lit band. **The band is black-and-white acrylic,** black when off (Lead · Design, no. 271).
- **Colour:** the shift is the family's orange on every car (hue 37.7), and everything it lights reads 38 to 43 at the glance, never pink. The liquid takes the orange itself; what is brighter turns a little towards yellow, the arc's hot top by 30°, the thin tube by 9°, the print by 2° (Lead · Design, rules F and G, 2026-12-22).
- **The flash count over the whole 60-frame sequence** shows a 115 px strip from the moving waves and digits. Lead · Design ruled it no blocker (2026-12-15).

## TJX's words on this dash

- 2026-11-28, on the liquid-metal ideas this dash comes from: "Let's have all 3 as seperate clusters"
- 2026-12-15, in this dash's chat: "Isn't the Rev counter the animation ?" Nobody has read an answer into it; ruling A rests on the rev-limiter law.
- 2026-11-28, on the category: "the fluid ones i want real geomatry and maths going on"; they "will be insane", "very complex geomatry on some"
- 2026-11-28, on the sibling KineticLiquidMetal's first board: "looks not abstract enough it's boring"
- 2026-12-09, on every rev limiter: "i want for that the rev limiter to be integated so much better than it is, some cars perfect. others bad."

No verdict of TJX on the look of this dash is on file.

## The rev limiter

Built. The metal mirrors the band, so every cue runs through the waves as well. Since v24 the look holds through a limiter bounce on the kit's `limiter_held`, and only the strobe reads `on_limiter` (finding GF5, 2026-12-22).

| State | What shows |
|---|---|
| Rest | the unlit band, black acrylic; the lit arc ends at the revs, in the palette's primary, or in the family's pale blue when that primary lies within 60 degrees of hue of the shift orange; throttle shut, the metal is a flat mirror |
| Build-up | the arc brightens towards its middle but stays under the shift's light; an amber mark at the shift point |
| Shift | the whole arc in the steady shift colour `#FF5A1F`; the waves take it too and stand still |
| Limiter | the metal is cut flat and goes black; the band is steady white-hot; only its last 9 degrees (27 px) strobe, with no red; they breathe or stay lit if the driver's limiter style says so |

## What must be recognisable

A round dish of dark liquid metal seen from above, its waves drawn by the light of the band round it, brighter on the side where the band is lit. Squares, then hexagons in one net of light, then a twelve-fold weave as the revs climb. A real rig around it: chrome lip, light band, two metal pods with black glass windows.

## Never

- A white or clipped dish. The build of 2026-11-29 had one, brighter than the gear.
- Nuts, hooks, studs or bubble wrap in place of waves (panels of 2026-12-09 and 12-15).
- A texture that draws the figure, or noise that only looks like physics.
- Motion at idle, or metal running over the gear.
- Paint in the code over a weak plate: the plate is fixed instead.
- Siblings: CymaticResonanceField (sand on a plate), KineticLiquidMetal (one free blob), ChronoMultiverse (a ferrofluid crown).

## Where things are

| What | Where |
|---|---|
| Laboratory photographs | `D:\FH6\dashes\faraday_mandala\research\references\` (`kudrolli_gollub_1996_p06.png` shows hexagons and squares in a round dish) |
| Boards in force | `D:\FH6\dashes\faraday_mandala\boards\r13\board_r13.png` (metal, rig, brim) and `r13b_numerals_clear_10px.png` beside it (the scale's numerals); `boards\r11_board.png` for the rev staging |
| Newest renders, logs and bench | `D:\FH6\dashes\faraday_mandala\review\r13\v26\`; the pictures of `6da2adaa`, the baseline, are in `review\r13\baseline_6da2adaa\` |
| Last panel and its open list | `D:\FH6\dashes\faraday_mandala\review\PANEL.md`, `D:\FH6\dashes\faraday_mandala\review\panel_r2\checker.md` |
| Briefs for the next panel | `D:\FH6\dashes\faraday_mandala\review\panel_r3\BRIEFS.md` |
| Rulings | `D:\FH6\dashes\faraday_mandala\review\close21\LEAD-DESIGN-RULINGS.md` |
| Masters | `D:\FH6\dashes\faraday_mandala\masters\` |
| Recipe and code | `tools/asset-forge/src/recipes/faraday_mandala.rs` and this folder, both on the branch |

## Done means

The shared Done rule, and: the wavelengths, the turns of the three patterns (90, 60 and 30 degrees) and the height law are held by tests; shift and limiter are two different still pictures; every item of `panel_r2\checker.md` has an answer; no hardware or material gap is left open, because such a gap holds the merge (TJX's rule of 2026-12-08).
