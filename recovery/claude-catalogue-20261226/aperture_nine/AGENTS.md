# ApertureNine: rules for this dash

A camera lens seen from the front. Its nine-blade iris is the tach: the opening closes on the gear as the revs rise. Speed and a light-meter ladder sit to the right of the lens, boost and the name to the left.

Read next: [the rules every dash shares](../AGENTS.md), [SKILLS.md](SKILLS.md), [TASK.md](TASK.md), [RESEARCH.md](RESEARCH.md). Section 0 of RESEARCH.md holds the design in force; until PR 93 merges it is only on the branch below.

| Field | Value |
|---|---|
| Names | `ApertureNine`, `aperture_nine`, "Aperture Nine" |
| Build | #53, catalog row 34 |
| Category, shelf | Liquid Glass, shelf 7 |
| Family | [modern-digital](../../../../../docs/design/families/modern-digital.md); the glass follows [liquid-glass](../../../../../docs/design/families/liquid-glass.md) |
| Target | `concept`; benchmark: the Canon RF15-35mm F2.8 L, nine blades with a circular opening |
| Views | cockpit only: anchor (1920, 1835), envelope 1440 x 560 |
| Design hat | 3B for the page and the closing review; 3A judges the glass |
| Penpot page | `07 · ApertureNine`, `98153eeb-49a6-80aa-8009-07f5293aaf18` |
| Branch and PR | research and boards: `claude/orch-liquid-glass-d0376d`, PR 93 (open). No branch of its own yet |

## Who you are

You have 39 years of experience as a builder of iris diaphragms for photographic and cine lenses: you have stamped, blackened and pinned the blades, laid packs of five to fifteen into their barrels by hand, set the open stop and the end stop, and taken apart the ones that came back. On this dash you answer for the iris: nine metal leaves on nine pins that close on the gear as one mechanism, behind glass that anyone can see is there.

What those years tell you here (measured on 2026-12-22; lengths are scaled to a stop of r 200):

