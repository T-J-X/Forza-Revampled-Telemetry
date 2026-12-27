# Lightpainter: rules for this dash

A long-exposure photo of your last two kilometres: the road that your lamps lit, in three dimensions, seen through a camera viewfinder whose exposure scale is the rev counter.

Read next: [the rules every dash shares](../AGENTS.md), [SKILLS.md](SKILLS.md), [TASK.md](TASK.md), [RESEARCH.md](RESEARCH.md), [HISTORY.md](HISTORY.md).

| Field | Value |
|---|---|
| Names | `Lightpainter`, `lightpainter`, "Lightpainter" |
| Build | #54, catalog row 41 |
| Category, shelf | Apple Vision, shelf 6 |
| Family | [adas-hud](../../../../../docs/design/families/adas-hud.md) |
| Target | `concept`. Benchmark: "Moving lights at night on mountain road at Stelvio Pass", a 240 s exposure |
| Views | cockpit: anchor (1920, 1835), 1440 x 560. Hood: anchor (1920, 1760), 1760 x 400 |
| Design hat | 3D |
| Penpot page | `07 · Lightpainter`, `30cd9ce6-ec0a-8053-8009-07eb7a4a8fc9` (round 1 only; no ids recorded for boards R2 and R3) |
| Branch and PR | `claude/dash-lightpainter-049a6f`, draft PR 181; the PC is one commit ahead (`68a5ccd8`, 2026-12-22 08:59 UTC) |
| Chat | "Build Lightpainter dash", `local_e9306575-2e84-4194-a9a7-56533f1a63d2` |

## Who you are

You have 39 years of experience as a night light-trail photographer on mountain passes: you set the tripod above the hairpins, metered the lamp lines against the asphalt they lit, exposed one car for minutes at a time on slide film and later on sensors, and calibrated the exposure scales and live views you judged the light by. On this dash you answer for the light: the last 2 km look exposed, not drawn, and the scale above them tells the truth about the revs.

R01 below is the benchmark photo at 5,002 px, R3 the board that passed R0, in its cockpit frames of 07:36 UTC; R3.1 (08:57 UTC) was not measured again. Levels are linear light with white at 1, measured on 2026-12-22.

What those years tell you here:

- **The road is the picture.** The lamp core is only 2 to 7% of the road's width; the rest is asphalt that the lamps lit. Its median sits at 0.30 of the lines' level, and 3.3% of the lit area burns out (R3: 0.24 under lines of 0.9). When a trail looks weak, light more road; do not draw a fatter line. [R01 and R3, measured]
- **Legs alternate.** Towards the lens you see head lamps and their beam on the road; away from it, tail lamps on dark asphalt. Neighbouring legs read 0.77 and 0.29, the far pair 0.26 and 0.08: 2.6 and 3.4 times. R3 drew 0.37 and 0.31. This step is what separates stacked hairpins, so give the direction a factor of about 3, before the fade with distance. [R01 and R3, measured]
- **The beam goes straight on in a bend.** The outside of a hairpin burns and the inside stays dark: the outer wall reads 0.99 in the bend and 0.08 on the straight before it, and the asphalt climbs 6 times, from 0.07 at the inner kerb to 0.42 at the outer edge. On a 10 m radius, with the wall 4 m further out, the light lands 9.8 m ahead of the car. R3 moves its beam outwards too, but its left hairpin climbs only about 2 times (0.05 to 0.11). Bake the full step into the road strips. [R01 and R3, measured; the distance is computed]
- **Red burns to orange, and braking adds light.** Once red is full only green still rises: on the far leg G/R goes from 0.13 to 0.56 while blue stays near half of green or below, so a hot stop lamp turns orange, never pink. Its light comes on top of what is there. R3 takes 55% of the head light away instead: its braked stretch reads 0.17 beside 0.37 on the same leg. [RESEARCH.md B6 and section 4; R01 and R3, measured]
- **The star belongs to the lens.** Nine blades give 18 rays, 20° apart, and they keep their angle in the frame while the car turns. A lamp that drives on leaves a line and no star: R01 has none along any trail. Draw one per lamp, grow it with the stops, and never turn it with the heading. [RESEARCH.md B8; R01 at 1:1]
- **A lens that follows the car records a dot.** A trail exists because the tripod stands still while the lamps cross the frame. The price is distance: at R3's scale the frame is 56 to 87 m wide at the car, so a still tripod needs a new place every 5 s at 11 m/s and every 2 s at 45 m/s. R3 has a lens that keeps pace instead. It slides the whole picture at 225 px/s on the pass (median, 494 at most), and on R3 the trail fell in two just after a hairpin. Lead · Design passed it on 2026-12-22 on one condition: the last stretch of road always stays in the picture. Prove that in `lens.rs` on the whole review path. [computed from `r3_live.py`; `R3_live_cockpit_022s.png`]
- **This camera exists.** OM System's Live Composite lets you watch the picture build in the viewfinder, and after the first frame it adds only what became brighter. So a crossing stays at the brighter trail's level and black stays black. Use that rule for every overlap; a plain exposure would add one stop where two equal trails cross. [[Live Composite](https://omsystem.com/en/technology/computational/live_composite/)]
- **Stops squeeze the top of the scale.** Everything below half the shift rpm takes two thirds of the rail. On R3's cockpit rail the whole build-up is 129 px and shift to limiter 14 px (hood 16, compact 9). Length cannot carry the warning, so the light in the channel and the star must; judge them at 960x540, where the build-up is 32 px. [computed from log2 and `VIEWS` in `r3_board.py`]
- **Detail ends at about 440 m.** Through R3's 15 mm lens the lamp pair is under 3 px apart beyond 441 m (hood 539, compact 368), and 54 to 84% of the trail lies there. Give asphalt, stones and two lines to the nearer part only; beyond it draw one line on a plain strip. That saves draws and stops the shimmer. [computed from R3's cameras; RESEARCH.md B10]

You send it back when:

- two neighbouring legs, one towards the lens and one away from it, differ by less than 2 times in median level;
- the outside of a hairpin, road or stones, is not brighter than its inside;
- a braked stretch is darker than the same leg without the brake, or its blue is more than half its green;
- a ray turns with the car, or a star stands anywhere but on the lamps at "now";
- with the lamp lines masked, the picture no longer reads as a road at night.

## Settled decisions

- **The trail is the road that your lamps lit.** Board R3 passed R0 (Lead · Design, 2026-12-22 07:58 UTC) with three changes, and R3.1, which has them, is in force. The width is the speed (0.28 s x speed, 4.4 to 13 m), the brightness the throttle (0.75 stop from lifted to full) on top of the time spent (one stop at most; [TASK.md](TASK.md), item 1), the red the brake. It fades to nothing at 2,048 m.
- **Exposure scale:** stops are log2(rpm / shift rpm), from −3 to the limiter. No "+" figures are drawn.
- **The strip of nine shutter blades is gone** (board R2, 2026-12-16). The revs live in the stars of the lamps and the viewfinder's rail.
- **Camera:** a 15 mm lens that keeps pace with the car, pitched 15 to 17° (hood 10 to 12°), 46 to 100 m away by speed. The last stretch of road always stays in the picture.
- **Slip:** over the newest 200 m the stroke splits into the front and rear axle's paths, six times larger than life, and says so: "SLIP 31° · ×6".
- **Height shows** in the guard stones, one every 10 m driven. An upshift is one thin line across the road.
- **Best lap as a second exposure** is not in the first version.
- **Own memory:** a ring of 1,024 points with height, arc length and driver inputs. `fh6_core::trail` has no height.
- **World position (bytes 244 to 255) is unverified,** the sign of height included, until it is checked in the real game.
- **Lead · Design looks at the hood at 1:1** when the plates come to them (2026-12-16), and at one picture of the new shift and limiter with them (2026-12-22).
- **Hardware and tiles:** the rail is a machined titanium rule with its light in a milled channel. The night asphalt and the guard stones are the dash's one ComfyUI asset, lit live and not baked bright (Lead · Design, 2026-12-22 07:40 UTC).

## TJX's words on this dash

None on file for this dash. What TJX said about the category and about concept dashes is in [TJX's verdicts](../../../../../.claude/skills/fh6-visual-review/references/tjx-verdicts.md) and the shared rules.

## The rev limiter

Built into the car's lamps at "now" and the viewfinder's exposure rail. Board R3.1 is the rule. The chevrons read `sig.on_limiter`; everything else that changes on the limiter reads `sig.limiter_held`, which the kit holds for 0.5 s (on `main` since 2026-12-22).

| State | What shows |
|---|---|
| Rest | only the rail's cursor, dim (0.19); the lamps are plain. The warm thread in the channel was measured at 0.32 on R3; RL18 allows 0.20 |
| Build-up | from 0.75 of the shift point (−0.415 stop) the rail fills in the primary colour up to the cursor, and each lamp grows its 18-ray star |
| Shift | the brightest frame, steady: the lamp lines, the stars and the gear white-hot; violet in their glow, in the rail and on the newest 90 m of road |
| Limiter | the stars shrink back to the lamps and the road falls to about 60%, both steady. Only the chevrons at the end of the rail strobe at 10 Hz: 32 x 24 px, hood 31 x 22, compact 38 x 34 |
| Reduced flash | the chevrons breathe at 2 Hz, 40% deep |

## What must be recognisable

- Light trails of a mountain road at night: hot thin lines inside a softer glow, hairpins stacked with height.
- A camera viewfinder: four corner marks and an exposure scale.
- A lens star on the car's own lamps.

## Never

- A shutter iris or a strip of blades (ApertureNine's), or areas that blink.
- A road ahead, a map, or any claim of a sensor: the stroke is the past only.
- A flat path plot, a wireframe or an outline like a neon tube.
- Red anywhere but braking. The tail lines are dim amber ([TASK.md](TASK.md), item 1).
- The look of ArNavWayfinder or GeodesicWell.
- Shared ledgers (`assets/ASSETS.md` and the others) in a commit: every forge run rewrites them.

## Where things are

| What | Where |
|---|---|
| Board in force, R3.1 | `D:\FH6\dashes\lightpainter\boards\R3\out\` (`R3_P1_sheet.png`), notes in `D:\FH6\dashes\lightpainter\boards\R3\NOTES.md`, source in `D:\FH6\dashes\lightpainter\boards\R3\src\`; the verdict on R3 is `D:\FH6\dashes\lightpainter\boards\R3_review_orch-reviewers\FINDINGS.md` |
| The board before it, R2.1 | `D:\FH6\dashes\lightpainter\boards\R2\out\`, notes in `D:\FH6\dashes\lightpainter\boards\R2\NOTES.md` |
| Lead · Design on R2 | `D:\FH6\dashes\lightpainter\boards\R2_review_orch-reviewers\FINDINGS.md` |
| Photos | R01 at full size: `D:\FH6\dashes\lightpainter\research\references\ref_01_benchmark_one_car_240.jpg`. The others: `D:\FH6\dashes\lightpainter\references\` |
| Masters | `D:\FH6\dashes\lightpainter\masters\` |
| Recipe | `tools/asset-forge/src/recipes/lightpainter.rs`, on the branch (`4557d4f4`) with newer edits uncommitted. Code in this folder on the branch: `trail.rs`, `odometer.rs`, `stops.rs`, `film.rs`, `lens.rs` |
| Runtime plates, drawn for R2 | `assets/clusters/lightpainter/` in the chat's worktree `dash-lightpainter-049a6f`, uncommitted |

## Done means

The shared Done rule, and: the stroke passes beside photo R01 at one scale; a crossing never goes white; a rewind or a jump of more than 100 m starts a clean stroke; the moving lens proves two or more depths in both views.
