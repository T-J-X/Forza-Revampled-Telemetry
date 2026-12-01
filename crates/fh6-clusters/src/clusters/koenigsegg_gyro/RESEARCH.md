# KoenigseggGyro: research note

Build #52, catalog row 11, category Hypercar, Target `recreation`, family Classic Analog, view cockpit only (a rebuild). Pre-researched 2026-11-28 by the thread 'Research the upcoming dashes ahead' before this dash's own thread started. The dash thread checks every point at step 1 and extends it. Facts, maths and ideas only: the layout is designed on the Penpot board after LIBRARY DONE.

**Labels.** **Cited** means the fact was read on the linked page on 2026-11-28. **Photo n** means it was seen in reference photo n of section 2, opened at full size in the PC browser on 2026-11-28; the screen is about 340 px wide in the sharpest frame (photo 2), so every Photo point names what step 1 must confirm. **Computed** means worked out with `python3`, inputs and numbers shown. **Our reading** is a conclusion or an idea for this dash, open to the direction check. Telemetry is written for the 88-field decoder (main 60c99c9).

**Which car.** The 2020 Koenigsegg Jesko is in the game (`car_brands.json`, ordinal 3315), and so are the 2024 Gemera (4081), 2016 Regera (2526), 2017 Agera RS (2910), 2011 Agera (1397), 2015 One:1 (2188) and 2008 CCGT (1007). The Jesko and the Jesko Absolut share the SmartCluster. **Target: the Jesko SmartCluster** (Our reading; the brief names it).

## 1. The real display

### 1.1 Feature inventory: the Jesko SmartCluster

