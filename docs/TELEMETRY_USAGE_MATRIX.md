# Telemetry usage matrix

Which telemetry inputs change each dash's frame. This file is the declaration that gates G2 and G3
check (`docs/PROGRESS.md`): `crates/fh6-clusters/tests/dash_gates.rs` builds every dash in the
registry on wgpu's no-op backend (no GPU and no GPU lock), probes each input below in each
scenario, and fails when:

- a listed input does not change the dash's frame (G2: a claim the dash does not keep),
- an input that is not listed does change it (G3: the matrix is out of date),
- a registry dash has no row, a row names a dash or an input that does not exist, or the
  Inputs table here differs from the test's `INPUTS` table.

"Changes the frame" means the scene fingerprint differs (`Scene::fingerprint` in `fh6-kit`: every
visible instance with its paint and clip, every point, draw run, layer segment and mesh draw, bit for
bit). A probe builds the dash fresh, feeds the scenario for 8 updates, switches the input's probe
value in for 20 and back out for 10, and fingerprints four frames: the first and last with the
value, the first after it and the last. It compares them with a fresh build fed the scenario
without the value, so an input that only shows while it changes (a start banner on `race_on`, a
peak reset on a new car) counts as read. The test also checks that two fresh builds fed the same
packets draw the same frames.

Rebuilt on 2026-11-27 in Phase G from what the gate observes. It replaces the hand-audited v1
snapshot of 2026-11-19, which covered the v1 tiny-skia clusters.

## How a dash plugs in

- A dash phase that rebuilds a dash updates its row in the same commit. On a mismatch the test
  prints the observed row; copy it only after checking that each change is one the dash means
  to make (the module docs list the telemetry a dash claims).
- An input the dash reads only together with another (a lamp with two conditions, a rate) needs
  a scenario where the other conditions hold: add it to `DASH_SCENARIOS` in the test (`BoschDdu`
  has one because its race-page TC column reads the drivetrain only while the wheels spin, and
  `TeslaAdas` has one to exercise its full race-lap path together).
- `car_ordinal` reaches every dash through the palette and the logo's brand name, which the host
  picks (`fh6-app` `render_loop.rs`, `ensure_palette` and `Logo.brand_name`); the gate gives each
  dash a fixed palette and the default logo, so a row lists `car_ordinal` only when the dash reads
  it itself. `race_on` and a stale stream hide the dash
  in the host (AGENTS.md directive 9); a row lists `race_on` only when the dash draws differently
  for it.
- The charm pendant (`docs/specs/charm.md`) is drawn by the host next to the dash, not by the
  dash: it reads `acceleration_x` and `acceleration_z` (lateral and longitudinal G) only while
  the driver has turned it on for a dash that declares a lane, and no dash declares one yet. The
  gate probes the dash alone, so no row lists the charm's inputs; the charm has its own gates in
  the same test (`charm_lane_*`, `charm_pendant_warm_frames_do_not_allocate`).

## Inputs

The probe values are in the test's `INPUTS` table; a discrete input gets several (gear 2, reverse
and neutral; rear and all-wheel drive; throttle full and a quarter; steer both ways). Each field of
`FH6TelemetryData` belongs to exactly one input and each probe value changes exactly its input's
fields (`every_telemetry_field_has_exactly_one_input`), so a new field fails the test until it has
a column. In a field list, `_fr` repeats the previous field's stem.

