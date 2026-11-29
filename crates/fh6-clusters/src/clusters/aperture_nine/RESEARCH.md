# ApertureNine: research note

Build #53, catalog row 34, category Liquid Glass, Target `concept`, family Modern Digital 2027, view cockpit, new. Pre-researched 2026-11-28 by the thread 'Research the upcoming dashes ahead' before this dash's own thread started. The dash thread checks every point at step 1 and extends it. Facts, maths and ideas only: the layout is designed on the Penpot board after LIBRARY DONE. Labels: **Cited** means read from the linked source on 2026-11-28; **Computed** means worked out here with numpy (`python3 -I`) from the stated inputs, with the numbers shown; **Our reading** means a judgement or proposal of this note, not a fact from a source. Anything not confirmed is marked **unconfirmed** with what step 1 must check.

Telemetry is written for the 88-field decoder (main 60c99c9). The glass rule and `docs/specs/optics.md` bind the lens elements; the blades are black metal (category note).

## 1. The benchmark

**The benchmark is the iris of the Canon RF15-35mm F2.8 L IS USM**, seen through its front element: nine curved blades that Canon specifies as a "circular aperture", photographed face-on through the glass (photo 1 in §2). It is a current production lens whose maker states the blade count and the rounded design, and a free-licence photo shows exactly the view the dash draws: dark blades read through a large, curved, coated front element.

