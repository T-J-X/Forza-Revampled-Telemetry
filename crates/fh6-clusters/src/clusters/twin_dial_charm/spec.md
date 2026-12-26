# Twin Dial Charm (`TwinDialCharm`): brief

Copied from [CATALOG.md](../../../../../program/phases/07-cluster-factory/CATALOG.md#briefs) (catalog row 74) when the row was added on 2026-12-09. The catalog stays the source of truth: where this copy and the catalog differ, the catalog wins, and the thread's web search comes first ([Rules for every dash](../../../../../program/phases/07-cluster-factory/CATALOG.md#rules-for-every-dash)).

- **Category:** Retro · **Target:** `inspired` · **Kind:** new · **View:** cockpit+hood
- **Family:** Classic Analog (Design Council 3B), spec [docs/design/families/classic-analog.md](../../../../../docs/design/families/classic-analog.md), hero frames [docs/design/heroes/classic-analog/](../../../../../docs/design/heroes/classic-analog/)

**Retro twin round gauges with a G-force charm** (TJX, 2026-12-09: "add more dashes"; requested through orch-retro and the Project Lead). Retro twin round gauges (tach and speed) after TJX's 2026-12-09 reference, with a centre page that switches between nav (our own driven trail; FH6 sends no map) and menu, side fuel and temperature arcs, the dash's own period shift lamp, and the first G-force charm pendant hanging over the dash.

- **Reference:** TJX's image of 2026-12-09, `D:\FH6\orchestrators\references\tjx-reference-dual-gauge-cluster.webp`. The orch-retro brief (`D:\FH6\orchestrators\orch-retro\briefs\TwinDialCharm.md`) reads it as speed on the left and tach on the right, and asks for a period-correct instrument much better than the reference: a chosen era, real hardware (cowls, glass, print), and a skeleton distinct from the other Retro dashes.
- **Nav page:** drawn only from the car's own driven trail (world position, `fh6_core::trail`); the game sends no map.
- **Fuel and temperature arcs:** what drives them is open. CATALOG.md's telemetry honesty line lists fuel as unverified, and no engine temperature is verified in the packet; step 1 settles each from the real packet (AGENTS.md rule 1) or derives it, and the handover says which.
- **Shift lamp:** the dash's own period device, never a generic pod row.
- **Charm:** the shared G-force charm pendant (OSD toggle), first shipped here; it swings on a spring from the packet's lateral and longitudinal acceleration. The shared charm is designed by Lead · Design and coded by the coordinator; this dash designs how it hangs (anchor, length, clearance, what it must never cover, rest pose, damping, limits).
- **Retro wish and keys:** realistic period hardware by default, with OSD keys for at least the needle colour, and the backlight and dial face colour where the dash has them (CATALOG.md, "Retro wish"); listed here, in `mod.rs` and in `HANDOVER.md` when the dash is built.
- **Tell it apart:** `HakosukaS20` and `AmgMbuxClassic` also draw two large round dials; at thumbnail size this dash must not be mistaken for either.

## Step 1 result (2026-12-15)

[RESEARCH.md](RESEARCH.md) holds the sources, the reasoning and the departures. This section repeats what the board and the build must hold.

- **Period and hardware:** BMW E34 M5 "high" cluster (1989–95): one shallow cowl over both dials, white print lit by BMW's 605 nm orange-red, red M5 needles. The gear field is after the Porsche 928 S4. The fuel and the left/right layout follow TJX's reference: speedometer left, tachometer right.
- **Rev device (RL1–RL22):** the tachometer's own zone track (F2), the upshift arrow lamp in the gear field (F4) and the gear's 2 Hz pulse on the limiter. There is no added light row. RESEARCH.md §4 gives the stages.
- **Glance gates (orch-retro brief):** static print at or under 0.20 relative luminance and at least 2.5:1; live readouts 4.5:1; the gear 7:1, all at the 960×540 glance.

### Frozen feature inventory

| # | Element | Rank | Telemetry | View |
|---|---|---|---|---|
| F1 | Tachometer: film face, 1,000 rpm numerals, red needle, hub | 2 | rpm, limiter_rpm | cockpit, hood |
| F2 | Tachometer zone track: caution zone 0.75 × shift → shift (3 steps), red zone shift → limiter (steady at shift), 10 Hz white-hot strobe on the limiter | 1 at shift | shift_rpm, limiter_rpm, on_limiter | cockpit, hood |
| F3 | Gear field: LCD window under the tachometer hub, 2 Hz pulse on the limiter | 1 | gear | cockpit, hood |
| F4 | Upshift arrow lamp in the gear field, steady from shift | 1 at shift | shift_rpm | cockpit, hood |
| F5 | Speedometer: 0–320 km/h or 0–200 mph, red needle, stop pin | 3 | speed, unit | cockpit, hood |
| F6 | Speed LCD window: tabular speed, unit, trip | 1 | speed | cockpit, hood |
| F7 | Centre check-control LCD: TRAIL (NO POSITION fallback) or COMPUTER | 4 | position; trip, mean speed, timer, power, boost | cockpit; hood: 1-line strip |
| F8 | Left quarter gauge: FUEL (BOOST/VAC fallback) | 4 | fuel, boost | cockpit, hood |
| F9 | Right quarter gauge: TYRE TEMP (THROTTLE fallback) | 4 | tyre temps, accel | cockpit, hood |
| F10 | Service-interval LED row and print, always unlit | 5 | none | cockpit |
| F11 | Cowl, lip highlight, flat anti-glare glass | static | none | cockpit; hood: no cowl |
| F12 | The charm, centre-notch lane | none | g_lat, g_long | cockpit only |
| F13 | Logo zone in the speedometer face | 5 | car ordinal, config | cockpit, hood |

### Retro OSD keys

| Key | Default | Choices |
|---|---|---|
| `TwinDialCharmNeedle` | M5 red | M5 red, E34 white, Porsche orange |
| `TwinDialCharmBacklight` | BMW orange-red | BMW orange-red, Audi orange, Porsche 928 red |
| `TwinDialCharmFace` | black film | black film, dark grey anthracite |
| `TwinDialCharmCentre` | TRAIL | TRAIL, COMPUTER |
| `TwinDialCharmComputer` | AVG SPEED | TRIP, AVG SPEED, TIMER, POWER, BOOST |