| Key | Packet fields |
|---|---|
| `race_on` | is_race_on |
| `timestamp` | timestamp_ms |
| `rpm` | current_engine_rpm |
| `max_rpm` | engine_max_rpm |
| `idle_rpm` | engine_idle_rpm |
| `gear` | gear |
| `speed` | speed_ms |
| `throttle` | accel |
| `brake` | brake |
| `clutch` | clutch |
| `handbrake` | hand_brake |
| `steer` | steer |
| `g_lat` | acceleration_x |
| `g_long` | acceleration_z |
| `g_vert` | acceleration_y |
| `velocity` | velocity_x, velocity_y, velocity_z |
| `yaw_rate` | angular_velocity_y |
| `orientation` | yaw, pitch, roll |
| `tyre_slip` | tire_slip_angle_fl, _fr, _rl, _rr |
| `suspension` | normalized_suspension_travel_fl, _fr, _rl, _rr |
| `suspension_m` | suspension_travel_meters_fl, _fr, _rl, _rr |
| `car_ordinal` | car_ordinal |
| `drivetrain` | drivetrain_type |
| `position` | position_x, position_y, position_z |
| `power` | power_watts |
| `boost` | boost_psi |
| `pitch_roll_rate` | angular_velocity_x, angular_velocity_z |
| `tyre_slip_ratio` | tire_slip_ratio_fl, _fr, _rl, _rr |
| `wheel_speed` | wheel_rotation_speed_fl, _fr, _rl, _rr |
| `rumble_strip` | wheel_on_rumble_strip_fl, _fr, _rl, _rr |
| `puddle` | wheel_in_puddle_fl, _fr, _rl, _rr |
| `surface_rumble` | surface_rumble_fl, _fr, _rl, _rr |
| `tyre_combined_slip` | tire_combined_slip_fl, _fr, _rl, _rr |
| `car_class` | car_class, car_performance_index |
| `cylinders` | num_cylinders |
| `car_group` | car_group |
| `smashable` | smashable_vel_diff, smashable_mass |
| `torque` | torque |
| `tyre_temp` | tire_temp_fl, _fr, _rl, _rr |
| `fuel` | fuel |
| `race_progress` | distance_traveled, best_lap, last_lap, current_lap, current_race_time, lap_number, race_position |
| `driving_line` | normalized_driving_line, normalized_ai_brake_difference |

## Scenarios

Every dash is probed in five common scenarios: cruise (the mid-cruise review state), idle, redline
and drift braking (the review states in `fh6_clusters::review::STATES`), and a lift off (four
frames at the limiter, then cruise, so a peak or a falling reading differs from the live one). Each
has the fields a review state leaves at zero (timestamp, suspension, car ordinal) set to a
plausible reading, the timestamp counting up and the position moving along the velocity. A dash is
probed in each view the catalog designs it for (cockpit, hood or both; a raised HUD draws in the
cockpit layout).

Dash scenarios (`DASH_SCENARIOS`):

