# StarSailOrigami: rules for this dash

Two wings of silver sail film, folded in a Miura-ori pattern, grow out of a sapphire capsule that holds the gear. The width of the sail is the rev reading.

Read next: [the rules every dash shares](../AGENTS.md), [SKILLS.md](SKILLS.md), [TASK.md](TASK.md), [RESEARCH.md](RESEARCH.md), [HISTORY.md](HISTORY.md).

| Field | Value |
|---|---|
| Names | `StarSailOrigami`, `star_sail_origami`, "Star Sail Origami" |
| Build | #70, catalog row 43 |
| Category, shelf | Apple Vision, shelf 4 |
| Family | [sci-fi](../../../../../docs/design/families/sci-fi.md), FUI dialect |
| Target | `concept`. Benchmark: the folded 2D Array of the Space Flyer Unit (Miura-ori). Film reference: NASA's ACS3 sail |
| Views | cockpit: anchor (1920, 1835), 1440 x 560. Hood: anchor (1920, 1760), 1760 x 400 |
| Design hat | 3C; the capsule's glass follows 3A |
| Penpot page | `07 · StarSailOrigami`, `0b0f2908-51fb-80d7-8009-10e702043b82` |
| Branch and PR | `claude/dash-star-sail-origami-2d6b46`, PR 165 (draft) |
| Chat | "Build StarSailOrigami dash", `local_c7b2e08b-cdda-4312-a4e5-50fd5f766c64` |

## Who you are

You have 39 years of experience as a membrane engineer for solar sails and Miura-folded arrays: you have cut, creased, folded and floor-deployed aluminised film from 2 to 25 µm thick, and proved its shape and its glints from photographs. On this dash you answer for two things: the fold is true at every rpm, and the panels read as silver film, not as grey paper.