| # | What makes it recognisable | Label and source |
|---|---|---|
| B1 | "No. of Diaphragm Blades 9 (circular aperture)"; 16 elements in 12 groups; 82 mm filter; marketed September 2019. | **Cited**, [Canon Camera Museum](https://global.canon/en/c-museum/product/rf484.html) |
| B2 | Wide open, the opening is round whatever the blade count: "at maximum aperture, the aperture blades on both form a circular shape"; stopped down, "the aperture blades create corners". | **Cited**, [Canon Snapshot](https://snapshot.canon-asia.com/article/eng/lens-faq-what-are-aperture-blades-how-do-they-influence-my-photos) |
| B3 | Wide open the blades are "recessed into the sides of the lens, allowing the interior edge of the lens barrel to effectively become the iris". Straight blades give a polygon, "curved blades improve the roundness". | **Cited**, [Wikipedia, Diaphragm (optics)](https://en.wikipedia.org/wiki/Diaphragm_(optics)) |
| B4 | An odd blade count gives twice as many diffraction spikes: nine blades make an 18-point sunstar. | **Cited**, Wikipedia (above) and Canon Snapshot (above) |
| B5 | What the eye sees is not the stop itself but the entrance pupil, "the optical image of the physical aperture, as 'seen' through the optical elements in front of the stop", usually a virtual image behind the first surface; the f-number is defined on its diameter, N = f / EN. | **Cited**, [Wikipedia, Entrance pupil](https://en.wikipedia.org/wiki/Entrance_pupil) |
| B6 | The coated front glass shows faint coloured reflections: Zeiss describes T*-coated lenses as showing "a slightly purple or green color"; a single MgF2 layer leaves about 1.3% on BK7, seven or more layers 0.1 to 0.2%; uncoated glass about 4 to 10%. | **Cited**, [Zeiss, Blahnik and Voelker 2016](https://lenspire.zeiss.com/photo/app/uploads/2022/02/technical-article-about-the-reduction-of-reflections-for-camera-lenses.pdf) |
| B7 | The blades are thin metal; manual lenses use "boomerang-shaped" blades and auto-diaphragm lenses "sickle blade-shaped" ones, assembled by hand, each tucked under its neighbour. | **Cited**, [Cosina](https://www.cosina.co.jp/news/diaphragm-blade-design-and-assembly/) |
| B8 | The polygon turns a few degrees as it closes, because each blade swings on its own pin. | **Our reading** from the pivot geometry (§4.3) and the iris animation (photo 10); step 1 confirms on photo 5 |

**Catalog references checked.**
- "Leica Summilux 9-blade iris diaphragms": the current Summilux-M 50 f/1.4 ASPH. lists "Number of aperture blades 11" (**Cited**, [Leica spec](https://leica-camera.com/en-int/photography/lenses/m/leica-summilux-m-50-f14-asph-black/technical-specification)). The References line should name a lens that really has nine blades; the Canon above, or the NIKKOR Z 85mm f/1.8 S, "9 (rounded diaphragm opening)" (**Cited**, [Nikon](https://imaging.nikon.com/lineup/lens/z-mount/z_85mmf18s/)). Older Summilux versions: **unconfirmed**.
- Zeiss Otus 1.4/55: its datasheet does not state a blade count (**Cited**, [Zeiss datasheet](https://www.zeiss.com/content/dam/consumer-products/downloads/photography/datasheets/en/otus-lenses/datasheet-zeiss-otus-1455.pdf)); not used.
- Hasselblad leaf shutters: a leaf shutter sits "within a lens assembly" and opens its leaves fully for the exposure time, then shuts (**Cited**, [Wikipedia, Shutter](https://en.wikipedia.org/wiki/Shutter_(photography))). It is a different mechanism from the iris; the brief uses it only as a metaphor for the upshift snap, which is fine.
- Gossen Lunasix exposure meter and the textbooks named in this thread's task (Kingslake, Smith): not read; **unconfirmed**. Wikipedia cites Kingslake's *A History of the Photographic Lens* (1989) for the iris's history.

**A better target?** No. A real nine-blade rounded iris seen through real front glass is exactly this dash. Photo 2 (RF 100mm Macro) is a second view with a flatter front element if photo 1's strong dome hides the blades.

## 2. Reference photos

| # | What it shows | Direct image URL | Source page |
|---|---|---|---|
| 1 | BENCHMARK: RF15-35mm F2.8 L front element and nine blades | https://upload.wikimedia.org/wikipedia/commons/f/fa/Canon_RF_15-35mm_F2.8L_IS_USM_front_element_and_aperture_blades.jpg | [Commons](https://commons.wikimedia.org/wiki/File:Canon_RF_15-35mm_F2.8L_IS_USM_front_element_and_aperture_blades.jpg) |
| 2 | RF 100mm F2.8L Macro front element and blades | https://upload.wikimedia.org/wikipedia/commons/e/ef/Canon_RF_100mm_F2.8L_Macro_IS_USM_front_element_and_aperture_blades.jpg | [Commons](https://commons.wikimedia.org/wiki/File:Canon_RF_100mm_F2.8L_Macro_IS_USM_front_element_and_aperture_blades.jpg) |
| 3 | EF-M 32mm f/1.4 blades, macro (overlap, edge finish) | https://upload.wikimedia.org/wikipedia/commons/b/be/Canon_EF-M_32mm_F1.4_STM_lens-aperture_blades_PNr%C2%B00803.jpg | [Commons](https://commons.wikimedia.org/wiki/File:Canon_EF-M_32mm_F1.4_STM_lens-aperture_blades_PNr%C2%B00803.jpg) |
| 4 | Hasselblad L3D-100c blades face-on | https://upload.wikimedia.org/wikipedia/commons/d/d5/Hasselblad_L3D-100c_-_aperture_ar_1to1_PNr%C2%B01261.jpg | [Commons](https://commons.wikimedia.org/wiki/File:Hasselblad_L3D-100c_-_aperture_ar_1to1_PNr%C2%B01261.jpg) |
| 5 | Hasselblad L3D-100c iris closing f/2 to f/22 and back (video) | https://upload.wikimedia.org/wikipedia/commons/0/0d/Hasselblad_L3D-100c_-_aperture_VNr%C2%B00011.webm | [Commons](https://commons.wikimedia.org/wiki/File:Hasselblad_L3D-100c_-_aperture_VNr%C2%B00011.webm) |
| 6 | Minolta 50mm f/1.4 at every stop | https://upload.wikimedia.org/wikipedia/commons/b/bc/16_minolta_50mm.jpg | [Commons](https://commons.wikimedia.org/wiki/File:16_minolta_50mm.jpg) |
| 7 | One lens at several stops | https://upload.wikimedia.org/wikipedia/commons/d/d7/Apertures.jpg | [Commons](https://commons.wikimedia.org/wiki/File:Apertures.jpg) |
| 8 | Five straight blades, a hard pentagon (the look to avoid) | https://upload.wikimedia.org/wikipedia/commons/8/8a/Aperture_in_Canon_50mm_f1.8_II_lens.jpg | [Commons](https://commons.wikimedia.org/wiki/File:Aperture_in_Canon_50mm_f1.8_II_lens.jpg) |
| 9 | Pentacon 135mm, 15 blades | https://upload.wikimedia.org/wikipedia/commons/8/8c/Prntacon-lens-diaphragm.jpg | [Commons](https://commons.wikimedia.org/wiki/File:Prntacon-lens-diaphragm.jpg) |
| 10 | Iris animation: blades on pins, polygon turning | https://upload.wikimedia.org/wikipedia/commons/4/48/Iris_Diaphragm.gif | [Commons](https://commons.wikimedia.org/wiki/File:Iris_Diaphragm.gif) |
| 11 | A lens at large and small aperture (the entrance pupil) | https://upload.wikimedia.org/wikipedia/commons/f/f8/Lenses_with_different_apertures.jpg | [Commons](https://commons.wikimedia.org/wiki/File:Lenses_with_different_apertures.jpg) |
| 12 | Entrance pupil diagram | https://upload.wikimedia.org/wikipedia/commons/0/03/Entrance_pupil_-_4%2C_2024-07-18.png | [Wikipedia](https://en.wikipedia.org/wiki/Entrance_pupil) |
| 13 | Laser beam through an iris (edges lit edge-on) | https://upload.wikimedia.org/wikipedia/commons/8/82/750nm_laser_beam_passing_through_an_iris_diaphragm.gif | [Wikipedia](https://en.wikipedia.org/wiki/Diaphragm_(optics)) |
| 14 | Boomerang and sickle blades, hand assembly | page figures | [Cosina](https://www.cosina.co.jp/news/diaphragm-blade-design-and-assembly/) |
| 15 | Patent figures: control and aperture blades on pins | page figures | [US 3,055,282](https://patents.google.com/patent/US3055282A/en) |

Drive `references` folder: https://drive.google.com/drive/folders/1lh33kc6Uv7LRUsNQyqD6CoaoVQDBbzCp (inside `aperture_nine`, folder ID 1EyElb299-wefcuWdG5BEMBX9JNf3rNgQ). It holds `SOURCES.md` with all 15 entries; 13 have direct image URLs for the PC to fetch. No image bytes were saved from here.

## 3. How the real thing behaves, with motion notes

A camera iris has only two motions: the blades swing together on their pins, which changes the radius and turns the polygon slightly (§4.3), and that is all. Real timings were not found: Nikon says only that its "electromagnetic diaphragm mechanism provides accurate, stable aperture control" (**Cited**, Nikon above), and Leica's manual ring has "click-stop diaphragm with half-increment lock settings" (**Cited**, Leica above). Step 1 times photo 5 frame by frame (**unconfirmed**). The states below are **Our reading** of how a camera behaves, mapped to the car.

| State | Real camera | Dash proposal |
|---|---|---|
| Start-up | Lens wakes; on many bodies the iris sits wide open for the viewfinder | Blades start hidden behind the housing (opening = the fixed r 200 stop, B3), then swing in to the idle radius on `snap` over about 0.2 s; the front element's highlight materialises with its lensing turning up (Liquid Glass rule) |
| Idle | Wide open, round | r 200 (or the idle radius of §4.4), still: no motion when rpm is still |
| Cruise | Fixed stop | Radius follows rpm on the `ribbon` spring; polygon-ness grows only slowly (§4.1 table) |
| Pull to the limiter | Stopping down: corners appear | Corners sharpen from 0° to 14.1° turning per corner (§4.1); light-meter ladder pegged right |
| Limiter | n/a | Iris holds at r 128 and does not move (clamped); only the 15-pill crown strobes 10 Hz at 50% (2 Hz breath in gentle mode) |
| Gear change | n/a | Iris re-opens to the new rpm's radius on `snap` (§7) |
| Braking | n/a | Iris opens as rpm falls; ladder runs left in `warning` |
| Drift / lateral G | Light moves across the glass | `common::VirtualLight` azimuth −135° + 25° · clamp(g_lat / 1.5, −1, 1) (optics.md §7), so the front element's rim lines and the blade lobe slide round together |
| Reverse / neutral | n/a | Iris at idle radius; gear glyph `R` / `N` inside |
| Shut-down | Lens cap on | Blades swing in to the r 128 stop and the glass highlight fades with its lensing turned down; the gear stays last |

## 4. The maths

### 4.1 The catalog row, checked and recomputed
Row: the opening is the intersection of nine discs of radius R_b whose centres sit at distance e from the axis; inscribed radius R_b − e; stops between two radii = 2 log₂(r₁ / r₂).

**Computed** (90,001 directions, R_b = 200, disc centres at angles 40° · k):

| e | inscribed r | corner r | max / min | corner turn | area-equivalent r |
|---|---|---|---|---|---|
| 0 | 200.000 | 200.000 | 1.00000 | 0° | 200.000 |
| 8 | 192.000 | 192.464 | 1.00242 | 1.57° | 192.155 |
| 16 | 184.000 | 184.890 | 1.00484 | | 184.298 |
| 24 | 176.000 | 177.279 | 1.00727 | 4.70° | 176.428 |
| 32 | 168.000 | 169.630 | 1.00970 | | 168.545 |
| 40 | 160.000 | 161.944 | 1.01215 | | 160.650 |
| 48 | 152.000 | 154.220 | 1.01460 | 9.42° | 152.742 |
| 56 | 144.000 | 146.458 | 1.01707 | | 144.821 |
| 64 | 136.000 | 138.658 | 1.01955 | | 136.887 |
| 72 | 128.000 | 130.820 | 1.02203 | 14.15° | 128.941 |

- Corner radius in closed form: r_c = −e cos 20° + √(R_b² − e² sin² 20°) = 130.8203 at e = 72. The row's 128.00 and 130.82 are right.
- Stops from r 200 to r 128 by radius: 2 log₂(200 / 128) = **1.2877**, so the row's 1.288 is right for circles. Counted by area (light passed, the definition of a stop, Canon Europe: each stop "halves the amount of light"), the e = 72 nonagon is slightly bigger than its inscribed circle and the true figure is **1.2666 stops**. The tests should name which one they assert.
- Corner turn is the angle between the two arcs' normals at a corner: 14.15° at e = 72, against 40° for a straight-sided nonagon. The opening reads as a softly cornered circle, which is what a rounded-blade lens looks like a stop or so down (photos 6 and 7).

### 4.2 Does "nine discs" match real curved blades?
Each real blade is a thin metal leaf on a pin, its inner edge a curve (B7, photo 15; the Agfa patent: blades pivot on fixed pins "parallel to the optical axis", driven through pin-and-slot links by a rotary ring, and "the stationary ring's inner diameter determines the size of the maximum aperture", **Cited**, [US 3,055,282](https://patents.google.com/patent/US3055282A/en)). The patent does not give the edge's radius; that the edge is a circular arc is **Our reading** for a "circular aperture" blade, to be checked on photo 3.

- **Stopped down (arc centre across the axis from its blade): the model is exact.** A blade blocks what lies outside its arc's disc. When the centre is on the far side, the boundary of that disc is nearest the axis exactly in the blade's own direction, so in each blade's 40° sector its own arc binds and the intersection of all nine discs equals the real opening. **Computed:** the "each blade only in its own sector" opening and the full nine-disc intersection agree to 6 × 10⁻¹⁴ px for e = 24 and 72.
- **Opened beyond R_b (centre on the blade's side): the model fails.** The arc then bulges toward the axis at its ends, so blade tips, not arcs, form the edge, and an intersection of discs can never exceed R_b anyway (inscribed R_b − e ≤ R_b). Real lenses avoid this regime: wide open, the blades hide behind the fixed stop and the barrel forms the circle (B3, the patent).
- **So the model's honest range is r ≤ R_b**, round at exactly r = R_b and polygonal below it.

### 4.3 The pivot: e is not quite linear, and the polygon turns
With the arc centre on the axis wide open and the pin at radius R_p, a blade swing α moves the centre on a circle round the pin: e = 2 R_p sin(α / 2). The patent puts the housing at about 1.55 times the maximum-aperture radius (**Cited**, US 3,055,282). **Computed** with R_p = 310 (1.55 × 200, **Our reading** for the pin circle):

| e | 18 | 36 | 54 | 72 |
|---|---|---|---|---|
| blade swing α | 3.33° | 6.66° | 9.99° | 13.34° |
| polygon azimuth turn from −90° | 1.66° | 3.33° | 5.00° | 6.67° |

e = R_p α is within 0.24% of the exact value at 13.34°, so "linear in rpm" is a fair MODEL. A real iris closing from wide open to r 128 turns its polygon by α / 2 = 6.67°. That is the real motion; the brief's "blade 1's tip points to the current rpm on a fixed 300° ring" needs the whole iris body to spin through 300°, which no camera iris does (see §9, item 2).

### 4.4 The contradiction: round at idle or round at shift?
The row says the iris is "an exact circle only at e = 0, so R_b is the radius the brief wants round", and its numbers use R_b = 200, which is round at **idle**. The brief's signature says the nine edges "close into one perfect circle" at the **shift** rpm, at r 128. Both cannot hold: with R_b = 200, r 128 is the most polygonal moment of the travel (max/min 1.022, corners turning 14.15°). With R_b = 128, the blades can form no opening larger than 128 (§4.2), so r 200 at idle would have to be the fixed stop with the blades hidden.

Real lenses are designed round at a chosen point and kept near-round for a range after it: Canon and Sony call it "circular aperture" (Sony: "A perfect or nearly perfect circular diaphragm design", **Cited**, [B&H Sony glossary](https://www.bhphotovideo.com/explora/sony-lens-glossary)), Nikon "rounded diaphragm opening" (**Cited**, Nikon above). The often-quoted "round to about two stops down" was not found on a maker page (**unconfirmed**). Options:

| Option | Geometry | At idle | At shift | Honest? |
|---|---|---|---|---|
| **A (recommended)** | R_b = 200, e = 72 · (rpm − idle) / (shift − idle) | exact circle r 200 | rounded nonagon, inscribed **exactly** 128.00, corners 130.82 | Yes: how every real lens behaves (B2, B3) |
| B | R_b = 128, fixed stop r 200, blades enter from behind it | circle of the stop, blade tips intruding as rpm rises | exact circle r 128 | Partly: the entry regime is blade tips (§4.2), a scalloped nine-lobed edge (max/min 1.035 at r 200 if each arc ends at its sector, **Computed**), which no real lens shows and which reads like `VisionPetals` |
| C | R_b = 164, round at mid-travel | n/a: needs the stop at 200 again | max/min 1.0134 | Same tip problem above 164; no gain |

**Recommendation (Our reading): keep option A and reword the signature.** The exact event at the shift rpm is not a circle but a tangency: the nine flats touch the r 128 circle at the same instant, and R_b − e = 128.00 exactly. Etch that circle as a hairline on the back face of the front element (a printed glass part, not a painted rim on the outline) and light the nine touch points: "nine edges kiss the shift ring". The catalog row and the brief's Signature line need fixing to say this (lead reports it).

### 4.5 The glass in front: the entrance pupil
Lens elements in front of the stop make a magnified or reduced virtual image of it, the entrance pupil (B5). The kit already has this: the contact magnifier of optics.md §4 (`Profile::magnifier(radius, m, n)`), under which content at x appears at c + m(x − c). **Our reading:** one round sapphire front element over the whole iris, about ×1.1 to ×1.2 (the pilot's gear dome is 1.133 by the same law). Then the iris is drawn at r / m in the content plane so it appears at the radii above, the bevel bends the housing and blade rims inwards at the element's edge, and the studio's dark-field rim lines (optics.md §7) draw the element. The gear glyph is drawn after the glass, above it, so it stays undistorted (parallax 0 in the brief). **Computed:** at ×1.15 the r 128 stop is drawn at 111.3 and r 200 at 173.9.

**Coating.** A real front element is multi-coated (B6). optics.md §9 gives one quarter-wave MgF2 layer: on sapphire a faint violet `#9E51FF` at about a tenth of the uncoated reflection, and the Liquid Glass family is uncoated because coating removes the reflections that make it read as glass. This dash is Modern Digital in the Liquid Glass category, so the choice is the board's (§9, item 4). Real multi-layer stacks need a transfer-matrix stack the kit lacks (§8).

**Ghosts.** Every pair of surfaces makes a ghost image; out of focus it "takes the shape of the iris stop" (**Cited**, Zeiss above). The usual two-reflection count is N(N − 1) / 2 for N surfaces: 496 for the RF15-35's 32 surfaces (**Computed**; the Zeiss formula should be re-read at step 1, the summary seen here was garbled).

**Tests to assert** (no GPU): inscribed(R_b, e) = R_b − e; corner(200, 72) = 130.8203; max/min(200, 72) = 1.02203; circle at e = 0; 2 log₂(200/128) = 1.28771 and the area count 1.26657; the nine-disc intersection equals the per-sector blade opening for e ≥ 0; the aperture never drops below 128 for any rpm ≥ shift; e = 2 R_p sin(α/2).

## 5. Telemetry mapping

| Visual part | Input (Signals / packet) | Status | Transform |
|---|---|---|---|
| Iris radius | `rpm`, `idle_rpm`, `shift_rpm` | verified (rpm, idle, max); shift_rpm = max_rpm × shift_pct (tokens 0.97, or the OSD's `ShiftPointPct`) | t = clamp((rpm − idle) / (shift − idle), 0, 1); e = 72 t; ribbon spring |
| Polygon turn | same t | derived | 6.67° · t (§4.3), plus whatever the board keeps of the 300° sweep |
| Ring index, pills | `rpm`, `max_rpm`, `shift_fraction` | verified | 300° ring scaled to the car's max rpm; 15 pills by shift fraction |
| Blade rim colour | rpm ≥ shift_rpm | verified | steady `shift` |
| Gear | `gear` | verified | glyph inside the aperture |
| Speed | `speed` (unit from config) | verified | tabular, cap 112 |
| Light-meter ladder | `g_long` (acceleration_z) | verified | right = acceleration in `go`, left = braking in `warning`, 0 at centre; hysteresis on the lit tick |
| Exposure-comp readout | `boost` (boost_psi) | verified | bar = psi × 0.0689476 ('+0.8 BAR' is 11.6 psi); shown only above 0 |
| Light azimuth, parallax | `g_lat` | verified | optics.md §7 light swing; gear 0, blades −2, ring −4 px |
| Film counter (proposal) | `fuel` | decoded, offset confirmed at check C | frames left = round(36 × fuel); no fallback, hide if fuel is 0 for every car |
| Depth-of-field brackets (proposal) | `rpm`, `gear`, `speed` | derived | the rpm the next gear lands at, rpm × (ratio n+1 / ratio n) from speed ÷ rpm learned live per gear into `[f32; 10]`; MODEL until learned |
| Focus distance scale (proposal) | `race_progress.distance_traveled` | decoded, offset confirmed at check C | slow odometer turn; fallback ∫ speed dt from the timestamp |

**What the game cannot send.** The benchmark is a lens, so what is missing is the lens's own data.
- **Focus distance (the engraved m / ft scale).** **Recommended:** the focus scale ring turns with distance travelled, a calm odometer at the rim (decoded; fallback from speed and timestamp). Second: it shows the current lap's distance so the scale resets each lap.
- **Depth-of-field scale (paired marks either side of the index that spread as you stop down).** **Recommended:** two brackets on the 300° ring that bracket the shift rpm and the rpm the next gear will land at, so the "zone of focus" is the gear's useful band (derived, MODEL until each gear is learned). Second: brackets that spread with |g_lat|.
- **Shutter speed and ISO (the exposure triangle).** **Recommended:** none; keep the brief's single exposure-compensation readout for boost so the figure stays quiet. Second: a shy `1/xx` shutter readout of current lap time digits (decoded race_progress).
- **Frame count (film cameras).** **Recommended:** the fuel film counter above, "24" frames left. Second: lap number as the frame number (decoded).
- **Zoom (focal length), AF/MF and stabiliser switches.** Recommended: drop them; no data maps to them honestly.

## 6. Edge cases

| Case | What the dash does |
|---|---|
| max_rpm 0 or tiny | Signals floors max at 1; if shift − idle < 100 rpm, hold the iris at idle radius and show the gear only |
| Idle near max | t uses (shift − idle) with a 100 rpm floor, so the iris never divides by zero; the ring still scales to max |
| 12,000+ rpm | ring numbering by the car's max (Barlow cap 34), thinned to every 2,000 if labels collide |
| Diesel (4,500) | same law; fewer ring labels |
| EV (single gear, no idle, odd rpm) | idle may be 0: t still works; DoF brackets hidden in a one-gear car |
| Reverse / neutral / gear > 10 | `R`, `N`; gear above 10 shows the number, learned table capped at 10 |
| mph and km/h, hp and kW | speed unit from config; power not shown |
| Limiter bounce (about 50 rpm a frame) | iris clamped at r 128 above shift, so it cannot shiver; ring index and pills on `fh6_kit::Hysteresis` |
| Spikes, crashes, huge G | g_long and g_lat clamped to ±1.5 g for ladder and light; spring rejects single-frame rpm spikes |
| Airborne | wheels spin up rpm: iris closes, which is true; no extra effect |
| Stale or paused stream | the app hides the dash |
| Palette extremes, random palettes | blades stay oledBlack; only rims, ring and pills take palette roles; gear keeps 7:1 on the black aperture |
| Font swap | gear must stay inside r 128 at cap 200: half-diagonal ≈119 px leaves 9 px; a wider font needs the cap reduced so the half-diagonal stays ≤ 120 |
| Reduced flash | pills breathe at 2 Hz; the 1-frame upshift rim flash is dropped |
| Colour-only cues, colour vision | shift state is also the tangency (nine lit points) and the clamp; ladder direction is position, not only `go` / `warning` |

## 7. Signature moments

**Limiter.** Only the 15-pill crown strobes: 10 Hz at 50% duty, a 2 Hz breath in gentle mode. The iris holds still at r 128 with steady `shift` rims.

**Shift point (resolving §4.4).**
1. **Recommended: "nine edges kiss".** At the shift rpm the nine flats touch the etched r 128 hairline at once (exact, R_b − e = 128.00); the nine touch points light as short `shift` arcs and stay lit while above shift. Grounded in the real geometry (§4.1).
2. **Sunstar.** At the shift rpm the travelling highlight on the front element shows a steady 18-point star, because nine blades give 18 spikes (B4). Steady, never strobed. Needs a diffraction model the kit lacks (§8).
3. **Brief's perfect circle**, only with option B (§4.4); not recommended.

**Gear change.**
1. **Recommended: shutter snap.** The iris re-opens to the new rpm's radius on the `snap` spring (T 0.102 s, ζ 1, no overshoot). The brief asks for the `ribbon` spring with "no overshoot", but ribbon is ζ 0.9 (`data/design_tokens.json`), which overshoots by 0.15% (**Computed**, e^(−πζ/√(1−ζ²))), so `snap` matches the brief's words. Keep the 1-frame 60% edge flash on the 1 px rims only (a single small flash, inside the WCAG 2.3.1 limit; dropped in reduced flash).
2. **Ghost sweep.** On the upshift one ghost chain of the key light crosses the front element; each ghost is a dim nonagon the shape of the current aperture (B6, Zeiss). Real lens behaviour; costs a ghost model (§8).
3. **Polygon turn.** The opening turns back by up to 6.67° as it re-opens (§4.3), the true mechanical cue, with no extra paint.

## 8. What it needs from the 4K library

**Its kit** (PR #18 branch `origin/claude/project-thread-ib67x9`, `kits.rs` and `assets/clusters/aperture_nine/prebuild/manifest.json`): one Blender swatch, `brushed_black_titanium_blade`, 4096 × 4096 seamless 16-bit sRGB with `_normal` and `_rmh`, material brushed metal colour (0.05, 0.05, 0.055) linear, aniso 0.85, roughness 0.3, clear coat 1.0 at 0.2, linear finish; for "the iris blades' anisotropic lobe (18% luminance at most)". Master in Drive `aperture_nine/prebuild/swatches/`. Real blades are thin black metal (B7) and photo 3 shows their finish: step 1 checks whether a linear brush direction suits a blade that turns (the brush should follow each blade, so the swatch is rotated per blade).

**Shared parts it can reuse:** the Liquid Glass pilot's `assets/clusters/liquid_glass/studio_env.png` (dark-field studio for the front element) and the kit's analytic studio as fallback; `Profile::magnifier` for the front element (optics.md §4); the fonts in `assets/fonts/` (Saira Condensed 600/800, Barlow Semi Condensed 600, Titillium Web 600); `common::VirtualLight`; `fh6_kit::Hysteresis`.

LIBRARY GAP: multi-layer anti-reflection coating (a transfer-matrix stack of 3 to 7 layers) in `docs/specs/optics.md` §9 and `fh6_kit::optics`; no size; needed if the board wants the real green / purple multicoat look of B6 rather than §9's single MgF2 layer; the dash thread adds it with the Zeiss source (Blahnik and Voelker 2016).
LIBRARY GAP: ghost reflections (two-reflection images shaped like the stop) in `docs/specs/optics.md`; no size; needed only for the ghost-sweep gear change (§7); the dash thread, source as above.
LIBRARY GAP: polygon-aperture diffraction star (2N spikes for odd N) in `docs/specs/optics.md`; a 512 × 512 computed sprite at most; needed only for the sunstar shift idea (§7); asset-forge computed map, source Wikipedia Diaphragm (optics) plus a Fraunhofer reference found at step 1.

The lens housing, ring and engraved scales are sized by the board, so they are not gaps.

## 9. Departures and open questions for the board

1. **Round at idle, tangency at shift** (§4.4, option A). The brief's "one perfect circle" at r 128 contradicts the catalog's own maths row (R_b = 200); the catalog row and Signature line need rewording.
2. **The 300° blade-tip pointer.** A camera iris turns only about 7° (§4.3). Either keep the brief's whole-iris spin (label it a design device, not iris physics) or use a real iris and point at rpm with a lit index on the ring. Our reading: the spin makes nine black blades sweep the periphery, the risk the brief itself names; the lit index is calmer.
3. **Blade finish.** Brief: black-anodised titanium with a brushed lobe. Real blades: thin blackened metal (B7). Keep the lobe ≤18% but check on photo 3 that it reads as a camera blade, not jewellery.
4. **Coated or uncoated front element** (§4.5): a real lens is coated; the Liquid Glass read needs reflections. Proposal: uncoated outer face, single-layer coated inner face, so the rim lines stay and a faint violet second reflection says "lens".
5. **Front element power** about ×1.15 (§4.5), gear above the glass.
6. **Housing size**: the patent's 1.55 × maximum-aperture radius gives a blade housing of about r 310, which with the 300° ring sets the board's footprint.
7. **References line**: replace "Leica Summilux 9-blade" (now 11 blades) with the Canon RF15-35mm F2.8 L or the NIKKOR Z 85mm f/1.8 S.
8. **Tell it apart from its siblings.** `VernierLoupe` is one lens sliding along a rail (a Cyclops); `SapphireMystery` is an invisible disc carrying floating hands; `LiquidGlass` is glass plates with travelling rim light; `VisionPetals` (Abstract) is overlapping clear-glass discs counting the gear. ApertureNine is the only one with opaque black metal under a single round lens, and its figure is a closing hole, not a moving piece of glass. Keep the blades black and the glass to one element.
9. **Family fit.** Modern Digital's signature is the "Apex lock" (fusion exactly at shift rpm); the tangency of option A is the same idea in this dash's own geometry.

## 10. Sources

**Makers**
- Canon Camera Museum, RF15-35mm F2.8 L IS USM: https://global.canon/en/c-museum/product/rf484.html
- Canon Europe, All about aperture: https://www.canon-europe.com/pro/infobank/aperture/index.html
- Canon Snapshot, Lens FAQ: https://snapshot.canon-asia.com/article/eng/lens-faq-what-are-aperture-blades-how-do-they-influence-my-photos
- Nikon, NIKKOR Z 85mm f/1.8 S: https://imaging.nikon.com/lineup/lens/z-mount/z_85mmf18s/
- Leica, Summilux-M 50 f/1.4 ASPH. specification: https://leica-camera.com/en-int/photography/lenses/m/leica-summilux-m-50-f14-asph-black/technical-specification
- Zeiss, Otus 1.4/55 datasheet: https://www.zeiss.com/content/dam/consumer-products/downloads/photography/datasheets/en/otus-lenses/datasheet-zeiss-otus-1455.pdf
- Zeiss, Blahnik and Voelker (2016), reduction of reflections: https://lenspire.zeiss.com/photo/app/uploads/2022/02/technical-article-about-the-reduction-of-reflections-for-camera-lenses.pdf
- Cosina, Diaphragm blade design and assembly: https://www.cosina.co.jp/news/diaphragm-blade-design-and-assembly/
- B&H, Sony lens glossary: https://www.bhphotovideo.com/explora/sony-lens-glossary

**Patents and references**
- US 3,055,282, Iris diaphragm (Agfa, 1962): https://patents.google.com/patent/US3055282A/en
- Wikipedia, Diaphragm (optics): https://en.wikipedia.org/wiki/Diaphragm_(optics)
- Wikipedia, Entrance pupil: https://en.wikipedia.org/wiki/Entrance_pupil
- Wikipedia, Shutter (photography): https://en.wikipedia.org/wiki/Shutter_(photography)
- Photos: the Wikimedia Commons pages in §2.

**Repo**
- `program/phases/07-cluster-factory/CATALOG.md` (brief, category, maths row), `docs/specs/optics.md` (§4 contact magnifier, §7 studio and light, §9 coating), `docs/design/families/modern-digital.md`, `docs/TELEMETRY_USAGE_MATRIX.md`, `crates/fh6-kit/src/cluster.rs` (`Signals`, shift_rpm), `data/design_tokens.json` (`motion.springs`), PR #18 `tools/asset-forge/src/prebuild/kits.rs` and `assets/clusters/aperture_nine/prebuild/manifest.json`, sibling notes in `vernier_loupe/` and `sapphire_mystery/`.