| Dash | Scenario | Makes reachable |
|---|---|---|
| Bosch DDU | race lap, rear wheelspin | `drivetrain` (the TC column: the driven wheels' slip ratio), `tyre_combined_slip` (a tyre's grip pip past 1.0) |
| Tesla ADAS | wet race on the kerb | No new input (each is reachable in the common scenarios). It draws the lap timer, the departure line, the wet patches, the grip glow and the braking cue together, so the warm-frame allocation gate runs those paths. |
| Valkyrie LMP1 | threshold braking, brake off | `brake` (ABS: brake over 30% at 0.85 g deceleration) |
| Valkyrie LMP1 | power oversteer, front drive | `drivetrain` (TC: throttle and growing body slip, not front drive) |
| Valkyrie LMP1 | power on, rear drive, straight | `velocity` (TC: the body slip grows) |
| Bionic Spaceframe | every tyre slipping, off the pedals, low tank | `throttle` (SPIN: a driven tyre slipping under power), `brake` (LOCK: a front tyre slipping under the brake), `fuel` (FUEL: a low tank that drains) |
| Bionic Spaceframe | rear drive, on the throttle | `tyre_slip_ratio` (SPIN: a driven tyre that starts to slip) |
| AMG MBUX Supersport | lugging under the idle, power on | `idle_rpm` (the torque model's floor of n) |
| GT7 Modular Tripod | power on, rear drive, tyres near the limit | `tyre_slip_ratio` (SPIN: throttle and a driven tyre past its grip) |
| GT7 Modular Tripod | front wheels lock on the brake | No new input. LOCK turns the display to the BRAKE page, so the warm-frame allocation gate runs that page, the slide between two pages and the brake bar's red share. |
| Sim Pit Wall | full-throttle pull, upshift | `throttle` (the power curve is learned at full throttle, and shows once three rpm bands are known). It also draws the curve and the landing marker, so the warm-frame allocation gate runs those paths. |

Every other dash's inputs are reachable in the common scenarios.

## Dashes

Ten dashes have their own code today (Liquid Glass, Bonnet Line, Porsche Analog, Bosch DDU,
Tesla ADAS, Retro Cyber, Valkyrie LMP1, Vision Spatial Glass, AMG MBUX Superscreen, AMG MBUX Supersport). The other 64 (39 from the first catalog, the 23 still to build of the 24 added on 2026-11-28,
the liquid-metal dash added later that day and the Retro dash added on 2026-12-09, at the end of the table) draw the shared scaffold (`common::scaffold`), which reads rpm, the
limiter, gear and speed.

AMG MBUX Supersport shows torque derived from `power`, `rpm` and `idle_rpm` (τ = P·60 / (2π·n), the
idle as the floor of n). It does not read the packet's `torque`, which is unverified: no golden
packet carries it and its unit is not stated. Its `boost` shows on the `engine` centre page
(`config.extra["AmgMbuxSupersportCentre"]`), which no gate scenario picks, so `boost` is not in its row.

Kinetic Liquid Metal reads `cylinders` (`num_cylinders`), which is unverified: no golden packet carries it and it has not been checked against the real game. With a count outside 1..=16 (0 from a packet that does not fill it) the drop uses a virtual four at 15 Hz at idle. In [star_mode](../crates/fh6-clusters/src/clusters/kinetic_liquid_metal/physics.rs), c = 225 × MODE_K × (rpm ÷ idle)² ≈ 1.284 × (rpm ÷ idle)². Idle defaults to 800 rpm if non-finite or below 100 rpm.

Faraday Mandala's `cylinders` is unverified: bytes 228..231 come from the official field list and
are 0 in every golden packet; 0 falls back to the `FaradayMandalaCylinders` setting.

GT7 Modular Tripod shows one of six pages (`config.extra["Gt7ModularTripodPage"]`), and the gate
runs the default, G-G. `position` shows on TRAIL and `race_progress` on LAP, which no gate scenario
picks, so neither is in its row; the dash's own tests cover every page. `power` shows on POWER and,
for a car that made no boost over a full pull of a second, on the tachometer's inset; no gate
scenario pulls that long.

AMG ONE F1 derives its torque the same way from `power` and `rpm` (0 under 500 rpm), and does not
read the packet's `torque`. Its second stack row shows `boost`, or the engine speed until the car has shown boost.

| Theme | Dash | Reads |
|---|---|---|
| `LiquidGlass` | Liquid Glass | `race_on`, `rpm`, `max_rpm`, `idle_rpm`, `gear`, `speed`, `g_lat`, `g_long`, `velocity`, `power`, `boost` |
| `VisionSpatialGlass` | Vision Spatial Glass | `race_on`, `rpm`, `max_rpm`, `idle_rpm`, `gear`, `speed`, `throttle`, `brake`, `g_lat`, `g_long`, `velocity` |
| `Gt7HoodPro` | Bonnet Line | `race_on`, `rpm`, `max_rpm`, `gear`, `speed`, `throttle`, `brake`, `steer`, `g_lat`, `g_long`, `velocity`, `boost` |
| `AmgMbuxSuperscreen` | AMG MBUX Superscreen | `rpm`, `max_rpm`, `gear`, `speed`, `throttle`, `brake`, `g_lat`, `g_long`, `power`, `boost` |
| `DriftGlass` | Drift Glass | `rpm`, `max_rpm`, `gear`, `speed` |
| `GlyphDotMatrix` | Glyph Dot Matrix | `rpm`, `max_rpm`, `gear`, `speed` |
| `PorscheAnalog` | Porsche Analog | `race_on`, `rpm`, `max_rpm`, `gear`, `speed`, `throttle`, `brake`, `g_lat`, `g_long`, `car_ordinal`, `power`, `boost` |
| `PaganiHorologerie` | Pagani Horologerie | `rpm`, `max_rpm`, `gear`, `speed` |
| `BugattiTourbillon` | Bugatti Tourbillon | `race_on`, `rpm`, `max_rpm`, `gear`, `speed`, `g_lat`, `power`, `boost`, `tyre_temp`, `fuel` |
| `LfaV10Nurburgring` | LFA V10 Nürburgring | `rpm`, `max_rpm`, `gear`, `speed` |
| `KoenigseggGyro` | Koenigsegg Gyro | `rpm`, `max_rpm`, `gear`, `speed` |
| `BoschDdu` | Bosch DDU | `race_on`, `rpm`, `max_rpm`, `gear`, `speed`, `throttle`, `brake`, `g_lat`, `g_long`, `velocity`, `drivetrain`, `power`, `boost`, `tyre_slip_ratio`, `tyre_combined_slip`, `tyre_temp`, `fuel`, `race_progress` |
| `ValkyrieLmp1` | Valkyrie LMP1 | `rpm`, `max_rpm`, `gear`, `speed`, `throttle`, `brake`, `steer`, `g_lat`, `g_long`, `velocity`, `drivetrain`, `car_ordinal`, `power` |
| `Gt7ModularTripod` | GT7 Modular Tripod | `race_on`, `rpm`, `max_rpm`, `gear`, `speed`, `throttle`, `brake`, `clutch`, `handbrake`, `g_lat`, `g_long`, `velocity`, `car_ordinal`, `drivetrain`, `boost`, `tyre_slip_ratio`, `rumble_strip`, `car_class`, `fuel`, `driving_line` |
| `TeslaAdas` | Tesla ADAS | `rpm`, `max_rpm`, `idle_rpm`, `gear`, `speed`, `brake`, `g_lat`, `g_long`, `velocity`, `power`, `rumble_strip`, `puddle`, `tyre_combined_slip`, `race_progress`, `driving_line` |
| `WindshieldHud` | Windshield HUD | `rpm`, `max_rpm`, `gear`, `speed` |
| `ArNavWayfinder` | AR Nav Wayfinder | `rpm`, `max_rpm`, `gear`, `speed` |
| `F35HelmetHmd` | F-35 Helmet HMD | `rpm`, `max_rpm`, `gear`, `speed` |
| `RetroCyber` | Retro Cyber | `race_on`, `rpm`, `max_rpm`, `gear`, `speed`, `throttle`, `brake`, `g_lat`, `g_long`, `velocity`, `car_ordinal`, `power`, `boost` |
| `SynthwaveOutrun` | Synthwave Outrun | `race_on`, `rpm`, `max_rpm`, `idle_rpm`, `gear`, `speed`, `brake`, `g_lat`, `velocity`, `yaw_rate`, `car_ordinal`, `position`, `power`, `race_progress` |
| `EvaBioSync` | EVA Bio-Sync | `rpm`, `max_rpm`, `gear`, `speed` |
| `ChronoEventHorizon` | Chrono Event Horizon | `rpm`, `max_rpm`, `gear`, `speed` |
| `NeuralCyberSynapse` | Neural Cyber Synapse | `race_on`, `rpm`, `max_rpm`, `idle_rpm`, `gear`, `speed`, `throttle`, `brake`, `clutch`, `steer`, `g_lat` |
| `SolarisWarpCore` | Solaris Warp Core | `race_on`, `rpm`, `max_rpm`, `idle_rpm`, `gear`, `speed`, `g_lat`, `power`, `boost`, `torque`, `tyre_temp` |
| `AeroPlasmaBlade` | Aero Plasma Blade | `rpm`, `max_rpm`, `gear`, `speed` |
| `ShibuyaChromaticPrisma` | Shibuya Chromatic Prisma | `rpm`, `max_rpm`, `gear`, `speed` |
| `KineticLiquidMetal` | Kinetic Liquid Metal | `rpm`, `max_rpm`, `idle_rpm`, `cylinders`, `gear`, `speed`, `throttle`, `brake`, `g_lat`, `g_long`, `g_vert`, `velocity` |
| `CymaticResonanceField` | Cymatic Resonance Field | `race_on`, `rpm`, `max_rpm`, `idle_rpm`, `gear`, `speed`, `g_lat` |
| `ChronoMultiverse` | Chrono Multiverse | `rpm`, `max_rpm`, `gear`, `speed` |
| `LumenEtch` | Lumen Etch | `rpm`, `max_rpm`, `gear`, `speed` |
| `VernierLoupe` | Vernier Loupe | `rpm`, `max_rpm`, `gear`, `speed` |
| `DichroicLouvre` | Dichroic Louvre | `rpm`, `max_rpm`, `gear`, `speed` |
| `FibreOpticCorona` | Fibre-Optic Corona | `rpm`, `max_rpm`, `gear`, `speed` |
| `ApertureNine` | Aperture Nine | `rpm`, `max_rpm`, `gear`, `speed` |
| `AeroSmokeTunnel` | Aero Smoke Tunnel | `rpm`, `max_rpm`, `gear`, `speed` |
| `RattrapanteSector` | Rattrapante Sector | `rpm`, `max_rpm`, `gear`, `speed` |
| `SapphireMystery` | Sapphire Mystery | `rpm`, `max_rpm`, `gear`, `speed` |
| `RackFocus` | Rack Focus | `rpm`, `max_rpm`, `gear`, `speed` |
| `BionicSpaceframe` | Bionic Spaceframe | `race_on`, `rpm`, `max_rpm`, `gear`, `speed`, `throttle`, `brake`, `g_lat`, `drivetrain`, `power`, `boost`, `tyre_slip_ratio`, `tyre_combined_slip`, `car_class`, `tyre_temp`, `fuel`, `race_progress` |
| `GeodesicWell` | Geodesic Well | `rpm`, `max_rpm`, `gear`, `speed` |
| `Lightpainter` | Lightpainter | `rpm`, `max_rpm`, `gear`, `speed` |
| `TreadSeismograph` | Tread Seismograph | `rpm`, `max_rpm`, `gear`, `speed` |
| `StarSailOrigami` | Star Sail Origami | `race_on`, `rpm`, `max_rpm`, `idle_rpm`, `gear`, `speed`, `g_lat`, `g_long`, `boost` |
| `ArcLadderCascade` | Arc Ladder Cascade | `rpm`, `max_rpm`, `gear`, `speed` |
| `AuroraVeil` | Aurora Veil | `rpm`, `max_rpm`, `gear`, `speed` |
| `IsochromaticLoadPath` | Isochromatic Load Path | `rpm`, `max_rpm`, `gear`, `speed` |
| `AbyssalShearBloom` | Abyssal Shear Bloom | `rpm`, `max_rpm`, `gear`, `speed` |
| `HarmonographDrive` | Harmonograph Drive | `rpm`, `max_rpm`, `gear`, `speed` |
| `AmgMbuxSupersport` | AMG MBUX Supersport | `race_on`, `rpm`, `max_rpm`, `idle_rpm`, `gear`, `speed`, `throttle`, `g_lat`, `g_long`, `car_ordinal`, `power` |
| `SkylineR34Mfd` | Skyline R34 MFD | `rpm`, `max_rpm`, `gear`, `speed`, `throttle`, `car_ordinal`, `power`, `boost` |
| `VisionPetals` | Vision Petals | `race_on`, `rpm`, `max_rpm`, `idle_rpm`, `gear`, `speed`, `throttle`, `g_lat`, `g_long`, `velocity` |
| `AmgOneF1` | AMG ONE F1 | `race_on`, `rpm`, `max_rpm`, `idle_rpm`, `gear`, `speed`, `throttle`, `brake`, `g_lat`, `g_long`, `car_ordinal`, `power`, `boost` |
| `CarplayIsland` | CarPlay Island | `race_on`, `timestamp`, `rpm`, `max_rpm`, `gear`, `speed`, `brake`, `g_lat`, `g_long`, `drivetrain`, `tyre_temp`, `fuel` |
| `Gt3RsApogee` | GT3 RS Apogee | `rpm`, `max_rpm`, `gear`, `speed` |
| `Gt7CockpitPro` | GT7 Cockpit Pro | `rpm`, `max_rpm`, `gear`, `speed`, `throttle`, `brake`, `steer`, `g_lat`, `g_long`, `velocity`, `power` |
| `LiquidMorph` | Liquid Morph | `rpm`, `max_rpm`, `gear`, `speed` |
| `AmgMbuxTrackPace` | AMG MBUX Track Pace | `rpm`, `max_rpm`, `gear`, `speed` |
| `GtrNismoMfd` | GT-R Nismo MFD | `rpm`, `max_rpm`, `gear`, `speed` |
| `SimInputTrace` | Sim Input Trace | `rpm`, `max_rpm`, `gear`, `speed` |
| `LorenzButterfly` | Lorenz Butterfly | `rpm`, `max_rpm`, `gear`, `speed` |
| `AmgMbuxClassic` | AMG MBUX Classic | `rpm`, `max_rpm`, `gear`, `speed` |
| `SuminagashiMarble` | Suminagashi Marble | `rpm`, `max_rpm`, `gear`, `speed` |
| `T50Floodlit` | T.50 Floodlit | `race_on`, `rpm`, `max_rpm`, `gear`, `speed`, `throttle`, `brake`, `handbrake`, `g_lat`, `g_long`, `car_ordinal`, `power`, `tyre_combined_slip`, `tyre_temp`, `fuel` |
| `HakosukaS20` | Hakosuka S20 | `rpm`, `max_rpm`, `gear`, `speed` |
| `SimPitWall` | Sim Pit Wall | `race_on`, `rpm`, `max_rpm`, `gear`, `speed`, `throttle`, `clutch`, `g_lat`, `g_long`, `car_ordinal`, `power`, `boost` |
| `KaleidoscopeMirror` | Kaleidoscope Mirror | `rpm`, `max_rpm`, `gear`, `speed` |
| `RevueltoCorsa` | Revuelto Corsa | `rpm`, `max_rpm`, `gear`, `speed` |
| `ZNismoSport` | Z Nismo Sport | `race_on`, `rpm`, `max_rpm`, `gear`, `speed`, `throttle`, `brake`, `tyre_combined_slip`, `tyre_temp` |
| `GoldenAngle` | Golden Angle | `rpm`, `max_rpm`, `gear`, `speed` |
| `MclarenSlimDisplay` | McLaren Slim Display | `rpm`, `max_rpm`, `gear`, `speed`, `throttle`, `brake`, `g_lat`, `g_long`, `drivetrain`, `power`, `boost`, `tyre_temp`, `race_progress` |
| `HopfFibration` | Hopf Fibration | `rpm`, `max_rpm`, `gear`, `speed` |
| `HyperbolicTiles` | Hyperbolic Tiles | `rpm`, `max_rpm`, `gear`, `speed` |
| `FaradayMandala` | Faraday Mandala | `rpm`, `max_rpm`, `idle_rpm`, `gear`, `speed`, `throttle`, `g_lat`, `g_long`, `cylinders` |
| `TwinDialCharm` | Twin Dial Charm | `rpm`, `max_rpm`, `gear`, `speed` |
