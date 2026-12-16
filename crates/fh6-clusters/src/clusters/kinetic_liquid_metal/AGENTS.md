# KineticLiquidMetal: rules for this dash

This file adds to the root [AGENTS.md](../../../../../AGENTS.md) and to [CLUSTER_PROMPT.md](../../../../../program/phases/07-cluster-factory/CLUSTER_PROMPT.md); where they differ, those two win. A thread that builds this dash reads, in order: this file, [SKILLS.md](SKILLS.md), [HISTORY.md](HISTORY.md), [TASK.md](TASK.md). The dash's real work is on the branch `claude/project-thread-nrluim` (draft PR #16): read `RESEARCH.md`, `HANDOVER.md` and `README.md` there before anything else (they are not on `main` yet).

## Catalog row

The build-order table of [CATALOG.md](../../../../../program/phases/07-cluster-factory/CATALOG.md) is the source for this row, and only the dash chain edits it.

| Field | Value |
|---|---|
| Dash and snake name | `KineticLiquidMetal`, `kinetic_liquid_metal` |
| Build # and catalog row | build #7, catalog row 27 |
| Category and shelf | Psychedelic, shelf 2 of 8 (`catalog.rs`) |
| Family | Fluid / Generative, spec [fluid-generative.md](../../../../../docs/design/families/fluid-generative.md); this dash is the family's pattern-setter (★) |
| Target | `concept`: no real car. The idea comes from the brief and the Psychedelic category; `RESEARCH.md` must name one real benchmark object that the visual review compares against |
| Views | cockpit only |
| Pattern-setter | yes: its helpers and its handover set the pattern for `CymaticResonanceField`, `ChronoMultiverse`, `IsochromaticLoadPath`, `AbyssalShearBloom`, `HarmonographDrive` |
| Status on `main`, 2026-12-01 | ◐ in progress: `mod.rs` on `main` is still the shared scaffold; the built module is on the branch |

## Who leads

Design Council hat **3C** (the phase 7 mapping puts Fluid / Generative with sci-fi, retro, synthwave and abstract). Root AGENTS.md names 3C for `RetroCyber` and `SynthwaveOutrun` with a VFD mandate; that VFD look does not apply here. For this dash 3C owns the Penpot page, the signature moments and the design section of the closing review.

## Rules that bind it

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

## TJX's words

TJX has given no verdict on the built blob itself (none in `tjx-verdicts.md` or the branch's `HANDOVER.md`, and none in the most recent 1,200 of the dash thread's 1,676 transcript messages, which were read for these files).

On this dash's direction, recorded in [CATALOG.md](../../../../../program/phases/07-cluster-factory/CATALOG.md) (brief and category intro):
- 2026-11-28 08:13, on the first (mercury thermometer) board: it "looks not abstract enough it's boring".
- 2026-11-28 08:20, on the thread's three liquid-metal directions: "Let's have all 3 as seperate clusters". At 08:52 the oil-slick blob became this dash on the thread's recommended option while TJX was away.

On its category and target, recorded in CATALOG.md and CLUSTER_PROMPT.md:
- 2026-11-28: "the fluid ones i want real geomatry and maths going on"; the Psychedelic and Abstract ones "will be insane", with "very complex geomatry on some".
- 2026-11-28: "it doesnt need a real car target take inspiration from my catagories".

On every dash, recorded in [tjx-verdicts.md](../../../../../.claude/skills/fh6-visual-review/references/tjx-verdicts.md):
- 2026-11-27: "exactly we want 2027 future not anything less just modern in all fairness".
- 2026-11-23, on procedural-only previews: "force it to use blender and comfyui, we want the best not subpar".

On the audit that started these files, recorded in `D:\FH6\audit\2026-12-01\findings.md`: "Seriously make sure all threads are correct alot of work looks like shit".

## What it must never look like

