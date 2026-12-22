# Bugatti Tourbillon (`BugattiTourbillon`): brief

Copied from [CATALOG.md](../../../../../program/phases/07-cluster-factory/CATALOG.md#briefs) (catalog row 9) by the code re-cut of 2026-11-28. The catalog stays the source of truth: where this copy and the catalog differ, the catalog wins, and the thread's web search comes first ([Rules for every dash](../../../../../program/phases/07-cluster-factory/CATALOG.md#rules-for-every-dash)).

- **Category:** Hypercar · **Target:** `recreation` · **Kind:** rebuild · **View:** cockpit
- **Family:** Classic Analog (Design Council 3B), spec [docs/design/families/classic-analog.md](../../../../../docs/design/families/classic-analog.md), hero frames [docs/design/heroes/classic-analog/](../../../../../docs/design/heroes/classic-analog/)

**Category note.** No Bugatti is in the game's car list, so no car selects this dash by itself: the driver picks it in the OSD, and its logo zone shows the driven car's logo.

## Current design

**Board v2.9d is the build; the code follows it.** Penpot page `07 · BugattiTourbillon`; the drawing script and renders are in `D:\FH6\dashes\bugatti_tourbillon\boards\v2.9d\`. The measurements are in `MEASURED.md`, every departure from the car with its reason is in `RESEARCH.md` section 11, and how the design got here is in `HISTORY.md`.

A recreation of the car's three-dial cluster: one machined aluminium housing, three dials, an open movement whose wheels and arms turn with the hands. The zone table with every radius is at the top of `mod.rs`.

- **Centre dial (R 210):** speed on the outer scale, 0 to 360 mph by 30 or 0 to 550 km/h by 50, with the unit printed small beside the 0; revs, 0 to 10 thousand, on the raised steel ring inside it. Two white batons read them on one hub: the long one the speed, the short one the revs. The window at 6 o'clock holds the gear, the speed with its leading zeros dimmed, the unit and the logo of the car being driven.
- **Left dial (R 140):** tyre temperatures front over rear (Forza sends no oil or coolant temperature), boost, and fuel, on three small dials brushed in a sunray.
- **Right dial (R 135):** power to 1001 hp on the outer scale, torque in Nm x100 on the inner ring, a wheel turning under each of its four rubies.
- **The movement:** a brushed steel cross over two pairs of wheels, the cocks with their rubies, the levers, the EB monogram and the two long arms. The rev hand drives the pair at 12 o'clock and the right arm, the speed hand the pair at 6 and the left arm, each at the car's own tooth counts and each against the wheel it meshes with. At a steady speed nothing moves.
- **The rev limiter is the steel ring itself:**

| Moment | What the driver sees |
|---|---|
| Idle, cruise | a white line on the ring's inner bezel from 0 to the hand; the figures the hand has passed are bright, the others dim, and one on an upper tab is cut in black; behind the hand the steel is tempered, from straw towards blue at the shift point |
| Build-up | the red line from the shift point to the 10 brightens in three steps, and the rubies light one by one |
| Shift | steady: the white line at full, the red line at full with its halo, every ruby lit; the gear stays white, as on the car. The brightest picture of all |
| Limiter | the whole ring and its line hold one steady red, a little darker than the shift; only the line's last 28 px before the limiter flash, white over dark steel, at 10 Hz (all 28 also where the shift point lies nearer); the gear stays white and steady, as on the car. All of it but the flash stays steady while the engine bounces off its limiter, and the hand shows the bounce; between two bounces the flashing piece is dark |
| Top gear | no build-up and no shift look, because there is no gear to shift to; the limiter still shows |

- **Signature moment, the retrograde drop:** on an upshift the rev hand falls back on its spring, its wheels run back the other way with their teeth in a blur, and the right arm swings back with it.
- **Light:** three renders of the plate and of every moving part, one per position of the key light; lateral G fades between them. The two turned rings carry the car's light by place, but never more than 0.09 linear under a figure.
- **Face light (OSD):** Real, Dim and Dark scale the plate, the covers and the prints; the hands, the live figures, the shift and the limiter keep their light.
- **Name mode:** the driver's name takes the logo's place in the window; in Both it stands beside it.

## Data

Revs, the shift and limiter revs, gear, speed and lateral G from `Signals`; power and boost from the packet's verified fields; torque worked out from power and revs; tyre temperatures and fuel from the packet (the golden packets do not cover them, so the hands rest on their stops when the game sends nothing).

## Assets

One Blender scene, `tools/asset-forge/src/recipes/bugatti_tourbillon.rs`: the plate at 1440 x 560, the covers that lie over the moving parts, the two arms, the wheels, the hands and the hub cap, each on three keys. Masters are at twice that size on the FH6 drive. One ComfyUI picture is in it, the brushing of the right dial's cross: a straight sheet, bent round the hub in Blender so that its lines run from the hub outwards, as in references 01 and 07. There is no tourbillon cage: the car has none.

## Limits

The hands read at 4.5:1 or better against the cross. Prints stay at 0.75 linear or under. Nothing flashes but the line's tip. The live colours of the shift and the limiter never follow the car's brand.

**Checked by pre-research (2026-11-28; where it differs from the catalog's brief, this wins):** the real cluster has three dials and eight hands on eight stepper motors through visible wheels and racks. The brief's "one dial, no satellites, no centre hand" and its cage are not on the car, and for a recreation the car wins.
