# HANDOVER: Dash · BionicSpaceframe (catalog row 39)

Working draft of the build chat, started on 2026-12-22. Measured values, the direction check and the reviews are added when they exist; until then their sections are not here.

- Branch `claude/dash-bionic_spaceframe`, draft pull request [167](https://github.com/T-J-X/Forza-Revampled-Telemetry/pull/167).
- Target `inspired`: the Czinger 21C's 3D-printed node chassis. Views: cockpit; the hood view shows the cockpit layout at 0.7 scale.

## Penpot

Board v3 passed R0 at Lead · Design on 2026-12-16 (09:37 UTC): nine 4K states, drawn offline because every Penpot seat was held (`boards\v3\` in `D:\FH6\dashes\bionic_spaceframe\`).

Board v3.1 (2026-12-22, `boards\v3.1\`) changes only its lettering. The first test run showed texts that outgrew their hexagons, so every size was measured on the fonts' outlines: R, N, a three-digit speed, a trip past 100 and three-digit tyres now keep 6 px or more from the metal. The speed is 88 px tall for every value (it was 104, which only a speed that starts with a 1 fits), R and N are 212 against 232 for a digit, and digits stand in cells as wide as the 8. The board also reads as a driver on mph sees it: tyres in °F, boost in psi. Two states were added for the widest texts (`09_top_speed`, `10_reverse`).

Board v3.2 (2026-12-22, `boards\v3.2\`) makes the small texts read at a glance, measured on a 960x540 view with `visual-review glance`:

- **Print.** Units, tile labels, lamp names, MODEL and the plate line are Saira Semi Condensed 900 at 0.06 em in one ink, #767B83, whose luminance is the 0.20 cap. At 800 and 0.16 em the same ink gave 2.0 to 2.4:1 where 2.5:1 is asked. It now gives 2.7 to 4.4:1, by weight and size and not by brightness.
- **Tyres.** The figures are 22 px tall at weight 800, in a 31 px bore. A hot tyre or one near the grip limit is lit by two brackets beside its figure, one past the limit by a closed red ring, all in the socket's groove. A lit ring close round a figure had cost it its contrast (2.2 to 4.2:1); it is now 5.5 to 8.5:1. The shapes tell the states apart without colour.
- **Nameplates.** 160x46 instead of 146x42, with the line at 17 px. They read at 2.4 to 2.5:1. They name the car and are not read at speed.
- **Lamps.** The row stands 4 px higher, so MODEL clears the casting.

Gear 18 to 19:1, speed 16:1, tile values 10 to 12:1. R is 4.4:1, because the shared `HeroGear` draws it in the warning red.

All of it is on page `07 · BionicSpaceframe` (`aafb1b1d-d2ca-802d-8009-07f572d0ae3d`): eleven state boards and a spec board at v3.2. Their IDs are in `README.md`.

## What was built

The dash is one printed casting. Its members follow the two families of log spirals of a Michell torque wheel (r = 176 e^(±t) px), run into webbed nodes, and stand under a Warren-truss beam and round a hub ring. Every readout sits in a part of the casting that has a reason to be there:

| Part of the casting | Shows |
|---|---|
| Hub ring, with a double hexagon inside it | the gear |
| Ten smoked window lenses in the beam | the revs: the only rev scale |
| One turned lens in the hub's top boss | the limiter's strobe |
| Left and right hexagon modules | the speed; three tiles |
| Four turned sockets where the first crossings lie | the tyres |
| Four lamp lenses under the hub | SPIN, FUEL, LIM, LOCK |
| The plates in the two column pads | performance index and driven wheels; the car's logo or the driver's name |

Files: `geom.rs` (layout and its maths), `hardware.rs` (the render and the plain frame that replaces it without assets), `motion.rs` (what moves), `readouts.rs` (the figures), `mod.rs` (the `Cluster`).

## Telemetry

Covered by the golden packets: rpm, max rpm, speed, gear, throttle, brake, acceleration, drivetrain, power, boost.

Cited but not yet checked against the game (**check C**); each has a reading for "not sent":

| Field | Used for | When it is not sent |
|---|---|---|
| `tire_temp_*` (read as °F, as BoschDdu does) | the four tyre figures, the brackets of a hot tyre | no figure |
| `tire_combined_slip_*` (1.0 = the grip limit) | the brackets near the limit, the ring past it | no light |
| `tire_slip_ratio_*` | SPIN (a driven pair over 1.0 with throttle), LOCK (front pair over 1.0 with brake); both labelled MODEL | dark |
| `fuel` (0 to 1) | FUEL under 10 %, only once the level has moved 0.5 % since it was first seen | dark; also in free roam, whose tank never drains |
| `lap_number`, `current_lap`, `last_lap`, `best_lap`, `race_position` | the tiles in an event | the free-roam tiles: power, boost, trip |
| `car_performance_index` | the left plate | left out; the driven wheels stay |

A lap time that does not exist yet gives its tile to power or boost. No tile ever shows dashes or a false zero. The trip is the app's own (`Signals::trip`): the distance driven in this car, counted also while no dash shows.

## Motion plan

| What moves | Driven by | Law | Drawn as |
|---|---|---|---|
| Beam windows, gear hexagon, hub reflection, LIM | raw rpm through one state (`motion::Rev`) | on at once; the fill falls in 25 ms; shift and limiter end on their own frame; all of it holds while the engine bounces off its limiter (`Signals::limiter_held`) | light added to the rendered lenses |
| Strobe lens | the limiter itself | the driver's Limiter light setting: 10 Hz, lit on its first frame; a 2 Hz breath that never falls under 0.6; or steady | two circles, 32 px across |
| Load-path glint | a change between two forward gears | 4,000 px/s; hub to pads on an upshift, pads to hub on a downshift; none into or out of N or R, in the Breath and Steady limiter styles, or on returning from the OSD; under the strobe it waits up to 0.25 s | white at 0.6 of ink at most, along two of the members |
| Casting | lateral g | 4 px per g, 4 px at most, critically damped at 12 rad/s; the figures stay still | the whole casting shifted |
| Light on the casting | lateral g (`VirtualLight`) | 25° at 1.5 g; once, at the first race start, up from the left in 0.6 s while the gear, speed and revs are already live | cross-fade of the plate's three keys |
| SPIN, FUEL, LOCK | their condition | on at once, held 0.35 s after its cause, then out in 25 ms | light in the lamp's lens |
| Tyre light | combined slip and temperature | at once; a worse one is held 0.35 s | two brackets, or past the limit a closed ring, in the socket's groove |

At idle nothing moves.

## Assets and masters

Recipe `tools/asset-forge/src/recipes/bionic_spaceframe.rs`, one command: `asset-forge --masters bionic_spaceframe build --set bionic_spaceframe`. The runtime files, seeds and licences are in `assets/clusters/bionic_spaceframe/ASSETS.md`; the masters are in `D:\FH6\dashes\bionic_spaceframe\masters\`.

- **Casting plate** (Blender): one scene at three key-light azimuths, 2880x1120 16-bit masters, 1440x560 runtime files.
- **Printed skin** (ComfyUI, seed 68021): the grain of the as-printed metal, pressed into the casting as relief before the render.

Plate v2 passed Asset check and Lead · Design's stage 4 on 2026-12-16. Plate v3 replaces it for the realism bar of 2026-12-21 (`film-grade-hardware`). Lead · Design cleared its seven differences from the board on 2026-12-22 (06:53 UTC): paler blasted aluminium, zinc bolts, a brick bond line at the strut joints, milled lips round the openings, and three small moves that make room for them (beam feet 9 px lower, tyre bosses 3 px larger, module bolts 5 px further out). Board v3.2 changed two more shapes after that: larger, darker nameplates and the lamp row 4 px higher.

Two more came out of a CPU preview of the casting before the first render (`masters\casting_preview.mjs`, the recipe's own maths): the webs in the crotches are hollow arcs that swell into the members and leave triangular windows, as on the 21C's rocker and uprights (`ref_05`), where the board has thin straight gussets; and the beam's lower chords bow 14 px instead of 9, so that no slit is left against the beam.

## Changes from the real car and from the brief

- The 21C's own cluster is a screen in a carbon binnacle. This dash takes the printed chassis instead: node castings, collared struts with a bond line, webbed crotches, turned bosses, flange bolts (`RESEARCH.md`, parts kept).
- The brief's 36 px pod strip and 12 px beam channel became the beam's ten windows, so the revs are the casting's own openings (the rev-limiter law).
- The brief's column mounts at (±420, 210) stand at (±470, 196), as pads that carry a plate.
- On the limiter only the hub's lens strobes. The windows, the hexagon, the hub ring and LIM hold steady (R0, RL13), also when the revs drop by 3, 5 or 8 % eight times a second.

## Shared places touched

- `docs/TELEMETRY_USAGE_MATRIX.md`: this dash's row, and its probe in the Scenarios table.
- `crates/fh6-clusters/tests/dash_gates.rs`: that probe, "every tyre slipping, off the pedals, low tank".
- `crates/fh6-clusters/src/review.rs`: this dash in `RACE_PAGE`, for its event tiles (four more renders and goldens).

## Requests for shared code

- **KIT GAP: a lamp that lights an opening in the hardware.** `AlarmColumn` keeps the levels but draws its own column or row of lenses and has no public level, so a dash whose lamps are part of its plate writes its own lens light (body, hot core, spill), hold and decay.
- **`VirtualLight` has no snap.** After a gap this dash advances it by a second instead.
- **KIT GAP: tabular figures in a condensed face.** `TABULAR_CELL_EM` is 0.60 em for every face, and the widest digit of Saira Condensed Bold is 0.487 em. `Painter::number` with a negative tracking closes the gap but moves the figures half a tracking off centre. This dash sets each digit in a cell of its own (`Figures`); a cell measured from the face would serve every dash.
- **KIT GAP: no ink bounds.** `Fonts::measure` gives a text's advance width, so a test cannot see where a glyph's ink meets a slanted edge. The gaps in this handover were measured outside the kit, on the fonts' outlines (`boards\v3.1\glyphs.mjs`).

## What sibling dashes must know

- `Rev` in `motion.rs` turns `ShiftLights::update_split` into one state (rest, build-up, shift, limiter), so no part can change on another frame, and holds it through a bounce off the limiter. It is private to this dash but has no layout in it.
- A plate drawn with straight cross-fades thickens its edges as the light swings. `hardware.rs` gives the keys shares that add up to one coverage and adds the second key, which is exact as long as nothing of the dash lies under the plate.