- "Boring" (TJX's word for the thermometer board): a figure that does not read as abstract liquid.
- Procedural-only "straight factory", and faint textures on vector shapes (tjx-verdicts "Rejected"). Three v3 panel seats named this as the closest rejected pattern.
- A machined chrome knob, cog or bottle cap: the design director, technical artist and HMI seats all read v3's drop that way (HANDOVER.md on the branch).
- The first Liquid Glass render's "disc with thin rims": the glass boss over the gear read as a black disc with a stroked ring (design director, v3).
- A saturated rainbow: oil on liquid metal is a pastel sheen by physics (RESEARCH.md on the branch); and equally, a film so faint it cannot be seen (v3: chroma 0.002–0.003 on the drop).
- The repeated concept skeleton the audit saw: a gear lens in the middle, speed as plain text on the right, beads above, a wordmark below; LAT G, LONG G, SLIP and speed as bare text; BRK an empty outline (audit, KineticLiquidMetal and "Seen across the concept dashes").
- A sibling: `ChronoMultiverse` (ferrofluid crown of Rosensweig spikes along an arc, seen from the side), `FaradayMandala` (Faraday waves on liquid metal seen from above, same prebuild kit), `CymaticResonanceField` (mode figures stepping with rpm). Keep a single free drop with star modes and an oil film (`D:\FH6\dashes\kinetic_liquid_metal\ORCH_FINDINGS.md`, finding 4).
- A screensaver: nothing moves at idle; no shimmer on the limiter hold (v3 drop toggled at 30 Hz).

## Done means

- The Done rule of [CATALOG.md](../../../../../program/phases/07-cluster-factory/CATALOG.md) ("The auto-chain", Words with one meaning): on a freshly fetched `origin/main` this folder holds `RESEARCH.md` and `HANDOVER.md`, and `mod.rs` does not contain `Scaffold::new`.
- Signature moment (brief): the film drains, its bands in Newton's order sliding down the felt G; a throttle stab renews the film; on the limiter only the beads strobe and the tip spills droplets into the blob by smooth union; on an upshift the void closes over the old numeral and reopens round the new one in 120 ms. The branch's frozen expectations add the star modes (3 points at idle up to 13 at the limiter on the virtual-four ladder) and limiter fingering with satellites.
- Unit tests assert, without a GPU, the maths row: zero film gives the bare substrate; for n = 1.47 over a lower-index substrate the first reflection peak at 550 nm and normal incidence is at d = 93.54 nm; h halves when t is four times as long and grows by √2 when s doubles. Any departure (the branch stops the film at 300 nm after 2.25 s) is logged in the handover.
- Recognisable parts: the liquid-metal drop with a visible oil-film sheen, the tach as a thread of the same metal, eleven sessile beads that coalesce into one bar at the shift point, the gear on a clear boss at the drop's heart.
- Cockpit view only, inside the 1440×560 envelope.
- The rest: [CLUSTER_PROMPT.md](../../../../../program/phases/07-cluster-factory/CLUSTER_PROMPT.md) "Exit criteria".

## Where things are

| What | Path | Today |
|---|---|---|
| Research note | `RESEARCH.md` on branch `claude/project-thread-nrluim` | written 2026-11-28, extended 2026-11-29; not on `main` |
| Handover (draft) | `HANDOVER.md` on the branch | direction check v3 and six panel seats recorded; checker not run |
| Brief | [spec.md](spec.md) (CATALOG wins) | the branch's copy was refreshed on 2026-11-29 |
| Physics and tests | `physics.rs` on the branch | not on `main` |
| Sources list | Google Drive `kinetic_liquid_metal\references\SOURCES.md` | none recorded (research scout, v3 panel); Drive not mounted on 2026-12-01 |
| Reference photos and research figures | `D:\FH6\dashes\kinetic_liquid_metal\research\` | copies of the module docs of both branches; the five research figures are not there |
| Penpot page | `07 · KineticLiquidMetal`, IDs in the branch's `README.md` and in [SKILLS.md](SKILLS.md) | blob boards v2 (4 states + motion notes) |
| Board exports | Drive `kinetic_liquid_metal/boards/blob_v2/`; `D:\FH6\dashes\kinetic_liquid_metal\boards\` | D: folder empty |
| 4K masters | `D:\FH6\dashes\kinetic_liquid_metal\masters\` (Google Drive is the fallback) | asset-forge outputs and branch runtime files copied 2026-12-01 |
| Runtime assets | [assets/clusters/kinetic_liquid_metal/](../../../../../assets/clusters/kinetic_liquid_metal/) | `prebuild/` on `main`; `track.png` and `ASSETS.md` on the branch only |
| Prebuild kit | [prebuild/manifest.json](../../../../../assets/clusters/kinetic_liquid_metal/prebuild/manifest.json) | 8 computed items |
| Recipe | [kinetic_liquid_metal.rs](../../../../../tools/asset-forge/src/recipes/kinetic_liquid_metal.rs) | empty body on `main`; the track recipe is on the branch |
| Ledger rows | [assets/ASSETS.md](../../../../../assets/ASSETS.md) | 11 prebuild rows |
| Telemetry matrix row | [TELEMETRY_USAGE_MATRIX.md](../../../../../docs/TELEMETRY_USAGE_MATRIX.md) | scaffold row on `main`: `rpm`, `max_rpm`, `gear`, `speed`; the branch has its own row |
| Goldens | `tests/golden/images/KineticLiquidMetal_0{1..4}_*.png` | 4 files of the scaffold frame |
| Golden copies | `D:\FH6\dashes\kinetic_liquid_metal\renders\goldens-main\` | the same 4 scaffold goldens |
| Review renders | branch worktree `mockups/KineticLiquidMetal/` (v3, 2026-11-29); `D:\FH6\dashes\kinetic_liquid_metal\renders\` | copied 2026-12-01 |
| Orchestrator findings | `D:\FH6\dashes\kinetic_liquid_metal\ORCH_FINDINGS.md` | 5 findings, 2026-12-01 |