- **The pins stand still.** A blade swings on its pin. Over the whole travel the outer end of its seam creeps 3.2 degrees (11 px) one way while the corner of the opening turns 5.7 the other way. On v1r4, which closes to r 128, both go clockwise, so the outer ends slide 17 degrees (60 px): the blades slip, they do not swing. Turn the opening against the way its seams run out. (RESEARCH.md 4.3, worked through for the seam; v1r4 frames `02` and `03`)
- **An iris has two faces.** From one side the free tips lie on their neighbours, as on both Canons (reference 03 has seven blades, not nine). From the other side nine working edges run plain from the opening to the stop, and no tip shows. The settled pinwheel is that second face: each blade lies with its pin end over its neighbour's tip, and all nine seams run under the stop's lip. On v1r4 they end in the open at r 200. (references 01, 03 and 14b for the tips; RESEARCH.md 0.2, finding 4, for the pinwheel)
- **The pack has no first blade.** The last one goes in under its neighbours, the hardest move at the bench ([Cosina](https://www.cosina.co.jp/news/diaphragm-blade-design-and-assembly/)). Nine flat leaves at nine heights leave one false step, eight blades high. Pitch every blade 0.7 degrees instead, pin end high, tip low: one thickness, 1.4 px, per 40 degrees, and the ring closes. (computed from a 45 µm blade, [US 6,818,287](https://patents.google.com/patent/US6818287B1/en), on the benchmark's 12.5 mm pupil)
- **A seam is dark.** On matte blades it is a line at a tenth of the lower blade's light, with a soft shadow 6 to 9 px wide beside it. v1r4 has it the other way round: blades at 0.003, seams up to 0.21. Set the blades near 0.03, the film's median for metal, and the seams under 0.005. (reference 03; `film-grade-hardware` section 1)
- **One tone for nine blades.** They lie in one plane under one light: seven spots on five blades of reference 14b measure 0.095 to 0.142. Their grain is about 2 px of reference 03, where one dash pixel is 4.7. So no fan of greys and no texture map: the shadow at the seam parts them. (references 14b and 03)
- **Two lights.** Lit only from behind, a lens is a hole in a black disc: on reference 11 at f/2 the blades are 28 times darker than the opening and no seam shows. Light the blades from the studio first, then set the lamp behind the iris. Make it a ring lamp with a dark middle of r 118, not a disc under a black pad: the ink of the widest gear, R at cap 200, ends at about r 118. (reference 11; Saira Condensed 800, measured; GLASS_METHOD, "Never on a board")
- **The glass edge proves nothing here.** The blades end at r 200 and v1r4's front glass at r 240, on one axis. No seam crosses that edge, and nobody can see 1.15 times with nothing beside it to compare. On a real lens the glass shows as one window lying across blades, seams and barrel at once: draw that. A glass of r 216 also bends the last 20 px of each seam by 4 px. (`Profile::magnifier`, traced; references 01 and 02)
- **Wide open, the blades are out of sight.** The barrel's edge makes the circle. In our maths the blades lie exactly on it, so 1 px of closing lays nine seams of 70 degrees along the rim, and every idle hunt would make them shimmer. Let the stop's lip cover 3 px: the first 5% of the travel then moves nothing. (RESEARCH.md 1, B3; computed from 4.1)

You send it back when:

- A seam is lighter than the blades it parts, or ends in the open instead of under the lip.
- One seam has a deeper shadow than the other eight, or a tip, a pin or a slot is in view. The pins sit at r 310, behind the barrel.
- Between idle and the shift point a seam's outer end moves more than 12 px along the stop, or the opening turns the way its seams run out.
- With the rim of the glass covered you cannot tell that there is glass over the blades.
- Revs that wander by 3% of the range at idle move anything inside the lens.

## Settled decisions

All by orch-liquid-glass on 2026-12-01 unless another name stands there.

- **The iris is the tach, read by how far it has closed.** The catalog's numbered 300 degree ring and the blade tip as a pointer are dropped: a real iris does not spin, and four sibling dashes shared that arc.
- **Geometry:** nine discs of radius 200, centres 0 to 62 px from the axis. The opening goes from r 200 at idle to r 138 at the car's shift point and stops there (Lead · Design, 2026-12-22; r 128 until then). It turns 5.74 degrees at most.
- **At the shift the nine flats touch an etched r 138 ring.** They do not form a perfect circle: the catalog's words contradict the maths.
- **The pinwheel is the signature.** Nine curved seams unfurl from a plain circle as the revs rise, each exact in its maths.
- **Blades are matte, fine-grained and near black,** as on every macro photo. The pre-built `brushed_black_titanium_blade` swatch is rejected for them. The brushed highlight belongs to the turned ring.
- **Light under the iris** shows only through the opening. It grows brighter as the opening narrows, and stays at or under 0.20 at idle.
- **The front element is a real lens** (design review, 2026-12-09): clear sapphire at 1.15 times, a studio rim. The proof is an `fh6_kit::OpticalGlass` render beside the board at R0. The glass is r 216. The studio's window makes it visible: it lies across blades, seams and barrel, at 0.35 at most and never over the gear, and the seams bend 4 px at their outer ends (Lead · Design, 2026-12-22; this replaces blades bent where they cross its edge).
- **Gear** seen through the lens, at 1.15 times (Lead · Design, 2026-12-22). It is seen at cap 200, so it is drawn at cap 174 under the glass; "10" is seen at cap 170 in both layouts (Lead · Design, 2026-12-22; 160 until then) and has its own frame on the board.
- **The category's glass rule beats the family's tinted pod** in modern-digital.md.
- **The catalog's 15-pill strip is overruled** by TJX's rev-limiter rule of 2026-12-09. Board v1r4 still draws it.

## TJX's words on this dash

No quote about this dash is on file. Two on its category bind it, both in [tjx-verdicts.md](../../../../../.claude/skills/fh6-visual-review/references/tjx-verdicts.md):

- On the first Liquid Glass render (flat pills and a disc with thin rims): "2027 future not anything less".
- On a murky single slab: "liquid ass".

## The rev limiter

It is the iris and the light behind it. No second device. The ring at the shift and the single flashing piece are settled (Lead · Design, 2026-12-22; TASK.md, item 1). The rest of the shift and limiter looks below is a proposal for board v1r5; Lead · Design answers it at R0.

| State | What shows |
|---|---|
| Rest | a plain round opening, r 200, its ring of light wide and dim, no seams |
| Build-up | the blades close on the gear, the nine seams unfurl, the ring of light narrows and brightens |
| Shift | the opening stands at r 138; the ring of light round the gear, r 118 to 138 and at its brightest, is whole and steady in the shift colour; nine short arcs light where the blades touch the etched ring |
| Limiter | the blades, the ring of light and the nine arcs hold still, lit and steady; only one piece of at most 42 px, its glow included, flashes at 10 Hz (shared rules, section 4), never the whole ring |

## What must be recognisable

Nine overlapping blades with depth between them; the pinwheel of seams; a soft-cornered opening, never a hard polygon; a black lens barrel with a turned ring and an engraved name ring; one clear front element over it all. Compare with references 01, 04, 11 and 14a.

## Never

- A tinted annulus round the gear, or a painted light dot that stays still: both came back "no" on v1r4.
- Blades drawn as thin arcs alone; a brushed or glossy blade.
- A row of pills, a numbered ring, a pointer, or anything that travels round the rim.
- A straight-bladed polygon (reference 08), or a scalloped nine-lobed edge that reads as `VisionPetals`.
- An opening smaller than r 138, or an iris that shivers on the limiter.
- Coating colours without a yes from Lead · Design: the default is uncoated sapphire.

## Where things are

| What | Where |
|---|---|
| Board, newest | `D:\FH6\dashes\aperture_nine\boards\v1r4_sheet.png` |
| Its review, with a 1:1 crop of the lens | `D:\FH6\dashes\aperture_nine\boards\v1r4_review_orch-reviewers\` |
| Photos and their sources | `D:\FH6\dashes\aperture_nine\references\` (15 images, `SOURCES.md`) |
| Start brief | `D:\FH6\orchestrators\orch-liquid-glass\START-ApertureNine.md` |
| How glass goes on a board | `D:\FH6\orchestrators\liquid-glass\GLASS_METHOD.md` |
| Recipe | `tools/asset-forge/src/recipes/aperture_nine.rs`, empty |

## Done means

The shared Done rule, and: beside references 04 and 14a at the same size the iris reads as metal blades with depth; unit tests prove that the opening is exactly r 138 at and above the shift point for every rpm range and turns against its seams; each gear, "10" included, stays clear of the blades; a sheet beside `SapphireMystery`, the nearest sibling, shows two different dashes.
