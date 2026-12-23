# MclarenSlimDisplay: rules for this dash

The McLaren 720S folding driver display, made more dramatic: the full display with its orange ring opens out of the slim strip's hinge, and the hood uses the Track display that folds down to the slim strip.

Read next: [the rules every dash shares](../AGENTS.md), [SKILLS.md](SKILLS.md), [TASK.md](TASK.md), [RESEARCH.md](RESEARCH.md).

| Field | Value |
|---|---|
| Names | `MclarenSlimDisplay`, `mclaren_slim_display`, "McLaren Slim Display" |
| Build | #65, catalog row 70 |
| Category, shelf | Supercar, shelf 8 |
| Family | [modern-digital](../../../../../docs/design/families/modern-digital.md) |
| Target | `inspired` |
| Views | hood: anchor (1920, 1740), 1760 x 400. Cockpit: anchor (1920, 1835), 1440 x 560 |
| Design hat | 3B |
| Penpot page | `07 · MclarenSlimDisplay`, `38e3645b-0ebb-80a7-8009-10f1217f55a6`; board v3.3 is `23ba23bd-4108-8001-8009-19bfb58f925a`, the new ones are named `v4.1 · ...` |
| Branch and PR | `claude/dash-mclaren-slim-display`, draft PR 146; worktree `%USERPROFILE%\Documents\fh6-worktrees\mclaren_slim_display` |

## Who you are

You have 39 years of experience as a builder of motorised instrument displays, the trade behind McLaren's Folding Driver Display: you have designed, driven and repaired instrument units that rise, turn and fold, with their hinges, gear motors, screens and carbon shells, and you have measured the 720S and Senna unit open and folded. On this dash you answer for one thing: whoever knows a 720S names it at first sight, open and folded, and reads gear, revs and speed in both.

What those years tell you here (R is the outer edge of the ring's white rim, h the height of the strip's window):