| # | Feature | Label and source |
|---|---|---|
| R1 | **Where it sits.** A "racing-inspired and very compact 5.0 inch, 108 mm x 64.8 mm SmartCluster instrument screen", "mounted directly behind the steering wheel", it "turns as the steering wheel turns". In the photos it stands on a short post above the airbag hub, inside the rim's upper opening, landscape, its lower edge just behind the chrome hub ring. The Drive calls it the display "mounted at the top" of the wheel. | Cited: [Koenigsegg, Jesko](https://www.koenigsegg.com/model/jesko-attack); [The Drive](https://www.thedrive.com/news/28249/300-mph-koenigsegg-jesko-hypercar-boasts-worlds-first-gyroscopic-gauge-cluster). Photo 1, 3 |
| R2 | **What turns and what stays level.** "While the screen physically rotates with the steering wheel, the central zone, and the key information within it, always remains at level as the steering wheel turns." Qt: the UI "follows the steering wheel orientation in real-time and keeps its contents in alignment against the rotation". In photo 2 the frame is tilted about 30° while the rpm band and the speed are close to level. | Cited: [Qt press release via Automotive World, 2019](https://www.automotiveworld.com/news/qt-brings-digital-cockpit-to-koenigsegg-hypercars/); [Qt, built with Qt](https://www.qt.io/koenigsegg-built-with-qt). Photo 2 |
| R3 | **Sensor.** The Drive says "the cluster uses a gyroscope to rotate the important information inversely to the wheel's movement". Qt and Koenigsegg do not name the sensor (it could equally be the steering-angle sensor). | Cited: The Drive; **unconfirmed** which sensor |
| R4 | **Screen geometry.** 108 x 64.8 mm is exactly 5:3, diagonal 125.9 mm (4.96 in). A 5:3 panel of that size is commonly 800 x 480. | Computed: hypot(108, 64.8) = 125.95 mm; 108 / 64.8 = 1.667. The resolution is Our reading, **unconfirmed** |
| R5 | **Bezel.** A polished bright-metal frame with "Jesko" engraved in script on its top edge, on a polished post over a gloss carbon-twill hub cylinder. | Photo 1, 2. Steel or chrome-plated, **unconfirmed** |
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
| Ø540 carbon-and-titanium ring | A 5:3 rectangle in a polished bezel with an engraved "Jesko", over a carbon hub (R4, R5); the round thing that turns is the Alcantara rim with its 12 o'clock stripe (R16) | **Invention** in shape and material |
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
| 2 | Wheel turned about 30°, central zone near level; violet theme with km/h and rpm units; lime G-meter on the dash | https://www.thedrive.com/wp-content/uploads/images-by-url-td/content/2019/05/20190528-Jesko-Steering-Wheel.jpg?quality=85 | [The Drive, 2019](https://www.thedrive.com/news/28249/300-mph-koenigsegg-jesko-hypercar-boasts-worlds-first-gyroscopic-gauge-cluster) |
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
| Digital rpm on the band | `rpm` | verified | integer, last digit held with 60 rpm hysteresis |
| Segment ring | `rpm`, `idle_rpm`, `max_rpm`, `shift_rpm` | verified | segments lit = floor(n × rpm / max_rpm), `ribbon` spring |
| POWER (kW) arc | `power` | verified | power ÷ peak power seen this session (learned), unit `signals.power_unit` |
| BOOST (bar) arc | `boost` | verified | psi × 0.0689476 bar (12 psi = 0.83 bar, Computed); hidden for NA cars and EVs |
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
- **EVs and the Regera:** the Regera has a single-speed direct drive (its own cluster shows R N D, Photo 4); when gear stays 1 and `num_cylinders` is 0 (decoded), show **D**; hide BOOST.
- **Reverse:** R in `warning`. **Neutral:** N at 72% ink. **Gear above 10:** two digits, the numeral box sized for "10".
- **Units:** km/h or mph and kW or hp from `AppConfig`; the real screen prints "km/h" and "kW" (Photo 2), so print the user's unit in the same place.
- **Limiter bounce (about 50 rpm a frame):** 60 rpm hysteresis on the last digit and on the segment edge, so a 50 rpm bounce never flickers.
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
- `carbon_twill_12` (Blender swatch, 4096²): the gloss carbon of the hub post and lower rim (R5, R16).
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

## Step 1 completed ahead (orch-hypercar, 2026-12-01)

Done by the Hypercar orchestration ahead of the dash thread: no build, no Penpot, no GPU, nothing committed. The dash thread checks this section at its own step 1 and may skip what is listed as settled.

### Photos viewed

All copied from the Drive `references` folder to `D:\FH6\dashes\koenigsegg_gyro\references\`, opened with the Read tool, and the screen areas of photos 1, 2, 3 and 13 cropped and upscaled 2x to 5x for reading (crops are scratch only).

| File | What it shows | Use |
|---|---|---|
| `ref_01_01_jesko_smartcluster_closeup.jpg` | Wheel straight, grey theme, oblique from the left, glare on the right half | Left-side layout, grey look, bezel and post |
| `ref_02_02_jesko_wheel_turned.jpg` | Wheel turned about 35° clockwise, violet theme, strong perspective | **The only rotation evidence**: what turns and what stays level |
| `ref_03_03_jesko_wheel_front.jpg` | Whole wheel straight on, screen 225 px wide, lower edge hidden by the hub | **The proportion source**: symmetric layout, all four corner gauges, both arrows |
| `ref_04_04_regera_smartcluster_jpg.jpg` | Regera first-generation cluster | Sister display only; not the target |
| `ref_09`, `ref_10` | Jesko exterior, Zurich 2024 | Carbon context only |
| `ref_11_11_jesko_zurich_2024.jpg` | **A Regera**, not a Jesko (correction to section 2 row 11) | Carbon context only |
| `ref_12_qt_jesko_front_exterior.jpg` | New, from the Qt case-study page: the car's front, not the display | None |
| `ref_13_qt_jesko1.jpg` | New, from the Qt case-study page: press render of the wheel with the screen on, gear D, a "JESKO" script in the circle, grey-green theme | Third look; confirms the layout |

Not found: any photo with the engine running (rpm above 0). Top Gear's gallery returns HTTP 403. The Motor1 video could not be played here. Every lit-state behaviour below is therefore Our reading.

### Answers to the open questions

**The screen's layout (R6, R8, R12; Cited: photo 3, checked on photos 1, 2, 13).** It is three layers, not one ring:
1. **Level core.** Inside a thin lime circle: the gear at 12 in a dark square notch, two lime headlamp tell-tales under it (dipped and main beam; the render shows a "JESKO" script there instead), a lighter horizontal band across the centre with the 4-digit rpm and a small "rpm", a lime arrow at each end of the band, then under the band the underlined Koenigsegg wordmark, the "000 000" pair and the 3-digit speed with "km/h" under it.
2. **Inner segment ring** just inside the lime circle: thick rectangular segments over the top from 9 to 3 o'clock, broken at 12 by the gear notch; below the band two fans in two rows, POWER (kW) lower left and BOOST (bar) lower right, with curved labels inside them.
3. **Four corner gauges outside the lime circle**, two per side, each an arc of about 8 segments with a numeral at each end and an icon in a thin lime circle in the screen corner: coolant 40 to 120 (top left), oil pressure 0 to 6 (bottom left), fuel E to F (top right), and a second 0 to 6 bar gauge (bottom right).

So the pre-research's "two rows deep on the left" was two different gauges (corner arc plus inner ring), and the "edge scales" are arcs concentric with the circle, not straight bars along the screen edge. Segment counts are about 20 over the top and about 8 per corner arc, ±2 (Our reading at this resolution).

**Two lozenge pointers (new; Cited: photos 1, 2, 3).** At the frame's 9 and 3 o'clock a violet-grey lozenge sits on the lime circle with a double lime rule running out to the screen edge. With the wheel straight they line up with the ends of the rpm band (photo 3). With the wheel turned they leave the band and point along the tilted frame (photo 2). They are the frame's own horizontal axis, so the angle between them and the level band shows how far the wheel is turned. This is the real display's own "gyro" read and should be its signature.

**What turns and what stays level (R13; Cited: photo 2 against photo 3).** Level: the gear, tell-tales, band with arrows and digits, wordmark, number pair, speed and the inner segment ring. Turning with the frame: the bezel, the two lozenge pointers with their rules, the four corner arcs with their numerals, and the corner icons' positions. Whether the icon glyphs counter-rotate (The Drive's claim) cannot be read through photo 2's perspective; Our reading: they turn with the frame, which matches Qt's "central zone" wording and keeps one rule (inside the lime circle is level, outside turns).

**What the inner ring shows (R8).** No running photo. Our reading: the top arc is the rev bar (it is the only unassigned scale, sits where a rev arc would, and the gear sits in its 12 o'clock notch). Lit state: the coolant arc's current value is a single white segment at 40 (photos 1, 2, 3), so lit segments are white or near white and unlit ones carry the theme tint. The rev bar would fill clockwise from 9 o'clock.

**Fourth corner gauge (R12).** Its icon has "bar" under it and looks like a fuel pump in photos 2 and 3. Our reading: fuel pressure 0 to 6 bar. Unconfirmed.

**Arrows (R9).** Lit lime in photos 2, 3 and 13, absent in photo 1. Our reading: turn indicators; both lit on a parked show car means hazards.

**Scale numerals (new; Cited: photo 3).** The high end of every corner scale is lime (120, F, 6, 6), the low end white (40, E, 0, 0).

**Colour (R14; Our reading from photo pixels, compressed JPEGs, ±10% each channel).** Three looks exist: grey (photos 1, 3), violet (photo 2) and grey-green (render 13). Violet: ground `#0B0A1E`, unlit segment `#5B45B8`, band `#7A68D0`. Grey: ground `#14191C`, unlit segment `#59606B`, band `#5E6470`. All: lime `#B8E840`, digits `#F2EEF8`, lit segment `#F4ECF2`. Themes are confirmed as at least three looks; whether the driver picks them is still unconfirmed.

**Typography (R15; Our reading).** The digits are heavy, wide and rounded-square (zeros are rounded rectangles), closer to Russo One than to Michroma, which is too light for them. Labels (POWER, BOOST, units) are small spaced caps in a wide face: Michroma fits. The gear "N" is a heavy wide sans. All three faces are in `assets/fonts/`.

**Bezel (R5; Cited: photos 1, 2, 3).** Polished chrome, sides about 6% of the screen width, the top band about 9% and carrying the engraved model script, top corner radius about 5% of the width. It stands on a polished post over a gloss carbon-twill hub. Steel or plated: still unconfirmed.

**Shape of the turning part (section 9 Q1; Computed with PowerShell, height = w·|sin θ| + 0.6·w·|cos θ| ≤ 560).** The largest 5:3 outer frame that can turn freely is 480 × 288. With the real mapping (±522°) the frame passes 59° at steer 14 of 127, so any clamp worth having is above 59°, and a larger frame does not fit. Larger frames fit only to a limit: 549 × 330 to ±30°, 668 × 401 to ±15°. At 0.317 mm per px on the 55" C1, 480 px is 152 mm, about 1.2 times the real 125 mm bezel, so the free-turning size is close to life size. The real proportions give the gear about 14% of the screen height (about 35 px cap inside a 480 × 288 frame), speed about 11% and rpm about 9%. That is far below the family's gear cap 150 and speed cap 100. This conflict is real and is the board's first decision (see "What is still open").

**Rotation range (Q2).** The real mapping is settled as fact (2.9 turns lock to lock, section 4.1). Which mapping ships is a board and TJX decision.

**Horizon, pitch ladder, W symbol, 13 chevron pods (Q3, Q4).** None are on the car (all photos). Confirmed as inventions; drop them for a recreation.

**Family fit (Q5).** The real display is a digital screen. The Classic Analog bridge is material, not layout: the polished bezel and carbon post under the one moving light, and the pendulum G-meter as an optional satellite (R17). The screen's content should be copied as it is.

**Fonts (Q7)** and **colour (Q8)**: answered above. Palette mapping (Our reading): unlit segments and band `secondary`-tinted ground; lime `accent`; lit segments and digits ink; the family `primary` orange only on the optional G-meter.

**Corrections to the pre-research.** Row 11 of section 2 is a Regera. R6's "two rows deep on the left" and R12's "bar scale along the screen edge" are corrected above. R13 is settled. The pre-research did not record the lozenge pointers, the lime/white numeral ends, the third look, or that the wordmark sits on its own lighter pill in photo 3.

### 5-golden benchmark inspection

- `LiquidGlass_02_mid_cruise.png`: take the true-black separation and the clean digit hierarchy; avoid any glass lens or blue ribbon, which the Jesko screen does not have.
- `PorscheAnalog_02_mid_cruise.png`: take the Blender-rendered polished bezel depth for the 5:3 frame; avoid five round dials, which belong to the analogue siblings.
- `BoschDdu_02_mid_cruise.png`: take the strict grid and segment discipline for the corner arcs; avoid its LED caps and race tiles.
- `RetroCyber_02_mid_cruise.png`: take segment-bar rhythm (lit vs unlit cells with the unlit still visible); avoid ghost 8s, scanlines and VFD green-cyan.
- `Gt7HoodPro_hood_02_mid_cruise.png`: take the dark-until-alert strip logic for the arrows; avoid the frameless wide layout, since this dash is one small framed object.

### Reuse gate (kit-and-prebuild-reuse-gate, yes/no)

| Item | Reuse? | Note |
|---|---|---|
| `fh6-kit` `Painter::save` / `rotate_about` / `restore` | yes | Turns the frame layer; the level core is drawn without the rotation |
| `fh6-kit` `Painter::clip` | no for the turned frame | It clips to the axis-aligned bounds of a turned rectangle, not the rectangle; lay the frame layer out so nothing needs clipping, or ask for a kit change |
| `fh6-kit` `Shape::arc`, `ring`, `round_rect` | yes | Segments, lime circle, band pill, bezel |
| `fh6-kit` text (MSDF), `logo` | yes | Digits, labels; the logo zone replaces the Koenigsegg wordmark |
| `fh6-kit` anim springs | yes | Frame angle spring and the rev fill |
| `fh6-kit` `optics` | no | The real cover glass is a flat glossy TFT, not a lens |
| `common/label.rs` `logo_zone`, `micro_label` | yes | Wordmark position (Brand/Name), POWER, BOOST, units |
| `common/ribbon.rs`, `tach.rs` | no | A segmented ring, not a continuous ribbon or needle |
| `common/seg7.rs` | no | The real digits are a font, not 7-segment |
| `common/gball.rs` (`felt_force`) | yes, if the G-meter satellite is kept | The pendulum angle comes from it with section 4.3 |
| `common/bezel.rs` (`lit_rim`, `chamfer_level`) | yes | Polished bezel lit by the one light |
| `common/shift.rs` | no | No shift pods on the car; the arrows are the strip |
| `common/hero_gear.rs`, `needle_dial.rs`, `glass_plate.rs` | no | Not on the real screen |
| `housing.rs`, `review.rs` | yes | Standard OSD switch and review sequence |
| Prebuild `carbon_twill_12` | yes | The post and hub under the screen |
| Prebuild `brushed_titanium` | no | Nothing on the real wheel is brushed; keep only for a G-meter case |
| Prebuild `instrument_ring_540` | no | The real turning part is a 5:3 rectangle |
| `chrome_matcap`, `chrome_fresnel` (kinetic_liquid_metal) | yes | Polished bezel and post |
| `alcantara` (mclaren_slim_display) | optional | Only if the board draws a rim hint at 12 o'clock |
| `hero/mat.rs` `polished`, `carbon`, `enamel` | yes | Bezel render, hub, G-meter face |
| `assets/logos/koenigsegg_dial.png` | yes | Through the logo zone only |
| Fonts Russo One, Michroma | yes | Already in `assets/fonts/` |

LIBRARY GAP lines: the **lacquered G-meter face** stays a gap only if the satellite is kept; `hero/mat.rs` `enamel` can make it, so it is a recipe, not new library work. The **glossy cover-glass reflection map** is confirmed (the screens in photos 1 and 2 carry a sharp window reflection). The **engraved-line strip** is confirmed (the script on the top band is engraved, photo 3). New gap: a **polished 5:3 bezel sprite** with post, three light keys, to replace `instrument_ring_540`.

### What the build thread can skip

- Fetching and viewing the reference photos (done; all in the D: folder, logged in `FETCHED.md`).
- Working out the screen's layout, which parts turn, the scale ranges, the numeral colours and the three looks (above).
- The envelope fit maths for a turning 5:3 frame (above).
- The 5-golden inspection and the reuse gate (above), unless main changes the kit or `common/` first.

### What is still open

- **Size against legibility.** The real proportions in a free-turning 480 × 288 frame give a gear of about 35 px cap. The board must pick: real size with real rotation; a larger frame with a clamp (an invention); or a larger frame whose corners may leave the envelope. TJX's "nothing like the real life version" argues for the real layout; the glance rules argue for size.
- **Lit behaviour.** How the rev ring, POWER and BOOST fill with the engine running. No photo or video has been seen. The Motor1 video from 5 min 36 s should be watched at the PC.
- **Icon glyph rotation** in the corners (The Drive says level; photo 2 cannot tell).
- **Fourth gauge** quantity (fuel pressure is Our reading).
- **What the "000 000" pair shows** (trip and odometer is Our reading).
- **Telemetry stand-ins** for coolant, oil pressure and fuel pressure (section 5 lists options; the board picks).
