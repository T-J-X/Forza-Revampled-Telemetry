# RattrapanteSector: research note

Build #61, catalog row 36, category Hypercar, Target `concept`, family Classic Analog, views cockpit and hood (new). Pre-researched 2026-11-28 by the thread 'Research the upcoming dashes ahead' before this dash's own thread started. The dash thread checks every point at step 1 and extends it. Facts, maths and ideas only: the layout is designed on the Penpot board after LIBRARY DONE.

**Labels.** **Cited** means the fact was read on the linked page on 2026-11-28. **Computed** means it was worked out with `python3`, inputs and numbers shown. **Our reading** is a conclusion or an idea for this dash, open to the direction check. "Unconfirmed" says what no source settled and what step 1 must check. No reference photo was viewed at full size in this pass (the WebFetch budget ran out and the browser reads text only), so every visual claim below rests on text sources; step 1 opens the photos of section 2. Telemetry is written for the 88-field decoder (main 60c99c9).

## 1. The benchmark

**The benchmark is the A. Lange & Söhne Double Split** (ref. 404.032, calibre L001.1, 2004): the first wristwatch with two split hands, and the clearest real example of what this dash draws, a running hand and a split hand in different metals that part, hold, and rejoin on a heart cam. The visual review measures the two hands, the batons and the catch-up against it.

### 1.1 What makes it recognisable

