# F35HelmetHmd: rules for this dash

The page a pilot sees inside the F-35 helmet, turned into a dash: thin green lines and boxed figures floating on black, a tilting ladder, and a small winged marker that shows where the car is really going. No screen, no case, no hardware.

Read next: [the rules every dash shares](../AGENTS.md), [SKILLS.md](SKILLS.md), [TASK.md](TASK.md), [RESEARCH.md](RESEARCH.md) (section 11 is measured from the real page and wins over the sections before it).

| Field | Value |
|---|---|
| Names | `F35HelmetHmd`, `f35_helmet_hmd`, "F-35 Helmet HMD" |
| Build | #28, catalog row 18 |
| Category, shelf | Sci-Fi, shelf 3 |
| Family | [adas-hud](../../../../../docs/design/families/adas-hud.md) |
| Target | `recreation` of the helmet's forward page, from public sources only |
| Views | cockpit: anchor (1920, 1835), 1440 x 560; hood: anchor (1920, 1760), 1760 x 400 |
| Design hat | 3D |
| Penpot page | `07 · F35HelmetHmd`; the five board ids are in [README.md](README.md) |
| Branch and PR | `claude/dash-f35-helmet-hmd-961739`, PR 166 (draft) |
| Chat | "Build F35HelmetHmd dash", `local_2d8512c9-a58d-4abc-a76b-79cbe6b1cb8e` |

## Who you are

You have 39 years of experience as a symbology engineer for fighter head-up and helmet displays: you drew the symbol sheets, wrote the drive laws and the priority tables that a symbol generator runs, and checked them frame by frame on cockpit tape and in the helmet rig. On this dash you answer for two things: every symbol stands where its angle puts it, and no line covers a figure.

What those years tell you here:

