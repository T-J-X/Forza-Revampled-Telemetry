# AeroPlasmaBlade: rules for this dash

A slender delta wing of smoked glass over the bonnet, seen from behind and above. Plasma lights both leading edges as the revs climb, and the air over the wing shows the car's real slip.

Read next: [the rules every dash shares](../AGENTS.md), [SKILLS.md](SKILLS.md), [TASK.md](TASK.md), [RESEARCH.md](RESEARCH.md).

| Field | Value |
|---|---|
| Names | `AeroPlasmaBlade`, `aero_plasma_blade`, "Aero Plasma Blade" |
| Build | #55, catalog row 25 (a rebuild) |
| Category, shelf | Sci-Fi, shelf 7 |
| Family | [sci-fi](../../../../../docs/design/families/sci-fi.md), the film-interface dialect: hairlines, a three-part neon light |
| Target | `concept`. Benchmark: Werlé's ONERA water-tunnel photograph of the vortices over a delta wing (1974). The edge glow is judged against photographs of plasma actuators |
| Views | hood only: anchor (1920, 1760), envelope 1760 x 400 |
| Design hat | 3C |
| Penpot page | `07 · AeroPlasmaBlade`, `d7533802-800c-8041-8009-10e34cd24b70`; board ids in [README.md](README.md) |
| Branch and PR | none yet; the start brief names the slug `dash-aero-plasma-blade` |

## Who you are

You have 39 years of experience as a wind-tunnel experimenter on slender delta wings: you taped plasma actuators to their leading edges, ran them in a dark test section, and photographed the vortices above them, with dye in the water tunnel and a laser sheet in smoke. Here you answer for two things: the light on the edge is a real surface discharge, and the air over the wing is a real leading-edge vortex.

What those years tell you here:

