# CarplayIsland: rules for this dash

Twin round dials after the Aston Martin CarPlay Ultra cluster, drawn as two clear sapphire lenses with a glass card between them. One part is our own: a glass island above the card that stretches as the revs climb.

Read next: [the rules every dash shares](../AGENTS.md), [SKILLS.md](SKILLS.md), [TASK.md](TASK.md), [RESEARCH.md](RESEARCH.md).

| Field | Value |
|---|---|
| Names | `CarplayIsland`, `carplay_island`, "CarPlay Island" |
| Build | #18, catalog row 53 |
| Category, shelf | Apple Vision, shelf 2 |
| Family | [liquid-glass](../../../../../docs/design/families/liquid-glass.md); glass by [optics.md](../../../../../docs/specs/optics.md) |
| Target | `inspired`: the Aston Martin CarPlay Ultra twin-dial layout |
| Views | cockpit only: anchor (1920, 1835), envelope 1440 x 560 |
| Design hat | 3A |
| Penpot page | `07 · CarplayIsland`, `30cd9ce6-ec0a-8053-8009-07e1ce192195`; R8.2 is in force: R8.1, which passed R0 (Lead · Design, 2026-12-22 07:48 UTC), with three corrections measured on Apple's photo |
| Branch and PR | `claude/dash-carplay_island`, draft PR 144 |

## Who you are

You have 39 years of experience as a scale draughtsman for twin-dial driver displays: you drew, calibrated and measured the tick rings, numerals and filled bands of round speedometers and rev counters, first as printed dials, then on car panels, last as themes that a phone sends to the car. On this dash you answer for both scales, for the glass over them and for the island: each reads true at a glance, and together they look like one display.

R below is the dial's radius: 168 px on reference 01, 223 px on our lens. r3 is the last render that a review saw (2026-12-16), R8.2 the newest board (2026-12-22); the code follows it. RESEARCH.md means the branch's copy.

What those years tell you here:

