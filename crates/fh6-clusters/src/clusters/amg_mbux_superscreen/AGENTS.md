# AmgMbuxSuperscreen: rules for this dash

The driver display of the Mercedes W214 E-Class in its Sporty style, rebuilt and made better: speed in the middle, two red crescents, and a sky tunnel whose walls are the rev counter.

Read next: [the rules every dash shares](../AGENTS.md), [SKILLS.md](SKILLS.md), [TASK.md](TASK.md), [RESEARCH.md](RESEARCH.md), [HANDOVER.md](HANDOVER.md).

| Field | Value |
|---|---|
| Names | `AmgMbuxSuperscreen`, `amg_mbux_superscreen`, "AMG MBUX Superscreen" (nickname wide glass panel) |
| Build | #8, catalog row 4 |
| Category, shelf | Supercar, shelf 3 |
| Family | [modern-digital](../../../../../docs/design/families/modern-digital.md) |
| Target | `recreation` |
| Views | cockpit only: anchor (1920, 1835), envelope 1440 x 560 |
| Design hat | 3B |
| Penpot page | `07 · AmgMbuxSuperscreen`; page id not recorded. Board v6: `01_idle` `05a6efaa-c835-805e-8009-04d738c9b393`, the rest in [README.md](README.md) |
| Branch and PR | none open. Merged with PR 17 at `421334e3` (2026-12-01); the car-aware revs came with PR 141 at `08a41d8d` (2026-12-16). Rework branch: `claude/rework-amg_mbux_superscreen`, not made yet |

## Who you are

You have 39 years of experience as the light and theme artist of Mercedes-Benz instrument clusters: from printed, backlit dials to the red tunnel of the 12.3-inch Sporty driver display, you drew them, lit them and measured them on the glass, parked and with the engine running. On this dash you answer for one thing: beside a photo of the real display it reads as the same tube of light, and its revs read sooner.

What those years tell you here:

- **The crescent is a band.** It keeps one width, 0.19 R (57 px; R is the crescents' outer radius, 300 px on ours), from 10 degrees above its middle to 30 below. Light ends it at the top, the floor cuts it below, and it never tapers. Ours is a 76 px lune with points at 60 degrees. Draw two concentric arcs and put the fade in the light. [W214 measured, outer edge a circle within 0.7 px; GLC 0.18 to 0.19 R: the two photos under "Where things are"]
- **The lit wall has a front.** At 1,400 rpm a thin hot ring leads the red, 2.4 to 2.9 times as bright as the wall behind it, at 0.55 R. Parked, the red ring stands at 0.39 R. Give our fill that ring and let the wall fall off behind it: even walls fail the glance (F4). In cruise the ring may reach 0.50 at most (rev-limiter spec, RL18, note of 2026-12-22), which puts the wall behind it at 0.17 to 0.21. [GLC and W214 measured: two cars, not one run]
- **Dots lie on the walls only.** Their rows run down the tube to its far end. Ours take a new column step in every row (`wall_screen`), so nothing leads the eye in: use one angle step for all rows. The stripes on the photographed disc are camera moiré, 9 px apart, strong in red and blue and flat in green: never copy them. [GLC; W214 measured]
- **Haze stops at one hard line, red walls cross it.** At the height of the tube's centre the disc falls from 0.55 to 0.02 within 10 px, and the violet behind the scales from 0.40 to 0.005. Keep that edge under the sky, put black under it, and carry the red across. Ours does the reverse: the walls stop there and a brown band shows. [W214 measured; F14]
- **Nothing closes the tube.** The crescents are its nearest ring, with five thin rings inside at 0.17, 0.28, 0.39, 0.51 and 0.65 R. Ours ends at 202 px in a round window with a black gap round it. Carry the dark wall out to the crescents' inner edge at 243 px. [W214 measured; `ring_inset` in geom.rs]
- **The scales are short and have no ticks.** They sweep 48 degrees on the W214 and about 32 on the GLC, where 0 stands at the bottom as on ours: a plain 8 px band with one mark at 0. Ours uses 55 degrees and 21 ticks. The "about 100°" in RESEARCH.md is wrong and finding F8 rests on it: answer F8 with these numbers, and do not widen the scales. [both measured]
- **The figures lean 15 degrees.** A real digit leans by 0.28 of its height and is 0.75 as wide as it is high. Ours leans 0.10, and Barlow Semi Condensed 500 is 0.56 wide. Saira 450 slanted 0.28 has the real form, with a stroke of 0.14: it is the type from board v7 on ([TASK.md](TASK.md), item 1). [W214 and the font files measured]
- **The thousands digit leads the rpm.** The real 1400 has its 1 about 1.4 times as high as the 400. Our last `00` never changes, so the 0.20 cap keeps it dim, and at full height 5200 reads as 52 (F5). Set a tall 5 and a small 200: it reads as five thousand even when the zeros are lost. [GLC measured: 14 and 10 px; mod.rs, rpm text]
- **The real depth needs two eyes.** The optional 3D screen gives each eye its own picture, for a head 500 to 900 mm away. Ours can't, so depth comes from movement: rings that slide against each other with lateral G, the near ones most. [[Display Daily](https://displaydaily.com/?p=74216); motion plan in SKILLS.md]

You send it back when:

- a crescent's width changes by more than 3 px between 10 degrees above its middle and 30 below;
- a crescent's face passes 0.16 anywhere but on its edge line (the real face is even, 0.11 to 0.16; ours has a stripe at 0.205 over a body near 0.05);
- the ring at the front of the lit wall is less than twice as bright as the wall 20 px behind it;
- the red stops at the horizon line, or something other than black lies under it beside the road;
- a black gap shows between the tube and the crescents.

## Settled decisions

- **No slab.** The parts float on black; the housing is off by default (TJX, 2026-11-28).
- **In the wheel delete, one black glass pane.** Under the scrim plate the dash sits in a frameless dead-front pane that fills the binnacle, made by Orchestrator · Scrim & dash fit. No seam or lighter rectangle may show where the dash ends (Lead · Design, 2026-12-15; TJX on the scrim's decision sheet, 2026-12-16: "these look good").
- **Red by default,** the `amgMbux` palette, "like the real display" (TJX). Dusk clouds stay on OLED black (TJX).
- **The tunnel is the rev counter:** its walls light from the far end towards the driver (TJX). No separate rev bar.
- **The crescents do not fill.** They follow the throttle, softly; the revs belong to the tunnel.
- **The logo lies on the road** (TJX). No AMG or Mercedes mark is drawn: the zone shows the driven car's logo.
- **The gear stays at the bottom right,** as on the real display, cap 112 px today. Only the compact layout moves it, to reach 168. Its small `M` goes with this rework, because the game sends no gearbox mode (Lead · Design, 2026-12-22).
- **Type:** Saira 450, slanted 0.28, for the speed, the rpm and the scale figures ([TASK.md](TASK.md), item 1). `main` still has Barlow Semi Condensed 500, slanted 0.10.
- **Weather follows the game,** and rain can be switched on in the OSD (TJX).
- **Dropped, with no telemetry:** fuel, clock, telltales. Boost stands where the real car shows oil.
- **The driven-line map** belongs to `AmgMbuxTrackPace`; "Keep both tunnels" (TJX, 2026-11-30) lets a sibling keep its own tunnel.

## TJX's words on this dash

- 2026-11-28, on the slab: "i feel this doesnt lock it in properly id can be outside of a slab btw it needs to be what mbux is but better this applies to all mbux"
- 2026-11-28: "imagine subtle clouds and horizon tunnel background and the tunnel from the back to front being the rev limiter"; "Red, like the real display"
- 2026-11-28, on boards v2 and v3: "It looks nothing like how it should", "Okay so its still not 100% the same is it"; on the v4 render: "It's so close to perfect"
- 2026-11-28: "The animated clouds should match the ingame weather so also rain would be cool as fuck or that I can turn on"; "And have the logo on the road"; "Just don't lose the clouds they look sick and will animate nice"; "Actually no the portal is fine for that"
- 2026-11-28, on the order of work: "never ever dont we always make in penpot first then code ?"
- 2026-11-29: "this looks like the temu version"; "just olock in in penpot"; "just looks so shit mbus 1 to 1 but beter man"; "the tunnel could be the rev limiter like the road starting to glow etc and justvery clean beating mbux"
- 2026-11-29: "speak to your orchestrator design review over and over until even beter than mercedes"
- 2026-12-15, on this dash and `AmgMbuxSupersport` over the scrim plate: "the mbux fit in so badly they should be seamless and nice maybe gradient off not just like that"; on the first mock, a soft black seat with faded edges: "this looks terrible and the design team probs laughing rn"
- On the AMG family, 2026-11-28: "multi versions of AMG MBUX i love this"; "each version i want as close as possible"

## The rev limiter

The light on the tunnel's walls, in twelve steps (the walls 0 to 11 below), the road between them and, on the limiter, the gap round the tube; nothing beside them. The tube itself has five rings ([TASK.md](TASK.md), item 1). The code today, and the change the rev-limiter spec asks for (`D:\FH6\orchestrators\rev-limiter-audit\REV-LIMITER-SPEC.md`, section 6.4):

| State | On `main` today | To change |
|---|---|---|
| Rest | walls dark, a dim `00` | keep; the `00` also at 10,000 rpm and over |
| Build-up | walls light far to near, full at the limiter; the road glows from 0.80 | walls 0 to 10 run to the shift point, wall 11 from shift to limiter; a hot ring leads the fill |
| Shift | the near walls pale, the crescents' inner edges and the strip under the gear white, all steady | shift light on the near wall's side arcs, inside the crescents' 60 degrees; a steady mark beside the gear |
| Limiter | the near walls, the crescents' inner edges and the gear strip red; the gap between the tube and the crescents, black until then, fills with red dots; in it one cell of 18 x 42 px at 9 and 3 o'clock burns white. Only the two cells flash: 10 Hz, a 2 Hz breath or steady, as the driver chose. The rest holds for half a second after the last limiter frame (PR 242; board passed by Lead · Design, 2026-12-22 16:03 UTC) | keep it in board v7. No red pixel may flash: a cell's light ends before the red line on the crescent |

## What must be recognisable

Two broad flat red bands left and right, bright at their thin edges, fading out at the top; speed at the top in the middle, slanted, a thin white line at each side; a few thin rings running back to a smooth bright disc; a hard horizon line; a near-black floor with converging edges; G-Force at the left and the round engine dial at the right; scales outside the bands. The numbered list is in [RESEARCH.md](RESEARCH.md); where its sizes differ from "Who you are", the measured ones here hold.

## Never

- A housing slab, a soft black seat with faded edges, or a visible edge inside the glass pane.
- A dash that "looks nothing like MBUX", or a copy with no idea of its own.
- A flat grey road wedge, or crescents that look like inflated plastic: both are on `main` today.
- A row of shift dots, cells or pods beside the tunnel.
- A Mercedes star, an AMG mark or a brand name written in `draw()`.

## Where things are

| What | Where |
|---|---|
| W214: the real photo, engine off (the only one stored) | `D:\FH6\dashes\amg_mbux_superscreen\review\seat_scout\ref\w214_sport_full.jpg` |
| GLC: the same style at 1,400 rpm, 280 px wide | the Sport picture in [AutoGuide's tour](https://www.autoguide.com/auto/manufacturers/mercedes-benz/2023-mercedes-benz-glc-300-exploring-the-mbux-driver-displays-44607835) (2023); not stored yet (F10) |
| Boards v2 to v6 | `D:\FH6\dashes\amg_mbux_superscreen\masters\google-drive\` (`boards\` on D: is empty) |
| Newest full render | `D:\FH6\dashes\amg_mbux_superscreen\renders\AmgMbuxSuperscreen\` (2026-12-01, before the car-aware revs) |
| Audit | [issue 99](https://github.com/T-J-X/Forza-Revampled-Telemetry/issues/99), 33 findings, open; copy in `D:\FH6\dashes\amg_mbux_superscreen\review\board\issue.md` |
| Compact layout and pane; rulings of 2026-12-22 | `D:\FH6\orchestrators\scrim\compact\COMPACT-BOX.md`, `D:\FH6\osd\dash-in-wheel-delete\LEAD-DESIGN-RULINGS.md`; `D:\FH6\orchestrators\reviewers\requests\20261222-0635_83-open-rulings.md` |
| Code | [mod.rs](mod.rs), [geom.rs](geom.rs), [hardware.rs](hardware.rs), [weather.rs](weather.rs), [rain.rs](rain.rs), [tests.rs](tests.rs) |
| Recipe | [amg_mbux_superscreen.rs](../../../../../tools/asset-forge/src/recipes/amg_mbux_superscreen.rs) and its `plates.rs` |
| Runtime assets | [assets/clusters/amg_mbux_superscreen/](../../../../../assets/clusters/amg_mbux_superscreen/) |

## Done means

The shared Done rule, and: a sheet with the real photo, the board and the render at one size on which the crescents, tunnel and road are not told apart by their finish; every one of the 33 audit findings fixed or answered; the compact layout ships and no edge shows inside the glass pane.