| # | Feature | Label and source |
|---|---|---|
| B1 | **Two hands on one centre, one above the other.** "Two hands seated on concentric arbors"; the chronograph hand on the outer tubular arbor, the rattrapante hand "superposed" on it, on the inner arbor. | Cited: [Lange, rattrapante mechanism](https://www.alange-soehne.com/eu-en/manufacture/art-of-watchmaking/double-tripple-rattrapante-mechanism) |
| B2 | **Two metals tell the hands apart.** The chronograph seconds hand is pink gold; the rattrapante hand is blued steel and "hovers over" it; the same pairing on the minute counter. The 2021 Triple Split keeps the idea: rhodiumed rattrapante hands over gold chronograph hands, "an ingenious material and colour concept" so each of ten hands has its function. | Cited: [Monochrome review](https://monochrome-watches.com/the-uber-chrono-the-a-lange-sohne-double-split-fully-reviewed/); [Lange press, Triple Split](https://press.alange-soehne.com/triple-split/) |
| B3 | **Dial:** solid silver (argenté), pink-gold applied stick (baton) markers, **double sticks at 12 and 6**, small seconds left, the double minute counters right, power reserve AB/AUF at 12, a sloping flange with a tachymeter scale. Dauphine hour and minute hands carry Super-LumiNova, applied "economical"; the chronograph hands carry none. | Cited: Monochrome review. Hand tails and counterweights unconfirmed: step 1 measures photo 1 |
| B4 | **Case and crystal:** 43.2 mm, 15.3 mm high, sapphire crystal front and back; rattrapante pusher at 10 o'clock. | Cited: Monochrome review |
| B5 | **Movement:** 465 parts in three layers, the "two towers" of the rattrapante; two column wheels, one for start/stop/reset, one for the rattrapante. | Cited: [Hairspring 404.032](https://hairspring.com/products/404-032-double-split); Monochrome review |

### 1.2 How the split hand is held and released (the real mechanism)

- **Running together.** A spring presses the rattrapante hammer (heart lever) against the flat of the rattrapante heart cam, which is fixed to the chronograph arbor; so the rattrapante wheel is dragged round with the chronograph and all hands start together. **Cited:** Lange.
- **Split.** The pusher advances the second column wheel one step; the **rattrapante clamp closes and immobilises the rattrapante centre wheel**, the split hand stops, the chronograph hand runs on. The clamp is "two pincers" on the split-seconds wheel, closed by a column wheel or, in IWC's Doppelchronograph, a switch cam; the hand stops "abruptly". **Cited:** Lange; [Revolution, IWC GST](https://revolutionwatch.com/available-in-the-shop-the-iwc-gst-chrono-rattrapante-and-how-it-works/).
- **The isolator.** While the split hand is held, the lever on the still-turning heart cam rubs and costs balance amplitude. Patek Philippe's CHR 29-535 PS has "a newly designed isolator" that "uncouples the split-seconds wheel from the chronograph wheel" while the split hand is immobilised, and a ruby roller between two flat heart-cam shoulders that keeps the two hands "precisely aligned as long as they are superposed"; SJX shows its "swan neck isolator spring". Lange does the same with patented disengagement wheels that lift the hammers off the cams. **Cited:** [WorldTempus, ref. 5370](https://en.worldtempus.com/article/watches/trends-and-style/patek-philippe-chronographe-a-rattrapante-reference-5370-19130.html); [SJX 5370P](https://watchesbysjx.com/2015/10/a-detailed-look-at-the-patek-philippe-ref-5370p-split-seconds-chronograph-review-original-photos-price.html); Lange.
- **Catch-up.** A second press opens the clamp and "the rattrapante hands instantly rejoin the chronograph hands" (Lange). The return lever is "under tension from a spring" and "will immediately leap back to the lowest point of resistance against the heart cam" (Revolution, IWC double chronographs). The heart cam turns a hand to its notch "either clockwise or anticlockwise, whichever is faster" (Lange); its log-spiral flanks make the acceleration peak at the hammer's fall and then decelerate "so the chronograph hand doesn't overshoot" (SJX reset explainer). **Cited:** [Lange](https://www.alange-soehne.com/eu-en/manufacture/art-of-watchmaking/double-tripple-rattrapante-mechanism); [Revolution 2018](https://revolutionwatch.com/marvels-engineering-iwcs-double-chronographs/); [SJX 2025](https://watchesbysjx.com/2025/02/chronograph-reset-mechanism-explained.html).
- **Our reading:** so the catch-up *is* driven by a spring, but a stiff one acting through a cam: it is a decelerating snap with no overshoot that the eye reads as instant. The duration of a real snap is **unconfirmed** (no source gives milliseconds); step 1 can time a slow-motion video of a rattrapante if one exists.

### 1.3 Siblings and other candidates
- **Patek Philippe 5370P** (black grand feu enamel, Breguet numerals, leaf hands with lume, congruent rhodiumed split hands, 41 mm, movement 7.1 mm). Its black dial suits the family's true-black face better, but its two seconds hands are the same colour, so it cannot teach the two-metal pairing. **Better target?** No; keep the Double Split as the benchmark and use the 5370P only for the black-dial look and the isolator photos (2 and 3).
- **Richard Mille RM 50-03** (2017, with McLaren): a split-seconds chronograph too, and the source for one material of this dash. Its case is thin-ply carbon: plies tens of microns thick, laid at changing angles and milled through, so the cut face shows wandering light and dark bands. The movement's main plate takes that material (board v4); the chapter track stays a plain satin black flange, as the watch itself prints its scale on one. **Viewed** in the browser on 2026-12-22, not downloaded: [photo](https://quillandpad.com/wp-content/uploads/2017/12/Richard-Mille-RM-50-03.jpg), [article](https://quillandpad.com/2017/12/10/richard-mille-rm-50-03-tourbillon-split-seconds-chronograph-ultralight-mclaren-f1-born-cutting-edge-science-revved-partnership/).
- **Distinct from siblings** (Our reading): `PaganiHorologerie` is two bright-metal dials in a crescent with a date window; `KoenigseggGyro` a counter-rotating ring and a pendulum G-meter; `BugattiTourbillon` a round dial with gear trains; `SapphireMystery` a floating hand in an invisible disc. Only this dash has a **fan, not a dial, and two hands that part and rejoin**. Keep it free of guilloché, gear trains and portholes, which belong to the others.

## 2. Reference photos

All URLs are in `SOURCES.md`. Content is from the pages' alt text and captions; none was viewed at full size.

| # | What it shows | Direct image URL | Source page |
|---|---|---|---|
| 1 | Double Split dial (product view) | https://img.alange-soehne.com/product-tile-5/6c14b5d411492017350f443aaa2247e56ee5f9a4.jpg | [Lange Double Split](https://alange-soehne.com/en/timepieces/double-split) |
| 2 | 5370P: the isolator, split-seconds wheel and one arm of the clamp | https://watchesbysjx.com/wp-content/uploads/2016/migrate/Patek-Philippe-Ref.-5370P-Split-Seconds-Chronograph-15.jpg | [SJX 5370P](https://watchesbysjx.com/2015/10/a-detailed-look-at-the-patek-philippe-ref-5370p-split-seconds-chronograph-review-original-photos-price.html) |
| 3 | 5370P: the split-seconds mechanism | https://watchesbysjx.com/wp-content/uploads/2016/migrate/Patek-Philippe-Ref.-5370P-Split-Seconds-Chronograph-20.jpg | same |
| 4 | Double Split, second product view | https://img.alange-soehne.com/product-tile-5/121811ee10172fa05768a01f18d0f7bace981fb6.jpg | Lange Double Split |
| 5 | L001.1 close-up | https://img.alange-soehne.com/cinemascope-1/6667a281ecae1a4e6dea8cb1784df4adc4d6b1ff.jpg | same |
| 6 | L001.1 movement | https://img.alange-soehne.com/text-image-2/a8504244c2b9232a632b94913e51a97087e3980d.jpg | same |
| 7 | Rattrapante mechanism teaser | https://img.alange-soehne.com/page-push-responsive-1/e7819312e0f3eabaac8729e0bfe90d4997af664a.jpg | same |
| 8 | Triple Split 2021, rhodiumed split hands over gold | https://content.presspage.com/uploads/2741/1920_als-424-037-b02-triple-split-2021.jpg?10000 | [Lange press](https://press.alange-soehne.com/triple-split/) |
| 9 | Triple Split front | https://content.presspage.com/uploads/2741/800_als-424-037-f-triple-split-2021.jpg?10000 | same |
| 10 | 5370P lead (black enamel) | https://watchesbysjx.com/wp-content/uploads/2016/03/Patek-Philippe-Ref.-5370P-Split-Seconds-Chronograph-5.jpg | SJX 5370P |
| 11 | 5370P dial close-up | https://watchesbysjx.com/wp-content/uploads/2016/migrate/Patek-Philippe-Ref.-5370P-Split-Seconds-Chronograph-7.jpg | same |
| 12 | 5370P hands, twin seconds hands | https://watchesbysjx.com/wp-content/uploads/2016/migrate/Patek-Philippe-Ref.-5370P-Split-Seconds-Chronograph-6.jpg | same |
| 13 | Patek ref. 130 split-seconds, 1930s | https://watchesbysjx.com/wp-content/uploads/2016/migrate/Patek-Philippe-ref.-130-split-seconds-chronograph.jpg | same |

Page figures without a direct URL: the Lange axis sketch (parts 1 to 15), SJX's heart-cam Figures I to VII, Revolution's pincer photo, Wikipedia's C3 and BGW9 photos, and Figure 1 of Tsai et al. (afterglow components).

Drive `references` folder: https://drive.google.com/drive/folders/17uNpeytfhkIBdv-BEbfTlcPjA6HRS3g9 (holds `SOURCES.md`; no image bytes saved, the PC fetches them).

## 3. How the real thing behaves, with motion notes

A watch has no limiter or gears, so each dash state takes the watch's behaviour where one exists and the family's timing otherwise.

| State | The watch | The dash (Our reading unless marked) |
|---|---|---|
| Start-up | All hands start together from zero when the chronograph starts (Cited, Lange). | Ignition sweep 350 ms up, 300 ms down on the first `IsRaceOn` 0 to 1 only (TOKENS); both hands sweep superimposed, as the watch's hands start together. |
| Idle | Superposed hands held aligned by the roller on the heart shoulders (Cited, WorldTempus). | Both hands superimposed and still at the idle angle (brief); nothing else moves. |
| Cruise | Running hand turns, split hand rides on it. | Main hand on the `needle` spring with feed-forward; split hand rides it exactly (no lag, no separate spring), as the roller locks it. |
| Pull to the limiter | n/a | Main hand climbs past 12 o'clock into the opened-out top of the scale; batons light outside-in. |
| Limiter | n/a | Only the baton chord strobes (10 Hz, 50% duty; 2 Hz breath in gentle mode). The main hand's lume core holds a steady shift colour (brief). |
| Gear change (upshift) | The split: clamp closes, split hand stops abruptly while the running hand goes on (Cited, Revolution). | The split hand freezes at the rpm of the frame before the gear edge; the main hand falls with the revs; the arc between the split hand and 12 o'clock fills by band (section 7). |
| Catch-up | Clamp opens; the hand "instantly" rejoins on the heart cam, shortest way, decelerating, no overshoot (Cited, section 1.2). | Hold 1.2 s, then snap down to the main hand (section 4.4). |
| Braking | n/a | Main hand falls; split hand rides it. No capture on a downshift unless the optional rev-match mode is on. |
| Drift, lateral G | n/a | The virtual light swings (azimuth −135° + 25° · clamp(g/1.5)); the rail's tangential grain and the hand ridges catch it. |
| Reverse, neutral | n/a | Hands ride rpm; no capture on edges into or out of R and N. |
| Shut-down | Reset: hammer falls on the hearts, hands fly to zero (Cited, SJX). | The app hides the dash (0 ms), so no shut-down motion is drawn. |

## 4. The maths

No row in "Real geometry and maths". The modelled figures are the fan scale, the coach bands, the per-gear table and the catch-up.

### 4.1 The fan (Computed)
Pivot 640 px below the anchor, chapter arc R 880, ±55°. Cockpit envelope (tokens `layout.cockpit`): x −720 to +720, y −320 to +240 about the anchor.
- Arc top at y = 640 − 880 = −240 (80 px under the envelope top: room for the 30 px baton chord). Arc ends at y = 640 − 880 cos 55° = +135.3.
- **Chord at the tips: 2 · 880 · sin 55° = 1441.7 px, 1.7 px wider than the 1440 px envelope.** At ±55° R must be ≤ 878.96, or the half-angle ≤ 54.90° at R 880. Catalog correction (small): R 878 or ±54.9°.
- Visible hand length (the envelope bottom crops the root): 480 px at 0°, 418 px at −30°, 183 px at −55°. So "about 900 px long" hands show 183 to 480 px.
- **Hood: the brief's "same sector at R 1000 inside 1760 × 400" does not fit.** A 110° arc at R 1000 has a sagitta of 1000 (1 − cos 55°) = 426.4 px, more than the 400 px envelope. With ±55° kept, R ≤ 938 (no margin) or ≤ 844 (20 px margins); with R 1000 kept, the half-angle must be ≤ 53.1° (no margin) or ≤ 50.2°. Catalog correction: the hood row needs R ≤ 930 or a narrower fan; the board chooses.

### 4.2 Scale and "15 px per 100 rpm" (Computed)
The brief maps idle → shift onto −55° → 0° (844.7 px of arc at R 880) and opens the top out to +20° (307.2 px).

| Car (fallback shift = 0.97 × max) | Idle → shift | px per 100 rpm below 12 | Shift → max | px per 100 rpm above 12 |
|---|---|---|---|---|
| 9,000 rpm, idle 900 | 7,830 rpm | **10.8** | 270 rpm | 113.8 |
| 7,000 rpm, idle 800 | 5,990 rpm | 14.1 | 210 rpm | 146.3 |
| 12,000 rpm, idle 1,500 | 10,140 rpm | 8.3 | 360 rpm | 85.3 |
| 4,500 rpm diesel, idle 700 | 3,665 rpm | 23.0 | 135 rpm | 227.5 |

- **"About 15 px per 100 rpm" holds only when idle → shift spans 5,632 rpm.** For a 9,000 rpm car it is **10.8 px per 100 rpm**; the ±100 rpm band is 10.8 px (0.70°) and ±300 rpm 32.4 px (2.11°). Catalog correction: "about 11 px per 100 rpm on a 9,000 rpm car; the density follows the car's range".
- **The brief contradicts itself on 12 o'clock.** "The top 15% of the range opens out to +20°" puts 12 o'clock at 85% of the range (11.0 px per 100 below, 22.8 above for 9,000 rpm), while "the car-profile shift rpm sets 12 o'clock (fallback limiter × 0.97)" puts it at 97%, leaving the +20° for only 3% of the range (113.8 px per 100 rpm, a very stretched end). Our reading: keep 12 o'clock = shift rpm (it is the coach's target) and let the opened-out top run from shift to the limiter; the lead fixes the sentence.
- **Late shifts beyond +300 rpm cannot happen with the fallback.** With shift = 0.97 × max the limiter leaves only 270 rpm above it on a 9,000 rpm car (135 rpm on a diesel), so the "warning beyond +300" band is unreachable late; it is reachable only early, or with a car-profile shift rpm well under the limiter. The arc length still carries the message.

### 4.3 The per-gear table [f32; 10] (Computed, example gearbox labelled MODEL)
k_g = rpm ÷ speed (rpm per m/s), learned live per forward gear. Physics: k = i_g · i_f ÷ r · 60 ÷ 2π. An illustrative box (r 0.34 m, final 3.5, gears 3.0, 2.1, 1.6, 1.3, 1.1, 0.95; not a real car) gives k = 294.9, 206.4, 157.3, 127.8, 108.1, 93.4. Shifting at 8,730 rpm, the revs fall to 6,111, 6,651, 7,093, 7,387 and 7,540: drops of 2,619 to 1,190 rpm, so the split hand stands **283 px (18.4°) to 128 px (8.4°)** above the main hand after the drop. Tests can assert rpm_after = rpm_before · k_{g+1} ÷ k_g.
- **Learning (Our reading):** update k_g by an exponential mean only when the gear is steady for 0.5 s, speed > 5 m/s, |rpm_rate| small, clutch < 0.1, and the driven wheels' `tyre_slip_ratio` (decoded, offset confirmed at check C) under 0.1; fallback without slip ratio: require |g_long| < 0.3. A slot is "known" after 1 s of good samples. Downshift rev-match target = speed · k_{g_new}; the blip peak is the max rpm in the 400 ms after the edge.

### 4.4 Catch-up: the brief's 1.2 s on the `fast` spring against the real snap (Computed)

| Spring (TOKENS) | T, ζ | 50% | 90% | 98% | Overshoot |
|---|---|---|---|---|---|
| `snap` | 0.102 s, 1.0 | 27 ms | 63 ms | 95 ms | 0 |
| `fast` | 0.168 s, 0.9 | 42 ms | 91 ms | 126 ms | 0.15% |

**Proposal: keep the 1.2 s hold, change the catch-up to the `snap` spring.** The hold has no counterpart in the watch (the wearer decides when to press again), and the dash needs a dwell long enough to read the result, so 1.2 s stays. The catch-up itself should look like a heart cam: critically damped (no overshoot, as the cam's decelerating flank), shortest way (here always downwards to the main hand), and as near to instant as still reads: `snap` reaches 90% in 63 ms. The `fast` spring is close but slower by half and can overshoot by 0.15%, which on a 283 px gap is 0.4 px (harmless, but the snap is the honest match). Peak speed of the snap on the 18.4° gap is 417°/s, above the family's 180°/s afterimage threshold: the split hand must draw no afterimage (the brief already forbids bloom on it).

### 4.5 Lume (Cited and Computed)
- Super-LumiNova is europium and dysprosium doped strontium aluminate; **C3 emits at 515 nm** (green, pale yellow-green by day), **BGW9 at 485 nm** (blue-green, white by day); other colours are C3 with colourants that absorb light, so they are dimmer. Cited: [Wikipedia, Super-LumiNova](https://en.wikipedia.org/wiki/Super-LumiNova). The tokens already hold `lume.nightGreen` #7DFF8A, `nightBlue` #5FD8FF, `dayGreen` #E3EBC4, `dayBlue` #F1F3EE.
- **Decay:** strontium aluminate afterglow is fitted by a sum of exponentials, one cited case with τ = 56, 180 and 1,230 s, and processes at 0 to 25 s, 25 to 200 s and 200 to 650 s. Cited: [Tsai et al. 2014](https://pmc.ncbi.nlm.nih.gov/articles/PMC4177824/). With equal weights (Computed, illustrative): I/I₀ = 0.9992 after 0.1 s, 0.990 after 1.2 s, 0.925 after 10 s, 0.671 after 60 s.
- **Our reading:** real lume does not fade on the time scale of a shift; a baton that "glows down" in a second would be fake physics, and the shift-light release rule (≤ 50 ms) outranks afterglow anyway. Use lume as colour and as a dim steady rest glow on the unlit batons (≤ 20% luminance, the static rule), never as a timing cue.

### 4.6 The sapphire lens (Computed, optics.md)
`docs/specs/optics.md` binds "every glass, reflective or spectral effect in a cluster", so it binds this lens although the dash is neither in the Liquid Glass family nor category.
- **Alpha 44 breaks it.** A tint is "never a flat alpha" (§6), and §11 withdrew the tokens `glass.tintAlpha` 28 / 44 / 64. An uncoated sapphire face transmits 1 − 0.0770, an encoded alpha of **8.8/255** by the §8 alpha law; a quarter-wave MgF₂ coat gives about 0.15/255 (SapphireMystery note, §4.4). Alpha 44 would dim the game 5 times more than glass does.
- **The crescent must not be painted.** It is the key light's GGX lobe on a thin bevel (SapphireMystery note computes 1 px for a 2 to 4 px bevel); `families/classic-analog.md` still lists "fresnel to 40/255, crescent 18/255, AR rim #7B6CFF", which optics.md §11 replaced (coat colour #9E51FF). VernierLoupe's note says the same for its lens (no baked normal map, no painted rim).
- **The hands pass behind it, which matters more here than anywhere.** A lens of radius r_l on the anchor hides each hand within ±asin(r_l ÷ 640) of 12 o'clock: ±13.6° for r_l 150 (±10.8° for 120). Near the shift point only 90 px of tip shows above the lens and 90 px below it, so **the coach at 12 o'clock is read through the glass**. The gear should sit under a flat top (Δ = 0, optics.md §4), and the bevel shifts what is under it inwards by 1.46 b (5.8 px for b = 4), so a hand crossing the rim visibly kinks: that kink is the honest sign that the lens is glass.

## 5. Telemetry mapping

"Verified" = long-verified against the golden packets; "Decoded" = decoded, offset confirmed at check C.

| Visual part | Input | Status | Transform |
|---|---|---|---|
| Main hand | `rpm`, `idle_rpm`, `max_rpm`, `Signals::rpm_rate` | Verified | piecewise scale of 4.2; `needle` spring with feed-forward |
| 12 o'clock index | car-profile shift rpm, else `max_rpm` · 0.97 (`Signals::shift_rpm`) | Verified | 0° |
| Split hand capture | `gear` edge (n → n+1, both forward), rpm of the frame before the edge | Verified | freeze; band = |rpm − shift| (section 7) |
| Shift confirmation | `clutch` | Decoded | see below; plus the rpm drop matching k_{g+1} ÷ k_g within 15% |
| Per-gear table | `rpm`, `speed`, `gear`, `tyre_slip_ratio`, `clutch` | Verified / Decoded | section 4.3 |
| Downshift rev-match (optional) | `gear` edge down, `rpm` peak, `speed` | Verified | target speed · k_{g_new} |
| Shot group [f32; 5] | the last five shift deltas | derived | ring buffer; dot offset ±30 px for ±300 rpm |
| Gear in the lens | `gear` | Verified | R in warning, N at 72% ink |
| Speed in the right wing | `speed` | Verified | tabular, user units |
| Baton chord | `rpm` vs shift stages | Verified | outside-in, limiter strobe |
| Rail and hand ridges light | `g_lat` | Verified | `common::VirtualLight` |
| Power-reserve arc (idea) | `fuel` | Decoded | 0 to 1, AUF to AB |
| Running small seconds (idea) | `race_progress` current_race_time, fallback `timestamp` | Decoded / Verified | 6° per second |
| Tachymeter (idea) | `race_progress` distance_traveled, `timestamp` | Decoded / Verified | 3600 ÷ (s to cover the last 1 km) |

**Clutch in the automatic gearbox.** The FH6 Data Out lists `Clutch` under "Player inputs (0 to 255)" ([Forza Support](https://support.forza.net/hc/en-us/articles/51744149102611-Forza-Horizon-6-Data-Out-Documentation)), which suggests it reports the driver's pedal, not the gearbox's own clutch. Whether it moves during an automatic shift is **unconfirmed**: check C must log `clutch` across automatic and manual (no clutch) upshifts. Until then the gear edge alone captures, and the confirmation is the rpm drop matching the learned ratio (it rejects a gear byte glitch and a neutral blip); clutch only adds confidence when it is seen.

**What the game cannot send** (parts of the benchmark), each with a replacement; one recommended.
1. **Hour and minute hands (time of day).** The game sends no clock. **Recommended: drop them; the dauphine shape goes to the main hand**, whose lume core is the one lume on the dash. Second: the PC's own clock as two short ghost hands, an `AppConfig` option, clearly not game data.
2. **Power reserve AB/AUF.** Not dropped: **fuel is decoded**, so a small AUF/AB arc reads fuel (fallback: hide it when fuel stays 1.0 in free roam).
3. **Small seconds and the double minute counters (lap timing).** Not dropped: race time and lap times are decoded. **Recommended: a running small-seconds sweep from race time**, and in a race a second split pair on a minute counter comparing the current lap against the last. In free roam (laps 0) the counter hides.
4. **Tachymeter flange.** **Recommended: a true tachymeter**, speed = 3,600 ÷ seconds over the last kilometre from distance travelled; it reads the same as the speed only at steady speed, which is exactly what a tachymeter does. Label MODEL only if distance is the fallback (speed integrated over the timestamp).
5. **The wearer's pusher (when to catch up).** No input exists. **Recommended: the 1.2 s hold** (section 4.4). Second: hold until the throttle drops below 10% or the next edge, whichever is first.

## 6. Edge cases
- **Max rpm 0 or tiny:** hands at rest, no capture, batons off until `max_rpm` > 1,500. **Idle near max:** shift at least idle + 10% of the range; the −55° to 0° segment never shorter than 1,000 rpm.
- **12,000+ rpm:** 8.3 px per 100 rpm; the ±100 band (8.3 px) must still be wider than the 2 px hairline; numerals in thousands. **Diesel 4,500:** 23 px per 100 rpm; the bands look generous, which is honest.
- **EVs:** one gear, so no edge and no capture; the coach and shot group hide; the fan reads motor rpm. Odd rpm (no idle): the scale starts at 0.
- **Reverse, neutral, gear above 10:** edges into or out of R and N never capture; `Gear::from_raw` maps 11+ to neutral, so the table needs only 10 slots.
- **Units:** speed in km/h or mph; the tachymeter uses the same unit; power units unused.
- **Limiter bounce (~50 rpm a frame):** baton stages with 150 rpm hysteresis; the split capture uses the frame before the edge, so bounce does not move it.
- **Spikes and crashes:** a gear edge with |g| > 3 or airborne (all wheels' suspension near full stretch, decoded) does not capture; clamp light swing.
- **Automatic shifts:** the coach measures the game's own shift points; they repeat, so the shot group tightens. That is truthful, but the board may offer to hide the coach when ten captures in a row fall within ±50 rpm.
- **Stale stream:** the app hides the dash; on return the hold timer resets.
- **Palette extremes:** main hand `primary`, split hand `accent`; if the two are within 25° of hue, the split hand falls back to `ink` so the pair stays apart (B2: the watch separates them by metal).
- **Font swap:** gear and speed follow the user font; the name stays Michroma (`wide`).
- **Reduced-flash mode:** the baton chord breathes at 2 Hz; the catch-up is motion, not flash.
- **Colour-only cues:** the arc length and the shot-group offset carry the band; add a tick at ±100 and ±300 on the chapter arc.
- **Cockpit and hood:** both listed; hood geometry needs the fix of 4.1.

## 7. Signature moments

**Limiter** (only the shift strip strobes; 10 Hz at 50% duty, 2 Hz breath in gentle mode).
- A (recommended): **the baton chord is the strip**: 15 lume batons, the double baton at its centre as on the Double Split's 12 (B3), strobe; the main hand's lume core holds steady.
- B: only the five batons nearest the centre strobe, the rest hold steady shift colour; less light over the road.

**Gear change.**
- A (recommended): **split, hold, snap.** The split hand stops dead on the edge (the clamp), the arc fills by band, and after 1.2 s it snaps down on the `snap` spring with no overshoot (the heart cam). A shot-group dot lands as the snap ends.
- B: **split until the next shift.** The split hand stays as a target for the whole next gear and the main hand climbs back to it; the catch-up becomes the main hand rising, with no snap. More useful as a target, but loses the one motion that names the complication.
- C: on a perfect shift (±100) the two hands rejoin with a 1 px light glint travelling along the hairline at 4,000 px/s, the family flourish.

## 8. What it needs from the 4K library

Kit `rattrapante_sector` (PR #18 branch, `PREBUILD.md`; `assets/clusters/rattrapante_sector/prebuild/manifest.json`, read through the GitHub connector):
- Swatch `spun_titanium_arc_rail` (Blender disc, 4096², spun finish, anisotropy 0.9, roughness 0.26, with `_normal` and `_rmh`): the arc rail's tangential grain. No runtime copy; the dash's recipe downsizes it.

Shared parts it can reuse: `spun_titanium` and `titanium_ring_480` (LfaV10Nurburgring) as a rail study; `brushed_titanium` (KoenigseggGyro); `polished_steel_matcap` (PaganiHorologerie) for the hand facets and the hidden pivot cap; `brushed_steel_linear` (BugattiTourbillon) for a split-hand blued-steel base.

LIBRARY GAP: blued-steel hand material: a thin-film oxide (temper-blue, about 290 °C) swatch or matcap, 1024² matcap with three G keys, so the accent split hand can read as blued steel as on the benchmark (B2); computed in asset-forge from optics.md §9 thin-film maths, iron oxide on steel.
LIBRARY GAP: lume baton sprite: a 30 px tall applied baton with a polished metal frame and a matte Super-LumiNova fill, unlit (day colour) and lit (rest glow) keys, at 1:1, for the 15-baton chord (section 7 A); Blender, asset-forge sprite.
LIBRARY GAP: pink-gold polished matcap (1024², three G keys) for the main hand if the board takes the benchmark's metal pairing; Blender, asset-forge.

Not needed: any glass texture for the lens (the kit computes it, optics.md).

## 9. Departures and open questions for the board
1. **Lens alpha 44 and the crescent** become physics (4.6): about 9/255 uncoated, crescent from the key light. Reason: optics.md binds every glass effect.
2. **Hood R 1000 does not fit** 400 px (4.1). Reason: geometry.
3. **12 o'clock = shift rpm or 85% of the range** (4.2). Reason: the brief says both.
4. **"15 px per 100 rpm"** becomes "about 11 on a 9,000 rpm car" (4.2).
5. **Catch-up spring** `fast` → `snap` (4.4). Reason: the heart cam's no-overshoot snap.
6. **Split hand on top.** On the watch the split hand lies above the running hand (B1, B2). Draw the hairline over the main hand; at idle it then runs down the main hand's centre over the lume core. Open: does that read as one hand with a stripe? If so, draw the main hand's lume core off-centre or end it short of the hairline.
7. **Two metals or two palette roles.** Benchmark: pink gold and blued steel. Brief: `primary` and `accent`. Recommended: roles by default, with a "Double Split" finish preset (pink gold, blued steel) in `config.extra`.
8. **Lume on the main hand.** The Double Split puts no lume on its chronograph hands (B3); the brief does. Keep it (the dash needs the night read) and list it.
9. **Clutch confirmation** is unconfirmed in automatic (section 5); the rpm-drop check replaces it.
10. **Unreached late band** with the fallback shift (4.2): accept, or default the shift rpm to the car profile's peak power where known.
11. **References not researched**: 1930s sector gauges, the Porsche 992.2 shift-at-12 (see the family spec's Track mode), AiM and MoTeC per-gear thresholds, and the Daniels and Theory of Horology texts: step 1 checks them.

## 10. Sources

**Makers**
- https://www.alange-soehne.com/eu-en/manufacture/art-of-watchmaking/double-tripple-rattrapante-mechanism
- https://alange-soehne.com/en/timepieces/double-split
- https://press.alange-soehne.com/triple-split/

**Watch media**
- https://monochrome-watches.com/the-uber-chrono-the-a-lange-sohne-double-split-fully-reviewed/ (F. Geelen, 2013)
- https://hairspring.com/products/404-032-double-split
- https://watchesbysjx.com/2015/10/a-detailed-look-at-the-patek-philippe-ref-5370p-split-seconds-chronograph-review-original-photos-price.html (2015)
- https://en.worldtempus.com/article/watches/trends-and-style/patek-philippe-chronographe-a-rattrapante-reference-5370-19130.html (2015)
- https://revolutionwatch.com/available-in-the-shop-the-iwc-gst-chrono-rattrapante-and-how-it-works/ (2022)
- https://revolutionwatch.com/marvels-engineering-iwcs-double-chronographs/ (W. Koh, 2018)
- https://watchesbysjx.com/2025/02/chronograph-reset-mechanism-explained.html (D. Ichim, 2025)
- https://quillandpad.com/2017/12/10/richard-mille-rm-50-03-tourbillon-split-seconds-chronograph-ultralight-mclaren-f1-born-cutting-edge-science-revved-partnership/ (2017)

**Physics**
- https://en.wikipedia.org/wiki/Super-LumiNova
- https://pmc.ncbi.nlm.nih.gov/articles/PMC4177824/ (Tsai et al. 2014)

**Telemetry**
- https://support.forza.net/hc/en-us/articles/51744149102611-Forza-Horizon-6-Data-Out-Documentation

**Repo**: `program/phases/07-cluster-factory/CATALOG.md` (brief, category, flash rules); `docs/design/families/classic-analog.md`; `docs/design/TOKENS.md` and `data/design_tokens.json` (springs, lume, layout envelopes); `docs/specs/optics.md` §4, §6, §8, §9, §11; `docs/TELEMETRY_USAGE_MATRIX.md`; `crates/fh6-kit/src/cluster.rs` (`Signals`, `Gear::from_raw`); the SapphireMystery, VernierLoupe, PaganiHorologerie and KoenigseggGyro notes; PR #18 branch `claude/project-thread-ib67x9` (`PREBUILD.md`, the kit manifest).

## 11. Housing in the wheel delete (draft, 2026-12-22, for Scrim & fit's review)

TJX, 2026-12-16: "yes each scrim and dash fit is custom for each dash we make". The shared rule is that the finish follows the object. This object is a watch dial with its own bezel, so it gets no second one.

**What it is.** In the cockpit view the fan sits in a sector-shaped opening in the car's blanking plate, like a dial in its case. The plate and the opening cover the factory dials on every car.

- **The opening follows the fan**, 12 px outside the titanium rail and 18 px outside its cut ends (the first numeral hangs over the end of the fan and needs the room), and closes along the bottom under the bridge. A rounded rectangle would leave empty glass above both ends of the fan; Lead · Design ruled the same for round dials (PorscheAnalog, 2026-12-22: "its opening follows the five dials, 12 px outside them").
- **Its face is black lacquer, `#000000`**, with no reflection: the sapphire over the gear is the only glass on this dash, and a second reflection would lie over the hands.
- **The rail is the bezel.** The opening's edge is one 3 px chamfer, bright at the top left and dark at the bottom right, and nothing else: a lit second line beside the rail would read as a doubled rim.
- **The plate round it** is the car's carbon blanking plate. The dash's own thin-ply carbon stays inside the opening, on the main plate only (Lead · Design, 2026-12-22), so the two weaves never touch.

**It fits every measured car but one as it is.** The marks are 1437 x 477 px. Scaled into the five openings of `COMPACT-BOX.md`:

| Car | Scale | Gear (floor 72 px) | Speed (floor 36 px) |
|---|---|---|---|
| GT-R R35 | 0.366 | 71.7 px | 36.6 px |
| Porsche 992 GT3 RS | 0.507 | 99 px | 51 px |
| Subaru Legacy | 0.763 | 150 px | 76 px |
| Skyline RS 1983 | 0.985 | 193 px | 98 px |
| Alpine A110 | 0.825 | 162 px | 82 px |

At the GT-R's size `visual-review glance` reads the gear at 12.3:1 and the speed at 4.8:1 at the shift point, the brightest state. Its gear is a hair under the floor of 72 px since board v4 made it 196 instead of 210 px for air, so that car gets the compact layout after the merge (`DASH-PIPELINE.md`, 2026-12-22); the scale numerals and the logo are static print and shrink with the dash.

**Departure.** No watch has a carbon plate round its dial. The blanking plate is ours, because it has to cover a road car's factory dials.

**Open, owned by Scrim & fit:** the opening's outline per car, the chamfer's graded catch, and its GPU cost. **Open here:** nothing until that outline exists. The dash draws no housing of its own, so `housing::default_for` needs no entry for it.

## 12. Step 1 completed ahead (orch-hypercar, 2026-12-01; corrected from the photos 2026-12-22)

Done by the Hypercar orchestration thread before this dash's own thread opens, so the thread can start at the Penpot board. Labels as in the header. "Cited (ref_NN)" means the fact was seen in that photo file. No cargo build, no Penpot, no GPU.

### Photos viewed

Folder: `D:\FH6\dashes\rattrapante_sector\references\` (the 13 photos, `SOURCES.md` and `FETCHED.md` copied from the Drive `references` folder; six more fetched from Wikimedia Commons on 2026-12-01 and logged in `FETCHED.md`, "Pass 3"; those six are not on Drive yet). Every file below was opened.

| File | What it shows |
|---|---|
| ref_01_lange_hne_double_split.png | Double Split, pink gold, silver dial: pink-gold batons, a blued split hand over a pink-gold chronograph hand near 1 o'clock, tachymeter numerals on the flange |
| ref_02_double_split_product_view.png | Double Split, platinum, black dial with Roman XII, VI, III, IX, silver counters, blued hands |
| ref_03_close_up_movement_l001.jpg | L001.1 macro: fine-toothed steel wheel, gold chatons with rubies held by three blued screws, German-silver bridge with gold-filled engraving, gold wheels |
| ref_04_movement_l001_1_double.jpg | L001.1 whole: German-silver plates and bridges, many blued screws, rubies in gold chatons |
| ref_05_rattrapante_mechanism_teaser_image.jpg | 90 px teaser of a dial corner with blued hands; too small to read anything else |
| ref_06_triple_split_2021_blue.jpg | Triple Split macro: faceted pink-gold batons, a double baton at 12, railway minute track, serif inscriptions ("BASE 400"), lance hands with lume fill in pink-gold frames, needle seconds hands with hollow lozenge counterweights, a hub stack topped by a rhodium cap over a pink-gold cannon |
| ref_07_triple_split_front.jpg | Triple Split front: blue dial, rhodium split hands over gold, silver counters, red 12 and 30, AB/AUF reserve at 6 |
| ref_08_patek_philippe_ref_5370p.jpg | 5370P: black enamel, Breguet numerals, white leaf hands, tachymeter ("BASE 1000") |
| ref_09_5370p_dial_close_up.jpg | 5370P: Breguet numerals, railway track with square markers, sans-serif tachymeter numerals |
| ref_10_5370p_leaf_hands_twin.jpg | 5370P: leaf hands with lume, polished hub, counter with railway track |
| ref_11_chr_29_535_ps.jpg | CHR 29-535 PS: the fine-toothed split-seconds wheel, **steel**, under a clamp arm with bevelled edges; a **gilt wheel with slanted teeth** beside it; the ruby sits in the bridge, not on a wheel; a thin swan-neck spring arcs over (SJX's caption: the isolator, split-seconds wheel and one clamp arm) |
| ref_12_chr_29_535_ps.jpg | CHR 29-535 PS: a straight-grained, bevelled bridge whose hump carries **the one ruby**, with four screws, over the broad **steel** ring of the fine-toothed split-seconds wheel; one clamp arm with a notched nose on its teeth and a thin blade spring behind it |
| ref_13_patek_philippe_ref_130.jpg | Ref. 130 (1937): silver dial, gilt Arabic 12 and 6, batons, two thin blued centre hands |
| ref_14_piguet_1186_rattrapante_movement.jpg | Calibre 1186 (Commons, CC BY-SA 4.0): spun/circular-grained bridges with gold-filled engraving, gold rotor |
| ref_15_gallet_multichron_rattrapante.jpg | Gallet Multichron rattrapante (Commons, public domain): one seconds hand with a hollow ring counterweight, gilt batons, sector-style chapter track |
| ref_16_girard_perregaux_rattrapante_9014.jpg | Girard-Perregaux 9014 (Commons, CC BY-SA 4.0): blued split hand, gold lance hands, gold batons, red chapter numerals |
| ref_17_omega_321_column_wheel_detail.jpg | Omega 321 (Commons, CC BY-SA 2.0): copper-gilt bridges, rubies, polished steel levers, a fine-toothed wheel |
| ref_18_pressure_gauge_detail.jpg | Bourdon pressure gauge (Commons, public domain): the "sector" is a toothed quadrant (7) driving a pinion (8) |
| ref_19_patek_rattrapante_1960s.jpg | Patek rattrapante, 1960s (Commons, CC BY-SA 4.0): two thin seconds hands split apart, tachymeter and pulsometer tracks |

### Answers to the open questions (section 9)

1. **Lens.** Settled by optics.md, as 4.6 said: about 9/255 uncoated, crescent from the key light. Our reading: keep it flat-topped (Δ = 0) and unmagnified, so it is neither SapphireMystery's cabochon nor VernierLoupe's loupe.
2. **Hood.** Computed: keep ±55° and use R 844 with the pivot 644 px below the hood anchor. Arc top at y −200 (20 px under the envelope top), sagitta 359.9, tips at (±691.4, +159.9), chord 1382.7. The angles are the cockpit's, so the coach reads the same in both views; only the radius shrinks to 0.96.
3. **12 o'clock.** Our reading: 12 o'clock = shift rpm; the opened-out top runs from shift rpm to the limiter. Backing: the family spec's Track mode puts the shift rpm at 12 (`classic-analog.md`), and MoTeC's CTN0031 sets shift stages as engine-speed values, with gear as an optional table axis (Cited, https://cdn.shopify.com/s/files/1/0798/0249/files/CTN0031_Configuring_an_SLM_in_M1_Tune_2.pdf, read in search excerpts).
4. **Density.** Accepted as computed in 4.2: about 11 px per 100 rpm on a 9,000 rpm car.
5. **Catch-up spring.** Accepted: `snap`. No slow-motion source was found; the real snap time stays unconfirmed.
6. **Split hand on top.** Cited (ref_06): the hub stack ends in a rhodium cap above the pink-gold cannon, so the split hand is the upper one; ref_01 shows the blued hand over the gold one. Superposed, the watch shows one hand (ref_06, ref_07). Our reading: draw the 2 px split hairline exactly on the main hand's centre line; at idle it reads as the main hand's polished ridge, and it becomes a second hand only when it parts. That is how the watch looks, so no off-centre lume is needed.
7. **Two metals.** Cited: blued over pink gold (ref_01), rhodium over pink gold (ref_06, ref_07), blued split hand with gold hour hands (ref_16). Our reading: the main hand's frame is pink gold and its lume insert takes `primary` (what `classic-analog.md` already gives `primary`); the split hand takes `accent`, whose dash default is temper blue; a "Triple Split" preset swaps it for rhodium. This keeps the brief's roles and the benchmark's metals.
8. **Lume on the main hand.** Cited (ref_06): the chronograph seconds hands are bare needles with hollow lozenge counterweights; only the hour and minute lance hands carry lume, in pink-gold frames. Our reading: the main hand takes the lance-with-lume shape of the hour hand (a listed departure), the split hand the bare needle. Counterweights (ref_06 lozenge, ref_15 ring) sit on the tails, which lie below the envelope, so they are not drawn.
9. **Clutch in automatic.** Still open (check C).
10. **Unreached late band.** Still open; the board chooses.
11. **References not researched.** Sector dials, Cited (search excerpts on 2026-12-01 of https://monochrome-watches.com/the-abcs-of-time-guide-and-history-of-sector-dials/ and https://revolutionwatch.com/the-watch-face-sector-dials): concentric rings, simple Arabic numerals with batons or dots, minimalist, popular in the 1930s, aimed at instrument legibility. Our reading: chapter numerals in Jost 500 (the Hypercar set's watch-dial numeral, `docs/design/fonts.md`), thousands only, small cap, on a railway track. Fan gauges: ref_18 shows the word's origin in a gauge, a toothed quadrant on a pinion; not drawn (a meshing train belongs to BugattiTourbillon). Porsche 992.2: covered by the family Track mode. AiM, Daniels and *Theory of Horology*: not read.

### The mechanism, with what the photos add

- Cited (Lange page, 1.2): one press advances the rattrapante column wheel one step and the clamp closes on the rattrapante wheel; the next press advances it again, the clamp opens and the hammer drops on the heart cam.
- Cited (ref_11, ref_12 with SJX's captions): the split-seconds wheel is a broad ring of **steel** with fine teeth, held between steel levers with straight-grained flats and polished, angled edges; the ruby is the jewel its staff turns in, set in the bridge; the isolator is a thin swan-neck spring. (The first reading, "a fine-toothed gold wheel jewelled with a ruby", was wrong: the gilt wheel in the photos is another one, with slanted teeth.)
- Our reading for the dash: the isolator is why a held hand never creeps, so the frozen split hand holds to the pixel through the 1.2 s (no spring jitter). The column wheel steps twice per shift, half a pitch of its ratchet each time: at the capture and at the catch-up. Its column count on the L001.1 is unconfirmed; the board picks one and labels it.

### Materials seen

German silver bridges, untreated, with gold-filled engraving (ref_03, ref_04); gold chatons with rubies and three blued screws (ref_03); polished steel levers with bright bevels (ref_11, ref_12); a fine-toothed steel wheel and coarser gilt ones, some spun or circular-grained (ref_03, ref_14); faceted (pitched-top) applied pink-gold batons (ref_06, ref_16); a rhodium hub cap over a pink-gold cannon (ref_06); blued needle hands (ref_01, ref_16).

### Corrections to the earlier sections

- 4.1 cockpit: R 878 at ±55° gives a chord of 1438.4 px (inside 1440), arc top at −238, tips at (±719.2, +136.4) (Computed).
- 4.1 hood: R 844, pivot +644 below the hood anchor (answer 2).
- B3: the double baton at 12 is confirmed (ref_06, ref_07); at 6 the Triple Split has its power-reserve counter, and ref_01 is too small to confirm the Double Split's 6.
- Section 7 A and section 8 "lume batons": the benchmark's batons are solid faceted pink gold with no lume (ref_06). Our reading: faceted gold batons whose top facet carries a lit inlay in the stage colour; the unlit state is the gold lit only by the virtual light.
- 1.3 "free of gear trains": one rattrapante wheel segment, two clamp jaws and one column wheel are the complication itself and are allowed; no meshing train, no guilloché, no portholes, no tourbillon.
- Section 8: the pink-gold matcap is not a library gap (asset-forge's `hero::mat::polished(base)` with a pink-gold base makes it).

### Five-golden inspection

- `LiquidGlass_02_mid_cruise`: take the true black and the quiet unlit strip above the gear; avoid the glass pills, rim light round lenses and any frost (another family).
- `PorscheAnalog_02_mid_cruise`: take the lit hub and a lens beside the needle; avoid the grey knurled bezels, the full round dials and the satellite row (TJX on 2026-12-01 called the merged dash amateur work, so it is no target).
- `BoschDdu_02_mid_cruise`: take the discipline (one tabular speed, labels in one ink, nothing decorative); avoid frames and tile boxes.
- `RetroCyber_02_mid_cruise`: take nothing but the rule that unlit parts stay faintly visible; ghost segments, scanlines and the VFD cavity are another family.
- `Gt7HoodPro_hood_02_mid_cruise`: take the hood's low, wide, frameless line and the dark-until-alert shift cue; avoid the boxed plinth bar.

### Reuse gate (kit-and-prebuild-reuse-gate, yes/no)

`crates/fh6-kit/src`
- `Painter` with `shape::Shape::needle` (pivot, angle, length, tail, widths) for both hands: yes.
- SDF arcs, rings and polygons for the chapter arc, coach bands, batons, clamp jaws and column wheel: yes.
- `optics.rs` `OpticalGlass` for the flat sapphire lens: yes.
- `optics::thin_film_reflectance` for the blued-steel colour: yes for the maths; `optics::Metal` has only Mercury and Chromium, so iron constants are missing.
- `anim.rs` springs `needle` and `snap`; `text.rs` MSDF; `palette.rs`; `logo.rs`: yes.
- `fluid.rs`, `particles.rs`, `mesh.rs`, `perspective.rs`, `noise.rs`, `scrim.rs`: no.

`crates/fh6-clusters/src/common/`
- `ShiftLights` logic (outside-in, 0 ms attack, ≤ 50 ms release, 10 Hz limiter strobe, reduced-flash breath): yes. Its `analog15` jewel optics: no (straight chord of faceted batons, own draw).
- `VirtualLight`, `GearGlyph` and `hero_gear.rs`, `SpeedReadout` and `speed.rs`, `label.rs` (MicroLabel, LogoZone): yes.
- `race::format_fixed` for shot-group deltas if they are ever shown as figures: yes.
- `tach.rs` limiter hysteresis pattern (on at shift, off 120 rpm below): yes, as a pattern for the baton stages.
- `needle_dial.rs`: no for the dial; its facet-swap needle (`draw_needle`) only if it can take an off-screen pivot (the build thread checks).
- `bezel.rs`, `glass_plate.rs`, `liquid.rs`, `ribbon.rs`, `seg7.rs`, `gball.rs`, `tyre_slip.rs`, `adas_road.rs`, `signed_bar.rs`, `scaffold.rs`: no.

`assets/clusters/rattrapante_sector/prebuild/`
- `spun_titanium_arc_rail` (4096², `_normal`, `_rmh`): yes, for the rail and the wheel face. The sheet and two 512² crops of the Drive master were viewed at 1:1: clean grain, no banding or seams in those crops. The disc edge and alpha fringe were not inspected.

`tools/asset-forge/src/hero/`
- `mat::polished` (pink-gold hand frame, baton facets, clamp jaws), `mat::spun` (wheel), `mat::jewel` (ruby), `mat::sapphire`, `mat::lume`: yes. No blued-steel material: gap.

Other dashes' swatches: `polished_steel_matcap` (PaganiHorologerie) for the clamp jaws and screw heads: yes. `brushed_titanium` (KoenigseggGyro), `brushed_steel_linear` (BugattiTourbillon): no.

LIBRARY GAP lines, checked:
- Blued-steel hand material: confirmed, smaller. The thin-film maths is in the kit; iron n, k for the substrate (or a Blender thin-film recipe) is what is missing.
- Lume baton sprite: corrected to a faceted pink-gold baton (unlit and lit-inlay keys, 30 px, 1:1). Procedural SDF facets lit by `VirtualLight` may be enough; the sprite is optional.
- Pink-gold polished matcap: withdrawn (covered by `mat::polished`).

### What the build thread can skip

- Fetching and viewing references (19 photos, above).
- The fan geometry for both views (answer 2, corrections).
- Answers 3 to 8.
- The five-golden inspection and the reuse gate (rerun only if `main` changed the kit or `common/`).
- A first design brief: `D:\FH6\dashes\rattrapante_sector\research\DESIGN_INPUT.md` (layout in proportions, colours, type, hands, mechanism parts, signature moment, sibling distinctness).

### What is still open

- Whether `clutch` moves during an automatic shift (check C).
- The unreachable late band with the fallback shift rpm (board).
- How long a real catch-up takes (no slow-motion source found).
- The L001.1's column count; the Double Split's 6 o'clock baton.
- Iron optical constants for the blued-steel swatch.
- The swatch's disc edge and alpha fringe at 1:1.
- Copying ref_14 to ref_19 to the Drive `references` folder.
- AiM thresholds, Daniels and *Theory of Horology*, not read.
- The board confirms the flat gear lens does not read as VernierLoupe's or SapphireMystery's lens.

### Measured on the photos (2026-12-22)

| What | Photo | Measured | The dash |
|---|---|---|---|
| Teeth of the split-seconds wheel | ref_03 (Lange L001.1) | about 176, a pitch of 2.05 degrees | 180 of 2 degrees, so a tooth is no longer than its pitch at our 480 px radius |
| The same | ref_12 (Patek CHR 29-535 PS) | 292, a pitch of 1.23 degrees | not taken: only a blur on a pull |
| Width of the wheel's ring | ref_03, ref_12 | 0.14 to 0.16 of its radius | 61 px of flat ring and 9 px of teeth on 480 px: 0.146 |
| Steel flats against the bright bevels | ref_12 | flats about sRGB 130 (0.22 linear), fine straight grain | arms and ring at a median of about 0.15, highlights up to 0.75 |
| Gold border against the lume of the minute hand, at its widest | ref_06, at 6x | lume 65 % of the hand's width, about 18 % of gold on either side | lume 58 %, 21 % of gold: at 22 px a border of 18 % would leave the flat under 1.5 px between its bevel and the slot's edge |
| Batons | ref_06, at 2x | two long facets on one ridge, hipped ends, no flat top | the same |
| Double baton, luminance of the lit and the dark facet | ref_06, at 3x | 0.71 and 0.05 | 0.37 and 0.05: gold may have a median of 0.30 |
| Its ends | ref_06, at 3x | the inner one a small bright facet; the outer one a block of white lume as deep as the bar is wide | the same; the lume is dark until the limiter |
| Rose gold, green and blue as a share of red, by luminance | ref_06 | 0.47 and 0.25 at 0.05; 0.58 and 0.33 at 0.25; 0.61 and 0.36 at 0.37; 0.72 and 0.54 at 0.70 | 0.48 and 0.25 at 0.05; 0.56 and 0.32 at 0.37 |
| Steel flat, luminance and tint | ref_12 | 0.18, green 1.07 and blue 1.08 of its red | ring 0.14, 1.04 and 1.06 |
| Ruby, green and blue as a share of red | ref_03, ref_12 | 0.20 to 0.22, 0.38 to 0.57, at a luminance of 0.19 to 0.23 | set to 0.19 and 0.48 |

Lead · Design confirmed the ring, the still ruby, two steel pins on the wheel and the 180 teeth on 2026-12-22. The carbon is on the main plate only; the scale is printed on a plain satin flange, as on the RM 50-03.