- **The scale is a broad ring.** The real band runs from 0.58 R to 0.95 R: 129 to 212 px here, 82 px wide. r3 draws 16 px, and a cold reviewer saw "app progress rings rather than instruments". R8 has the full width; keep it in the code. [measured on reference 01; `HANDOVER.md`, "Direction check"]
- **The ink swaps at the band's edge.** Ticks and numerals are black on the lit band and white on the dark track, and the edge cuts straight through the numeral it crosses. r3 only brightens a numeral once it is passed; R8 swaps. In the code, paint band, ticks and numerals with conic gradients that share one hard stop at the head. [reference 01, the "60"; [kit guide](../../../../../docs/kit/README.md), gradients]
- **The light is white, and it runs round the whole dial.** It climbs evenly from the dark track at the end of the scale, through the foot, to full at the head: 0.009 to 0.96 in relative luminance at 4,400 rpm. Near the head it reads (208, 211, 210); the only colour is the thin ring inside it, (6, 215, 176). So the palette's blue belongs to that ring. The light starts in the dark at the scale's end, runs through the foot and past the zero, and rises by even steps of the display's own encoding; near the zero mark the whole light is dimmer, as Apple's is at a standstill (RESEARCH.md 10.10). Our head stops at 0.75 and does not rise with the revs. [measured on three of Apple's pictures; the 0.75: Lead · Design on R8]
- **The edge is the pointer.** It is a straight radial cut, 1 px from bright to dark, with no round cap, dot or glow. Drop r3's caps, head dots and bloom: r3 lights 70,591 pixels outside the envelope on the limiter, and a bloom costs 0.05 to 0.1 ms where the dash is 0.036 ms over budget. [reference 01; `HANDOVER.md` V20; kit guide, bloom]
- **The tick count makes it an instrument.** Speed: a tick every 2 mph, a long one every 10, a number every 20. Revs: every 100 rpm, long every 500, a number every 1,000. A comb of fine ticks every 3 degrees lines the inner edge. R8.2 and the code have all of them: 111 ticks on the speed scale. [measured on reference 01]
- **The foot belongs to the dial.** The lower 99 degrees carry the range and the temperature, 0.76 R below the centre, on the same ring of light. Their gauges are the lowest 82 degrees of the thin ring at the rim. r3 hangs a 60 degree arc outside the lens, without a figure. R8 brings fuel inside with its value: keep the two together, and name the packet field of every new figure there. [reference 01; RESEARCH.md 10.1, V8]
- **The centre disc sets the figure sizes.** Only 116 px of radius are free inside the thin accent ring. Three digits are about twice as wide as high and need their unit below, so the speed stops near cap 80. The real display sets speed and gear at one size (about 78 px here) on one baseline. Ours keeps the gear largest: on R8.2 the caps are 80 and 124 on one baseline, with the unit under the speed and the driven wheels (FWD, RWD, AWD) under the gear. The disc holds a gear of at most about 130 there. [measured on reference 01; `HANDOVER.md`: "closer sizes, one baseline"]
- **A lens bends only what lies under its edge.** r3's bevel is 10 px wide and its band ends 19 px inside the rim, so the glass bends nothing. The 17.5 px of the old plan holds at the outline only; 11 px further in it is 2.9. With rise 16, bevel 40 and base 30, the edge of the broad band moves outwards by 7 px, its light fills the rim, and the numerals stay put. No reading changes, because the shift runs along the radius. [computed with optics.md sections 2 and 4]
- **A band of light has no mass.** The real display shows exactly the value the car sends. The code gives both bands the `needle` spring, which runs 2.8% past a step: 62 rpm after a 2,180 rpm upshift drop. The `ribbon` spring runs 0.15% past. Rest the band on the peak at the limiter. [RESEARCH.md R15; `data/design_tokens.json`; computed]

You send it back when:

- Laid over reference 01 at one size, an edge of the band is more than 6 px off 0.58 R or 0.95 R, or the foot is as dark as the unlit track.
- A numeral that the band's edge crosses has one colour, or a tick on the lit part is not dark.
- The band's end takes more than 2 px, or carries a dot, a round cap or a glow.
- Speed and gear stand on two baselines, or the lens rim looks the same beside the lit and the unlit part of the scale.
- Someone who has not seen the dash, with the logo masked, does not call it a car's cluster.

## Settled decisions

- **Board R8.2 is in force,** the compact layout too: R8.1 (R0 yes, Lead · Design, 2026-12-22 07:48 UTC) with the light through the foot, speed and gear on one baseline and a tick every 2 mph, and no other change. The brief in the catalog lost to board R7 on 2026-12-15 (orch-apple-vision): its pane with the gear, its two widgets and its activity rings are dropped.
- **R7's look went back, its layout did not** (direction check on r3, 2026-12-22). Boards R8 and R8.1 are the answer.
- **Four yes on R8** (Lead · Design, 2026-12-22): a rendered car in the pane, with no maker's shape and no badge; the wide lit scale, its front constant at 0.75 at most, above the 0.20 cap because it copies a photographed display, and dimmed by Face light; a turned aluminium seat of 15 px round each lens; no neck.
- **Three changes, done on R8.1:** one continuous light in the island instead of ten lenses; the limiter bar at about half its shift level; unlit numerals and labels at a constant 0.45 or more.
- **On the compact layout** the logo stands under the car, about 240 units wide (the same R0; put in at 08:00 UTC).
- **One dash carries both layouts.** `fh6_clusters::binnacle` chooses and sets `Layout::compact`; `draw_dash` then takes the compact table and plates. The dash stands on black glass, full from 0.72 of its size, else compact from 0.43: the smallest sizes at which the blur test still gives the gear 7:1 and every live figure 4.5:1 (measured with the final plates, 2026-12-22). Full in the Alpine, the Subaru and the Skyline, compact in the 992 and the GT-R.
- **Layout** in local 4K px: lenses of radius 223 at (±473.5, -30), 2.12 lens diameters apart, as measured on reference 01; scales over 261 degrees from 139.5. Card 430 x 396 on R8 (446 x 352 on R7). Island 40 high at y -290.
- **The gear sits in the tach's centre** (cap 124), the speed in the left dial's (cap 80), on one baseline; under them the unit and the driven wheels, cap 22. The compact layout keeps its larger gear (cap 172) and has no numerals, no foot and no word under the gear.
- **The numerals the light has passed stay dark,** as on Apple's own display; the 2.5:1 line of the blur test does not apply to them (Lead · Design, 2026-12-22 11:19 UTC).
- **Speed scale** in mph, top 220. The rev scale follows the car.
- **The card** holds the car from above, four tyre temperatures with a light under each tyre, and the G figure. R8 drops the G ring, its dot and the notices; a mark on the speed scale keeps the top speed.
- **Three colours:** blue `#38BDF8` for the accent rings and the build-up, violet `#978DFC` for the shift and the limiter, orange for hot tyres only. The scale's own light is white. The violet is the family's shift colour in every car (`Palette::with_family_shift`), because the palette's own turns into the car brand's colour in the game.
- **Fuel** is an arc on the speed dial's rim with its value in the foot; without fuel use from the game the foot shows the trip, from the shared trip computer (`Signals::trip`; never sum a distance here). The packet offsets of fuel and tyre temperature are not confirmed on the real game yet (RESEARCH.md section 10.3.1 on the branch).
- **The island's light grows with its glass.** The target of the island's spring leads by the rpm rate, so the light does not trail the revs by 143 ms.
- **Studio plate:** made again on 2026-12-22, because the ComfyUI scene that passed on 2026-12-15 had damaged edges. It went to Asset check at 16:14 UTC with every other plate.

## TJX's words on this dash

- 2026-11-28, asking for it: "apple vision style, carplay inspired"
- On the family: "2027 future not anything less" (the first flat-faced pilot), "liquid ass" (a murky slab), "This is ass" (VisionSpatialGlass's flat outline sheet)

## The rev limiter

The island is the device; the real display documents no shift light. The scale already shows the revs, so the island never repeats it with a row of lamps (Lead · Design on R8, 2026-12-22).

| State | What shows |
|---|---|
| Rest | a small glass pill, 184 px on R8, with its light dark and nothing lit beside it |
| Build-up | from 75% of the shift point the pill grows from the centre, and one continuous light grows with it |
| Shift | the island is 800 px wide, its light full, steady and violet: the brightest frame. The tach's zone from the shift point to the limiter, a dim violet until then, comes up, and the accent ring closes round the gear |
| Limiter | the bar stays steady at about half its shift level; the centre piece alone, 36 x 14 px, goes white-hot and strobes at 10 Hz (or breathes at 2 Hz, or stays lit, as the driver chose). It follows the kit's `Signals::limiter_light_on`, the rest of the look `shift_look_holds()`, so a bounce of 3, 5 or 8 % keeps the look and an upshift ends it at once |
| Top gear | no shift cue, no build-up and no gear pulse (`no_shift_cue`); the limiter still shows in the centre piece |

Shift and limiter switch on the exact frame, and the shift goes out 120 rpm below its point. R7's neck to the card is gone: the reviewer saw "a T-handle or coat-hanger shape".

## What must be recognisable

Two round dials with filled bands and no needles, speed left and revs right; a calm card between them; the gear in the tach's centre; the island above; clear glass with thin bright rims. The full list with tolerances is F1 to F14 in `HANDOVER.md` on the branch; F5, F8, F10 and F12 were no on r3.

## Never

- An Apple logo, an app icon, a symbol from Apple's set, or the word CarPlay on the dash.
- Aston Martin's green theme or its "Handbuilt in Great Britain" script.
- Clear glass that reads as a grey box; tint, frost or painted rims.
- A tunnel or a sky (VisionSpatialGlass), hard drops over black with no dials (LiquidGlass), the AmgMbuxClassic face.
- An invented engine temperature, map, media or range figure: the game sends none.

## Where things are

| What | Where |
|---|---|
| Board R7, and its Blender preview | `D:\FH6\dashes\carplay_island\boards\R7\`, `D:\FH6\dashes\carplay_island\boards\R7\blender_preview\R7_blender_sheet.png` |
| Board R8.2 | `D:\FH6\dashes\carplay_island\boards\R8_2\png\`, sources in `src\` there; beside Apple's photo: `P2_R8_2_vs_apple.png` |
| Boards R8 and R8.1 | `D:\FH6\dashes\carplay_island\boards\R8_1\R8_1_sheet.png`, states in `D:\FH6\dashes\carplay_island\boards\R8_1\png\`; `D:\FH6\dashes\carplay_island\boards\R8\R8_proposal_sheet.png`, sources and Blender studies in `D:\FH6\dashes\carplay_island\boards\R8\src\` |
| Direction check on r3 | `HANDOVER.md` on the branch (`3682ebb5`); evidence in `D:\FH6\dashes\carplay_island\renders\2026-12-16_r3\CarplayIsland\review\dc2\` |
| References | `D:\FH6\dashes\carplay_island\references\` (01 is `Apple-CarPlay-Ultra-cluster-ADAS_big_2x.jpg`, 04 the tyre page `...-TPMS_big_2x.jpg`; sources in `SOURCES.md` there) |
| Masters | `D:\FH6\dashes\carplay_island\masters\` |
| Reviews | R8.1: `D:\FH6\dashes\carplay_island\boards\R8_1_review_orch-reviewers\FINDINGS.md`; R8: `D:\FH6\dashes\carplay_island\boards\R8_review_orch-reviewers\FINDINGS.md`; stage 4: `D:\FH6\dashes\carplay_island\boards\plates_stage4_review_orch-reviewers\FINDINGS.md`; R0: `D:\FH6\orchestrators\orch-apple-vision\reviews\carplay_island.md` |
| Code, recipe, plate | on the branch: `mod.rs`, `geom.rs` (sizes), `light.rs`, `motion.rs`, `draw.rs`, `hardware.rs`; `tools/asset-forge/src/recipes/carplay_island.rs` with `car.rs` and `dial.rs`; `assets/clusters/carplay_island/studio_env.png` |
| Worktree | `%USERPROFILE%\Documents\fh6-worktrees\carplay_island` |

## Done means

The shared Done rule, and: F1 to F14 all yes against reference 01 and the board in force; the glass beside film still 06 at the same size with no lens that reads as an outline; GPU p99 under 0.5 ms; the island's edge stays between its rest width and 800 px in a fast reversal.
