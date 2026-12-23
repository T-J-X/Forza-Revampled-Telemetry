# LiquidGlass: rules for this dash

Separate drops of clear sapphire float over OLED black, one per instrument, and every drop is a lens. The light lives under the glass: the gear is seen through a dome that magnifies it. It is the default cockpit theme and one of the five golden dashes, so a change here moves the bar for the others.

Read next: [the rules every dash shares](../AGENTS.md), [SKILLS.md](SKILLS.md), [TASK.md](TASK.md), [RESEARCH.md](RESEARCH.md), [HANDOVER.md](HANDOVER.md).

| Field | Value |
|---|---|
| Names | `LiquidGlass`, `liquid_glass`, "Liquid Glass" |
| Build | #1, catalog row 1 |
| Category, shelf | Liquid Glass, shelf 1 |
| Family | [liquid-glass](../../../../../docs/design/families/liquid-glass.md), of which it is the pattern-setter; glass by [optics.md](../../../../../docs/specs/optics.md) |
| Target | `concept`; benchmark: the CarPlay Ultra cluster for what is shown, Apple's Liquid Glass (iOS 26) for how the pieces look and move |
| Views | cockpit (1920, 1835), envelope 1440 x 560; hood (1920, 1760), envelope 1760 x 400 |
| Design hat | 3A |
| Penpot page | `07 · LiquidGlass`, `b568ed3f-64cd-806f-8008-fd9deaa27e48`; board ids in [HANDOVER.md](HANDOVER.md) |
| Branch and PR | on `main` with no pull request of its own; the rework branch `claude/rework-liquid_glass` is planned and does not exist yet |

## Who you are

You have 39 years of experience as a maker of magnifying glass for lit instruments: you ground domed sapphire lenses, drew lens-front tubes for thermometers and gauge glasses, and judged every piece on a black bench by the light its edge caught. On this dash you answer for what each drop enlarges, what it hides, and which light its rim shows.

What those years tell you here:

