# OSD: history

Append only, oldest first, one line per event. Times are UTC. Every commit named here is on `main`. A wrong entry is corrected by a new one. What comes next is in [TASK.md](TASK.md); TJX's words are in [AGENTS.md](AGENTS.md).

- 2026-11-20: the first OSD comes in with the Rust workspace (`f1b3a3c4`).
- 2026-11-22: Phase 9 builds the controller-first OSD: five tabs, on-screen keyboard, remapper, auto-pause, saver thread, live thumbnails (`b8bac3c6`, `b9f920dc`).
- 2026-11-23: the camera and dash-blocker rows run on the cockpit fit of Phase 8 (`6421ba3a`). Phase 9 handover (`00262720`).
- 2026-11-27: the Liquid Glass rebuild starts: no slab, clear glass on the navigation only (`e3383ffd`), focus that stretches and settles (`b2f19797`).
- 2026-11-28 06:57: rebuild merged, #11 (`353b931f`), with the rendered driving position (`a3295958`), one glass with the LiquidGlass dash (`d88383ca`), and the critique, accessibility and closing fixes (`ac7b1539`, `378cfa55`).
- 2026-11-28: Housing row (`97db1ed7`) and Weather row (`423c6352`), each shown only for a dash that has one.
- 2026-11-29: the row Logo shows: Brand, Name, Brand + name (`cdfe6e3d`, merged in `4354009b`).
- 2026-12-01: Orchestrator · OSD starts. It audits `main` at `5fbe5a14` (W1 to W15, `D:\FH6\osd\audit\2026-12-01\FINDINGS.md`), studies the references and draws board rounds 1 and 2.
- 2026-12-08: TJX answers the round 2 boards: "Yes to all". Batch 1 is coded (`d7a9bff2`).
- 2026-12-09 05:38: batch 1 merged, #119 (`3af86a50`). A wider screen capture for the glass was taken out before the merge (`2436d312`).
- 2026-12-09 10:01: only shipped dashes in the carousel, in TJX's order, #122 (`9974d4c3`).
- 2026-12-09 11:32: `--capture-packets` merged, #126 (`44c60f29`), with a test package for TJX.
- 2026-12-10 05:23: Orchestrator · GitHub installs `main` at `4540c821` in the game folder, on TJX's GO. Test packages of `ff2237e0` are made the same morning.
- 2026-12-15: the OSD chat studies how a plate or a housing should cover the factory dials (now in `D:\FH6\osd\plate-study\` and `dash-in-wheel-delete\`).
- 2026-12-15 15:08: Charm rows merged, hidden until a dash declares a lane, #137 (`99ed9d9f`). The coordinator's work.
- 2026-12-16 01:19: batch 2 merged, #138 (`8063c395`): Category row, Cluster card by category, drawn button hints, Gearbox row.
- 2026-12-16 05:30: the plate, the housing, the per-car stencil and PR #130 go to Orchestrator · Scrim & dash fit.
- 2026-12-16 06:42: the This car and Every car rows merged, #140 (`c65517af`), on the car-aware revs of #139 (`8cf4f0a3`).
- 2026-12-16 15:41: batch 3 merged, #171 (`9cdcf267`): SemiBold help line, one name, one slider, one default-height marker.
- 2026-12-21: the OSD gets its own rule files, these four pages, and its two research folders move from `orchestrators\orch-osd\` to `D:\FH6\osd\`. TJX that day: "yes i want this project organised, remove all uneccesasry stuff, and create always new agents, skills, task.md for each cluster finding new motion / blender skiss if needed".
- 2026-12-22 05:48: the Project Lead gives the go for the fix of the garbled frame when the glyph atlas grows. The OSD chat makes it on `claude/kit-atlas-growth`, draft #175.
- 2026-12-22 06:51: Lead · Design passes board `limiter-steady` r1b: a help line for each choice of the Limiter light row, and the live dash holds its limiter while the row has focus.
- 2026-12-22 08:07: the glyph-atlas fix merged, #175 (`d8f9a89e`, the fix is `093f90a6`): text stays whole in the frame in which the atlas grows.
- 2026-12-22 09:32: Lead · Design names the lower of the two Shift point rows "Shift point, every car".
- 2026-12-22 11:22: TJX says yes to deleting two old build folders of the OSD and to using the programs GitHub builds for its branch.
- 2026-12-22 11:56: Lead · Design passes the code of the Limiter light row with one change: the row keeps the menu's cyan. Two code reads came before it; their findings, the fixes (`742b1d61`, `2ba4c868`) and what was left on purpose are in `D:\FH6\osd\limiter-light\REVIEW.md`.
- 2026-12-22: the Limiter light row and the new name go to `main` with this page, #184.
- 2026-12-22 13:12: Lead · Design passes board `face-light` r1b with one word changed ("of its rev limit"). The Face light row goes to `main` with this page, #213, with clearer help lines for Limiter light and Shift point, every car.
- 2026-12-22 13:46: Lead · Design passes board `holds` r1, three times yes, and the Face light row in the menu's own render. Holds you can stop go to `main` with this page, #218: until then 11 of 23 sliders stood at their far end when let go a quarter of a second after the middle. The Shift point, every car help line says "of redline" again.
- 2026-12-22 13:47: Lead · Design on two open questions: the dash's name goes back under the middle card on the next board, and the driving position gets its larger legend now and a new render later.
- 2026-12-22 14:34: Lead · Design passes board `fewer-presses` r1, five times yes with two terms: the unit rows get a heading of their own on Controls, and LB on the keyboard repeats only after 0.4 s. Orchestrator · Scrim & dash fit had said yes to the cover rows at 14:22.
- 2026-12-22: the Cluster card is timed for the first time: a dash seen for the first time takes 0.2 to 1 s. Since #218 its name and count show in the step's own frame and the dash follows (`docs/perf/osd.md`).
- 2026-12-22 16:40: Lead · Design passes board `fit-row` r1 with three sentences changed. In the test version's first run on the screen the value of Fit factory dash had run into its name: the test of the widths knew that row at rest only, and now measures all ten states.
- 2026-12-22: fewer presses, #238. Every setting is within six presses of a fresh start but one Dome slider at seven; before, 13 of 51 were not. Left brings a re-rolled palette and forgotten revs back until the menu closes, the dash's name is under the middle card, and the driving position's legend is 34 px. The start is measured part by part for the first time: 23 of 26 s are the app's shaders, not its fonts.
- 2026-12-22: an independent read of #238 finds nine faults; seven are fixed before the merge, each fix in the code after a test that failed. A result of Fit factory dash shows only in its own car, its wait for the cockpit view starts when the menu closes, and the row shows only while car profiles are on. The shadow slider shows only where a shadow is drawn. The menu fades in before it builds a dash, and the app builds the first card's dashes while nothing is on the screen. Two faults are in TASK.md, item 12.