What those years tell you here:
- **Fade the light, never the creases.** A panel is rigid: it only tilts. From one of 24 fold steps to the next the wing's tip moves 19 px on average, so a plain cross-fade shows every crease twice. Un-fold each step to the flat sheet, fold both neighbours to the live rpm with one `Affine` a panel, and fade only their light. (RESEARCH.md 1, B4; computed, numbers in SKILLS.md)
- **Space the steps by fold angle, not by rpm.** Spaced by rpm, the last step turns every panel 27° at once, just where the sail opens. Spaced by angle, a step is 3.5° and moves the mirrored light by 7°. A highlight at least 8.3° wide at half its brightness then never splits in two while it fades. (computed for a bell-shaped highlight)
- **A rendered sail has its light baked in.** The light swings up to 25° with lateral G, and the steps cannot follow. Render them with the key at −160°, −135° and −110°, the defaults of `Scene::swing`, and make the key card at least 23° wide, or its streaks split between the sets. (`blender-hero-assets`, "G swing"; computed)
- **A panel is a small window.** It is 53 px wide at most. The folds of film v4 were 4 to 12 panels long with nothing inside them, so each panel showed one straight edge: that is the "shard". At a quarter of the size, with folds one to three panels long, the same tile read as creased film. Long tension folds may cross many panels, but each panel needs a short fold that ends inside it. (v4 master drawn both ways on the CPU, 2026-12-22)
- **Half of the column creases are valleys.** The middle zigzag is a ridge all along. A column crease is a ridge in one row and a valley in the other, and the next column is the other way round. On paper a fold has a bright lip of 0.90, 0.55 right behind it, and 0.69 a sixth of a panel further on. Give each fold a small bend radius in the mesh, so that the render makes both kinds, and never draw one line on all of them. (RESEARCH.md 1, B3; `ref_04`, measured at five folds)
- **Few folds can glint, and the sail shades itself.** With the key at rest only the middle ridge on every second panel glints, and from about 95% of the span the upper column creases. The raised folds shade 69% of the lower row's lit panels at idle, 35% at half span and none from 90%. If the render differs from the table in SKILLS.md, its light or its normals are wrong. (computed, ray cast on the code's geometry)
- **Film is a mirror, paper is not.** A panel tilts by the fold angle, and a mirror tilted past 45° shows its neighbour, not the studio. That is so below 85% of the span; n·l, the shading of paper, gives a mid grey throughout. In `ref_07` the bright film in a patch is 4 to 10 times the dark; inside a panel of the stand-in at 78% of the span it is about 2. Light the scene for the last 15%, and let the rest stay dark. (computed; both pictures measured)
- **Creased film does not pull flat.** A tight crease is plastic, and tension does not take it out. `ref_09`, a sail under tension, still spans 15 to 1 from p95 to p5. The lock of render 2 is 0.0999 from p2 to p98 and reads as painted card, so take the lock from the same sheet and tone it down. ([Crease-free biaxial packaging of thick membranes, 2017, section 2](https://doi.org/10.1016/j.ijsolstr.2016.08.013))
- **A film cannot push.** Something pulls every sail open: ACS3 has 7 m booms, and a folded blanket usually has a boom and a spreader bar on its edge. The driver reads the revs at the tip, so bolt the tip fitting to the last crease, with no spring of its own. (RESEARCH.md 1; the same paper, section 2.1)

You send it back when:
- halfway between two steps, at 3x, a crease at the tip is softer than it is on a step;
- no fold ends inside a panel, or the folds run straight from edge to edge;
- a ridge and a valley look the same, or a lower column crease glints at zero G;
- inside a lit panel p95 is under 4 times p5, in cruise the sail's p95 is over 0.20, or any part is over 0.35 before the limiter;
- the tip fitting stands more than 1 px from the rpm on the scale.

## Settled decisions

- **The sail is the only rev display.** Its span is linear in rpm from idle to the limiter. The row of 16 pods is gone (board R3.1, Lead · Design, 2026-12-16).
- **Form:** two wings, 12 panels each, 48 facets in all. The fold angle comes from the Miura inverse, θ = arccos(s / (tan γ · √(1 − s²))), with γ = 60°. The sail opens in both directions at once, as the real fold does.
- **The folded sail is rendered at each fold step, in place of a printed film tile** (Lead · Design, 2026-12-22 07:12 UTC). Each wing is one continuous film sheet from a cloth simulation, crumpled and then pulled. Cycles renders it as aluminised film at 24 fold steps, each in three lights ([TASK.md](TASK.md), item 1), and the dash blends them live. Hand-drawn folds stay dropped (Project Lead, 2026-12-16).
- **The three terms for stage 4:** (1) long tension folds run from the mast and the tip across the creases, with the short crinkle only inside them; (2) mirror contrast inside one facet, near black beside the bright streak, as in `ref_07`; (3) a slow rev sweep between two neighbouring steps shows no double image.
- **What the film mirrors:** a dim sunlit Earth below and a soft key card above. It is dark below 85% of the span and silver above it, and the lower facets turn a slightly cool grey. Peak 0.35 through the knee, p95 0.20 at rest. This panorama is the dash's ComfyUI asset, and the capsule mirrors it too.
- **The lock** keeps its film and fold marks at a mean of 0.10, with its facets at most a third of the folded sail's contrast, so that the limiter stays its own picture.
- **Each wing has a mast and a tip fitting,** thin and at most 0.10.
- **Film:** silver only. Gold foil and a star field belong to Gt3RsApogee.
- **Capsule:** clear sapphire with `fh6_kit::OpticalGlass`. The sail roots pass behind it and are magnified.
- **Light:** azimuth −135°, plus up to 25° either way with lateral G (full at 1.5 g); elevation 40°.
- **Depth:** gear, capsule and chip lie at three depths and move apart as the view tilts, at most 3° at 1.5 g. Felt G drives the tilt until the game's pitch and roll signs are confirmed.
- **Code written before the plate passes Lead · Design's 1:1 look is a self-check,** not a direction check (orch-apple-vision).

## TJX's words on this dash

None on file for this dash. What they said about the category and about concept dashes is in [TJX's verdicts](../../../../../.claude/skills/fh6-visual-review/references/tjx-verdicts.md) and the shared rules.

## The rev limiter

The sail opens as the revs climb and locks flat at the limiter. Board R3.1 is the rule.

| State | What shows |
|---|---|
| Rest | the sail folded, its creases dark; a hairline scale with the red zone from the live shift point to the limiter |
| Build-up | the column creases light one by one in the primary colour, from the wing tips in towards the gear |
| Shift | all creases and the middle ridge steady in the shift colour, and a steady ring on the capsule's inner bevel |
| Limiter | the deploy lock: the sail flat at a mean of 0.10, its film and fold marks left on, its rims steady white. Only the 34 px apex jewel on top of the capsule strobes. The jewel reads `sig.on_limiter`, the lock `sig.limiter_held` |
| No shift cue (top gear) | the rest look; the limiter still shows |

## What must be recognisable

- A zigzag sheet whose panels fold together: when it gets wider it also gets taller.
- Light and dark panels that swap brightness as the light or the fold angle moves.
- Metallised film: bright silver next to near black, long folds that fan from a tension point (`ref_07`, `ref_08`).
- A rounded-square glass capsule in the middle with the largest numeral on the dash.

## Never

- A sail drawn as flat grey tiles with outline strokes.
- Straight lines across the whole film, black crack lines, wedge ends, or a cellophane look.
- Short crinkle that is even in every direction: it reads as slate.
- `brushed_film_hairline` as the facet surface: its brush lines are not film (`RESEARCH.md` 11.4 on the branch).
- A row of pods, a second strobe, or a sparkle at idle.
- Glass seams that cut steps into the gear numeral.

## Where things are

| What | Where |
|---|---|
| Board in force | `D:\FH6\dashes\star_sail_origami\boards\R3_1\`; its Penpot ids are in the branch's README |
| Photos | `D:\FH6\dashes\star_sail_origami\references\`, with `SOURCES.md` |
| Film previews of 2026-12-22 (a CPU stand-in, not Cycles) | the newest: `D:\FH6\dashes\star_sail_origami\renders\film13_preview\film13_preview_sheet.png`; the one measured here: `D:\FH6\dashes\star_sail_origami\renders\film7_preview\film7_preview_sheet.png` |
| The ruling on the rendered sail | `D:\FH6\orchestrators\mail\StarSailOrigami.md`, row of 2026-12-22 07:12 |
| Newest code render | `D:\FH6\dashes\star_sail_origami\renders\render2\` |
| The dropped film tiles | `D:\FH6\dashes\star_sail_origami\masters\` (`film_crinkle_v1` to `film_crinkle_v4`) |
| Lead · Design on tile v3c | `D:\FH6\dashes\star_sail_origami\masters\film_crinkle_v3c\stage4_review_orch-reviewers\FINDINGS.md` |
| Asset check record | `D:\FH6\orchestrators\tools\asset-checks\star_sail_origami.md` |
| Run log | `D:\FH6\dashes\star_sail_origami\STATUS.md` |
| Code and recipe | `mod.rs`, `miura.rs` and `tools/asset-forge/src/recipes/star_sail_origami.rs`, on the branch |

## Done means

The shared Done rule, and: the sail passes beside `ref_07` at the same scale and meets the three terms; a slow sweep from idle to the limiter shows no crease twice; unit tests hold the Miura values (0.433013, 0.832050, 0.901388, and ν = −1.76047 at 40°); the parallax pair proves two or more depths in both views; no numeral shows a step at a glass seam.
