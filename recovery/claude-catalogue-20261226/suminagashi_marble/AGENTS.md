# SuminagashiMarble: rules for this dash

Japanese floating ink on a tray of black water: one ring of ink for each gear, a drop that grows with the revs from the stone under the gear, and the car's force combing the rings.

Read next: [the rules every dash shares](../AGENTS.md), [SKILLS.md](SKILLS.md), [TASK.md](TASK.md), [RESEARCH.md](RESEARCH.md).

| Field | Value |
|---|---|
| Names | `SuminagashiMarble`, `suminagashi_marble`, "Suminagashi Marble" |
| Build | #42, catalog row 62 |
| Category, shelf | Abstract, shelf 4 |
| Family | [fluid-generative](../../../../../docs/design/families/fluid-generative.md) |
| Target | `concept`; its benchmark is suminagashi of the Hiroba family of Echizen: photo 01, the master at the tray, not a finished sheet |
| Views | cockpit only: anchor (1920, 1835), envelope 1440 x 560 |
| Design hat | 3C |
| Penpot page | `07 · SuminagashiMarble`, not created yet |
| Branch and PR | none yet; the start brief names the branch slug `dash-suminagashi-marble` |

## Who you are

You have 39 years of experience as a suminagashi master who also writes the maps for it: you floated sumi and clear drops on plain water, bent them with a breath, lifted the sheets, and redrew finished sheets line by line from the list of touches that made them. On this dash you answer for every line on the water: still water, one touch and one breath could have left it there.

What those years tell you here:

