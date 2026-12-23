# GlyphDotMatrix: research note

Build #21, catalog row 6, category Retro, Target `concept`, family Modern Digital 2027, view cockpit only. Pre-researched 2026-11-28 by the thread 'Research the upcoming dashes ahead' before this dash's own thread started. The dash thread checks every point at step 1 and extends it. Facts, maths and ideas only: the layout is designed on the Penpot board after LIBRARY DONE.

Labels: **Cited** means read on 2026-11-28 from the source linked. **Computed** means worked out here from cited or brief values, with the inputs and numbers shown (Python 3 with numpy). **Our reading** is a conclusion or proposal for this dash, open to the direction check. "Unconfirmed" marks a lead that step 1 must still check. The shared web-fetch budget ran out early in this run, so pages were read through GitHub (the Nothing developer kit, the Ndot specimens, two LED datasheets), the PC's built-in browser (Engadget, Beebom, The Drive) and two fetches (Fonts In Use, Hagerty). Pages found but not read are listed in section 10 as leads for step 1.

**Earlier work.** `git log --all -- crates/fh6-clusters/src/clusters/glyph_dot_matrix` shows only three commits, none of them design work: `33dcc78` (2026-11-22, the Phase 7 scaffold), `33580f3` (2026-11-27, a fix phase that carried the scaffold) and `2d1f114` (2026-11-28, the code re-cut). No branch name contains `glyph` or `dot`. The real earlier work is the **v1 tiny-skia dash** `crates/fh6-clusters/src/clusters/glyph_dot_matrix.rs` (205 lines, from the initial import `f1b3a3c`, removed by `33dcc78`; its goldens went in `e629575`, "Remove v1"). It drew exposed PCB traces, a field of registration crosses, five perimeter "glyph strips", a circular dot-matrix tach of rings and stations with an inner power ring, a 5×7 dot gear, 7×9 dot speed digits and "OP-1 synthesizer" readout modules with a torque figure (`hp * 5252 / rpm`, imperial; an earlier version used `hp * 0.5`, flagged in `docs/specs/phase-8-materials-and-shaders.md`). AGENTS.md also points to a later copy at `21e8a06:crates/fh6-clusters/src/legacy/glyph_dot_matrix.rs`; that commit is not in this clone, so step 1 checks it. The catalog's Risk line records why it failed: rings and a canvas-wide grid dominated and the gear was tiny. `2e4d190` (2026-11-23) marked the dash started in the old table, but no Phase 7 branch or commit followed. Step 1 must look for a Penpot page `07 · GlyphDotMatrix` from before 2026-11-27 (this run had no Penpot access).

## 1. The benchmark

**The one benchmark: the Glyph Matrix on the back of the Nothing Phone (3)**, read through its official developer kit. The category note says the phone is "a benchmark for the dots, not the subject": the review measures the dot optics against it, while the subject stays the LED dot-matrix display of the 1980s (see 1.2).

### 1.1 What makes the Glyph Matrix recognisable

| # | Feature | Label and source |
|---|---|---|
| B1 | A 25 × 25 addressable grid on Phone (3) (13 × 13 on Phone (4a) Pro); a frame is a 25 × 25 integer array. | **Cited**, GlyphMatrix Developer Kit README, "Supported Devices" and `setMatrixFrame(int[])` |
| B2 | Only a disc of the grid is populated. Counting the kit's LED-allocation figure gives 489 lit positions and 136 empty corners; row widths from top to bottom are 7, 11, 15, 17, 19, 21, 21, 23, 23, then seven rows of 25, then the mirror. | **Computed** from `image/23111_25111_LED_allocation.svg` (625 drawn cells: 487 white plus 2 inside yellow markers, 134 at 10% opacity plus 2 outside yellow markers) |
| B3 | The mask is exactly "every cell whose centre lies within 12.5 pitches of the centre cell": that rule gives 489 and reproduces every row width; 12.25 gives 481 and 12.6 gives 497. π × 12.5² = 490.9. | **Computed** |
| B4 | Each object has a brightness of 0 to 255 (0 is LED off); objects also take position, rotation, scale 0 to 200 and transparency. A frame stacks at most three objects, one per layer (top, middle, low). | **Cited**, README, `GlyphMatrixObject.Builder` and `GlyphMatrixFrame.Builder` |
| B5 | Text is a first-class object (`setText`), so the matrix is read as a character display as well as a picture. | **Cited**, README |
| B6 | Toys respond to the back button (short press cycles, long press sends "change") and may use the gyroscope and accelerometer; Nothing names a "Magic 8 Ball" and a "Leveler" toy. An always-on toy is woken once a minute (`EVENT_AOD`). | **Cited**, README, "User Interaction with Glyph Button" and "Toy with AOD capability" |
| B7 | The house typeface Ndot was designed in 2021 by Colophon "for exclusive use by tech company Nothing". | **Cited**, Fonts In Use, Ndot |
| B8 | The Nothing wordmark sits on a 5-row grid of round dots: horizontal pitch 30.7 px with 30 px dots (dots touch along a row), vertical pitch 46.2 px (cells 1 : 1.5). Ndot 57 is a 5 × 7 face whose dots also touch within strokes. | **Computed** by pixel runs on the specimen `Ndot-55a.png` in the fan repository xeji01/nothingfont (a lead, not a maker source); Ndot 57 chart in the same repository |
| B9 | "The matrix is made of 489 LEDs"; it shows "monochromatic images", replaces the flashing light strips of earlier Nothing phones, and is driven by a button under the glass back. Uses named: notifications, weather and battery widgets, a stopwatch, a "low-res mirror", a camera countdown, games. | **Cited**, Engadget hands-on (1 July 2025) |
| B10 | "489 micro LEDs" acting as a secondary screen; nine toys at the time of writing (digital clock, battery, solar clock, Glyph mirror, spin the bottle, rock paper scissors, Magic 8 Ball, Leveller, stopwatch); a volume animation; manual or auto brightness; always-on toys "with reduced brightness"; two sound engines, "Diode" and "Chemical", each with its own animations. | **Cited**, Beebom Glyph Matrix guide |
| B11 | The physical diameter and dot pitch of the matrix. | Unconfirmed: no source read here gives them; step 1 looks for a teardown or the spec sheet |

**Our reading of B1 to B8:** the Glyph look is (a) round dots, never squares; (b) off positions read as dark glass, with no glowing grid; (c) grey levels per dot (a 256-step image, not on/off); (d) text and pictograms that are clearly built from the same dots; (e) a hard circular silhouette made of whole dots. The dash keeps (a) to (d). It does not copy the disc as a big circle: a 25 × 25 disc would bring back the canvas-wide grid that failed v1. It may use the disc at small size (the class badge or the operating-point cluster).

### 1.2 The era technology for the Retro line

The Retro category asks for "one named instrument or display technology of its era, drawn as that technology really looks". The named technology here is **the LED dot-matrix display: 5 × 7 and 8 × 8 modules and the matrix scoreboards built from them**.

| # | Fact | Label and source |
|---|---|---|
| E1 | A common 8 × 8 module (1088AS) is 32 × 32 × 8 mm with 3 mm red dots (625 to 630 nm), a black face and a white body, wired row-cathode, column-anode, 20 mA per LED. | **Cited**, 1088AS datasheet (hosted on GitHub, d2r2/go-max7219/docs) |
| E2 | Its pitch is 32 ÷ 8 = 4 mm, so dot ÷ pitch = 0.75 and the lit fraction of the face is π(0.75)² ÷ 4 = 0.44. | **Computed** |
| E3 | Such modules are multiplexed: a driver (MAX7219) scans 8 digits at 500 to 1,300 Hz, typically 800 Hz, and sets brightness in 16 PWM steps (maximum 31/32 or 15/16 duty). | **Cited**, MAX7219/MAX7221 datasheet, electrical characteristics and Table 7 |
| E4 | 5 × 7 character modules are sold in 17.2 mm and 30.5 mm heights (Kingbright TA07/TC07 and TA12/TC12 families). | **Cited** from the RS listing titles; dot diameter and pitch unconfirmed (the datasheets were not read) |
| E5b | The 1987 Corvette C4 cluster is LCD under a polarising film, with "bar-graph speedometers", a Eurostile typeface and words rather than icons; it is hard to read in sun and shows "typical, old LCD ghosting". | **Cited**, The Drive, "C4 Corvette Start-Up Sequence Proves Digital Dashes Used to Be Sick" |
| E5 | Period production cars rarely used LED dot matrices. The Lagonda Series 2 (prototype October 1976) used "graphic and digital solid-state displays", then gas plasma, CRT and vacuum fluorescent; the Corvette C4 had "three LCDs as standard"; the 300ZX (Z31) a "colourful bar chart"; the Citroën BX 19 Digit a "digital and graphic display of the speed". | **Cited**, Hagerty UK, "12 favourite retro digital dashboards, volume one" |