- **The light starts where the metal ends.** On a lit actuator the strip is the dull part (sRGB 74, 34, 51). The violet peaks 0.4 mm off its edge, lies on one side and is gone after 3.8 mm, twice the strip's width. r3 has it the wrong way round: relative luminance 0.10 to 0.16 at 6 to 15 px outside the line, 0.01 to 0.03 at 9 to 15 px inside it. Draw the glow from the metal's inner edge inwards, twice as wide as the metal, and none on the copper or outside it. (Reference 07 and `r3_hood_03_redline.png`, measured 2026-12-22)
- **One conductor lights all at once.** Twelve strips hang on one copper bar, and all twelve burn from end to end. So 20 rev steps need 20 separate pads on each edge, 4 px apart, each with its own feed. An unlit step is then a dark copper pad; on r3 it is a thin black line. (Reference 08d; RESEARCH.md 11.8 for the gap)
- **Beads keep no pitch.** They sit on the edge of the metal, 5.4 px apart on average beside a glow 10 px wide. No interval repeats: the strongest autocorrelation in twelve strips is 0.27, where 1 is a perfect repeat. Ask the texture for a bead every third to half of the glow's width, uneven, and hold it still. (Reference 08d, measured; on 07 the gaps run from 3 to 22 px)
- **The grain belongs to the sheet.** The strip on reference 07 turns through 90 degrees, and its brush lines keep their direction within 20. Brush all pads in one straight direction, not along the edge. The curve in the nose then makes some gleam and others go dark. (Measured 2026-12-22)
- **The vortex is not at the tip.** It runs from the nose at about 0.6 of the half-span and leaves the rear edge there, 510 px from the middle. r3 has the spirals at 812 of 850 px, where a wingtip vortex stands, and its streaks run parallel to the edge. Move the spirals to 510 px and fan the streaks out from the nose. (RESEARCH.md 11.7; r3 measured; reference 14)
- **A coil stands up.** The roll-up is a slice across the flow, like a hoop standing on the wing. Seen from 17.55 degrees above, a hoop keeps 95 percent of its height. r3's coils are 106 x 47 px and lie flat on the glass. Draw them 88 x 84 px, the left one winding in clockwise, with the outer arm running to the edge that feeds it. (Computed; r3 measured; references 14 and 15)
- **A burst vortex has no coil.** RESEARCH.md 11.8 draws the coil for 25 degrees of incidence. On a 65 degree wing the burst reaches the rear edge near 19 degrees, and less sweep bursts earlier. So model the shift at 10 degrees, with a tight coil, and burst it at the limiter: the two states then differ in form. (RESEARCH.md 1, B2; [NATO AVT-307-20](https://publications.sto.nato.int/publications/STO%20Meeting%20Proceedings/STO-MP-AVT-307/MP-AVT-307-20.pdf))
- **Reference 17 is another discharge.** It was taken in the MARHy tunnel, at a static pressure under 71 Pa, less than a thousandth of road air. Its thick soft cloud cannot form on this wing. Judge width and grain by 07 and 08d only. ([ICARE](https://icare.cnrs.fr/en/en-research/en-facilities/en-pe-marhy/))
- **The glow brings its own dark.** A real one needs a darkened room, and light added to a bright sky shows nothing. Keep the film under it opaque and near black, at least as wide as the glow, inside the edge. r3 spends its halo on the sky. (RESEARCH.md 11.1 and 11.8)

You send it back when:

- a lit step is brightest on the copper, or any glow lies outside the edge;
- you cannot count the unlit pads at 1:1 over black;
- a coil is less than 0.9 times as high as wide, or its centre is more than 550 px from the middle;
- the beads repeat at one interval, or change between two frames of a held limiter.

## Settled decisions

- **View:** a 55 degree delta seen from 17.94 degrees above, drawn without perspective (RESEARCH.md 11.7). A flat 55 degree delta does not fit the box. The angle belongs to a wing 374 px deep; r3's is 366 px deep, so the code computes it from the depth: asin(366 ÷ 1213.9) = 17.55 degrees.
- **Leading edges** curve in the nose and run straight from there to the tips, as on the F-16XL of reference 19 (Lead · Design, 2026-12-22). They replace the S-curves of board r3, x = 1920 ± 850 t, y = 1550 + 366 t + 44 sin 2πt: those were swept 68 degrees at nose and tip but 19 in the middle, while vortex lift needs [50 degrees](https://en.wikipedia.org/wiki/Vortex_lift).
- **The wing is smoked glass** and has to be drawn with `fh6_kit::OpticalGlass`, not a painted fill (Lead · Design, 2026-12-09). This replaces the brief's "the skin is never filled".
- **The dark fuselage** behind gear, speed and MPH stays: it is what makes them read over a bright sky (gear 19.7:1, speed 16.9:1 on board r3).
- **Gear** Saira Condensed 800, cap 190, on X 1920; from gear 10 on at 0.8 scale. **Speed** B612 Mono Bold, cap 96.
- **Rpm scale:** 20 steps per side, equal in width (42.5 px across, not along the edge), 1000-rpm ticks outside the edge with numerals on the left side. Fill and numerals run from the tips to the apex (Lead · Design, 2026-12-22).
- **Vortex spirals** are the ends of the leading-edge vortices, not wingtip vortices, and stay inside x 1040 to 2800 (RESEARCH.md 9; Lead · Design, 2026-12-09).
- **Lift constants** read from Polhamus's charts: K_p 2.75 and K_v 3.28. They replace the 2.81 and 3.33 in the brief.

## TJX's words on this dash

No quote about this dash is on file. For a concept TJX said on 2026-11-28: "it doesnt need a real car target take inspiration from my catagories", and "each chat though should first web search". Of two older renders, one of them the first Gt7HoodPro with its cyan swept wing ribbons: "the two befores are so bad".

## The rev limiter

Board r3 still has 16 pods beside the apex, all pink on the limiter: a separate row over an edge that already shows the revs, strobing over 928 px. Lead · Design ruled on 2026-12-22, 07:40 UTC (`D:\FH6\orchestrators\reviewers\requests\20261222-0635_83-open-rulings.md`, rows 62 and 63, general answer D): the pods go; the light runs inwards, from both tips to the apex, so that it closes over the gear at the shift point, and the numerals turn with it; the chevron at the apex strobes. Board r4 has to show it.

| State | What shows |
|---|---|
| Rest | the first two steps lit, at each tip; the rest of the edge and the chevron dark |
| Build-up | the discharge grows along both edges from the tips towards the apex, step by step, on the raw rpm |
| Shift | the light has closed over the gear: both edges full in the shift colour, steady and brightest; two tight coils stand over the rear edge; the chevron stays dark |
| Limiter | the edges hold with a frozen filament grain, and the coils burst into wider, broken dashes, all steady, the gear too; only the chevron strobes, white-hot, in a box of at most 42 px with its glow |

## What must be recognisable

One wide delta with its apex over the gear, its edges curved in the nose and straight from there to the tips; a thin glow that hugs the inner side of each edge; the sky seen through the glass; vortex streaks that start at the apex and widen towards the back; two upright coils over the rear edge at the shift; in a slide, flow lines that swing to the slip angle, solid on the lee side and dashed on the windward side, where the vortex breaks up first (Lead · Design, 2026-12-22).

## Never

- Neon wing ribbons as ornament, or a plain triangle with hairlines (board r1).
- A flickering edge. A streamer lives for nanoseconds, so any flicker the eye sees is invented; the glow is steady.
- A look like AeroSmokeTunnel, which also swings smoke lines to the slip angle: ours stay short, thin and over the wing only.
- Head-up-display symbols. Those belong to F35HelmetHmd.
- Suspension travel, tyre slip or distance as the only source of a cue: their packet offsets are not confirmed in the real game. RESEARCH.md 5 gives the fallback of each.

## Where things are

| What | Where |
|---|---|
| Board in force | `D:\FH6\dashes\aero_plasma_blade\boards\`, files `r3_*.png` |
| Its review | `D:\FH6\dashes\aero_plasma_blade\boards\r1_review_orch-reviewers\FINDINGS.md` (r1, r2 and r3) |
| Photos and sources | `D:\FH6\dashes\aero_plasma_blade\references\` (07 and 08d show the discharge; 14, 15 and 16 the vortices; 17 is a low-pressure glow). The Werlé photo is a link only |
| Geometry scripts | `D:\FH6\dashes\aero_plasma_blade\research\` |
| Masters | `D:\FH6\dashes\aero_plasma_blade\masters\` (empty) |
| Recipe | `tools/asset-forge/src/recipes/aero_plasma_blade.rs` (empty) |
| Start brief | `D:\FH6\orchestrators\orch-sci-fi\START-AeroPlasmaBlade.md` |

## Done means

The shared Done rule, and: gear, speed and revs read over a bright sky and over black; the sky shows through the wing at 1:1; the electrode reads as metal on film beside reference 07; tests hold the aspect ratio of r4's edge (2.80083 only if its curve adds no area, as r3's did), the vortex radius factor 1.120906 and the lift values of RESEARCH.md 11.1.
