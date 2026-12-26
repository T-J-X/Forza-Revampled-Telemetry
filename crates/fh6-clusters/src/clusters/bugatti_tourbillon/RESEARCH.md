# BugattiTourbillon: research note

Build #25, catalog row 9, category Hypercar, Target `recreation`, family Classic Analog, view cockpit only. Pre-researched 2026-11-28 by the thread 'Research the upcoming dashes ahead' before this dash's own thread started. The dash thread checks every point at step 1 and extends it. Facts, maths and ideas only: the layout is designed on the Penpot board after LIBRARY DONE.

**Labels.** **Cited** means the fact was read on the named page on 2026-11-28 (the link is given). **Computed** means it was worked out from cited inputs with `python3`, and the inputs and numbers are shown. **Our reading** is a conclusion or idea drawn for this dash, open to the direction check. "Unconfirmed" marks a point that no page opened today settles; it says what step 1 must check. The leads file `hypercar-clusters.json` was written from memory and was used only as a list of things to look up.

**No photo was viewed.** No tool in this session can open image bytes, so every statement about how the cluster looks comes from text written by people who saw it. Step 1 must look at the reference photos (section 2) and the Bugatti video before the board, especially for the open questions in section 9.

## 1. The real display

### 1.1 What the sources agree on

| # | Feature | Label and source |
|---|---|---|
| R1 | **Three round instruments**: a large centre dial with a smaller satellite on each side. Concepto's project manager, quoted by Faulhaber: "a large circular display in the center with two smaller satellite displays to the left and right", likened to a wristwatch with several complications. | Cited: [Faulhaber story via TimesTech](https://timestech.in/precise-information-in-the-cockpit-with-faulhaber-stepper-motors/); also [Motor1 724009](https://www.motor1.com/news/724009/bugatti-tourbillon-instrument-cluster-details/), [Time+Tide](https://timeandtidewatches.com/bugatti-tourbillon-instrument-cluster/) |
| R2 | **Centre dial = speed and rpm on concentric hands.** "The center dial includes both the speedometer on the outer rim and the tachometer inside of it" (Jalopnik). A second, also central, hand serves as the tachometer, and "the speedometer reaches a baffling 550km/h" (Oracle of Time). | Cited: [Jalopnik](https://www.jalopnik.com/i-must-twist-the-bugatti-tourbillons-fixed-hub-steering-1851551706/); [Oracle of Time](https://oracleoftime.com/conceptog-haute-horology-bugatti-tourbillon-hyper-car/) |
| R3 | **A small digital window in the centre dial**: "a small digital display at the bottom for the speed and gear selection" (Motor1); "a small rectangular concession to digitality in the speedo-cum-rpm display" (Oracle). | Cited: Motor1 724009; Oracle of Time. Position conflicts, see 1.2 |
| R4 | **Right satellite = power**, shown separately for the V16 and the electric motors ("horsepower outputs produced [by] the V16 engine and electric motors respectively", SJX); "an evocative engine power distribution readout on the right, including the hybrid powertrain data" (Oracle). Time+Tide adds battery status here. | Cited: [SJX](https://watchesbysjx.com/2024/06/bugatti-tourbillon-hybrid-hypercar.html); Oracle; Time+Tide |
| R5 | **Left satellite = temperature, fuel and battery**, three display elements carried by four hands. | Cited: Motor1 724009 (temperature, fuel, battery); Faulhaber story ("four motors are housed in the left satellite with its three display elements"); Time+Tide ("three sub-dials, also like a chronograph") |
| R6 | **Eight hands, eight stepper motors**, one motor per hand: FAULHABER AM0820 and AM1020 (8 and 10 mm). The four left-satellite motors drive their hands through a worm gear only; the other four drive "a more complex transmission that is visible through sapphire glass". The control holds a stable position when the value does not change. Rated −30 to +120 °C. | Cited: Faulhaber story. **Computed:** 4 left + 4 others; the 4 others are most likely speed and rpm (centre) and the two power hands (right). Our reading, unconfirmed |
| R7 | **The visible gear trains are the hands' real drive.** "The twin dials are driven by an intricate assembly of gears and racks that are visible in a computer-generated publicity video"; "The racks and pinions are reminiscent of strikework in a striking watch." | Cited: SJX (and its dismantled-gauge photo, section 2 #3) |
| R8 | **Skeletonised titanium, sapphire and ruby.** "A skeletonized work of art crafted from titanium, sapphire and ruby"; functional rubies are bearing jewels, "not an aesthetic detail"; "Sapphire crystal, skeletonized structures and hand-finished needles". Open-worked bridges, large jewels, bevelling (anglage) on the bridges. | Cited: [Bugatti, horology release 2025](https://newsroom.bugatti.com/press-releases/bugatti-an-enduring-and-remarable-tale-in-the-world-of-horology); [Bugatti, haute horlogerie release 2026](https://newsroom.bugatti.com/press-releases/haute-horlogerie-to-the-bugatti-tourbillon); SJX; Oracle |
| R9 | **Numerals**: on the inner aluminium disc they are laser-cut and filled with translucent ceramic, so light can pass through them. Car and Driver: "Milled sapphire crystal glass covers raised numbers and physical needles." | Cited: Oracle of Time (seen at Concepto); [Car and Driver via Yahoo](https://autos.yahoo.com/bugatti-tourbillons-gauge-cluster-unlike-201900837.html) |
| R10 | **Case**: "milled aluminum casing, elegantly skeletonized composition and crystal-housed display" (Bugatti); "set within a sculpted aluminium frame", "a polished aluminium frame" (Oracle). | Cited: [Bugatti interior release 2025](https://newsroom.bugatti.com/press-releases/bugatti-tourbillon-interior); Oracle |
| R11 | **Lighting**: "numerous LEDs are integrated in the cluster" so it is always readable; it sits in direct sun with a single ventilation opening. LEDs and PCBs had to be built into a watchmaking assembly. | Cited: Faulhaber story; Bugatti 2026 release |
| R12 | **Finishes offered**: Clous de Paris, radial guilloché, tapestry (tapisserie), engine-turned patterns that refer to Bugatti's history, aventurine, mother-of-pearl on request, stone dials, diamond-set parts considered. Chosen from physical samples. | Cited: Bugatti 2026 release; [Motor1 787157](https://www.motor1.com/news/787157/bugatti-tourbillon-interior/); Oracle |
| R13 | **Fixed hub**: the cluster stays fixed while the rim turns round it; the rim's spokes are at 12 and 6, each a pair of aluminium bars reaching round behind the cluster to the back of the hub; button clusters at 9 and 3, flat bottom. | Cited: [Bugatti launch release 2024](https://newsroom.bugatti.com/press-releases/the-bugatti-tourbillon-an-automotive-icon-pour-leternite); Jalopnik |
| R14 | **Mass and precision**: more than 600 parts, largest tolerance 50 µm, smallest 5 µm, 700 g. | Cited: Bugatti launch release 2024; repeated by Jalopnik, Motor1 and MotorBox |
| R15 | **Engine facts the scales need**: 8.3-litre naturally aspirated V16, 9,000 rpm redline, eight-speed dual-clutch gearbox, 1,000 hp engine plus 800 hp from three electric motors; the V16 drives the rear wheels only, the front motors the front. | Cited: Bugatti launch release; [Top Gear first ride](https://www.topgear.com/car-reviews/bugatti/tourbillon-passenger/first-drive) (rear-only V16, EV and combustion-only modes) |

### 1.2 Where the sources disagree (step 1 settles from the photos and the video)
- **Part count and mass.** 600+ (Bugatti 2024 and 2025, Faulhaber); 650+ (Bugatti 2026, Motor1 2026, The Drive 2026); "some 2,000 mechanical components" and 600 g (Top Gear, 2026, quoting the passenger ride). Use "more than 600" with Bugatti's 2024 figures in any copy. **The task brief's "0.5 to 50 micron" is wrong: Bugatti gives 5 to 50 µm** (largest 50, smallest 5).
- **What the centre dial's second hand shows.** Jalopnik, SJX and Oracle say tachometer. Time+Tide says a short "hour hand" points to the current gear and flies back like a flyback chronograph on each shift. **Our reading:** Time+Tide most likely saw the rpm hand drop on an upshift (SJX: "the tachometer needle bounces up or down almost like a retrograde hand"). Unconfirmed: look for a gear scale on the centre dial.
- **Where the digital window is.** Motor1: at the bottom, speed and gear. Time+Tide: at 3 o'clock, speed. Unconfirmed.
- **Right dial contents.** Power for V16 and electric (SJX, Oracle) or power plus battery (Time+Tide). The two right hands are the visible rack-driven pair (R6, R7).
- **No source mentions a tourbillon cage, shift lights, a red zone colour or the face and hand colours.** The car is named after the complication, but nothing read today puts a rotating cage in the cluster. The brief's Ø210 cage is our idea, not the car's (see 9).

### 1.3 Better real target
The brief draws one Ø520 dial with no satellites and "no centre hand". For a `recreation` the real display leads (CATALOG "Order of authority"; CLUSTER_PROMPT step 1), and the real thing is three dials with eight real hands. **Our reading:** rebuild the three-dial architecture (centre speed and rpm with the digital window, right power pair, left three-element satellite) and keep the brief's good ideas (jewel strip, G-driven light on anglage, movement that is still at idle) as how those dials are dressed and lit. This is the main question for the board (9, item 1).

## 2. Reference photos

Image content is taken from captions and alt text; none was viewed. All are Bugatti press images unless noted.

| # | What it shows (per caption) | Direct image URL | Source page |
|---|---|---|---|
| 1 | Cluster close-up | https://watchesbysjx.com/wp-content/uploads/2024/06/bugatti-tourbillon-cluster-closeup.jpg | SJX |
| 2 | Fixed-hub wheel with the cluster above the hub | https://watchesbysjx.com/wp-content/uploads/2024/06/bugatti-tourbillon-cluster-closeup-1.jpg | SJX |
| 3 | A gauge dismantled: racks and pinions like strikework | https://watchesbysjx.com/wp-content/uploads/2024/06/bugatti-tourbillon-gauge-dismantled.jpg | SJX |
| 4 | Cluster dismantled, second view | https://watchesbysjx.com/wp-content/uploads/2024/06/bugatti-tourbillon-cluster-dismantled-2.jpg | SJX |
| 5 | Cabin and steering column | https://watchesbysjx.com/wp-content/uploads/2024/06/bugatti-tourbillon-cabin-steering-column.jpg | SJX |
| 6 | Back of the steering column (spokes behind the cluster) | https://watchesbysjx.com/wp-content/uploads/2024/06/bugatti-tourbillon-back-steering-column.jpg | SJX |
| 7 | The instruments | https://timeandtidewatches.com/wp-content/uploads/2024/06/bugatti-tourbillon-instruments.jpg | Time+Tide |
| 8 | Cockpit interior | https://timeandtidewatches.com/wp-content/uploads/2024/06/bugatti-tourbillon-interior.jpg | Time+Tide |
| 9 | Cluster, documentary episode still (2026) | https://bugatti-newsroom.imgix.net/698d8c77fcc6f41e3fecef85/02%202602%20BUGATTI-Tourbillon-BTS-Ep-13.jpg | Bugatti 2026 release |
| 10 | Cluster being hand-assembled at Concepto | https://bugatti-newsroom.imgix.net/698d8c99f169951a5573c5a4/03%202602%20BUGATTI-Tourbillon-BTS-Ep-13.jpg | Bugatti 2026 release |
| 11 | "The instrument cluster had to be a mechanical work of art" | https://bugatti-newsroom.imgix.net/698d8cf7fcc6f41e3fecef89/07%202602%20BUGATTI-Tourbillon-BTS-Ep-13.jpg | Bugatti 2026 release |
| 12 | Concepto workshop and parts (gallery) | https://oracleoftime.com/wp-content/uploads/2025/10/Concepto-Bugatti-1.jpg | Oracle of Time |
| 13 | Concepto gallery | https://oracleoftime.com/wp-content/uploads/2025/10/Concepto-Bugatti-5.jpg | Oracle of Time |
| 14 | Concepto gallery | https://oracleoftime.com/wp-content/uploads/2025/10/Concepto-Bugatti-6.jpg | Oracle of Time |
| 15 | Concepto gallery | https://oracleoftime.com/wp-content/uploads/2025/10/Concepto-Bugatti-9.jpg | Oracle of Time |

Videos: Bugatti's 'A New Era' episode on the cluster (February 2026, The Drive names it "Analogue Fascination"), on the Bugatti YouTube channel (https://www.youtube.com/user/bugattisocial); and the 2024 computer-generated launch video of the gear trains that SJX describes. Step 1 finds both and takes frame grabs of the hands moving.

Drive `references` folder: https://drive.google.com/drive/folders/1VYgiiOSChCkI7oYRlXsvDS8oL5nUUBnJ (holds `SOURCES.md`; the PC fetches the images listed there).

## 3. How the real thing behaves

| State | What the sources say | Label |
|---|---|---|
| Start-up | The engine starts with a pull lever, "a pull to start and a push to cease". The stepper motors "must start up without delay" on a freezing day. No source describes a needle sweep or a light-up sequence. | Cited (launch release; Top Gear; Faulhaber). Sweep unconfirmed: check the video |
| Idle | Each hand is held by its stepper control "or holds a stable position if the value remains unchanged". Because the gears are the hands' drive (R7), the movement is still when the values are still. | Cited (Faulhaber, SJX); "movement still at idle" is Our reading |
| Cruise | The two speed and rpm hands turn slowly over their scales; nothing animates on its own. The digital window shows speed (and gear, per Motor1). | Our reading from R2, R3, R6 |
| Pull to the limiter | The rpm hand climbs to the 9,000 rpm redline. The power hands climb together, V16 and electric shown apart. No shift lights are mentioned. | Cited redline (launch release); rest Our reading; shift lights unconfirmed |
| Gear change | The DCT shifts and "the tachometer needle bounces up or down almost like a retrograde hand". Time+Tide calls it a flyback. The instrument "responds instantly". | Cited (SJX; Time+Tide) |
| Braking | Speed hand falls; nothing else is reported. | Our reading |
| Drift, lateral G | The car is set up to drift in combustion-only mode (rear drive). No G display is reported. | Cited (Top Gear); display Our reading |
| Reverse, neutral | Reverse shows the camera on the raised centre screen in 2 s. The cluster's R and N indication is not reported. | Cited (launch release); cluster unconfirmed |
| EV mode | The V16 can be switched off and the car runs on electric. **Our reading:** the rpm hand then rests and only the electric power hand moves; unconfirmed. | Cited (Top Gear) for the mode |
| Shut-down | Push the lever in. Hand return not reported. | Cited lever; rest unconfirmed |

Motion notes for the dash (Our reading): the real hands are geared steppers, so they move fast and stop dead without overshoot. That matches the family `needle` spring (T 0.07, ζ 0.75) only loosely: give the hands a slightly stiffer, near-critical spring, and make every visible gear and rack turn by the exact ratio of its hand (section 4), so the movement and the reading can never disagree.

## 4. The maths

No row in "Real geometry and maths". The modelled figures are the gear kinematics, the brief's road-driven cage, and the wheel radius.

- **Gear chain** (textbook kinematics): a wheel train turns at ω_out = ω_in · Π(z_driver ÷ z_driven); a rack moves x = r_pinion · θ. Tests assert that each drawn wheel's angle is the hand angle times its ratio, and that meshing wheels turn opposite ways.
- **Stepper resolution.** The AM0820 has an 18° step angle ([RS listing](https://uk.rs-online.com/web/p/stepper-motors/9211347)), so 20 full steps per motor turn. **Computed:** a 270° speed scale to 550 km/h is 0.49° per km/h; the real cluster gears the motor down to reach that. The dash draws continuous angles and needs no step quantisation.
- **Wheel radius** from the launch release tyres: **Computed** front 285/35 R20 r = 0.3538 m, rear 345/30 R21 r = 0.3702 m.
- **The brief's cage at wheel rps ÷ 16, Computed** with r = 0.370 m:

| Speed | Wheel ω | Cage | Per frame at 60 fps |
|---|---|---|---|
| 10 km/h | 7.5 rad/s | 0.075 rps (27°/s) | 0.45° |
| 100 km/h | 75.0 rad/s | 0.746 rps (269°/s) | 4.5° |
| 200 km/h | 150 rad/s | 1.49 rps | 9.0° |
| 445 km/h | 334 rad/s | 3.32 rps (1,196°/s) | 19.9° |

- **Aliasing limit, Computed:** a part with z identical teeth or arms looks like it turns backwards above (360 ÷ z ÷ 2)° per frame. At 60 fps: 12 teeth 2.5 rps, 30 teeth 1.0 rps, 60 teeth 0.5 rps; a three-arm cage 10 rps. So the cage itself never aliases, but any toothed wheel geared up from it, or a fine-toothed pinion behind a fast hand, will. Tests assert that no drawn wheel exceeds its own limit (fade the teeth to a blur ring above it).
- **Tourbillon facts for the idea:** patented by Breguet on 26 June 1801; the carriage "is released and locked with each vibration of the balance", so a real cage advances in small beats; carriages commonly turn once per minute; the flying (one-side supported) tourbillon dates from 1920. Cited: [Wikipedia, Tourbillon](https://en.wikipedia.org/wiki/Tourbillon).
- **Wheel-speed units.** Unconfirmed whether `wheel_rotation_speed_*` is rad/s. Check: at near-zero slip ratio, r_eff = speed ÷ ω should land near 0.3 to 0.4 m; if it lands near 0.05 m the field is in rps. Learn r_eff live with that test.

## 5. Telemetry mapping

Signal keys are the Inputs table of `docs/TELEMETRY_USAGE_MATRIX.md`. "Verified" = long-verified against the golden packets; "Decoded" = decoded, offset confirmed at check C.

| Visual part | Input | Status | Transform |
|---|---|---|---|
| Centre outer hand (speed) | `speed` | Verified | km/h or mph; scale end per car (round up the car's top speed seen, or a fixed 0 to 400/250), angle linear |
| Centre inner hand (rpm) | `rpm`, `idle_rpm`, `max_rpm` | Verified | linear over 0 to the next whole thousand above max rpm; shift rpm from the car profile, fallback limiter × 0.97 |
| Digital window | `speed`, `gear` | Verified | tabular digits; R, N, 1 to 10+ |
| Right pair, hand A | `power` | Verified | kW or hp, scale from the peak seen per car |
| Right pair, hand B | `torque` | Decoded | fallback torque = power × 60 ÷ (2π rpm) |
| Left element 1 | `fuel` | Decoded | 0 to 1 power-reserve hand |
| Left element 2 (two hands) | `tyre_temp` | Decoded | front and rear axle means (or hottest and coolest of four) |
| Left element 3 | `boost` (turbo cars) or `g_lat` | Verified | boost hand; otherwise a lateral-G hand |
| Gear trains and racks | the hands above | derived | angle = hand angle × ratio (section 4) |
| Brief's cage | `wheel_speed`, `drivetrain` | Decoded | driven wheels' mean (FWD front, RWD rear, AWD all) ÷ 16; fallback from `speed` ÷ r_eff |
| Wheelspin cue | `wheel_speed` vs `speed`, or `tyre_slip_ratio` | Decoded | driven wheel ω·r_eff − speed |
| Light on the anglage, parallax | `g_lat`, `g_long` | Verified | light azimuth, ±2 to 4 px |
| Jewel strip | `rpm` + thresholds | Verified | outside-in or left-right fill; limiter strobe |
| Gear-change beat | `gear` edge, `clutch` | Verified / Decoded | edge on gear; clutch confirms |

**What the game cannot send, and its replacement** (one recommended in each):
1. **Electric power and the V16/electric split** (right dial). **Bold idea (recommended): a torque and power pair**, two hands on the right racked together like the real twin rack, so their gap shows where in the band the engine is. Second: power against its per-car peak hold, a lagging accent hairline.
2. **Battery charge** (left). **Recommended: a fuel power-reserve hand**, the watch complication that it most resembles (fuel is decoded). Second: for EVs (no fuel use), distance travelled this session as a 'going train' counter.
3. **Engine temperatures** (left). **Recommended: tyre temperatures on two small hands, front and rear**, the only real temperatures in the packet. Second: brake-heat MODEL from brake × speed, labelled MODEL.
4. **The deployable screen, camera, phone and media.** Not part of the cluster; dropped, nothing to replace.
5. **Warning lamps and messages.** Dropped. **Idea:** the jewel strip's two end jewels glow steady warning on a stale stream only (the app hides the dash anyway, so mostly unused).

## 6. Edge cases
- **Max rpm 0 or tiny:** hold the rpm hand at rest, scale 0 to 8 and no strip until max rpm > 1,500. **Idle near max:** clamp the shift rpm to at least idle + 10% of the range.
- **12,000+ rpm engines:** scale numerals in thousands up to 13 or more; the inner tach ring must fit two-digit numerals. **Diesels (≈4,500):** scale 0 to 5, half-thousand ticks.
- **EVs:** no idle, odd rpm and a single gear. Follow the real car's EV mode: the rpm hand may track motor rpm on its own scale; the cage still turns with the wheels; fuel becomes the distance counter.
- **Reverse:** R in the window in `warning`; cage turns backwards (wheel speed is signed or speed sign from `velocity`). **Neutral:** N at 72% ink, cage freewheels with the wheels. **Gear above 10:** two digits in the window.
- **Units:** mph scale end 250 or per car; hp and kW per user setting on the power dial.
- **Limiter bounce of ≈50 rpm a frame:** hand on its spring, strip thresholds with 150 rpm hysteresis, window digits do not show rpm.
- **Crashes, huge G:** clamp light azimuth swing and parallax; hands keep spring limits. **Airborne:** driven wheels overspeed, so the cage races ahead of the ground index (that is the brief's wheelspin cue working, not a bug); cap its drawn rate by section 4.
- **Stale or paused stream:** the app hides the dash. **Palette extremes and random palettes:** jewels and lume take the accent; never ruby red as structure.
- **Font swap:** gear and speed digits follow the user's font; raised numerals on the dials too, kept on MSDF.
- **Reduced-flash mode:** strip breathes at 2 Hz. **Colour-vision:** strip fill length, the hand position and the window digits carry every cue; colour never alone.
- **Cockpit only:** no hood variant is listed.

## 7. Signature moments

**Limiter (only the shift strip strobes, 10 Hz at 50% duty, 2 Hz breath in gentle mode).**
- A (recommended): the brief's 11 jewels set in the top bridge strobe; the rpm hand's lume tip burns steady `shift` past the redline. The real car shows no shift lights, so the strip is the one house addition, dressed as jewel bearings because the real cluster's rubies are functional bearings (R8).
- B: the strip as a row of jewels along the rim between the 12 o'clock spoke pair positions (R13), echoing the wheel's 12 o'clock mark.

**Gear change.**
- A (recommended): **the retrograde drop**, as the real tach does (SJX). On an upshift the rpm hand flies back on the fast spring, and every gear in its train visibly spins the other way at its ratio, then the window numeral changes. On a downshift it jumps up. The movement and the reading are one mechanism.
- B: the brief's escapement beat: the cage holds 50 ms, then jumps 30° as the numeral rises, grounded in the real carriage locking and releasing with each beat (section 4).
- C: the digital window rolls its gear digit like a date disc. Keep for the window only, to stay apart from `PaganiHorologerie`'s grande-date jump.

## 8. What it needs from the 4K library

Kit `bugatti_tourbillon` (PR #18 branch, `tools/asset-forge/src/prebuild/kits.rs`, `assets/clusters/bugatti_tourbillon/prebuild/manifest.json`):
- Swatch `brushed_steel_linear` (Blender, 4096² seamless, with normal and rough/metal/height): the bridges' base, 20% luminance at most.
- Sprite `jewel_lens_30` (Blender, 42 px at 1:1, three G-swing keys): the strip jewels and the jewel bearings, tinted at run time.
- Deferred by the kit to the thread: Côtes de Genève stripes; the Ø210 cage glTF.

Shared parts it can reuse: `clous_de_paris_p12` and `rose_guilloche_p24` swatches and `polished_steel_matcap` (PaganiHorologerie kit) for the Clous de Paris and radial guilloché finishes (R12) and the hands; `brushed_titanium` (KoenigseggGyro) for titanium bridges (R8); `spun_titanium` (LfaV10Nurburgring) and `spun_titanium_arc_rail` (RattrapanteSector) for the chapter rings; `dial_ring_480` (T50Floodlit) as a bezel study.

LIBRARY GAP: Côtes de Genève stripe normal and height tile, 4096² seamless, for the bridges; needs a guilloché 'stripes' mode in the hero library (Blender, asset-forge).
LIBRARY GAP: tapisserie (tapestry) guilloché tile, 4096² seamless, one of Bugatti's listed dial finishes (R12) (Blender, asset-forge guilloché mode).
LIBRARY GAP: engine-turned (perlage, overlapping circular grain) tile, 4096², the finish Bugatti says refers to its prewar cars (Blender).
LIBRARY GAP: aventurine dial texture, 4096² seamless with a seeded sparkle mask, the gem-stone dial option (ComfyUI SDXL for the stone, sparkle mask computed).
LIBRARY GAP: milled aluminium (fly-cut, circular machining marks) swatch, 4096², for the case and the inner numeral disc (R9, R10); the case shape is layout work, the surface is not (Blender).
LIBRARY GAP: a parametric watch wheel, pinion and rack recipe (crossed spokes, true involute teeth, anglage chamfer, jewelled arbor) in asset-forge so the gear trains and racks of R7 can be made at any size after the board (Blender geometry nodes).

## 9. Departures and open questions for the board
1. **One dial or three.** The brief's single Ø520 dial with no satellites departs from the real three-dial cluster. Recommended: three dials (1.3); if the board keeps one dial, list it as a departure and say why.
2. **Centre hand.** The brief says no centre hand and uses a peripheral carriage. The real dial has two concentric central hands (R2). Recommended: real hands; the carriage could stay as the rpm indication only if the board keeps one dial.
3. **The cage.** No source puts a tourbillon in the cluster. It is a house idea; if kept, keep it small, behind the window, and driven by the wheels as the brief says.
4. **Colours, numerals, typeface, red zone.** Unconfirmed from text; take them from photos 1, 7, 9. Ceramic-filled backlit numerals (R9) suggest lit numerals on a dark disc.
5. **Window position** (bottom or 3 o'clock) and what it shows: from the photos.
6. **Distinct from siblings:** `PaganiHorologerie` is two equal dials, a date window and guilloché; `KoenigseggGyro` a rotating ring; `RattrapanteSector` a fan with a split hand. This dash is a large round centre dial with concentric hands and two satellites, with gear trains and racks visibly driving the hands.
7. **Luminance.** The brief's movement at ≤20% and ≤12% of lit area stays; the real cluster's titanium can read through the G light only.

## 10. Sources

**Bugatti**
- https://newsroom.bugatti.com/press-releases/the-bugatti-tourbillon-an-automotive-icon-pour-leternite (launch, 21 June 2024)
- https://newsroom.bugatti.com/press-releases/bugatti-an-enduring-and-remarable-tale-in-the-world-of-horology (14 Feb 2025)
- https://newsroom.bugatti.com/press-releases/bugatti-tourbillon-interior (18 Dec 2025)
- https://newsroom.bugatti.com/press-releases/haute-horlogerie-to-the-bugatti-tourbillon (12 Feb 2026)
- https://www.youtube.com/user/bugattisocial ('A New Era' episodes; not opened)

**Makers and suppliers**
- https://timestech.in/precise-information-in-the-cockpit-with-faulhaber-stepper-motors/ (FAULHABER case story, Feb 2025)
- https://uk.rs-online.com/web/p/stepper-motors/9211347 (AM0820 step angle, from the listing title)

**Press**
- https://www.motor1.com/news/724009/bugatti-tourbillon-instrument-cluster-details/ (Motor1, A. Alaniz, 2024)
- https://www.motor1.com/news/787157/bugatti-tourbillon-interior/ (Motor1, 2026)
- https://www.jalopnik.com/i-must-twist-the-bugatti-tourbillons-fixed-hub-steering-1851551706/ (Jalopnik, D. Golson, 2024)
- https://autos.yahoo.com/bugatti-tourbillons-gauge-cluster-unlike-201900837.html (Car and Driver, 2024)
- https://www.thedrive.com/news/new-bugatti-tourbillon-1800-hp-v16-hybrid-coolest-gauge-cluster-ever (The Drive, 2024)
- https://www.thedrive.com/news/watch-how-bugatti-crafts-its-gauge-clusters-like-a-rolex (The Drive, 2026)
- https://www.topgear.com/car-reviews/bugatti/tourbillon-passenger/first-drive (Top Gear, Oct 2026)
- https://www.motorbox.com/auto/magazine/auto-novita/bugatti-tourbillon-foto-e-video-della-strumentazione (MotorBox)

**Watch press**
- https://watchesbysjx.com/2024/06/bugatti-tourbillon-hybrid-hypercar.html (SJX, D. Ichim and JX Su, 2024)
- https://timeandtidewatches.com/bugatti-tourbillon-instrument-cluster/ (Time+Tide, J. Weiss, 2024)
- https://oracleoftime.com/conceptog-haute-horology-bugatti-tourbillon-hyper-car/ (Oracle of Time, T. Svaboe, Oct 2025)

**Horology**
- https://en.wikipedia.org/wiki/Tourbillon

**Repo**
- `program/phases/07-cluster-factory/CATALOG.md` (brief, category, flash rules); `docs/design/families/classic-analog.md`; `docs/TELEMETRY_USAGE_MATRIX.md`; `docs/design/RESEARCH.md` §4; PR #18 branch `origin/claude/project-thread-ib67x9` (`PREBUILD.md`, `kits.rs`, the kit manifest).

## 11. Step 1 completed ahead (orch-hypercar, 2026-12-01)

Done by the orch-hypercar thread before the dash's own thread starts. Every photo below was opened and looked at. Labels as above: **Cited (photo)** means seen in that file; **Our reading** is a conclusion from what was seen. Measurements are by eye on the displayed image, so take them to about ±3%.

### 11.1 Photos viewed

All 15 rows of `SOURCES.md` were already fetched; nothing was missing, so nothing new was downloaded. Copies: `D:\FH6\dashes\bugatti_tourbillon\references\` (same names as the Drive folder, with `SOURCES.md` and `FETCHED.md`).

| File | What it really shows | Use |
|---|---|---|
| `ref_01_01_sjx_cluster_closeup.jpg` | Press CG, three-quarter view from the left, all three dials, parked (P, 000) | colours, numerals, left satellite detail |
| `ref_02_02_sjx_fixed_hub.jpg` | Press CG, almost straight on, whole wheel and cluster | **main layout source** (proportions) |
| `ref_03_03_sjx_gauge_dismantled.jpg` | CG, centre dial with face removed: skeleton plates, racks and pinions, a square stepper block | gear-train look |
| `ref_04_04_sjx_cluster_dismantled.jpg` | CG, centre dial with speed ring removed: X bridge, four ruby jewels, wheels, EB logo in the skeleton | skeleton layer |
| `ref_05_05_sjx_cabin_steering.jpg` | Press photo of the cabin | context only |
| `ref_06_06_sjx_back_steering.jpg` | Back of the cluster housing and spokes | case depth only |
| `ref_07_07_tt_instruments_jpg.jpg` | Same render as 01, larger | colours, typeface |
| `ref_08_08_tt_interior_jpg.jpg` | Same cabin as 05, larger | context only |
| `ref_09_09_bugatti_ep13_cluster.jpg` | **Real car**, documentary still, cluster lit | real lighting and colours |
| `ref_10_10_bugatti_ep13_handcraft.jpg` | Real movement being assembled in a fixture; polished skeleton bridges and racks | materials of the movement |
| `ref_11_11_bugatti_ep13_work.jpg` | Flat front design render on a monitor (an earlier design draft) | **second layout source** (straight on) |
| `ref_12_12_oracle_concepto_1.jpg` | Real prototype on a test plate, MPH version (0–360 mph), lit | real hands and LEDs |
| `ref_13_13_oracle_concepto_5.jpg` | Exploded-parts wall at the maker; not the cluster | not useful |
| `ref_14_14_oracle_concepto_6.jpg` | Exhibition panels with exploded views of the cluster | layer stack only |
| `ref_15_15_oracle_concepto_9.jpg` | Gold and gem-set special edition render | not the target; shows the finish options |

The videos were not watched (no tool here plays video). See 11.6.

### 11.2 Answers to the open questions (sections 1.2 and 9)

1. **One dial or three.** Three. A large centre dial and two satellites, each satellite about two thirds of the centre dial's radius, set lower than the centre. Cited (02, 07, 09, 11). The brief's one-dial layout is a departure from the real car.
2. **Centre hands.** Two concentric centre hands: a long speed hand reaching the speed scale and a shorter rpm hand reaching the inner rev ring. Both are slim white batons with a lume insert and a short counterweight tail, on a polished steel hub cap. Cited (01, 02, 07, 11). The production renders have no coloured tips; the prototype in 12 has a red tip on one hand and a blue EV hand on the right dial (see 11.6).
3. **Gear scale on the centre dial.** None in any photo. The gear is shown only as a letter in the digital window. So the second hand is the rev counter, as Jalopnik, SJX and Oracle say. Time+Tide's "hour hand pointing at the gear" is not borne out. Cited (01, 02, 07, 11).
4. **The cage.** No tourbillon cage in any photo. The centre of the dial is open skeleton work: a fixed four-arm X bridge in brushed titanium with a polished square centre block, four wheels with ruby jewels between the arms, and the EB logo cut into the skeleton at 9 o'clock. Cited (01, 04, 11). A turning cage would be a house idea only.
5. **Digital window.** At the bottom (6 o'clock), not at 3 o'clock. It is a dark D-shaped lens under the rev ring: gear letter small at the left (`P`), speed large in the middle with leading zeros (`000`), `km/h` small below. White digits on black. Cited (01, 02, 07, 09, 11). Motor1 was right; Time+Tide was wrong.
6. **Speed scale.** 0 to 550 km/h, numerals every 50 (12 numerals), upright (not turned with the dial), raised, white. Sweep 270°, from −135° (0, lower left) to +135° (550, lower right): one step of 50 km/h is 24.67° (measured on 02 by orch-hypercar, 2026-12-22). Until then we read 262° from −131°, because the first and the last figure stand 3.5° inside their ticks. White major ticks at each 50, minor ticks between. `KM/H` printed small beside the 0. Cited (02, 11, angles measured on 11).
7. **Rev scale.** Inner ring, `TOURS MINUTE X1000`, numerals 1 to 10 (0 at about −135°, 5 at 12 o'clock, 10 at about +135°), so 270° and 27° per 1000 rpm. Small grey-white upright numerals. Cited (02, 07, 11).
8. **Red zone.** On the production renders only a short red arc on the outer edge of the rev ring, from about 9,250 to 10,000 rpm, and a red `10`. No red on the speed scale. Cited (01, 07). The design draft (11) had an orange-red zone from 8 to 10 with 8, 9 and 10 in red; that draft is older and is not the target. Redline 9,000 rpm (R15) agrees.
9. **Left satellite.** Three small round dials in a clover inside one round bezel: top left temperatures, top right `CHARGE` (battery), bottom `CARBURANT` (fuel). Cited (01, 02, 07). The temperature dial has two hands on one centre, an upper scale and a mirrored lower scale, each 50° – 90° – 130°, with `130°` and its ticks in red, and a coolant icon. Charge and fuel read 0 – 1/4 – 1/2 – 3/4 – 1, with `0` and the low ticks in red and a battery or pump icon. So four hands in three dials, as the Faulhaber story says. Which two temperatures (oil and coolant, most likely) is Our reading; no source names them. The bezel's sloped ring is engraved `1 / 250` at the top, `HORLOGERIE SUISSE` on the left and `HYBRIDE RECHARGEABLE` on the right. Cited (01, 07).
10. **Right satellite.** `PUISSANCE V16` at the bottom. Outer scale 0 to 1001 (numerals 200, 400, 600, 800 and 1001, Bugatti's own number; corrected 2026-12-22 from reference 02 at 8x) over about 280°, numerals turned to follow the circle, unlike the centre dial. Inner scale `PUISSANCE EV` 0 to 10 (×100), with a cyan `CHARGE` sector before 0 (regeneration). Two hands on one centre. The same X bridge skeleton with four jewels shows through. Cited (01, 02, 07, 11). So it shows V16 power and electric power, with regeneration, not battery charge; the battery is on the left.
11. **Typeface.** A DIN-like grotesque: upright, plain, slightly condensed, flat terminals, open round counters; the window digits are tall and rounded-rectangular. Not a serif or a watch-style font. Cited (01, 07, 11). Our reading: Barlow Semi Condensed (the family's `dial` face, itself DIN-like) matches it well; the window digits can use Barlow Semi Condensed or Saira Condensed at medium weight.
12. **Colours.** Black faces, dark charcoal speed chapter ring, darker grey rev ring, white numerals and hands, red only for the hot and low zones and the `10`, cyan only for `CHARGE` on the right dial, pink-red ruby jewels, silver polished and brushed aluminium case. Cited (01, 02, 07, 09). Hex estimates are in `D:\FH6\dashes\bugatti_tourbillon\research\DESIGN_INPUT.md`.
13. **Lighting.** In the real car (09) the speed numerals glow a warm white from behind (the translucent ceramic fill of R9), the `130°` marks glow orange-red, and the window digits are white. Cited (09). The real prototype (12) also shows a blue LED line round the speed track and cyan window digits; the production renders do not.
14. **Case.** One sculpted aluminium housing, polished edges and brushed flats, with two triangular openings above the satellites and two smaller ones below the centre dial, and arms that rise to the 12 o'clock spokes. Each dial has its own polished bezel. A sapphire crystal over each dial shows reflections. Cited (01, 02, 06, 11).
15. **Shift lights.** None. Cited (all cluster photos). The brief's jewel strip stays a house addition, as section 7 says.
16. **Movement seen working.** 03 and 10 show racks with fine teeth on curved skeleton arms and small pinions driving them; the square block in 03 is a stepper. Cited (03, 10). Whether the wheels visible through the face turn while driving is still unconfirmed without the video.

### 11.3 Corrections to earlier rows

- R3 and 1.2: the window is at the bottom; settled.
- R4: right dial is V16 power plus electric power with a regeneration (`CHARGE`) sector; battery charge is on the left dial, not the right.
- R5: left dial elements are temperatures (two hands), charge and fuel; confirmed.
- 1.2, "no source mentions face and hand colours or a red zone": now settled from the photos (11.2 items 2, 8, 12).
- Section 2 captions: photo 13 is not the cluster; photo 15 is a special edition, not the target; photo 11 is an earlier design draft (its red zone differs).
- Section 5 table: the left dial's real third element is battery charge, not boost; the right dial has no torque hand. The replacements in section 5 (tyre temperatures for the two temperature hands, fuel for fuel, and a stand-in for charge) still hold; they must be listed as departures.
- Section 6, EV mode: the real right dial already has a separate EV scale, which supports showing electric power on its own hand.
- Section 8 library gaps: see 11.5.

### 11.4 Five-golden benchmark inspection (`*_02_mid_cruise.png`)

- **LiquidGlass:** take its true-black separation and the clear crystal over the gear; avoid its frameless floating pills, since this car is one solid metal housing.
- **PorscheAnalog:** take the idea of stacked bezels and numerals on a chapter ring; avoid its flat grey rings and big digits inside the dials, a look TJX rejected on 2026-12-01.
- **BoschDdu:** take its strict, tabular digits for the window; avoid its tiles, panels and blue glows.
- **Gt7HoodPro:** take its dark-until-alert strip and black keylines for legibility; avoid its thin modern line work, which reads nothing like horology.
- **RetroCyber:** take the sense of a real lit cavity behind glass (the window); avoid segment digits and coloured phosphor, which the real car does not use.

### 11.5 Reuse gate (kit-and-prebuild-reuse-gate), findings yes/no

Rewritten on 2026-12-16 (board v2.8a) and again on 2026-12-22 (board v2.9d) to say what the code and the recipe actually use; the 2026-12-01 table planned some reuse that the build replaced, and each such line now says why.

| Item | Used? | Where, or why not |
|---|---|---|
| `fh6-kit` Painter SDF shapes and MSDF text | yes | every printed scale, numeral and legend (`draw.rs`), all held at or under 0.74 linear by `still()`, and lower with the Face light |
| `fh6-kit` `cluster::MIN_LIMITER_RPM` | yes | `band()`: under it there is no red line and no build-up (RL16) |
| `fh6-kit` mesh pass (glTF) | no | the wheels, arms and hands are Blender sprites turned at run time, cheaper than a mesh pass and lit by the same sky as the plate |
| `fh6-kit` optics (`OpticalGlass`, sapphire) | no | not drawn: over a still dial a crystal adds only static reflections, which the plate's static cap would have to absorb; the real cluster's crystal is clear and reads as no glass in references 02, 04 and 07. Reported as a departure in HANDOVER.md |
| `fh6-kit` logo (`CarLogo`, host side) and `common::label::logo_zone` | yes | the window's bottom row: a wordmark left of the unit, a square or oval badge in its own 46 x 30 px slot; Name mode puts the driver's name there, Both puts them side by side |
| `common::shift::ShiftLights` | yes | inside `zone.rs`: the strobe clock, the tokens' stages and hysteresis and the reduced-flash breath (RL8, RL14); the ring, its line and the rubies are its lamps |
| `common::hero_gear::HeroGear` | yes | the window's gear (`update`); neither its 2 Hz limiter pulse nor its 24 px slide is shown, because the car's display holds its figure and swaps it in place |
| `common::speed::TabularSpeed`, `common::VirtualLight`, `common::face_light` | yes | the window's speed digits; the one light swung by lateral G that picks the plate's keys; the OSD's Face light |
| `common/needle_dial.rs` `DialScale` | no | the rev scale must end at the next thousand above the car's live limiter and keep numerals apart at any limiter up to 40,000 rpm (`RevScale`, steps of 1, 2 or 5 thousand); `DialScale` has a fixed top |
| `common/bezel.rs`, `common/housing.rs` | no | the bezels and housing are in the Blender plate; without assets the fallback draws flat discs (no `bezel.rs` look is needed for a fallback) |
| `common/type_sets.rs` | no | the faces are found once in `new` with `fonts.find` (Saira Condensed 700, Barlow Semi Condensed 600, the user's display font for the dial numerals) |
| `common/seg7.rs`, `adas_road.rs`, `gball.rs`, `liquid.rs` | no | not on the real car |
| Own prebuild `brushed_steel_linear`, `jewel_lens_30` | no | superseded by the recipe's own metals and by the rubies that `draw.rs` draws over the plate's stones; the files belong to the shared prebuild library and stay |
| `koenigsegg_gyro` `brushed_titanium`, `pagani_horologerie` matcaps and anodised swatches | no | the hero library's materials (`mat::brushed`, `mat::spun`, `mat::polished`) render the same looks inside one Blender scene |
| `pagani_horologerie` `clous_de_paris_p12`, `rose_guilloche_p24` | no | the real small dials are black, brushed in a sunray, and the hero library's `mat::sunray` renders that |
| hero `Part::ring`, `face`, `dome`, `extrude`, `lathe`, `mesh`, `Outline::rrect` | yes | the plate, its covers and every sprite; the teeth are meshes of the recipe, counted on the photos |
| hero `machined_alu`, `polished`, `spun`, `sunray`, `piano_black`, `matte` materials | yes | housing, edges, turned rings and hubs, small dials, lacquered rings, floors |
| hero `texture::make_patch` (ComfyUI) | yes | the brushing of the right dial's cross, bent round the hub with the new `rays` option |
| New in the hero library: `fan`, `polar`, `rays`, `Scene::eye` | yes | no existing finish could take the photo's light by place (`fan`, `polar`), run a straight brushing out from a hub (`rays`) or mirror the sky to one eye under a parallel camera (`eye`); each is an option that no other scene sets |

Section 8 LIBRARY GAP lines, checked:
- Côtes de Genève stripes: **not needed.** No stripes are visible on the target car. Drop the gap.
- Tapisserie, perlage (engine-turned), aventurine: **not needed** for this recreation; they are order options (R12), not the press car. Drop.
- Milled aluminium case swatch: **not needed as a new asset.** The case reads as polished edges and brushed flats; the existing `polished`, `brushed` and `machined_alu` materials cover it.
- Parametric watch wheel, pinion and rack recipe: **confirmed, still a gap.** The wheels and racks seen through the centre and right faces (01, 03, 04, 10) need it; the hero library has no gear or rack geometry.
- LIBRARY GAP (new): `Outline` in `tools/asset-forge/src/hero/geom.rs` is one closed outline with no holes (checked 2026-12-01), so `Part::extrude` cannot cut the housing's four triangular openings. Add holes to `Outline` or a boolean cut in the Blender recipe (asset-forge).

### 11.6 What the build thread can skip
- Fetching the 15 listed photos again: they are on Drive and on D:.
- Deciding one dial or three, window position, gear scale, red zone, typeface family and dial contents: settled above.
- The Côtes de Genève, tapisserie, perlage, aventurine and milled-aluminium library work.
- Searching for a tourbillon cage in the real cluster: there is none.

### 11.7 What is still open
- **Motion:** start-up sweep, how the rpm hand moves on a shift, whether the visible wheels turn, and hand return at shut-down. Only the Bugatti 'A New Era' episode and the 2024 CG video can settle these; neither was watched.
- **Production lighting:** the prototype's blue LED ring and cyan digits (12) against the white-lit production renders (01, 09). Our reading: follow the production car (white and warm white), keep blue only if the video shows it.
- **Which two temperatures** the left dial shows (oil and coolant is our reading).
- **Right dial units:** 0 to 1001 is probably PS for the V16 (1,000 PS engine); the EV inner scale reads 0 to 10 ×100, unit not printed in any photo.
- **House additions** for the board to decide: the jewel shift strip (none on the car), any cage, and the stand-ins for battery charge and electric power.
- **Housing holes:** the hero `Outline` has no holes yet (11.5); the library addition is still to be made.

### 11.x Departures logged for board v2 (orch-hypercar, 2026-12-01, after orch-reviewers' board review)
| Departure from the real car | Why | Reviewers on v1.1 |
|---|---|---|
| Gear at cap ≈ 60 px leading the 6 o'clock window (real: a small gear letter beside a large speed) | The family puts the gear first at a glance; the real window has room for it | larger gear: no at v1.1 (it was still ≈ 20 px); v2 answers it |
| Seven jewel stones in the rev track at 7–9k as the shift strip (the real car has no shift lights) | The category needs a shift cue; jewels are real bearing parts of this cluster (R8) | idea yes, execution no at v1.1; v2 moves them into the track, 16 px, smoked until lit |
| Strip thresholds on `Signals.shift_rpm` with 150 rpm hysteresis; the 9,000–9,250 gap before the red arc stays | Scales follow the driven car (CATALOG, "Rev scales follow the car"); the real red arc starts at 9,250 | logged as asked |
| Dark brushed flats with the silver read from chamfers and bezel edges (real: bright polished aluminium) | OLED static-part rule: unchanged pixels ≤ 0.20 relative luminance | asked for at build |
| Tyre temperatures front and rear for the real oil and coolant pair; boost for CHARGE (battery); torque for EV power on its own 0–10 ×100 Nm scale | The game sends no battery, EV power or engine temperatures (section 5) | tyre temps and boost yes; torque no at v1.1 (no scale); v2 gives it a scale and unit |
| CHARGE (regen) arc dropped | Nothing in the packet drives it | asked for |
| Light swing −135° + 25° × gLat | The kit's `VirtualLight` rule (CATALOG, Rules for every dash) | source asked for |

Telemetry status, corrected: `torque`, `tyre_temp` and `fuel` are decoded but not covered by the 20 golden packets, so they are unverified against the real game until check C; the tyre-temperature unit on the 50–130 scale is unverified too.

### 11.y Board v2.1 and what Blender must show at build (orch-hypercar, 2026-12-01, after the v2 re-check)
- v2.1 answers the re-check: the housing top sits inside y 1515; the rpm hand has a 7 px accent tip over 0.40–0.60R and the speed stem has no hairline; each strip stone sits at the rpm where it lights (7.2–9.0k for a 9,000 shift point), in a thin dark setting with a smoked-ruby table; the logo zone is 52 px at the 9 o'clock EB cut-out (the fourth wheel gives way to it, as on the real skeleton); fuel 1/4 and 3/4, mirrored temperature scales, icons, and the `1 / 250` and `HYBRIDE RECHARGEABLE` engravings are drawn; the painted crystal band is gone.
- Departure added: a steady red wash over the red arc from 92% of max rpm (the Classic Analog family rule); the real car shows only its red arc.
- The power scale's end follows the driven car's peak power (section 5), so the board's 0–1000 hp is the Bugatti case, not a cap.
- **Blender must show at build** (orch-reviewers' design director, item 9): one machined aluminium housing with anglage and depth; stepped polished bezels; a raised rev ring; a brushed titanium X bridge; involute wheels, pinions and racks visibly driving the hands at their ratios; ruby cabochons in gold chatons; Côtes de Genève on the bridges; polished baton hands; a sapphire crystal that reflects the studio (the kit's `OpticalGlass`, not a painted band).

### 11.z Board v2.2 (orch-hypercar, 2026-12-08, after the v2.1 re-check)
v2.2 answers the 15 smallest fixes of `D:\FH6\dashes\bugatti_tourbillon\boards\v2.1\review_orch-reviewers\FINDINGS.md`; renders and `gen22.mjs` in `boards\v2.2\` (rendered with greyscale text antialiasing).

| Departure or choice | Why |
|---|---|
| Hands told apart by finish: the rpm hand carries an accent (amber) tip over 0.40–0.60 R; the speed hand is a dark polished stem with lume over 0.66–0.80 R only, ending short of the numerals (real: two white batons) | The glance rule needs the two concentric hands apart by more than length; the lume never meets the numerals |
| The strip's seven stones (stone Ø14, setting Ø17) are smoked rubies, lit from below in red-pink at their thresholds, each placed at the rpm where it lights | The real cluster's rubies are bearing jewels (R8); one stone, lit or dark, instead of a gold bead; lit contrast about 4:1 on the rev ring |
| Ruby bearing jewels in the skeleton and the right dial stay ruby (#B4204C) | They are the real car's functional jewels (R8, photo 01); they are small, static and not a warning; the brief's Risk line ("never ruby red as structure") is superseded for these |
| A soft red wash under the red sector (9,250–10,000 only) that ramps in from 92% to 100% of the car's max rpm, with 150 rpm hysteresis at the build | The family rule ("ramps in from 92% of the limiter"); drawn only over the real red sector, so red never shows below 9,250 |
| The logo zone (48 px) at the 9 o'clock cut-out, crossed by the hands as they pass | The real EB cut-out sits under the hands too (photo 01) |
| Rev numerals larger than the real car's (cap ≈ 13 px) | Glance; the real numerals are small and grey |
| Window speed in a light weight (Saira Condensed 300), the gear bold | As the real window's digits; the gear leads |
| A centre wheel on the hub meshing the train, the rack's teeth meshing the 3 o'clock wheel | So the drawing shows what drives the hands (the real gear trains and racks, R7) |

### 11.zz Board v2.3 (orch-hypercar, 2026-12-08, after the v2.2 review)
v2.3 answers the eight smallest fixes of `D:\FH6\dashes\bugatti_tourbillon\boards\v2.2\review_orch-reviewers\FINDINGS.md`: the static marks dimmed (speed numerals #CFC7B4 without glow, ticks, hub caps, the X bridge, the dial's edge ring) so the static p95 over the housing (x 1404, y 1515, 1027 × 550, four states, non-black unchanged pixels) is 0.194 by orch-hypercar's own canvas measure, which read 0.209 and 0.265 on v2.1 and v2.2 against the reviewers' 0.205 and 0.228; the window speed in Saira Condensed 500 at 52 px; the speed lume ending at 0.76 R, short of the numeral ring at every speed; the window's km/h off its curved edge; the red wash at 0.7 opacity, still soft and only over the red sector; KM/H folded into the window readout; TOURS MINUTE X1000 heavier and larger; spec.md rewritten to the recreation. Renders and `gen23.mjs` in `boards\v2.3\`.

### 11.zzz Board v2.4 (orch-hypercar, 2026-12-09, after the v2.3 re-check)
v2.4 answers the six smallest fixes of `D:\FH6\dashes\bugatti_tourbillon\boards\v2.3\review_orch-reviewers\FINDINGS.md` (the re-check closed static at p95 0.160, the window speed at 8.0 to 8.6:1, the lume gap, the stones and KM/H; nothing on the board blocks ComfyUI and Blender). Renders, `gen24.mjs` and the checks are in `boards\v2.4\`, drawn offline with `visual-review render-svg`.

| Fix | v2.4 | Check |
|---|---|---|
| km/h on the window edge | the digits move up 3 px and km/h up 5 px; the window's sag is unchanged, so the Blender window plate keeps its outline | about 6 px clear of the curved edge (`check\kmh_02_x6.png`); KM/H 6.1:1 (02) and 5.8:1 (04) with ground (zone 1928,1919 68x36) |
| spec.md lines 17 and 19 | rewritten to the retrograde hands, the skeleton that turns with them, the satellites, and the recipe's Blender plate and sprites; no cage | spec.md |
| wash box-clipped | the blur's filter region is widened to 220%; the wash moves out to the red arc (0.695 R, 16 px) | soft edges at 4x (`check\v10b_03_x4.png`) |
| lume at 96 km/h | the speed hand ends at 0.74 R (the recipe's sprite too) | |
| V10 strip and arc one mass | the red arc moves out to 0.695 R and thins to 5 px; the lit stones' glow shrinks from 1.7 to 1.35 times the stone radius; strip and arc are now apart by a black gap and by angle (the strip ends at 9,000, the arc starts at 9,250) | `check\v10b_03_x4.png` |
| TOURS MINUTE X1000 at 2.8:1 | engraved into the dial as structure: #6A7077, 15 px, weight 600 (it measures 1.8 to 1.9:1 by design) | departure below |

Static over the housing (x 1404, y 1515, 1027 x 550, four states): p95 0.149 by `visual-review static` (the reviewers' 0.160 on v2.3).

Departure (logged): TOURS MINUTE X1000 is engraved structure, secondary, not a glance reading. The scale's numerals carry the reading; a 4.5:1 label there would raise the static p95 that the OLED rule caps at 0.20. Orch-reviewers offered this option in fix 8 of the v2.3 re-check.

### 11.v Boards v2.5 to v2.7 and the build (the dash thread, 2026-12-15 and 2026-12-16)
The rev indication is the rev-limiter law's golden rule applied to a bespoke dash. TJX, 2026-12-09: "we dont just randomly slam a rev limiter on any dash. if retro or bespoke we keep wit that." The real cluster has no shift lights; its own jewels are the ruby bearings of the movement (R8). So the cue is seven rubies in gold chatons set into the chapter ring of the rev dial, the device brief #25 asked for, built into the dial as TJX asked for every dash ("it should be built into the aesthetic instead of just dots", 2026-12-09). The Classic Analog family's staging holds (`docs/design/families/classic-analog.md`, "Limiter": only the jewels strobe, the face takes a steady red), with the jewels on the chapter ring in place of the family's flat visor; the family spec names this variant.

| Departure or choice | Why | Check |
|---|---|---|
| Seven shift rubies on the chapter ring, from the car's live shift rpm to its limiter rpm (v2.5); one row, smoked at rest, 2, 4 and 6 lit at the tokens' stages, all seven steady at the shift, white-hot on the limiter's on phase (v2.5b, v2.6) | The golden rule and RL1, RL4 and RL15: the cue is a part of the dial, placed by the car's own numbers | Lead · Design R0 PASS on v2.6 (2026-12-15); `jewels.rs` tests |
| The red inlay of the rev ring runs from the live shift rpm to the limiter: printed at its rest level below the limiter (0.55 of the warning red, about 0.13 luminance, under the static cap), full and steady through both phases of the limiter, never flashing (corrected 2026-12-16: the v2.6 code lit it on the on phase only) | The family's steady red; RL15 and RL18 (the only live red is on the limiter, and it does not flash) | `jewels::inlay_level` and its test |
| On a narrow shift band (a 97 % shift point) the row keeps the board car's finest pitch (8.9 px) and starts below the shift, while the inlay still runs from shift to limiter | A first-build finding: at 97 % the seven stones collapsed into a 12 px stripe, which fails RL12 | `MIN_PITCH` test; Lead · Design R0 PASS on v2.7 ("Ruby MIN_PITCH row: yes") |
| Board v2.7, 1:1 with the real cluster in mph: the MPH dial 0 to 360 by 30 with ticks every 10 (Bugatti's VP1 MPH plate, reference 12); the unit printed small between 0 and the first numeral; the real window (speed centred with its leading zeros dimmed, a small gear letter at the left, cap 15, the unit under the speed); every hand a white baton with lume (white lacquer in the recipe, so the body stays white in every light key; polished steel mirrored the dark studio in the swing keys) | TJX, 2026-12-16, on the first code render: "yoo nice dont drift from the real one needs 1:1 we do mph". It reverses v2.1's gear at cap ≥ 58 leading the window and the rev hand's accent tip | Lead · Design R0 PASS on v2.7 (2026-12-16): "Gear: no floor; pure white"; "Hands by length and ring, all white: yes" |
| The real cluster's speed hand sits on top of the rev hand (its boss over the rev hand's) | The straight-on reference photos; Lead · Design had asked for the rev hand on top, then accepted the real order ("my 'rev on top' was wrong, and the real car wins") | `check\hand_order_real.png` in `boards\v2.7\` |
| The glance cost of the small gear: the real window's gear letter (cap 15) is under the family's gear-first rule | TJX's 1:1 direction wins; the gear stays pure white on black in the window, and the rubies carry the shift | reported in HANDOVER.md, line 22 |
| Board v2.8 (the gate pre-walk of 2026-12-16, references 02, 04 and 07): the sub-dial faces plain black with the frost (no clous); a brushed-steel X bridge and a square hub plate with a turned centre; the fourth ruby at 9 o'clock with the logo zone (44 px) beside it, no recess; the 40-tooth centre wheel, the right dial's four wheels and the hub cap as sprites; the speed hand 0.84 R (to the speed scale, protractor on reference 02); every static print at or under 0.19 luminance, the speed numerals included; the speed ticks clear of the rubies; the temperature dial's two white batons and coolant icon; the right dial's inner numerals 2 to 10 | The real car, measured; OLED care for the print (Lead · Design: "not a departure") | Lead · Design R0 on v2.8 (2026-12-16): all yes but RL13 |
| The red inlay is full and steady through the limiter (it no longer follows the strobe); only the rubies flash | The family's steady red and RL13's small flashing area. This replaces the v2.6 line above, where the inlay lit full on the on phase only | `jewels::inlay_level`; test `the_inlay_is_full_and_steady_through_the_limiter` |
| Board v2.8a: on the limiter only the last stones flash, as many as fit in 40 px centre to centre plus one chaton (four at the board car); the others hold lit | RL13 (WCAG 2.3.1 small area, Lead · Design's 42 px limit): the 05/05b diff box is 21x35 px (was 27x61) | `RowGeometry::strobe_from`; test `only_the_last_stones_flash_within_the_small_area` |
| The gear figure holds steady on the limiter (`HeroGear::update`, without the pulse) | The end of the rev line is the only thing that flashes, and the car's own figure holds | Lead · Design, 2026-12-22, in place of R0 on v2.8 ("RL20 yes") |
| Static print (RL18): every printed scale, numeral, label and hub is drawn through `printed()`, which sets its luminance to its board level and never over 0.19; the logo zone draws at the same cap; a full tank dims the fuel hand to the cap | RL18 and DESIGN_BAR §4 (OLED care) | static-parts check in the closing review |
| (Plate v3, replaced by the plain faces of board v2.8 above; the bake and the frost are kept) The plate's sub-dial faces: Clous de Paris baked constant across the light keys, under an even ComfyUI SDXL frost (seed 25025, three untiled windows of the neutral 4096 px master, box-averaged 8:1 and clamped at 2 sd), each face brought to a mean of 0.03 | Lead · Design and Asset check sent plate v2's frost back (mottled stone, quadrant clustering); the clous are the board's identity | plate v3 crops in `D:\FH6\dashes\bugatti_tourbillon\renders\2026-12-16_plate_v3\` |

### 11.w Boards v2.9 to v2.9d (2026-12-16 to 2026-12-22): departures from the real cluster

| Departure or choice | Why |
|---|---|
| The steel rev ring takes the colours of tempered steel (straw to blue) behind the rev hand and holds one steady red on the limiter | The rev indication built into the dial's own metal; nothing is added beside the dial. It comes on top of the car's own cue, which the dash has too: a white line on the ring's inner bezel from 0 up to the hand (0.74 to 0.83 linear on the car, at most 0.50 here), and only the figures the hand has passed are bright (references 01, 02 and 07; Lead · Design, 2026-12-22: passed 0.75, the others 0.45) |
| The rubies light one by one at 80, 86, 92 and 97 % of the shift point | The real bearings, used as the build-up cue |
| The gear stays white and steady at the shift and on the limiter. RL20 asks for a red one that pulses | As on the car. In red it fell from 4.9:1 to 2.0:1 at the glance size (Lead · Design, 2026-12-22: "The figure stays white at the shift and on the limiter, as on the car"); the ring, the rubies and the red line carry the shift |
| The red line starts at the live shift point and runs on past the limiter to the end of the scale. RL15 ends it at the limiter | As on the car, whose line goes on to its last figure (photo 02; the golden rule). The limiter's own mark is the flash, 28 px that end at the live limiter |
| CHARGE is 1.5 times the car's size | At the car's size its letters are 5 px high and cannot be read (orch-hypercar, 2026-12-22: it stays) |
| The two lower openings are black down to their hole; the car has a steel pin in one of their corners and a small block in the other | At this size both read as errors (Lead · Design, 2026-12-22) |
| CRAFTED and BY TJX are cut into the left carrier, 99 – ∞ stands on the power ring | TJX, 2026-12-16: imprinted or embossed, never white text laid on the metal; credit TJX |
| The window's bottom row carries the current car's logo, or the driver's name; a square or oval badge stands at the right in a 46 x 30 px slot and the unit moves under the speed | TJX's logo rule on every dash; the real window shows no logo |
| The left dial's first sub-dial shows tyre temperatures, front over rear, with a tyre icon and F or R | Forza sends no oil or coolant temperature |
| Each row's tyre icon and letter stand either side of the hands; the "90°" is centred, as on the car | Both hands stand near upright at working temperature and hid the icons |
| Labels of 8.2 to 9 px of type (BOOST BAR and CARBURANT on their dials' curve, TOURS MINUTE, NM X100) | 1:1 with the real dial's own small print (its capitals are 6.2 px high in our scale); none is a glance reading |
| The two long arms swing, the left one with the speed's hand and the right one with the revs'; the short arm, the sector and the small levers stand still | Our reading, no photo proves it (see The movement). A wheel that turns beside a still rack reads as a fault (Lead · Design, 2026-12-22) |
| While the revs stand at the limiter the rev hand rests at their peak. In a bounce that drops below the limiter the hand follows it, and the ring's colour, the white line and the revs' wheels rest at the peak | A wobble of 50 rpm made the hand's tip flicker at 30 Hz, and an end of the ring that jumps with every bounce would be a flash. The hand still shows a real bounce, as the car's would: its tip swings 17 px at 3 %, under the 42 px from which a needle may rest (RL13's note, Lead · Design, 2026-12-22) |
| The heat colour runs under the four clamp tabs, which stay bare steel | They are parts of their own that lie on the ring |
| The two turned rings' light is the car's by place, but at most 0.09 linear under a figure and about 0.20 where a hand passes; the rev ring's bright sweep lies at its foot, right of the lettering (142 to 160 degrees), where the car has a second one, not on the "5" | The real sweep reaches 0.9 under the 4, 5 and 6 and hides them. The rings were solved for figures of 0.30, which need 0.09 under them for 2.5:1 (orch-hypercar, 2026-12-22); at today's 0.45 they stand at 3.5:1 there |
| The white rev line comes up to full at the shift point and turns red on the limiter | The car's line has one brightness. Ours makes the held shift the brightest picture and tells the limiter from it without colour (pre-check, line 4) |
| The cross's arms are about 0.10 linear, the real ones 0.29 | The white hands stand 4.5:1 off them |
| No reflection of a cover glass | None shows on reference 02, and one would lie over the figures |
| The revs drive the pair of wheels at 12 o'clock and the speed the pair at 6; on the right dial the power hand drives all four | Our reading: the real car has one motor per hand, and no source says which wheel belongs to which. What holds is that every wheel turns in step with its hand and against the wheel it meshes with (Lead · Design, 2026-12-22) |
| A wheel that turns more than a quarter of a tooth in a frame shows its teeth blurred into a ring | Whole teeth would seem to run backwards; the eye sees the blur on the real wheel too |

**The light** (2026-12-22). The casting was rendered under each of 80 lamps alone (elevations 90 to 15 degrees) and once
under an even surround, and the smooth sky was solved whose sum comes nearest to the housing on reference 02 (blurred
over 5 px it correlates 0.90; the hand-set lights gave 0.72 to 0.83). 48 lamps are left (`CABIN` in the recipe). The plate
then takes the photo's contrast, a power of 1.3 round 0.24 linear. Housing levels at 2, 10, 25, 50, 75, 90 and 98 %: photo .02
.09 .18 .24 .35 .56 .85, plate .05 .14 .18 .25 .33 .58 .87. The two swing keys turn the whole sky 25 degrees either way.

**The movement** (2026-12-22, reference 02 at 8 to 26x, tooth shape and hub from reference 11). The hub carries two wheels one
above the other, 32 teeth (64 px across) and in front of them the collars of both hands. Each meets a 30-tooth wheel (60 px)
whose middle is 57.25 px from the arbor's axis, at 12 and at 6 o'clock; there is none at 3 or 9. The arbor's axis is 1.35 px
above the middle of the hub cap, because the wheels lie deeper than the cap. So a side wheel turns 32/30 of its hand, the
other way round. The right dial's hub wheel has about 39 teeth and its four side wheels 52 (49.4 px across): 39/52 of the hand.
Behind the cross's left window stand the EB monogram (25 x 18 px), a slide and a pin.

**The arms** (2026-12-22, references 02, 03, 10 and 11). The racks and levers that show in the open ring and in the windows
are five whole parts, not many small ones. Two are long arms, one either side, whose pivots lie under the speed ring at
(-160, -50) and (155, -50) px from the dial's middle:

- Each is one flat plate with a wide polished edge: a spoke to an outer rack, whose teeth pass the hub's wheels, and an inner
  rack on the other side of its window. The teeth stand 2.25 degrees apart and the racks are 141 and 142 px from the pivot.
- The left one's outer rack has 26 teeth and its inner one 13; the right one's have 27 and 11, and a second plate shows under it.
- On reference 11 one degree of an arm is 6.3 degrees of a hand, so a whole scale swings it 43 degrees, the other way round.
- The outlines were traced on reference 03, where the movement lies open, then fitted to reference 02 part by part: each
  visible piece lies within about 2 px of the photo.
- **Against our reading:** on reference 11 the speed hand stands near 305 km/h, yet both arms stand as on reference 02 (within
  about 2 degrees). So 11 shows either a display movement or arms that are not coupled the way we draw them. Nothing else
  shows them in two places.
- The short arm at 2 o'clock, the sector with its lever at 11 and the clip stand still in the plate.

**The small dials** (2026-12-22, references 02, 04, 07 and 11). Each is a black metal disc brushed in a sunray from the hub, with
one soft pair of light rays, inside a plain turned black ring that carries the marks and the name; a fine step parts the two at
about three quarters of the radius. They were frosted until now, by a ruling of 2026-12-16 that Lead · Design took back.

**The left dial's plates** (2026-12-22, references 02 and 07). Three raised plates lie on the grey carrier, one between each two
small dials and the rim, from about 55 px off the dial's middle out to 132 px, with rounded ends, a thin black seam and two screws each.
Each has a window with smooth dark walls that fall to a black foot. A seventh screw stands on the carrier itself, in the middle.

**The light round the main dial** (2026-12-22, reference 02). The housing's lip is 8 times brighter at its best place (about 280
degrees clockwise from 12 o'clock) than at its darkest (60 to 75), and the web beside it is as dark there. With an even metal ours
had 2.2 times, so the casting's steel has its share by place (`DIAL_SHARE` in the recipe), as the rev ring has.

**The brushing of the right dial's cross** (2026-12-22, references 01 and 07): fine lines from the hub outwards on the arms and on
the rim. It is the dash's own ComfyUI picture (`bugatti_tourbillon_brushing`): a straight brushed sheet, bent round the hub in
Blender, its join at 12 o'clock. At 1:1 its lines are as fine as the px allow (about 3 px from one to the next) and 10 to 15 %
lighter and darker than the metal between them.

## 12. The film's hardware (2026-12-22)

TJX holds the dash to the Blender film of it ("it looks insane realistic compared to what you did", 2026-12-21; "not the insane realistic like the bolenmder redners", 2026-12-22). The film's scene is `E:\SimDash-r05-Finish\r05F\pipeline\source\edit\hero_bugatti_*.json` (read only). The still to stand beside is `D:\SimDash-Tourbillon-v004-Q01\PM\material-pairs\cc15r\arch-r98\al-0900.png` (read only), and the seven stills in `D:\FH6\shared\references\film-bar_2026-12-21\` show the finish; how it was taken is in `D:\FH6\dashes\bugatti_tourbillon\look\tjx_2026-12-22\HOW-AL0900-WAS-RENDERED.md`. All values below were read out of that scene, not estimated; `parity.py` beside that page compares our recipe with it part by part: 103 still parts, the wheels, the brackets, the hub, the hands and all nine lamps are the same.

### 12.1 Where the film's set differs from the car

| Part | The car (references 01 to 04) | The film, and so the dash | Reason |
|---|---|---|---|
| Wheels of the centre dial | pairs of 32 and 30, 39 and 52 teeth with long toothed arms | one of 40 on the hands' arbor, one of 30 under each ruby, no arms | the film's movement |
| Which wheel is driven by what | cannot be seen on a still | the arbor's wheel and those at 12 and 6 o'clock turn with the revs, those at 3 and 9 with the speed | the film turns all five by one hand; those at 3 and 9 are not in mesh with the arbor's wheel, so ours follow the second hand (our own) |
| Hands | speed to 0.84 of the dial, power to 0.92 | 0.80, 0.80; the rev hand 0.575, torque 0.56 | the film |
| EB monogram and the levers in the cross | cut into the skeleton at 9 o'clock | not there | the film |
| Lettering in the metal | none | 1/250, CRAFTED BY TJX and 99 – ∞ | the film |
| Finish of the small dials | black, brushed in a sunray | matt black paint | the film |
| Light on the turned rings | 0.03 to 0.85 round the ring | the film's lamps, 0.35 at most | the film, and the house cap on the plate |

### 12.2 Where the dash differs from the film

| What | The film | The dash | Reason |
|---|---|---|---|
| Exposure of the hands | the same as the metal | three times it, 0.75 at most | 4.5:1 over the cross at a glance |
| Brightest metal | no ceiling | a knee from 0.12, 0.345 at most | the panel's cap: 95% at 0.20 or less, nothing over 0.35 |
| Light at rest | the shot of `al-0900` | the same | |
| Side light | none | the whole rig 25 degrees further, either way | lateral G |
| The gaps in the casting and round the dials | the film's dark room | black | the car's own display would shine through them |
| Without the outside frame | does not exist | a half-round rim round each dial, of the casting's metal and polished edge | TJX: the outside frame is always an option |
| Glow of the rubies | always on, at one level | dark at rest, one by one towards the shift at the film's level | the rev limiter's build-up |

### 12.3 Metals

Linear reflectance and roughness, as they stand in `mod m` of the recipe and in the film's scene. The exposure is three stops down (0.125), and that, not a dark metal, makes the picture dark.

| Part | Finish | Reflectance | Roughness |
|---|---|---|---|
| Housing, free rims | milled aluminium, satin | 0.84, 0.88, 0.95 | 0.30 |
| Their edge, all polished chamfers | polished aluminium | aluminium | 0.15 |
| Cross, hub plate | grained steel | 0.38 | 0.38 |
| Rev ring, right inner ring | turned steel | 0.50 | 0.24 |
| Tabs | satin steel | 0.50 | 0.34 |
| Left dial's carrier | spun steel | 0.42 | 0.40 |
| Tick rings | turned, grey | 0.16 | 0.36 |
| Number rings | turned, black lacquer | 0.085 | 0.42 |
| Right dial's cross | brushed dark titanium | 0.17, 0.20, 0.225 | 0.36 |
| Floors | gunmetal | 0.022 | 0.30 |
| Small dials | matt black paint | 0.03 | 0.60 |
| Hands | satin steel, white lacquer inlay | 0.88 | 0.34 |
