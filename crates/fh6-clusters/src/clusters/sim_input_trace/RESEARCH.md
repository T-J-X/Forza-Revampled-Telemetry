# SimInputTrace: research note

Build #31, catalog row 59, Motorsport category, Target `concept`, Race Dash family, views cockpit and hood. Pre-researched 2026-11-28 by the thread 'Research the upcoming dashes ahead' before this dash's own thread started. The dash thread checks every point at step 1 and extends it. Facts, maths and ideas only: the layout is designed on the Penpot board after LIBRARY DONE.

Labels: **Cited** means read from the linked source on 2026-11-28 (for open-source tools, from their published code). **Computed** means worked out here from cited or repo values, with the inputs and numbers shown (`python3 -I`). **Our reading** is a conclusion drawn for this dash, open to the direction check. "Unconfirmed" marks what step 1 must still check.

## 1. The benchmark

**Benchmark: the input-trace overlay that sim racers run over iRacing, measured on the open-source irdashies "Input" widget** (MIT licence, React and Canvas, iRacing plus Le Mans Ultimate beta). The closed tools (RaceLab "Input Telemetry", the overlay most seen on streams, [simracingcockpit.gg](https://simracingcockpit.gg/iracing-overlay-racelabapps/)) show the same object but publish no geometry; irdashies publishes its drawing code, so the visual review can measure against exact defaults. Two more open tools cross-check it: SimTrace (Rust, egui; ACC, AMS2, iRacing) and Marble Trace (Rust and Tauri; iRacing). MoTeC i2 is the professional reading of the same traces. **Our reading:** no single overlay owns the look; the genre's shared grammar below is what makes it recognisable, and irdashies is the measurable instance of it.

What makes the object recognisable (all **Cited** unless marked):

| # | Feature | Source |
|---|---|---|
| B1 | **One horizontal strip:** trace panel, then live pedal bars, then a large gear with speed under it, side by side. In the default layout the trace has flex weight 4 and every other element weight 1, so with bars and gear the trace takes 4/6 of the width. | irdashies `Input/layout.ts` (`weightOf`), `InputContainer.tsx`; [README "Input trace"](https://raw.githubusercontent.com/tariknz/irdashies/main/README.md) and its screenshot (ref 1) |
| B2 | **Newest sample at the right edge, history scrolls left.** SimTrace places each point by its timestamp ("so rendering stays correct" whatever the frame rate) over a window of 10 s by default. irdashies keeps a ring of samples instead (default 400, range 50 to 1000), one per telemetry update. | SimTrace `renderer/trace_graph.rs`, `config/settings.rs`; irdashies `InputTrace/inputTraceDrawing.ts` |
| B3 | **Colour code: throttle green, brake red, clutch blue, steering light grey.** irdashies uses its theme's green, red, blue and slate 300; VirtualCoach uses the same three pedal colours; SimTrace defaults throttle `#00FF00`, brake `#FF0000`, clutch `#AA44FF`; Le Mans Ultimate's own HUD puts "red and green bars" for brake and throttle beside the speedo. | irdashies `inputTraceDrawing.ts`; [VirtualCoach Inputs](https://vc-docs.pages.dev/overlays/inputs/); SimTrace settings; [LMU HUD guide](https://guide.lemansultimate.com/hc/en-gb/articles/13201287548687-Understanding-the-HUD-Heads-Up-Display) |
| B4 | **Throttle and brake share one 0 to 100% axis, overlaid.** irdashies maps every pedal to the same y scale (domain −0.05 to 1.05, so 0 and 100% sit just inside the frame). A data engineer prefers the same: overlaid "both [are] plotted at a larger scale", and "only one of them is going to be active at a time". | irdashies; [HP Academy, Braking technique](https://www.hpacademy.com/courses/professional-motorsport-data-analysis/braking-performance-braking-technique) 00:29 to 00:52 |
| B5 | **Steering is a line about the centre**, not from the floor: irdashies draws it at mid-height, full lock at the edges. | irdashies `steeringLine` |
| B6 | **A light grid:** dashed horizontals at 0, 25, 50, 75 and 100% (1 px, `#666`, dash 2/2) in irdashies; vertical lines every 2 s for a window over 5 s, every 1 s otherwise, in SimTrace. | irdashies `drawGrid`; SimTrace `draw_grid` |
| B7 | **Smooth, thick strokes:** 3 px default on a 400 × 100 logical canvas (range 1 to 10), drawn through a B-spline (`curveBasis`), so 1/255 steps never show as stairs. | irdashies |
| B8 | **Live bars beside the trace** in the order clutch, brake, throttle, each 1:4, its value in percent above it (grey at 0, white otherwise), filling from the bottom with a 50 ms ease-out. Marble Trace lights a bar's end stops "once a pedal is touched and when it is fully pressed". | irdashies `InputBar.tsx`; [Marble Trace README](https://raw.githubusercontent.com/mvoof/Marble-Trace/main/README.md) |
| B9 | **Assist activity painted onto the trace, not lamps:** irdashies draws ABS as a yellow stroke 1.67 times thicker over the brake trace, or a 30% yellow fill under it; SimTrace recolours brake segments `#00BBFF` while trail braking (steering above 5°) and `#FF44AA` for ABS while cornering, and flags TC in `#FFCC00`. | irdashies; SimTrace settings and `draw_brake_trace` |
| B10 | **Gear numbers on the time axis.** irdashies' Lap Trace prints the gear (5, 4, 3, 4) along the bottom at each change under a vertical cursor (ref 4). | irdashies README image `laptrace.png` |
| B11 | **The professional tool stacks the same channels.** MoTeC i2's Compare worksheet shows "speed, rpm, gear, brake, and throttle information in a number of line graphs", and the Driver worksheet adds "steer angle and longitudinal/lateral g forces". | [Coach Dave Academy, MoTeC in ACC](https://coachdaveacademy.com/tutorials/how-to-use-motec-data-in-assetto-corsa-competizione/) |

**Our reading, the recognisable core:** a dark strip in which a green line and a red area alternate along one baseline, a pale steering line wanders about the middle, the shapes slide left at constant speed, and the live pedal bars and a big gear sit at the right edge where the lines are born. That is the silhouette the review compares at thumbnail size.

## 2. Reference photos

| # | What it shows | Direct image URL | Source page |
|---|---|---|---|
| 1 | irdashies Input widget: trace with dashed grid, red brake, green throttle, grey steer; bars 100/26/49; gear 3 over 158 km/h; wheel | https://raw.githubusercontent.com/tariknz/irdashies/main/docs/assets/input.png | [irdashies README](https://raw.githubusercontent.com/tariknz/irdashies/main/README.md) |
| 2 | Marble Trace Input Trace: green and red arcs, white steer line, blue clutch on the floor, three bars with end stops, wheel with speed and gear | https://raw.githubusercontent.com/mvoof/Marble-Trace/main/site/assets/widgets/input-trace.png | [Marble Trace README](https://raw.githubusercontent.com/mvoof/Marble-Trace/main/README.md) |
| 3 | Marble Trace RPM Lights: a long row of square LEDs, green then amber, unlit grey | https://raw.githubusercontent.com/mvoof/Marble-Trace/main/site/assets/widgets/rpm-lights.png | same |
| 4 | irdashies Lap Trace: gear numbers on the distance axis, a vertical cursor, throttle and brake steps | https://raw.githubusercontent.com/tariknz/irdashies/main/docs/assets/laptrace.png | irdashies README |
| 5 | irdashies Shift Light widget | https://raw.githubusercontent.com/tariknz/irdashies/main/docs/assets/shiftlight.png | irdashies README |
| 6 | SimTrace demo (frame 150 of 300): brake turning cyan while trail braking, throttle blips during downshifts, brake by steer phase plot, bars and gear ring | https://raw.githubusercontent.com/rgracey/SimTrace/main/docs/media/SimTrace.gif | [SimTrace README](https://raw.githubusercontent.com/rgracey/SimTrace/main/README.md) |
| 7 | MoTeC i2 Compare and Driver worksheets in ACC (page figures) | page only | [Coach Dave Academy](https://coachdaveacademy.com/tutorials/how-to-use-motec-data-in-assetto-corsa-competizione/) |
| 8 | Le Mans Ultimate speedo with brake and throttle bars and three shift LEDs (page figure) | page only | [LMU HUD guide](https://guide.lemansultimate.com/hc/en-gb/articles/13201287548687-Understanding-the-HUD-Heads-Up-Display) |
| 9 | VirtualCoach input overlay: bright driver bars beside dark reference bars, steering ring | page only | [VirtualCoach Inputs](https://vc-docs.pages.dev/overlays/inputs/) |
| 10 | Brake trace phases on a real logger (video figure) | page only | [HP Academy, Braking technique](https://www.hpacademy.com/courses/professional-motorsport-data-analysis/braking-performance-braking-technique) |

Drive `references` folder: https://drive.google.com/drive/folders/1nN_hXAx0nuLtMF6kjJrl-rXeVRQM6wNA (refs 1 to 6 saved as image files, ref 6 as the extracted frame; refs 7 to 10 listed in `SOURCES.md` for the PC to capture).

## 3. How the real thing behaves, with motion notes

The benchmark is a logger, so its "states" are the shapes the driver writes into it. Everything below that is not cited is **Our reading** for this dash.

| State | What the overlays do (cited) | What SimInputTrace does |
|---|---|---|
| Start-up | irdashies fills its ring with zeros (steer at centre), so it opens on flat lines; it can hide until the car is on track. | The window opens empty: baseline, grid and labels only. Lines are born at the right edge as packets arrive; no invented history. LEDs dark. |
| Idle | Flat lines at 0, steer centred. | Same. No `COAST` at standstill (needs speed above about 5 m/s, a proposed threshold). The only motion is the scroll itself, which at idle carries nothing but grid lines: freeze the grid's scroll while speed is 0 and every input is 0, so an idle dash is still. |
| Cruise | Partial throttle is a wavy green line. | Same, at rank-4 luminance. |
| Pull to the limiter | Throttle pinned at the top; shift lights fill. | Throttle flat at 100%; the 16 LEDs fill left to right; the rev bar follows rpm; time at the limiter is hatched on the rev row (brief). |
| Limiter | Overlays may flash a background (irdashies' optional shift flash). | Only the LED row strobes, 10 Hz, 50% duty, release at most 50 ms (TOKENS `motion.limiterStrobe`); nothing in the trace window flashes. |
| Gear change | Lap Trace prints the gear at the change (B10). | A shift mark drops into the trace in the same frame (section 7). |
| Braking | Brake rises fast to a peak at "the beginning of the stop", bleeds off, then a second bleed "in proportion to the steering input" (trail braking); the gap after the throttle lift is coasting to minimise. SimTrace shows throttle blips on downshifts as narrow green spikes inside the brake area (ref 6). | Brake as a filled area so the build, peak and bleed read as a shape; the throttle-off to brake-on gap measured (section 7). |
| Drift and lateral G | Counter-steer shows as "steering input reverses direction" spikes. | The steer line crosses the centre; handbrake ticks on the baseline (after check C); optional longitudinal-G trace. |
| Reverse and neutral | Not described. | Gear `R` or `N`; traces continue; a shift mark is labelled `R` or `N`. |
| Shut-down, pause, rewind | FH6 sends no data "during menus, pauses, replays, rewinds, or after finishing a race" ([FH6 Data Out documentation](https://support.forza.net/hc/en-us/articles/51744149102611-Forza-Horizon-6-Data-Out-Documentation)), and the host hides the dash on a stale stream (AGENTS.md directive 9). | The time base stops with the stream. When packets return, a thin break mark is placed where the stream stopped and the lines are not joined across it (a rewind starts a new timeline). |

Motion rules (**Our reading**, from the brief and TOKENS): the scroll is the only continuous motion and runs at exactly 125 px/s, sub-pixel smooth at the render rate (section 4); LEDs use the shift-light token attack 0 ms and release at most 50 ms; the gear uses the token gear-change motion and is the only large moving element; shift marks appear in one frame with no animation of their own, since they already scroll.

## 4. The maths and the time base

The catalog has no maths row for this dash. Its model is the time base of the trace, and its unit tests can assert the numbers below without a GPU.

**FH6 sends a packet "at a rate equal to the game's frame rate"** (**Cited**, FH6 Data Out documentation). So neither the render frame nor the packet is a fixed clock, and the brief's "sampled once a frame into fixed ring buffers of 512 values" does not hold:

| Case | Samples in 8 s | Fits 512? |
|---|---|---|
| Game at 30 / 60 fps (packets) | 240 / 480 | yes |
| Game at 120 / 144 fps (packets) | 960 / 1152 | no |
| Render at 120 / 144 Hz (one sample a frame) | 960 / 1152 | no |

(**Computed**, samples = rate x 8.) A per-frame sampler also stretches or squeezes the time axis when the frame rate changes, which breaks "a fixed 125 px a second".

**Recommended time base (Computed):** resample onto a fixed grid of **64 Hz bins** (15.625 ms each). 512 bins hold exactly 8 s, and one bin is 1000 / 512 = 1.953125 px at 125 px/s. Each packet writes its bin (latest value wins; a bin with no packet repeats the previous one, which happens for 4 of every 64 bins at 60 fps). Bin index comes from the host's monotonic time `FrameInput.t`, not from `TimestampMS`, which "can overflow to 0" (**Cited**). The window is drawn at x = right edge − (t_now − t_bin) x 125, so it slides by fractions of a pixel every frame instead of stepping 1.95 px at 64 Hz.

**Catalog correction (brief and spec.md):** "sampled once a frame" should read "resampled by time into 64 Hz bins". For the hood, the brief's 1500 px window at the same 125 px/s spans 12 s = 768 bins, more than 512 (**Computed**): either the hood scrolls faster (1500 / 8 = 187.5 px/s, 2.93 px a bin) or the ring grows to 1024 bins (6 channels x 1024 x 4 bytes = 24,576 bytes, still fixed and allocation-free). Recommended: one 1024-bin ring and the same 125 px/s in both views, so the motion is identical (open question 2).

Other values for tests (**Computed**):
- Pedal bytes are 0 to 255 and steer −127 to 127 (**Cited**, FH6 doc). One pedal step is 170 / 255 = 0.667 px in the 170 px window (0.43 px in the 110 px hood window); one steer step 85 / 127 = 0.669 px. The bytes never stair-step visibly, so no spline is needed for smoothness; a straight segment per bin is honest.
- LED row: 16 caps of 32 px on 780 px gives a pitch of (780 − 32) / 15 = 49.867 px and gaps of 17.867 px. The row meets `shiftRowSpanMinPx` 720 and the strip stays under `strobeStripMaxPx` 42.
- LED thresholds, if spread evenly from the stage-1 share (0.75) to the shift point (`shift_pct` 0.97 x max rpm): step = 0.25 x 0.97 x max / 15. Max 7,000: first LED 5,092, shift 6,790, step 113.2 rpm. Max 12,000: 8,730 to 11,640, step 194.0. Diesel 4,500: 3,274 to 4,365, step 72.8, which is smaller than the 120 rpm off-hysteresis (ratio 1.65), so a falling pull holds an LED longer than a rising one: correct, not a bug (the AmgOneF1 note found the same).
- Kit cost: one 128-point polyline cost 0.36 ms (CLUSTER_PROMPT, "Long paths"). Three naive 512-point polylines would cost about 3 x 512 / 128 x 0.36 = 4.3 ms, fourteen times the brief's 0.3 ms estimate. Each trace is single-valued in x, so it is a true height field: brake as one thin column per bin from the baseline, throttle and steer as one short segment per bin pair (511 segments, each with a tiny bounding box) or chunks of 8 (64 chunks a trace). Measure both before anything else is built (brief).
- Coast gap: time from the last bin with throttle above 2% to the first with brake above 2% (2% is 5/255, proposed), in whole bins of 15.625 ms; a test feeds a 12-bin gap and expects 187.5 ms, shown rounded to 10 ms as `190 ms`.

## 5. Telemetry mapping

"Verified" = long-verified against the golden packets. "Decoded, check C" = decoded from the 88 fields, offset confirmed at check C (the real-game check at the PC).

| Visual part | Input (packet field) | Status | Transform |
|---|---|---|---|
| Throttle trace (solid 3 px line) | `accel` | verified | /255, binned at 64 Hz |
| Brake trace (filled area) | `brake` | verified | /255 |
| Steering trace (1.5 px line about the centre) | `steer` | verified | /127, clamp ±1; it is the input, not a wheel angle in degrees |
| Live pedal bars and steering tick at the right edge | `accel`, `brake`, `steer` | verified | latest packet, no smoothing beyond one packet (Gt7HoodPro uses a 30 ms tau for its steering dot) |
| Longitudinal-G fourth trace (optional) | `acceleration_z` | verified | /9.81, ±1.5 g on the half-height |
| 16 LEDs, rev bar, its numerals | `current_engine_rpm`, `engine_max_rpm`, `engine_idle_rpm` | verified | `Signals::shift_rpm`, per-gear landing rpm learned live (`[f32; 10]`) as the brief's per-gear thresholds |
| Limiter hatching on the rev row | rpm, max rpm | verified | on at rpm ≥ shift rpm, off 120 rpm under it (the shared tach rule) |
| Gear numeral and shift marks | `gear` | verified | `Gear` enum: 0 = R, 1 to 10, else N |
| Tabular speed | `speed_ms` | verified | display unit, 0.6 hysteresis |
| `COAST` on the baseline | `accel`, `brake`, `speed_ms` | verified | both pedals under 2% and speed above 5 m/s |
| Coast-gap figure | `accel`, `brake` | verified | section 4 |
| Trail-brake styling of the brake area | `brake`, `steer` | verified | brake above 2% while abs(steer) above 0.08 (about 10/127, proposed); SimTrace's 5° rule has no degrees here |
| Clutch trace | `clutch` | decoded, check C | /255; joins after check C (brief); unknown whether FH6's automatic clutch moves it |
| Handbrake ticks | `hand_brake` | decoded, check C | a tick where it exceeds 50% |
| `LOCK` overlay on the brake trace | `tire_slip_ratio_fl/fr` | decoded, check C | abs(ratio) > 1 (FH6 doc: "> 1.0 means loss of grip") while brake above 2% |
| `SPIN` overlay on the throttle trace | `tire_slip_ratio_rl/rr` (driven axle by `drivetrain_type`) | decoded, check C | abs(ratio) > 1 while throttle above 20% |
| Kerb ticks under the baseline | `wheel_on_rumble_strip_*` | decoded, check C | a short tick per bin with any wheel on a kerb |
| Torque, if a power row is ever added | `torque` | decoded, check C | fallback power x 60 / (2π rpm) |

### What the game cannot send
Each part of the benchmark that FH6 cannot drive, its **bold replacement** (recommended one marked R), never faked; anything modelled carries `MODEL`.

1. **The sims' ABS-active flag** (irdashies' yellow overlay, SimTrace's orange). FH6 has no ABS or TC flag. **R: `LOCK` painted on the brake area where a front tyre's slip ratio passes 1** (decoded, check C), drawn as a dotted edge rather than a colour so it reads without colour vision. Second: a `SPIN` dotted edge on the throttle line from the driven axle's slip ratio.
2. **Raw pedal input versus the sim's processed input** (irdashies option). FH6 sends one value per pedal. **R: drop it; the trace shows what FH6 sends.** Second: none needed.
3. **The coach or reference lap** (VirtualCoach's dark reference bars, MoTeC lap overlays). There is no reference lap in the packet. **R: in races only, a ghost of your previous lap**: the last lap's throttle and brake stored as bytes by distance into the lap (`distance_traveled`, `lap_number`, decoded, check C), a 2-minute lap at 64 Hz is 7,680 bins x 2 bytes, about 15 KB fixed; drawn dim and dashed behind the live lines, hidden in free roam. Second: **`normalized_ai_brake_difference`** as a thin tick row under the brake trace, showing early or late against the game's braking line (decoded; its meaning must be learned at check C before it is drawn, MODEL until then).
4. **Track position, corner names and distance axis** (MoTeC distance mode, irdashies corner feedback, SimTrace track strip). FH6 has no track ordinal. **R: kerb ticks from the rumble-strip flags** under the baseline, so corners announce themselves where the car touched them. Second: an **apex speed chip**, the minimum speed between a brake application and the next full throttle (Marble Trace shows entry, apex and exit speed chips), derived exactly from `speed_ms`.
5. **Steering angle in degrees and a drawn steering wheel** (irdashies wheel styles, Marble Trace silhouettes). `steer` is a normalised input with no lock angle. **R: a steering tick on a ±100% rail at the right edge, no degrees.** Second: if a wheel is wanted, it turns by a fixed 450° per full input, labelled MODEL.
6. **Brake pressure in bar** (MoTeC). Only pedal percent exists. **R: the brake axis is labelled percent.** No second needed.

**User-changeable parts** (the owner's wish for customisation, applied here; **Our reading**): trace colours through palette roles (throttle `go`, brake `warning`, steering `secondary`, clutch `primary` as proposed defaults); LED stage colours through `go`, `warning` and `shift`; trace weights fixed (they carry meaning); window length 4 / 8 / 12 s and the fourth trace on or off as `config.extra` settings; the numeral font through the swappable `display` font; the anodised edge finish fixed by the asset rule.

## 6. Edge cases

| Case | What the dash does |
|---|---|
| Max rpm 0 or tiny | LEDs and rev bar dark, numerals hidden; traces, gear and speed still run (they do not need rpm). |
| Idle near max | Stage thresholds clamp at or above idle + 1 step; if shift rpm ≤ idle, LEDs stay dark. |
| 12,000+ rpm and diesels at 4,500 | Scale from the car's max rpm; numerals every 1,000 (or 2,000 above 12,000); diesel step under the hysteresis is accepted (section 4). |
| EVs | One gear, so no shift marks: the trace window is unaffected. The rev bar shows motor rpm from the packet; no idle shoulder. |
| Reverse, neutral, gear above 10 | `R` and `N` glyphs; a byte above 10 decodes to N (the `Gear` rule); marks labelled the same. |
| mph and km/h, hp and kW | Speed in `Signals::unit`; no power figure on this dash. |
| Limiter bounce (about 50 rpm a frame) | LED hysteresis 120 rpm; limiter hatch keeps its state through the bounce; rev-bar digits do not exist, so no digit flicker. |
| Spikes and crashes (huge G) | The optional G trace clamps at ±1.5 g with a clipped cap; inputs cannot spike beyond 0 to 100%. |
| Airborne | Nothing special: inputs still trace; LOCK and SPIN can fire falsely in the air, so require `speed_ms` > 5 and any suspension compression above 0.05 (decoded, check C) before drawing them. |
| Stale, paused or rewound stream | Host hides the dash; the time base stops; on resume a break mark, no joined line (section 3). |
| Palette extremes, random palettes | Trace roles must stay apart: if throttle and brake roles fall within 60° of hue, fall back to style alone (solid line versus filled area), which already separates them. |
| Font swap | Gear and speed use the `display` font with a tabular-figures check; labels `THR`, `BRK`, `STR` stay in `text`. |
| Cockpit and hood | Cockpit per the brief; hood keeps the same scroll speed (section 4) and needs its own LED row (open question 3). |
| Reduced flash | The LED strobe becomes the 2 Hz breath; nothing else changes because nothing else flashes. |
| Colour-only cues and colour vision | Throttle solid 3 px line, brake filled area, steering 1.5 px line about the centre, clutch dashed (proposed), each labelled at the right edge (brief); LOCK and SPIN are dotted edges; trail braking is a hatch on the brake area, not SimTrace's recolour. |

## 7. Signature moments

**Limiter / shift strobe** (only the shift strip strobes: 10 Hz at 50% duty, 2 Hz breath in gentle mode):
- **L-A (recommended): sim-wheel fill, then the strobe, with the hatch as the steady cue.** The 16 LEDs fill left to right in three bands, `go`, then `warning`, then `shift` (the brief's green, red, blue; F1 rows run "green → red → blue/purple", **Cited** via `docs/design/RESEARCH.md` from evo India; the Race Dash `shift` default is violet `#B27CFF`). At shift rpm all 16 take `shift`; at the limiter the row strobes. The family's one steady limiter cue is the hatching that grows on the rev row in real time while the limiter holds, so the driver later reads how long they sat on it.
- L-B: outside-in fill onto the centre pair (the Race Dash family signature). It keeps the family line but loses the sim-wheel read that is this dash's point.

**Gear change:**
- **G-A (recommended): the shift mark** (brief). In the frame the gear changes, a 1 px vertical line drops through the trace window with the new gear's number above it (precedent: irdashies' Lap Trace, B10), then scrolls with the data. Upshift and downshift marks differ by a small notch at the top (up or down), not by colour.
- G-B: a **shift-quality notch**: the mark's foot carries a tick when the upshift came after the limiter (late) or before the first `shift` LED (early), derived from rpm at the change. It turns the window into the lap coach the brief describes, still steady and colourless.
- G-C: the gear numeral rolls (old out up, new in from below) on the token gear motion. Allowed for the hero gear only; the trace never animates.

**Coast gap** (the brief's `COAST`, sharpened by HP Academy's first braking phase): where the throttle leaves and the brake arrives, a thin bracket spans the gap on the baseline with its length, for example `190 ms`, then scrolls away. With overlap (left-foot braking) the bracket inverts and reads `OVERLAP`.

## 8. What it needs from the 4K library

The pre-build kit for this dash (PR #18 branch `claude/project-thread-ib67x9`, `tools/asset-forge/src/prebuild/kits.rs` "sim_input_trace", `assets/clusters/sim_input_trace/prebuild/manifest.json`):
- **Swatch `dark_anodised_carrier`** (Blender, 4096² seamless, with normal and rough/metal/height): the LED carrier and the trace window's frame edge.
- **Sprites `shift_led_32_off` (three keys: rest −135°, swing −160° and −110°) and `shift_led_32_on` (rest key only)**, 40 px at 1:1 with collar and cap: the 16 LEDs, tinted `go` / `warning` / `shift` by the kit. SimPitWall uses the same design.
- **Computed `antiglare_matte_grain`** (4096² master, Worley 22 px cells, luminance ±4%): labelled micro-grain over the screen face.

Shared parts to reuse: `assets/glass/blue_noise_128.png` (dither for the brake area's soft fill and the hatch); fonts already in `assets/fonts` (`saira-condensed`, `chakra-petch`, `titillium-web`).

Still needed:
- LIBRARY GAP: anodised frame-edge profile strip for the trace window, about 4096 × 64 seamless along its length, at the rest key and two light azimuths (Blender), so the window edge is rendered hardware rather than a vector line; the brief names it and the kit has only the flat swatch.
- LIBRARY GAP: one bespoke ComfyUI texture: a 4096² seamless macro of etched anti-glare cover glass (an organic sparkle pattern, SDXL plus refiner), because CLUSTER_PROMPT requires a visible bespoke ComfyUI asset and every kit item here is Blender or computed.
- LIBRARY GAP (only if `On` sprites need the swing keys like `Off`): `shift_led_32_on` at the two G-swing keys (Blender), since the manifest has the rest key only.

Layout-dependent (not gaps): the LED carrier bar and the trace window's housing, sized by the board.

## 9. Departures and open questions for the board

1. **Time base.** Resample by time into 64 Hz bins, not once a frame (section 4). Catalog and spec.md wording to fix.
2. **Hood window length.** Same 125 px/s with a 1024-bin ring (12 s shown), or 8 s at 187.5 px/s. Recommended the first.
3. **Hood shift strip.** The brief's hood view is "the trace window alone ... with gear and speed at its right end", which has no shift strip, yet the limiter rule needs one. Proposed: the 16-LED row above the 110 px window (the 400 px hood envelope fits it). Also check that gear (cap 150 minimum) and speed fit the 260 px left beside a 1500 px window in a 1760 px envelope.
4. **Trace colours.** The genre's green / red / blue / grey maps to `go` / `warning` / `primary` / `secondary`. `warning` is the tokens' red stage (`#FF2D3A`), so the brake area is the largest red surface on the dash: it must sit at rank-4 luminance (a translucent fill under a brighter edge) and never bloom (brief).
5. **No smoothing spline.** irdashies uses a B-spline; at 0.67 px per byte step a straight segment per bin is already smooth and shows the true data (Our reading).
6. **LED colour order.** Green, red, blue is the brief's and the F1 benchmark's; sim tools vary (Marble Trace defaults green then amber; Fanatec's app sets "the color of each LED"). Kept, with the palette roles. Count and banding (for example 6 / 6 / 4) to set on the board.
7. **Idle stillness.** Freeze the grid scroll at a standstill with no input, so an idle dash does not move.
8. **Assist overlays.** `LOCK` and `SPIN` come from slip ratio, not ABS or TC flags; they are labelled, dotted and wait for check C.
9. **Previous-lap ghost and AI-brake ticks** wait for check C and race mode; both are optional and dim.
10. **Telling it apart.** Against `SimPitWall` (g-g diagram, learned power curve, channel table: what the car does) this dash has no diagram, no table and no curve; its shift marks live in the trace, never on the rev bar, where SimPitWall puts its upshift marker. Against `RackFocus` (focal planes and defocus) nothing here blurs. Against `BoschDdu` (DDU housing, round gauge, beam) there is no dial. The thumbnail read is a wide horizontal strip of scrolling lines.
11. **Benchmark choice.** If step 1 can read RaceLab's input overlay from owner captures, compare it with irdashies and say whether the review should measure the more widely seen tool instead.

## 10. Sources

Benchmark tools (code and docs):
- irdashies README: https://raw.githubusercontent.com/tariknz/irdashies/main/README.md
- irdashies `inputTraceDrawing.ts`: https://raw.githubusercontent.com/tariknz/irdashies/main/src/frontend/components/Input/InputTrace/inputTraceDrawing.ts
- irdashies `InputBar.tsx`, `InputContainer.tsx`, `layout.ts`: https://raw.githubusercontent.com/tariknz/irdashies/main/src/frontend/components/Input/ (same folder)
- SimTrace README, `config/settings.rs`, `renderer/trace_graph.rs`: https://raw.githubusercontent.com/rgracey/SimTrace/main/README.md
- Marble Trace README: https://raw.githubusercontent.com/mvoof/Marble-Trace/main/README.md
- VirtualCoach Inputs: https://vc-docs.pages.dev/overlays/inputs/
- RaceLab overview: https://simracingcockpit.gg/iracing-overlay-racelabapps/

Sims and loggers:
- Le Mans Ultimate HUD guide: https://guide.lemansultimate.com/hc/en-gb/articles/13201287548687-Understanding-the-HUD-Heads-Up-Display
- Coach Dave Academy, MoTeC in ACC: https://coachdaveacademy.com/tutorials/how-to-use-motec-data-in-assetto-corsa-competizione/
- MoTeC i2 V1.1.4 Feature Guide (auto-centre time/distance graphs): https://www.motec.com.au/hessian/uploads/i2_V1_1_4_Feature_Guide_0d03b00fa8.pdf
- HP Academy, Braking technique: https://www.hpacademy.com/courses/professional-motorsport-data-analysis/braking-performance-braking-technique
- Fanatec, Steering input telemetry: https://www.fanatec.com/us/en/explorer/products/steering-wheel/steering-input-telemetry/
- Fanatec, Customizing RevLEDs: https://www.fanatec.com/uk/en/explorer/products/steering-wheel/customizing-revleds-for-fanatec-steering-wheels/

Telemetry:
- Forza Horizon 6 Data Out documentation: https://support.forza.net/hc/en-us/articles/51744149102611-Forza-Horizon-6-Data-Out-Documentation

Repo: `program/phases/07-cluster-factory/CATALOG.md` (brief, Motorsport row, Flash and telemetry), `CLUSTER_PROMPT.md` ("The bar", "Long paths"), `docs/design/families/race-dash.md`, `data/design_tokens.json` (`revStages`, `limiterStrobe`, `layout.zones`), `crates/fh6-kit/src/cluster.rs` (`Signals`, `Gear`, `shift_pct` 0.97), `crates/fh6-clusters/src/clusters/bosch_ddu/RESEARCH.md`, `docs/design/RESEARCH.md` (F1 LED order, evo India), PR #18 `PREBUILD.md` and `kits.rs`.

## 11. Step 1 finished ahead (orch-motorsport, 2026-12-01)

Done ahead of the dash thread by the Motorsport orchestrator, so the thread can start at the Penpot board, the assets and the code. Labels as at the top of this note; "Cited" here means read again on 2026-12-01. Nothing above this section was changed: where this section differs, this section wins.

### 11.1 What was checked and what was corrected

Each row is the claim, what the source says now, and the label.

| # | Claim in sections 1 to 10 | Checked against | Result |
|---|---|---|---|
| C1 | B1: trace weight 4, every other element 1 | irdashies `Input/layout.ts` | Confirmed. One addition: a steering ring has weight 2 (`if (id === 'steer' && steerIsRing) return 2`). **Cited** |
| C2 | B2: irdashies ring "default 400, range 50 to 1000" | `inputTraceDrawing.ts` | **Corrected.** Default 400 is right; the code clamps to 2 to 1000 (`MAX_TRACE_SAMPLES = 1000`, `Math.max(2, …)`). A 50 lower bound may exist in the settings UI; not read. **Cited** |
| C3 | B2: SimTrace places points by timestamp over 10 s | SimTrace `trace_graph.rs`, `settings.rs` | Confirmed: "x-coordinates are derived from timestamps so rendering stays correct even when poll intervals are uneven"; `window_seconds: 10.0`. **Cited** |
| C4 | B3: colours | irdashies, SimTrace `settings.rs` | Confirmed, with SimTrace's full defaults added: line width 2.0 px, background `#1A1A1A`, grid `#333333`, clutch `#AA44FF` (violet, not blue). **Cited** |
| C5 | B4, B5, B6, B7: shared y scale −0.05 to 1.05, steer about mid-height, grid 0/25/50/75/100% at 1 px `#666` dash 2/2, stroke 3 on 400 × 100, `curveBasis` | `inputTraceDrawing.ts` | Confirmed, all. **Cited** |
| C6 | B6: SimTrace verticals every 2 s over 5 s, else 1 s | `trace_graph.rs` | Confirmed (`if window_secs <= 5.0 { 1.0 } else { 2.0 }`); its horizontals are five even lines. **Cited** |
| C7 | Section 1 "Our reading" core: "a red area" | `inputTraceDrawing.ts` | **Corrected for attribution.** irdashies strokes the brake as a line (`this.stroke(this.brake, BRAKE_COLOR)`); an area is drawn only for ABS in `bar` mode, at `globalAlpha = 0.3`. The filled brake area is this dash's choice, taken from the logger view (ref 10), not from irdashies. **Cited** / **Our reading** |
| C8 | B8: bars clutch, brake, throttle; 1:4; grey at 0; 50 ms ease-out | `InputBar.tsx` | Confirmed (`aspectRatio: '1 / 4'`, `value === 0 ? 'text-gray-400' : 'text-white'`, `duration-50 ease-out`). **Cited** |
| C9 | B9: SimTrace ABS and trail-brake colours | `settings.rs`, `trace_graph.rs` | Confirmed and completed: normal `#FF0000`; trail braking `#00BBFF`; ABS in a straight line `#FFA500`; ABS while cornering `#FF44AA`; TC `#FFCC00`. "Braking" is brake > 0.01; "turning" is steering angle above `trail_brake_threshold` 5.0, documented as degrees. **Cited** |
| C10 | B8: Marble Trace end stops | Marble Trace README | Confirmed: the bars "light their end stops once a pedal is touched and when it is fully pressed"; speed chips for entry, apex and exit. The README gives no LED count or colours for RPM Lights ("configurable colour zones"). **Cited** |
| C11 | B11: MoTeC i2 Compare and Driver worksheets | Coach Dave Academy page | The Driver quote is confirmed ("steer angle and longitudinal/lateral g forces"). The Compare wording could not be read again: the site now shows automated clients a browser check. Keep it as cited on 2026-11-28, not re-read. **Cited** (partly) |
| C12 | Section 3: brake peaks "at the beginning of the stop"; bleed "in proportion to the steering input"; coasting to minimise; overlay "at a larger scale", "only one of them is going to be active at a time" | HP Academy lesson page text | Confirmed, all five. **Cited** |
| C13 | Section 4 and 5: FH6 packet rate equals frame rate; `TimestampMS` "Can overflow to 0 eventually"; inputs 0 to 255, steer −127 to 127; slip ratio "> 1.0 means loss of grip"; no data "during menus, pauses, replays, rewinds, or after finishing a race" | FH6 Data Out documentation, read through the help centre's article API (the HTML page returns 403 to fetchers) | Confirmed, all. `NormalizedAIBrakeDifference` is documented only as "(-127 to 127)", so its meaning stays a check-C item. **Cited** |
| C14 | B3 and ref 8: Le Mans Ultimate "red and green bars", three shift LEDs | LMU HUD guide text and its figure | Confirmed: "three "LEDs" at the top of the speed[o]"; "The red and green bars on the left of the speedo are the throttle and brake inputs". **Cited** |
| C15 | Ref 9: VirtualCoach bright driver bars beside dark reference bars | VirtualCoach Inputs page | Confirmed: "Bright colors represent the driver's data, while darker colors represent the reference data." **Cited** |
| C16 | Fanatec: per-LED colour | Fanatec RevLED article; ClubSport Formula V2.5 X product page | Confirmed: "Customize the color of each LED"; when no preset is loaded the app matches the car's colours and timing. The V2.5 has "RevLEDs with nine multi-colour LEDs" and two FlagLED bars of three. **Cited** |
| C17 | Catalog brief: "Fanatec and Simucube wheel LED rows" | Simucube Tahko GT-21 pages | **Corrected.** Simucube's own pages list no LEDs on the Tahko GT-21; no Simucube wheel LED row was found. Use Fanatec, MOZA and the sims' own wheels instead (11.4). **Cited** (absence) |
| C18 | Catalog pre-research line: "use PathRibbon" | `crates/fh6-clusters/src/common/ribbon.rs` | **Corrected.** `PathRibbon` is a fixed 129-point path (`RIBBON_POINTS`) built by `arch` or `squircle_rim`, filled to a fraction. It cannot hold a scrolling height field. The traces are chunked `Shape::Polyline` (lines) and `Shape::Polygon` (brake area), as `ValkyrieLmp1` does (11.5). **Our reading** from the code |
| C19 | Envelope | `data/design_tokens.json` `layout.cockpit` and `layout.hood` | **Added.** The cockpit envelope is x −720 to +720, y −320 to +240 about the anchor (not ±280); the hood envelope is x −880 to +880, y −220 to +180. All positions in 11.6 use these. **Cited** (repo) |

Still open from section 9 and not settled by sources: the Compare-worksheet wording (C11), the meaning of `NormalizedAIBrakeDifference`, whether FH6 moves `Clutch` with an automatic clutch, and the rumble-strip offsets. All four wait for check C at the PC.

Question 11 of section 9 (RaceLab): RaceLab publishes no geometry and no owner capture of it is on the PC. irdashies stays the benchmark; RaceLab is not measured. **Our reading**

### 11.2 Reference photos

All in `D:\FH6\dashes\sim_input_trace\research\references\`. Hashes are in `FETCHED.md`. Every file below was opened and looked at.

| File | Source | What it shows that the board needs |
|---|---|---|
| `01_irdashies_input_trace.png` (= `ref_01_…`) | irdashies README | Dashed grid of five lines; red brake line and green throttle line, both noisy; bars clutch 100 (blue), brake 26, throttle 49, values above; gear `3` over `158 km/h`. The trace is about two thirds of the strip. |
| `02_marble_trace_input_trace.png` (= `ref_02_…`) | Marble Trace README | Thick round-capped arcs; white steering line at mid-height; clutch as a blue line on the floor; three bars with lit end stops at top and bottom. |
| `03_marble_trace_rpm_lights.png` | Marble Trace README | 21 rounded square LEDs on one carrier: 7 green, 7 amber, 7 unlit grey in this capture. Unlit LEDs are visible but dim. |
| `04_irdashies_lap_trace.png` (= `ref_04_…`) | irdashies README | Gear numbers `5 4 3 4` printed along the bottom axis at each change, a white vertical cursor, throttle and brake as steps. The precedent for the shift mark. |
| `05_irdashies_shift_light.png` (= `ref_05_…`) | irdashies README | A single green `SHIFT` box with glow. What this dash does not do: one lamp, a word, a glow. |
| `06_simtrace_demo_frame.png` (frame of `ref_06_….gif`) | SimTrace README | Brake line turning cyan while trail braking; four narrow green throttle blips inside the brake phase (downshifts); clutch violet along the top; gear `1` in a ring with speed. |
| `ref_08_lmu_hud.png` (new) | LMU HUD guide figure, 3840 × 2160 | In-car view: the Peugeot wheel's LED arc (about ten round LEDs, the first five lit green, the rest unlit grey dots on black); the HUD speedo with gear `3` over `179 KPH`, a green input arc on its left and a red stage arc at its top. A real 4K reference for how a sim LED row reads over a cockpit. |
| `ref_09_virtualcoach_inputs_1.webp`, `ref_09b_virtualcoach_inputs_2.webp` (new) | VirtualCoach Inputs page | Driver bar bright beside the coach's dark bar for each pedal; gear and speed shown twice (driver, coach); a short yellow steering arc. Tiny (205 × 204). |
| `ref_10_hpacademy_braking_video_poster.jpg` (new) | HP Academy lesson page (og:image) | The logger reading of one braking event: speed line on top; throttle drops to zero, brake rises to an early peak and bleeds off, four throttle blips inside the brake phase, a coast gap, then throttle returns. Exactly the shape the shift mark and coast bracket annotate. |

Row 7 (MoTeC worksheets, Coach Dave) is still to capture by hand: the site blocks automated fetches and its figures load lazily.

`03_marble_trace_rpm_lights.png` was logged as failed in passes 1 and 2 for being small; it is a good image (`FETCHED.md`, pass 3).

### 11.3 The 5-golden inspection (`docs/DESIGN_BAR.md` §1)

Files read: `tests/golden/images/BoschDdu_01` to `_04`, `Gt7HoodPro_hood_01` to `_04`, `LiquidGlass_02_mid_cruise`, `PorscheAnalog_02_mid_cruise`, `RetroCyber_02_mid_cruise`. Yes or no means "this dash must match or beat it on this point".

**BoschDdu (Race Dash grid, the family sibling)**
- Strict grid with left and right label rules (`PEDALS`, `ENGINE`, `SPEED`): yes, match. SimInputTrace keeps one grid for gear, speed, bars and trace; labels sit on the same rule height.
- Tabular figures with right-aligned values (`104`, `5.6`, `8440`): yes, match.
- LED row behaviour: yes, beat. Its 03 state lights all top LEDs a pale lilac and its 04 state lights shoulders red and amber; the 16 caps here fill left to right in three bands and strobe only at the limiter.
- Housing: no, do not copy. The audit's finding holds in these files: the housing is a thin grey outline around black, with no carbon and no bevel. This dash has no DDU housing at all; its only hardware is the LED carrier and the trace window's frame edge, both rendered (`dark_anodised_carrier`, the frame-edge strip in 11.7).
- Unlit LEDs: no, do not copy. They are flat grey lozenges. Here unlit caps are the Blender `shift_led_32_off` sprite tinted dark (11.5, finding R3).
- Pedal bars as thin hatched strips with a value tick: no. The bars here are vertical, 1:4, with values above (B8).

**Gt7HoodPro (hood view)**
- Hood legibility on a light scene without a box: yes, match. The hood trace window gets a black backing at the scrim-free hood, like its plinth, and black keylines on figures.
- Speed and gear side by side with a hairline divider (`118 | 4`): yes, match in the cockpit; in the hood the column stacks gear over speed (11.6).
- Shift strip dark below its alert threshold: no, do not copy the fault the audit found. Its rev bar stays dark until the limiter (04 at 7,100 rpm shows nothing). Here the first LED lights at stage 1 (section 4: 75% of shift rpm) and the rev bar shows rpm at all times.
- Compact hardware pieces (BRK and THR bars with chrome ends): yes, beat. Here the bars are flat light on the screen, as an OLED's are, and only the carrier and frame edge are hardware.

**LiquidGlass (02)**
- True black between parts, nothing boxed: yes, match.
- A row of 16 unlit pills over a rev ribbon: yes, the same count. Tell it apart: these are round lens caps in a machined carrier, not glass pills, and there is no glass anywhere.

**PorscheAnalog (02)**
- Rendered metal depth that reads as an object: yes, match on the two hardware parts only (LED carrier, frame edge). Nothing else on this dash is a material.
- Dials: no. This dash has no dial.

**RetroCyber (02)**
- Vertical THR and BRK bar stacks beside the data: yes, match the idea (live bars beside the trace). Tell it apart: no segments, no scanlines, no VFD colour.
- Phosphor glow: no. Nothing on this dash glows but the lit LED caps.

### 11.4 Benchmark and the real hardware

Benchmark: **the irdashies Input widget** (MIT), confirmed as the one to measure against: its geometry is published (11.1), it matches the genre seen in SimTrace, Marble Trace, VirtualCoach and LMU, and RaceLab publishes nothing. **Our reading**

Sim LED rows, for the count and order (**Cited** unless marked):

| Hardware or tool | LEDs in the rev row | Colours |
|---|---|---|
| Fanatec ClubSport Steering Wheel Formula V2.5 (X) | 9 RevLEDs, plus 2 FlagLED bars of 3 | Multi-colour, set per LED in the Fanatec App or by the game's SDK profile |
| MOZA FSR2 Formula Wheel | 10 RGB LEDs (MOZA user manual spec table, as reported by search; the product page refused the fetch with 429) | Any colour, timing early / normal / late / custom in Pit House |
| LMU's in-game Peugeot 9X8 wheel (ref 8) | About 10 in the top arc (counted from the figure) | Green first in the capture |
| LMU HUD speedo | 3 "LEDs" at the top | Light "when it is time to change up gear" |
| Marble Trace RPM Lights (ref 3) | 21 | Green, then amber, in the capture; zones configurable |
| Simucube Tahko GT-21 | None listed | – |

**Our reading:** no wheel fixes 16, and every tool makes the colours configurable, so the brief's 16 stays (it meets `shiftRowSpanMinPx` 720 at a 32 px cap, section 4). Bands, proposed for the board: **6 `go` / 6 `warning` / 4 `shift`**, filling left to right as on Fanatec and MOZA rows (both fill from one end); at shift rpm all 16 take `shift`; at the limiter the row strobes (`Strobe::LIMITER`, 10 Hz, 50% duty).

### 11.5 Kit and prebuild reuse gate (pre-Penpot: KPR1 to KPR5)

- `KPR1`: yes. `assets/clusters/sim_input_trace/prebuild/manifest.json` read: `dark_anodised_carrier` (4096² Blender swatch + normal + rmh, master on Drive only), `shift_led_32_off` (40 × 40, keys `_0` rest, `_1` and `_2` swing), `shift_led_32_on` (rest key only), `antiglare_matte_grain` (4096² computed, master only). The sprites are in the repo at 1:1; swatch and grain must be downsized by the dash's recipe. `tools/asset-forge/src/recipes/sim_input_trace.rs` is an empty stub (`build` returns `Ok(())`).
- `KPR2`: yes. Kit mapping: traces as `Shape::Polyline` chunks (`sd_polyline`) and the brake area as `Shape::Polygon` chunks; LEDs as images through the kit's image paint; limiter strobe `fh6_kit::anim::Strobe::LIMITER` with `StrobeClock`; LED off-hysteresis 120 rpm and speed 0.6 with `anim::Hysteresis`; gear roll `Spring`/`Tween` from the tokens; colours from `Palette` roles; legibility backing for the hood window `pool.rs` (`Pool`, at most 6). Scene limits checked: `MAX_POINTS` 16,384 and `MAX_PAINTS` 2,048 (`crates/fh6-kit/src/scene.rs`). No optics, fluid, particles or mesh are needed.
- `KPR3`: yes, with departures. Reuse `common::hero_gear::HeroGear`, `common::speed::TabularSpeed`, `common::label::{micro_label, logo_zone}`, `common::tach::TachBar` (the Race Dash segmented bar: 45 segments, 5 px gaps, the `Ink` limiter cue) for the rev bar, `common::shift::LimiterCue::held()` for the seconds on the limiter that the hatch grows from, `housing::shown`, and `review::{ReviewState, STATES, sequence_frame}`. `review::RACE_PAGE` and `LapTracker` are not on this checkout (head `5fbe5a14`), so the previous-lap ghost has no shared tracker to reuse.
- `KPR4`: NOT ASSESSED (pre-cloud; no recipe yet). The hero library has what the two gaps need: `hero::mat::anodised` and `hero::part::Part::extrude` (with `bevel`) for the frame-edge strip, `hero::mat::led_cap` for any further LED keys, `hero::sdxl` for the anti-glare macro.
- `KPR5`: departures that need a line in the handover, with the reason:
  - D1. `common::ShiftLights` lights outside-in only (`pod_color`: "pods light outside-in"). This dash fills left to right (section 7, L-A), so it needs its own pod order. Reuse `ShiftLights`' level, strobe and reduced-flash logic by copying its rules, not its order, or add an order option to `ShiftLights` (shared code: ask the coordinator first).
  - D2. A trace ring. `ValkyrieLmp1` already has a private `Trace` (`clusters/valkyrie_lmp1/mod.rs`: 64 points sampled at a fixed period from `dt`, drawn in chunks of 8 with `Shape::Polyline`, a pedal at rest draws nothing). It is the same time base as section 4 at a smaller size. Build this dash's 1024-bin ring on that pattern; promoting it to `common/trace.rs` would touch a merged dash, so that is the coordinator's call.
  - D3. The limiter hatch on the rev row is new: `TachBar` has no hatch.
- Asset vetting at 1:1 (`KPR8`, early look; the full check is pre-cloud):
  - R1. The four LED sprites have clean alpha edges on black, a dark collar and a domed cap; no fringe seen at 8× zoom.
  - R2. The swing keys `_1` and `_2` move the cap's glint as intended.
  - R3. **Finding:** the `off` cap's albedo is a mid grey (sRGB about 155 of 255 at the cap's centre, about 0.33 relative luminance, before tint; **Computed** from the pixel). Drawn as is, 16 unlit caps would break the 0.20 static cap (`DESIGN_BAR.md` §4) and repeat BoschDdu's grey lozenges. The dash must tint unlit caps to at most 0.20 relative luminance (proposed: `ink` × 0.18) and check them with `visual-review static`.
  - R4. Only the `on` rest key exists; if the `off` caps swing with G and the lit ones do not, the row will look inconsistent. Either render the two `on` swing keys (the section 8 gap) or use the rest key for both states.

### 11.6 Board spec numbers

Coordinates are 4K px about the view's anchor, y down, at scale 1.0. Labels: **Cited** sources as above; **Computed** shown; the rest **Our reading**, for the board to confirm. Glyph widths are estimates from typical condensed advances (digit about 0.5 em, cap height about 0.7 em) and must be measured on the board with the real font.

**Time base and scroll (Computed, from section 4)**
- 64 Hz bins (15.625 ms); scroll 125 px/s in both views; 1.953125 px a bin; drawn at x = right edge − (t_now − t_bin) × 125, sub-pixel every frame.
- Cockpit window 1000 px = 8.0 s = 512 bins. Hood window 1440 px = 11.52 s = 738 bins. One ring of 1024 bins (16 s) serves both: 6 channels × 1024 × 4 bytes = 24,576 bytes.
- Draw cost plan: each channel in chunks of 8 bins, 64 chunks a channel in the cockpit, 93 in the hood. Throttle and steer as `Polyline` chunks, brake as `Polygon` chunks (top edge plus baseline), so about 192 shapes for three channels in the cockpit. Measure first (brief); the budget is 0.3 ms CPU for the dash (AGENTS.md directive 7).

**Channels (style first, colour second; must read without colour)**

| Channel | Style | Width (4K px) | Colour role | Benchmark |
|---|---|---|---|---|
| Throttle | solid line, round joins | 4 | `go` | irdashies 3 on 100 high (3% of height); 4 on 170 is 2.4%; the brief's 3 is 1.8% |
| Brake | filled area from the baseline, 30% alpha, under a 2 px solid top edge at 85% | 2 (edge) | `warning` | irdashies' ABS fill uses `globalAlpha = 0.3`; area form from the logger view (ref 10) |
| Steering | solid line about mid-height, full lock at the window's top and bottom | 2 | `secondary` at ink 0.55 | irdashies `steeringLine`; the brief's 1.5 px would alias on the panel's pixel grid |
| Clutch (after check C) | dashed line, 8 on / 6 off | 2 | `primary` | – |
| Longitudinal G (optional) | dotted line, 2 on / 6 off, ±1.5 g on the half-height | 2 | `ink` at 0.45 | – |
| Trail braking | 45° hatch inside the brake area, 2 px lines every 8 px | 2 | same as brake, 60% | SimTrace recolours; this dash uses a pattern instead |
| `LOCK` / `SPIN` (after check C) | dotted edge (2 on / 4 off) along the brake area's or throttle line's top | 3 | same as its trace | – |

A pedal at rest draws nothing: no red line lies on the baseline (ValkyrieLmp1's panel finding).

**Grid (static parts under the 0.20 cap)**
- Horizontals at 0, 25, 50, 75, 100%: dashed 4 on / 4 off, 1 px, `ink` at 0.13 relative luminance (irdashies `#666` is 0.13; dash 2/2 doubled for 200% DPI). Spacing 42.5 px in the cockpit (170 / 4), 27.5 px in the hood (110 / 4). **Computed**
- Verticals every 1 s (125 px), scrolling with the data; 8 in the cockpit, 11 or 12 in the hood. 1 px solid at 0.10. They freeze while the car stands still with no input (section 9, item 7).
- Baseline: 1 px solid at 0.20.

**LED row and rev bar**
- 16 caps of 32 px on 780 × 32: pitch 49.867 px, gaps 17.867 px (section 4, **Computed**); the 40 px sprite includes the collar.
- Bands 6 `go` / 6 `warning` / 4 `shift`, left to right; thresholds from stage 1 (0.75 × shift rpm) to shift rpm (`shift_pct` 0.97 × max), 120 rpm off-hysteresis; unlit caps at most 0.20 luminance.
- Rev bar: `TachBar`, 780 wide, 45 segments with 5 px gaps (cell 12.44 px, **Computed**: (780 − 44 × 5) / 45), 10 px high in the cockpit and 8 in the hood; numerals every 1,000 rpm (every 2,000 above 12,000).
- Limiter hatch: 45° lines, 2 px every 6 px, over the cells at or above shift rpm, growing right to left while `LimiterCue::held()` rises; steady, never flashing.

**Type (fonts in `assets/fonts`: Saira Condensed all weights, Chakra Petch, Titillium Web, Roboto Condensed)**

| Element | Face and weight | Cap (cockpit / hood) |
|---|---|---|
| Gear | Saira Condensed 800 (ExtraBold) | 200 / 150 (`gearCapMinPx` 150) |
| Speed | Saira Condensed 600, tabular | 100 / 84 (`z2_speed.capMinPx` 84) |
| Speed unit | Titillium Web 600 | 18 / 16 |
| Rev numerals | Saira Condensed 600, tabular | 16 / 14 |
| Shift-mark gear number | Saira Condensed 600 | 20 / 16 |
| Bar values (`0` to `100`) | Saira Condensed 600, tabular | 16 / 14 |
| Labels `THR` `BRK` `STR`, time labels, `COAST`, `190 ms` | Chakra Petch 500 | 14 / 12 (`minCapPx` 12) |
| Custom name in the logo zone | `wide` font | 18 (`logoZone.customName.capPx`) |

**Cockpit positions (envelope x −720 to +720, y −320 to +240)**

| Part | x | y | Size |
|---|---|---|---|
| LED row | −390 to +390 | −304 to −272 | 780 × 32 |
| Rev bar | −390 to +390 | −262 to −252 | 780 × 10 |
| Rev numerals | along the bar | −244 to −228 | cap 16 |
| Gear | centred on 0 (about −72 to +72) | −210 to −10 (baseline −10) | cap 200 (brief: (0, −110)) |
| Speed and unit | from +100 (about +100 to +345) | baseline −10 | cap 100; distance from gear well under 460 |
| Logo zone | −320 to −100 | −54 to −10 | wordmark 220 × 44 |
| Bar values | over each bar | +5 to +19 | cap 14 |
| Trace window | −500 to +500 | +25 to +195 | 1000 × 170 (brief) |
| Live bars | +516 to +630 (3 × 30, gaps 12) | +25 to +195 | 1:5.7 (taller than irdashies' 1:4 to match the window) |
| Labels under bars, time labels under window | under each | +203 to +217 | cap 14 |
| Steering tick rail | +516 to +630 | +225 to +231 | 114 × 6, a tick 4 × 14 |

Left margin x −720 to −500 beside the window stays empty. Nothing decorative.

**Hood positions (envelope x −880 to +880, y −220 to +180)**

The brief's 1500 px window leaves 260 px for gear, speed and the bars; gear (about 107 px wide at cap 150) and speed (about 162 px at cap 84) fit there only stacked, and the bars then have no room. So the hood window is 1440 px (**Computed** departure, for the board):

| Part | x | y | Size |
|---|---|---|---|
| LED row | −540 to +240 (centred on the window) | −206 to −174 | 780 × 32 |
| Rev bar | −540 to +240 | −164 to −156 | 780 × 8 |
| Rev numerals | along the bar | −150 to −136 | cap 14 |
| Bar labels | over each bar | −128 to −114 | cap 12 |
| Trace window | −870 to +570 | −110 to 0 | 1440 × 110, black `Pool` backing |
| Live bars | +582 to +642 (3 × 16, gaps 6) | −110 to 0 | 16 × 110 |
| Time labels | under the window | +10 to +24 | cap 12 |
| Gear | centred on +765 | −160 to −10 | cap 150 |
| Speed and unit | centred on +765 | +16 to +100, unit +110 to +126 | cap 84, unit 16 |

### 11.7 What the build thread can skip

- The web research for step 1: sources re-read, corrections in 11.1, benchmark named (11.4).
- Fetching the reference photos, except row 7 (MoTeC, by hand).
- The 5-golden inspection (11.3) and the pre-Penpot reuse gate KPR1 to KPR3 and KPR5 (11.5).
- Working out the time base, ring size, LED pitch, grid spacing, line styles, type sizes and positions (11.6).

### 11.8 What it still must do

- Post its thread introduction and run its own direction check (rules 12 and 13): this section is input, not a sign-off.
- Fix the brief's wording in its own commit only if the catalog owner agrees: "sampled once a frame" (section 4), "use PathRibbon" (C18), "Simucube" (C17), and the hood window 1440 (11.6).
- Measure the trace cost first: one 1000 × 170 window with three channels in 8-bin chunks, cockpit and hood, against the 0.3 ms dash share.
- Build the Penpot board from 11.6, measure the real glyph widths, and settle the 6 / 6 / 4 bands and line weights there.
- Decide D1 (LED order) and D2 (trace ring) with the coordinator if shared code would change.
- Library gaps still open (section 8): the anodised frame-edge strip (Blender, three light azimuths), the ComfyUI anti-glare macro (raw-material prompt only, `KPR9`), and the `on` swing keys or the rule to use the rest key for both (R4). Vet them at 1:1 (`KPR8`); tint the `off` caps to 0.20 or less (R3).
- Update the dash's row in `docs/TELEMETRY_USAGE_MATRIX.md` (now `rpm`, `max_rpm`, `gear`, `speed`) with `accel`, `brake`, `steer` and `acceleration_z` in the dash's commit.
- Check C at the PC before clutch, handbrake, `LOCK`, `SPIN`, kerb ticks or the AI-brake ticks are drawn.
- Capture ref 7 (MoTeC Compare and Driver worksheets) by hand.

## 12. Decisions of the dash's own chat (2026-12-16 to 2026-12-22)

Where this section differs from sections 1 to 11, this one wins. Boards r4, r5, r5.1 and the compact layout settled the drawing (Lead · Design, R0); this section holds what a board does not show.

### 12.1 The open questions of section 9

| # | Question | Decision |
|---|---|---|
| 1 | Time base | 64 Hz bins on the trace's own clock, fed by `dt`; each bin is interpolated between the two frames around it |
| 2 | Hood window | the ring of 1024 bins; 12 s at the same 125 px/s in a window of 1500 x 110 px |
| 3 | Hood rev device | no LED row: the same rule as the cockpit, 16 lenses set in the housing's rail at a pitch of 24.5 px. Gear cap 132 (118) and speed cap 66 stand at the right |
| 4 | Colours | throttle `go`; brake a dark fill under a 2 px `warning` edge; steering neutral |
| 5 | Spline | none: straight pieces from bin to bin |
| 6 | Colour bands | none: one build-up colour, white-hot at the shift, violet on the limiter with only the last lens strobing (rev-limiter law) |
| 7 | Idle | the clock stops after 1 s under 0.5 m/s with no pedal and the wheel straight; the second lines never move, because they belong to the glass |
| 8, 9 | `LOCK`, `SPIN`, the ghost, the game's own brake line | not in this version: they wait for check C in the real game |
| 10 | Telling it apart | only the numerals over the lenses stay on the scale and the housing is bead-blasted anodise without screws; SimPitWall keeps the full 0 to 8 rail in black titanium (Lead · Design, 2026-12-22) |
| 11 | Benchmark | irdashies. RaceLab publishes no geometry, so it is not measured |

### 12.2 Corrections

- Section 4: the window is inset by 7 px above and below, so one pedal step is 156 / 255 = 0.612 px in the cockpit and 96 / 255 = 0.376 px on the hood; one steering step is 78 / 127 = 0.614 px in the cockpit. **Computed**
- Sections 4, 9 and 11.6: the 16 round caps on 780 px at a pitch of 49.867 px are gone. The lenses stand 29 px apart in the cockpit, 24.5 px on the hood and 38 units in the compact layout.
- Section 4 has the grid scroll with the data. The printed labels `−8 s`, `−4 s` and `NOW` cannot move, so the second lines stand still under them (SimTrace also counts its verticals from the window's edge).
- Section 11.6 gives trail braking 45 degree stripes. See 12.3.

### 12.3 What a moving chart shows and a still board does not

- A stripe that crosses the direction of travel flickers. Its rate in one pixel is the chart speed divided by the stripes' distance along the travel: r5.1's limiter lane, 7 px at 45 degrees, 125 / 9.9 = 12.6 times a second; its trail braking, 9 px at 45 degrees, 125 / 12.7 = 9.8 times. **Computed**. Board r5.2 shades along the travel instead: two lines in the limiter lane, 3 px lines of the brake's own red in trail braking.
- Counted on 78 moving frames at 60 fps, in WCAG 2.3.1's words (pairs of opposing changes in a pixel in any one second, and the share of a 10 degree field with more than three; the limit is 25%). **Measured**

| Clip | r5.1's stripes: red pixels over 3 | r5.2: red | r5.2: all | r5.2: largest share of a field |
|---|---|---|---|---|
| Cockpit, limiter | 1,948 | 0 | 3,251 | 3.2% |
| Cockpit, trail braking | 7,153 | 0 | 5,091 | 5.7% |
| Cockpit, both pedals | 9 | 9 | 2,300 | 2.7% |
| Hood, limiter | 2,321 | 95 | 9,363 | 8.5% |
| Hood, trail braking | 4,252 | 0 | 4,049 | 4.6% |
| Hood, both pedals | 6 | 6 | 2,329 | 2.7% |
| Compact, limiter | not made | 0 | 437 | 0.5% |
| Compact, trail braking | not made | 0 | 3,786 | 4.4% |
| Compact, both pedals | not made | 27 | 2,914 | 3.4% |

  What is left over three a second is the last lens, which may strobe, and lines, blips and letters that pass a pixel.
- `visual-review flash` counts each line that passes as a flash, so on a scrolling chart its own number is not WCAG's.
- A stripe pattern that stands still while its area moves does not flicker, but it swims inside the shape. Lines along the travel do neither.
- A line of 1 px that scrolls at 2.08 px a frame lands on whole and half pixels in turn and pulses. Shift marks are 2 px wide at L 0.17, which carries the light of r5.1's 1.2 px at 0.28.
- irdashies and ISO 8855 count a left turn as positive, so a left turn goes up. FH6 documents `Steer` only as -127 to 127; that right is positive is assumed until check C. **Our reading**
- With two triggers the brake can come on before the throttle is up. The gap's bracket stands on the floor; the overlap's is turned over under the 100% line.

### 12.4 The logic (`trace.rs`, `revs.rs`)

- A break (a pause, a rewind, a camera change longer than a frame, `dt` of 0.09 s or more) leaves 6 empty bins, and the true length after a camera change; longer than 16 s empties the window. Nothing is measured across it. A change of `race_on` clears the trace.
- Neutral between two gears makes no shift mark. One lift is measured once.
- Throttle to brake within 0.5 s is a gap with its time, read to 10 ms. Longer is `COAST`, named after 0.15 s, or after 0.5 s when it began with a lift, so that a gap never shows the word first. Both pedals down for 4 bins (62 ms) is an overlap. **Our reading**
- The rev rule reads only `Signals`. The limiter's look follows the kit's `limiter_held`, its strobe `on_limiter` (Lead · Design, 2026-12-22). With `no_shift_cue` there is no build-up and no shift look (RL17).

- Trail braking is shaded by whole lines of the glass, cut where the brake's straight piece crosses their upper side, so that nothing shows above the edge line (`shade.rs`). The shading starts with the first bin that has both brake and steering and ends with the first that has not.
- The number over a pedal's bar: 0.25 s between two readings, 0 and 100 in their own frame, and an end value stays 0.34 s. A square wave of 1 to 30 Hz on the pedal then changes the number at most six times in any one second, three flashes, at 60, 120 and 144 frames a second. **Computed** (`reading.rs`)

### 12.5 Housing in the wheel delete

TJX drives in the cockpit view with no steering wheel, so nothing stands before this panel and the driver sees all of its case.

- **The object:** a race display's case, the kind that bolts to the column shroud. The reference is Bosch's own picture of the DDU 10 (`D:\FH6\dashes\bosch_ddu\research\references\ddu10_press.jpg`): a dark, matte, bead-blasted and hard-anodised frame round a black screen.
- **What this dash draws:** the 4 px rim, the rail that carries the rev rule, and the window and pedal frames. The face between them is `#000000`. No screws, no end cheeks (Lead · Design).
- **What stands round it** is the scrim's: the plate that covers the factory dials, with an opening for this panel. In a small binnacle the compact layout draws no rim at all, so that the scrim's opening is its frame (`D:\FH6\orchestrators\scrim\compact\COMPACT-BOX.md`).
- **On the hood** it floats on black with no scrim, so the rim closes the shape.
- With the housing switched off in the OSD the rim goes and the rail stays, because the rail is the rev display. Not built yet.

### 12.6 Kit and prebuild reuse gate, before the plates (KPR1, 4, 5, 8, 9; 2026-12-22)

This replaces the answers of 11.5 where the two differ. The other lines (KPR2, KPR3) still hold as written there.

- `KPR1`: yes. The four items of the prebuild kit were read again; the plates use none of them. The LED sprites are light grey 32 px caps, and the board has smoked ones of 22 x 22, 18.5 x 20 and 30 x 30 in a channel. The carrier swatch is an anodise with a clear coat, and the ruling is bead-blasted hard coat, matt. The anti-glare grain has no size on this screen: etched pits lie 5 to 30 µm apart and a pixel is 315 µm.
- `KPR4`: yes. The recipe builds its scenes from `hero::{Scene, Passes, frame, rig, mat, part, geom, texture}` and writes no scene code of its own. It adds three materials to the hero script (D6).
- `KPR5`: departures, each with its reason:
  - D1, D2: as in 11.5 (`revs.rs` stages the lenses from left to right; `trace.rs` keeps the paper). `line.rs` cuts a trace into pieces with whole pixel columns of their own, because ValkyrieLmp1's pieces of 8 with round ends thicken the line at each joint.
  - D3 is gone: the limiter lane is two lines and an outline, made of kit rectangles.
  - D4: `moulding`, `cast` and `frame_part` in the recipe. The hero library has no swept lip round a rounded opening, and no part with several openings. SimPitWall's beam needs a lipped edge too, so they are offered to Tools · Blender once these plates have passed.
  - D5: the caps' light is cut out of the render as sprites instead of being drawn with the kit's glow, so that it falls on the real collars and lips.
  - D6: the materials. `sit_hardcoat`: a metal whose colour, roughness and relief come from one neutral macro at a set size; the library's metals have only procedural grain. `sit_etched`: a cover glass with the small reflectance of an anti-reflection coating and no grain. `sit_light`: a lit cap, dimmer where it turns away, with the hot spot over its die, in one colour channel, so that one render holds three groups of light.
- `KPR8`: NOT ASSESSED. The look test and the plates have not run.
- `KPR9`: the prompts name only the raw material: yes. The raw tile at 1:1: NOT ASSESSED until the test has run.
- For KPR7 at the close: the four prebuild files stay in the repo unused; they belong to the shared kit.
