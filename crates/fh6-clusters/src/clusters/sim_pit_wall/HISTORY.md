# SimPitWall: history

Append-only, dated, oldest first. The dash's thread adds an entry at every milestone (board version, render version, review, panel, merge, TJX's words). Nobody rewrites an entry.

## Log

### 2026-11-28 · Catalog row and scaffold
The code re-cut added the dash as one of 24 new scaffold modules: catalog row 65, Motorsport category, Race Dash family, target `concept`, cockpit. TJX asked for it the same day: "some more sim like" (CATALOG brief). Evidence: commit `2d1f114a`; [mod.rs](mod.rs) draws `common::scaffold`.

### 2026-11-28 · Pre-build kit
Kit made: `carbon_twill_carrier`, `shift_led_32_off`, `shift_led_32_on`, `antiglare_matte_grain`. Evidence: commits `f8f65dde` (batch 2), `e59abb14` (batch 3) and `ecc75e5e` (batch 3b, lit LEDs), made on the branch `claude/project-thread-ib67x9` (PR #18), whose history is in `main`; [manifest.json](../../../../../assets/clusters/sim_pit_wall/prebuild/manifest.json).

### 2026-11-28 · Pre-research
The thread "Research the upcoming dashes ahead" wrote [RESEARCH.md](RESEARCH.md): MoTeC i2 Pro (dark scheme) as benchmark with ATLAS as cross-check, the g-g and power-curve maths with test values, the band-width correction, tyre circles and Δ BEST from the newly decoded fields. Drive references folder with `SOURCES.md`. Evidence: commit `af2f8b84`.

### 2026-11-28 · Reference screenshots fetched
Six i2 screenshots were fetched from `SOURCES.md` (rows 1 to 6; row 6 on a second pass after an HTTP 403); rows 7 to 13 are pages, videos or PDFs. Evidence: `D:\FH6\dashes\sim_pit_wall\references\FETCHED.md`, with the SHA-256 of each file.

### 2026-11-28 · Catalog brief swept with the pre-research
The brief gained its "Checked by pre-research" line (band width, out-of-date Telemetry line, the i2 dark scheme). Evidence: commit `f21404ad`.

### 2026-12-01 · Quality audit
The audit (`D:\FH6\audit\2026-12-01\findings.md`) has no section for this dash: it has no build to review. Its findings on `BoschDdu` and `Gt7HoodPro` are listed in [AGENTS.md](AGENTS.md).

### 2026-12-01 · These four files written
Written by the thread "Dash docs + FH6 drive" (TJX, 2026-12-01, recorded in `D:\FH6\INDEX.md`: "we are storing all assets and work on the external fh6 hardrie i auth this"). No thread, branch, board, render or review exists for this dash yet. Nothing local to copy: no local work was found on the PC. `D:\FH6\dashes\sim_pit_wall\renders\goldens-main\` holds copies of the four scaffold goldens from `origin/main`, and `references\` holds the six fetched screenshots.

### 2026-12-01 · Google Drive masters folder checked and copied to the FH6 drive
The Google Drive desktop app was mounted later the same day (TJX, 2026-12-01, in the thread "Dash docs + FH6 drive": "open google drive if needed", "for copy"). That thread began copying the Drive folder `FH6 WheelDash v2 - 4K Masters\sim_pit_wall\` to the FH6 drive at 16:25 UTC: its `references\` folder to `D:\FH6\dashes\sim_pit_wall\research\references\`, and everything else to `D:\FH6\dashes\sim_pit_wall\masters\google-drive\`. On Drive the folder held: `hero_prebuild_sim_pit_wall_carbon_twill_carrier`, `hero_prebuild_sim_pit_wall_shift_led_32_off`, `hero_prebuild_sim_pit_wall_shift_led_32_on`, `prebuild`, `references`. Each file is checked by SHA-256, and no source is moved or deleted; the result is in `D:\FH6\INDEX.md` and `D:\FH6\shared\copy-manifest-drive-*.tsv`. This entry replaces the "Drive not mounted" and "unverified" notes about Google Drive in this dash's four files: look in those two `D:` folders before treating a Drive master or reference photo as missing.

### 2026-12-08 to 12-16 · Boards r1 to r4
Drawn by Orchestrator · Motorsport's subagents, before the dash had its own chat. r1 and r2 (12-08) stood on a carbon carrier with a row of 14 LEDs; the first review called the LEDs BoschDdu's vocabulary and asked for i2's colours (`boards\r2_review_orch-reviewers\FINDINGS.md`). r3 (12-15) replaced the LEDs with a lit strip under the curve and coloured the trace by speed; Lead · Design held it on the limiter frames only, and dropped the hood boards, because the catalog row is cockpit only (`boards\r3_review_orch-reviewers\FINDINGS.md`). r4 passed R0 on 12-16 at 06:32 UTC: 836 px strobe in a box of 39 x 22 px, no red in its lit phase.

### 2026-12-16 · The dash's own chat; plates for r4
"Build SimPitWall dash" took over. TJX, in that chat: "if penpot free then go for it". The plate recipe (`eb423a56`) made two etched glass panes with 2 px anodised frames. The SDXL etch failed twice, with a seam cross and with cracks, so round 3 used the kit's computed grain (`9ce54c96`). Asset check passed it at 09:23 UTC and Lead · Design at 09:30, cleared for code at 13:44. Work stopped there for the week's usage.

### 2026-12-22 · Restart under a higher bar; the dash becomes two pen recorders
The order was to carry on until merged, with TJX's film stills as the bar for hardware. Beside them r4's 2 px frames read as an outline, and the dash showed no ComfyUI asset at all. So board r5 gave the two plots the machine that draws such plots: an X-Y pen recorder (the reference is the Coulter X-Y Recorder II, row 14 of `SOURCES.md`; [RESEARCH.md](RESEARCH.md) section 1b). Lead · Design, 06:21 UTC: yes to all four questions, with eight changes to the board (`boards\r5_direction_review_orch-reviewers\FINDINGS.md`): a brushed rail about 28 px high that carries the print, no box round the report, stone at the rim only, rods that stop above the light pipe, a pen with a servo's top speed.

### 2026-12-22 · Board r5b, R0 PASS, full and compact
Drawn on the Penpot page `07 · SimPitWall` in eight full frames and their compact ones. R0 PASS at 07:48 UTC (`boards\r5b_review_orch-reviewers\FINDINGS.md`): strobe box 39 x 27 px. Orchestrator · Motorsport asked for two changes at 07:46 and Lead · Design kept the PASS with them: the landing after an upshift has its own frame and says so in the past tense, because the marker shows for 1.65 s and the revs need about 3.8 s to climb to where the old frame stood; and the rail's PEAK and the report's POWER MAX are one figure. Lead · Design settled that the limiter still shows when there is no gear to shift to (RL17), and that this dash keeps the full rpm rail while SimInputTrace changes.

### 2026-12-22 · The dash in code
`4e383a16`: the telemetry in six modules that never draw, and the views on top of them, at the places of board r5b; the recipe for the machined plate, its moving parts and the granite. `3c6c97df`: the kit's shared limiter hold and the driver's limiter style. `ad7d1e40`: the grip trace stays on the car's sheet as rings that keep 0.065 g apart, 256 of them, about a lap's corners, because a trace of the last few seconds left the board's picture empty after one straight; the power pen has a servo's top speed; and a practice lap that teaches the dash the car before a review picture is taken, so that a still shows a sheet that was driven and not invented. Checks run on GitHub from the first push of this day; all five jobs were green on `ae7657ba` at 10:24 UTC.

### 2026-12-22 · One dot for each place, not for each step
With road noise in the practice lap, a straight filled the paper: the pen wandered over the same few places and left a new dot every time, 330 to 345 a lap, so the lap's first corner had already dropped off the end of 256. The rule is now one dot for each place the pen has been, and a place visited again takes the new speed's colour. The same lap leaves 195 to 212 dots, all of it stays, and two minutes of rough straight add fewer than 20. The practice lap was moved to the shared review code and came back again: PR #182 already drives a dash up to each review state (`Cluster::history`), so this dash needs no shared change of its own.

### 2026-12-22 · The granite's tones come from a measured slab
The first recipe painted two tones, one dark ground and pale crystals on top. Beside a photo of real black gabbro ([RESEARCH.md](RESEARCH.md) section 1b) that reads as flecked plastic: in the stone every grain has its own brightness, along a bell curve on a logarithmic scale. The recipe now ranks the texture's brightness and gives each rank the slab's. A 4K pixel averages many texels and the lamps lay a little haze over the stone, and both take contrast away, so the recipe works out the curve at the size of a pixel. The bronze bushes got turned metal that shines in line with the lamp, and the polished cuts round the pockets fall at 30°, not 45°, because seen from above a 45° face mirrors the dark horizon.

### 2026-12-22 · Board r5c, and its motion in code
Lead · Design's answers 92 to 95 went into the board first (`boards\src\r5c\`, before and after in `render\r5c_before_after.png`) and then into the recipe and the code. The stone's rim got hold-down slots. The ruler got ticks one can count, the left cheek two marks for half and full power, and the plots i2's own dots. A pull's new part of the curve stays lit behind the pen for 1.5 s. The landing says what power the shift left and what it found, in the rail's window and off the plot.
The arm lost its spring: light, arm, hairline and figure read one value, which rests on the highest point reached while the engine bounces off its limiter. The power pen now crosses its scale at one speed, a third of a second, and stops dead, as a recorder's servo does. The learning gate reads the clutch, but believes the pedal only once it has been seen let go: that byte has not been seen in the real game yet, and one that always reads pressed would leave the curve empty for good.
GitHub's check of `50801512` had one red line, a field of the recipe that nothing read; the size error names it now. The orchestrator's checks of 2026-12-01 came into [RESEARCH.md](RESEARCH.md) as section 11.

### 2026-12-22 · The review pictures start after a practice lap
The dash asks the shared drive (`Cluster::history`) for 43.6 s before each review picture and writes its own lap of 31.6 s into the first of them. Every packet of the lap follows from its time alone: the G runs on a smooth line through 35 points, the speed is the sum of the longitudinal G, and the gears change at set times. The upshifts moved from 99.75% to 98% of the limiter, so that only the state itself reaches it and its strobe starts on the state's first frame. No shared code changed, and the overlay never drives the lap.

### 2026-12-22 · The compact rail got room for a comma
Drawn at full size for the first time since r5c, the compact frames showed the comma of `SHIFT 7,760` and `PEAK 1,480 HP` hanging over the lower edge of its window and off the rail. The compact box allows no type under 42, so the rail grew from 52 to 64, its window from 339 x 42 to 427 x 54, the words took the full layout's own face, whose comma is shorter, and the gear went from 208 to 200 to keep the black under the rail. Board first (`boards\src\r5c\render\r5c_compact_2026-12-22.png`), then the recipe. At the GT-R's scale of 0.438 the glance test gives the gear 16.8:1 or more, the speed 11.7:1, the power 5.6:1 and the ruler 2.7:1 in all six moments.

### 2026-12-22 · Marks point at the gear on the limiter
RL20 changed that evening: on the limiter the gear carries a steady sign beside it, of another shape than the shift's, and no longer pulses. Three signs were drawn over both layouts (`boards\src\r5c\render\r5c_limiter_sign_2026-12-22.png`). Brackets and heavier bars still read as the shift's two cursors; two of the machine's own index marks do not, and give 13.4:1 at the glance, 6.5:1 at the GT-R's scale. The shift stays the brightest state, with 27.2k of light over the rev parts against 11.1k on the limiter. Board and Penpot first, then `Revs::beside_gear`.

### 2026-12-22 · The arm no longer shakes with the engine
The flash audit of the held shift said no: the review's revs move 30 rpm up and down from packet to packet, and the arm with its figure followed them, 9 px at 30 Hz over 108 px of height (42 is the most). A backlash, as LiquidGlass has, would leave the light 30 rpm short of the shift mark. So the arm goes up with the engine on the same frame and stands on the highest revs of the last 0.1 s, at most 1% of the ruler above the engine; an upshift ends that at once. The audits of the limiter hold, of the bounce in the top gear and of the breath style said yes before the change (`renders\motion_2026-12-22\`).

### 2026-12-22 · TJX's own logo in the brand's place
TJX, 21:52 UTC: "For all dashes instead of using Porsche use my logo in the film color the white pearlescent version". Board r6 is r5c with that logo at the light of the print beside it (0.198, its pearl colour kept), 34 px high and 10 px under `MPH`; the code's zone went the same 2 px down. The board also draws its live parts alone now (`METAL=off`), so that a rendered bench can be judged under the real drawing. Over a car display that is only dimmed the dials show between our two machines; on black glass they are gone (`renders\dimmed_2026-12-22\r5c_on_alpine.png`).

### 2026-12-22 · The first look test: not as real as the film
The bench at half size, lamp by lamp, beside TJX's film (`renders\film_look1_2026-12-22.png`). Lit part median .008 against .034, 95th percentile .087 against .262. Four balances of the same lamps, mixed on the processor, brought the light up but not the depth: a flat face seen from straight above mirrors only the one lamp over it, so each bar is one even grey with a 2 px line round it. The arm and the slide came out as flat grey card. The stone has pebbles and black shards; polished gabbro has a fine even grain. The shared film light on the same shapes was darker still (.0112 at the 95th percentile). So the shapes change, not only the light.