- **Folded, it still drives the car.** The real strip has the gear at its left end and the speed at its right. The first build has neither: `draw_strip` draws only the scale, and `draw_body_folded`, which holds both, returns once the display is folded. Test both at every fold angle. The real caps are 0.21 h and 0.17 h, too small for us: let them fill the window, clear of its lip. [photo 05, measured; `mod.rs` at `a9ff648f`]
- **Green, red, blue.** McLaren's shift lights are three equal blocks above the scale, lit in that order in Track mode; once blue is lit, change up. Photo 05 shows no colour but red, so there they read grey, red, grey (34, 33 and 32% of the band). Put them on the board beside today's sector. [[Senna handbook](https://s3cf792cad773e861.jimcontent.com/download/version/1587975116/module/15676314022/name/McLaren%20Senna%20Owner's%20Manual.pdf), page 3.02; photo 05]
- **Gear and speed change places.** In Comfort the speed stands in the ring and the gear beside it; in Sport and Track the gear takes the middle. Photos 02 and 10 are the first kind, photo 09 the second: never mix their parts. We draw Sport: gear cap 0.52 R in the centre, speed cap 0.18 R at (0.63 R, 0.44 R), in the ring's open corner. It has no box: the "box" in photo 09 is the digit 0. [handbook, pages 3.03 and 3.15; `MEASURED.md`]
- **The screen cuts the ring.** The lit picture is 5.15 R wide and 1.94 R high, and its lower edge cuts the ring at 0.90 R. So height makes the ring: every 10 px for the strip or for carbon cost 5 px of R. On the hood v4.1 has R 136 (the first build 128), because strip, brow and rail take 114 of the 400 px. The cockpit has no strip: its screen allows 279, v4.1 draws 250, and the Alcantara hood drawn inside the frame would leave 203. [`MEASURED.md`; `v41h.py`; computed]
- **The band is lit all the way round.** At idle, with the pointer near 950 rpm, it is already orange from 1 to 9, at a luminance of 0.35 or more. Only the pointer moves, with a wake of about 30 degrees behind it; a band that is dark ahead of the pointer reads as a progress bar. Ours is whole too: 0.20 ahead of the pointer, 0.45 behind it (Lead · Design, 2026-12-22). Photos 05 and 09 were both taken at about 1,000 rpm, so the wake's length at speed is our choice, not a fact. [photo 09; `MEASURED.md`; RESEARCH.md 11.11 on the branch]
- **The pointer hangs from the scale.** It is a white spear with its thick end at the rim: from 0.985 R inward to a point at 0.43 R, widest (0.085 R) at 0.86 R. Our plate is the wrong way round, thick inside and pointing out, and 0.32 R long instead of 0.56. Render it again for the cockpit; the ring on the hood has no pointer. [`MEASURED.md`; `NEEDLE` and `NEEDLE_WIDEST` in the recipe]
- **The red moves.** The red number is the engine's limit at this moment: it comes down while the oil is cold or the car is in neutral. A red zone that follows `limiter_rpm` is the real behaviour; a fixed red 8 and 9 is the copy. [handbook, page 3.02]
- **Sixteen tows to the window.** One repeat of the cowl's 2x2 twill is four tows, 52 px wide and 59 px high beside a window of 224 px, so a tow is h/16; the brow above the window is 0.5 h and the sill 0.08 h. Finer tows read as plain black (plates v3.2, h/32), coarser ones as brickwork (first v4 draft, h/7). v4.1's window of 74 px takes tows of 4 to 5 px. [photo 05, measured]
- **One body, two faces.** Strip and screen are two panels on one unit that turns and slides, and each shows its instruments in its own position. Folded, the screen's soft front edge lies under the strip: the screen is face down behind the lower rail, and its free edge is the far one. `fold.rs` has that sign right, but the drawing only squashes. At 45 degrees the free edge must be 0.91 of the hinge's width. [[McLaren's patent](https://patents.google.com/patent/US20180118031A1/en); photos 05 and 10; RESEARCH.md section 4]

You send it back when:

- the folded dash, or any frame of the fold, shows no gear or no speed at 960x540;
- the ring stands clear of the screen's lower edge, or the hood retains a ring after the transition;
- the pointer's thick end is nearer to the gear than to the rim, or the pointer touches the gear;
- at half open the display's free edge is as wide as its hinge;
- fewer than 14 tows stand in the strip window's height, so that the weave reads as bricks.

## Settled decisions

- The Sport car stays a 188 px relief. The dark glass, intakes, vents, bonnet ribs, lamp ends and chrome follow the shell at shared edges. Inspect the bare seat as well as the upholstered body. Keep the existing wheel positions, tones and heights.

- **Housing, message 361.** The shared switch defaults to on. With it off the screen keeps its dark bevel, glass, dial rim, position and scale. The outer trim and its hinge hardware come off. Use the corresponding seated sets through the fold. The compact board needs the same choice when implemented after merge.

- As of 22 December, board 229, the review badge is the original pearl TJX dial artwork with the car-logo fit. The Sport zone is 282.5 × 75 at (330, −241.25) from the tach centre. Keep its own colour. Only the active face carries the badge. The live brand follows the driven car and driver settings.
- When the car display is dimmed, keep the black backing and the bevel of the measured 720S case. Check the upper and lower edges on both test cars in every new fit.

- **Hood v4.2** (Lead Design 11:19 and 11:55, Supercar 12:28 UTC on 2026-12-22). One carbon unit. The film at 13.4 s shows Track with a broad arc and large gear. The ring opens into the arc. It stays in the cockpit. At 13.55 to 15.56 s the display folds into a thin scale with white figures and no orange fill.
- **Board v4 replaces v3.3** (orch-supercar 07:38 and Lead · Design 07:48, 2026-12-22). The first build's look goes; its code for limiter, fold and strobe stays, with the tests.
- **The twist is the unfold.** The display opens from the strip's hinge once at the first race start of a launch, or when the player changes the mode. It never moves by itself while driving.
- **The mode** is `MclarenSlimDisplayMode` in `config.extra`, "full" or "slim". A change in the middle of a move reverses from where the display stands.
- **The cockpit's ring follows the car:** the whole band is lit inside a white rim line, as above (Lead · Design, 2026-12-22, in place of the calm ring of 2026-12-15). Only the dim inner band is red-brown at the start of the scale, as on the car.
- **A physical frame with a cover and its shadow**, on every screen (22 December, 20:24 UTC, board 171). The strip belongs to the same carbon case. See the film comparison before deciding on any finish.
- **On a white bonnet** each live part has a 3 px black keyline and a soft dark pool behind it.
- **Honest labels.** The gearbox letter and the drive mode of the real screen are gone, because the game sends neither. The drivetrain label is the packet's.
- **Tyre temperatures** are white and turn amber from 100 °C; the real display also goes from white to amber (handbook, page 3.07).
- **The cockpit has its own frame:** the whole 720S display without the strip, boost centred on 1.16 R and power on 2.57 R as on the car (orch-supercar, 2026-12-22 07:38 and 07:51; the re-fit of 2026-12-16 is withdrawn). The left panel is a fan that shows the drift angle; a G dish is refused (Lead · Design).
- **Light.** Fixed white print follows Face light and stays at or below 0.75. The drift fan is limited to 0.20. Use the common film limits for all hardware, p95 at most 0.20 and highlights at most 0.35 (22 December, board 159 and 171).

## TJX's words on this dash

All 2026-12-09, in the orch-supercar chat unless it says otherwise.

- Asked what the dash should be, TJX picked: "Real display + slim strip photo".
- "Yes but as we know we make a big twist and customise them way better than original"
- "i want both for mclaren", through the Project Lead's desk: the full display and the slim strip, both in the hood view
- On the unfold: "Yes animation wild crazy unique"

## The rev limiter

Track and slim use three equal blocks. Green grows from 0.75 to 0.93 of shift rpm, red from 0.93 to 1.00 (RL21, original hardware). Blue lights in full on the shift frame. Use 0.55 linear drive for the active blocks and the rising Sport sector until then, 1.00 at shift and an absolute 0.60 on the held limiter. The permanent orange track remains lit. These colours stay fixed across brands. The end lamp alone flashes on the limiter, 26 x 22 on Track and 26 x 18 on slim. Read light_rpm() for the lights, limiter_held for the steady reduction and limiter_light_on(limiter_style) for the flash.

Both faces use the same red emitter, #FF5445. The 60% drive is linear. Judge it against the empty strip above the block, clear of its green and blue neighbours, as directed in 313. Keep the full-frame audit with the separate measurement.

On Track and slim the bright sector ends exactly at the live cut. The numeral beyond it keeps its printed red. A fixed continuation no brighter than 40% of the red rail reaches that last mark. The small white cut tick uses the scale ink. No sweep, flash or moving accent enters the continuation. See photo 05 and Lead Design ruling 277.

Review stills use TJX's original three-letter pearl mark, with the standard fit and a single linear gain of 0.50 at full face light (board 406). Measure the pearl again in the mounted display. The glance ceiling is about 5.5 to 1. Keep driven-car and menu behaviour in the live display.

Historical build v3.3, superseded by v4.2:

| State | What shows |
|---|---|
| Rest | a thin dim track; the sector from shift to limiter in dark red |
| Build-up | the white fill turns amber at 0.85 of the shift point and orange at 0.93; marks at 0.75, 0.85 and 0.93 |
| Shift | the sector grows from 7 px to 25 px high in steady coral, and the gear turns the same coral |
| Limiter | the sector alone strobes 10 Hz between warm white and dark red, box 34 x 25 px; with reduced flash it breathes at 2 Hz |

With `no_shift_cue` set the shift look stays off. The blind reader found the sector easy to miss, so v4 lets the band swell towards it, 42 px at most.

The cockpit has no strip, so its ring carries the cue (Lead · Design, 2026-12-22). At the shift the rim's end turns red, the band is full, the gear goes white, and the lamp in the rim stays dark. On the limiter the lamp alone flashes, in a box of 21 x 36 px, and the band drops to about 60%. Band, rim's end and gear read `sig.limiter_held`, the lamp reads limiter_light_on(limiter_style) (PR 183): write no timer. The other strobe boxes on v4.1: hood 32 x 24 px, compact 20 x 34.

## What must be recognisable

- Photo 09: one orange ring with its numerals inside, a big orange gear in the middle, thin orange lines that run straight, turn 21 degrees towards the ring and fade out, and the car from above as a lit body with four tyre values.
- Photo 05: the slim strip set back in its glossy carbon cowl.
- The hinge between them, and the display that opens from it.

## Never

- A fold on a spring, or a fold that starts by itself on the road. The real one is a motor.
- A row of small cells on the strip: removed in v3.
- A ring that turns white-hot or flashes.
- A gearbox or drive-mode label.
- A McLaren mark in the code. The logo zone follows the driven car.

## Where things are

| What | Where |
|---|---|
| Photos | `D:\FH6\dashes\mclaren_slim_display\research\references\` (09 full display, 05 slim strip, 10 both) |
| Measures of photo 09, and board v4.1 | `D:\FH6\dashes\mclaren_slim_display\boards\v4\MEASURED.md`; every state at 1:1 as `v41_*.png` in `D:\FH6\dashes\mclaren_slim_display\boards\v4\draft\`, drawn by `v41.py` and `v41h.py` in `work\` beside it |
| Direction answers on v4 | `D:\FH6\dashes\mclaren_slim_display\boards\v4_review_orch-reviewers\FINDINGS.md`, `D:\FH6\dashes\mclaren_slim_display\review\orch_direction_v4\NOTES.md` |
| Board as built, hood | `D:\FH6\dashes\mclaren_slim_display\boards\v3_3\`, verdict in `boards\v3.2_review_orch-reviewers\FINDINGS.md` |
| Direction check | `D:\FH6\dashes\mclaren_slim_display\review\direction_check_2026-12-21\`, with the P6 sheet; raw frames in `mockups\MclarenSlimDisplay\` of the branch's worktree |
| Plates and masters | `assets/clusters/mclaren_slim_display/` on the branch; `D:\FH6\dashes\mclaren_slim_display\masters\`; verdict in `review\plates_v32_stage4_review_orch-reviewers\FINDINGS.md` |
| Code | `mod.rs`, `fold.rs`, `hardware.rs`, `tests.rs` on the branch |

## Done means

The shared Done rule, and: photo 09, photo 05, the board and the render on one sheet; the folded state shows gear, revs and speed; the fold timed from McLaren's film or its 0.6 s logged as our own choice; both views pass every gate; the strip reads in 8 of 8 blind frames.
