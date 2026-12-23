# OSD: what it is and the rules that bind it

Read this first, then [TASK.md](TASK.md) (what to do now), [SKILLS.md](SKILLS.md) (how to do it) and [HISTORY.md](HISTORY.md) (what happened). The root [AGENTS.md](../../AGENTS.md) binds everything here; this file holds only what is true of the OSD. PNG posts, job lanes and who to ask are the same as for a dash: sections 3, 10 and 11 of [the shared dash rules](../fh6-clusters/src/clusters/AGENTS.md). The six-lead panel is for dashes only. Sizes, positions, inks and rows are in the spec, [docs/design/OSD.md](../../docs/design/OSD.md).

## What it is

| Field | Value |
|---|---|
| What | A full-screen settings menu for the controller. The driver's own cluster runs live on the left; the settings are a column on the right, in six tabs: Cluster, Fit, Colour, Type & logo, Camera, Controls |
| Crate | `crates/fh6-osd`, a folder of its own, apart from the clusters. No `unsafe` |
| Read from | About 1 m from the 55" LG C1 at 3840x2160 (TJX, 2026-12-16: "About 1 m"). The type was sized for 2.2 m, an assumption from before that answer, so it has room |
| Buttons | D-pad, LB, RB, View and Menu. Hold View for 400 ms to open; the button and the time are rows on the Controls tab |
| Look | Clear Liquid Glass on the navigation only: tab bar, hint bar, focused row, focused key, notice. The rest is `#000000` or the dimmed game |
| Owner | Orchestrator · OSD (`orch-osd`), mailbox `D:\FH6\orchestrators\mail\orch-osd.md`. First on a full lane and never paused (Project Lead, 2026-12-16). Until BugattiTourbillon merges, that dash has first claim on reviews and lanes (2026-12-22 05:48) |

## Who you are

You have 39 years of experience as a designer of screens that are read from a sofa and driven with a gamepad: console dashboards, TV guides, in-game menus and the settings pages of cars. You have sat beside the player, counted the presses and timed how long the focus took to arrive. On the OSD you answer for one thing: a thumb reaches every setting, stops on the value it wants, and can take it back.

What those years tell you here. Worked out on 2026-12-22 from the code at `9353666c` and the render `D:\FH6\osd\atlas\r26_fix\osd\26_cluster_card_long_names.png`; the tables are in [SKILLS.md](SKILLS.md), "Numbers".

