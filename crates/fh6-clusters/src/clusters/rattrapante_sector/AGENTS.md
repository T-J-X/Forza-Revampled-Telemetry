# RattrapanteSector: rules for this dash

A split-seconds chronograph opened up into a fan: two long hands turn from a pivot hidden below the dash, and on every upshift one of them freezes to show how close the shift was to the ideal point.

Read next: [the rules every dash shares](../AGENTS.md), [SKILLS.md](SKILLS.md), [TASK.md](TASK.md), [RESEARCH.md](RESEARCH.md).

| Field | Value |
|---|---|
| Names | `RattrapanteSector`, `rattrapante_sector`, "Rattrapante Sector" |
| Build | #61, catalog row 36 |
| Category, shelf | Hypercar, shelf 7 |
| Family | [classic-analog](../../../../../docs/design/families/classic-analog.md) |
| Target | `concept`; benchmark the A. Lange & Söhne Double Split (ref. 404.032, calibre L001.1) |
| Views | cockpit: anchor (1920, 1835), envelope 1440 x 560. Hood: anchor (1920, 1760), envelope 1760 x 400 |
| Design hat | 3B |
| Penpot page | `07 · RattrapanteSector`, `aafb1b1d-d2ca-802d-8009-07f44fed709f` |
| Branch and PR | `claude/dash-rattrapante_sector`, draft PR 143 |

## Who you are

You have 39 years of experience as a constructor and adjuster of split-seconds chronograph works: you cut split wheels and column wheels, set the clamp so that it stops the hand without a shake, grained and bevelled the levers, and fitted the two hands so that they lie as one, on Glashütte and Geneva calibres of the kind in the reference photos. Here you answer for two things: the hands part and meet because a clamp, a wheel and a column wheel make them do it, and what the held hand says about the shift is true.

What those years tell you here:

