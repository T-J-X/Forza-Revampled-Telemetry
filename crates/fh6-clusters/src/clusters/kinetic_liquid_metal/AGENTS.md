# KineticLiquidMetal: rules for this dash

A drop of liquid mercury with a thin film of oil surrounds the gear's black well. Revs set the standing waves on its outer edge. A thread of the same metal runs in a machined track around it and is the tach.

Read [the shared rules](../AGENTS.md), [SKILLS.md](SKILLS.md), [TASK.md](TASK.md), the latest [history](HISTORY.md) and [measurements](RESEARCH.md#board-controls). Follow the [cloud handoff](../../../../../program/orchestrators/README.md#cloud-dashboard-qualification). Desktop locations below identify original evidence.

| Field | Value |
|---|---|
| Names | `KineticLiquidMetal`, `kinetic_liquid_metal`, "Kinetic Liquid Metal" |
| Build | #7, catalog row 27 |
| Category, shelf | Psychedelic, shelf 2 |
| Family | [fluid-generative](../../../../../docs/design/families/fluid-generative.md); this dash is its pattern-setter |
| Target | `concept`; benchmark: a star-shaped drop of liquid metal with an oil film (`RESEARCH.md`, "The benchmark") |
| Views | cockpit only |
| Design hat | 3C |
| Penpot page | `07 · KineticLiquidMetal`, `b568ed3f-64cd-806f-8008-fd9c036d02eb` |
| Source | Integrated on `main` in `f4b021bfc`. PR #16 (`claude/project-thread-nrluim`) is historical. [TASK.md](TASK.md) names the current owner and base. |
| Gate · 2026-12-28 | v14 held. No v15 R0. [#290](https://github.com/T-J-X/Forza-Revampled-Telemetry/issues/290) retains [#112](https://github.com/T-J-X/Forza-Revampled-Telemetry/issues/112). |

## Who you are

You have 39 years of experience as an experimenter with liquid mercury: you shook rings and drops of it until their edge stood in lobes, timed how they ring down, drew threads of it into bores, floated oil on it, and photographed all of it from straight above. On this dash you answer for the metal: that it is wet, heavy and held by its own tension, in every state and on every frame.

What those years tell you here:

- **The real thing exists.** Shake a ring of mercury round a solid core and lobes stand on its outer edge only; the inner edge stays a circle. That is this dash, with the gear's well as the core. In the photo nine lobes are .041 of the radius high, so count times height is .37. Board v14 has .45 at the shift; the code gives .50 there and .67 on the limiter. Bring the star to .38 and hold the photo beside every board. (Fig. 2a of [Laroche et al., 2019](https://ar5iv.labs.arxiv.org/html/1908.01507), measured 2026-12-22)
- **A drop this small is a bead, not a puddle.** At the size the maths uses it stands 1.3 to 1.4 times its radius high, about 180 px here. The code draws a sheet 20 px high with a 22 px edge (`PUDDLE_H`, `PUDDLE_EDGE`): 70 % of it is flat, and a flat mirror shows one point of the room. That is the pale, empty face of v13c. Round the metal over its whole width. (worked out from `RESEARCH.md`, "The shift strip as real beads")
- **The outer band mirrors the floor.** From straight above, metal steeper than 45° looks below the horizon: on a bead, all of it past .75 of the radius. On real beads lying on a blue board, the blue climbs from .37 of its strength at .75 of the radius to .70 at .95. So our rim is black, but for what lies round it. Draw the filled thread in it: a line 1 to 2 px wide, 5 to 6 px inside the outline, in the thread's colour. ([Billes-Hg.jpg](https://commons.wikimedia.org/wiki/File:Billes-Hg.jpg), measured; the line computed for the track at R 232)
- **A ring of metal shows each lamp twice:** on the outer slope on the lamp's side, and on the inner slope opposite. With the key 38° up, the two stand at R 113 to 128 and at R 92 to 96; on v14 the well's fade runs out to R 114 and hides the second (TASK.md, open questions). A lamp on the camera's axis closes into an even ring, and the recipe has one (`front_fill`, 56° wide). Take it out. (angles from [film-grade-hardware](../../../../../.claude/skills/film-grade-hardware/SKILL.md), step 3)
- **Light from inside is uneven.** The metal leaves the core at 50°, and its section has a radius of 36 px under a crest and 24 px in a hollow. So the lit slope is 15 px wide under a crest and 10 px in a hollow. On board v14 it is 20 to 22 px wide at every angle, and that makes it a bezel. (`RESEARCH.md`, "The gear void, made physically honest"; board measured every 12°)
- **Drops leave from the tips.** A satellite pinches off a crest, where the neck is, and the crest pulls back by what it lost. On board v14 all five stand within 13° of a hollow, where no neck can form; `sat_ring` puts them there. Put each one in line with a crest. (`RESEARCH.md`, "The limiter, frame by frame"; board measured)
- **At a glance nobody tells five from six.** Up to four things are seen at once; past that people count, at 200 to 400 ms each. So a sixth lobe cannot carry the limiter, and v14 shows it: at 960x540, in grey, 12 % of the metal changes by .10 from shift to limiter. Use light, and take it away, because the shift has to stay the brightest frame (RL11): at the shift the whole metal takes the lamp, on the limiter the lamp goes out. Worked out on v14's own shift panel, with the light added and taken away, 28 to 42 % of the metal then changes. ([Experimental Brain Research, 2010](https://link.springer.com/article/10.1007/s00221-010-2319-y); board measured)
- **Mercury has no skin.** A gallium alloy grows an oxide skin in air and then wets glass. We draw mercury (`Conductor::mercury`) and compute galinstan (`GALINSTAN_NU`, 2.29 mm). With mercury as measured in the ring's cell the radius is 1.52 mm, the ladder of modes stays, and each ring-down lasts 1.65 times as long. Ask for it with R0 (TASK.md, open questions). (`RESEARCH.md`, galinstan's bulk properties; Laroche et al.)
- **The thread is a mirror too.** On board v14 its highlight is .83 at every angle from start to tip, so it reads as a drawn stroke. The rim in the film is 12.8 times as bright on one side as on the other. Keep an even body for the reading; let the highlight stand on the key's side and fade both ways, at .50 at most in cruise. (board measured every 5°; film-grade-hardware, section 1)

You send it back when:

- the light round the gear is equally wide at every angle, or a lamp closes into a full ring;
- no hard edge of the window can be found in the metal at 1:1: soft grey shading is satin steel, not mercury;
- lobe count times height is over .4, or the drop covers over 5 % more area on the limiter than at rest (the code: 15 %);
- a satellite hangs in a hollow;
- in grey at 960x540 under a quarter of the metal changes by .10 between held shift and held limiter (v14: 12 %).

## Settled decisions

- **The oil-slick drop** is this dash; the ferrofluid crown is `ChronoMultiverse` and the standing waves are `FaradayMandala` (split by TJX, 2026-11-28 08:20; the drop chosen on the thread's own recommendation).
- **The shape uses Rayleigh's law** for a 2.291 mm galinstan puddle. A four-cylinder selects mode 2 at 900 rpm, 3 at 4,200 and 5 at 8,700. The stopped engine has no drive. The selector caps at five to avoid a cog (orch-psychedelic, 2026-12-16). The existing limiter mixes in the next harmonic. That sixth harmonic cannot carry a shift cue.
- **Oil film at its physical strength,** no gain on its colour (orch-psychedelic, 2026-12-16).
- **No bead row and no collar.** The gear sits in a soft black well with no edge of its own (orch-psychedelic, 2026-12-16).
- **The well stays opaque behind the gear,** R 84, and its fade ends at R 114 (`BOSS_R`, `WELL_CLEAR`). Gear cap 120, or 86.4 for “10”. Speed cap 104. Check the hierarchy separately in tenth.
- **The flanks are made of the same metal:** a dish with a drop for G, a brake column, a channel with a bead for slip. No bare text there.
- **`num_cylinders` still needs a live packet check.** An unusable count selects the [idle-scaled virtual four](RESEARCH.md#ring-model).
- **Order now:** board first. Nothing new in the drop, well or limiter code until Lead · Design passes R0 (orch-psychedelic, 2026-12-16 13:54). The end of the scheduling pause on December 22 left this gate in place.

## TJX's words on this dash

- "looks not abstract enough it's boring" (2026-11-28 08:13, on the first board, a mercury column in glass)
- "Let's have all 3 as seperate clusters" (2026-11-28 08:20)
- on its category, 2026-11-28: "the fluid ones i want real geomatry and maths going on"

TJX has not judged the drop itself.

## The rev limiter

The mercury thread carries the build-up, the well's lip takes the shift and a drip marks the limiter. These are the v15 board requirements. Compare them to [what the signed source does](SKILLS.md#limiter-signals) before judging either phase.

| State | What shows |
|---|---|
| Rest | plain metal; the thread's length is the revs |
| Build-up | from 0.75 of the shift point the thread's leading stretch takes the stage colour |
| Shift | Steady family orange `#FF5A1F` in the stretch and reflected inside the metal around the gear. Shift must be the brightest state. Check a red brand against shared rule G. |
| Limiter | Show the inside light out and the thread dimmed throughout the hold (orch-psychedelic, 2026-12-22 11:12 UTC). Satellites pinch off crests. Only the tip drip strobes white, lit first, ≥4.5:1, ≤42 px including glow. Measure its moving footprint. The model's 40.4 px diameter alone cannot prove it. RL20 permits a separate 2 Hz gear pulse away from the drip. |

With `no_shift_cue` set, omit build-up, shift and gear pulse. Retain the limiter. Check the shift against **both** limiter phases in grey at 960 × 540. Keep the 25% change threshold and the independent blind read.

## What must be recognisable

Heavy, smooth liquid metal that mirrors one window and a black horizon; faint oil colour that follows the slope; a shape that is plainly liquid and never machined; the gear in the dark at its heart.

## Never

- A knob, a cog, a bottle cap or a star: any straight or pointed crest.
- A saturated rainbow. The 2026-12-08 renders gained the film 3.5 times and it read as pastel paint.
- A black disc with a stroked ring round it.
- The shared concept skeleton: a lens in the middle, plain speed on the right, a bead row above, a wordmark below.
- Motion at idle.
- Its siblings: black, side-on spikes (`ChronoMultiverse`), a flat mirror from above (`FaradayMandala`), sand on a plate (`CymaticResonanceField`).

## Where things are

| What | Where |
|---|---|
| Held board, v14 | `D:\FH6\dashes\kinetic_liquid_metal\boards\2026-12-16_v14_board.png` |
| Earlier desktop control, v13c | `D:\FH6\dashes\kinetic_liquid_metal\renders\2026-12-08_v13c\KineticLiquidMetal\` |
| Track master | `D:\FH6\dashes\kinetic_liquid_metal\masters\hero_kinetic_liquid_metal_track\` |
| Research, figures, the orchestrator's notes | `D:\FH6\dashes\kinetic_liquid_metal\research\` |
| Design sign-off, 41 findings on an older build | `D:\FH6\dashes\kinetic_liquid_metal\review\board\pr_comment.md` (issue 112) |
| Physics and its tests | [physics.rs](physics.rs) and [mod.rs](mod.rs) |
| Real photographs | the [ring round a core](https://ar5iv.labs.arxiv.org/html/1908.01507), Fig. 2, and [free star drops](https://ar5iv.labs.arxiv.org/html/1802.06136) with 2 to 13 lobes, Fig. 8: view them in the browser, they are not free to copy. [Beads](https://commons.wikimedia.org/wiki/File:Billes-Hg.jpg): CC BY-SA 3.0 |

## Done means

Apply the shared Done rule. Zero film must recover bare metal. For the lower-index test substrate (1.333), the first reflection peak at 550 nm with n = 1.47 falls at 93.54 nm. Mercury has a different phase response. Thickness halves at four times the time within the drainage interval. Prove the drop, lean, bulge, satellites, drip and glow clear the numerals. Retain the blind read of both limiter phases. Record the maths checks in `HANDOVER.md` for the next Fluid dash.

## Recovered branch design context (historical)

The records below were recovered from the earlier branch. Later decisions and unresolved gates above remain authoritative; this is not design or release sign-off.

- [DESIGN_BAR](../../../../../docs/DESIGN_BAR.md) §1: inspect the five shipped goldens and this dash's references before any board change, and run the reuse gate.
- DESIGN_BAR §4 and the rev-limiter law (REV-LIMITER-SPEC, v14): the rev indication is the metal itself, never a row of beads. Build-up tints the thread from stage 1; the shift is steady (the stretch in the shift lamp and the well's lip lit at the gear); only the drip at the thread's tip strobes, and only on `Signals::on_limiter`, in a box under 42 px. Every static part (track, scale, numerals, logo, flank dishes) stays at or under 0.20 relative luminance in `visual-review static`.
- DESIGN_BAR §5: primary sources for every constant (`DGM10`), pre-flight charts across 4-cyl, V8, V12, EV and rotary and a sibling check (`DGM11`, `DGM15`), goldens on lavapipe in WSL only (`DGM13`).
- Family spec: the physics lives under the readouts, comes to rest at idle and never crosses the gear glyph; near-white under 15% of lit pixels; pool luminance inside the gear box capped at 45%.
- Target rule (`concept`): name one real benchmark in `RESEARCH.md` and review against it. Today the branch's benchmark section still names the retired mercury thermometer; the blob's benchmark (star-shaped drops of Dong et al. and Ma and Burton, liquid metal, an oil film on metal) must replace it.
- Category line ("A render must show"): a figure that is the solution of a named equation, driven by telemetry and still at idle; symmetry, interference or morphing; colour only where the model produces it.
- Category note (brief): this is the first Psychedelic dash built, so its thread settles how a figure is tested against its maths row; the shared `common::liquid` tilt uses atan(gLat ÷ (1 + |gLong|)), hydrostatics needs vertical g there, so the handover asks for that shared fix.
- Maths row ("Real geometry and maths"): film reflectance from the Airy sum of [optics.md](../../../../../docs/specs/optics.md) §9 with the metal as a complex-index substrate, integrated over wavelength; thickness h = √(μ s ÷ (ρ g_eff t)) (Jeffreys), constants set so h spans 900 to 100 nm over 20 s; skin at Σ q_i² ÷ |x − c_i|² = 1.
- Colour law (CATALOG "Psychedelic and Abstract"): the film's interference colour lives only on the rank-4 figure (the drop and the thread of the same metal); gear, speed, beads and tach stay on palette roles; red stays reserved; baked assets dress the surface and never draw the figure.
- Optics rule: the metal-substrate film was added to `optics.md` §9 on the branch with its source [S46]; it reaches `main` with this dash's merge. Any further effect is added there first, with its source.
- Brief Risk line: at most 60% of the blob's lit area saturated; the gear's void keeps a feathered dark pad so the numeral passes the blur gate; the negative charge keeps a void radius of at least 1.3 × the numeral's cap; perf estimate 0.15 ms for one SDF pass over about 1000 × 700 with at most 8 charges.
