# KoenigseggGyro: research note

Build #52, catalog row 11, category Hypercar, Target `recreation`, family Classic Analog, view cockpit only (a rebuild). Pre-researched 2026-11-28 by the thread 'Research the upcoming dashes ahead' before this dash's own thread started. The dash thread checks every point at step 1 and extends it. Facts, maths and ideas only: the layout is designed on the Penpot board after LIBRARY DONE.

**Labels.** **Cited** means the fact was read on the linked page on 2026-11-28. **Photo n** means it was seen in reference photo n of section 2, opened at full size in the PC browser on 2026-11-28; the screen is about 340 px wide in the sharpest frame (photo 2), so every Photo point names what step 1 must confirm. **Computed** means worked out with `python3`, inputs and numbers shown. **Our reading** is a conclusion or an idea for this dash, open to the direction check. Telemetry is written for the 88-field decoder (main 60c99c9).

**Which car.** The 2020 Koenigsegg Jesko is in the game (`car_brands.json`, ordinal 3315), and so are the 2024 Gemera (4081), 2016 Regera (2526), 2017 Agera RS (2910), 2011 Agera (1397), 2015 One:1 (2188) and 2008 CCGT (1007). The Jesko and the Jesko Absolut share the SmartCluster. **Target: the Jesko SmartCluster** (Our reading; the brief names it).

## 1. The real display

### 1.1 Feature inventory: the Jesko SmartCluster