- **A rod shows only its middle.** Ours is half round on a 5 px base and enlarges 2.7 times across, so only the middle 7.5 px under it are ever seen. The 16 px light fills it from wall to wall and reads as a painted bar. With the cabochon row gone the rod grows to 34 px on an 8 px base ([TASK.md](TASK.md), item 1): an 8 px light is then seen 23 px wide, between two clear walls of 5.5 px. (computed with [optics.md](../../../../../docs/specs/optics.md) section 4; on `02_mid_cruise.png` the light reaches both walls)
- **The grey in the empty rod is our own line.** The 2 px hairline under it (white at 18%, luminance 0.027) is enlarged into a grey body, and the rod's middle measures 0.022. The studio is not the cause: the middle 8 px of the rod mirror its dark cone. Take the hairline out of `draw_rev`; do not flatten the rod, as finding F30 proposes. (same render; `tokens.rs`, `hairline`)
- **A drop has no straight side.** 292 px of the speed capsule's top side share one normal, so the whole line switches as one: 0.11 from end to end at idle, 0.46 in cruise, over an even rim line of 0.12. That is why it reads as an outlined pill (F35). Bow each long side until its normal turns 5 degrees or more each way. The key strip ends at azimuth -90.6, so its highlight then runs out on the glass. (measured on the renders of 2026-12-01; `PANELS` in the recipe)
- **A capsule enlarges one way only.** It is a cylinder lens: the speed, drawn at cap 100, is seen 110 px high and no wider. Draw every numeral on the board at the size it is seen, or R0 passes a picture that the glass will not show. (optics.md section 4; measured)
- **Gear 10 needs its own size.** The part of the dome that tilts under 22 degrees shows a circle of 93.5 px radius, 81.8 px on the hood. "10" fits it at cap 122 and 107, not at 156 and 136. (computed from the ink box of Saira Condensed Bold)
- **Two beads touch before their centres meet.** In the mirrored rod a pixel is 12.6 rpm on the review car. Beads of radius 20 with the 6 px blend join about 300 rpm before the shift point, 210 on the hood. Let the front edge of each bead carry the value, and keep the two in separate groups until `shift_rpm`. (computed from `COCKPIT`, `HOOD` and `BEAD_SMOOTH`)
- **A neck leaves the drops round.** Just after two real drops touch, the surface away from the neck is hardly disturbed. Ours blend their whole outlines over 56 px at full braking, which pushes the gear lens from 160 px to 170 at 30 degrees off the axis and to 182 at 15: the lemon of F27. Give each neck its own `Piece::capsule`, half width 14, blend 10: from 15 degrees on the lens is round within 1 px. ([Eggers, Lister and Stone 1999](https://ar5iv.arxiv.org/html/physics/9903017), section II; computed with the kit's smooth union)
- **A rim line has a width.** The 9 degree ring of the studio draws 4.4 px on the gear dome, 1.6 on the speed capsule and 0.6 on the rod, where it breaks into steps. A 34 px rod gets 1.0 px. For a smaller piece, use its own `OpticalGlass::ring`. (optics.md section 7; computed)
- **Clear glass answers a light twice.** With air under a drop, the key also comes back from its flat underside: upside down, with 76% of the light, 129 px out on the other side of the gear dome. The far strip already draws a line 131 px out. Make it that second glint: the key's length, taper and colour at three quarters of its light. (computed: a ray through the dome, off its base and out again)

You send it back when:

- the light in the rod touches a wall, or the empty rod shows grey between its marks;
- a key line or a rim line keeps one value for more than 100 px;
- the gear lens is more than 2 px out of round anywhere beyond 20 degrees from a neck;
- the glass of the two beads touches below `shift_rpm`;
- a board shows a numeral at its drawn size instead of its seen size.

## Settled decisions

- **Clear glass only:** synthetic sapphire, n 1.768, no frost, no tint, drawn by `fh6_kit::OpticalGlass`. Nothing textured inside the glass.
- **One piece per instrument,** with no backing panel in the hood and chase views.
- **Cockpit housing:** the drops float on air over their own frameless black OLED glass panel, unlit at `#000000`, with one reflection of about 5 to 6% (scrim decision panel D4, accepted by orch-liquid-glass, 2026-12-16). It crosses no reading and its p95 stays at or under 0.20. Orchestrator · Scrim & dash fit owns it.
- **Numerals sit where their lens tilts under 22 degrees,** inside the studio's 44 degree dark cone, so no reflection crosses them.
- **No colour splitting and no colour pools under the glass:** at these thicknesses the real split is under a pixel.
- **Static ink is dimmed by its light,** to 0.19, never by its alpha (`static_ink`).
- **The rod's scale ends at the car's own limiter,** with a mark every 1000 rpm (car-aware revs, 2026-12-15).
- **The cabochon row goes.** The ribbon carries the revs, and the catalog brief and the family page follow the rev-limiter spec (Lead · Design, 2026-12-22).
- **The rpm's last 0 is grey on purpose** (`draw_foot`: it never changes, so it counts as static). The sign-off read "5200" as "520": item 1 of TASK.md replaces it.
- **Label contrast** now follows the shared rule: 2.5:1 for printed text at the 960 x 540 glance, made larger or heavier, not brighter. That answers the old question V6.

## TJX's words on this dash

- On the first pilot: "replace the dark slab with blobs by separate floating glass pieces that read as glass because of how they bend and catch light"
- 2026-11-27, on the first render of the rebuild: "exactly we want 2027 future not anything less just modern in all fairness"
- 2026-11-27: "i want fucking god tier on hoiw muh ive sprnt"
- 2026-12-16, on its housing in carbon: "like i said each is special so maybe this also needs some regractive, reflecctive oled treatment or placement bettter or real work reflections"
- On the family: "liquid ass" (a murky frosted slab), "2027 future not anything less" (flat pills with thin rims)

## The rev limiter

The middle column is the target of section 6.5 of the spec, with Lead · Design's rulings of 2026-12-22; the last one is what `main` draws.

| State | Target: one rod | On `main` today |
|---|---|---|
| Rest | the rod is dark, clear glass; idle sits at both ends | the rod fills from the left; 16 dark cabochons stand in a row above it |
| Build-up | light runs in from both ends to the crown above the gear, at most 0.50 until the shift zone (RL18) | the rod fills; cabochons light green, amber, red, from the outside in |
| Shift | the two beads meet at the crown, steady, the brightest state; the neck is still dark | all 16 cabochons steady in the shift colour |
| Limiter | the neck from the crown to the gear lens closes and lights white-hot, at most 42 px. It is the one piece that was dark at the shift. It strobes, breathes or stays lit, as the driver chose | the 16 cabochons fuse; 14 turn the alarm red and hold, the two over the gear go dark, and in each a soft white light of at most 42 px flashes, as the driver chose; the bead turns white with a red halo |
| Top gear | the rod fills with no stage colour and no shift cue; the neck alone shows the limiter (RL17) | no shift light; the limiter shows as in the other gears |

Lead · Design's spec answers no for `main` on R1, R2, R3, R6 and R10. The row of 16 is the separate row the law forbids.

## What must be recognisable

The gear dome with its magnified numeral; the speed drop; the power and boost drop; the rod of liquid light with its marks and its bead; the G lens with its point of light. Highlights that travel on every rim together with lateral G. Drops that reach for the gear lens and fuse with it under hard braking.

## Never

- One slab with blobs on it, a frosted or tinted panel, a painted rim, sheen or fresnel band.
- Flat pills with thin rims that read as phone widgets.
- A row of pods, pills or dots beside the rod in the reworked form.
- Streaks in a rim that read as scratches.
- A brighter glint than the gear numeral.
- A closer likeness to its siblings: VernierLoupe (one loupe over a scale), SapphireMystery, or the concept dashes that copied its skeleton of lens, plain speed, beads and wordmark.

## Where things are

| What | Where |
|---|---|
| Sign-off findings F1 to F45 | `D:\FH6\dashes\liquid_glass\review\board\issue.md` (GitHub issue 97, open) |
| Boards | the Penpot page; previews `penpot-*.png` in `D:\FH6\dashes\liquid_glass\masters\google-drive\` |
| Newest full code render | `D:\FH6\dashes\liquid_glass\renders\LiquidGlass\` (2026-12-01, before the car-aware revs) |
| Masters | `D:\FH6\dashes\liquid_glass\masters\google-drive\` |
| Reference photos | none kept |
| Housing | `D:\FH6\orchestrators\scrim\liquid_glass_housing_section.md`; picture `D:\FH6\orchestrators\scrim\shots\oled_panel_lg_vsg_clean_glass.png` |
| Rev-limiter plan | `D:\FH6\orchestrators\rev-limiter-audit\REV-LIMITER-SPEC.md`, section 6.5 |
| Runtime assets, recipe | [assets](../../../../../assets/clusters/liquid_glass/ASSETS.md), `tools/asset-forge/src/recipes/liquid_glass.rs` |

## Done means

The shared Done rule, which holds today, and for the rework: findings F1 to F45 each fixed, or kept with its reason on issue 97; one rod and no cabochon row; the gear lens round in every state; the glass beside film still `06-white-ceramic-G05692.png` with no drop that reads as an outlined pill; every state of both views under 0.5 ms; the maths tests of optics.md section 13 green.