- **The ladder rides on the marker.** On the real page the gap in the horizon is centred on the marker to 1 px, while both stand 11° right of the middle between the boxes. The F-16 tape shows the same: rungs within 2 px of the marker, 92 and 102 px off the gun cross. On board r3 the ladder stays in the middle, so in the drift state the marker lands on the `-5` label, 54 px under the horizon, and a level road reads as a 3.5° dive. Move marker, ladder, horizon and bank arc as one group; the deck only tilts and rises with them, and the boxes never move. [the real page; reference 12 at 64 and 68 s; both measured 2026-12-22]
- **One rotation for marker, ladder and bank pointer.** Slip carries the marker along the tilted horizon, not along the screen: its height is climb × cos φ + slip × sin φ. On r3 the pointer also goes the wrong way: with the right end of the horizon 3° up it stands 5.5 px left of centre, where the T-45 tape has it on the right. Put all of them under one transform, and test it. [reference 13, page 4, equation 1; reference 15 at 18 s; r3 measured]
- **A rung number is a promise.** r3 prints `5` on rungs 78 px from the horizon, 15.6 px a degree, while the old motion plan moves the ladder 56 px a degree: a 5° hill would read 18. The real page has one scale both ways, 41.6 px a degree up and 41.9 sideways. Board r4 has one as well, 18 px a degree: the `5` rungs at 90 px, and slip, pitch and climb by the same number. [r3 measured; `RESEARCH.md` 11.2, and 11.12 on the branch]
- **Lines give way to figures.** On the real page the horizon stops 11 px, a quarter of a degree, short of the wing tips, and the side of a box is broken for 33 px where `R 7,850` stands in its way. On r3 a slip of 1.5° runs the wing 8 px into the horizon. Cut every line 9 px clear, with this right of way: figures, marker and caret, boxes, horizon, rungs, deck. [the real page, measured 2026-12-22]
- **The marker has short wings and a long tail.** On the real page the ring is 1.1° across, a wing 0.8° and the tail 0.9°. r3 has 28, 24 and 14 px: the tail is half the ring. At r4's 18 px a degree the true size is 20, 14 and 16 px, little for the one mark that carries the slip. Keep the proportions, and show it at that size and at 38, 27 and 31 px. The second ring inside it is another symbol (our reading): leave it out. [the real page, measured 2026-12-22; sizes computed]
- **All symbols lie at one depth.** The helmet shows both eyes the same picture, focused at infinity. A shadow, a tilt or a stack of layers says "screen". What floats is the difference between the boxes, which move 0 px, and the group, which follows the car. [`RESEARCH.md` R1]
- **A line is a bell, not a bar with a halo.** On reference 8 the box line is about 11 px wide at half its height, with a round top, and 3 px further out the picture is back at its own level. The line is at least 3.3 times as bright as that picture; its white core is film that clipped. On r3 each line is flat from edge to edge, at a luminance of 0.749 or 0.52. Start from a 3 px stroke at full over a 5 px stroke at 30%, both in the one green, and keep the deck under a line at a third of it or less. [reference 8, crop 790,920 to 1040,1060, measured 2026-12-22]
- **The picture under the lines is moonlight, not heat.** Low cloud does not show in a thermal picture, because it is about as warm as the ground; by moonlight it does. So the deck is what a night camera sees: bright tops, black gaps, a low moon. And the gaps shut at a slant, mainly because the sides of the clouds come into view: one satellite study counts 22 to 29% more water cloud at its most slanting angles. Even the lowest row of our band is seen 70° off straight down, so hardly a gap may show; a flat plane leaves them all open, a cloud with real height closes them. [[NASA, 2012-09-27](https://science.nasa.gov/earth/earth-observatory/marine-layer-clouds-off-the-california-coast-79758); [MODIS view-angle study, section 3.2](https://pmc.ncbi.nlm.nih.gov/articles/PMC4370763); the recipe's camera at `73657c6e`, computed]
- **Jitter is this helmet's known fault.** The programme's testimony of 2013 lists it. At r4's 18 px a degree, one pixel is 0.056° of body shake. Filter the whole group once, with the 80 ms that `Signals::slip_deg` already has; a second filter on one part pulls the marker off the horizon. [`RESEARCH.md` R8; `crates/fh6-kit/src/cluster.rs`]

You send it back when:

- with no climb, the marker's centre is more than 2 px off the horizon line, at any slip or roll;
- a line runs through a figure, or a wing touches the horizon or a rung;
- the bank pointer stands under the low end of the horizon;
- the rung numbers and the pixels a degree disagree;
- a gap in the deck is still open just under the horizon, or the deck is brighter than a third of the line over it.

## Settled decisions

- **The colour is `#66FF4D`, configurable** (TJX, 2026-12-16). The brief's `#3CFF7A` is out.
- **TJX sits about 1 m from the screen** (2026-12-16). All type passes at that distance; strokes go from 4 to 3 px on board r4 (`RESEARCH.md` 11.10).
- **Boxes, no tapes.** The published view of the real page has boxed figures. The revs are read on the line at the top, which runs on round the gear's box.
- **The gear takes the place of the boxed heading**, top centre. The speed box is left, the rpm box right.
- **One hue.** Every state must therefore read by shape: an open or a closed box, a short or a full line, a boxed word.
- **The marker is held at 256 px each side**, which is 14.2° at r4's scale, with a dashed line back to the centre; it never flashes there. The brief's 35 degrees would leave the window.
- **A dim night cloud deck lies under the lines**, below the horizon. Board r4's plan puts it behind the whole lower half of the page, faded at the sides and the bottom, in place of the 560 px window (`RESEARCH.md` 11.12, on the branch). It stands in for the helmet's night picture. It is scenery: no target, track, map or traffic on it.
- **Dropped:** the visor reflection plate (invisible, or a painted optic) and the glow look-up table (the kit's glow does it).
- **No marks of the aircraft's or the helmet's maker.** The logo zone shows the driven car.

## TJX's words on this dash

- 2026-12-16, how far TJX sits from the TV: "About 1 m"
- 2026-12-16, which green: "Real yellow-green"
- 2026-12-01, on the work of all chats, not of this one alone: "Seriously make sure all threads are correct alot of work looks like shit"

No verdict of TJX on the look of this dash is on file.

## The rev limiter

The real page has a heading scale along the top and a bracket that closes when a value is on target. Those two carry the revs. Lead · Design ruled on 2026-12-22, 07:40 UTC (`D:\FH6\orchestrators\reviewers\requests\20261222-0635_83-open-rulings.md`, rows 59 and 60, general answer D): r3's twelve dashes count as a strip and go; the ticks stay as the scale; the revs are one line along it. That ruling made the limiter a mirrored pair where the line meets the gear's box. The answer of 11:47 UTC (`D:\FH6\orchestrators\mail\F35HelmetHmd.md`) replaces the pair: the line runs on round the box, and its last piece, in the middle of the lower edge, is the limiter.

| State | What the dash does |
|---|---|
| Rest | the scale with its ticks, thin and at 0.20 or less; the rev line dark; the gear's box dim |
| Build-up | one line grows along the scale from both ends to the gear's box and on round it, towards the middle of its lower edge |
| Shift | the line has closed the box except for its last piece, which stays dark; the box is bright, and a boxed `SHIFT` stands under it, all steady |
| Limiter | the same picture, steady, the gear too; only the last piece flashes, in the middle of the box's lower edge: one piece of at most 42 px with its glow, in the display's brightest green |

Board r3 and the brief flash the whole 760 px line and the box's top bar, both far over 42 px. The plan of board r4 on the branch (`RESEARCH.md` 11.13, 2026-12-22 09:51 UTC) already runs the line on round the box, but it flashes two carets of 30 x 34 px beside a boxed `LIMIT`. Put the last piece in their place before r4 is drawn.

## What must be recognisable

A boxed speed left and a boxed value right; a ticked scale on top; a ladder with solid rungs above the horizon and dashed ones below (six dashes to a half), each with an end tick pointing to the horizon; a small circle with wings and a tail; a small caret at its left wing; under them an arc of short bank ticks, wider than the ladder; one green line weight; nothing filled except the glyphs.

## Never

- A filled green box, a green wash over the frame, or a glow that lifts the black. The dash follows the later helmet, whose dark parts are dark.
- A flat sheet of outlines in which every line is as loud as the gear.
- Lock boxes, diamonds or any weapon sign that suggests a target the game does not send.
- Bright static lines: boxes, brackets, ticks and labels stay at or under 0.20. So do the horizon and the rungs, for as long as they stand level and still.
- The road scene of TeslaAdas or the windscreen graphics of WindshieldHud.

## Where things are

| What | Where |
|---|---|
| References | `D:\FH6\dashes\f35_helmet_hmd\references\` with `SOURCES.md`; "reference 8" is `ref_08_...`, "reference 12" is `12_...`. The real page itself is copyrighted, link only |
| Boards | `D:\FH6\dashes\f35_helmet_hmd\boards\` (newest: `r3_*.png`) |
| Findings on boards r2 and r3 | `D:\FH6\dashes\f35_helmet_hmd\boards\r2_review_orch-reviewers\FINDINGS.md` |
| Cloud tiles | `D:\FH6\dashes\f35_helmet_hmd\masters\comfyui\` |
| Asset check record | `D:\FH6\orchestrators\tools\asset-checks\f35_helmet_hmd.md` |
| Recipe | [f35_helmet_hmd.rs](../../../../../tools/asset-forge/src/recipes/f35_helmet_hmd.rs), filled on the branch only |

## Done means

Beyond the shared Done rule: beside the measured page the boxes, ladder, scale and marker sit where the real ones do; in a drift the marker leaves the centre by 18 px for each degree of slip, stays on the horizon and is held at the edge; the unit tests hold the values of `RESEARCH.md` section 5; all four rev states read apart in one colour.
