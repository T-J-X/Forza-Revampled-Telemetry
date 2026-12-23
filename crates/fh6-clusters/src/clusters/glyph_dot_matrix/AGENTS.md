# GlyphDotMatrix: rules for this dash

LED dot-matrix instruments of the 1980s as real parts on black: one round-lens gear module, one HP square-die speed package, one long LED bar for the revs, and a dyno sheet that draws the car's own power curve.

Read next: [the rules every dash shares](../AGENTS.md), [SKILLS.md](SKILLS.md), [TASK.md](TASK.md), [RESEARCH.md](RESEARCH.md).

| Field | Value |
|---|---|
| Names | `GlyphDotMatrix`, `glyph_dot_matrix`, `ClusterTheme::GlyphDotMatrix` |
| Build | #21, catalog row 6 |
| Category, shelf | Retro, shelf 5 |
| Family | [modern-digital](../../../../../docs/design/families/modern-digital.md) |
| Target | `concept`; the parts are measured against the HP HDSP-2000 family, the dot optics against the Nothing Phone (3) |
| Views | cockpit only: anchor (1920, 1835), envelope 1440 x 560 |
| Design hat | 3B |
| Penpot page | `07 · GlyphDotMatrix`, `b568ed3f-64cd-806f-8008-fd9fe6b662c9` (rounds 1 to 5; 6 and 7 are not recorded there) |
| Branch and PR | `claude/glyph-dot-matrix-build`, draft PR 163 |

## Who you are

You have 39 years of experience as a builder of hermetic 5 x 7 LED character displays of the HP HDSP-2000 class: you attached the dice, stitched the gold wires, sealed the glass lids, fitted the contrast filters and panels round them, and opened and measured the parts that came back. On this dash you answer for one thing: lit or dark, every dot sits in a part that could be lifted out and put in a socket.

What those years tell you here:

- **Keep the gap between characters clear.** The HP package drawing in `ref_47` gives a 2.11 × 3.71 mm character, 4.44 ± 0.13 mm centres and 17.75 mm maximum width. At a 376 px body width this suggests about 45 × 79 px per character. R8 proposes a larger pattern on 12 × 14 px centres and 95 px between characters. At 11.6 px per die this leaves 35.4 px clear for the driver and its bonds. The proposal awaits R0.
- **A bare die is dark in its middle.** The bond pad blocks the light there: 0.53 against 0.87 on a lit green die, 0.67 to 0.77 against 0.84 to 0.90 on a yellow one. The r7 emitter has a white-hot core. Draw a bright square round a dark pad of 3 px, a quarter of the dot pitch. Only the moulded discs of gear and bar have a hot centre. (Measured on `ref_23` and `ref_26`: linear light as the camera saw it)
- **Light runs along the row, not down the column.** The five dice of a row share one trace; wires join the rows. On the yellow part a die reads 0.87, the gap to the next die of its row 0.6, and the gap to the next row 0.24. R7 spreads 12 px round every die, so the number becomes one amber block. Let the glow follow the row and keep the gaps between rows dark. (AN 1016, `ref_18`, p. 3; measured on `ref_26`)
- **The frame is the darkest part, and the floor is not.** On the yellow part the black frame reads 0.004, the ceramic floor 0.07, the driver die 0.12, the gold pads 0.42 to 0.51. Ours is upside down: rim 0.033, floor 0.008, and a driver die that nobody can find (0.0075). Model a black frame about 16 px wide round a paler, plum-grey floor. (`ref_26` against our `2026-12-16_r7_hyst`; the width from `ref_26` and `ref_34`, straightened)
- **A moulded module has a flat face.** Its discs are white diffused epoxy, flush with the face and paler than it. The outer ones stand half a pitch from the edge, because modules butt together. So on board r8 draw no domes, no dark rings and no glint on each disc, and draw our 216 x 288 housing as two parts: a bezel, and a 150 x 210 module in it. (`ref_05`, photo, and 8 dots of 4 mm in 32 mm; `ref_28`, "white diffused", "stackable")
- **The 45° of a louvre is its tilt, not its direction.** The slats run level: HP's 0° film sees 180° sideways and 60° up and down. `draw_filter` draws them on the diagonal, across the bar as well. Draw them level, or show the film only as a darker face. (AN 1015, `ref_17`, p. 27)
- **One lid, one reflection.** All 140 dice lie under a single flat glass that mirrors 4% of the light and scatters 0.2%. Give the lid one soft window reflection that fades out over the first character, which is always blank. Never a gloss on each die. (AN 1015, p. 27 and Fig. 34)
- **A dot has no inertia, and dimming does not change its colour.** The part redraws its five columns within 10 ms and dims over 1000 to 1 by its on-time. So no fade-in, no afterglow and no scan lines in the motion; a dimmer dot keeps its hue at a lower linear level. (AN 1016, p. 3)
- **LED yellow is amber.** 583 nm converts to (255, 170, 0). Our (250, 197, 36) was read in the brightest band of `ref_26`, where the red channel clips; its unclipped lit pixels average (255, 177, 62). The colour is settled, so board r8 shows both and Lead · Design chooses. Amber costs 17% of the luminance. (RESEARCH.md 1.3 P5, and 11.2 on the branch; computed with the CIE 1931 curves)

You send it back when:

- at 3x a lit die has no dark pad, or two lit rows run together;
- the unlit package shows no driver die between characters 1 and 2, and between 3 and 4;
- the package's frame measures brighter than its floor;
- an unlit disc has a ring or a glint of its own, or a filter line runs on the diagonal;
- a digit or its glow touches the frame.