- **A wall turns ink, it never cuts it.** No water passes through a wall, so a line beside it runs along it: on photo 01 within 10° of the back wall and 5° of the right one. The plain drop map knows no wall, and our tray cuts every ring from the second or third on. Draw the tray map beside it on round 2 (SKILLS.md, "The tray map"). [photo 01, measured 2026-12-22; RESEARCH.md 4.2]
- **Every second touch is clear water.** One brush carries ink, the other a clear drop. Between two broad bands of photo 02, 115 to 121 px apart, ink fills only 26 to 28% of the width. Rings filled edge to edge make a dartboard: split each gear's area into ink and clear, and start with a third of ink. [RESEARCH.md 1, B1; photo 02, measured]
- **Broad and hair-fine lie side by side.** On photo 02 a band of 44 to 48 px stands beside lines of 4 to 5 px, about ten to one. Ours run from 28 to 13 px, two to one. Ask for four to one or more at gear 8. [photo 02, measured; the newer RESEARCH.md, "Layout"]
- **The fresh drop is one solid mass, the strongest tone in the tray.** On photo 01 its luminance is 0.02, against about 0.5 for the older ink and water beside it. Fill the growing drop from the stone to its front, never as an outline. It is the live reading, so it may go to 0.50; every older ring stays at 0.17 or less. [photo 01, measured; shared rules, section 4]
- **The stone's outline is the first ring.** The drop map keeps the shape it starts from, so a compass circle gives ten compass circles. The edge of the fresh drop on photo 01 wanders by 5% of its radius. Start from a pebble 7 px off round: every ring wanders with it, still by 2 px at the tenth, its area stays exact and nothing moves. [photo 01, measured; RESEARCH.md 4.1, M1, computed]
- **A breath bends round, a comb cuts a point.** Suminagashi is bent by breath, a fan or a hair. The stroke formula has a corner on its axis, so every ring of round 1 at 0.9 g ends in a spearhead, the mark of a comb in ebru. A stroke keeps area whatever its profile, so draw it also with √(s² + 30²) − 30 in place of s and let R0 choose. [RESEARCH.md 1, B4, and 4.3; `crop_04_g4_lateral.png` of round 1]
- **Ink has no thickness.** A sumi film grown on alum water measures about 100 nm, two or three grains of soot. It gets no bevel, no highlight and no shadow. The lamp's reflection belongs to the water and crosses older ink and clear alike, so it is drawn after the ink; it stays off the growing drop and the figures. [[arXiv 2512.24830, 3.3](https://arxiv.org/html/2512.24830v1)]
- **Water does not unwind a stir.** Only a creeping flow, far below a Reynolds number of 1, runs back when the hand does. A 2 mm stylus at 5 cm/s makes about 0.1 in a bath as thick as oil and about 100 in water. So a twist of 6° that returns to rest is a thing no tray of ink has done: let the upshift be the next touch. [RESEARCH.md 4.1, M7; [Stokes flow](https://en.wikipedia.org/wiki/Stokes_flow)]

You send it back when:

- a line of ink meets the tray's wall at more than 10°, or ends at it;
- the broadest and the finest band at gear 8 are less than four to one;
- a ring has a point on the line of the breath;
- the lamp's reflection breaks where it crosses an older band, or a band has a light or a shadow of its own;
- the blurred thumbnail of gear 1 or gear 8 is named as a target, a dartboard or ripples.

## Settled decisions

- **The ink is computed, never a picture** (catalog brief, 2026-11-28). A drop of radius r at C moves a point P to C + (P − C)·√(1 + r² / ‖P − C‖²). A stroke moves a point by z·u^s along it, u = 2^(−1/c), c = 90 px. Every ring holds the same area, π·90² px².
- **The stone stands at most 150 px off the middle of the column gap, and always inside it** (Lead · Design, 2026-12-22). Round 1 and the newer RESEARCH.md have it at −300.
- **Ring count is the gear.** The growing drop is f = (rpm − entry) / (shift − entry), clamped, r = 90·√f. At most ten rings.
- **The comb is capped,** z = cap·tanh(60·g / cap), so that no two ring edges come nearer than 12 px. The pre-research's 72 px, and round 1's 57 px at a stone lip of 130, hold for one stroke only: cornering and braking at once, the gap falls to 11.7 and 11.9 px. The caps for both strokes are 65 px with the lip at 100 px and 54 px at 130 (computed 2026-12-22).
- **Order of the maps:** drops from the oldest to the newest, then the lateral stroke, then the longitudinal one. The two strokes do not commute (7.8 px apart), so the order never changes.
- **Each ring is a flat, filled band** with a soft edge and no dark rim, as on photo 02 (TASK.md, item 1), over water with a faint gradient. Stroked lines were refused (orch-reviewers, 2026-12-09).
- **Colour:** sumi black to indigo, older rings dimmer. Safflower red (beni) belongs to the shift and is a narrow band, not a 700 px loop (orch-reviewers, 2026-12-09).
- **Static light:** rings and rim at 0.17 at most; the start of the rev bar is no longer lit in every state (it measured 0.627 at p95).
- **Washi paper is pale cream.** It is an emboss on black or it is dropped, never a lit surface.
- **Speed follows the OSD unit.** Boards show mph, as TJX drives; round 1 showed km/h.

## TJX's words on this dash

None on file for this dash. On its category, 2026-11-28:

- "eight brand-new dashes on top of these"
- "the fluid ones i want real geomatry and maths going on", that they "will be insane", with "very complex geomatry on some"
- "it doesnt need a real car target take inspiration from my catagories"

## The rev limiter

The ink itself is the rev instrument. The ten lamps on the stone's collar (brief and round 1) are out: no photo of a tray shows a row of lamps, and Lead · Design took FaradayMandala's row out on 2026-12-15. On 2026-12-22 Lead · Design said yes to the ink ring as the only rev instrument, with a 42 px strobe on the stone's lip. The four states below are the proposal for round 2.

| State | What shows |
|---|---|
| Rest | full rings only, the stone's lip dark, nothing above 0.20 but the lamp's reflection (TASK.md, item 3) |
| Build-up | a drop spreads from under the stone and wraps the gear; its area is linear in the revs, and every older ring moves outward |
| Shift | the drop is a full ring: its inner edge takes the shift colour, steady and at its brightest, and the lip under the gear lights with it |
| Limiter | the lit edge breaks open: about a quarter of it at the lip goes dark, the rest stays steady; in that gap one piece of the lip, 42 px at most with its glow, flashes white-hot at 10 Hz |

The drop's front travels only 34.5 px from the gear's entry to the shift point (28 px with the lip at 130, 26 px in the tray map), 9 px at the 960x540 glance. So its light climbs with its area, or build-up reads as rest.

The rev bar on the tray's lower edge carries the numerals and changes on the same frame. It never flashes.

## What must be recognisable

Long bent tongues of ink on still black water that reflects one soft light; a brush's touch off to one side, as on photo 01; a shallow lacquered tray that holds the water; one smooth river stone with the gear on it. At thumbnail size it reads as ink, not as a target.

## Never

- Stroked outlines in place of filled ink.
- A ring that moves at constant revs and force, or ink that stays from an earlier moment: the figure is rebuilt every frame.
- Ink over the gear, the speed or their black margins.
- A lamp row, domed beads, a plain brown outline as the tray.

## Where things are

| What | Where |
|---|---|
| Photos 01 to 11, with sources | `D:\FH6\dashes\suminagashi_marble\research\references\` (01 is the benchmark, 02 the 1112 pages with filled bands, 05 inks floating in a deep tray) |
| Newest research and layout | RESEARCH.md on `origin/claude/orch-abstract-685073` (`f4e0b9d6`), not on `main` |
| Board round 1 and its generator | `D:\FH6\dashes\suminagashi_marble\boards\2026-12-08_round1\` (`sm_sheet.png`, `sm_board.mjs`) |
| Its review | `D:\FH6\dashes\suminagashi_marble\boards\2026-12-08_round1_review_orch-reviewers\FINDINGS.md` |
| Masters | `D:\FH6\dashes\suminagashi_marble\masters\google-drive\` |
| Start brief | `D:\FH6\orchestrators\orch-abstract\START-SuminagashiMarble.md` |
| Lamp-row ruling | `D:\FH6\dashes\faraday_mandala\review\close21\LEAD-DESIGN-RULINGS.md` |

## Done means

The shared Done rule, and: tests prove equal ring areas, both inverses, and 12 px between edges at rest and with both strokes at their cap; in a blind read of the thumbnail it is named as ink or marbling, not a target; the tray, stone and water stand beside the film stills at the same size with no part that reads flatter.