**Our reading:** the 1980s car dashes the lead suggested (Lagonda, C4) are LED-segment, plasma, LCD and VFD, not dot matrices, so they are period mood, not the technology to draw. The true dot matrices of that decade were scoreboards, destination signs and character modules. Two consequences: the dash borrows the **scoreboard** grammar (big character cells, a dot bar, a dot graph) rather than any car's layout, and it stays clearly apart from `RetroCyber`, which recreates the Supra A70's vacuum-fluorescent meter (segments, cyan phosphor, a filter glass). Better real target: none found that beats the Glyph Matrix for dot optics; if step 1 wants a period anchor for the review sheet, an 8 × 8 or 5 × 7 LED module photographed lit and unlit is the one to add.

### 1.3 The period hardware it is faithful to

**Named hardware:** the Hewlett-Packard HDSP-2000 family of 5 × 7 LED character displays (four characters per package, red glass on a ceramic base) and the epoxy 5 × 7 and 8 × 8 dot-matrix modules of the same era, seen through the contrast filters HP specified for them. A scoreboard or message board of the 1980s is the same parts at large scale, so the dash reads as one panel of such a board.

| # | Property | What the real hardware does | Label and source |
|---|---|---|---|
| P1 | Package and glass | HDSP-2010 and -2030 are "among the few displays ever made to use a red glass and ceramic package"; "most similar displays of this era are manufactured with much cheaper red epoxy". The family came in red, yellow and green. | **Cited**, Industrial Alchemy, HP HDSP-2xxx series |
| P2 | Face | A dot-matrix package "uses a dark ceramic substrate"; indoor displays are "designed for low reflectance" so unlit elements match the package. The 1088AS has a black face and white body. | **Cited**, HP/Agilent AN 1015; 1088AS datasheet |
| P3 | Cell | 5 × 7 dots, usually separated by one blank row and column so the real cell is 6 × 8. | **Cited**, Wikipedia, Dot-matrix display |
| P4 | Pitch | 1088AS: 4 mm pitch, 3 mm dots, dot ÷ pitch 0.75 (E1, E2). HDSP-2000 dot size and pitch unconfirmed (datasheet PDF could not be read; step 1 reads the HP 1986 Optoelectronics catalogue on bitsavers). | **Cited** and **Computed**; unconfirmed for HP |
| P5 | Colour | LEDs "were primarily red in color for the first decade"; in the late 1980s AlInGaP gave efficient red and amber; the "green" of the time "was hardly green at all, mostly yellow"; efficient blue arrived only in the late 1980s. AN 1015 names standard red at 655 nm, high-efficiency red 635 nm, yellow 583 nm and green 565 to 569 nm. | **Cited**, Wikipedia, LED display (History); AN 1015 |
| P6 | Filter over the face | Dim rooms: a red long-pass filter (cut-off 600 to 630 nm, 60 to 75% transmission for 655 nm red); moderate: 35 to 50%; above 200 footcandles a neutral grey at 18 to 25%. Grey attenuates ambient light twice and emitted light once. Circular polariser (10 to 12%) to kill specular reflections; a 45° louvred filter "similarly to a venetian blind" narrows the view to 60°. Untextured filters are tilted forward so reflections miss the viewer. Wavelength filters "are not recommended for sunlight ambients". | **Cited**, AN 1015 |
| P7 | Persistence | No phosphor and no liquid crystal: the dot follows its drive current, so there is no afterglow (unlike VFD phosphor) and no LCD smear (the C4's "typical, old LCD ghosting", E5b). Grey comes only from PWM (16 steps on the MAX7219). | **Our reading** from E3 and E5b; a rise-time figure is unconfirmed |
| P8 | Ghosting | Multiplexed LED matrices show a faint "ghost" of lit dots in the next scanned row or column when the driver does not blank between rows; TI and a US patent treat it as a known fault ("downside" and "upside" ghosting). | **Cited** as titles only (TI SLVAFM7 contents; US 8,659,514 title); the look is **Our reading** |
| P9 | Night | The display is emissive; at night only brightness changes, set by PWM duty (MAX7219: 16 steps) or by auto-brightness (the Glyph Matrix offers auto or manual brightness, and always-on toys run "with reduced brightness"). Under a red filter the unlit dots stay near-black and the lit dots bloom slightly in the filter and lens. | **Cited** E3, B10; the bloom is **Our reading** |

**Our reading: what "realistic" means here.** (1) The face is near-black ceramic or epoxy behind a tinted filter, not pure OLED black: unlit dots are visible as darker, slightly domed wells only where the cell or track exists. (2) Lit dots are one saturated LED colour with a hot core and a soft halo inside the lens, never a flat disc. (3) The filter adds one faint specular sheet, tilted, as AN 1015 prescribes, moving with the virtual light. (4) No afterglow and no smear; optional faint ghost dots at about 3% in the row below lit dots, off by default (it is a fault). (5) At night only the lit level drops; the filter and wells stay.

### 1.4 What the user can change, and the period default

| Part | Maps to | Period-correct default |
|---|---|---|
| Lit dot colour (gear, speed, bar) | palette `primary` (`primary_text` for small cells) | high-efficiency red, about 635 nm (AN 1015); approximate sRGB `#FF3A1A` (**Our reading**; step 1 converts 635 nm with the CIE 1931 tables) |
| Shift super-dots and strobe | palette `shift` | yellow 583 nm, approximate `#FFC21A`, the period's second LED colour |
| Dyno power dots | palette `accent` at ≤ 30% luminance | same red, dimmer |
| Dyno torque ring dots | palette `secondary` | amber (late-1980s AlInGaP), approximate `#FF8A1A` |
| Unlit wells | role `ink_ghost` | the brief's inkGhost |
| Filter tint | `config.extra` `GlyphDotMatrixFilter`: `red`, `grey`, `amber`, `none` | `red` long-pass (P6) |
| Filter louvre and polariser sheen | `config.extra` `GlyphDotMatrixLouvre` (bool) | on, faint |
| Ghost dots (multiplex fault) | `config.extra` `GlyphDotMatrixGhost` (bool) | off |
| Dot shape ratio | `config.extra` `GlyphDotMatrixDot`: `module` (0.75) or `ndot` (touching) | `module` (0.75, 1088AS) |
| Micro-labels | font role (the user's swappable font) | Titillium Web 600 (the brief); the dot glyphs stay bitmaps |
| Brightness and night level | the host's global brightness and `reduced_flash` | full; reduced flash swaps the strobe for the 2 Hz breath |

Random and custom palettes stay allowed (house rule); a non-LED colour such as blue is a user choice, not the default (blue LEDs were not efficient until the late 1980s, P5).

## 2. Reference photos

| # | What it shows | URL | Saved (D:, 2026-12-01) |
|---|---|---|---|
| 1 | Glyph Matrix LED allocation, Phone (3) 25 × 25 and Phone (4a) Pro 13 × 13 | https://github.com/Nothing-Developer-Programme/GlyphMatrix-Developer-Kit/blob/main/image/23111_25111_LED_allocation.svg | `D:\FH6\dashes\glyph_dot_matrix\references\ref_01_glyph_matrix_led_allocation.svg` (also on Drive) |
| 2 | Nothing wordmark on its 5-row dot grid, with the Ndot alphabet | https://github.com/xeji01/nothingfont/blob/main/assets/Ndot-55a.png | `D:\...\references\ref_02_ndot_wordmark_grid.png` (also on Drive) |
| 3 | Ndot 57 full character set (5 × 7, touching dots) | https://github.com/xeji01/nothingfont/blob/main/assets/Ndot-57glyph.png | `D:\...\references\ref_03_ndot57_character_set.png` (also on Drive) |
| 4 | Ndot 55 text sample | https://github.com/xeji01/nothingfont/blob/main/assets/comparisonb.png | `D:\...\references\ref_04_ndot55_text_sample.png` (also on Drive) |
| 5 | 1088AS 8 × 8 LED matrix: schematic, data and product photo (black face, round dots) | https://raw.githubusercontent.com/d2r2/go-max7219/master/docs/LED8x8_1088AS.pdf | `D:\...\references\ref_05_1088as_8x8_led_matrix_datasheet.png` (page 1; also on Drive) |
| 6 | Nothing Phone (3) back with the Glyph Matrix lit (official) | https://intl.nothing.tech/products/phone-3 | the page has no fetchable stills; the official press images are `ref_30`, `ref_31`, `ref_32` (via Design Milk) |
| 7 | Glyph Matrix close-ups and toys in use | https://www.engadget.com/mobile/smartphones/nothing-phone-3-hands-on-dot-matrix-glyph-flagship-phone-173019742.html | `ref_37`, `ref_38`, `ref_39_engadget_glyph_*.jpg` |
| 8 | Glyph Matrix guide with toy screenshots | https://gadgets.beebom.com/guides/nothing-phone-3-glyph-matrix-guide | `ref_40_beebom_battery_toy.jpg`, `ref_42_beebom_custom_animation.jpg` |
| 9 | Kingbright TA07 5 × 7 module | https://uk.rs-online.com/web/p/led-displays/1451359 | RS refused (HTTP 403); the maker's datasheets instead: `ref_28_kingbright_ta07_11srwa.pdf`, `ref_29_kingbright_ta07_11ewa.pdf` (no lit photo) |
| 10 | Corvette C4 cluster start-up (period mood) | https://www.thedrive.com/news/c4-corvette-start-up-sequence-proves-digital-dashes-used-to-be-sick | page is video; the cluster still is `ref_45_hagerty_corvette_c4_dash.jpg` |
| 11 | Lagonda Series 2 dash (period mood) | https://www.hagerty.co.uk/articles/lists/12-favourite-retro-digital-dashboards-volume-one/ | `ref_44_hagerty_lagonda_dash.jpg` |
| 12 | Oblivion screen graphics (GMUNK), the brief's layout reference | https://gmunk.com/OBLIVION-GFX | `ref_46_gmunk_oblivion_hud_03.jpg` |
| 13 | Stadium scoreboard history (matrix boards) | https://www.athleticbusiness.com/facilities/stadium-arena/article/15152114/how-scoreboards-and-video-displays-have-evolved | refused (HTTP 403); see 11.2, correction C4 |
| 14 | HP HDSP-2010 5 × 7 LED display on a breadboard (red glass package) | https://raw.githubusercontent.com/anachrocomputer/testHDSP2000/master/HDSP2010breadboard.jpg | `ref_06_hdsp2010_breadboard.jpg` (on Drive under its fetch name) |
| 15 | HP HDSP-2010 close-up, lit dots behind red glass | https://raw.githubusercontent.com/anachrocomputer/testHDSP2000/master/HDSP2010display.jpg | `ref_07_hdsp2010_display_lit.jpg` (on Drive under its fetch name) |
| 16 | HP HDSP-2xxx packages and die photos | https://www.industrialalchemy.org/articleview.php?item=750 | `ref_19` to `ref_27_ia_*.jpg` (nine full-size photos) |
| 17 | HP/Agilent AN 1015, contrast filter figures and tables | https://www.hpmemoryproject.org/an/pdf/an_1015.pdf | `ref_17_hp_an1015_contrast_filters.pdf` |
| 18 | HDSP-2000 family application note (heights, spacing, colours) | https://docs.broadcom.com/wcs-public/products/application-notes/application-note/398/296/5953-7787.pdf | `ref_18_broadcom_hdsp2000_appnote.pdf` |
| 19 | HDSP-2000 unlit macro (glass, dice, bond wires) and VQC10D opened, CC BY-SA 4.0 | https://commons.wikimedia.org/wiki/File:HDSP2000.jpg , https://commons.wikimedia.org/wiki/File:VQC10D_1.jpg | `ref_34_commons_hdsp2000.jpg`, `ref_35_commons_vqc10d.jpg` |

Drive `references` folder: https://drive.google.com/drive/folders/1KDjkcKpIUOs6W8Q3WuyzNPlhBq_1gl8L (`G:\My Drive\FH6 WheelDash v2 - 4K Masters\glyph_dot_matrix\references\`), with `SOURCES.md`. Since 2026-12-01 the full set is on the external drive, `D:\FH6\dashes\glyph_dot_matrix\references\` (34 reference files and its own `SOURCES.md` with URL, credit and pixel size per file; the Drive folder still holds only rows 1 to 5, 14 and 15).

## 3. How the real thing behaves, with motion notes

The benchmark is not a car display, so these are the behaviours of LED matrices and the Glyph Matrix, then what the dash does in each state.

- **Switching.** An LED has no thermal lag: a dot is on or off within one scan, and grey comes from PWM duty (16 steps on the MAX7219, 256 levels per object on the Glyph Matrix) (**Cited** E3, B4). **Our reading:** dots never fade like filaments; a transition is a step in brightness, optionally across a few frames, never a blur or a slide of the dot itself.
- **Scanning.** Multiplexing at about 800 Hz is invisible to the eye (**Cited** E3). Our reading: no scan-line or flicker effect is drawn; it would read as a fault and cost flash budget.
- **Motion on a matrix is quantised.** Content moves by whole dots (marquee, raster wipes), and rotation and scale on the Glyph Matrix resample onto the grid (**Cited** B4 for the parameters; the resampling is **Our reading**). The dash moves light between dots, never the dots.
- **Contrast with LCD.** The C4's LCD ghosts and lags (**Cited** E5b); an LED matrix does neither. Our reading: the dash must feel instant; the only softness is the 1 to 2 dot leading edge.
- **Idle on the phone.** Always-on toys run at reduced brightness and are woken once a minute (**Cited** B6, B10). Our reading: the dash's idle dims nothing by itself (the house rule says idle is still), but the ghost dots sit at the phone's "reduced" level, well under the lit level.
- **Start-up / greeting.** Unconfirmed for the phone. Proposal: the 11 super-dots and the 64 × 3 bar light outside-in in one 400 ms raster, the gear cell draws `N` row by row, then idle. Shut-down is the host hiding the dash.
- **Idle.** Static apart from telemetry: the operating point sits at idle on the dyno, ghost 8s at inkGhost, no breathing (house rule: idle is still).
- **Cruise.** Bar fill tracks rpm by whole dots with a 1 to 2 dot soft leading edge (a brightness ramp, not a sub-dot position); the dyno shows what has been learned.
- **Pull to the limiter.** Super-dots fill outside-in by shift fraction; the operating-point cluster climbs the learned curve; past the learned peak-power column the bar dots beyond it drop to 60%.
- **Limiter.** Only the super-dot row strobes, 10 Hz at 50% duty (3 on, 3 off frames at 60 Hz; 6 and 6 at 120 Hz, **Computed**); 2 Hz breath in gentle mode.
- **Gear change.** The brief's 50 ms re-raster is 3 frames at 60 Hz and 6 at 120 Hz (**Computed**): the new glyph is complete from frame 1, rows step 0.6 to 1.0 from top to bottom.
- **Braking.** No dot behaviour in the benchmark. Proposal in section 5.
- **Drift / lateral G.** The Leveler toy (**Cited** B6) is the real precedent for a matrix reading an accelerometer. The brief moves the dot sheen azimuth and a 0, 2 or 4 px parallax with lateral G.
- **Reverse / neutral.** Glyphs `R` and `N` in the gear cell (original bitmaps).

## 4. The maths

No row in "Real geometry and maths". The dash does use one derived quantity and one learned table, so the unit tests can assert these:

- **Torque.** Since main `60c99c9` the decoder reads the game's `torque` field (Data Out offset 264; the page states no unit, Forza Motorsport sends N·m; `crates/fh6-core/src/telemetry.rs`), decoded, offset confirmed at check C. Fallback and cross-check from the long-verified power: τ = P × 60 ÷ (2π × rpm), P in W, τ in N·m. 300 kW at 6,000 rpm gives 477.5 N·m (**Computed**). A unit test feeds a packet with both and asserts the two agree within 2% when rpm > 1,000 (Our reading: the tolerance is a guess; check C sets it). Guard rpm below 300: no derived sample. The v1 imperial form `hp × 5252 ÷ rpm` gives lb·ft and must not return.
- **Where the curves cross.** On a dyno sheet with hp and lb·ft on one numeric axis the curves cross at 33,000 ÷ 2π = 5,252 rpm; with kW and N·m they cross at 60,000 ÷ 2π = 9,549 rpm (**Computed**). Our reading: plot power and torque each normalised to its own learned peak, so no false crossing appears and units do not change the drawing.
- **Bin width.** 64 bins from idle to max rpm: 800 to 8,000 gives 112.5 rpm; 1,000 to 12,000 gives 171.9; 700 to 4,500 (diesel) gives 59.4; 0 to 16,000 (EV-like) gives 250 (**Computed**).
- **Samples per bin.** At 60 Hz, rpm rising at 3,000, 6,000, 10,000 and 15,000 rpm/s moves 50, 100, 167 and 250 rpm a frame (**Computed**), so fast first-gear pulls skip bins on narrow tables. Fill every bin between the previous and current sample (linear in rpm) so the curve has no holes. Test: a sweep at 15,000 rpm/s over 800 to 8,000 leaves no empty bin.
- **Learned shift hint (optional, derived).** With per-gear speed ÷ rpm learned live (allowed derived value), the best upshift rpm r* in gear g is where P(r*) = P(r* × k_{g+1} ÷ k_g), k = speed ÷ rpm. More honest than "peak power" for cars with flat curves; label it learned, not MODEL.
- **Dot geometry checks (Computed from the brief).** Gear cell 5 × 7 on 30 px: 150 × 210 px. Speed: 3 cells of 5 × 7 on 16 px with one blank column between cells, 17 columns, 272 px wide, cap 7 × 16 = 112. Bar 64 × 18 = 1,152 px, inside the 1,440 px envelope. Dot ÷ pitch: brief gear ≥ 24 ÷ 30 = 0.80 (lit fraction 0.50); 1088AS 0.75 (0.44); Ndot about 1.0 along a row (0.79).

## 5. Telemetry mapping

| Visual part | Input | Status | Transform |
|---|---|---|---|
| 11 super-dots (shift strip) | `rpm`, `shift_rpm` | verified | outside-in count by `shift_fraction`; strobe at limiter |
| 64 × 3 dot bar | `rpm`, `idle_rpm`, `max_rpm` | verified | (rpm − idle) ÷ (max − idle) × 64, soft 1 to 2 dot edge |
| Gear glyph 5 × 7 | `gear` | verified | original const bitmaps for R, N, 1 to 10, then "10+" handling (section 6) |
| Speed 3 cells | `speed`, `unit` | verified | rounded, hysteresis 0.5 unit; ghost 8s |
| Dyno power dots | `power`, `throttle`, `rpm` | verified | at throttle ≥ 0.95, bin max of P (ignore P ≤ 0) |
| Dyno torque ring dots | `torque` | decoded, offset confirmed at check C | bin max at throttle ≥ 0.95; fallback τ = P × 60 ÷ (2π rpm) from verified power |
| Operating point 2 × 2 | `rpm`, `power` | verified | current bin and normalised P |
| Peak crown, 60% dim beyond | learned table | derived | argmax of power bins |
| Boost shy column | `boost` | verified | psi or bar by unit setting; hidden when 0 for NA cars |
| Sheen azimuth, parallax | `g_lat` | verified | azimuth = atan2(g_lat, 1); 0, 2, 4 px steps |
| Dyno reset | `car_ordinal` | verified | clear both [f32; 64] on change |
| Class badge (shy) | `car_class`, `car_performance_index` | decoded, offset confirmed at check C | PI number as 3 dot digits; the class index's mapping to letters is unverified, so show the letter only after check C |
| Cylinder count under the dyno (shy) | `num_cylinders` | decoded, offset confirmed at check C | a row of n dots (0 for EVs), the dyno sheet's "engine" line; fallback: hide |
| Drivetrain word (shy) | `drivetrain` | verified field | FWD, RWD, AWD as a 3-letter dot word |
| Brake under-row | `brake` | verified | 64 × 1 row under the bar fills from the right |

The brief's "car ordinal / class / PI → dyno reset and a shy class badge" holds since main `60c99c9` (class and PI are decoded); the letter mapping of the class index is the one open point.

**What the game cannot send** (only what is absent from the 88 Data Out fields: the phone functions of the benchmark):

- **Phone notifications, clock, battery, timer toys.** Replacement A (**recommended**): a "pull counter" scoreboard: a small dot tally of full-throttle pulls that have added data to the dyno this session, so the viewer sees the curve being learned. B: a session timer built from timestamp, shown only when stopped.
- **Weather and volume widgets.** A (**recommended**): a "volume" bar reborn as a throttle meter, a 9-dot column that fills with `throttle` like the phone's volume animation. B: a fuel column from the decoded `fuel` field (decoded, offset confirmed at check C), hidden when the game sends 0.
- **Solar clock and digital clock toys.** A (**recommended**): a scoreboard clock that is real race data: `current_lap` or `current_race_time` in small dot digits while a race runs (decoded, offset confirmed at check C), and nothing in free roam. B: gear-by-gear "innings", a row of 10 small dot columns, each the best 0-to-limit time of that gear learned from speed and timestamp.
- **Coolant and oil lamps of a period dash.** Truly absent. A (**recommended**): leave them out and give the space to the dyno. B: a lateral-G "Leveller" (the Glyph toy precedent, B10): one bright dot sliding in a 9-dot track in whole-dot steps.
- **Glyph mirror, spin the bottle, 8 Ball and button toys.** No equivalent; nothing drawn.

## 6. Edge cases

- **Max rpm 0 or tiny, idle near or above max.** Bar and bins disabled when max − idle < 500 rpm; the dash shows gear and speed only; no division by zero (decoder note: `max_rpm` can be 0, idle can exceed it).
- **12,000+ rpm engines.** 171.9 rpm bins; fill between samples. **Diesels (4,500).** 59.4 rpm bins, fine.
- **EVs.** No idle, one gear, rpm may reach 16,000+: use idle 0, still 64 bins; gear cell shows `1` or `D` per the house gear rule (step 1 checks `Gear`); `num_cylinders` is presumably 0 (unconfirmed, check C), so the cylinder row hides. Power and torque are real, so the dyno works and is most interesting here.
- **Decoded fields not yet confirmed (torque, class, PI, cylinders, fuel, lap data).** Each has a fallback or hides: torque falls back to the power derivation, the badge and cylinder row hide when the value is 0 or out of range (PI outside 100 to 999, cylinders outside 0 to 16).
- **Reverse, neutral.** `R`, `N` glyphs; dyno learning paused (power in reverse is not a pull).
- **Gear above 10.** Two-digit gears do not fit one 5 × 7 cell at 30 px: use two cells at 22 px pitch for 11+ (check against cap rule) or clamp the learned table index at 10 as the brief's `[f32; 10]` already does.
- **mph and km/h, hp and kW.** Speed by `unit`, power readouts by `power_unit` (Signals keeps them separate). The dyno is unitless after normalisation.
- **Limiter bounce of about 50 rpm a frame.** Hysteresis of one dot on the bar and 100 rpm on the super-dot threshold; the strobe latches for 150 ms.
- **Spikes and crashes.** Clamp G before the sheen; cap power samples at 1.5 × the running 95th percentile so a crash spike cannot crown a false peak.
- **Airborne.** Wheels free, rpm flares at full throttle with low power: the max-per-bin rule ignores low values, so the curve is safe. Add a check that P > 0.25 × current bin value before replacing, to keep a flare from shifting the operating point oddly (Our reading).
- **Stale or paused stream.** The host hides the dash. On return the dyno keeps its data for the same car ordinal.
- **Palette extremes and random palettes.** Dot core 40% toward white keeps low-luminance palettes visible; the 1 px rim at 35% gives shape on near-white palettes. Test with black-on-black and white primaries.
- **Font swap.** The gear and speed are dot bitmaps, not the font; only the Titillium Web micro-labels follow the user's font.
- **Reduced-flash mode.** Super-dots breathe at 2 Hz; gear re-raster drops to a single-frame swap.
- **Colour only.** Shift stages are also a count of lit super-dots; the peak-power dimming is also a 3-dot crown position.
- **OLED subpixels.** On a 65-inch 4K panel one pixel is 0.375 mm, so a 30 px pitch is 11.2 mm and a 16 px pitch 6.0 mm; at 0.75 m a 16 px pitch subtends 27.5 arcminutes (**Computed**). Dots that small must be drawn with fwidth antialiasing on even pitches, as the brief says, to avoid WRGB moiré.

## 7. Signature moments

**Limiter / shift strobe** (only the super-dot row strobes).
1. **Recommended: scoreboard flash.** All 11 super-dots at 10 Hz, 50% duty, in the shift colour, with each dot's 1 px rim staying lit at 35% during off frames, so the row never vanishes (a real LED cannot do this, but it reads as the lens catching light).
2. **Converging pair.** Outside-in fill completes, then the strobe runs in phase on all 11; in gentle mode the breath peaks from the centre dot outwards over 500 ms.

**Gear change.**
1. **Recommended: the brief's re-raster** (new glyph present from frame 1, rows 0.6 to 1.0 top to bottom in 50 ms), plus the dyno operating point snapping to its new bin with no tween, which is how a matrix moves.
2. **Scoreboard roll.** The old glyph scrolls up one dot row per frame while the new rises from below, 7 frames at 120 Hz; reject if it costs the "present from frame 1" rule.
3. **Marquee tick.** A single bright column sweeps across the gear cell left to right in 3 frames, the Glyph-style "loading" gesture; quieter than 2.

## 8. What it needs from the 4K library

The pre-build (PR #18, branch `claude/project-thread-ib67x9`) made **no kit** for this dash: PREBUILD.md lists GlyphDotMatrix under "Dashes with nothing to pre-build" as "procedural only by their briefs", and `kits.rs` has no `glyph_dot_matrix` entry. No `assets/clusters/glyph_dot_matrix/prebuild/manifest.json` exists.

That collides with `CLUSTER_PROMPT.md`, "Asset rules": every cluster ships at least one bespoke ComfyUI and one bespoke Blender asset, and "procedural-only clusters are not accepted". The dash therefore needs physical parts that are independent of the layout:

- Library check against the Retro list (1.3): the library has none of the period dot-matrix parts (red glass or epoxy face, dark ceramic wells, contrast filters, louvres, lit-dot profile); the only near part is the LED cap below.
- Reusable now: `shift_led_32_off` / `shift_led_32_on` (SimPitWall and SimInputTrace kits), 32 px LED caps; close to the 30 px super-dots. Either the brief moves super-dots to 32 px or the sprite is re-run at 30 px. `antiglare_matte_grain` (SimPitWall) for a screen-face grain at 4% luminance or less.

LIBRARY GAP: LED dot lens sprite, domed diffused lens in a black well, off and on keys, at 30 px (super-dots and gear) and 16 / 18 px (speed and bar), 2 px per 4K px master; the physical "LED" each SDF dot sits in; Blender.
LIBRARY GAP: black dot-matrix module face swatch, 4096² seamless, matte black epoxy with recessed round wells at 30 px pitch (variants at 16 and 18 px), normal and roughness passes; the unlit-cell surface inside glyph cells and bar tracks (never a full field); Blender.
LIBRARY GAP: contrast filter sheet, 4096² seamless, in four tints (red long-pass, neutral grey 20%, amber, clear), untextured with very faint micro-scratches, plus its specular sheen map for a forward-tilted sheet (AN 1015); the cover over every dot field; computed (exact transmission per tint) with a ComfyUI scratch layer.
LIBRARY GAP: 45° louvred filter swatch, 4096² seamless, fine black louvres seen face-on at very low contrast with an off-axis darkening table; the "venetian blind" film of AN 1015, optional; Blender.
LIBRARY GAP: lit LED dot core and halo profile table, 256 × 1, per filter tint, measured shape of a domed 3 mm LED behind a filter (hot core, soft halo, no bloom past the well); the realistic lit dot; Blender render of one lit lens, reduced to a radial table.

## 9. Departures and open questions for the board

1. Benchmark is the Glyph Matrix for dot optics, but the subject is the 1980s LED matrix. Does the board show the subject strongly enough to pass the Retro line beside `RetroCyber` (VFD) and `SynthwaveOutrun`? Reason: category check.
2. Brief dots (0.80 of pitch) sit between a real LED module (0.75) and Ndot (about 1.0 along a row). Pick one ratio per element on the board. Reason: B8, E2.
3. Class badge: PI digits now, class letter after check C confirms the index mapping. Reason: telemetry truth (main `60c99c9`).
4. Procedural-only brief versus mandatory bespoke assets: the three LIBRARY GAP parts resolve it. Reason: asset rules.
5. Super-dots 30 px versus the existing 32 px LED cap sprite. Reason: reuse.
6. Gear above 10 in one 5 × 7 cell. Reason: edge case.
7. "Oblivion dot-lattice layout (GMUNK)" is a layout reference only; no dot-lattice field outside cells. Reason: v1 failure.
8. Dyno: power and torque each normalised to their own peak (no false crossing). Reason: section 4.
9. Period default colours (red dots, yellow shift, amber torque) versus the family's `shift` default `#978DFC` (violet). Reason: Retro realism (P5) against the family spec; the board decides which the factory palette uses.
10. Ghost dots: a real fault, off by default; keep it as a setting only if it reads as realism, not as a bug. Reason: P8.

## 10. Sources

**Read in full (GitHub):**
- GlyphMatrix Developer Kit README and LED allocation figure: https://github.com/Nothing-Developer-Programme/GlyphMatrix-Developer-Kit
- Ndot specimens (fan repository, not a maker source): https://github.com/xeji01/nothingfont
- 1088AS 8 × 8 LED matrix datasheet: https://raw.githubusercontent.com/d2r2/go-max7219/master/docs/LED8x8_1088AS.pdf
- MAX7219/MAX7221 datasheet: https://raw.githubusercontent.com/d2r2/go-max7219/master/docs/MAX7219-MAX7221.pdf

**Read (web):**
- Fonts In Use, Ndot: https://www.fontsinuse.com/typefaces/233367/ndot
- Engadget, Nothing Phone 3 hands-on (built-in browser): https://www.engadget.com/mobile/smartphones/nothing-phone-3-hands-on-dot-matrix-glyph-flagship-phone-173019742.html
- Beebom, Glyph Matrix guide (built-in browser): https://gadgets.beebom.com/guides/nothing-phone-3-glyph-matrix-guide
- The Drive, C4 start-up (built-in browser): https://www.thedrive.com/news/c4-corvette-start-up-sequence-proves-digital-dashes-used-to-be-sick
- Hagerty UK, retro digital dashboards: https://www.hagerty.co.uk/articles/lists/12-favourite-retro-digital-dashboards-volume-one/

- Industrial Alchemy, HP HDSP-2xxx (built-in browser): https://www.industrialalchemy.org/articleview.php?item=750
- HP/Agilent AN 1015, contrast enhancement for LED displays: https://www.hpmemoryproject.org/an/pdf/an_1015.pdf
- Wikipedia, Dot-matrix display (built-in browser): https://en.wikipedia.org/wiki/Dot-matrix_display
- Wikipedia, LED display (built-in browser): https://en.wikipedia.org/wiki/LED_display
- testHDSP2000 README (GitHub): https://github.com/anachrocomputer/testHDSP2000

**Found, not read (step 1 reads them):**
- HP 1986 Optoelectronics Designers Catalog (HDSP-2000 dot size and pitch): https://ftp.mirrorservice.org/sites/www.bitsavers.org/components/hp/1986_Optoelectronics_Designers_Catalog.pdf.pdf
- TI SLVAFM7, LED matrix ghosting (contents only loaded): https://www.ti.com/document-viewer/lit/html/SLVAFM7/GUID-B869C3DD-46F3-4A47-871B-9634E02BFFB9
- US 8,659,514, LED matrix ghost image prevention: https://uspto.report/patent/grant/8659514
- Nothing Phone (3) product page (loaded, almost no text): https://intl.nothing.tech/products/phone-3
- GSMArena hands-on (blocked by a bot wall): https://www.gsmarena.com/nothing_phone_3_handson-news-68454.php
- Android Authority, Glyph Matrix: https://www.androidauthority.com/nothing-phone-3-glyph-matrix-3572917
- Nothing community, Ndot57: https://nothing.community/de/d/104-ndot57-the-nothing-typeface
- Kingbright TA07 listing: https://uk.rs-online.com/web/p/led-displays/1451359
- Wikipedia, Aston Martin Lagonda: https://en.wikipedia.org/wiki/Aston_Martin_Lagonda
- Athletic Business, scoreboard history: https://www.athleticbusiness.com/facilities/stadium-arena/article/15152114/how-scoreboards-and-video-displays-have-evolved
- GMUNK, Oblivion GFX: https://gmunk.com/OBLIVION-GFX

**Repository:** `program/phases/07-cluster-factory/CATALOG.md` (brief, Retro row, Flash and telemetry); `CLUSTER_PROMPT.md` (The bar, Asset rules); `docs/design/families/modern-digital.md`; `crates/fh6-core/src/telemetry.rs` (as of main `60c99c9`, all 88 fields); `crates/fh6-kit/src/cluster.rs` (`Signals`); `docs/TELEMETRY_USAGE_MATRIX.md`; PREBUILD.md and `kits.rs` on `origin/claude/project-thread-ib67x9`; v1 code at `f1b3a3c`.

## 11. Research-ahead (orch-retro, 2026-12-01)

Done by the research-ahead pass of the Retro chain on 2026-12-01, before this dash's own thread. Same labels as above (**Cited** with source, **Computed** with working, **Our reading**). The reference files are on the external drive, `D:\FH6\dashes\glyph_dot_matrix\references\`, with their own `SOURCES.md` (file, what it shows, URL, credit, pixel size). No cargo, GPU, Penpot or asset job was run.

### 11.1 Photos and documents now on D:

34 reference files (the 7 from Drive, 27 fetched today). The ones that matter for the board:

| File | Use on the board |
|---|---|
| `ref_07_hdsp2010_display_lit.jpg`, `ref_19_ia_2010.jpg`, `ref_20_ia_2010close.jpg` | **The look to match when lit:** HP red glass, square dice, white-hot cores, the red halo held inside the glass, unlit dice still visible |
| `ref_34_commons_hdsp2000.jpg` (CC BY-SA 4.0) | **The look to match when unlit, and the Blender model:** plum-black glass lid over the ceramic, blue-grey square dice on pads, gold bond wires, a driver die between each pair of characters |
| `ref_23_ia_hdsp2003mag.jpg` | die and wire detail at macro scale, one column lit |
| `ref_26_ia_yellowhpdisplay.jpg` | the same package in yellow under clear glass (the colour proposed in 11.6) |
| `ref_17_hp_an1015_contrast_filters.pdf` | filter tints, transmissions, louvres, tilt (P6) |
| `ref_18_broadcom_hdsp2000_appnote.pdf` | HDSP-2000 family sizes and colours |
| `ref_28`, `ref_29` Kingbright TA07 datasheets | the epoxy 5 × 7 module (gear module) |
| `ref_30`, `ref_31`, `ref_38`, `ref_40`, `ref_42` | the benchmark: Glyph Matrix lit, under its smoked disc |
| `ref_44` Lagonda, `ref_45` C4, `ref_46` Oblivion | period mood and layout restraint only; none is a dot matrix |

Refused or not found: the RS listing (HTTP 403), the Athletic Business scoreboard history (HTTP 403), the HDSP-2000 datasheet drawing (one mirror 403, one timed out), the HP 1986 catalogue (not tried, very large). Nothing was taken from a site after it refused.

### 11.2 What was checked, corrected and filled

Checked and holding: B1 to B10 (the developer-kit and press facts; the press photos `ref_30` to `ref_42` show the matrix exactly as B9 describes, monochrome, under the back glass); E1 to E3; P1 (confirmed on the Industrial Alchemy page: HDSP-2010 and -2030 are red glass on ceramic, most rivals red epoxy); P5's wavelengths; P6 (read in AN 1015: red long-pass about 70% T with cut-off 600 to 630 nm for standard red in dim rooms, 40 to 45% for high-efficiency red, neutral grey or bronze 18 to 25% above 200 footcandles, untextured filters canted forward so specular reflections go down and away; a louvred filter "operates similarly to a venetian blind", aspect 2.75 : 1 gives a 60° included angle, a 45° louvre for overhead light).

Corrections:

- **C1. Square dice on ceramic.** In `ref_07`, `ref_19`, `ref_20`, `ref_23` and `ref_34`, each HDSP emitter is a square die on a gold pad. In `ref_23` and `ref_26` the contact blocks light in its middle. The green contact reads 0.53 against 0.87 and the yellow contacts read 0.67–0.77 against 0.84–0.90. These are linear readings from photographs. The r8 speed package uses a square outline, a darker centre and stronger spill along the row. The round 3 mm 1088AS and 2 mm TA07 diffusers (`ref_28`, E1) support the round, centre-lit gear and bar lenses.
- **C2. Kingbright TA07 is 18 mm (0.7 in), not 17.2 mm.** `ref_28`, `ref_29` (**Cited**): "18 mm (0.7 inch) Single Color Dot Matrix Display", "Dot size 2mm", "Standard: gray face, white dot". TA07-11SRWA: peak 655 nm, dominant 640 nm; TA07-11EWA (high-efficiency red): peak 627 nm, dominant 617 nm. E4 is corrected to these values; the 30.5 mm TA12 size is still only from the RS title (unconfirmed).
- **C3. HP package dimensions.** AN 1016 in `ref_18` lists red, high-efficiency red, yellow and high-performance green. Nominal height and spacing are 3.8 / 4.5 mm for HDSP-2000 through 2003, 4.9 / 5.0 mm for HDSP-230x and 6.9 / 8.9 mm for HDSP-249x. The [HP drawing, page 1](https://cdn.hackaday.io/files/254581089195072/hdsp-2000.pdf#page=1), saved as `ref_47_hp_hdsp_2000_family.pdf`, shows a 17.75 mm maximum body width, 7.25 mm height, 4.44 ± 0.13 mm between character centres and 2.11 × 3.71 mm per character. The average cell spans from dividing by 5 and 7 are 0.422 and 0.530 mm. This gives a height-to-width ratio of 1.256. Actual die size and centre pitch are not individually dimensioned by that calculation.
- **C4. 1980s matrix scoreboards were mostly lamps, not LEDs.** Daktronics' own history (found by search; Athletic Business refused the fetch): its first large matrix colour board (Caesars Palace, 1984) was Starburst, which Daktronics lists as incandescent full-matrix; its LED line-matrix and character-matrix series run from 1990 (**Cited**, Daktronics 50th-anniversary timeline and discontinued-products list, via search). **Our reading:** the period LED dot matrix is the character display (HP HDSP family, epoxy 5 × 7 and 8 × 8 modules); a 1980s scoreboard was a lamp matrix. The dash keeps the scoreboard *grammar* (big character cells, a dot bar) but draws LED character hardware. The category note's "LED dot-matrix displays and scoreboards of the 1980s" is fine as wording; the board must not draw incandescent lamps.
- **C5. Ghost and unlit dots are physically visible.** In `ref_19` and `ref_34` the unlit dice are clearly seen through the glass: dark grey-blue squares, dimmer under red glass. This replaces the "ghost 8s" idea of a VFD (`RetroCyber`): here the unlit dot is the real die, at the same position as every lit one, never a drawn "888". **Our reading.**
- **C6. A period filter option the note missed.** AN 1015 describes a **purple** contrast filter for standard red displays: the background reads purple while the lit dots stay red, giving colour contrast as well as luminance contrast (**Cited**). It becomes a filter choice in the OSD (11.6).
- **C7. The legacy `21e8a06` copy and a pre-2026-11-27 Penpot page** were not checked in this pass (out of scope, no Penpot); they stay open for step 1.

Sampled colours (**Computed** by sorting the pixels of a crop by luminance and averaging bands; camera-exposed photos, so they describe hue and ratios, not absolute OLED levels):

| Source | Darkest 10% | Middle | Bright band (85 to 95%) | Top 2% |
|---|---|---|---|---|
| `ref_07` HDSP-2010 lit | `#3B1419` (glass) | `#95383F` (halo) | `#DBA18D` | `#FBFEE9` (core, clipped) |
| `ref_20` HDSP-2010 macro | `#290B12` | `#7A0918` | `#EBA2B9` | `#EBF7F7` (clipped) |
| `ref_26` yellow HP lit | `#0A0B0A` | `#684F3B` | `#FAC524` (dot) | `#FEF761` |
| `ref_34` HDSP-2000 unlit | `#04080A` | `#322E3F` (plum glass on ceramic) | `#9EA5AF` (dice) | specular |
| `ref_31` Glyph Matrix lit | `#000000` | `#010101` | `#D0DCE1` (cool white dot) | `#FFFFFE` |

**Our reading on colour:** a lit LED photographs as a white core (clipped) inside a saturated halo, which is the 2-stop core in the brief, confirmed. Unlit red glass reads as a very dark plum-red (`#290B12` to `#3B1419` on camera); on the OLED it must be far darker to keep static parts under 0.20 relative luminance (DESIGN_BAR §4), so the face target is about `#140507` with the dice at about `#1C0A0D` (**Our reading**, to be probed with `visual-review` on the board). 635 nm lies outside sRGB; the nearest displayable hue is a gamut-clipped red near `#FF2A14` (**Our reading**; replaces the note's `#FF3A1A` estimate, still to be checked against CIE tables in step 1).

Gap still open from section 9: B11 (the matrix's physical diameter and pitch), HDSP dot size and pitch, a lit photo of a TA07 or 1088AS module, a real LED ghosting photo (P8).

### 11.3 Five-golden benchmark inspection (DESIGN_BAR §1)

Viewed `tests/golden/images/LiquidGlass_01_idle.png`, `PorscheAnalog_01_idle.png`, `BoschDdu_01_idle.png`, `Gt7HoodPro_hood_01_idle.png`, `RetroCyber_01_idle.png`.

- **LiquidGlass.** Take: true-black space between detached parts, and one hero numeral that obviously wins. Avoid: lens optics. The contrast filter here is a flat, forward-tilted sheet with one sheen, not a refracting drop; no magnification over a digit.
- **PorscheAnalog** (TJX 2026-12-01: "amater hour"; a benchmark of what not to do). Take only the idea that parts are rendered objects. Avoid each named fault: no overlapping parts (every module window stands apart with black between), no plastic-looking bezels (the package frames are glass-on-ceramic or matte epoxy, rendered in Blender), no flat faces (the dice and lens wells have depth and the filter has a sheen), no gear lens over another instrument (the gear has its own module), speed shown once only (no speed on the bar).
- **BoschDdu.** Take: a strict grid, tabular discipline, LED caps in a row above the data. Avoid: the large dark housing slab and the round tach arc in the middle; this dash has no slab and no arc.
- **Gt7HoodPro.** Take: a strip that is dark until it matters, and keylines instead of boxes. The super-dots stay dark until the shift fraction starts (behaviour rule, DESIGN_BAR §4). Hood view is not built for this dash.
- **RetroCyber**, the nearest sibling. Take: a real period display drawn as it lights, emission over true black, unlit elements visible. Avoid all of its own signature parts: seven-segment glyphs, cyan phosphor, scanlines, filament wires, the hex grid, the big chamfered cavity, the octagon gear bay. LED multiplexing is invisible (section 3), so no scanlines here.

### 11.4 Kit and prebuild reuse gate (`kit-and-prebuild-reuse-gate`, pre-Penpot)

- `KPR1` Yes. The catalog allocated no prebuild manifest. Since the first audit the branch has acquired three unlit component pairs, its optical filter sheet and a per-dash ledger. Check the assets against that ledger. The previous statement about an empty recipe described the scaffold.
- `KPR2`: yes. Kit mapping: dots and dice as SDF `Shape::circle` and rounded rectangles in `crates/fh6-kit/src/shape.rs`, merged by the painter into instanced draws (`painter.rs`, `MAX_INSTANCES` guard); bloom (`shaders/bloom.wgsl`) on the gear only; `anim.rs` `Strobe` / `StrobeClock` for the limiter, `Hysteresis` for speed and the bar edge, `Spring` not used for dots (LEDs step, section 3); `color.rs` `Oklab` for the core-toward-white stop; filter sheen from `optics.rs` `ggx_specular` lit by `common::VirtualLight`; Blender plates through `images.rs` / `paint.rs` `ImagePaint`; the logo zone through `logo.rs` `CarLogo`. `OpticalGlass` is not used (not a glass-category dash; the filter is flat).
- `KPR3`: yes. Reuse from `crates/fh6-clusters/src/common/`: `ShiftLights` (outside-in fill, 0 ms attack, `mod.rs` line 30) for the 11 super-dots' state, `shift.rs` `LimiterCue`, `label.rs` (`micro_label`, `shy`, `logo_zone`), `VirtualLight`; `housing.rs` (no slab: the modules float); `review.rs` states for the four renders. Not reused, on purpose: `seg7.rs` (segments are `RetroCyber`'s), `hero_gear.rs` (an MSDF font gear; this gear is a dot bitmap). `RetroCyber`'s dot G-scope lives inside its own module and is not shared. A new private helper is needed: a 5 × 7 dot-glyph renderer with original const bitmaps (see `KPR5`).
- `KPR4` Yes, reviewed again on 23 December. `hero/geom.rs`, `part.rs`, `rig.rs` and `mat.rs` cover generic sweeps, parts, the room, glass and the surrounding metal. The existing recipe uses `slab`, `disc`, `drill` and `wires` for the package bores and bonds, ComfyUI and the ledger. The rebuild can use standard materials and a shaped room with those dimensions. The stitched rows, individual driver pads and flush gear module are specific to this instrument. Keep every lit die, learned bin and warning in the kit. Existing files describe the r7 prototype and still need a fresh material check for r8.
- `KPR5`: yes, recorded here: the 5 × 7 bitmap glyph renderer has no equivalent in `common/` (justified, the brief requires original bitmaps and no font licence); a square-die hero part and a ceramic material would be added to the shared hero library, not hand-rolled.
- `KPR6`, `KPR7`: NOT ASSESSED (closing stage).
- `KPR8`: no, for the one candidate prebuilt. `shift_led_32_off` / `shift_led_32_on` (identical in `sim_pit_wall/prebuild/sprites/` and `sim_input_trace/prebuild/sprites/`, viewed on `sim_pit_wall/prebuild/sheet.png`) are motorsport lamps: a domed clear lens inside a dark metal ring with specular glints, and the unlit cap is mid grey (about 50% luminance on the sheet). A chrome ring around each dot is not period LED hardware, and a mid-grey static cap would break the static-luminance rule. Not reused. `antiglare_matte_grain` is an LCD screen grain; not the right surface for a filter sheet (not reused).
- `KPR9`: NOT ASSESSED (no SDXL job yet). Note for the build: prompts describe only the raw material ("smoked acrylic sheet with faint micro-scratches", "dark alumina ceramic", "black epoxy"), never "display", "digits" or "dashboard".

### 11.5 Telling it apart from the other Retro dashes

No sibling shares this skeleton. `PorscheAnalog` is five overlapping round dials with needles; this dash has no dial, no needle and no circle. `SkylineR34Mfd` is one rendered tachometer with an MFD tile on each side and a line graph; here there is no tach face and the only graph is the dot dyno. `RetroCyber` is one wide chamfered VFD cavity with seven-segment digits, a chevron arc and cyan phosphor; here there are separate LED modules, dot glyphs, no segments, no arc, red or yellow LEDs and no cavity. `HakosukaS20` is two large dials with number drums and four small dials; nothing here turns. `GtrNismoMfd` is a machined tachometer with six gauge slots stacked beside it; here there is no tachometer ring and no slot grid. `SynthwaveOutrun` is a horizon scene with a sliced sun and a perspective grid; here everything is flat character hardware with no perspective. `ZNismoSport` is a screen tachometer under three hooded pods; here there are no pods and no tach. **The skeleton is unique:** a row of discrete LED lamps over a separate large 5 × 7 gear module, an HP-style character package for speed, a long LED strip bar, and a dim dot dyno, all as separate pieces of period hardware on black.

### 11.6 Proposed board layout (cockpit only; envelope 1440 × 560 from (1200, 1515), anchor (1920, 1835))

**Our reading**, for the direction check; every zone is a separate module on true black (no housing slab), each behind its own filter window.

| Zone | Rank | 4K rectangle (x0, y0 to x1, y1) | Contents | Period technology |
|---|---|---|---|---|
| Z1 super-dot strip | 1 (shift) | window (1540, 1531) to (2300, 1573), 42 px tall | 11 round LED lamps Ø30 at 72 px pitch, centres x = 1560 + 72k, y 1552; span 720 px; outside-in fill; only part that strobes | discrete T-1¾ (5 mm) LED indicator lamps in a matte black panel strip |
| Z2 gear module | 1 (gear) | package (1812, 1600) to (2028, 1888); glyph (1848, 1628) to (1992, 1832) | one 5 × 7 glyph, 30 px pitch, round dots Ø24 (0.80), cap 204 to 210, centred on X 1920; the only bloom | single-character epoxy 5 × 7 module, black face, round diffused lenses (TA07 / TA12 class) |
| Z3 speed package | 2 | package (2040, 1700) to (2360, 1856); digits (2066, 1724) to (2334, 1832) | three 5 × 7 cells, 16 px pitch, square dice 12 px with rounded corners, one blank column between cells, centre x 2200 (280 px right of the gear), bottom aligned with the gear; unit in Titillium Web at y 1876 | HP HDSP-2000-class glass-on-ceramic package, square dice, gold pads and driver dice visible when unlit |
| Z4 rev bar | 3 | window (1330, 1922) to (2510, 2018) | 64 × 3 round dots Ø14 at 18 px pitch, x 1346 to 2494, rows at y 1942, 1960, 1978; brake row 64 × 1 at y 2004 filling from the right in `warning` | eight butt-joined 8-column epoxy strip modules (8 × 18 = 144 px each), black face |
| Z5 dyno | 4 | window (1236, 1620) to (1776, 1872); plot (1250, 1640) to (1760, 1832) | 64 columns × 24 rows at 8 px pitch, dots Ø6; power filled, torque as ring dots; 2 × 2 operating point; 3-dot crown; ≤ 30% luminance, no glow | a block of dim grey-face dot modules (the scoreboard grammar at small size) |
| Z6 shy column | 5 | (2400, 1600) to (2620, 1872) | PI as three 5 × 7 digits at 8 px pitch (y 1620 to 1676); drivetrain word (y 1700 to 1740); logo zone 200 × 90 at (2410, 1760) to (2610, 1850), large enough for square emblems | same HP package style as Z3 at small size |
| boost | 5 | (1208, 1700) to (1226, 1832) | 9-dot column at x 1217, hidden for NA cars | one 1 × 9 strip |

Glance order: Z1 and Z2 brightest, then Z3, then Z4; Z5 and Z6 dim. Every part stays inside x 1200 to 2640 and y 1515 to 2075 (checked against the table). The dyno moves from the brief's "under gear and speed" to the left of the gear, because the bar fills the band under them inside the 560 px envelope (departure, reason: envelope height).

**Default colours (proposal A, recommended):** the LED family is **yellow 583 nm** (HDSP-2001 / QDSP yellow, `ref_26`): lit dot `#FAC524` with its core toward white, as photographed; super-dots in **high-efficiency red** (gamut-clipped near `#FF2A14`), so red appears only at the limit, as the Modern Digital family spec requires ("red only for limits"); torque ring dots amber `#FF8A1A` (**Our reading**); brake row `warning`; face and filter neutral grey 20% (AN 1015), face about `#0A0A0B`, unlit dice about `#15161A`. **Proposal B:** the pure HP look, everything in high-efficiency red behind red glass (`ref_07`), face about `#140507`, dice about `#1C0A0D`; it breaks the family's red rule and needs that departure in the handover. The board shows both; the direction check picks one.

**OSD keys** (`config.extra`; Retro rule, DESIGN_BAR §3):

| Key | Values | What it physically changes |
|---|---|---|
| `GlyphDotMatrixLed` | `yellow` (default), `hered`, `red`, `green`, `custom` | the LED chemistry: 583, 635, 655, 569 nm (AN 1015), or the palette for `custom` (backlight / display colour key) |
| `GlyphDotMatrixShiftLed` | `hered` (default), `yellow`, `green` | the lamp colour of the 11 super-dots |
| `GlyphDotMatrixFilter` | `grey` (default with A), `red` (default with B), `purple`, `amber`, `none` | the contrast filter sheet (AN 1015 tints and transmissions) |
| `GlyphDotMatrixFace` | `black_epoxy` (default), `plum_ceramic`, `grey_face` | the package face (the "dial face" key); `grey_face` is the Kingbright grey face with white dots, dimmed so unlit parts stay ≤ 0.20 |
| `GlyphDotMatrixDie` | `auto` (default: round on epoxy modules, square in the HP package), `round`, `square` | the die or lens shape |
| `GlyphDotMatrixLouvre` | bool, default on | the faint 45° louvre film (AN 1015) |
| `GlyphDotMatrixGhost` | bool, default off | multiplex ghosting (a fault, P8) |

There is no needle, so the Retro rule's needle-colour key does not apply; the handover says so. The gear, speed and super-dots stay legible in every combination (test with the blur gate on each `GlyphDotMatrixLed` value).

### 11.7 The assets it really needs (resolving "procedural only" against the asset rules)

`PREBUILD.md` calls the dash procedural only; `CLUSTER_PROMPT.md` "Asset rules" requires at least one bespoke ComfyUI and one bespoke Blender asset, visibly used, and materials that read as rendered objects. The dash's light stays procedural (dot emission, glyph bitmaps, the dyno, motion); the hardware the light sits in is rendered. **Our reading**, in build order:

Blender (`asset-forge` hero library; masters to Drive, runtime to `assets/clusters/glyph_dot_matrix/`):
1. **HP-style 4-character package** (Z3, and small for Z6): dark ceramic base, square dice on gold pads, gold bond wires, a driver die between character pairs, a glass lid with a polished edge, modelled from `ref_34` and `ref_23`; beauty plate unlit at three light azimuths plus normal and roughness passes. Needs two new shared hero items: a square-die part with its bond wire, and a ceramic material.
2. **Single-character epoxy 5 × 7 module** (Z2): matte black face with 35 round recessed lens wells at 30 px pitch, white diffused lenses, a moulded rim; unlit plate and normals.
3. **Bar strip module** (Z4): 8 × 3 round wells at 18 px, butt-jointed edges so eight of them tile with visible seams.
4. **Super-dot lamp strip** (Z1): eleven 5 mm lamp domes seated in a matte black strip; off and on sprites at Ø30 (a new period lamp, not the motorsport `led_cap` with its ring).
5. **Lit-dot profile tables**: one lit die and one lit lens rendered behind each filter tint and reduced to 256 × 1 radial tables (core, halo, edge in the glass), so the procedural dots match a rendered LED.

ComfyUI (raw-material prompts only, 4096 seamless masters):
6. **Filter-sheet surface**: smoked acrylic with faint micro-scratches and dust, used as the roughness and sheen modulation of each filter window under the virtual light, at a strength that reads in the full 4K frame.
7. **Ceramic and epoxy grain**: dark alumina ceramic and moulded black epoxy textures, fed to the Blender materials of items 1 to 3.

Procedural fallback for every item (`setup.assets` may be `None`): SDF dice and wells, analytic sheen.

### 11.8 What the build thread can now skip

- Fetching the HP, Kingbright, AN 1015 and Glyph Matrix references: they are on D: with credits.
- Reading AN 1015 for filter values, the HDSP-2000 family table and the TA07 datasheets: the numbers are in 11.2.
- Sampling the reference colours: 11.2 table.
- The five-golden inspection and the reuse-gate pre-Penpot lines: 11.3 and 11.4 (re-check only if `main` changed).
- The sibling-separation paragraph: 11.5.
- Deciding the asset list: 11.7 (the thread still writes the recipe and runs the jobs).
- A first layout: 11.6 gives zones and coordinates for the Penpot board.

Still for the build thread: the CIE conversion of 583, 617, 635 and 640 nm to sRGB; direct measurement of individual die size and pitch (see C3 for the character dimensions); B11; the legacy `21e8a06` and old Penpot page check (C7); the class-letter mapping (section 9, item 3); choosing proposal A or B at the direction check.

### R8 package check on 23 December 2026

The source for the drawing is listed under C3. At the width limit, scaling by 376 / 17.75 gives 44.7 × 78.6 px and 94.1 px between character centres. The photographed spacing is a reference. The proposal uses 95 px between centres. Each lit pattern spans 59.6 × 95.6 px on the new grid. The 35.4 px gap follows from 95 − (4 × 12 + 11.6). This enlargement lets the digit stay legible in the 960 × 540 view. A 3.2 px contact sits in each emitter. The black rim encloses plum ceramic, silicon and separate paths for row conductors and vertical wires.

The local comparison in `boards/r8_codex/proof250/compare-packages.png` registers the four corners of HP photographs 26 and 34 to the body. R7 and the proposed packages keep their original pixels. Through the simulated filter, the yellow contact measures 0.358 and the edge 0.878, with 0.592 along the row and 0.164 across rows. The amber values are 0.340, 0.809, 0.519 and 0.133. The visible contact is deliberately darker than the photographed 0.67–0.77. In the previous drawing the independent reader found the contact hard to see.

The black rim is 0.0033, the plum floor 0.0292, the driver 0.1197 and the pads 0.1082. The photograph reads roughly 0.004, 0.07, 0.12 and 0.42–0.51. Raising the whole floor to 0.071 in proof209 reduced cruise speed contrast to 4.1 and 3.9. Keep the floor shaded while comparing the new plate against the contacts in the photo. See `radiance.json` and the original speed-zone output.

## Housing in the wheel delete

The three modules have separate mouldings. The unlit space between the gear, the speed package and the long strip stays black. The proposed backing is one black glass pane around the complete collection of marks, including the far-left boost dots, the low scale and the pearl badge. Add 12 px of clear glass outside all marks. Keep any edge light off the die rows, lenses, dyno and printed scale. The car fit must honour `housing::shown`. No dedicated Glyph row exists in `binnacle::row` on the reviewed branch. Hand off the measured envelope in `penpot215/optics250/layout.json` to the fit owner. Recheck the full-size layout at the installed scale. Design the 1200 × 540 compact version separately after merge.