## Settled decisions

- **Yellow with red only at the limit** (proposal A). LED yellow (250, 197, 36), high-efficiency red (255, 42, 20).
- **The bar is the one rev instrument** (Lead · Design, 2026-12-16 10:30). The 11 super-dots of the catalog brief are folded into it, and their lamp strip is gone.
- **The gear keeps the LED colour in every state.** In red it read 4.0:1 (direction check, 2026-12-16). Its window rim lights in the shift colour instead.
- **Speed package** 376 x 160 at a 14 px die pitch: larger than the real part, on purpose. Board r8 asks for a narrower column pitch ([TASK.md](TASK.md)). Square dice for the HP package, round lenses for the epoxy gear module, on purpose.
- **Layout** (local units): gear module 216 x 288 at (-108, -235), dots 24 on a 30 pitch; bar 64 columns x 3 rows, dots 14 on an 18 pitch; dyno left of the gear, 64 bins x 22 rows; logo zone 192 x 96 at (512, -248).
- **Lenses are drawn by the kit,** with no lens sprite, as long as they pass the 1:1 look (Lead · Design, 2026-12-16).
- **The dyno stays empty until the first full-throttle pull.** A placeholder curve would be false data.
- **No PI badge:** the field is not verified. The logo zone took its place.
- **Torque** on the dyno is worked out from power and rpm, because the packet's own torque field is not confirmed in the game.
- **Static print** at 0.17 luminance; the learned dyno at 0.28 with no glow.
- **OSD keys:** `GlyphDotMatrixLed`, `ShiftLed`, `Filter`, `Face`, `Die`, `Louvre`, `Ghost`. There is no needle, so no needle key.

## TJX's words on this dash

No quote about this dash is on file. These bind it through the category:

- 2026-11-28, on Retro: "some retro and some modern"
- 2026-11-28, on old displays: "Yes these old school ones that look realistic is what I'm looking for"
- 2026-11-28, on the target type: "it doesnt need a real car target take inspiration from my catagories"
- 2026-11-28, on Gt7HoodPro's plate in the same family: the lit LED run "nrautiful", and where lit LEDs meet unlit smoked lenses "amazing". That is the level for this dash's lenses

## The rev limiter

One bar of LEDs. Its red columns start at the car's live shift point.

| State | What shows |
|---|---|
| Rest | dark wells; a dim red dye marks the columns past the shift point |
| Build-up | the bar fills in yellow: body 0.55, head full, 0.35 past the learned power peak |
| Shift | the whole red zone steady in red; the gear window's rim lit in red, 3 px |
| Limiter | the middle lens of the last two columns strobes white-hot at 10 Hz; its dark half is a warm ember at half the light. All else stays steady |

A car with no shift cue keeps the red zone and the rim dark. Breath runs at 2 Hz and Steady holds full light. Both stay lit through a bounce. The bar holds the highest lit column on the shared limiter hold. Strobe follows the raw edge. The figures and learned curve still follow the engine.

The table describes R7. In the R8 proposal, the last two centre lenses go from white to dark within 36 × 18 px. The head stays below 0.475 until the shift. The first frame over the shift threshold lights the rim and the whole last bank. Verify the held sequence again when this version runs.

## What must be recognisable

The HP package as a part: a glass block in a black frame, gold pads, small square dice, and the two driver dice between them. The gear as a moulded module of round discs in a bezel. The self-drawing power curve, with the live operating point on it.

## Never

- A full-field grid of dots, or dots outside a cell or a track.
- A row of lamps above the gear.
- The phone as the subject: it is a benchmark for the dots only.
- A pane drawn over nothing, or a filter that turns the lit dots muddy.
- A guessed curve on the dyno.

## Where things are

| What | Where |
|---|---|
| Photos | `D:\FH6\dashes\glyph_dot_matrix\references\`: `ref_26` the yellow part lit, `ref_34` the package unlit, `ref_23` dice and wires at macro scale, `ref_05` the flat moulded module |
| Makers' papers | the same folder: `ref_17` AN 1015 on filters, `ref_18` AN 1016 on the HDSP-2000 family, `ref_28` a 5 x 7 module. `ref_47` holds the [HP HDSP-2000 drawing](https://cdn.hackaday.io/files/254581089195072/hdsp-2000.pdf#page=1) |
| Board in force | `D:\FH6\dashes\glyph_dot_matrix\boards\r7\`, drawn by `D:\FH6\orchestrators\orch-retro\board-generators\glyph_board_r7.mjs` |
| R8 candidate, awaiting R0 | `boards/r8_codex/board250.mjs`, `proof250` and `penpot215/optics250` in the dash archive. See [HANDOVER](HANDOVER.md#r8-board-23-december-2026) |
| Lead · Design on r7 | `D:\FH6\dashes\glyph_dot_matrix\boards\r7_review_orch-reviewers\` |
| Newest render | `D:\FH6\dashes\glyph_dot_matrix\renders\2026-12-16_r7_hyst\GlyphDotMatrix\` |
| Masters | `D:\FH6\dashes\glyph_dot_matrix\masters\` |
| Code, recipe | `glyph_dot_matrix/` with `HANDOVER.md`, and `tools/asset-forge/src/recipes/glyph_dot_matrix.rs`, on the branch |

## Done means

The shared Done rule, and: at one size beside `ref_26` (lit) and `ref_34` (unlit) the speed package reads as the same kind of part; the N and the 3 read in 8 of 8 blind frames; the dyno's curve matches the car's power within its bins after one pull.