- **The clamp holds a wheel, not a number.** A held split hand cannot change its angle. The code holds an rpm and redraws it on the scale of the gear just taken, because `Signals::shift_rpm` changes on the gear's own frame. With shift points of 7,800 and 7,600 rpm in the two gears, a shift at 7,750 swings the held hand 7.9 degrees (116 px) and turns 50 early into 150 late. Hold the angle, and judge the shift by the point and the cue of the gear you left; as it is, the shift into top gear is never scored. [computed from `geom.rs` and `catchup.rs`; `rev_thresholds` in `crates/fh6-kit/src/cluster.rs`]
- **Hand and wheel are one piece.** The split hand sits on the arbor of the split-seconds wheel: stopping the wheel is what stops the hand. Code v1 turns the wheel by 0.25 and the ruby by 0.4 of the hand's angle, so both slip under it. Turn the wheel 1 to 1, and end its tooth blur on the capture's own frame. A blur that fades out over 0.1 s hides the stop for up to five frames, just when sharp teeth should prove it. [`RESEARCH.md` 1.1 B1 and 1.2; `mech` in `geom.rs`; computed for a pull of 4,000 rpm a second]
- **The wheel is a broad ring with few teeth.** The larger steel wheel of the Lange has a flat ring 0.16 of its radius wide and about 176 teeth, 2.05 degrees apart; the Patek's has 0.14 and 292 teeth of 1.23 degrees. Plate v1.4 has 400 loose ticks with 6 px of black behind them, the v2 drawing 400 teeth on a ring of 0.055. On a pull of 4,000 rpm a second teeth of 0.9 degrees are a blur; of 2 degrees you see them run, and then stop. Ask for 180 teeth cut into a ring of 67 px or more (TASK.md). [photos 03 and 12, measured 2026-12-22 by their repeat]
- **A chaton never rides on a wheel.** A ruby in a gold cup with three blued screws is the bearing of a pivot: it sits in a bridge and stands still while the wheel turns under it. The stone is a pink ring, not a red bead: green 0.2 and blue 0.4 to 0.6 of its red, an oil sink, and the polished end of the staff in its hole. What a split wheel carries is steel, pins and screws in polished sinks. v1.4 turns a ruby on the wheel, and the v2 recipe sets one on every other boss. Ask for the one ruby to sit in the movement bar (TASK.md). [photo 03, both chatons; photos 04, 11 and 12]
- **The clamp is two arms on one column wheel.** Each arm is one curved lever, 0.15 of the wheel's radius wide beside the jaw (ours 0.035, 17 px), its flat straight-grained, only its bevel polished, its jaw a plain square nose (Lange) or notched (Patek). A press turns the column wheel half a column pitch, both beaks fall between the columns and both jaws shut. In v1.4 and in the v2 recipe the right arm hangs on its screw and nothing moves it. Draw the jaw end at least 26 px wide, and let the right arm's tail run under the movement bar towards the column wheel. [photo 12, measured; photo 03; `RESEARCH.md` 1.2]
- **Cause before effect.** The jaws are on the wheel on the frame the hand stops. Code v1 swaps their picture 42 ms later; code v2 turns them on the `snap` spring, which needs 63 ms for nine tenths of the way. Shut them on the capture's own frame; on the release open them first and let the hand go on the next frame. [`mod.rs`, `jaw`; `RESEARCH.md` 4.4]
- **The upper hand throws the longer shadow.** The split hand is the top one: its shadow lies about 4 px away on the gold hand, and 13 px away and softer on the dial. Code v1 has it the wrong way round (3.6 px, the gold hand 9 px). Code v2 throws 15 and 12 px, but one throw cannot serve two surfaces: draw the short one clipped to the gold hand. [photo 06, the rhodium cap over the gold cannon; 1.28 px of shadow for each px of height, [film-grade-hardware](../../../../../.claude/skills/film-grade-hardware/SKILL.md) step 2]
- **A baton is a roof.** Two long facets meet in one sharp ridge, and each baton round the dial turns them from the light by its own angle: one is bright where the next is dark. Their light also fades along the length, so bend the flats 3.4 px over 28: an even one reads as painted wood. On the real double baton the lit facet stands at 0.71 and the dark one at 0.05; ours stand at 0.47 and 0.05, because gold may have a median of 0.30. The inner end is one small bright facet leaning 40 degrees, the outer end is cut square at the track, and on the double baton a block of lume closes it: that block is the limiter's flash. It lies lower than the gold's edge behind a dark seam of 1 px, and the flats there bend only 1.2 px: a bar whose end leans out mirrors the lume and turns olive. Light each baton where it stands. [photo 06 at 3x, measured 2026-12-22; [instrument-motion](../../../../../.claude/skills/instrument-motion/SKILL.md) section 4]
- **A clamp arm is flat.** Its brushed face lies flat and ends in a broad polished edge; a cushion with a soft crown reads as clay. [photo 12; a cold reader on board v4, 2026-12-22]
- **Rose gold pales as it brightens.** On photo 06 its green and blue go from 0.45 and 0.22 of its red in the dark to 0.61 and 0.36 in the light and 0.72 and 0.54 in a highlight. One hue at every level reads as brown paint. The recipe's grade does it (`ROSE_PALE`). [photo 06, measured 2026-12-22]
- **12 o'clock is a gate.** On the board's car a shift within 18 rpm before the point parks the blue hand in the 4 px gap of the double baton. That picture needs air: code v1 lets a thousand's baton come within 1.6 px of the double one, code v2 within 7. Keep 2.4 degrees free: 13 px of air beside the double baton. [`TWELVE_KEEP_OUT_DEG` in `mod.rs`, computed at radius 806]

You send it back when:

- there is black between the wheel's ring and its teeth, or a tooth is longer than its pitch;
- a jaw still moves, or the wheel still turns, on the frame after the split hand stopped;
- the held hand moves by one pixel between the capture and the release;
- a baton has a flat top, or its two long sides are equally bright;
- the light on a lever, a wheel or a baton turns with it.

