# Koenigsegg Gyro (`KoenigseggGyro`): brief

Rewritten from board v2 (orch-hypercar, 2026-12-09). The old brief (a Ø540 carbon-and-titanium ring, a W-shaped reference symbol, 13 chevron pods, a horizon and pitch ladder) described parts that are not on the car and is gone. The catalog row stays the source of truth where it differs; the evidence and the departures are in [RESEARCH.md](RESEARCH.md), "Step 1 completed ahead" and "Board v2 and its departures". Board v2 and its measurements: `D:\FH6\dashes\koenigsegg_gyro\boards\v2\` (generator `gen2.mjs`).

- **Category:** Hypercar · **Target:** `recreation` (the Jesko SmartCluster) · **Kind:** rebuild · **View:** cockpit
- **Family:** Classic Analog (Design Council 3B). The bridge to the family is material (dark gloss bezel with a polished chamfer, the pendulum G meter), not layout: the screen's content is copied as it is.

## Layout (4K frame pixels, cockpit envelope 1440 x 560 from (1200, 1515))

One framed 5:3 screen on a short post, centred at (1920, 1812), and one satellite instrument.

- **Frame (turns with the wheel).** Bezel 739 x 482 (dark gloss body, 3 px chamfer lit by the one light), screen 660 x 396, post 165 x 28. It turns about the screen centre by the steering angle, clamped to +-4 degrees on this board (the real wheel turns steer / 127 x 522 degrees; a life-size variant, W 464, turns freely to +-25 degrees). At the clamp the rotated hardware stays inside x 1535..2307, y 1529..2062. Turning with the frame: the bezel, the post, the two lozenge pointers with their double rules, the four corner arcs with their numerals and the four corner icons.
- **Level core (does not turn).** Inside a thin lime circle (radius 182 at the screen centre): the gear at 12 o'clock in a dark 100 x 112 notch; the gear-ready tell-tale; a violet band across the centre with the 4-digit rpm and "rpm"; a lime shift arrow inside each end of the band; a rev ring of 20 segments over the top (9 to 3 o'clock); POWER (kW) lower left and BOOST (bar) lower right, two rows deep; the logo zone; two trip numbers with "km"; the 3-digit speed with "km/h".
- **The gyro read.** At steer 0 the pointers meet the band ends; with the wheel turned they leave the level band, and the angle between them and the band shows how far the wheel is turned. This is the signature.
- **Satellite.** The Jesko's pendulum G meter, centre (1370, 1800), 176 px, left of the bezel.

## Ranks
1. The gear: Russo One, font 118, cap about 85, white with a soft glow, 16:1 or better at the blur gate (7:1 needed).
2. The speed: Russo One, font 61, cap about 42, tabular, 6.6:1 or better (4.5:1 needed). Ratio gear to speed about 2:1.
3. The rpm digits on the band (font 51, 7.2:1 or better) and the shift arrows (42 px tall, the only strobing part).
4. The rev ring, the fans, the corner arcs (one white cell = the value) and the pendulum.
5. Corner icons, scale numerals, labels and units.

## Colour and type
- Palette roles: ground `#0B0A1E`, unlit cells `#5B45B8`, band `#3A3182`, lime `#B8E840` (accent), ink `#F2EEF8`; two factory palettes (grey, violet) as in the photos. Red only for warnings.
- Digits in Russo One. Labels, units and scale numerals in Titillium Web 600 or 700. Both are OFL and in `assets/fonts`; the user's font replaces them with tabular figures kept.
- Static p95 over the housing region at or below 0.20 (board v2: 0.047).

## Telemetry
- `steer` drives the frame angle (critically damped spring, 12 rad/s; clamp as above, a "fixed frame" toggle in the OSD). The level core is drawn without the rotation.
- `rpm` drives the digits and the ring (20 segments, filled white from 9 o'clock over the top; the last three go lime from 87.5% of max rpm). The arrows go dim lime from 92% of the shift rpm, full lime at it, and strobe at the limiter (10 Hz, 50% duty; 2 Hz breath in gentle mode). The gear-ready tell-tale lights from 96% of the shift rpm.
- `gear` and `speed` drive the gear and speed (R in `warning`, N at 72% ink; mph or km/h from config).
- `power` and `boost` drive the fans (columns of 7 filled from the bottom end up; power against the peak seen this session, boost in bar, hidden for a car with no boost).
- `distance_traveled` drives trip A (km this session) and trip B (km since the last stop, held by the dash).
- `g_lat` drives the one light (-135 + 25 x g_lat degrees) and the pendulum (atan(g_lat), to the left in a right-hand turn). `roll` is not used until check C.
- Stand-ins for the gauges the game cannot send (coolant, oil pressure, fuel pressure) are in RESEARCH.md, section 5.

## Logo and name
The logo zone is a 64 x 64 square at (1888, 1842) to (1952, 1906) under the band, clear of every moving part. It shows the driven car's logo or the user's custom name; the bezel carries no engraved maker's mark.

## Signature moment
The counter-rotation: the frame turns, the level core holds still, and the pointers split from the band. At the limiter only the arrows strobe. On a gear change the numeral swaps in one frame with a 120 ms afterglow. First launch plays the self-test inside the 350/300 ms sweep.

## Hardware for Blender
The per-part list (bezel, chamfer, cover glass, post, engraved strip, G-meter housing, face and pendulum, with sizes) is in RESEARCH.md, "Board v2 and its departures". Procedural fallbacks: SDF round rects and a straight 3 px gradient stroke for the chamfer.

## Risk
A turning frame loses some reading accuracy: the clamp and the level core keep gear, speed and the arrows readable at any angle. The real mapping turns the frame upside down at full lock, so a clamp or the fixed-frame toggle is part of the design. Performance: SDF only.
