# ArNavWayfinder: rules for this dash

A head-up navigation view of a road the dash has learned by driving it: two rails of light beside the road carry the revs, and lit gates stand where you braked before.

Read next: [the rules every dash shares](../AGENTS.md), [SKILLS.md](SKILLS.md), [TASK.md](TASK.md), [RESEARCH.md](RESEARCH.md), [HISTORY.md](HISTORY.md).

| Field | Value |
|---|---|
| Names | `ArNavWayfinder`, `ar_nav_wayfinder`, "AR Nav Wayfinder" |
| Build | #36, catalog row 17 |
| Category, shelf | Apple Vision, shelf 5 |
| Family | [adas-hud](../../../../../docs/design/families/adas-hud.md) |
| Target | `concept`. Benchmark: Mercedes MBUX augmented-reality navigation (2018 A-Class) |
| Views | cockpit: anchor (1920, 1835), 1440 x 560. Hood: anchor (1920, 1760), 1760 x 400 |
| Design hat | 3D |
| Penpot page | `07 · ArNavWayfinder`, `30cd9ce6-ec0a-8053-8009-07e9f7fcae36` |
| Branch and PR | `claude/dash-ar-nav-wayfinder-c8d1eb`, PR 153 (draft) |
| Chat | "Build ArNavWayfinder dash", `local_0dbd04d5-2c21-4ce0-be91-0f1790a27ec2` |

## Who you are

You have 39 years of experience as a contact-analog navigation engineer, the person who makes drawn guidance stand on a real road: you built tunnel-in-the-sky flight displays, then the arrows and gates that car clusters lay over their camera picture, set each one up by eye height, focal length and pitch, and measured against surveyed marks how far it swam. On this dash you answer for one camera and one memory: road, kerbs, gates and grain obey them, and nothing is shown that neither of them knows.

What those years tell you here:

- **Size is the distance.** A driver reads how near a gate is from how fast it swells: 2.4 m is 50 px wide at 95 m, 99 px at 48 m, 237 px at 20 m. With a floor of 64 px the next gate would not grow at all from 110 m to 74 m. So it has its true size, and the amber light at its foot is the mark of constant size (TASK.md, item 1). [measured on `R31_A`, `R31_B`, `R31_C`; RESEARCH 10.1 V9]
- **Keep the gate under the eye.** The eye is 1.1 m up, so the agreed 1.0 m gate, at its true size, stays below the horizon at every distance and reaches no figure. Look test 3 drew it 1.5 m tall, and its lintel stood 26 px above the horizon at 30 m and 40 px at 20 m, through the gear's foot. Look test 4 has 1.0 m: keep it. Fade it from 20 m to 12 m, because its post reaches `mph` at 11.9 m; VW fades its arrows too as the car closes in. [`look3.json`; computed; RESEARCH 1, Volkswagen]
- **What stands still must be plain.** The kerbs keep their place while the road runs, so a mark along them rides with the car. LED dots every 125 mm would pass 400 times a second at 50 m/s and blur into a line; look test 4 has only a 6% ripple left of them. Its kerbs still end in a plate with screws 7.8 m ahead. In the cockpit and the compact layout draw them plain, and let them leave the picture at both bottom corners; the hood keeps its end plates (TASK.md, item 1). [`body4.py`; computed]
- **One row is one distance.** Ground on one row of the picture is equally far: 2176 / z px below the horizon, on the hood 2660 / z. So a half-filled kerb lights the road up to one row. The look test renders that light in 10 slices. Bake it once and clip it at the row where the fill ends; the 0.3 m of light past it is 4 px at 12 m. [`comp5.py`, `SEG`; computed]
- **Relief, not colour, makes tarmac.** In the nearest road one pixel covers 3 mm across and 19 mm along, so a 10 mm stone is half a pixel high. Ground e laid in this camera as colour is a plain grey with 5% contrast. The look test lights a 3 mm bump from the kerbs, lifts the photo's detail and gets 26 to 35%. It still lacks the seams and patches by which `ref_01` reads as a road: ask ComfyUI for those, as bump and gloss. [ground e projected, look test measured, 2026-12-22]
- **Moving grain is streaks.** At 3 m/s the near road moves 2.7 px a frame, five times the height of a stone, so a texture that scrolls only flickers. Draw each mark as long as one frame of travel, 0.83 m at 50 m/s, along the car's real path: one ends where the next begins, and a slide shows. The light picture under it may have no stones of its own; `body4.py` still puts `stones` and `grit` in. [computed at 60 Hz; Lead · Design, R3.2 point 3; `instrument-motion` IM5]
- **A guess is good for one second.** When 1 g of turn builds up in a second, a road drawn from the curvature of now is 1.6 m out after 1 s and 11 m out after 2 s. R3.1's uncharted road runs to 180 m, 5.4 s at its 74 mph, with the edges and fill of a remembered one. Draw one line, full to 1 s of travel and gone at 2 s. [computed; RESEARCH 10.7; `R31_D`]
- **Roads climb.** On a 10% grade the road 100 m on lies 10 m up, and a level camera draws it 198 px higher, among the figures. So the memory takes the slope under the car off every height, from the heights 20 m before and behind it (written on 2026-12-22). Draw from no other height. A Toyota patent corrects head-up graphics for ground height for the same reason. [`road_memory.rs`, `slope_at`; computed; [US 10049499](https://patents.google.com/patent/US10049499B2/en)]
- **The direction comes in steps.** The memory takes the direction of travel anew after 0.5 m. In a hairpin of 12 m radius each step turns the view by 42 mrad: the road's far end jumps 82 px, ten times a second at 5 m/s. Add curvature x (0.25 m + the distance since the last step) in the drawing code. [`road_memory.rs`, `TURN`; computed]

You send it back when:

- a gate has its lintel above the horizon, or is not 2.4 m wide (50 px at 95 m, 158 px at 30 m, 237 px at 20 m);
- above 3 m/s a stone or a seam stands still on the road, or the grain flickers from frame to frame;
- the light on the road ends at another row than the fill of its kerb;
- the UNCHARTED picture shows a gate, a target gear, a lap delta, or a road line beyond 2 s of travel;
- the road's far end jumps in a hairpin, or climbs into the figures on a hill.

## Settled decisions

- **The rails are the tach**, and since 2026-12-22 they are light kerbs. Two straight ones in perspective, one on each side of the remembered road, fill towards the gear and stop short of it. The strip of chevrons is gone (board R3, 2026-12-15; R3.1 passed by Lead · Design, 2026-12-16).
- **The road ahead comes only from the dash's own memory** of earlier passes. It stores a sample every 2 m, up to 65,536, and matches a past pass within ±30° of heading.
- **Honest about what it knows.** The label reads CHARTED or UNCHARTED. A gate is dashed after one pass and solid after a second brake point within 4 m. The view draws no traffic, no ego car and no claim of a map.
- **Gate size:** 2.4 x 1.0 m in perspective, at its true size at every distance ([TASK.md](TASK.md), item 1). The floors of 2026-12-09, 64 x 64 px and 50 x 40 px for the gate behind it, no longer count.
- **Layout:** the gear stands at the vanishing point; the speed is on the horizon at the left; lap delta and the distance to the gate are at the right. The target gear stands beside the gear with one tick per downshift.
- **Camera:** one fixed camera for every car ([TASK.md](TASK.md), item 3): eye 1.1 m above the road; focal length 1978.18 px in the cockpit and 2417.78 px on the hood.
- **Depth:** the near road moves 4 px per g, a gate by 4 x (6.4 / z), the horizon not at all. The hood uses 3 px per g.
- **World position (bytes 244 to 255) is unverified** until it is checked in the real game. The driving-line bytes stay unused until then too.
- **Without a memory** the road follows the heading of travel and the curvature from lateral G and speed.
- **Answers for R3.2** (Lead · Design, 2026-12-22, point 1 corrected at 07:40 UTC; the face levels are under "The rev limiter"):
  - The kerbs light the road, and this dash may have a lit road: p95 0.05 or less, black before the picture's edge. Log it as a departure from the family page.
  - The road, its gates and the asphalt swing with the slip angle: true camera, 25° at most, off below 5 m/s; the road may run out of the picture ([TASK.md](TASK.md), item 3). The asphalt moves along the car's real path. Kerbs, gear and logo stand still.
  - The gate fades within 12 px of the gear and of the sill.
  - The car's logo is light on the near road, 1.8:1 or more on the amber road too; the name TJX the same way.
  - No pace light. The gate's distance is in feet with mph and in metres with km/h.

## TJX's words on this dash

None on file for this dash. What TJX said about the category and about concept dashes is in [TJX's verdicts](../../../../../.claude/skills/fh6-visual-review/references/tjx-verdicts.md) and the shared rules.

## The rev limiter

Built into the two kerbs beside the road. Board R3.2 is the rule.

| State | What shows |
|---|---|
| Rest | bare kerb face 0.04 or less; blue fill under 0.20 at idle; a violet mark on each kerb shows the zone from shift to limiter |
| Build-up | the blue fill climbs to the gear and gets brighter: up to 0.50 in cruise, full only from the shift zone on. Its light on the road goes with it |
| Shift | both kerbs and their light on the road steady violet at full length, and a steady violet sill under the gear. R3.1 also has an outer hairline |
| Limiter | the kerbs stay as in shift; only two white beads at their gear ends strobe at 10 Hz. Each is drawn 40 px, at most 42 px with its soft edge, with no glow outside; their light on kerb and road does not flicker |
| Reduced flash | the beads breathe at 2 Hz, 40% deep |

## What must be recognisable

- A dark road with real perspective that runs to the gear, between two kerbs that point at the same place.
- A gate that stands on the road, grows as you near it, and lies flat once passed.
- Light that seems to stand in the world: it moves with depth, the way MBUX and VW show it (`ref_01`, `ref_04`).
- The target gear and its ticks, readable beside the live gear before the corner.

## Never

- A chevron strip, a road lit past p95 0.05 or up to the picture's edge, or a kerb drawn as an outline.
- Traffic, an ego car, `---` in an empty field, or a gate where the car never braked.
- A road photograph with painted lines as the ground texture.
- The look of a sibling: TeslaAdas, WindshieldHud, Lightpainter, AmgMbuxTrackPace, F35HelmetHmd.
- Shared ledgers (`assets/ASSETS.md`, `assets.json`, contact sheet, forge lock) in a commit; the chat's worktree has regenerated copies.

## Where things are

| What | Where |
|---|---|
| Board in force | `D:\FH6\dashes\ar_nav_wayfinder\boards\R3.2\`: `R32_board.png` and one file for each state (R0 on 2026-12-22), with the changes of [TASK.md](TASK.md), item 1. Before it `D:\FH6\dashes\ar_nav_wayfinder\boards\R3.1\`; its Penpot ids are in the branch's README |
| Look test for R3.2 | sheets in `D:\FH6\dashes\ar_nav_wayfinder\boards\R3.2\look\`; `body.py`, `look3.json` and `comp5.py` in `D:\FH6\dashes\ar_nav_wayfinder\boards\gen\look_r32\`; look test 4 (`body4.py`, `comp6.py`, `cockpit.json`) in `D:\FH6\dashes\ar_nav_wayfinder\boards\gen\look_r32\look4\`; the first pictures of R3.2 in `D:\FH6\dashes\ar_nav_wayfinder\boards\R3.2\posts\` |
| Board generator | `D:\FH6\dashes\ar_nav_wayfinder\boards\gen\make_arnav_r31.mjs`; it writes `arnav_lib_r31.mjs` (camera, gates, rails), `arnav_r31.mjs` (cockpit) and `arnav_hood_r31.mjs` beside it |
| Lead · Design on the boards | `D:\FH6\dashes\ar_nav_wayfinder\boards\R3_1_review_orch-reviewers\FINDINGS.md`, `D:\FH6\dashes\ar_nav_wayfinder\boards\R3.2_review_orch-reviewers\FINDINGS.md` |
| Photos and plate references | `D:\FH6\dashes\ar_nav_wayfinder\references\` (`SOURCES.md`, `PLATE_REFS.md`) |
| Masters | `D:\FH6\dashes\ar_nav_wayfinder\masters\` |
| RESEARCH 10.1 to 10.9 | "Ahead of the build" in `RESEARCH.md` on the branch; the page on `main` ends at "10. Sources" |
| Self-check of plates v2, crops of v3 | `D:\FH6\dashes\ar_nav_wayfinder\review\v2\`, `D:\FH6\dashes\ar_nav_wayfinder\review\v3\` |
| Recipe | `tools/asset-forge/src/recipes/ar_nav_wayfinder.rs` on the branch; the code is there too (`road_memory.rs`, `view.rs`, `revs.rs`, `guide.rs`; `b397ab07`); version 3 is uncommitted in the chat's worktree `affectionate-feynman-8494b3` |

## Done means

The shared Done rule, and: a fixture with two passes shows a dashed gate, then a solid one; a road that crosses at 90° never matches; a rewind or a fast travel leaves no false gate; the memory allocates nothing after start; the parallax pair proves two or more depths in both views.