| # | Feature | Label and source |
|---|---|---|
| R1 | **Where it sits.** A "racing-inspired and very compact 5.0 inch, 108 mm x 64.8 mm SmartCluster instrument screen", "mounted directly behind the steering wheel", it "turns as the steering wheel turns". In the photos it stands on a short post above the airbag hub, inside the rim's upper opening, landscape, its lower edge just behind the chrome hub ring. The Drive calls it the display "mounted at the top" of the wheel. | Cited: [Koenigsegg, Jesko](https://www.koenigsegg.com/model/jesko-attack); [The Drive](https://www.thedrive.com/news/28249/300-mph-koenigsegg-jesko-hypercar-boasts-worlds-first-gyroscopic-gauge-cluster). Photo 1, 3 |
| R2 | **What turns and what stays level.** "While the screen physically rotates with the steering wheel, the central zone, and the key information within it, always remains at level as the steering wheel turns." Photo 2 shows it: the frame stands 56° clockwise of the rpm band and the figures (measured on 2026-12-22 by line segments: long edges at +40.4°, short edges at -48.9°, the band at -16.1°; the picture itself leans). Qt's own page says of the SmartWheel, not of the SmartCluster, that its UI turns against the wheel: read together with the touch buttons in the next sentence, that seems to mean the pads on the spokes, so it proves nothing about the screen. | Cited: [Qt press release via Automotive World, 2019](https://www.automotiveworld.com/news/qt-brings-digital-cockpit-to-koenigsegg-hypercars/). Measured: photo 2. Read again on 2026-12-22: [Qt, built with Qt](https://www.qt.io/development/koenigsegg-built-with-qt) |
| R3 | **Sensor.** The Drive says "the cluster uses a gyroscope to rotate the important information inversely to the wheel's movement". Qt and Koenigsegg do not name the sensor (it could equally be the steering-angle sensor). | Cited: The Drive; **unconfirmed** which sensor |
| R4 | **Screen geometry.** 108 x 64.8 mm is exactly 5:3, diagonal 125.9 mm (4.96 in). A 5:3 panel of that size is commonly 800 x 480. | Computed: hypot(108, 64.8) = 125.95 mm; 108 / 64.8 = 1.667. The resolution is Our reading, **unconfirmed** |
| R5 | **Bezel.** A black chrome frame with a polished edge and an arched crown, "Jesko" engraved in script on the crown. Two legs run down from it behind the airbag's stepped chrome ring, whose inner field is black leather; between the legs, under the screen, an open recess shows gloss carbon twill (corrected 2026-12-22, section 11). The carbon cylinder of Photo 1 is the hub behind that ring: the driver does not see it. | Photo 1, 2, 3. Steel or chrome-plated, **unconfirmed** |
| R6 | **The level central zone is round.** A large circle fills the screen height: an outer ring of thick rectangular segments (two rows deep on the left), inside it thin concentric lime-green arcs. The circle's diameter is about the screen height, so it can turn inside the rectangle without being cut. | Photo 1, 2. Segment count is roughly 30 to 40 per side, **unconfirmed**: step 1 counts on a sharper frame |
| R7 | **Gear.** A large white bold "N" at 12 o'clock inside the ring, with a soft glow. | Photo 1, 2, 3 |
| R8 | **Engine speed.** A digital "0000" with a small "rpm" unit, white bold digits on a lighter horizontal pill band across the circle's centre. Whether the segment ring also fills with rpm is not visible on a parked car (Photo 1 shows the segments grey, Photo 2 purple). | Photo 1, 2. The ring as a rev bar is Our reading, **unconfirmed** |
| R9 | **Arrows on the band.** Lime arrows at both ends of the rpm band, pointing outward: the turn indicators. | Photo 2; Our reading that they are indicators |
| R10 | **Power and boost.** The Drive: "perhaps the coolest of all, a power meter". Curved labels "POWER (kW)" along the lower-left inner arc and "BOOST (bar)" along the lower-right inner arc, so the two lower inner arcs are the power and boost meters. | Cited: The Drive. Photo 1, 2 (labels); the fill behaviour is **unconfirmed** |
| R11 | **The stack under the band.** The Koenigsegg wordmark (underlined), then a pair of small three-digit numbers ("000 000", trip and odometer or similar), then a large three-digit speed with "km/h" under it. | Photo 1, 2. What the pair shows is **unconfirmed** |
| R12 | **Four corner icons and edge scales.** "Four small icons at each corner of the screen", among them "engine coolant temperature and fuel level". Photos show each icon in a thin circle with a short bar scale along the screen edge: coolant 40 to 120 top left, an oil gauge 0 to 6 lower left (icon labelled "Oil"), fuel E to F right, and a fourth 0 to 6 lower right. | Cited: The Drive. Photo 1, 2. The fourth gauge's quantity is **unconfirmed** |
| R13 | **Do the corners rotate?** The Drive says the corner icons "also rotate with the display to remain level". The Qt release says only the central zone stays level, and in Photo 2 the edge scales look parallel to the tilted frame. | Sources conflict. Our reading: the edge scales ride the frame and the icons inside them turn level. Step 1 settles it from the video in section 3 |
| R14 | **Colour.** Near-black blue ground; segments grey (Photo 1) or violet (Photo 2), lime-green arcs, arrows, scale numerals and headlamp tell-tales, white digits. Koenigsegg lime also on the wheel's wordmark plate and one G-meter face. Two looks suggest selectable themes. | Photo 1, 2, 3. Themes are Our reading, **unconfirmed** |
| R15 | **Typography.** Digits square-shouldered, wide and heavy, close to Microgramma or Eurostile Extended Bold; labels small caps in the same family; the wordmark is Koenigsegg's own lettering. Closest repo font: Michroma (`wide`), already the family's wordmark face. | Photo 1, 2; the match is Our reading |
| R16 | **The wheel round it.** A rounded-rectangle rim in black Alcantara with a light stripe at 12 o'clock, a gloss carbon lower rim carrying a lime "Koenigsegg" plate, a round chrome-ringed hub with the ghost shield, chrome paddles, and two SmartWheel touch pads ("two small touchscreens ... haptic feedback") at 3 and 9. | Photo 3; Cited: Koenigsegg, Jesko |
| R17 | **The other instrument.** "A hand-made, high-precision analogue G-force meter is housed inside a beautiful chronograph-inspired bezel that sits atop the dashboard"; "the pendulum and needle" show the car's behaviour; the scale "is calibrated to account for the angle of both the car and the bezel". Top Gear: "the bright orange G meter as it spins and rotates in its housing". Photo 2 shows a lime face with a vertical silver needle. | Cited: Koenigsegg, Jesko; [Top Gear interior, O. Marriage, 2024](https://www.topgear.com/car-reviews/koenigsegg/jesko/interior). Photo 2 |
| R18 | **Engine and steering facts.** 5.0 l twin-turbo V8, redline 8,500 rpm, 1,280 hp at 7,800 rpm (1,600 hp on E85), 9-speed Light Speed Transmission with seven clutches; steering "2.9 turns lock-to-lock", 11 m turning circle, no rear steer listed. | Cited: [Koenigsegg, Jesko Attack specifications](https://www.koenigsegg.com/technical-specifications-jesko-attack); Koenigsegg, Jesko |

### 1.2 The sister displays

| # | Car | What it is | Label |
|---|---|---|---|
| R19 | Regera, Agera RS (both in the game) | First-generation SmartCluster, fixed behind the wheel (Qt: SmartCenter and SmartCluster "are used in Koenigsegg's Agera RS and Regera"). Regera: a wide oval screen under a carbon hood, a round speed dial at its centre with a digital speed, a green bar stack on the right, R N D below. | Cited: Qt release. Photo 4 |
| R20 | Gemera (in the game) | A wider landscape screen on the wheel's upper spoke; black ground, amber bracket arcs either side of a central numeral (2020 press render). Whether it counter-rotates is **unconfirmed**. | Photo 5 |
| R21 | CC850 (not in the game) | Second-generation Chronocluster, analogue: "Engine speed (rpm) is on the outer perimeter, vehicle speed is indicated via a precision dial on a central perimeter, and turbo boost information in the center". The first was designed for the CCX. | Cited: [Koenigsegg, CC850](https://www.koenigsegg.com/model/cc850) |

### 1.3 The brief against the real car

| Brief | Real car | Verdict |
|---|---|---|
| Outer part turns with steering, a core stays level | Screen and frame turn; the round central zone stays level (R2) | **Matches** in principle |
| Ring turns ±32° at full lock | The wheel turns ±1.45 turns, ±522° (R18, section 4) | **Invention**; ±32° is 6.1% of the real angle |
| Ø540 carbon-and-titanium ring | A 5:3 rectangle in a black chrome bezel with a polished edge and an engraved "Jesko", over an open carbon recess and the airbag's chrome ring (R4, R5); the round thing that turns is the Alcantara rim with its 12 o'clock stripe (R16) | **Invention** in shape and material |
| Gear in a fixed W reference symbol; horizon and pitch ladder | "N" at 12 in the level circle (R7); no attitude display on the car | **Invention** (aircraft) |
| 13 chevron pods on a level shelf | No shift lights on the wheel or screen in any photo | **Invention** (the house rule needs a strip; section 7) |
| Rev arc on the rotating ring, shift at the ring's 12 | Rev segments are inside the level circle (R6, R8); the rim's 12 o'clock stripe turns with the wheel (R16) | Arc placement is an **invention**; a turning 12 o'clock mark is **real** |
| Speed digits under the gear in a level window | Speed at the foot of the level stack (R11) | **Matches** |
| Four level corner micro-labels | Four corner icons with edge scales (R12), rotation disputed (R13) | **Matches** in count; content and rotation differ |
| Saira, B612 Mono, Barlow | Square extended face (R15) | **Departure** from the real look |
| Self-test −32° → +32° → 0 | Not documented | **Unconfirmed** |

**Better real target?** No: the Jesko is in the game and its display is the brief's own idea. Two Koenigsegg analogue instruments fit the Classic Analog family better than anything the brief invents: the Jesko's own pendulum G-meter (R17) and the CC850 Chronocluster's concentric rpm, speed and boost (R21). Section 5 uses both.

## 2. Reference photos

| # | What it shows | Direct image URL | Source page |
|---|---|---|---|
| 1 | SmartCluster close-up, ignition on: N, segment ring, lime arcs, POWER and BOOST labels, rpm band, wordmark, speed, corner icons, polished "Jesko" bezel | https://static0.topspeedimages.com/wordpress/wp-content/uploads/2023/10/2020-koenigsegg-jesko-steering-wheel.jpg | [TopSpeed Jesko pictures](https://www.topspeed.com/cars/koenigsegg/2020-koenigsegg-jesko-ar184895/pictures.html) |
| 2 | Wheel turned by 56° against the level central zone; violet theme with km/h and rpm units; lime G-meter on the dash | https://www.thedrive.com/wp-content/uploads/images-by-url-td/content/2019/05/20190528-Jesko-Steering-Wheel.jpg?quality=85 | [The Drive, 2019](https://www.thedrive.com/news/28249/300-mph-koenigsegg-jesko-hypercar-boasts-worlds-first-gyroscopic-gauge-cluster) |
| 3 | The whole wheel straight on: rim, 12 o'clock stripe, hub, screen, paddles, touch pads | https://www.supervettura.com/images/koenigsegg/jesko-gallery-3.jpg | SuperVettura Jesko Absolut gallery (official UK dealer) |
| 4 | Regera SmartCluster | https://www.supervettura.com/blobs/Cars/123/3af12109-1459-4f15-bd3d-fb5a263d17fa.jpg | SuperVettura Regera listing |
| 5 | Gemera wheel screen (press render "Gemera interior 4") | not captured | [Koenigsegg press room on Cision](https://news.cision.com/koenigsegg) |
| 6 | CC850 Chronocluster | not captured | [Koenigsegg, CC850](https://www.koenigsegg.com/model/cc850) |
| 7 | Jesko analogue G-force meter | not captured | [Koenigsegg, Jesko](https://www.koenigsegg.com/model/jesko-attack) |
| 8 | Top Gear interior gallery (19 frames) | not captured | [Top Gear interior](https://www.topgear.com/car-reviews/koenigsegg/jesko/interior) |
| 9 to 11 | Jesko at Auto Zurich 2024 (CC BY-SA 4.0), car context and carbon | https://upload.wikimedia.org/wikipedia/commons/0/05/Koenigsegg_Jesko%2C_Auto_2024%2C_Zurich_%28PANA0951%29.jpg (and PANA0954, PANA0957 in `SOURCES.md`) | Wikimedia Commons |

Drive `references` folder: https://drive.google.com/drive/folders/1CGp812eTQxdH2y-5j9qQFXhX_4Xf2mW8 (holds `SOURCES.md` with all eleven entries; no image bytes were saved, the PC fetches the listed URLs).

## 3. How the real thing behaves, with motion notes

Motion reference: the walk-around video embedded by Motor1 France shows the counter-rotation from 5 min 36 s ([Motor1 FR, K. Bouguerra, 2019](https://fr.motor1.com/news/352202/video-tableau-bord-gyroscopique-jesko/)). It could not be played here; step 1 watches it for every timing below.

| State | What is known | What the dash does (Our reading unless cited) |
|---|---|---|
| Start-up | Qt "improved cluster boot time" (Cited, Qt). No start-up animation documented. | The level circle draws in from the centre while the frame is still; the ghost shield shows for one beat. First launch only (`IsRaceOn` 0→1), inside the family's 350/300 ms sweep. |
| Idle, wheel straight | Photo 1: everything level, segments dim. | Still. Only the digits change. |
| Cornering | The frame turns with the wheel; the central zone stays level (Cited, Qt). | The frame turns with steer on a critically damped spring; the circle's content is counter-rotated every frame so its net angle is the horizon's (section 4). |
| Pull to the limiter | Digital rpm climbs; power and boost arcs presumably fill (**unconfirmed**). | Ring segments fill clockwise from the left; the power arc fills from the car's measured peak; boost arc from 0. |
| Limiter, shift | No shift lights on the car. | House rule: only the shift strip strobes (section 7). |
| Gear change | LST changes gear "at near light speed", across any gears (Cited, Koenigsegg). | The numeral swaps in one frame (section 7). |
| Braking, lateral G | The analogue G-meter's pendulum swings and spins in its housing (Cited, Top Gear; Koenigsegg). | The pendulum satellite swings (section 4). |
| Reverse, neutral | "N" shown at rest (Photo 1). | R in `warning`, N at 72% ink. |
| Shut-down | Not documented. | The host hides the dash on a stale stream; nothing to draw. |

## 4. The maths

The catalog has no maths row for this dash. Two exact models drive it; neither needs a row, but the unit tests can assert these values.

**4.1 Steering to frame angle (real mapping).** The real wheel turns 2.9 turns lock to lock (R18), so ±1.45 turns = ±522°. The game's `steer` (i8, −127..127) is the player's input at full lock either way. Real mapping: θ = clamp(steer / 127, −1, 1) × 522°. Brief mapping: × 32°.

| steer | Real θ | Brief θ |
|---|---|---|
| 2 (golden 03) | 8.2° | 0.5° |
| −5 (golden 07) | −20.6° | −1.3° |
| 45 (golden 08) | 185.0° | 11.3° |
| −60 (golden 19) | −246.6° | −15.1° |
| ±127 | ±522° | ±32° |

Computed (`python3`). Our reading: whether FH6 reduces steer input with speed is unknown, so the mapping is "input angle", not road-wheel angle. The level content's angle relative to the frame is −θ, so its screen angle is 0 (or the horizon's roll, if 4.3 is used).

**4.2 Fitting a turning rectangle in the binnacle.** The cockpit envelope is 1440 × 560 (CLUSTER_PROMPT step 2). A 5:3 screen turning through any angle needs its diagonal within 560 px: 480 × 288 px (4.45 px per real mm). A 900 × 540 screen fits only within ±1.3° before its rotated height passes 560. A 5:3 screen inscribed in the brief's Ø540 ring is 463 × 278. The level circle is at most the screen height, 60% of its width (64.8 / 108). Computed (`python3`, height(θ) = w|sin θ| + h|cos θ|). This is the board's key question (section 9).

**4.3 The pendulum G-meter.** A pendulum in the car hangs along the specific-force vector, so its angle from the car's vertical is φ = atan2(a_lat, g) on a level road: 0.25 g → 14.04°, 0.5 g → 26.57°, 1.0 g → 45.00°, 1.5 g → 56.31°, 2.0 g → 63.43°. Computed. With body roll ρ, gravity adds g·sin ρ to the lateral component (MODEL; sign of ρ unverified, 5.1). The real meter's scale "is calibrated to account for the angle of both the car and the bezel" (Cited), which is this correction. Test values: φ(0) = 0; φ(1 g) = 45°.

## 5. Telemetry mapping

| Visual part | Input | Status | Transform |
|---|---|---|---|
| Frame (bezel, edge scales, 12 o'clock stripe) angle | `steer` (raw i8 in `FrameInput::telemetry`; not in `Signals`) | verified | 4.1, critically damped spring (brief: 12 rad/s, settles to 2% in 0.48 s, Computed 5.8/ω); optional clamp and a 'fixed frame' OSD toggle |
| Level circle counter-rotation | the frame angle | derived | −θ each frame, same spring state, so it never lags |
| Gear numeral at 12 | `gear` | verified | `Gear` to glyph; R `warning`, N 72% ink |
| Digital rpm on the band | `rpm` | verified | integer, held within 0.8 % of the limiter, 60 rpm at least (first 60 rpm; see HISTORY, 2026-12-22) |
| Segment ring | `rpm`, `idle_rpm`, `max_rpm`, `shift_rpm` | verified | segments lit = floor(n × rpm / max_rpm), `ribbon` spring |
| POWER (kW) arc | `power` | verified | power ÷ peak power seen this session (learned), unit `signals.power_unit` |
| BOOST (bar) arc | `boost` | verified | psi × 0.0689476 bar (12 psi = 0.83 bar, Computed). The plan was to hide it for NA cars and EVs; not built (`HANDOVER.md`, "Departures") |
| Speed | `speed` | verified | tabular, km/h or mph from config |
| Trip pair under the wordmark | `race_progress.distance_traveled` | decoded, offset confirmed at check C | km or mi; fallback ∫ speed dt from `timestamp` |
| Fuel edge scale (E to F) | `fuel` | decoded, offset confirmed at check C | 0..1 assumed, **unconfirmed** units; fallback: hide |
| G-meter pendulum | `g_lat`, `g_long`, `orientation.roll` | g verified; roll decoded, offset confirmed at check C | 4.3 on a pendulum spring; fallback without roll |
| Drift caret | `yaw_rate` and `tyre_slip` | decoded, offset confirmed at check C | fallback β = atan2(v_x, v_z) from `velocity` (verified) |

**Roll and pitch: what the golden packets say.** All 20 packets in `tests/golden/packets/` hold 0.0 in yaw, pitch, roll (offsets 56, 60, 64) and in all three angular velocities (44, 48, 52), and 0.0 in every tyre slip angle (164 to 176) (Computed: read with `struct` in `python3`). So **roll's sign and units cannot be verified on the golden packets**: the brief's "verify on tests/golden/packets (97% rule)" cannot be met. It moves to check C at the PC (a capture with the car on a known banked or cambered surface). Until then the horizon or pendulum roll term uses the brief's own fallback: tilt from `g_lat`, clamped, labelled derived. The packets are synthetic: steer +45 comes with `acceleration_x` +6.5 and `velocity_x` +8.2, so steer sign matches lateral sign there, but that is not a game capture.

### What the game cannot send

| Real part | Replacement ideas (recommended first) |
|---|---|
| Coolant 40 to 120 °C scale (R12) | **Tyre temperature arc**: the four `tyre_temp` values (decoded, offset confirmed at check C) as a hot-cold scale in the same corner, same icon ring; fallback: hide. Or **torque**: `torque` (decoded) or power × 60 ÷ (2π rpm), 330.6 Nm at 180 kW and 5,200 rpm (golden 08, Computed). |
| Oil 0 to 6 scale (R12) | **Throttle and brake bars** in the two lower corners (verified). Or **slip ratio** of the driven wheels (decoded) by `drivetrain`. |
| Fourth corner gauge (unknown, R12) | **Longitudinal G bar** (verified). Or **suspension travel** mean (decoded). |
| Turn-indicator arrows (R9) | **Shift arrows**: the two lime arrows fill with the last 8% before the shift rpm and become the shift strip (section 7). Or **steer-direction cues** that light the arrow on the side the wheel is turned. |
| Headlamp tell-tales (R7) | **Gear-ready tell-tale** that lights when rpm passes the learned upshift point. Or nothing: leave the zone black. |
| Theme choice (R14) | Palette roles: segments `primary`, arcs and arrows `accent`, digits ink; the violet and grey looks become two factory palettes. |
| Lift, cruise, SmartWheel media and phone (R16) | **The pendulum G-meter** as the satellite where the touch pads would be. Or a **CC850 Chronocluster satellite** (rpm outer, speed middle, boost centre, R21). |

## 6. Edge cases

- **Max rpm 0 or tiny:** `Signals` floors max at 1; draw the segments empty and the digits only. **Idle near max:** segments start from idle, so a car with idle 90% of max shows a short live range, not a full ring.
- **12,000+ rpm:** the digital rpm needs five digits; size the band for 5. **Diesel 4,500:** fewer segments lit, same geometry. Scale always from the driven car's max (CATALOG, "Rev scales follow the car").
- **EVs and the Regera:** the Regera has a single-speed direct drive (its own cluster shows R N D, Photo 4); when gear stays 1 and `num_cylinders` is 0 (decoded), show **D**; hide BOOST. Not built, because no real packet of such a car has been seen (`HANDOVER.md`, "Departures").
- **Reverse:** R in `warning`. **Neutral:** N at 72% ink. **Gear above 10:** two digits, the numeral box sized for "10".
- **Units:** km/h or mph and kW or hp from `AppConfig`; the real screen prints "km/h" and "kW" (Photo 2), so print the user's unit in the same place.
- **Limiter bounce (about 50 rpm a frame):** hysteresis of 0.8 % of the limiter (60 rpm at least) on the digits and on the end of the ring's light, so neither a 50 rpm bounce nor a held shift point (60 rpm a frame at 8,700) flickers.
- **Steering spikes:** a crash snaps `steer`; the spring and a 720°/s slew cap keep the frame from whipping. Real mode at ±522° turns the frame upside down; content stays level, edge scales read upside down as on the car.
- **Huge G, airborne:** the pendulum clamps at ±70°; in the air (`g_vert` near 0, verified) it eases to rest.
- **Stale or paused:** the host hides the dash. **Palette extremes:** the level circle keeps contrast against true black; segments never take red except at the shift point.
- **Font swap:** the user's font replaces the square face; keep tabular figures. **Reduced flash:** 2 Hz breath on the strip. **Colour vision:** the shift strip also changes shape (arrows fill), not only colour.

## 7. Signature moments

**Limiter (only the shift strip strobes: 10 Hz at 50% duty, 2 Hz breath in gentle mode).**
1. **Recommended: the indicator arrows become the strip.** The two lime arrows at the ends of the rpm band (R9) fill inward with the last 8% of revs and strobe together at the limiter. They sit in the level zone, so they never tilt, and they are the real screen's own shapes.
2. **The 12 o'clock stripe.** The rim's light stripe at 12 (R16) becomes a short arc strip on the frame that strobes wherever the wheel is turned. Real, but it turns, so it reads worse in a corner.
3. **The ring's last segments** as a short arc above the N. Simple, but the segments are also the rev bar, which then flashes in part.

**Gear change.**
1. **Recommended: Light Speed swap.** The numeral changes in one frame, no slide, because LST shifts "at near light speed" (Cited); the outgoing glyph leaves a 120 ms afterglow at 30% and the band behind it brightens once.
2. **Seven-clutch tick.** Seven small ticks round the N light in sequence over 70 ms, one per LST clutch (Cited: seven clutches), then go dark.
3. **Chronocluster roll.** The numeral rolls like a date disc. Real to the CC850's analogue line, less true to the Jesko.

## 8. What it needs from the 4K library

**The kit made for this dash** (PREBUILD.md and `kits.rs` on `origin/claude/project-thread-ib67x9`, manifest in `assets/clusters/koenigsegg_gyro/prebuild/manifest.json`):
- `carbon_twill_12` (Blender swatch, 4096²): the gloss carbon of the lower rim (R16). The recess under the screen (R5) has its own finer weave, tows of 8 px, made for this dash.
- `brushed_titanium` (Blender swatch, 4096²): no real counterpart on the wheel; keep for the G-meter case side.
- `instrument_ring_540` (Blender sprite, 556 px, three light keys): the brief's ring. The real turning part is a 5:3 bezel and an Alcantara rim, so this ring only survives if the board keeps a round frame (section 9).

**Shared parts it can reuse:** `chrome_matcap` and `chrome_fresnel` (KineticLiquidMetal kit) for the polished bezel and hub ring; `alcantara_black` (McLarenSlimDisplay kit) for a rim band; the Koenigsegg logo (dial variant) for the ghost; Michroma MSDF (repo `assets/fonts/michroma`) for the square digits; `antiglare_matte_grain` is not wanted (the real cover glass is glossy, Photo 1).

LIBRARY GAP: a lacquered G-meter face swatch, 4096² disc, in two colours (orange and lime, R17) with a fine printed gradient scale left to the dash, for the pendulum satellite (Blender, asset-forge lacquer material).
LIBRARY GAP: a glossy cover-glass reflection map, 4096² luminance (a soft studio-window highlight on black, no tint), cropped to the screen window the board sets, so the real glossy TFT reads as hardware under the family's one moving light (Blender, asset-forge hero rig).
LIBRARY GAP: an engraved-line normal strip, 2048 × 64, for the polished bezel's top edge, where the real car engraves its model name (R5); the dash engraves a plain line or the user's custom name, never copied brand lettering (Blender).

## 9. Departures and open questions for the board

1. **Shape of the turning part.** Real: a 5:3 rectangle (R4). The envelope allows only 480 × 288 if it turns freely (4.2). Options: (a) the real rectangle at 480 × 288 with the frame and edge scales turning; (b) the brief's round frame, with the edge scales and corner icons moved onto it, so it fits at Ø540; (c) a large rectangle with a clamp near ±1.3°, which defeats the idea. Our reading: (b) for legibility, with the rectangle drawn as a polished 5:3 window inside the round frame; the board decides.
2. **Rotation range.** Real ±522° or a clamp. Our reading: real mapping by default, with the brief's 'fixed frame' toggle and an optional clamp setting.
3. **Horizon and pitch ladder.** Not on the car. Our reading: replace with the pendulum G-meter (R17, 4.3), which uses roll the physical way.
4. **W reference symbol and 13 chevron pods.** Not on the car; replaced by the circle's N and the arrow strip (section 7).
5. **Family fit.** The real screen is digital; Classic Analog asks for horology. The bridge is Koenigsegg's own analogue instruments: the chronograph-bezel G-meter and the CC850 Chronocluster.
6. **Corner rotation (R13).** Settle from the video before drawing.
7. **Fonts.** Michroma or another square extended face for digits, against the brief's Saira and B612; the swappable font still applies.
8. **Colour.** Real lime and violet or grey; the family's orange `primary` matches the orange G-meter (Top Gear). Lime goes to `accent` so palettes still recolour it.
9. **Siblings.** ValkyrieLmp1 is a carbon yoke with a blue round rev counter and ten LEDs; PaganiHorologerie two dials in a tonneau; BugattiTourbillon a skeleton movement; T50Floodlit one floodlit dial. This dash is the only one whose frame turns with the wheel, the only 5:3 window, and the only one with a pendulum: keep all three.

## 11. What the build thread measured (2026-12-16 to 2026-12-22)

Measured on photos 1, 2, 3 and 13 at 4x or more, squared up so that the screen is 5:3. Lengths are in board px: 1 mm on the car is 5.93 px, and the screen is 640 × 384. This is what board v5 follows.

| Part | Measured on the car | Photo |
|---|---|---|
| Frame, from outside in | Polished edge 5 to 7 px along the crown and both flanks; crown face 57 px tall, almost black, with the script; flanks 41 px, their outer half taking one broad, very bright reflection that starts in a point a fifth of the way down; polished chamfer 10 to 14 px round the glass, mostly dark, with thin bright lines and bright corners; a black bar under the screen | 3 |
| Below the screen | Open recess with gloss twill, strong light and dark tows, legs on both sides, then the airbag's ring | 3 |
| Airbag ring | About 48 px wide: dark outer steps with thin bright lines, one broad polished band that mirrors a window, a dark line, a light satin band, then black leather | 2, 3 |
| Level circle | 60 % of the screen's width, as computed in 1.1; ring of cells about 9° each, a trapezoid tile for the gear at 12 and one for the speed at the foot | 1, 2, 3 |
| Band | A pill with pointed ends across the whole circle, one arrow inside each end; pointers on the frame's side meet it from outside | 2, 3 |
| Lower quarters | Two rows of cells, the inner row half as wide; POWER (kW) and BOOST (bar) set letter by letter on the curve inside them | 1, 2 |
| Corner gauges | Six cells each on a curve round the circle, an icon in a lime ring, numerals at both ends | 1, 2, 3 |
| Digits | Width 0.81 of the cap height, stems 0.27, counters 0.28 × 0.5. Russo One is the closest open face; Michroma only fits the wordmark and the crown | 1, 3 |
| G-meter | Broad near-white polished ring with dark patches, white-silver scale ring with black marks, bright lime satin face, a flat polished bar across the full diameter, a thin black needle with arrowheads at right angles to it, black housing | 2, 13 |
| Colours | Violet cells, lime lines and numerals, near-white digits on blue-black (photos 2 and 3); photo 1 is the same screen in another light | 1, 2, 3 |

R9 is settled as far as photos can: the arrows sit where turn signals would, and photo 3 shows both lit with the lamp tell-tales in the dome. R12's fourth gauge stays unknown. R13 is settled for the scales, which turn with the frame; the icons were not seen level in any photo.

**Housing in the wheel delete.** The dash is for the cockpit without a steering wheel. The real display is part of the wheel, so with the wheel gone nothing in the car holds it, and the game's own instruments are covered by the scrim. The dash therefore brings its own housing: the frame with its legs, the carbon recess and the top of the airbag's ring, cut level at the foot of the envelope and faded to black over the last 27 px, so nothing floats. The G-meter keeps its own arm beside the frame.

**Departures from the car, all on the approved board.**

1. The frame turns by a tenth of the steering angle and at most 4° (the car: the full wheel angle). A frame that turns freely fits only at 480 × 288 (4.2). The level part stays level, as on the car.
2. The turn-signal arrows are the shift arrows. They fill over the last 8 % before the shift point, stand solid at it, and their heads strobe on the limiter. The game sends no turn signals.
3. A lime chevron pair lights in the dome at the shift point, where the car shows its lamp tell-tales.
4. The rev cells fill from the band up to the gear on both sides. No photo shows the ring with the engine running.
5. The corner gauges show throttle, brake, lateral G and longitudinal G. The game sends no coolant, oil or fuel-pressure figures.
6. The wordmark's panel shows the driven car's own brand, and the crown carries the driver's name, left blank when the panel already shows it.
7. The speed follows the unit setting: mph on this PC, km/h on the car's photos. Power and boost follow it too.
8. The trip pair shows the distance since the drive began (left) and since the last standstill (right), in miles or kilometres.
9. The G-meter stands left of the frame, not on top of the dashboard, and is smaller against the screen than on the car. Its bar hangs along the felt force.
10. The still print is at 0.45 of full light, with the Face light setting for less (0.30, 0.195). On the car it is as bright as the digits.
11. Tight binnacles get a compact layout: the display's own face without the frame, the G-meter, the scales and the trip pair.

12. The frame leans round the middle of its own screen. On the car it turns round the wheel's axis, 627 px lower on this scale; from there 4° would push the screen 44 px sideways, off the level core. Lead · Design said yes on 2026-12-22: the digits must stand still.

**Gaps (not verified).** The pendulum's real spring and damping (the dash uses 0.5 s at a damping of 0.6, a guess). What the pair of three-digit numbers shows on the car. The fourth corner gauge. How the ring, POWER and BOOST move with the engine running. The bezel's metal.

## 12. Benchmarks and the reuse gate (2026-12-22)

These lines come late. The board was drawn on section 8's inventory, and the answers were only written down now.

**The five golden dashes** (`tests/golden/images/*_02_mid_cruise.png`, side by side at one scale):

| Dash | What it does well | What this dash takes from it |
|---|---|---|
| LiquidGlass | One large white gear in the middle of true black, everything else smaller and dimmer | The gear and the live figures are the only full white on the glass; print stays at 0.45 |
| PorscheAnalog | Black dials told apart by thin lit rims | Black metal needs a lit edge. TJX called this dash "amater hour" on 2026-12-01, so its even grey rims are the warning: a polished part must mirror something that can be named |
| BoschDdu | A screen in a rounded frame, one accent colour, and only for what is live | Violet cells for live values, lime for lines and scale ends. Its frame is a single grey outline; ours has an edge, a flank, a lip and a recess |
| Gt7HoodPro | Shift strip dark until the alert | The arrows stay dark until 92 % of the shift point |
| RetroCyber | A display deep in its housing, with its unlit segments just visible | The unlit cells stay faintly visible, so an empty scale still reads as a scale |

**Reuse gate**

- `KPR1`: yes, `assets/clusters/koenigsegg_gyro/prebuild/manifest.json` was read. None of its three items is used. `instrument_ring_540` is the brief's round ring, which the car does not have (1.3). `carbon_twill_12` has tows of 12 px and no map of their direction; the recess needs 8 px (section 11). `brushed_titanium` has no counterpart on the car.
- `KPR2`: yes. Shapes, gradients, glow and clip (`Painter`, `Shape`, `Paint`), MSDF text, `Spring`, `Smoothed`, `Hysteresis`, `Strobe` and `StrobeClock`, `Signals` for revs, shift and limiter, `Palette::family`, `LogoIndex`. No glass, fluid, particles, mesh or pools: the real display is a flat screen in a metal frame.
- `KPR3`: yes. `common/`: `HeroGear`, `VirtualLight`, `face_light`, `label::logo_zone`. Left out, with the reason: `ShiftLights` and `draw_pod` (a row of pods beside the display breaks the rev-limiter law), `TachArc` (this ring fills from both sides up to the gear), `TabularSpeed` (the car's figures have leading zeros and no ghost digits), `GBall` (the car has a pendulum), `Bezel` (a round rim), `housing.rs` (the frame is the display's own body, so there is no switch for it).
- `KPR4`: yes. The recipe builds on `hero::{Scene, Rig, Light, Part, geom, mat, texture}` and holds no bpy of its own. The shared chrome matcaps are not used: the metal is rendered by Blender, not shaded in the kit.
- `KPR5`: yes, each helper of the recipe is there because the library has no such part:
  - `Section`, `sweep`, `field` and `Rim`: cross-sections written as tilts. The frame's section changes from flank to crown round the corner and the G-meter's rim changes with the angle; `Part::lathe` and `Part::extrude` keep one section all the way.
  - `wall`, `window` and `softbox`: lights given by what a mirror sees of them, between two elevations. The library's lamps are given by power and one middle.
  - `tow_height` and the tow-direction map: the relief and the grain of the weave, on the texture's own phase.
  - No new optical effect in the kit, so `docs/specs/optics.md` is untouched.
- `KPR6` to `KPR9` are answered at the closing review. Already known for `KPR8`: the first carbon tile was damaged by our own seam pass and is made again (`HISTORY.md`, 2026-12-22).

## 10. Sources

**Maker and supplier**
- Koenigsegg, Jesko: https://www.koenigsegg.com/model/jesko-attack
- Koenigsegg, Jesko Attack specifications: https://www.koenigsegg.com/technical-specifications-jesko-attack
- Koenigsegg, CC850: https://www.koenigsegg.com/model/cc850
- Koenigsegg, Gemera: https://www.koenigsegg.com/model/gemera
- Qt press release, 16 Sep 2019, via Automotive World: https://www.automotiveworld.com/news/qt-brings-digital-cockpit-to-koenigsegg-hypercars/
- Qt, "Koenigsegg, built with Qt": https://www.qt.io/koenigsegg-built-with-qt

**Press**
- The Drive, R. Stumpf, 28 May 2019: https://www.thedrive.com/news/28249/300-mph-koenigsegg-jesko-hypercar-boasts-worlds-first-gyroscopic-gauge-cluster
- Top Gear, O. Marriage, Jesko interior, 29 Dec 2024: https://www.topgear.com/car-reviews/koenigsegg/jesko/interior
- Motor1 France, K. Bouguerra, 2 Jun 2019: https://fr.motor1.com/news/352202/video-tableau-bord-gyroscopique-jesko/
- Motor Authority, S. Edelstein, 21 Jul 2021 (walk-through article; no display content): https://www.motorauthority.com/news/1132971_christian-von-koenigsegg-provides-walkthrough-of-koenigsegg-jesko-hypercar

**Photos:** section 2 and `SOURCES.md` in the Drive folder.

**Repo:** `program/phases/07-cluster-factory/CATALOG.md` (brief, Flash and telemetry); `CLUSTER_PROMPT.md` (envelope); `docs/design/families/classic-analog.md`; `docs/TELEMETRY_USAGE_MATRIX.md`; `crates/fh6-core/src/telemetry.rs`; `crates/fh6-kit/src/cluster.rs`; `tests/golden/packets/`; `assets/car_brands/car_brands.json`; PREBUILD.md, `kits.rs` and the manifest on `origin/claude/project-thread-ib67x9`.