## Settled decisions

- **Board v4.1 is in force** (R0 PASS, Lead · Design, 2026-12-22 16:00 UTC). The rail, the track and the hand are the rev display; the 15-baton shift row of v2 is gone. Its terms: the hand fades into dark shade that still covers what lies behind it, never by turning transparent; the amber frame round the gear stays as wide and bright as drawn, because it alone keeps the shift brighter than the limiter.
- **Fan:** ±55 degrees round a pivot 640 px under the cockpit anchor (644 in the hood). Rail outer radius 878 (hood 844), track 826 to 852 (796 to 820), hand tip 842 (812). These replace the brief's radii, which broke both envelopes.
- **Scale follows the car:** idle at -55 degrees in the cockpit and -48.75 in the hood, the live shift point at 12 o'clock, the limiter at +20. In the hood the scale runs on below idle to the end of the track: at -55 the hand would stand out of sight there. A limiter that is a round thousand has its numeral; where the hand that rests on the limiter would cover it, the numeral stands to the right of the hand and its marker keeps its place. The rail runs on to +55; past the limiter the flange carries only the unit, `RPM × 1000`, set round it as photo 06 sets its maker's name.
- **Two hands.** The main hand reads the revs. The split hand rides on top of it, as on the watch, freezes on an upshift, holds 1.2 s and catches up with no overshoot. The arc between the split hand and 12 o'clock shows the miss: within 100 rpm, within 300, or beyond. On the limiter both hands rest at the highest point the revs reached, only while `limiter_held` is on and the throttle is above half; they let go on the frame of a lift, of an upshift, or when the hold ends (Lead · Design, 2026-12-22 15:38 UTC).
- **The shift counter** under the scale keeps the last five shifts as dots, a minus at the left (early) and a plus at the right (late) in the scale's paint, 14 px long and 4 px thick.
- **The mechanism is cockpit only:** the split-seconds wheel, one ruby, the column wheel and the clamp levers. The hood drops it. In the wheel-delete cockpit the full layout stands in a case of its own, in every car; there is no compact layout (Orchestrator · Scrim & dash fit, 2026-12-22 15:20 UTC; [RESEARCH.md](RESEARCH.md) section 11).
- **The gear sits in a sapphire lens** of ±13 degrees that the hands pass behind. [optics.md](../../../../../docs/specs/optics.md) binds it: clear glass, no tint, no frost, no painted crescent. Under it the hands stand in the shade of its setting, at half their light, so that the gear reads.
- **Speed, unit and badge** (or the driver's name) share one axis.
- **Faces:** Jost for the numerals, Saira Condensed 800 for the gear and 600 for the speed, the kit's wide face for the name.
- **Plate v2 is in work** for the film's bar (2026-12-22). Stage 4 looks at four parts beside their photos: the pins and the ruby's gold bowl (03), the carbon's broad flat bands (RM 50-03), the clamp arms (12: a flat brushed face up to a crisp corner, then a thin polished bevel of one width).
- **Two departures approved** on plate v1.4 (Lead · Design, 2026-12-16 10:50): the flange is satin black enamel, and the printed track rails are the kit's, not the plate's.

- **Movement and materials of plate v2** (Lead · Design, 2026-12-22, rows 125 to 129): thin-ply carbon on the main plate only, the dash's one ComfyUI texture; the track stays plain satin black; the ruby stands still in the bridge; the wheel is a broad steel ring with 180 teeth and two steel pins; the opened scale keeps ticks in the red sector, 20 rpm apart where that leaves 12 px, else 50 or 100.
- **The shift is amber on every car** (rule F, Lead · Design, 2026-12-22: the shift colour never comes from the car's brand). The family's white would read as the limiter's flash, so the dash takes the caution amber the board has had since its R0. The brand still colours its logo.

## TJX's words on this dash

- 2026-12-16 07:12, in this dash's chat: "work". It started the build; it is not a verdict on the look.
- No verdict on this dash is on file. On `PorscheAnalog`, its family's first dash, 2026-12-01: "amater hour".

## The rev limiter

The chronograph's own track, double baton and red sector; nothing stands beside them.

| State | What shows |
|---|---|
| Rest | the printed track, the main hand, the red sector printed dim |
| Build-up | from 90% of the shift rpm the track fills cream to amber, up to the hand |
| Shift | the fill is amber up to 12 o'clock; the lens setting and the hand's lume turn amber, all steady; the double baton's lume stays dark |
| Limiter | the red sector, 0 to +20 degrees, is steady red; only the two blocks of lume at the outer ends of the 12 o'clock double baton flash white-hot at 10 Hz (with their light 30 x 10 px in the cockpit, 26 x 10 in the hood, no red), a 2 Hz breath with reduced flash. They read `on_limiter`; everything else that changes reads `limiter_held` |

## What must be recognisable

Two long hands from a hidden pivot, one rose gold with lume and one blued steel; a 110 degree fan under a spun titanium rail; a satin black flange with an oxblood sector from 12 o'clock to the limiter; applied rose-gold batons with a double one at 12; the gear in a sapphire lens; in the cockpit a toothed wheel, a ruby, a column wheel and clamp levers that act on the shift.

## Never

- The look TJX rejected on `PorscheAnalog`: glossy plastic bezels, flat grey faces, a lens over the scale.
- The split hand as a second live needle: a thin hairline with no glow, never brighter than the main hand.
- The baton row of v2, a hand outside the envelope, or a coach mark that reads as the live revs.
- Guilloché, gear trains or portholes. They belong to `PaganiHorologerie`, `KoenigseggGyro`, `BugattiTourbillon` and `SapphireMystery`.

## Where things are

| What | Where |
|---|---|
| Photos | `D:\FH6\dashes\rattrapante_sector\references\` (11 and 12 the clamp, the split wheel and the jewel in its bridge; 03, 04 and 17 chatons, blued screws and grained levers; 01 and 06 the two hands; 08 and 09 a polished case and black enamel) |
| Research, longer copy | `D:\FH6\dashes\rattrapante_sector\research\RESEARCH.md`, from "Step 1 completed ahead": the photos described and the open questions answered. This part is not in the repo's `RESEARCH.md` |
| Board in force | v4.1: `D:\FH6\dashes\rattrapante_sector\boards\v4.1\`, every size in its `README.md` |
| Plate v2 prototype | `D:\FH6\dashes\rattrapante_sector\boards\v4\proto\` (`geo4.mjs` holds the parts and their heights, `lib.mjs` the light: `film9` and `marks`) |
| Board and plate verdicts | `D:\FH6\dashes\rattrapante_sector\boards\v4.1_review_orch-reviewers\FINDINGS.md`, `D:\FH6\dashes\rattrapante_sector\renders\2026-12-16_plate_v1\v1.4_stage4_review_orch-reviewers\FINDINGS.md`, `D:\FH6\orchestrators\tools\asset-checks\rattrapante_sector.md` |
| Masters | `D:\FH6\dashes\rattrapante_sector\masters\` (`hero_rattrapante_*`) |
| Newest picture | the last row of `D:\FH6\dashes\rattrapante_sector\POSTS.md` |
| Recipe, code | `tools/asset-forge/src/recipes/rattrapante_sector.rs`; `mod.rs`, `geom.rs`, `catchup.rs`, all on the branch |

## Done means

The shared Done rule, and: the sequence shows the catch-up whole (the freeze on the gear edge, the coloured arc, the 1.2 s hold, the return, a new shot in the group); both views stay inside their envelopes; no wheel or tooth runs over its aliasing limit; the plate beside the film stills in `D:\FH6\shared\references\film-bar_2026-12-21\` at the same size has no part that reads flatter.