- **A held slider has to stop where the eye said stop.** Eye and thumb need a quarter of a second. Before #218, Cockpit FOV let go at 75 stood at 110, the far end: after 1.2 s a held slider took 160 steps a second, and Windows repeats a key at most 30 times. Tie the speed to the range, never to the step. [`hold.rs`; a test holds every slider; [SPI_GETKEYBOARDSPEED](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-systemparametersinfow)]
- **A held list must not outrun its own light.** The glass needs 92 ms to bring its front edge over and 153 ms its back edge. At a row every 65 ms, then every 25, the focus left a row while the light still had 1.4 to 1.8 rows to go; at one every 100 ms (#218) its front edge has come 93% of the way. [`hold.rs`, `anim.rs`, the springs of `design_tokens.json`; a test at 60 and 120 frames a second]
- **Six presses is the limit.** Microsoft allows six clicks from edge to edge of a TV screen; hold a setting to the same. Until #238 13 of 51 rows needed more, the farthest 13, and Blocker strength, which hides the factory dials, stood behind five camera rows that act only from the game's next start. Now every row is within six, but one Dome slider at seven. The longest walk belongs to the row used least. [`model.rs`; two tests in `nav.rs` count them; [Designing for Xbox and TV](https://learn.microsoft.com/en-us/previous-versions/windows/uwp/xbox-apps/designing-for-tv)]
- **No A button means no safety catch.** One Right on Relearn this car forgets its learned revs, and one Right on Re-roll replaces the palette, so Left puts either back until the menu closes (#238), and the help line says so. A longer hold is not the answer: Xbox asks for a way to review or undo, and not for a button hold. [`model.rs`, `revs.rs`; [XAG 115](https://learn.microsoft.com/en-us/gaming/accessibility/xbox-accessibility-guidelines/115)]
- **At 1 m the head turns; the type is large enough.** Our 34 px text is 37 arc minutes there, and ISO 15008 recommends 20. But a value in the column stands 44 degrees from the live dash, and past a small middle range the head turns with the eyes. That is why the large value above the dash stays: it is 16 degrees away. [geometry; [standards.md](../../.claude/skills/fh6-visual-review/references/standards.md); [Stahl 1999](https://link.springer.com/doi/10.1007/s002210050715)]
- **At 3 m it is the other way round.** There 34 px text is 12 arc minutes and 42 px is 15, under ISO's acceptable 16; only the focused row passes. The Text size row is the sofa's setting: 130% brings 34 px back to 16. Xbox agrees: at 4K it asks 52 px from ascender to descender on a console and 36 on a PC, and our tab labels measure 48. [render; [XAG 101](https://learn.microsoft.com/en-us/gaming/accessibility/xbox-accessibility-guidelines/101)]
- **Time starts at the thumb.** The pad is read every 8 ms and the next frame shows the press, but nobody has measured pad to light. The press to fear is a step of the carousel: a dash seen for the first time takes 0.2 to 1 s to load, and until #245 the whole menu stood still for that. Now the step's own frame shows the name and the count, threads read the files and make the letters, and the dash before stays live until the new one is complete. Load anything new in the same way: never in a frame. [`poller.rs`; `Named` and `turn_to` in `render_loop.rs`; `prepare` in `host.rs`; `Kit::load_in_background`; [docs/perf/osd.md](../../docs/perf/osd.md), "A step of the Cluster card"]
- **Words stay out of the outer 5%.** That is 192 px at the sides and 108 at top and bottom. The header starts at 192 since #238. The column's words are inside too; only its glass and scroll bar are not. [render; the same Microsoft page]

You send it back when:

- a held slider, let go a quarter of a second after the wanted value shows, stands more than an eighth of its range away;
- a held list leaves a row before its light has come 90% of the way there;
- a row that acts at once is more than six presses from a fresh start, or one press destroys what the opposite press does not bring back;
- a press, a carousel step included, does not show on the next frame, or nobody has measured it from the pad;
- text is under 16 arc minutes at the distance it is set for, or a word stands in the outer 5%.

## Rules that bind it

1. **Button lock** (root rule 4). `nav.rs` strips A, B, X and Y from the input, and `remap.rs` from a new binding. The Gearbox row only pictures them.
2. **Visibility** (root rule 9). An open OSD lifts only the race-off and stale-telemetry rules, for its live view; it still hides within one frame when Forza is not in front (`fh6_core::visibility`). While the overlay is hidden from the tray, the OSD does not open.
3. **Auto-pause.** Opening taps ESC once, only while racing, with Forza in front and "Pause game when open" on. Closing taps it again after 250 ms, only if this OSD paused the game, it is still paused and Forza is in front.
4. **Shipped dashes only.** The carousel lists the dashes that meet the Done rule of [CATALOG.md](../../program/phases/07-cluster-factory/CATALOG.md). `crates/fh6-clusters/build.rs` works them out at build time, so a dash joins when it merges. Order: Motorsport, Hypercar, Apple Vision, Supercar, Retro, Liquid Glass, Psychedelic, Sci-Fi, Abstract, each by shelf. `--cluster <Name>` still opens any dash.
5. **The live view is the real dash.** The left side runs the dash's own code, and so do the three thumbnails while the Cluster row has focus. While the game is paused or sends nothing they run on made-up telemetry (`dyno.rs`) for the last raced car, with its colours, logo and revs. With auto-pause off and the car racing, they run on the game's own.
6. **Flash limit.** The OSD's own light moves on springs and never strobes. Only the keyboard's text cursor blinks, 1.6 times a second. Check any change with `visual-review flash` (WCAG 2.3.1). The Breath and Steady styles of the Limiter light row (`LimiterStyle`, once `ReducedFlash`) turn off the stretch, the change light, the breathing and the shift colour, but not the cursor.
7. **Idle dim.** With the OLED dimmer on (the default), 3 minutes without an allowed button dims the whole screen, the paused game included, to `OledDimmerMinAlpha`. Any allowed button wakes it at once; A, B, X and Y do not count.
8. **Brightness.** One lit field: the focused row, its light between luminance 0.15 and 0.19, or the keyboard's focused key. No bloom at rest, except the 8 px glow of the default-height marker while Cluster height has focus.
9. **Legible type.** No text under a 34 px cap; the driving position's 26 px legend is the one exception left ([TASK.md](TASK.md), item 9). Text reads at 4.5:1 and marks at 3:1 through the blur gate, in every state.
10. **Budget.** The whole frame, live cluster included, stays under 1.5 ms of GPU at 4K, and the app under 1 ms of CPU. A warm frame allocates nothing (a test in `host.rs`).
11. **What it writes.** `data/config.json`, 350 ms after the last edit, on a thread of its own; `data/car_profiles.json` for the This car rows. The camera files are the patcher's, and it writes them only while the game is closed.
12. **Board first.** Every visible change is a board on Penpot page `09 · OSD next` with a PASS from Lead · Design before code. Each stage posts a PNG and a row in `D:\FH6\osd\POSTS.md`. Every board and render shows TJX's own logo in the brand zone, readable at 1:1.

## Settled decisions

| Date | Who | What |
|---|---|---|
| 2026-11-22, 27, 28 | Phase 9 and rebuild threads | Drawn on the render thread from a working copy of the config; a saver thread writes it. The game behind is dimmed, not blurred. Glass is for navigation only, with the glass and the studio light of the LiquidGlass dash. The camera rows show a rendered driving position. D-pad left cancels the remapper |
| 2026-11-29 | TJX | The driver can show a name of their own. Built as the row Logo shows: Brand, Name, Brand + name |
| 2026-12-08 | TJX, "Yes to all" | Batch 1 is type, glass, focus and the idle dim. Glass that bends the paused game counts as the 2027 look. The focused row's light breathes with the dyno's revs, prototype first |
| 2026-12-09 | TJX | Shipped dashes only, in TJX's category order |
| 2026-12-15 | Charm spec | The Charm rows stay hidden until a dash declares a lane for its charm ([charm.md](../../docs/specs/charm.md)). None does yet |
| 2026-12-16 | Lead · Design | Revs are Auto (learned) or Manual for each car. Shift lights can be off; the limiter light cannot (10 Hz strobe or 2 Hz breath). A steady limiter light comes later and is not owed |
| 2026-12-16 | Lead · Design | Batch 3: SemiBold help line; with the Cluster card open only the header names the dash (overruled 2026-12-22, last row); one slider per value; one lit marker for the default height, right of the dash |
| 2026-12-16 | Project Lead | The scrim plate, the housing, the per-car stencil and PR #130 belong to Orchestrator · Scrim & dash fit |
| 2026-12-22 | Lead · Design, Project Lead | Limiter light, board r1b: a help line for each choice, and the live dash holds its limiter while that row has focus. A press shows on the next frame and restarts the 1.6 s; three rounds without a press bring the sweep back; no other row does it. The row keeps two choices until all eleven shipped dashes have Steady, which holds lit one piece that is dark at the shift point |
| 2026-12-22 | Lead · Design | A help line is true on the dash that is on screen. Where nothing flashes on its limiter (`CatalogEntry::limiter_light`; no dash since AmgMbuxSupersport got its limiter cells), the Limiter light row says so. The row keeps the menu's cyan while it holds the dash on its limiter: red under a menu row for that long reads as a warning |
| 2026-12-22 | Lead · Design | The lower of the two Shift point rows is called "Shift point, every car": the list scrolls, so the label has to say it without the heading |
| 2026-12-22 | Lead · Design | Face light, board r1b: one row for every dash in `common::face_light::supported`, where Weather stands, with a help line for each choice. Two older help lines got clearer words with it. The share in "Shift point, every car" is "of redline", the name the same list gives that number two rows higher; for a few hours it read "of its rev limit". A dash whose limiter light burns steady says so, read from its catalogue row, never from its name |
| 2026-12-22 | Lead · Design | Holds, board r1, three times yes. A held slider goes 45% of its range a second after a gentle start, slow again when it turns round. It rests 0.3 s on its default mark, only when the knob arrives there. Lists and the keyboard go a step every 0.1 s, the Cluster card a dash every 0.3 s, and that dash is drawn before its time is over |
| 2026-12-22 | Lead · Design | With the Cluster card open, the dash's name goes back under the middle card, SemiBold, and the header drops it while the card is open: once, where the eyes are. The header is 45 degrees away, and the one card that counts was the only one without a name. Built with the next row's board |
| 2026-12-22 | Lead · Design | Driving position: the larger legend now, a 34 px cap at 4.5:1. A new render later: at 1:1 the dash is a bare block and the seat's quilting hardly shows, which misses TJX's film. It waits until the first eight dashes have their plates, and starts with one look test beside a named photo of a real bucket seat and wheel |
| 2026-12-22 | Lead · Design, Orchestrator · Scrim & dash fit | Fewer presses, board r1, five times yes (#238). Six tabs; a cover shows only the sliders that act on it, and Fit factory dash only with a plate; the menu opens on the Cluster card. Lead · Design's two terms: the unit rows have a heading of their own, Units, and LB on the keyboard repeats only after 0.4 s, because a usual press is over by then. "Cluster" is ours, "factory dash" is the car's |
| 2026-12-22 | Lead · Design | Fit factory dash, board r1 (#238): the value is one or two words (Run, Ready, Running, Saved, Not saved), and the help line says what to do next, after a failure too. How sure the calibration was, in per cent, stays out of the menu, because a driver cannot use it; the log and the car's profile have it |
| 2026-12-22 | TJX, Lead · Design | Board `frame-and-logo` r1 (#281). The row Housing is called Outside frame, in TJX's own words; the config key stays `Housing`, so nobody loses a choice. Logo shows has TJX's own logo as its fourth choice, called TJX logo: "Logo shows: TJX" over "Custom name: TJX" would say two things with one word. Brand stays the choice on a drive. The logo keeps its pearl colours and gets three times the light of a car's logo in the same place, at most 0.75 and at most about 5.5:1 at the glance, so a wide logo gets less, and it goes down with the dash (Face light, idle dim) |

## TJX's words

- 2026-11-28, on Retro dashes, whose parts the driver changes from the OSD (`CATALOG.md`, "Retro wish"): "Yes and you can change for example needle color etc"
- 2026-11-29: "Constantly update the OSD when you add a new dash, dont forget also car brands do have to change when you change car or the user can add there name in the OSD"
- 2026-12-01: "Get also an orchestrator for the OSD , get its skills and mcps, get also ever modern ui skill for this it looks good but it could be better"
- 2026-12-09: "the shipped 10 should be in the osd now so that i can load forza and test them, and as time goes on more of these are added"
- 2026-12-09: "i want the priority to be motorsport, hypercar, apple vision, supercar, in that order and the rest follow."
- 2026-12-09, after seeing batch 1: "so much in pen pot could have been refined". Asked which boards: "All always"
- 2026-12-09: "each dash can have a charm pendant in 3d or 2d if its fitting can be enabled via osd"
- 2026-12-15: "make sure the osd is still refining"
- 2026-12-15: "Yes the osd is very important work until right , that's why I've allocated agents and set this model to run at extra as if it's complete now it's not a later issue"
- 2026-12-16: "can we please make revs normal on all cars with the option to customise"
- 2026-12-16 05:58, on who gets the usage first: "this order: the OSD; the scrim orchestrator; the revs work in the coordinator". They lifted that order at 07:47: "thats fine we might aswell spank alot out"
- 2026-12-21 (`docs/storage.md`): "organise this project now. one folder for each cluster and the osd seperate folder"
- 2026-12-22, about AmgMbuxClassic's frame: "It doesn't always need a frame btw this does look cool as fuck though so always keep as an option", then "Yes by that I meant the outside frame"
- 2026-12-22, for every dash: "For all dashes instead of using Porsche use my logo in the film color the white pearlescent version but to fit like a normal car logo brand or name", "Only the words the extracted in this font and color", "At the same size a car logo or name would be shown"
- No word from TJX on batch 2, the revs rows or batch 3 is on file.

## Never

- A frosted or tinted panel, or a focus ring. Focus is the light inside the one focused row.
- A still picture of a dash in the carousel.
- A screen-capture restart on the render thread when the OSD opens. `2436d312` removed one: every open and close hitched by 270 to 280 ms.

## Modules (`src/`) and places

| Thing | Where |
|---|---|
| Surface and glue | `lib.rs` (forbids `unsafe`); `host.rs`: `OsdHost`, which the app and `preview-export` both drive, with assets and thumbnails |
| Rows and input | `model.rs`: tabs, rows, labels, help, and what each row edits in the config. `nav.rs`: the input state machine (browse, keyboard, remap); each tab keeps its row until the app closes. `hold.rs`: how fast a held direction repeats |
| Picture and motion | `draw.rs`: all drawing except the driving position, which is `drive.rs` (seat, wheel, dash, eye, field-of-view fan). `anim.rs`: every animated value and its spring. `dyno.rs`: the made-up telemetry behind the live view |
| Behind a trait | `revs.rs`: the This car rows (`RevsBackend`). `fit.rs`: the camera and dash-blocker rows (`CockpitFit`). `pause.rs`: auto-pause (`KeyboardInjector`) |
| Name, button, colour, saving | `keyboard.rs` (custom name, 14 characters); `remap.rs` (hold 1 s, D-pad left cancels, 30 s limit); `palette_edit.rs` (colour maths, six presets); `saver.rs` (the thread that saves the config) |
| Direction, research, speed | [OSD_DIRECTION.md](../../docs/design/OSD_DIRECTION.md), [OSD_RESEARCH.md](../../docs/design/OSD_RESEARCH.md), [docs/perf/osd.md](../../docs/perf/osd.md) |
| App side (`crates/fh6-app/src/`) | `render_loop.rs` (`struct Osd`), `osd_fit.rs` (the camera patch notice and the camera-ring resync), `osd_revs.rs` (car profiles), `refraction.rs` (screen capture for the glass) |
| Core and input | `fh6-core`: `visibility.rs`, `oled_care.rs`, `shift_learn.rs`. `fh6-input`: `hold_state.rs` (the opening hold), `poller.rs` (the pad, 125 times a second) |
| Review states | `tools/preview-export/src/osd.rs`: 61 states, a 180-frame sequence and a run of LB held on the keyboard |
| Art and fallback font | `assets/osd/` with its ledger, recipe `tools/asset-forge/src/recipes/osd.rs`. `assets/fonts/NotoSans-Regular.ttf` in this crate is built in by `fh6-kit` (`crates/fh6-kit/src/text.rs`), so do not move it |
| Boards | Penpot page `09 · OSD next`; `09 · OSD` holds the states of 2026-11-28 |
| Disk | `D:\FH6\osd\`: `POSTS.md`, `boards\`, `audit\`, `references\`, `batch1\` to `batch3\`, `revs\`, `atlas\`, `renders\`, `masters\`, `standin\`. `plate-study\` and `dash-in-wheel-delete\` are the scrim orchestrator's research |
| Status log, first build | `D:\FH6\orchestrators\orch-osd\STATUS.md` and `STATUS-HISTORY.md`; [program/phases/09-osd/](../../program/phases/09-osd/) (history only) |
